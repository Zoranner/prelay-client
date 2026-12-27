use crate::relay::client::ClientError;

use super::runner::{decide_install, update_unavailable, InstallDecision};

#[test]
fn installs_when_no_desktop_installation_exists() {
    assert_eq!(
        decide_install(None, false, "26.1.0", false).unwrap(),
        InstallDecision::Install
    );
}

#[test]
fn skips_when_only_an_appmodel_package_exists() {
    assert_eq!(
        decide_install(None, true, "26.1.0", false).unwrap(),
        InstallDecision::SkipManagedMsix
    );
}

#[test]
fn compares_three_part_versions_and_replaces_legacy_versions() {
    assert_eq!(
        decide_install(Some("26.1.0"), false, "26.1.1", false).unwrap(),
        InstallDecision::Install
    );
    assert_eq!(
        decide_install(Some("26.1.1"), false, "26.1.1", false).unwrap(),
        InstallDecision::UpToDate
    );
    assert_eq!(
        decide_install(Some("26.2.0"), false, "26.1.9", false).unwrap(),
        InstallDecision::UpToDate
    );
    assert_eq!(
        decide_install(Some("26.1212.2500.0+k1225"), false, "26.1.0", false).unwrap(),
        InstallDecision::Install
    );
}

#[test]
fn defers_when_any_process_is_inside_the_install_directory() {
    assert_eq!(
        decide_install(Some("26.1.0"), false, "26.1.1", true).unwrap(),
        InstallDecision::Deferred
    );
}

#[test]
fn rejects_an_invalid_remote_version() {
    let error = decide_install(None, false, "26.1", false).unwrap_err();
    assert_eq!(error.code(), "agent_update_invalid");
}

#[test]
fn treats_an_old_server_route_miss_as_an_unavailable_update() {
    assert!(update_unavailable(&ClientError::new(
        "agent_update_unavailable",
        "missing"
    )));
    assert!(update_unavailable(&ClientError::new(
        "not_found",
        "missing"
    )));
    assert!(!update_unavailable(&ClientError::new(
        "network_error",
        "offline"
    )));
}
