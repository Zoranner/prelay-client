use std::path::Path;

use prelay_protocol::ClientUpdateTarget;
use tauri::{AppHandle, Manager};

use crate::{
    relay::{client::ClientError, settings::RelaySettingsStore},
    NativeState,
};

use super::{
    install,
    model::{current_update_target, PendingUpdate, CURRENT_VERSION},
    store,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StartupOutcome {
    Started,
    NotApplicable,
    Failed,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StartupUpdateState {
    pub failed: bool,
}

pub(crate) fn apply_pending_update(
    app: &AppHandle,
    app_data_dir: &Path,
    start_silently: bool,
) -> StartupOutcome {
    let Some(target) = current_update_target() else {
        return StartupOutcome::NotApplicable;
    };
    let app_cache_dir = match app.path().app_cache_dir() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("failed to resolve Prelay update cache: {error}");
            return StartupOutcome::Failed;
        }
    };
    let relay_url = app
        .state::<NativeState>()
        .relay_settings
        .load()
        .ok()
        .flatten();
    apply_pending_update_with(
        app_data_dir,
        &app_cache_dir,
        CURRENT_VERSION,
        &target,
        relay_url.as_deref(),
        start_silently,
        |pending, relaunch_hidden| {
            install::launch(app, app_data_dir, &app_cache_dir, pending, relaunch_hidden)
        },
    )
}

pub(super) fn apply_pending_update_with(
    app_data_dir: &Path,
    app_cache_dir: &Path,
    current_version: &str,
    target: &ClientUpdateTarget,
    relay_url: Option<&str>,
    start_silently: bool,
    launch: impl FnOnce(&PendingUpdate, bool) -> Result<(), ClientError>,
) -> StartupOutcome {
    let Some(pending) = store::load_valid(
        app_data_dir,
        app_cache_dir,
        current_version,
        target,
        relay_url,
    ) else {
        install::clear_attempt(app_data_dir);
        return StartupOutcome::NotApplicable;
    };
    if install::attempt_in_progress(app_data_dir, &pending.relay_url, &pending.version) {
        eprintln!(
            "skipping repeated client update install attempt for {}",
            pending.version
        );
        return StartupOutcome::Failed;
    }
    match launch(&pending, start_silently) {
        Ok(()) => StartupOutcome::Started,
        Err(error) => {
            if matches!(
                error.code(),
                "invalid_client_update" | "client_update_not_downloaded"
            ) {
                let _ = store::clear(app_data_dir);
                install::clear_attempt(app_data_dir);
            }
            eprintln!("failed to apply pending client update: {}", error.message);
            StartupOutcome::Failed
        }
    }
}
