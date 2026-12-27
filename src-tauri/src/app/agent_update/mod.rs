mod install;
mod remote;
mod runner;
mod store;

#[cfg(test)]
mod install_tests;
#[cfg(test)]
mod remote_tests;
#[cfg(test)]
mod runner_tests;
#[cfg(test)]
mod status_tests;
#[cfg(test)]
mod store_tests;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Runtime, State};
use tokio::sync::watch;

pub const AGENT_INSTALL_EVENT: &str = "agent-install:status";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentInstallPhase {
    #[default]
    Idle,
    Checking,
    Downloading,
    Installing,
    Deferred,
    Failed,
    Installed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentInstallStatus {
    pub phase: AgentInstallPhase,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_progress: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
}

impl AgentInstallStatus {
    pub(super) fn phase(phase: AgentInstallPhase) -> Self {
        Self {
            phase,
            ..Default::default()
        }
    }

    pub(super) fn versioned(phase: AgentInstallPhase, version: &str) -> Self {
        Self {
            phase,
            version: Some(version.to_string()),
            download_progress: None,
            error_code: None,
        }
    }

    pub(super) fn downloading(version: &str, progress: Option<u8>) -> Self {
        Self {
            phase: AgentInstallPhase::Downloading,
            version: Some(version.to_string()),
            download_progress: progress,
            error_code: None,
        }
    }

    pub(super) fn failed(code: &str) -> Self {
        Self {
            phase: AgentInstallPhase::Failed,
            version: None,
            download_progress: None,
            error_code: Some(code.to_string()),
        }
    }
}

#[derive(Clone)]
pub struct AgentInstallState {
    status: watch::Receiver<AgentInstallStatus>,
}

impl AgentInstallState {
    pub fn status(&self) -> AgentInstallStatus {
        self.status.borrow().clone()
    }
}

pub fn start<R: Runtime>(app: AppHandle<R>) -> AgentInstallState {
    let (sender, receiver) = watch::channel(AgentInstallStatus::default());
    runner::spawn(app, sender);
    AgentInstallState { status: receiver }
}

#[tauri::command]
pub fn agent_install_status(state: State<'_, AgentInstallState>) -> AgentInstallStatus {
    state.status()
}

pub(super) fn publish<R: Runtime>(
    app: &AppHandle<R>,
    sender: &watch::Sender<AgentInstallStatus>,
    status: AgentInstallStatus,
) {
    if *sender.borrow() == status {
        return;
    }
    if sender.send(status.clone()).is_ok() {
        let _ = app.emit(AGENT_INSTALL_EVENT, status);
    }
}
