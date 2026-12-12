use std::{path::Path, sync::Arc, time::Duration};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{mpsc, oneshot, watch};

use crate::{relay::settings::RelaySettingsStore, NativeState};

use crate::app::update::{
    install,
    model::{
        current_update_target, now_millis, DownloadedClientUpdate, InstallOutcome, PendingUpdate,
        UpdateStatus, CURRENT_VERSION,
    },
    remote, store, StartupUpdateState,
};

use super::{
    reducer::{reduce, InstallSource, UpdateEffect, UpdateEvent, UpdateFacts, UpdateState},
    WorkspaceFlags, PROMPT_EVENT, STATUS_EVENT,
};

const CHECK_INTERVAL: Duration = Duration::from_secs(30 * 60);
const RETRY_INTERVAL: Duration = Duration::from_secs(30);
const AUTO_INSTALL_SETTLE: Duration = Duration::from_secs(3);

#[derive(Serialize)]
struct PromptPayload {
    version: String,
}

pub(super) fn spawn(
    app: AppHandle,
    events_rx: mpsc::Receiver<UpdateEvent>,
    events_tx: mpsc::Sender<UpdateEvent>,
    status: watch::Sender<UpdateStatus>,
    flags: Arc<WorkspaceFlags>,
) {
    tauri::async_runtime::spawn(async move {
        run(app, events_rx, events_tx, status, flags).await;
    });
}

async fn run(
    app: AppHandle,
    mut events_rx: mpsc::Receiver<UpdateEvent>,
    events_tx: mpsc::Sender<UpdateEvent>,
    status: watch::Sender<UpdateStatus>,
    flags: Arc<WorkspaceFlags>,
) {
    let (app_data_dir, app_cache_dir) =
        match (app.path().app_data_dir(), app.path().app_cache_dir()) {
            (Ok(data), Ok(cache)) => (data, cache),
            _ => {
                eprintln!("failed to resolve client update directories");
                return;
            }
        };
    let native = app.state::<NativeState>();
    let relay_changes = { native.relay_settings_revision.subscribe() };
    let relay_url = native.relay_settings.load().ok().flatten();
    let mut state = load_state(&app_data_dir, &app_cache_dir, relay_url.as_deref());
    spawn_relay_watcher(app.clone(), events_tx.clone(), relay_changes);
    spawn_activity_watcher(app.clone(), events_tx.clone());
    let context = CoordinatorContext {
        app: &app,
        app_data_dir: &app_data_dir,
        app_cache_dir: &app_cache_dir,
        native: native.inner(),
        events: &events_tx,
    };

    let facts = read_facts(&app, &native, &flags);
    let effects = reduce(&mut state, UpdateEvent::Evaluate, &facts);
    context.execute(effects).await;
    publish(&app, &status, &state, read_facts(&app, &native, &flags));

    let mut check_deadline = tokio::time::Instant::now();
    let mut retry_deadline = tokio::time::Instant::now() + RETRY_INTERVAL;
    loop {
        let snooze_deadline = snooze_deadline(&state);
        let now = tokio::time::Instant::now();
        let mut next = check_deadline.min(retry_deadline);
        if let Some(deadline) = snooze_deadline {
            next = next.min(deadline);
        }
        let duration = next.saturating_duration_since(now);
        let event = match tokio::time::timeout(duration, events_rx.recv()).await {
            Ok(Some(event)) => event,
            Ok(None) => break,
            Err(_) => {
                let now = tokio::time::Instant::now();
                if now >= check_deadline {
                    check_deadline = now + CHECK_INTERVAL;
                    UpdateEvent::CheckTimer
                } else {
                    retry_deadline = now + RETRY_INTERVAL;
                    UpdateEvent::Evaluate
                }
            }
        };
        let facts = read_facts(&app, &native, &flags);
        let effects = reduce(&mut state, event, &facts);
        context.execute(effects).await;
        publish(&app, &status, &state, read_facts(&app, &native, &flags));
    }
}

