use tokio::sync::oneshot;

use super::super::model::{InstallOutcome, PendingUpdate, UpdatePhase};
use super::reducer::{
    reduce, InstallSource, UpdateEffect, UpdateEvent, UpdateFacts, UpdateState, SNOOZE_MILLIS,
};

pub(super) fn pending() -> PendingUpdate {
    PendingUpdate {
        relay_url: "https://relay.example.com".to_string(),
        version: "0.2.0".to_string(),
        file_name: "Prelay_0.2.0_x64-setup.exe".to_string(),
        downloaded_at: 1,
        snoozed_until: None,
    }
}

pub(super) fn ready_state() -> UpdateState {
    let mut state = UpdateState::new();
    state.set_ready(pending());
    state
}

fn hidden_facts() -> UpdateFacts {
    UpdateFacts {
        window_background: true,
        ..UpdateFacts::default()
    }
}

fn armed_epoch(effects: &[UpdateEffect]) -> u64 {
    match effects {
        [UpdateEffect::ArmAutoInstall { epoch }] => *epoch,
        _ => panic!("expected a single auto install arm effect"),
    }
}

#[test]
fn visible_ready_prompts_once() {
    let mut state = ready_state();
    let facts = UpdateFacts::default();

    let effects = reduce(&mut state, UpdateEvent::Evaluate, &facts);
    assert!(matches!(
        effects.as_slice(),
        [UpdateEffect::Prompt { version }] if version == "0.2.0"
    ));

    let effects = reduce(&mut state, UpdateEvent::Evaluate, &facts);
    assert!(effects.is_empty());
}

#[test]
fn visible_ready_waits_until_the_update_can_be_installed() {
    for facts in [
        UpdateFacts {
            workspace_known: false,
            ..UpdateFacts::default()
        },
        UpdateFacts {
            workspace_dirty: true,
            ..UpdateFacts::default()
        },
        UpdateFacts {
            extension_idle: false,
            ..UpdateFacts::default()
        },
    ] {
        let mut state = ready_state();
        assert!(reduce(&mut state, UpdateEvent::Evaluate, &facts).is_empty());

        let effects = reduce(&mut state, UpdateEvent::Evaluate, &UpdateFacts::default());
        assert!(matches!(
            effects.as_slice(),
            [UpdateEffect::Prompt { version }] if version == "0.2.0"
        ));
    }
}

#[test]
fn hidden_ready_clean_installs_after_the_settle_delay() {
    let mut state = ready_state();
    let facts = hidden_facts();

    let effects = reduce(&mut state, UpdateEvent::Evaluate, &facts);
    let epoch = armed_epoch(&effects);
    assert!(reduce(&mut state, UpdateEvent::Evaluate, &facts).is_empty());

    let effects = reduce(
        &mut state,
        UpdateEvent::AutoInstallSettled { epoch },
        &facts,
    );
    assert!(matches!(
        effects.as_slice(),
        [UpdateEffect::TryInstall {
            source: InstallSource::Auto,
            relaunch_hidden: true,
            reply: None,
            ..
        }]
    ));
    assert_eq!(state.status(&facts).phase, UpdatePhase::Installing);

    let effects = reduce(
        &mut state,
        UpdateEvent::AutoInstallSettled { epoch },
        &facts,
    );
    assert!(effects.is_empty());
}

#[test]
fn showing_the_window_before_the_settle_cancels_the_auto_install() {
    let mut state = ready_state();
    let effects = reduce(&mut state, UpdateEvent::Evaluate, &hidden_facts());
    let epoch = armed_epoch(&effects);

    let effects = reduce(&mut state, UpdateEvent::Evaluate, &UpdateFacts::default());
    assert!(matches!(
        effects.as_slice(),
        [UpdateEffect::Prompt { version }] if version == "0.2.0"
    ));
    assert!(reduce(
        &mut state,
        UpdateEvent::AutoInstallSettled { epoch },
        &UpdateFacts::default()
    )
    .is_empty());
}

