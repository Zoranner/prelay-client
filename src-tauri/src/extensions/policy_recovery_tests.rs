use std::collections::BTreeMap;

use prelay_protocol::ExtensionPolicy;
use tempfile::tempdir;

use crate::agents::AgentClient;

use super::{
    host_state::{write_plugin, ExtensionHost, HostState, PluginState},
    policy::{execute, plan},
    policy_tests::{skill_bundle, skill_package, skill_record},
};

#[test]
fn finishes_removing_a_normal_package_instead_of_reinstalling() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    write_plugin(
        home,
        ExtensionHost::Codex,
        &skill_record("normal", PluginState::Removing, home),
    )
    .unwrap();
    let packages = vec![skill_package("normal", "v1.0.0", ExtensionPolicy::Normal)];
    let bundles = BTreeMap::from([(
        "normal".to_string(),
        skill_bundle("normal", "v1.0.0", "shared"),
    )]);

    let planned = plan(
        home,
        ExtensionHost::Codex,
        &packages,
        &[AgentClient::CodexCli],
    )
    .unwrap();
    assert_eq!(planned.auto_uninstall, vec!["normal".to_string()]);
    assert!(planned.auto_install.is_empty());

    let outcome = execute(home, &planned, &[AgentClient::CodexCli], &bundles);
    assert_eq!(outcome.uninstalled, vec!["normal".to_string()]);
    assert!(HostState::load(home, ExtensionHost::Codex)
        .unwrap()
        .plugin("normal")
        .is_none());
}

#[test]
fn finishes_removing_a_record_that_left_the_catalog() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    write_plugin(
        home,
        ExtensionHost::Codex,
        &skill_record("orphan", PluginState::Removing, home),
    )
    .unwrap();

    let planned = plan(home, ExtensionHost::Codex, &[], &[AgentClient::CodexCli]).unwrap();
    assert_eq!(planned.auto_uninstall, vec!["orphan".to_string()]);

    let outcome = execute(home, &planned, &[AgentClient::CodexCli], &BTreeMap::new());
    assert_eq!(outcome.uninstalled, vec!["orphan".to_string()]);
    assert!(HostState::load(home, ExtensionHost::Codex)
        .unwrap()
        .plugin("orphan")
        .is_none());
}
