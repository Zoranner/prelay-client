use std::{path::PathBuf, time::Duration};

use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::{identity::windows::IdentitySource, relay::settings::RelaySettingsStore, NativeState};

use super::{
    list_extensions, CatalogKind, ExtensionCatalogSnapshot, SyncProgressEvent, SYNC_EVENT,
};

const UPDATE_CHECK_INTERVAL: Duration = Duration::from_secs(30 * 60);
const CHECKED_KINDS: [CatalogKind; 2] = [CatalogKind::Rule, CatalogKind::Plugin];
pub const CATALOG_EVENT: &str = "extensions:catalog";
pub const POLICY_EVENT: &str = "extensions:policy";
pub const UPDATE_ERROR_EVENT: &str = "extensions:update-error";

/// 某一类扩展的目录快照推送负载，用 `kind` 让前端把快照落到对应分类。
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct CatalogEvent {
    kind: CatalogKind,
    snapshot: ExtensionCatalogSnapshot,
}

/// 扩展更新检查跟随进程，而不跟随页面：启动后立即检查一次，之后按固定间隔复查；
/// 服务地址保存或连接成功时立即补一次检查，避免首次策略同步等待整个周期。
/// 规则与插件分别比对结果，只有发生变化的那一类才推送目录快照；
/// 未配置服务地址或尚未注册身份时跳过。
pub fn spawn_update_checks<R: Runtime>(app: AppHandle<R>) {
    let Some(home) = user_home() else {
        return;
    };
    // 在任务启动前建立订阅，避免首轮检查与保存同时发生时丢掉变更。
    let mut relay_changes = {
        let state = app.state::<NativeState>();
        state.relay_settings_revision.subscribe()
    };
    tauri::async_runtime::spawn(async move {
        let mut last_pushed: [Option<String>; CHECKED_KINDS.len()] = Default::default();
        let mut last_policy_error: Option<String> = None;
        let mut last_update_error: Option<String> = None;
        let mut check_immediately = true;
        loop {
            if !check_immediately {
                // 等待下一个周期，或服务地址实际变化/连接成功后的立即唤醒。
                match tokio::time::timeout(UPDATE_CHECK_INTERVAL, relay_changes.changed()).await {
                    Ok(Ok(())) | Err(_) => {}
                    Ok(Err(_)) => break,
                }
            }
            check_immediately = false;
            let state = app.state::<NativeState>();
            // 未配置服务或身份不可读时不发起同步，避免把正常的未配置状态报成错误。
            if !sync_available(&state) {
                continue;
            }
            // 一轮后台检查同时覆盖插件对账、规则更新和逐包投影，期间不允许客户端更新退出。
            let _activity = state.extension_activity.enter().await;
            // 每个周期只对账一次，进度逐包推送，规则与插件的目录读取共用这次结果。
            let progress = |name: &str, phase| {
                let _ = app.emit(
                    SYNC_EVENT,
                    SyncProgressEvent {
                        name: name.to_string(),
                        phase,
                    },
                );
            };
            match crate::extensions::reconcile(&home, &state, &progress).await {
                Ok(outcome) => {
                    last_policy_error = None;
                    if !outcome.installed.is_empty()
                        || !outcome.uninstalled.is_empty()
                        || !outcome.failed.is_empty()
                        || !outcome.warnings.is_empty()
                        || !outcome.review.is_empty()
                        || outcome.error.is_some()
                    {
                        let _ = app.emit(POLICY_EVENT, &outcome);
                    }
                }
                Err(error) => {
                    if !same_error(&last_policy_error, &error) {
                        last_policy_error = Some(error_signature(&error));
                        let outcome = crate::extensions::PolicyOutcome {
                            error: Some(crate::extensions::policy::PolicyFailure {
                                name: "策略同步".to_string(),
                                code: error.code().to_string(),
                                message: error.message.clone(),
                            }),
                            ..Default::default()
                        };
                        let _ = app.emit(POLICY_EVENT, &outcome);
                    }
                }
            }
            // 已安装的规则包跟随目录自动更新；切换只发生在用户安装其他规则时。
            if let Err(error) = crate::extensions::update_all_rules(&home, &state).await {
                if !same_error(&last_update_error, &error) {
                    last_update_error = Some(error_signature(&error));
                    let _ = app.emit(
                        UPDATE_ERROR_EVENT,
                        &crate::extensions::policy::PolicyFailure {
                            name: "规则自动更新".to_string(),
                            code: error.code().to_string(),
                            message: error.message.clone(),
                        },
                    );
                }
            } else {
                last_update_error = None;
            }
            for (index, kind) in CHECKED_KINDS.into_iter().enumerate() {
                let Ok(snapshot) = list_extensions(&home, &state, kind).await else {
                    continue;
                };
                let Ok(payload) = serde_json::to_string(&snapshot) else {
                    continue;
                };
                if last_pushed[index].as_deref() == Some(payload.as_str()) {
                    continue;
                }
                last_pushed[index] = Some(payload);
                let _ = app.emit(CATALOG_EVENT, CatalogEvent { kind, snapshot });
            }
        }
    });
}

fn user_home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(PathBuf::from)
}

fn sync_available(state: &NativeState) -> bool {
    matches!(state.relay_settings.load(), Ok(Some(_))) && state.identity.identity().is_ok()
}

fn error_signature(error: &crate::relay::client::ClientError) -> String {
    format!("{}:{}", error.code(), error.message)
}

fn same_error(previous: &Option<String>, error: &crate::relay::client::ClientError) -> bool {
    previous.as_deref() == Some(error_signature(error).as_str())
}
