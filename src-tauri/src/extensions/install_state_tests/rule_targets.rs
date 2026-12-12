use std::fs;

use prelay_protocol::{ExtensionArtifact, ExtensionKind};
use tempfile::tempdir;

use super::super::{
    host_state::{ExtensionHost, HostState, PluginState},
    install::install_prepared_bundle,
};
use super::{bundle, bundle_with_version, file};

#[test]
fn refuses_to_replace_an_unmanaged_rule_without_overwrite() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let target = home.join(".codex").join("AGENTS.md");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, "# Personal\n").unwrap();
    let rule = bundle(
        "development-rules",
        vec![ExtensionArtifact {
            kind: ExtensionKind::Rule,
            files: vec![file("AGENTS.md", "# Managed\n")],
        }],
    );

    let error = install_prepared_bundle(home, &rule, false).unwrap_err();
    assert_eq!(error.code(), "extension_target_unmanaged");
    assert_eq!(
        error
            .details
            .as_ref()
            .and_then(|details| details.get("kind"))
            .map(String::as_str),
        Some("rule")
    );
    assert_eq!(fs::read_to_string(&target).unwrap(), "# Personal\n");

    install_prepared_bundle(home, &rule, true).unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "# Managed\n");
    assert_eq!(
        fs::read_to_string(
            home.join(".prelay")
                .join("backups")
                .join("rules")
                .join("unmanaged")
                .join("AGENTS.md.previous")
        )
        .unwrap(),
        "# Personal\n"
    );
}

#[test]
fn takes_over_another_rule_package() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let target = home.join(".codex").join("AGENTS.md");
    let first = bundle(
        "development-rules",
        vec![ExtensionArtifact {
            kind: ExtensionKind::Rule,
            files: vec![file("AGENTS.md", "# First\n")],
        }],
    );
    let second = bundle(
        "personal-rules",
        vec![ExtensionArtifact {
            kind: ExtensionKind::Rule,
            files: vec![file("AGENTS.md", "# Second\n")],
        }],
    );
    install_prepared_bundle(home, &first, false).unwrap();

    let error = install_prepared_bundle(home, &second, false).unwrap_err();
    assert_eq!(error.code(), "extension_target_exists");
    let details = error
        .details
        .as_ref()
        .expect("rule ownership conflict must carry template details");
    assert_eq!(
        details.get("owner").map(String::as_str),
        Some("development-rules")
    );
    assert_eq!(fs::read_to_string(&target).unwrap(), "# First\n");

    install_prepared_bundle(home, &second, true).unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "# Second\n");
    assert_eq!(
        fs::read_to_string(
            home.join(".prelay")
                .join("backups")
                .join("rules")
                .join("development-rules")
                .join("AGENTS.md.previous")
        )
        .unwrap(),
        "# First\n"
    );

    let state = HostState::load(home, ExtensionHost::Codex).unwrap();
    let entry = state.rule_entry(&target).expect("规则记录应指向当前规则包");
    assert_eq!(entry.package, "personal-rules");
    assert_eq!(entry.state, PluginState::Installed);
}

#[test]
fn updates_a_modified_rule_without_confirmation() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let target = home.join(".codex").join("AGENTS.md");
    let first = bundle(
        "development-rules",
        vec![ExtensionArtifact {
            kind: ExtensionKind::Rule,
            files: vec![file("AGENTS.md", "# First\n")],
        }],
    );
    install_prepared_bundle(home, &first, false).unwrap();
    fs::write(&target, "# Edited locally\n").unwrap();

    let second = bundle_with_version(
        "development-rules",
        "v2.0.0",
        vec![ExtensionArtifact {
            kind: ExtensionKind::Rule,
            files: vec![file("AGENTS.md", "# Second\n")],
        }],
    );
    install_prepared_bundle(home, &second, false).unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "# Second\n");
}
