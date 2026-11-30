use std::collections::BTreeMap;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use prelay_protocol::{
    CatalogKind, ExtensionArtifact, ExtensionArtifactSummary, ExtensionFile,
    ExtensionInstallBundle, ExtensionKind, ExtensionPolicy, ExtensionVersion,
};
use tempfile::tempdir;

use crate::agents::AgentClient;

use super::{
    host_state::{
        normalize_path, write_plugin, ExtensionHost, HostState, PluginArtifact, PluginRecord,
        PluginState, PLUGIN_SCHEMA_VERSION,
    },
    install::install_prepared_bundle,
    model::ExtensionPackage,
    policy::{execute, plan, PolicyPendingAction},
    uninstall::uninstall_plugin,
};

fn skill_bundle(name: &str, tag: &str, skill: &str) -> ExtensionInstallBundle {
    ExtensionInstallBundle {
        name: name.to_string(),
        version: ExtensionVersion {
            tag: tag.to_string(),
            commit_sha: "abc".to_string(),
            updated_at: "2026-11-27T00:00:00Z".to_string(),
        },
        artifacts: vec![ExtensionArtifact {
            kind: ExtensionKind::Skill,
            files: vec![ExtensionFile {
                path: format!("skills/{skill}/SKILL.md"),
                content_base64: BASE64.encode("# Managed\n"),
            }],
        }],
    }
}

fn package(name: &str, tag: &str, policy: ExtensionPolicy) -> ExtensionPackage {
    ExtensionPackage {
        name: name.to_string(),
        repository: format!("https://example.test/agents/{name}"),
        commit_sha: "abc".to_string(),
        version: tag.to_string(),
        catalog_kind: CatalogKind::Plugin,
        artifacts: Vec::new(),
        install_action: Default::default(),
        installed_clients: Vec::new(),
        policy,
    }
}

fn skill_package(name: &str, tag: &str, policy: ExtensionPolicy) -> ExtensionPackage {
    let mut package = package(name, tag, policy);
    package.artifacts = vec![ExtensionArtifactSummary {
        kind: ExtensionKind::Skill,
        file_count: 1,
    }];
    package
}

fn skill_record(name: &str, state: PluginState, home: &std::path::Path) -> PluginRecord {
    PluginRecord {
        schema_version: PLUGIN_SCHEMA_VERSION,
        name: name.to_string(),
        version: "v1.0.0".to_string(),
        commit_sha: "abc".to_string(),
        state,
        artifacts: vec![PluginArtifact::Skill {
            target: normalize_path(&home.join(".agents").join("skills")),
            names: vec!["shared".to_string()],
            files: Vec::new(),
        }],
    }
}

#[test]
fn reports_an_installing_deprecated_package_instead_of_removing_it() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    write_plugin(
        home,
        ExtensionHost::Codex,
        &skill_record("old", PluginState::Installing, home),
    )
    .unwrap();
    let packages = vec![package("old", "v1.0.0", ExtensionPolicy::Deprecated)];

    let planned = plan(
        home,
        ExtensionHost::Codex,
        &packages,
        &[AgentClient::CodexCli],
    )
    .unwrap();
    assert!(planned.pending_uninstall.is_empty());
    assert_eq!(planned.failures[0].code, "local_extensions_error");
}

#[test]
fn reports_a_deprecated_package_with_conflicting_ownership() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    write_plugin(
        home,
        ExtensionHost::Codex,
        &skill_record("old", PluginState::Installed, home),
    )
    .unwrap();
    write_plugin(
        home,
        ExtensionHost::Codex,
        &skill_record("other", PluginState::Installed, home),
    )
    .unwrap();
    let packages = vec![package("old", "v1.0.0", ExtensionPolicy::Deprecated)];

    let planned = plan(
        home,
        ExtensionHost::Codex,
        &packages,
        &[AgentClient::CodexCli],
    )
    .unwrap();
    assert!(planned.pending_uninstall.is_empty());
    assert_eq!(planned.failures[0].code, "local_extensions_conflict");
}

#[test]
fn required_package_is_skipped_when_no_client_is_detected() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let packages = vec![package("must", "v1.0.0", ExtensionPolicy::Required)];

    let planned = plan(home, ExtensionHost::Codex, &packages, &[]).unwrap();
    assert!(planned.auto_install.is_empty());
    assert!(planned.pending_install.is_empty());
    assert_eq!(planned.skip[0].reason, "no-client");
}

#[test]
fn required_hook_package_requires_confirmation() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    let mut hook_package = skill_package("must", "v1.0.0", ExtensionPolicy::Required);
    hook_package.artifacts = vec![ExtensionArtifactSummary {
        kind: ExtensionKind::Hook,
        file_count: 1,
    }];
    let packages = vec![hook_package];
    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    assert!(planned.auto_install.is_empty());
    assert_eq!(planned.pending_install.len(), 1);

    let outcome = execute(home, &planned, &clients, &BTreeMap::new());
    assert!(outcome.installed.is_empty());
    assert_eq!(outcome.pending.len(), 1);
    assert!(matches!(
        outcome.pending[0].action,
        PolicyPendingAction::Install
    ));
    assert!(!home.join(".codex").join("hooks.json").exists());
}

#[test]
fn deprecated_package_is_pending_until_confirmed() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    install_prepared_bundle(
        home,
        &skill_bundle("old", "v1.0.0", "shared"),
        &clients,
        false,
    )
    .unwrap();
    let packages = vec![skill_package("old", "v1.0.0", ExtensionPolicy::Deprecated)];

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    assert_eq!(planned.pending_uninstall.len(), 1);
    assert_eq!(planned.pending_uninstall[0].name, "old");
    let outcome = execute(home, &planned, &clients, &BTreeMap::new());
    assert!(outcome.installed.is_empty());
    assert_eq!(outcome.pending.len(), 1);
    assert!(matches!(
        outcome.pending[0].action,
        PolicyPendingAction::Uninstall
    ));
    assert!(HostState::load(home, ExtensionHost::Codex)
        .unwrap()
        .plugin("old")
        .is_some());

    uninstall_plugin(home, ExtensionHost::Codex, "old").unwrap();
    assert!(HostState::load(home, ExtensionHost::Codex)
        .unwrap()
        .plugin("old")
        .is_none());
}

#[test]
fn installs_missing_and_skips_up_to_date_required_packages() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    let packages = vec![skill_package("must", "v1.0.0", ExtensionPolicy::Required)];
    let bundles = BTreeMap::from([("must".to_string(), skill_bundle("must", "v1.0.0", "must"))]);

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    assert_eq!(planned.auto_install.len(), 1);
    let outcome = execute(home, &planned, &clients, &bundles);
    assert_eq!(outcome.installed, vec!["must".to_string()]);

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    assert!(planned.auto_install.is_empty());
    assert!(planned.pending_install.is_empty());
    assert_eq!(planned.skip[0].name, "must");
    assert_eq!(planned.skip[0].reason, "up-to-date");
}

#[test]
fn repairs_a_required_package_whose_artifact_was_removed() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    let packages = vec![skill_package("must", "v1.0.0", ExtensionPolicy::Required)];
    let bundles = BTreeMap::from([("must".to_string(), skill_bundle("must", "v1.0.0", "must"))]);
    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    execute(home, &planned, &clients, &bundles);
    std::fs::remove_dir_all(home.join(".agents").join("skills").join("must")).unwrap();

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    assert_eq!(planned.auto_install.len(), 1, "缺失制品应触发补装");
}