#[test]
fn stale_settle_does_not_install_after_the_condition_returns() {
    let mut state = ready_state();
    let first = armed_epoch(&reduce(&mut state, UpdateEvent::Evaluate, &hidden_facts()));

    let dirty = UpdateFacts {
        workspace_dirty: true,
        ..hidden_facts()
    };
    assert!(reduce(&mut state, UpdateEvent::Evaluate, &dirty).is_empty());

    let second = armed_epoch(&reduce(&mut state, UpdateEvent::Evaluate, &hidden_facts()));
    assert!(reduce(
        &mut state,
        UpdateEvent::AutoInstallSettled { epoch: first },
        &hidden_facts()
    )
    .is_empty());
    assert!(matches!(
        reduce(
            &mut state,
            UpdateEvent::AutoInstallSettled { epoch: second },
            &hidden_facts()
        )
        .as_slice(),
        [UpdateEffect::TryInstall {
            source: InstallSource::Auto,
            ..
        }]
    ));
}

#[test]
fn hidden_ready_waits_for_dirty_unknown_or_busy_state() {
    for facts in [
        UpdateFacts {
            window_background: true,
            workspace_dirty: true,
            ..UpdateFacts::default()
        },
        UpdateFacts {
            window_background: true,
            workspace_known: false,
            ..UpdateFacts::default()
        },
        UpdateFacts {
            window_background: true,
            extension_idle: false,
            ..UpdateFacts::default()
        },
        UpdateFacts {
            window_background: true,
            startup_failed: true,
            ..UpdateFacts::default()
        },
    ] {
        let mut state = ready_state();
        assert!(reduce(&mut state, UpdateEvent::Evaluate, &facts).is_empty());
    }
}

#[test]
fn manual_install_reports_dirty_and_busy() {
    let facts = UpdateFacts {
        workspace_dirty: true,
        ..UpdateFacts::default()
    };
    let mut state = ready_state();
    let (reply, mut response) = oneshot::channel();
    let effects = reduce(&mut state, UpdateEvent::ManualInstall { reply }, &facts);
    assert!(effects.is_empty());
    assert_eq!(response.try_recv().unwrap(), InstallOutcome::WorkspaceDirty);

    let facts = UpdateFacts {
        extension_idle: false,
        ..UpdateFacts::default()
    };
    let mut state = ready_state();
    let (reply, mut response) = oneshot::channel();
    let effects = reduce(&mut state, UpdateEvent::ManualInstall { reply }, &facts);
    assert!(effects.is_empty());
    assert_eq!(response.try_recv().unwrap(), InstallOutcome::ExtensionBusy);
}

#[test]
fn manual_install_clean_requests_foreground_install() {
    let mut state = ready_state();
    let facts = UpdateFacts::default();
    let (reply, _response) = oneshot::channel();

    let effects = reduce(&mut state, UpdateEvent::ManualInstall { reply }, &facts);
    assert!(matches!(
        effects.as_slice(),
        [UpdateEffect::TryInstall {
            source: InstallSource::Manual,
            relaunch_hidden: false,
            reply: Some(_),
            ..
        }]
    ));
    assert_eq!(state.status(&facts).phase, UpdatePhase::Installing);
}

#[test]
fn blocked_or_failed_install_returns_to_ready() {
    let mut state = ready_state();
    let facts = UpdateFacts::default();
    let (reply, _response) = oneshot::channel();
    reduce(&mut state, UpdateEvent::ManualInstall { reply }, &facts);

    reduce(&mut state, UpdateEvent::InstallBlocked, &facts);
    assert_eq!(state.status(&facts).phase, UpdatePhase::Ready);

    let (reply, _response) = oneshot::channel();
    reduce(&mut state, UpdateEvent::ManualInstall { reply }, &facts);
    reduce(
        &mut state,
        UpdateEvent::InstallFailed {
            code: "client_update_install_failed".to_string(),
            reply: None,
        },
        &facts,
    );
    assert_eq!(state.status(&facts).phase, UpdatePhase::Ready);
    assert_eq!(
        state.status(&facts).error_code.as_deref(),
        Some("client_update_install_failed")
    );
}

#[test]
fn relay_change_during_install_keeps_the_new_generation() {
    let mut state = ready_state();
    let facts = UpdateFacts::default();
    let (reply, _response) = oneshot::channel();
    reduce(&mut state, UpdateEvent::ManualInstall { reply }, &facts);
    assert_eq!(state.status(&facts).phase, UpdatePhase::Installing);

    reduce(
        &mut state,
        UpdateEvent::RelayChanged {
            relay_url: Some("https://other.example.com".to_string()),
        },
        &facts,
    );
    assert_eq!(state.status(&facts).phase, UpdatePhase::Checking);

    reduce(
        &mut state,
        UpdateEvent::InstallFailed {
            code: "client_update_install_failed".to_string(),
            reply: None,
        },
        &facts,
    );
    assert_eq!(state.status(&facts).phase, UpdatePhase::Checking);
    assert_eq!(state.status(&facts).error_code, None);
}

