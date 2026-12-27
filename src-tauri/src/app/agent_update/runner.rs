use prelay_protocol::AgentUpdateResponse;
use tauri::{AppHandle, Manager, Runtime};
use tokio::sync::watch;

use crate::relay::client::ClientError;
use crate::{
    agents::{chatgpt_desktop_install_state, ChatgptDesktopInstall},
    app::update::model::parse_version,
    identity::registration::authenticated_api,
    identity::windows::IdentitySource,
    relay::settings::RelaySettingsStore,
    NativeState,
};

use super::{install, publish, remote, store, AgentInstallPhase, AgentInstallStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InstallDecision {
    Install,
    UpToDate,
    SkipManagedMsix,
    Deferred,
}

pub(super) fn decide_install(
    offline_version: Option<&str>,
    appmodel_installed: bool,
    remote_version: &str,
    install_directory_occupied: bool,
) -> Result<InstallDecision, ClientError> {
    let remote = parse_version(remote_version).ok_or_else(remote::invalid_update)?;
    if let Some(offline_version) = offline_version {
        let needs_install = parse_version(offline_version)
            .map(|offline| remote > offline)
            .unwrap_or(true);
        if !needs_install {
            return Ok(InstallDecision::UpToDate);
        }
        return Ok(if install_directory_occupied {
            InstallDecision::Deferred
        } else {
            InstallDecision::Install
        });
    }
    if appmodel_installed {
        return Ok(InstallDecision::SkipManagedMsix);
    }
    Ok(if install_directory_occupied {
        InstallDecision::Deferred
    } else {
        InstallDecision::Install
    })
}

pub(super) fn spawn<R: Runtime>(app: AppHandle<R>, status: watch::Sender<AgentInstallStatus>) {
    let mut relay_changes = {
        let state = app.state::<NativeState>();
        state.relay_settings_revision.subscribe()
    };
    tauri::async_runtime::spawn(async move {
        let mut run_immediately = true;
        loop {
            if !run_immediately && relay_changes.changed().await.is_err() {
                break;
            }
            run_immediately = false;
            run_once(&app, &status).await;
        }
    });
}

async fn run_once<R: Runtime>(app: &AppHandle<R>, status: &watch::Sender<AgentInstallStatus>) {
    if let Err(error) = run_once_inner(app, status).await {
        publish(app, status, AgentInstallStatus::failed(error.code()));
    }
}

async fn run_once_inner<R: Runtime>(
    app: &AppHandle<R>,
    status: &watch::Sender<AgentInstallStatus>,
) -> Result<(), ClientError> {
    let native = app.state::<NativeState>();
    if native.relay_settings.load().ok().flatten().is_none() || native.identity.identity().is_err()
    {
        publish(
            app,
            status,
            AgentInstallStatus::phase(AgentInstallPhase::Idle),
        );
        return Ok(());
    }

    publish(
        app,
        status,
        AgentInstallStatus::phase(AgentInstallPhase::Checking),
    );
    let desktop = chatgpt_desktop_install_state();
    if desktop.offline.is_none() && desktop.appmodel_version.is_some() {
        publish(
            app,
            status,
            AgentInstallStatus::phase(AgentInstallPhase::Idle),
        );
        return Ok(());
    }

    let target = remote::current_target()?;
    let response = {
        let client = authenticated_api(&native).await?;
        match client
            .get::<AgentUpdateResponse>(&remote::update_path(&target))
            .await
        {
            Ok(response) => response,
            Err(error) if update_unavailable(&error) => {
                publish(
                    app,
                    status,
                    AgentInstallStatus::phase(AgentInstallPhase::Idle),
                );
                return Ok(());
            }
            Err(error) => return Err(error),
        }
    };
    let package = remote::validate_update(response, &target)?;
    let decision = decision_for(&desktop, &package.version)?;
    match decision {
        InstallDecision::Install => {}
        InstallDecision::UpToDate | InstallDecision::SkipManagedMsix => {
            publish(
                app,
                status,
                AgentInstallStatus::phase(AgentInstallPhase::Idle),
            );
            return Ok(());
        }
        InstallDecision::Deferred => {
            publish(
                app,
                status,
                AgentInstallStatus::versioned(AgentInstallPhase::Deferred, &package.version),
            );
            return Ok(());
        }
    }

    let relay_url = native
        .relay_settings
        .load()
        .map_err(|error| ClientError::new("relay_settings_error", error))?
        .filter(|url| !url.trim().is_empty())
        .ok_or_else(|| {
            ClientError::new("relay_url_not_configured", "relay URL is not configured")
        })?;
    publish(
        app,
        status,
        AgentInstallStatus::downloading(&package.version, None),
    );
    let app_cache_dir = app
        .path()
        .app_cache_dir()
        .map_err(|error| ClientError::new("agent_update_storage_error", error.to_string()))?;
    let installer_path = store::ensure_installer(
        &app_cache_dir,
        &native,
        &target,
        &relay_url,
        &package,
        |progress| {
            publish(
                app,
                status,
                AgentInstallStatus::downloading(&package.version, Some(progress)),
            );
        },
    )
    .await?;

    let desktop = chatgpt_desktop_install_state();
    match decision_for(&desktop, &package.version)? {
        InstallDecision::Install => {}
        InstallDecision::UpToDate | InstallDecision::SkipManagedMsix => {
            publish(
                app,
                status,
                AgentInstallStatus::phase(AgentInstallPhase::Idle),
            );
            return Ok(());
        }
        InstallDecision::Deferred => {
            publish(
                app,
                status,
                AgentInstallStatus::versioned(AgentInstallPhase::Deferred, &package.version),
            );
            return Ok(());
        }
    }

    let _exclusive = native.extension_activity.exclusive().await;
    let desktop = chatgpt_desktop_install_state();
    match decision_for(&desktop, &package.version)? {
        InstallDecision::Install => {}
        InstallDecision::UpToDate | InstallDecision::SkipManagedMsix => {
            publish(
                app,
                status,
                AgentInstallStatus::phase(AgentInstallPhase::Idle),
            );
            return Ok(());
        }
        InstallDecision::Deferred => {
            publish(
                app,
                status,
                AgentInstallStatus::versioned(AgentInstallPhase::Deferred, &package.version),
            );
            return Ok(());
        }
    };
    publish(
        app,
        status,
        AgentInstallStatus::versioned(AgentInstallPhase::Installing, &package.version),
    );
    install::install(&installer_path, &package.version).await?;
    publish(
        app,
        status,
        AgentInstallStatus::versioned(AgentInstallPhase::Installed, &package.version),
    );
    Ok(())
}

pub(super) fn update_unavailable(error: &ClientError) -> bool {
    matches!(error.code(), "agent_update_unavailable" | "not_found")
}

fn decision_for(
    desktop: &ChatgptDesktopInstall,
    remote_version: &str,
) -> Result<InstallDecision, ClientError> {
    let decision = decide_install(
        desktop
            .offline
            .as_ref()
            .map(|offline| offline.version.as_str()),
        desktop.appmodel_version.is_some(),
        remote_version,
        false,
    )?;
    if decision != InstallDecision::Install {
        return Ok(decision);
    }
    let occupied = desktop
        .offline
        .as_ref()
        .and_then(|offline| offline.install_location.as_deref())
        .map(install::install_directory_has_process)
        .transpose()?
        .unwrap_or(false);
    decide_install(
        desktop
            .offline
            .as_ref()
            .map(|offline| offline.version.as_str()),
        desktop.appmodel_version.is_some(),
        remote_version,
        occupied,
    )
}
