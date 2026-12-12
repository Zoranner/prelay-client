use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use prelay_protocol::ClientUpdateTarget;
use serde::{Deserialize, Serialize};

pub(crate) const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DownloadedClientUpdate {
    pub(crate) version: String,
    pub(crate) file_name: String,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdatePhase {
    #[default]
    Idle,
    Checking,
    Downloading,
    Ready,
    Installing,
    Failed,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatus {
    pub phase: UpdatePhase,
    pub version: Option<String>,
    pub file_name: Option<String>,
    pub error_code: Option<String>,
    pub snoozed_until: Option<i64>,
    pub window_background: bool,
    pub workspace_known: bool,
    pub workspace_dirty: bool,
    pub extension_busy: bool,
    pub startup_failed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "outcome", rename_all = "camelCase")]
pub enum InstallOutcome {
    Started,
    NotReady,
    WorkspaceDirty,
    ExtensionBusy,
    AlreadyInstalling,
    Failed { code: String },
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PendingUpdate {
    #[serde(default)]
    pub relay_url: String,
    pub version: String,
    pub file_name: String,
    pub downloaded_at: i64,
    #[serde(default)]
    pub snoozed_until: Option<i64>,
}

pub(crate) fn current_update_target() -> Option<ClientUpdateTarget> {
    if !cfg!(target_os = "windows") {
        return None;
    }
    let architecture = if cfg!(target_arch = "x86_64") {
        "x64"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        return None;
    };
    Some(ClientUpdateTarget {
        platform: "windows".to_string(),
        architecture: architecture.to_string(),
    })
}

pub(crate) fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

pub(crate) fn is_newer_version(remote: &str, local: &str) -> bool {
    match (parse_version(remote), parse_version(local)) {
        (Some(remote), Some(local)) => remote > local,
        _ => false,
    }
}

pub(crate) fn is_at_least_version(current: &str, target: &str) -> bool {
    match (parse_version(current), parse_version(target)) {
        (Some(current), Some(target)) => current >= target,
        _ => false,
    }
}

pub(crate) fn parse_version(value: &str) -> Option<[u64; 3]> {
    let parts = value.split('.').collect::<Vec<_>>();
    (parts.len() == 3).then_some(())?;
    Some([
        parts[0].parse().ok()?,
        parts[1].parse().ok()?,
        parts[2].parse().ok()?,
    ])
}

pub(crate) fn is_safe_version(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
        })
}

pub(crate) fn is_safe_path_component(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

pub(crate) fn is_safe_file_name(value: &str) -> bool {
    !value.is_empty()
        && Path::new(value)
            .file_name()
            .is_some_and(|file_name| file_name == value)
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
        })
}

pub(crate) fn is_nsis_setup_file_name(value: &str) -> bool {
    value.to_ascii_lowercase().ends_with("-setup.exe")
}
