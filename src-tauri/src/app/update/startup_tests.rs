use std::path::Path;

use prelay_protocol::ClientUpdateTarget;
use tempfile::tempdir;

use crate::relay::client::ClientError;

use super::{
    install::write_attempt_at,
    model::{now_millis, PendingUpdate},
    startup::{apply_pending_update_with, StartupOutcome},
    store,
};

const RELAY_URL: &str = "https://relay.example.com";

fn target() -> ClientUpdateTarget {
    ClientUpdateTarget {
        platform: "windows".to_string(),
        architecture: "x64".to_string(),
    }
}

fn pending(version: &str) -> PendingUpdate {
    PendingUpdate {
        relay_url: RELAY_URL.to_string(),
        version: version.to_string(),
        file_name: format!("Prelay_{version}_x64-setup.exe"),
        downloaded_at: 1,
        snoozed_until: None,
    }
}

fn write_valid_pending(app_data_dir: &Path, app_cache_dir: &Path, version: &str) -> PendingUpdate {
    let record = pending(version);
    store::save(app_data_dir, &record).unwrap();
    let installer = store::installer_path(
        app_cache_dir,
        &target(),
        RELAY_URL,
        &record.version,
        &record.file_name,
    )
    .unwrap();
    store::write_installer_with_metadata(
        &installer,
        RELAY_URL,
        &record.version,
        &record.file_name,
        b"installer",
    )
    .unwrap();
    record
}

#[test]
fn applies_valid_pending_and_forwards_hidden_restart() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    let record = write_valid_pending(&app_data_dir, &app_cache_dir, "0.2.0");
    let mut launched = None;

    let outcome = apply_pending_update_with(
        &app_data_dir,
        &app_cache_dir,
        "0.1.0",
        &target(),
        Some(RELAY_URL),
        true,
        |pending, relaunch_hidden| {
            launched = Some((pending.version.clone(), relaunch_hidden));
            Ok(())
        },
    );

    assert_eq!(outcome, StartupOutcome::Started);
    assert_eq!(launched, Some((record.version, true)));
}

#[test]
fn ignores_and_clears_invalid_pending() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    store::save(&app_data_dir, &pending("0.2.0")).unwrap();
    let mut called = false;

    let outcome = apply_pending_update_with(
        &app_data_dir,
        &app_cache_dir,
        "0.1.0",
        &target(),
        Some(RELAY_URL),
        false,
        |_, _| {
            called = true;
            Ok(())
        },
    );

    assert_eq!(outcome, StartupOutcome::NotApplicable);
    assert!(!called);
    assert_eq!(store::load(&app_data_dir), None);
}

#[test]
fn reports_launch_failure_without_clearing_pending() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    let record = write_valid_pending(&app_data_dir, &app_cache_dir, "0.2.0");

    let outcome = apply_pending_update_with(
        &app_data_dir,
        &app_cache_dir,
        "0.1.0",
        &target(),
        Some(RELAY_URL),
        true,
        |_, _| Err(ClientError::new("client_update_install_failed", "boom")),
    );

    assert_eq!(outcome, StartupOutcome::Failed);
    assert_eq!(store::load(&app_data_dir), Some(record));
}

#[test]
fn clears_invalid_pending_after_launch_rejection() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    write_valid_pending(&app_data_dir, &app_cache_dir, "0.2.0");

    let outcome = apply_pending_update_with(
        &app_data_dir,
        &app_cache_dir,
        "0.1.0",
        &target(),
        Some(RELAY_URL),
        true,
        |_, _| Err(ClientError::new("invalid_client_update", "bad package")),
    );

    assert_eq!(outcome, StartupOutcome::Failed);
    assert_eq!(store::load(&app_data_dir), None);
}

#[test]
fn no_pending_is_not_applicable() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    let mut called = false;

    let outcome = apply_pending_update_with(
        &app_data_dir,
        &app_cache_dir,
        "0.1.0",
        &target(),
        Some(RELAY_URL),
        false,
        |_, _| {
            called = true;
            Ok(())
        },
    );

    assert_eq!(outcome, StartupOutcome::NotApplicable);
    assert!(!called);
}

#[test]
fn ignores_pending_from_another_relay() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    write_valid_pending(&app_data_dir, &app_cache_dir, "0.2.0");
    let mut called = false;

    let outcome = apply_pending_update_with(
        &app_data_dir,
        &app_cache_dir,
        "0.1.0",
        &target(),
        Some("https://other.example.com"),
        false,
        |_, _| {
            called = true;
            Ok(())
        },
    );

    assert_eq!(outcome, StartupOutcome::NotApplicable);
    assert!(!called);
    assert!(store::load(&app_data_dir).is_none());
}

#[test]
fn suppresses_a_repeated_install_attempt_but_keeps_pending() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    let record = write_valid_pending(&app_data_dir, &app_cache_dir, "0.2.0");
    write_attempt_at(&app_data_dir, RELAY_URL, "0.2.0", now_millis()).unwrap();
    let mut called = false;

    let outcome = apply_pending_update_with(
        &app_data_dir,
        &app_cache_dir,
        "0.1.0",
        &target(),
        Some(RELAY_URL),
        true,
        |_, _| {
            called = true;
            Ok(())
        },
    );

    assert_eq!(outcome, StartupOutcome::Failed);
    assert!(!called);
    assert_eq!(store::load(&app_data_dir), Some(record));
}