#[test]
fn manual_install_from_the_tray_relaunches_hidden() {
    let mut state = ready_state();
    let (reply, _response) = oneshot::channel();

    let effects = reduce(
        &mut state,
        UpdateEvent::ManualInstall { reply },
        &hidden_facts(),
    );
    assert!(matches!(
        effects.as_slice(),
        [UpdateEffect::TryInstall {
            source: InstallSource::Manual,
            relaunch_hidden: true,
            reply: Some(_),
            ..
        }]
    ));
}

#[test]
fn defer_snoozes_for_six_hours_and_blocks_the_visible_prompt() {
    let mut state = ready_state();
    let facts = UpdateFacts {
        now_millis: 1_000,
        ..UpdateFacts::default()
    };
    assert!(matches!(
        reduce(&mut state, UpdateEvent::Evaluate, &facts).as_slice(),
        [UpdateEffect::Prompt { .. }]
    ));

    let effects = reduce(&mut state, UpdateEvent::Defer, &facts);
    assert!(matches!(
        effects.as_slice(),
        [UpdateEffect::SavePending(pending)]
            if pending.snoozed_until == Some(1_000 + SNOOZE_MILLIS)
    ));
    assert!(reduce(&mut state, UpdateEvent::Evaluate, &facts).is_empty());

    let before_expiry = UpdateFacts {
        now_millis: 1_000 + SNOOZE_MILLIS - 1,
        ..UpdateFacts::default()
    };
    assert!(reduce(&mut state, UpdateEvent::Evaluate, &before_expiry).is_empty());

    let after_expiry = UpdateFacts {
        now_millis: 1_000 + SNOOZE_MILLIS,
        ..UpdateFacts::default()
    };
    assert!(matches!(
        reduce(&mut state, UpdateEvent::Evaluate, &after_expiry).as_slice(),
        [UpdateEffect::Prompt { .. }]
    ));
}

#[test]
fn snooze_does_not_block_the_hidden_auto_install() {
    let mut state = ready_state();
    let facts = UpdateFacts {
        now_millis: 1_000,
        ..UpdateFacts::default()
    };
    reduce(&mut state, UpdateEvent::Defer, &facts);

    let effects = reduce(
        &mut state,
        UpdateEvent::Evaluate,
        &UpdateFacts {
            now_millis: 2_000,
            ..hidden_facts()
        },
    );
    assert!(matches!(
        effects.as_slice(),
        [UpdateEffect::ArmAutoInstall { .. }]
    ));
}

#[test]
fn check_timer_requires_a_relay() {
    let mut state = UpdateState::new();
    let facts = UpdateFacts {
        relay_configured: false,
        ..UpdateFacts::default()
    };
    assert!(reduce(&mut state, UpdateEvent::CheckTimer, &facts).is_empty());

    let facts = UpdateFacts::default();
    let effects = reduce(&mut state, UpdateEvent::CheckTimer, &facts);
    assert!(matches!(
        effects.as_slice(),
        [UpdateEffect::StartCheck { generation: 0 }]
    ));
}

#[test]
fn stale_generation_is_ignored() {
    let mut state = ready_state();
    let facts = UpdateFacts::default();
    let effects = reduce(
        &mut state,
        UpdateEvent::CheckFinished {
            generation: 9,
            result: Ok(Some((
                "0.3.0".to_string(),
                "Prelay_0.3.0_x64-setup.exe".to_string(),
            ))),
        },
        &facts,
    );

    assert!(effects.is_empty());
    assert_eq!(
        state.status(&facts).phase,
        super::super::model::UpdatePhase::Ready
    );
}

#[test]
fn relay_change_clears_pending_and_starts_a_new_check() {
    let mut state = ready_state();
    let facts = UpdateFacts::default();
    let effects = reduce(
        &mut state,
        UpdateEvent::RelayChanged {
            relay_url: Some("https://other.example.com".to_string()),
        },
        &facts,
    );

    assert!(matches!(
        effects.as_slice(),
        [
            UpdateEffect::ClearPending,
            UpdateEffect::ClearCache(_),
            UpdateEffect::StartCheck { generation: 1 }
        ]
    ));
    assert_eq!(
        state.status(&facts).phase,
        super::super::model::UpdatePhase::Checking
    );
}
