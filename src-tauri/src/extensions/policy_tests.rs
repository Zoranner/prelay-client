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
    policy::{execute, plan},
};

fn skill_bundle_at(name: &str, tag: &str, commit: &str, skill: &str) -> ExtensionInstallBundle {
    ExtensionInstallBundle {
        name: name.to_string(),
        version: ExtensionVersion {
            tag: tag.to_string(),
            commit_sha: commit.to_string(),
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

pub(super) fn skill_bundle(name: &str, tag: &str, skill: &str) -> ExtensionInstallBundle {
    skill_bundle_at(name, tag, "abc", skill)
}

fn package_at(name: &str, tag: &str, commit: &str, policy: ExtensionPolicy) -> ExtensionPackage {
    ExtensionPackage {
        name: name.to_string(),
        repository: format!("https://example.test/agents/{name}"),
        commit_sha: commit.to_string(),
        version: tag.to_string(),
        catalog_kind: CatalogKind::Plugin,
        artifacts: Vec::new(),
        install_action: Default::default(),
        installed_clients: Vec::new(),
        policy,
        sync_phase: None,
    }
}

fn package(name: &str, tag: &str, policy: ExtensionPolicy) -> ExtensionPackage {
    package_at(name, tag, "abc", policy)
}

pub(super) fn skill_package(name: &str, tag: &str, policy: ExtensionPolicy) -> ExtensionPackage {
    skill_package_at(name, tag, "abc", policy)
}

fn skill_package_at(
    name: &str,
    tag: &str,
    commit: &str,
    policy: ExtensionPolicy,
) -> ExtensionPackage {
    let mut package = package_at(name, tag, commit, policy);
    package.artifacts = vec![ExtensionArtifactSummary {
        kind: ExtensionKind::Skill,
        file_count: 1,
    }];
    package
}

pub(super) fn skill_record(name: &str, state: PluginState, home: &std::path::Path) -> PluginRecord {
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
fn uninstalls_a_deprecated_package_in_installing_state() {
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
    assert_eq!(planned.auto_uninstall, vec!["old".to_string()]);

    let outcome = execute(home, &planned, &[AgentClient::CodexCli], &BTreeMap::new());
    assert_eq!(outcome.uninstalled, vec!["old".to_string()]);
    assert!(HostState::load(home, ExtensionHost::Codex)
        .unwrap()
        .plugin("old")
        .is_none());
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
    assert!(planned.auto_uninstall.is_empty());
    assert_eq!(planned.failures[0].code, "local_extensions_conflict");
}

#[test]
fn required_package_is_skipped_when_no_client_is_detected() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let packages = vec![package("must", "v1.0.0", ExtensionPolicy::Required)];

    let planned = plan(home, ExtensionHost::Codex, &packages, &[]).unwrap();
    assert!(planned.auto_install.is_empty());
    assert!(planned.auto_uninstall.is_empty());
    assert_eq!(planned.skip[0].reason, "no-client");
}

#[test]
fn required_hook_package_is_auto_installed() {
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
    assert_eq!(planned.auto_install.len(), 1);
    assert_eq!(planned.auto_install[0].policy, ExtensionPolicy::Required);
}

#[test]
fn deprecated_package_is_auto_uninstalled() {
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
    assert_eq!(planned.auto_uninstall, vec!["old".to_string()]);
    let outcome = execute(home, &planned, &clients, &BTreeMap::new());
    assert_eq!(outcome.uninstalled, vec!["old".to_string()]);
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

#[test]
fn updates_an_installed_normal_package() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    install_prepared_bundle(
        home,
        &skill_bundle("manual", "v1.0.0", "manual"),
        &clients,
        false,
    )
    .unwrap();
    let packages = vec![skill_package_at(
        "manual",
        "v1.1.0",
        "def",
        ExtensionPolicy::Normal,
    )];
    let bundles = BTreeMap::from([(
        "manual".to_string(),
        skill_bundle_at("manual", "v1.1.0", "def", "manual"),
    )]);

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    assert_eq!(planned.auto_install.len(), 1);
    let outcome = execute(home, &planned, &clients, &bundles);
    assert_eq!(outcome.installed, vec!["manual".to_string()]);
    assert_eq!(
        HostState::load(home, ExtensionHost::Codex)
            .unwrap()
            .plugin("manual")
            .unwrap()
            .version,
        "v1.1.0"
    );
}

#[test]
fn repairs_a_modified_required_skill() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    let packages = vec![skill_package("must", "v1.0.0", ExtensionPolicy::Required)];
    let bundles = BTreeMap::from([("must".to_string(), skill_bundle("must", "v1.0.0", "must"))]);
    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    execute(home, &planned, &clients, &bundles);
    let skill = home
        .join(".agents")
        .join("skills")
        .join("must")
        .join("SKILL.md");
    std::fs::write(&skill, "edited").unwrap();

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    assert_eq!(
        planned.auto_install.len(),
        1,
        "修改后的必装 Skill 应自动修复"
    );
    let outcome = execute(home, &planned, &clients, &bundles);
    assert_eq!(outcome.installed, vec!["must".to_string()]);
    assert_eq!(std::fs::read_to_string(&skill).unwrap(), "# Managed\n");
}

#[test]
fn repairs_a_modified_normal_skill() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    install_prepared_bundle(
        home,
        &skill_bundle("manual", "v1.0.0", "manual"),
        &clients,
        false,
    )
    .unwrap();
    let packages = vec![skill_package("manual", "v1.0.0", ExtensionPolicy::Normal)];
    let bundles = BTreeMap::from([(
        "manual".to_string(),
        skill_bundle("manual", "v1.0.0", "manual"),
    )]);
    let skill = home
        .join(".agents")
        .join("skills")
        .join("manual")
        .join("SKILL.md");
    std::fs::write(&skill, "edited").unwrap();

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    assert_eq!(planned.auto_install.len(), 1, "修改后的手动包应自动修复");
    let outcome = execute(home, &planned, &clients, &bundles);
    assert_eq!(outcome.installed, vec!["manual".to_string()]);
    assert_eq!(std::fs::read_to_string(&skill).unwrap(), "# Managed\n");
}

#[test]
fn required_install_overwrites_unmanaged_target() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    let target = home
        .join(".agents")
        .join("skills")
        .join("must")
        .join("SKILL.md");
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(&target, "user content").unwrap();
    let packages = vec![skill_package("must", "v1.0.0", ExtensionPolicy::Required)];
    let bundles = BTreeMap::from([("must".to_string(), skill_bundle("must", "v1.0.0", "must"))]);

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    assert_eq!(planned.auto_install.len(), 1);
    let outcome = execute(home, &planned, &clients, &bundles);
    assert_eq!(outcome.installed, vec!["must".to_string()]);
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "# Managed\n");
}

