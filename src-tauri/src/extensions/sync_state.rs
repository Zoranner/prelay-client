//! 进程内的扩展对账状态。
//!
//! 只保存每包阶段，供列表投影和导航角标读取；
//! 动作结果仍以本地插件记录为准。

use std::{collections::BTreeMap, sync::Mutex};

use super::model::SyncPhase;

#[derive(Default)]
struct SyncStateInner {
    phases: BTreeMap<String, SyncPhase>,
}

#[derive(Default)]
pub struct ExtensionSyncState {
    inner: Mutex<SyncStateInner>,
}

impl ExtensionSyncState {
    fn with<T>(&self, action: impl FnOnce(&mut SyncStateInner) -> T) -> T {
        let mut inner = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        action(&mut inner)
    }

    pub fn set(&self, name: &str, phase: SyncPhase) {
        self.with(|inner| {
            inner.phases.insert(name.to_string(), phase);
        });
    }

    pub fn phase(&self, name: &str) -> Option<SyncPhase> {
        self.with(|inner| inner.phases.get(name).copied())
    }

    /// 开启一轮对账；会话结束时自动清理阶段，取消或 panic 也不留残留。
    pub fn session(&self) -> SyncSession<'_> {
        self.reset();
        SyncSession { state: self }
    }

    fn reset(&self) {
        self.with(|inner| inner.phases.clear());
    }
}

/// 一轮对账的生命周期；Drop 时结束本轮，避免取消或 panic 后阶段滞留。
pub struct SyncSession<'a> {
    state: &'a ExtensionSyncState,
}

impl Drop for SyncSession<'_> {
    fn drop(&mut self) {
        self.state.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_state_has_no_phases() {
        let state = ExtensionSyncState::default();

        assert_eq!(state.phase("alpha"), None);
    }

    #[test]
    fn session_clears_phases_when_dropped() {
        let state = ExtensionSyncState::default();
        {
            let _session = state.session();
            state.set("alpha", SyncPhase::Queued);
            assert_eq!(state.phase("alpha"), Some(SyncPhase::Queued));
        }
        assert_eq!(state.phase("alpha"), None);
    }
}