fn snooze_deadline(state: &UpdateState) -> Option<tokio::time::Instant> {
    let until = state.snooze_until_millis()?;
    let remaining = until.saturating_sub(now_millis());
    (remaining > 0).then(|| tokio::time::Instant::now() + Duration::from_millis(remaining as u64))
}

fn spawn_relay_watcher(
    app: AppHandle,
    events: mpsc::Sender<UpdateEvent>,
    mut relay_changes: watch::Receiver<u64>,
) {
    tauri::async_runtime::spawn(async move {
        loop {
            if relay_changes.changed().await.is_err() {
                break;
            }
            let relay_url = app
                .state::<NativeState>()
                .relay_settings
                .load()
                .ok()
                .flatten();
            if events
                .send(UpdateEvent::RelayChanged { relay_url })
                .await
                .is_err()
            {
                break;
            }
        }
    });
}

fn spawn_activity_watcher(app: AppHandle, events: mpsc::Sender<UpdateEvent>) {
    tauri::async_runtime::spawn(async move {
        loop {
            {
                let state = app.state::<NativeState>();
                state.extension_activity.changed().await;
            }
            if events.send(UpdateEvent::Evaluate).await.is_err() {
                break;
            }
        }
    });
}

fn load_state(app_data_dir: &Path, app_cache_dir: &Path, relay_url: Option<&str>) -> UpdateState {
    let mut state = UpdateState::new();
    state.set_relay_url(relay_url);
    let Some(target) = current_update_target() else {
        return state;
    };
    if let Some(pending) = store::load_valid(
        app_data_dir,
        app_cache_dir,
        CURRENT_VERSION,
        &target,
        relay_url,
    ) {
        state.set_ready(pending);
    } else {
        install::clear_attempt(app_data_dir);
    }
    state
}

fn read_facts(app: &AppHandle, native: &NativeState, flags: &WorkspaceFlags) -> UpdateFacts {
    let window_background = app
        .get_webview_window("main")
        .map(|window| {
            !window.is_visible().unwrap_or(true) || window.is_minimized().unwrap_or(false)
        })
        .unwrap_or(true);
    let relay_configured = native.relay_settings.load().ok().flatten().is_some();
    let startup_failed = app.state::<StartupUpdateState>().failed;
    UpdateFacts {
        relay_configured,
        window_background,
        workspace_known: flags.workspace_known(),
        workspace_dirty: flags.workspace_dirty(),
        extension_idle: native.extension_activity.is_idle(),
        startup_failed,
        now_millis: now_millis(),
    }
}

fn publish(
    app: &AppHandle,
    status: &watch::Sender<UpdateStatus>,
    state: &UpdateState,
    facts: UpdateFacts,
) {
    let snapshot = state.status(&facts);
    let _ = status.send(snapshot.clone());
    let _ = app.emit(STATUS_EVENT, &snapshot);
}

struct CoordinatorContext<'a> {
    app: &'a AppHandle,
    app_data_dir: &'a Path,
    app_cache_dir: &'a Path,
    native: &'a NativeState,
    events: &'a mpsc::Sender<UpdateEvent>,
}