#[test]
fn required_install_does_not_take_over_another_package() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    install_prepared_bundle(
        home,
        &skill_bundle("other", "v1.0.0", "shared"),
        &clients,
        false,
    )
    .unwrap();
    let packages = vec![skill_package("must", "v1.0.0", ExtensionPolicy::Required)];
    let bundles = BTreeMap::from([("must".to_string(), skill_bundle("must", "v1.0.0", "shared"))]);

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    assert_eq!(planned.auto_install.len(), 1);
    let outcome = execute(home, &planned, &clients, &bundles);
    assert_eq!(outcome.failed[0].code, "extension_owned_by_other");
}

#[test]
fn reinstalls_a_required_package_in_removing_state() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    write_plugin(
        home,
        ExtensionHost::Codex,
        &skill_record("must", PluginState::Removing, home),
    )
    .unwrap();
    let packages = vec![skill_package("must", "v1.0.0", ExtensionPolicy::Required)];
    let bundles = BTreeMap::from([("must".to_string(), skill_bundle("must", "v1.0.0", "must"))]);

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    assert_eq!(planned.auto_install.len(), 1);
    let outcome = execute(home, &planned, &clients, &bundles);
    assert_eq!(outcome.installed, vec!["must".to_string()]);
    assert_eq!(
        HostState::load(home, ExtensionHost::Codex)
            .unwrap()
            .plugin("must")
            .unwrap()
            .state,
        PluginState::Installed
    );
}

#[test]
fn readonly_state_reports_failure_instead_of_installing() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let mut record = skill_record("must", PluginState::Installed, home);
    record.schema_version = PLUGIN_SCHEMA_VERSION + 1;
    write_plugin(home, ExtensionHost::Codex, &record).unwrap();
    let packages = vec![skill_package("must", "v1.0.0", ExtensionPolicy::Required)];

    let planned = plan(
        home,
        ExtensionHost::Codex,
        &packages,
        &[AgentClient::CodexCli],
    )
    .unwrap();
    assert!(planned.auto_install.is_empty());
    assert_eq!(planned.failures[0].code, "local_extensions_readonly");
}
