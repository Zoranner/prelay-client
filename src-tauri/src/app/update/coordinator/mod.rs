mod driver;
mod reducer;

#[cfg(test)]
mod reducer_pending_tests;
#[cfg(test)]
mod reducer_tests;

use std::sync::{
    atomic::{AtomicU8, Ordering},
    Arc,
};

use tauri::AppHandle;
use tokio::sync::{mpsc, oneshot, watch};

use super::model::{InstallOutcome, UpdateStatus};

pub(super) const STATUS_EVENT: &str = "client-update:status";
pub(super) const PROMPT_EVENT: &str = "client-update:prompt";

#[derive(Clone)]
pub struct UpdateCoordinator {
    events: mpsc::Sender<reducer::UpdateEvent>,
    status: watch::Receiver<UpdateStatus>,
    flags: Arc<WorkspaceFlags>,
}

pub(super) struct WorkspaceFlags {
    state: AtomicU8,
}

const UNKNOWN: u8 = 0;
const CLEAN: u8 = 1;
const DIRTY: u8 = 2;

impl Default for WorkspaceFlags {
    fn default() -> Self {
        Self {
            state: AtomicU8::new(UNKNOWN),
        }
    }
}

impl WorkspaceFlags {
    pub(super) fn set(&self, dirty: bool) {
        self.state
            .store(if dirty { DIRTY } else { CLEAN }, Ordering::Release);
    }

    pub(super) fn workspace_known(&self) -> bool {
        self.state.load(Ordering::Acquire) != UNKNOWN
    }

    pub(super) fn workspace_dirty(&self) -> bool {
        self.state.load(Ordering::Acquire) == DIRTY
    }
}

impl UpdateCoordinator {
    pub fn start(app: AppHandle) -> Self {
        let (events, events_rx) = mpsc::channel(32);
        let (status_tx, status_rx) = watch::channel(UpdateStatus::default());
        let flags = Arc::new(WorkspaceFlags::default());
        driver::spawn(app, events_rx, events.clone(), status_tx, flags.clone());
        Self {
            events,
            status: status_rx,
            flags,
        }
    }

    pub fn status(&self) -> UpdateStatus {
        self.status.borrow().clone()
    }

    pub fn set_workspace(&self, dirty: bool) {
        self.flags.set(dirty);
        let _ = self.events.try_send(reducer::UpdateEvent::Evaluate);
    }

    /// 窗口显隐、最小化或扩展活动结束后重新评估自动安装。
    pub fn evaluate(&self) {
        let _ = self.events.try_send(reducer::UpdateEvent::Evaluate);
    }

    pub async fn check(&self) -> Result<(), String> {
        self.events
            .send(reducer::UpdateEvent::CheckRequested)
            .await
            .map_err(|_| "client update coordinator is unavailable".to_string())
    }

    pub async fn defer(&self) -> Result<(), String> {
        self.events
            .send(reducer::UpdateEvent::Defer)
            .await
            .map_err(|_| "client update coordinator is unavailable".to_string())
    }

    pub async fn install(&self) -> InstallOutcome {
        let (reply, response) = oneshot::channel();
        if self
            .events
            .send(reducer::UpdateEvent::ManualInstall { reply })
            .await
            .is_err()
        {
            return InstallOutcome::Failed {
                code: "client_update_coordinator_unavailable".to_string(),
            };
        }
        match response.await {
            Ok(outcome) => outcome,
            Err(_) => InstallOutcome::Failed {
                code: "client_update_coordinator_unavailable".to_string(),
            },
        }
    }
}
