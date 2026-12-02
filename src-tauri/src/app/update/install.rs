use std::{
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::relay::client::ClientError;

use super::{
    model::{current_update_target, is_nsis_setup_file_name, now_millis, PendingUpdate},
    relaunch, store,
};

const ATTEMPT_FILE: &str = "client-update-attempt.json";
const ATTEMPT_MAX_AGE_MS: i64 = 10 * 60 * 1000;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallAttempt {
    #[serde(default)]
    relay_url: String,
    version: String,
    requested_at: i64,
}

pub(super) fn attempt_in_progress(app_data_dir: &Path, relay_url: &str, version: &str) -> bool {
    let Ok(contents) = fs::read_to_string(attempt_path(app_data_dir)) else {
        return false;
    };
    let Ok(attempt) = serde_json::from_str::<InstallAttempt>(&contents) else {
        return false;
    };
    let now = now_millis();
    attempt.relay_url == relay_url
        && attempt.version == version
        && attempt.requested_at > 0
        && attempt.requested_at <= now
        && now.saturating_sub(attempt.requested_at) <= ATTEMPT_MAX_AGE_MS
}

pub(super) fn clear_attempt(app_data_dir: &Path) {
    let _ = fs::remove_file(attempt_path(app_data_dir));
}

fn attempt_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("Prelay").join(ATTEMPT_FILE)
}

#[cfg(test)]
pub(super) fn write_attempt_at(
    app_data_dir: &Path,
    relay_url: &str,
    version: &str,
    requested_at: i64,
) -> std::io::Result<()> {
    let attempt = InstallAttempt {
        relay_url: relay_url.to_string(),
        version: version.to_string(),
        requested_at,
    };
    let contents = serde_json::to_vec(&attempt)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    store::write_bytes(&attempt_path(app_data_dir), &contents)
}

fn write_attempt(app_data_dir: &Path, relay_url: &str, version: &str) -> std::io::Result<()> {
    let attempt = InstallAttempt {
        relay_url: relay_url.to_string(),
        version: version.to_string(),
        requested_at: now_millis(),
    };
    let contents = serde_json::to_vec(&attempt)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    store::write_bytes(&attempt_path(app_data_dir), &contents)
}

pub(super) struct InstallerLaunch {
    pub(super) executable: PathBuf,
    pub(super) arguments: Vec<OsString>,
}

pub(super) fn installer_launch(installer_path: &Path) -> Result<InstallerLaunch, ClientError> {
    let is_setup = installer_path
        .file_name()
        .and_then(OsStr::to_str)
        .is_some_and(is_nsis_setup_file_name);
    if !is_setup {
        return Err(ClientError::new(
            "invalid_client_update",
            "client update package is invalid",
        ));
    }
    Ok(InstallerLaunch {
        executable: installer_path.to_path_buf(),
        // 静默安装只在带 /R 时由安装程序重新启动客户端，否则更新完成后应用保持关闭。
        arguments: vec![OsString::from("/S"), OsString::from("/R")],
    })
}

pub(crate) fn launch(
    app: &AppHandle,
    app_data_dir: &Path,
    app_cache_dir: &Path,
    pending: &PendingUpdate,
    relaunch_hidden: bool,
) -> Result<(), ClientError> {
    let target = current_update_target().ok_or_else(|| {
        ClientError::new(
            "client_update_unsupported_platform",
            "client updates are only supported on Windows",
        )
    })?;
    let installer_path = store::installer_path(
        app_cache_dir,
        &target,
        &pending.relay_url,
        &pending.version,
        &pending.file_name,
    )?;
    if !store::cache_matches(
        &installer_path,
        &pending.relay_url,
        &pending.version,
        &pending.file_name,
    ) {
        return Err(ClientError::new(
            "client_update_not_downloaded",
            "client update installer is unavailable",
        ));
    }
    let launch = installer_launch(&installer_path)?;
    if relaunch_hidden {
        relaunch::write(app_data_dir, &pending.version)
            .map_err(|error| ClientError::new("client_update_storage_error", error.to_string()))?;
    }
    if let Err(error) = write_attempt(app_data_dir, &pending.relay_url, &pending.version) {
        // 安装器尚未启动，不能让这次失败的启动被 relaunch marker 误认为隐藏重启。
        if relaunch_hidden {
            let _ = relaunch::clear(app_data_dir);
        }
        return Err(ClientError::new(
            "client_update_storage_error",
            error.to_string(),
        ));
    }
    if let Err(error) = Command::new(launch.executable)
        .args(launch.arguments)
        .spawn()
    {
        clear_attempt(app_data_dir);
        if relaunch_hidden {
            let _ = relaunch::clear(app_data_dir);
        }
        return Err(ClientError::new(
            "client_update_install_failed",
            error.to_string(),
        ));
    }
    app.exit(0);
    Ok(())
}
