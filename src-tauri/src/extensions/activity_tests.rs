use std::time::Duration;

use tauri::async_runtime::block_on;

use super::activity::ExtensionActivity;

#[test]
fn read_leases_coexist_and_idle_tracks_the_last_reader() {
    block_on(async {
        let activity = ExtensionActivity::default();
        let first = activity.enter().await;
        let second = activity.enter().await;
        assert!(!activity.is_idle());

        drop(first);
        assert!(!activity.is_idle());
        drop(second);
        assert!(activity.is_idle());
    });
}

#[test]
fn exclusive_lease_requires_all_readers_to_finish() {
    block_on(async {
        let activity = ExtensionActivity::default();
        let lease = activity.enter().await;

        assert!(activity.try_exclusive().is_none());
        drop(lease);
        assert!(activity.try_exclusive().is_some());
    });
}

#[test]
fn exclusive_wait_resumes_after_another_write_lease_is_released() {
    block_on(async {
        let activity = ExtensionActivity::default();
        let first = activity.try_exclusive().expect("first write lease");
        let mut waiting = Box::pin(activity.exclusive());

        assert!(
            tokio::time::timeout(Duration::from_millis(50), &mut waiting)
                .await
                .is_err()
        );
        drop(first);
        let _second = tokio::time::timeout(Duration::from_secs(1), &mut waiting)
            .await
            .expect("the next write lease continues after release");
    });
}

#[test]
fn activity_changes_are_not_lost_before_the_coordinator_waits() {
    block_on(async {
        let activity = ExtensionActivity::default();
        drop(activity.enter().await);

        tokio::time::timeout(Duration::from_millis(50), activity.changed())
            .await
            .expect("a finished extension operation wakes the next evaluation");
        assert!(
            tokio::time::timeout(Duration::from_millis(50), activity.changed())
                .await
                .is_err()
        );
    });
}

#[test]
fn activity_change_wakes_a_waiting_coordinator() {
    block_on(async {
        let activity = ExtensionActivity::default();
        let waiting = Box::pin(activity.changed());
        let lease = activity.enter().await;

        tokio::time::timeout(Duration::from_secs(1), waiting)
            .await
            .expect("starting an extension operation wakes the coordinator");
        drop(lease);
    });
}
