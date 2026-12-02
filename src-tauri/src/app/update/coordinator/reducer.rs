use tokio::sync::oneshot;

use super::super::model::{InstallOutcome, PendingUpdate, UpdatePhase, UpdateStatus};

pub(super) const SNOOZE_MILLIS: i64 = 6 * 60 * 60 * 1000;
const STARTUP_INSTALL_FAILED: &str = "上次安装未完成，请重试。";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum InstallSource {
    Auto,
    Manual,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct UpdateFacts {
    pub relay_configured: bool,
    pub window_background: bool,
    pub workspace_known: bool,
    pub workspace_dirty: bool,
    pub extension_idle: bool,
    pub startup_failed: bool,
    pub now_millis: i64,
}

impl Default for UpdateFacts {
    fn default() -> Self {
        Self {
            relay_configured: true,
            window_background: false,
            workspace_known: true,
            workspace_dirty: false,
            extension_idle: true,
            startup_failed: false,
            now_millis: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct UpdateState {
    phase: UpdatePhase,
    pending: Option<PendingUpdate>,
    relay_url: Option<String>,
    version: Option<String>,
    file_name: Option<String>,
    error: Option<String>,
    generation: u64,
    prompted_version: Option<String>,
    auto_install_epoch: u64,
    auto_install_armed: bool,
}

impl UpdateState {
    pub(crate) fn new() -> Self {
        Self {
            phase: UpdatePhase::Idle,
            pending: None,
            relay_url: None,
            version: None,
            file_name: None,
            error: None,
            generation: 0,
            prompted_version: None,
            auto_install_epoch: 0,
            auto_install_armed: false,
        }
    }

    pub(crate) fn set_ready(&mut self, pending: PendingUpdate) {
        self.phase = UpdatePhase::Ready;
        self.relay_url = Some(pending.relay_url.clone());
        self.version = Some(pending.version.clone());
        self.file_name = Some(pending.file_name.clone());
        self.pending = Some(pending);
        self.error = None;
        self.prompted_version = None;
        self.auto_install_armed = false;
    }

    pub(crate) fn set_relay_url(&mut self, relay_url: Option<&str>) {
        self.relay_url = relay_url.map(str::to_string);
    }

    pub(crate) fn snooze_until_millis(&self) -> Option<i64> {
        self.pending
            .as_ref()
            .and_then(|pending| pending.snoozed_until)
    }

    pub(crate) fn status(&self, facts: &UpdateFacts) -> UpdateStatus {
        UpdateStatus {
            phase: self.phase,
            version: self.version.clone(),
            file_name: self.file_name.clone(),
            error: self.error.clone().or_else(|| {
                facts
                    .startup_failed
                    .then(|| STARTUP_INSTALL_FAILED.to_string())
            }),
            snoozed_until: self.snooze_until_millis(),
            window_background: facts.window_background,
            workspace_dirty: facts.workspace_dirty,
            extension_busy: !facts.extension_idle,
        }
    }
}

pub(crate) enum UpdateEvent {
    CheckTimer,
    CheckRequested,
    CheckFinished {
        generation: u64,
        result: Result<Option<(String, String)>, String>,
    },
    DownloadFinished {
        generation: u64,
        result: Result<PendingUpdate, String>,
    },
    Evaluate,
    AutoInstallSettled {
        epoch: u64,
    },
    ManualInstall {
        reply: oneshot::Sender<InstallOutcome>,
    },
    Defer,
    InstallBlocked,
    InstallFailed {
        message: String,
        reply: Option<oneshot::Sender<InstallOutcome>>,
    },
    RelayChanged {
        relay_url: Option<String>,
    },
}

pub(crate) enum UpdateEffect {
    StartCheck {
        generation: u64,
    },
    StartDownload {
        generation: u64,
        version: String,
        file_name: String,
    },
    SavePending(PendingUpdate),
    Prompt {
        version: String,
    },
    ArmAutoInstall {
        epoch: u64,
    },
    TryInstall {
        pending: PendingUpdate,
        source: InstallSource,
        relaunch_hidden: bool,
        reply: Option<oneshot::Sender<InstallOutcome>>,
    },
    ClearPending,
    ClearCache(PendingUpdate),
}

pub(crate) fn reduce(
    state: &mut UpdateState,
    event: UpdateEvent,
    facts: &UpdateFacts,
) -> Vec<UpdateEffect> {
    let mut effects = Vec::new();
    match event {
        UpdateEvent::CheckTimer | UpdateEvent::CheckRequested => {
            if matches!(state.phase, UpdatePhase::Idle | UpdatePhase::Failed)
                && facts.relay_configured
            {
                state.phase = UpdatePhase::Checking;
                state.error = None;
                effects.push(UpdateEffect::StartCheck {
                    generation: state.generation,
                });
            }
        }
        UpdateEvent::CheckFinished { generation, result } => {
            if generation != state.generation {
                return effects;
            }
            match result {
                Ok(Some((version, file_name))) => {
                    state.phase = UpdatePhase::Downloading;
                    state.version = Some(version.clone());
                    state.file_name = Some(file_name.clone());
                    state.pending = None;
                    state.error = None;
                    effects.push(UpdateEffect::StartDownload {
                        generation,
                        version,
                        file_name,
                    });
                }
                Ok(None) => {
                    state.phase = UpdatePhase::Idle;
                    state.version = None;
                    state.file_name = None;
                    state.pending = None;
                    state.error = None;
                    state.prompted_version = None;
                    state.auto_install_armed = false;
                }
                Err(message) => {
                    state.phase = UpdatePhase::Failed;
                    state.error = Some(message);
                    state.pending = None;
                    state.auto_install_armed = false;
                }
            }
        }
        UpdateEvent::DownloadFinished { generation, result } => {
            if generation != state.generation {
                if let Ok(pending) = result {
                    // 旧任务可能在新地址切换后才读取 relay；只有确实不属于当前地址的缓存才清。
                    if state.relay_url.as_deref() != Some(pending.relay_url.as_str()) {
                        effects.push(UpdateEffect::ClearCache(pending));
                    }
                }
                return effects;
            }
            match result {
                Ok(pending) => {
                    state.set_ready(pending.clone());
                    effects.push(UpdateEffect::SavePending(pending));
                    effects.extend(evaluate(state, facts));
                }
                Err(message) => {
                    state.phase = UpdatePhase::Failed;
                    state.error = Some(message);
                    state.pending = None;
                    state.auto_install_armed = false;
                }
            }
        }
        UpdateEvent::Evaluate => effects.extend(evaluate(state, facts)),
        UpdateEvent::AutoInstallSettled { epoch } => {
            effects.extend(settle(state, facts, epoch));
        }
        UpdateEvent::ManualInstall { reply } => {
            if state.phase == UpdatePhase::Installing {
                let _ = reply.send(InstallOutcome::AlreadyInstalling);
            } else if state.phase != UpdatePhase::Ready {
                let _ = reply.send(InstallOutcome::NotReady);
            } else if !facts.workspace_known || facts.workspace_dirty {
                let _ = reply.send(InstallOutcome::WorkspaceDirty);
            } else if !facts.extension_idle {
                let _ = reply.send(InstallOutcome::ExtensionBusy);
            } else if let Some(pending) = state.pending.clone() {
                state.error = None;
                state.phase = UpdatePhase::Installing;
                state.auto_install_armed = false;
                effects.push(UpdateEffect::TryInstall {
                    pending,
                    source: InstallSource::Manual,
                    relaunch_hidden: facts.window_background,
                    reply: Some(reply),
                });
            } else {
                let _ = reply.send(InstallOutcome::NotReady);
            }
        }
        UpdateEvent::Defer => {
            if state.phase == UpdatePhase::Ready {
                if let Some(mut pending) = state.pending.clone() {
                    pending.snoozed_until = Some(facts.now_millis.saturating_add(SNOOZE_MILLIS));
                    state.pending = Some(pending.clone());
                    state.prompted_version = None;
                    effects.push(UpdateEffect::SavePending(pending));
                }
            }
        }
        UpdateEvent::InstallBlocked => {
            if state.phase == UpdatePhase::Installing {
                state.phase = UpdatePhase::Ready;
            }
            state.auto_install_armed = false;
        }
        UpdateEvent::InstallFailed { message, reply } => {
            if state.phase == UpdatePhase::Installing {
                state.phase = UpdatePhase::Ready;
                state.error = Some(message.clone());
            }
            state.auto_install_armed = false;
            if let Some(reply) = reply {
                let _ = reply.send(InstallOutcome::Failed { message });
            }
        }
        UpdateEvent::RelayChanged { relay_url } => {
            let same_relay = state.relay_url.as_deref() == relay_url.as_deref();
            if same_relay
                && (state.pending.is_some()
                    || matches!(
                        state.phase,
                        UpdatePhase::Checking | UpdatePhase::Downloading | UpdatePhase::Installing
                    ))
            {
                return effects;
            }
            state.relay_url = relay_url.clone();
            if state
                .pending
                .as_ref()
                .is_some_and(|pending| relay_url.as_deref() == Some(pending.relay_url.as_str()))
            {
                return effects;
            }
            state.generation = state.generation.wrapping_add(1);
            let previous = state.pending.take();
            state.phase = if facts.relay_configured {
                UpdatePhase::Checking
            } else {
                UpdatePhase::Idle
            };
            state.version = None;
            state.file_name = None;
            state.error = None;
            state.prompted_version = None;
            state.auto_install_armed = false;
            effects.push(UpdateEffect::ClearPending);
            if let Some(previous) = previous {
                effects.push(UpdateEffect::ClearCache(previous));
            }
            if facts.relay_configured {
                effects.push(UpdateEffect::StartCheck {
                    generation: state.generation,
                });
            }
        }
    }
    effects
}

fn evaluate(state: &mut UpdateState, facts: &UpdateFacts) -> Vec<UpdateEffect> {
    if state.phase != UpdatePhase::Ready {
        return Vec::new();
    }
    let Some(pending) = state.pending.clone() else {
        return Vec::new();
    };

    if auto_install_allowed(state, facts) {
        if state.auto_install_armed {
            // 进入后台后先等沉降计时器；期间任何事实变化都会通过 Evaluate 取消。
            return Vec::new();
        }
        state.auto_install_epoch = state.auto_install_epoch.wrapping_add(1);
        state.auto_install_armed = true;
        return vec![UpdateEffect::ArmAutoInstall {
            epoch: state.auto_install_epoch,
        }];
    }
    state.auto_install_armed = false;

    if facts.window_background {
        return Vec::new();
    }
    let snoozed = pending
        .snoozed_until
        .is_some_and(|until| facts.now_millis < until);
    if snoozed || state.prompted_version.as_deref() == Some(pending.version.as_str()) {
        return Vec::new();
    }
    state.prompted_version = Some(pending.version.clone());
    vec![UpdateEffect::Prompt {
        version: pending.version,
    }]
}

fn settle(state: &mut UpdateState, facts: &UpdateFacts, epoch: u64) -> Vec<UpdateEffect> {
    if !state.auto_install_armed || epoch != state.auto_install_epoch {
        return Vec::new();
    }
    state.auto_install_armed = false;
    let Some(pending) = state.pending.clone() else {
        return Vec::new();
    };
    if state.phase != UpdatePhase::Ready || !auto_install_allowed(state, facts) {
        return Vec::new();
    }
    state.phase = UpdatePhase::Installing;
    vec![UpdateEffect::TryInstall {
        pending,
        source: InstallSource::Auto,
        relaunch_hidden: true,
        reply: None,
    }]
}

fn auto_install_allowed(state: &UpdateState, facts: &UpdateFacts) -> bool {
    state.error.is_none()
        && facts.window_background
        && facts.workspace_known
        && !facts.workspace_dirty
        && facts.extension_idle
        && !facts.startup_failed
}
