use super::super::model::UpdatePhase;
use super::reducer::{reduce, UpdateEffect, UpdateEvent, UpdateFacts, UpdateState, SNOOZE_MILLIS};
use super::reducer_tests::{pending, ready_state};

#[test]
fn same_relay_change_keeps_the_ready_pending() {
    let mut state = ready_state();
    let effects = reduce(
        &mut state,
        UpdateEvent::RelayChanged {
            relay_url: Some("https://relay.example.com".to_string()),
        },
        &UpdateFacts::default(),
    );

    assert!(effects.is_empty());
    assert_eq!(
        state.status(&UpdateFacts::default()).phase,
        UpdatePhase::Ready
    );
    assert_eq!(
        state.status(&UpdateFacts::default()).version.as_deref(),
        Some("0.2.0")
    );
}

#[test]
fn download_finished_persists_pending_only_for_the_current_generation() {
    let pending = pending();

    // 旧 generation 的下载如果读到当前 relay，不能清掉当前缓存。
    let mut current_relay_state = UpdateState::new();
    current_relay_state.set_relay_url(Some("https://relay.example.com"));
    let effects = reduce(
        &mut current_relay_state,
        UpdateEvent::DownloadFinished {
            generation: 9,
            result: Ok(pending.clone()),
        },
        &UpdateFacts::default(),
    );
    assert!(effects.is_empty());

    let mut state = UpdateState::new();
    let effects = reduce(
        &mut state,
        UpdateEvent::DownloadFinished {
            generation: 0,
            result: Ok(pending.clone()),
        },
        &UpdateFacts::default(),
    );
    assert!(matches!(
        effects.as_slice(),
        [UpdateEffect::SavePending(saved), UpdateEffect::Prompt { .. }]
            if saved == &pending
    ));

    let mut stale_state = UpdateState::new();
    stale_state.set_relay_url(Some("https://other.example.com"));
    let effects = reduce(
        &mut stale_state,
        UpdateEvent::DownloadFinished {
            generation: 9,
            result: Ok(pending),
        },
        &UpdateFacts::default(),
    );
    assert!(matches!(effects.as_slice(), [UpdateEffect::ClearCache(_)]));
}

#[test]
fn same_relay_change_does_not_interrupt_a_download() {
    let mut state = UpdateState::new();
    state.set_relay_url(Some("https://relay.example.com"));
    let facts = UpdateFacts::default();
    reduce(&mut state, UpdateEvent::CheckTimer, &facts);
    reduce(
        &mut state,
        UpdateEvent::CheckFinished {
            generation: 0,
            result: Ok(Some((
                "0.2.0".to_string(),
                "Prelay_0.2.0_x64-setup.exe".to_string(),
            ))),
        },
        &facts,
    );
    assert_eq!(state.status(&facts).phase, UpdatePhase::Downloading);

    let effects = reduce(
        &mut state,
        UpdateEvent::RelayChanged {
            relay_url: Some("https://relay.example.com".to_string()),
        },
        &facts,
    );

    assert!(effects.is_empty());
}

#[test]
fn status_reports_the_snooze_deadline() {
    let mut state = ready_state();
    let facts = UpdateFacts {
        now_millis: 1_000,
        ..UpdateFacts::default()
    };
    reduce(&mut state, UpdateEvent::Defer, &facts);

    assert_eq!(
        state.status(&facts).snoozed_until,
        Some(1_000 + SNOOZE_MILLIS)
    );
}

#[test]
fn startup_failure_is_visible_and_does_not_auto_install() {
    let mut state = ready_state();
    let facts = UpdateFacts {
        window_background: true,
        startup_failed: true,
        ..UpdateFacts::default()
    };

    assert_eq!(
        state.status(&facts).error_code.as_deref(),
        Some("client_update_startup_install_failed")
    );
    assert!(reduce(&mut state, UpdateEvent::Evaluate, &facts).is_empty());

    let visible = UpdateFacts {
        startup_failed: true,
        ..UpdateFacts::default()
    };
    assert!(reduce(&mut state, UpdateEvent::Evaluate, &visible).is_empty());
}
