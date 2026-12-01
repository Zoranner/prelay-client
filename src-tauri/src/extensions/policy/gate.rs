use std::{
    future::Future,
    sync::atomic::{AtomicU64, Ordering},
};

/// 对账只有一个执行位：后台检查与手动刷新共用同一把闸门。
static SYNC_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
/// 成功完成的轮次计数；等待者用它判断“我等的这一轮已经跑完了”。
static COMPLETED_RUNS: AtomicU64 = AtomicU64::new(0);

/// 执行一轮对账；如果等待期间已经有成功的对账完成，返回 `None`。
///
/// `None` 表示本轮结果已由发起方通过事件上报，调用方直接复用即可，不应重复提示。
/// 失败的轮次不推进完成计数：等待者需要在失败后自己再跑一次，才能把错误反馈给本次请求。
pub(super) async fn run<T, Fut>(
    run: impl FnOnce() -> Fut,
    succeeded: impl FnOnce(&T) -> bool,
) -> Option<T>
where
    Fut: Future<Output = T>,
{
    let requested_at = COMPLETED_RUNS.load(Ordering::Acquire);
    let _guard = SYNC_LOCK.lock().await;
    if COMPLETED_RUNS.load(Ordering::Acquire) != requested_at {
        return None;
    }
    let result = run().await;
    if succeeded(&result) {
        COMPLETED_RUNS.fetch_add(1, Ordering::Release);
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use tokio::sync::Notify;

    use super::run;

    /// 完成计数是进程级状态，两个用例必须串行，避免互相满足。
    static TESTS: Mutex<()> = Mutex::new(());

    #[test]
    fn waiting_calls_reuse_the_run_that_completed() {
        let _serial = TESTS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let (leader_result, (waiter_result, performed)) = tauri::async_runtime::block_on(async {
            let release = Notify::new();
            let leader = async {
                run(
                    || async {
                        // leader 先注册等待，保证等待者下一轮才可能被它完成。
                        release.notified().await;
                        Ok::<u32, ()>(1)
                    },
                    |result| result.is_ok(),
                )
                .await
            };
            let waiter = async {
                // 只把 leader 排到下一轮；本轮里等待者仍然先读到旧的完成计数。
                release.notify_one();
                let mut performed = false;
                let result = run(
                    || async {
                        performed = true;
                        Ok::<u32, ()>(2)
                    },
                    |result| result.is_ok(),
                )
                .await;
                (result, performed)
            };
            futures_util::future::join(leader, waiter).await
        });

        assert_eq!(leader_result, Some(Ok(1)));
        assert_eq!(waiter_result, None, "等待者必须复用等待期间完成的那一轮");
        assert!(!performed, "等待者不能自己再跑一轮");
    }

    #[test]
    fn failed_runs_let_waiting_calls_retry() {
        let _serial = TESTS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let (leader_result, (waiter_result, performed)) = tauri::async_runtime::block_on(async {
            let release = Notify::new();
            let leader = async {
                run(
                    || async {
                        release.notified().await;
                        Err::<u32, ()>(())
                    },
                    |result| result.is_ok(),
                )
                .await
            };
            let waiter = async {
                release.notify_one();
                let mut performed = false;
                let result = run(
                    || async {
                        performed = true;
                        Ok::<u32, ()>(2)
                    },
                    |result| result.is_ok(),
                )
                .await;
                (result, performed)
            };
            futures_util::future::join(leader, waiter).await
        });

        assert_eq!(leader_result, Some(Err(())));
        assert_eq!(waiter_result, Some(Ok(2)), "失败的轮次必须让等待者自己重试");
        assert!(performed);
    }
}
