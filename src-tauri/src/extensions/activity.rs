use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::sync::{Notify, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// 扩展本地操作与客户端更新安装之间的进程级租约。
///
/// 扩展安装、更新、卸载和对账持有读租约；客户端更新安装尝试获取写租约。
#[derive(Default)]
pub(crate) struct ExtensionActivity {
    gate: RwLock<()>,
    active: AtomicUsize,
    changed: Notify,
}

pub(crate) struct ExtensionLease<'a> {
    // 先释放读锁，再递减计数并通知等待者，避免唤醒后仍拿不到写租约。
    _guard: RwLockReadGuard<'a, ()>,
    _active: ActiveLease<'a>,
}

pub(crate) struct ExtensionExclusive<'a> {
    _guard: RwLockWriteGuard<'a, ()>,
}

struct ActiveLease<'a> {
    activity: &'a ExtensionActivity,
}

impl Drop for ActiveLease<'_> {
    fn drop(&mut self) {
        if self.activity.active.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.activity.changed.notify_one();
        }
    }
}

impl ExtensionActivity {
    pub(crate) async fn enter(&self) -> ExtensionLease<'_> {
        let guard = self.gate.read().await;
        self.active.fetch_add(1, Ordering::AcqRel);
        self.changed.notify_one();
        ExtensionLease {
            _guard: guard,
            _active: ActiveLease { activity: self },
        }
    }

    pub(crate) fn try_exclusive(&self) -> Option<ExtensionExclusive<'_>> {
        self.gate
            .try_write()
            .ok()
            .map(|guard| ExtensionExclusive { _guard: guard })
    }

    pub(crate) async fn exclusive(&self) -> ExtensionExclusive<'_> {
        ExtensionExclusive {
            _guard: self.gate.write().await,
        }
    }

    pub(crate) fn is_idle(&self) -> bool {
        self.active.load(Ordering::Acquire) == 0
    }

    /// 等待下一次扩展活动开始或结束；`notify_one` 会为晚到的等待者保留一次通知。
    pub(crate) async fn changed(&self) {
        self.changed.notified().await;
    }
}
