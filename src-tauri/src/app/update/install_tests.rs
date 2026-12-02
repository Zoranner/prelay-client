use std::{ffi::OsString, path::PathBuf};

use tempfile::tempdir;

use super::{
    install::{attempt_in_progress, clear_attempt, installer_launch, write_attempt_at},
    model::now_millis,
};

const RELAY_URL: &str = "https://relay.example.com";

#[test]
fn launches_nsis_installers_silently_and_restarts_the_client() {
    let installer = PathBuf::from("cache/updates/windows/x64/0.2.0/Prelay_0.2.0_x64-setup.exe");

    let launch = installer_launch(&installer).unwrap();

    assert_eq!(launch.executable, installer);
    assert_eq!(
        launch.arguments,
        vec![OsString::from("/S"), OsString::from("/R")]
    );
}

#[test]
fn rejects_msi_installers() {
    let installer = PathBuf::from("cache/updates/windows/x64/0.2.0/Prelay_0.2.0_x64.msi");

    assert!(installer_launch(&installer).is_err());
}

#[test]
fn rejects_plain_executables_that_are_not_nsis_setup_packages() {
    let installer = PathBuf::from("cache/updates/windows/x64/0.2.0/Prelay_0.2.0_x64.exe");

    assert!(installer_launch(&installer).is_err());
}

#[test]
fn attempt_marker_matches_only_a_recent_install_for_the_same_version() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path();
    let now = now_millis();

    write_attempt_at(app_data_dir, RELAY_URL, "0.2.0", now).unwrap();
    assert!(attempt_in_progress(app_data_dir, RELAY_URL, "0.2.0"));
    assert!(!attempt_in_progress(app_data_dir, RELAY_URL, "0.1.0"));
    assert!(!attempt_in_progress(
        app_data_dir,
        "https://other.example.com",
        "0.2.0"
    ));

    write_attempt_at(app_data_dir, RELAY_URL, "0.2.0", now - 11 * 60 * 1000).unwrap();
    assert!(!attempt_in_progress(app_data_dir, RELAY_URL, "0.2.0"));
    clear_attempt(app_data_dir);
    assert!(!attempt_in_progress(app_data_dir, RELAY_URL, "0.2.0"));
}
