use std::{path::PathBuf, time::Duration};

use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::NativeState;

use super::{list_extensions, CatalogKind, ExtensionCatalogSnapshot};

const UPDATE_CHECK_INTERVAL: Duration = Duration::from_secs(30 * 60);
const CHECKED_KINDS: [CatalogKind; 2] = [CatalogKind::Rule, CatalogKind::Plugin];
pub const CATALOG_EVENT: &str = "extensions:catalog";
pub const POLICY_EVENT: &str = "extensions:policy";

/// 某一类扩展的目录快照推送负载，用 `kind` 让前端把快照落到对应分类。
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct CatalogEvent {
    kind: CatalogKind,
    snapshot: ExtensionCatalogSnapshot,
}

/// 扩展更新检查跟随进程，而不跟随页面：启动后立即检查一次，之后按固定间隔复查。
/// 规则与插件分别比对结果，只有发生变化的那一类才推送目录快照；
/// 未配置服务地址或尚未注册身份时跳过。
pub fn spawn_update_checks<R: Runtime>(app: AppHandle<R>) {
    let Some(home) = user_home() else {
        return;
    };
    tauri::async_runtime::spawn(async move {
        let mut last_pushed: [Option<String>; CHECKED_KINDS.len()] = Default::default();
        let mut interval = tokio::time::interval(UPDATE_CHECK_INTERVAL);
        loop {
            interval.tick().await;
            let state = app.state::<NativeState>();
            // 每个周期只同步一次，规则与插件的目录读取共用这次结果。
            if let Ok(outcome) = crate::extensions::sync_policies(&home, &state).await {
                if !outcome.uninstalled.is_empty()
                    || !outcome.installed.is_empty()
                    || !outcome.failed.is_empty()
                    || !outcome.warnings.is_empty()
                    || !outcome.review.is_empty()
                {
                    let _ = app.emit(POLICY_EVENT, &outcome);
                }
            }
            // 已安装的规则包跟随目录自动更新；切换只发生在用户安装其他规则时。
            let _ =
                crate::extensions::update_all_extensions(&home, &state, CatalogKind::Rule).await;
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