impl CoordinatorContext<'_> {
    async fn execute(&self, effects: Vec<UpdateEffect>) {
        for effect in effects {
            match effect {
                UpdateEffect::StartCheck { generation } => {
                    spawn_check(self.app.clone(), self.events.clone(), generation);
                }
                UpdateEffect::StartDownload {
                    generation,
                    version,
                    file_name,
                } => {
                    spawn_download(
                        self.app.clone(),
                        self.events.clone(),
                        generation,
                        version,
                        file_name,
                    );
                }
                UpdateEffect::SavePending(pending) => {
                    if let Err(error) = store::save(self.app_data_dir, &pending) {
                        eprintln!("failed to persist pending client update: {error}");
                    }
                }
                UpdateEffect::Prompt { version } => {
                    let _ = self.app.emit(PROMPT_EVENT, &PromptPayload { version });
                }
                UpdateEffect::ArmAutoInstall { epoch } => {
                    spawn_auto_install_settle(self.events.clone(), epoch);
                }
                UpdateEffect::TryInstall {
                    pending,
                    source,
                    relaunch_hidden,
                    reply,
                } => {
                    self.try_install(pending, source, relaunch_hidden, reply)
                        .await;
                }
                UpdateEffect::ClearPending => {
                    let _ = store::clear(self.app_data_dir);
                }
                UpdateEffect::ClearCache(pending) => {
                    if let Some(target) = current_update_target() {
                        if let Ok(path) = store::installer_path(
                            self.app_cache_dir,
                            &target,
                            &pending.relay_url,
                            &pending.version,
                            &pending.file_name,
                        ) {
                            store::remove_installer(&path);
                        }
                    }
                }
            }
        }
    }

    async fn try_install(
        &self,
        pending: PendingUpdate,
        source: InstallSource,
        relaunch_hidden: bool,
        reply: Option<oneshot::Sender<InstallOutcome>>,
    ) {
        let current_relay = self.native.relay_settings.load().ok().flatten();
        if current_relay.as_deref() != Some(pending.relay_url.as_str()) {
            let _ = self
                .events
                .send(UpdateEvent::RelayChanged {
                    relay_url: current_relay,
                })
                .await;
            if let Some(reply) = reply {
                let _ = reply.send(InstallOutcome::NotReady);
            }
            return;
        }
        let Some(_exclusive) = self.native.extension_activity.try_exclusive() else {
            if let Some(reply) = reply {
                let _ = reply.send(InstallOutcome::ExtensionBusy);
            }
            let _ = self.events.send(UpdateEvent::InstallBlocked).await;
            return;
        };
        match install::launch(
            self.app,
            self.app_data_dir,
            self.app_cache_dir,
            &pending,
            relaunch_hidden,
        ) {
            Ok(()) => {
                if let Some(reply) = reply {
                    let _ = reply.send(InstallOutcome::Started);
                }
            }
            Err(error) => {
                eprintln!(
                    "client update install failed ({source:?}): {}",
                    error.message
                );
                let _ = self
                    .events
                    .send(UpdateEvent::InstallFailed {
                        code: error.code().to_string(),
                        reply,
                    })
                    .await;
                if matches!(source, InstallSource::Auto) {
                    // 自动安装发生在托盘状态，失败时把窗口带回前台，避免用户只看到进程仍在。
                    crate::preferences::tray::show_main_window(self.app);
                }
            }
        }
    }
}

fn spawn_auto_install_settle(events: mpsc::Sender<UpdateEvent>, epoch: u64) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(AUTO_INSTALL_SETTLE).await;
        let _ = events.send(UpdateEvent::AutoInstallSettled { epoch }).await;
    });
}

fn spawn_check(app: AppHandle, events: mpsc::Sender<UpdateEvent>, generation: u64) {
    tauri::async_runtime::spawn(async move {
        let state = app.state::<NativeState>();
        let result = remote::check_for_client_update(&state)
            .await
            .map(|update| update.map(|update| (update.version, update.file_name)))
            .map_err(|error| error.code().to_string());
        let _ = events
            .send(UpdateEvent::CheckFinished { generation, result })
            .await;
    });
}

fn spawn_download(
    app: AppHandle,
    events: mpsc::Sender<UpdateEvent>,
    generation: u64,
    version: String,
    file_name: String,
) {
    tauri::async_runtime::spawn(async move {
        let state = app.state::<NativeState>();
        let update = DownloadedClientUpdate { version, file_name };
        let result = remote::download_client_update(&app, &state, &update)
            .await
            .map_err(|error| error.code().to_string());
        let _ = events
            .send(UpdateEvent::DownloadFinished { generation, result })
            .await;
    });
}
