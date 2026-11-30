use std::fs;

use tempfile::tempdir;

use super::{save_user_settings, AgentSettings, CodexSettings};
use crate::extensions::{
    host_state::{
        hash_bytes, write_rules, ExtensionHost, HostState, PluginState, RuleEntry, RuleState,
    },
    rules,
};

#[test]
fn settings_save_does_not_write_or_clear_managed_rules() {
    let directory = tempdir().unwrap();
    let target = directory.path().join(".codex").join("AGENTS.md");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, "# Managed\n").unwrap();

    let mut rule_state = RuleState::default();
    rules::remember(
        &mut rule_state,
        &target,
        RuleEntry {
            package: "development-rules".to_string(),
            version: "v1.0.0".to_string(),
            commit_sha: "commit".to_string(),
            content_hash: hash_bytes(b"# Managed\n"),
            state: PluginState::Installed,
        },
    );
    write_rules(directory.path(), ExtensionHost::Codex, &rule_state).unwrap();

    save_user_settings(
        directory.path(),
        &AgentSettings::CodexCli(CodexSettings {
            rules: Some("user rule".to_string()),
            ..Default::default()
        }),
        None,
    )
    .unwrap();

    assert_eq!(fs::read_to_string(&target).unwrap(), "# Managed\n");
    let state = HostState::load(directory.path(), ExtensionHost::Codex).unwrap();
    let entry = state.rule_entry(&target).expect("managed rule must remain");
    assert_eq!(entry.package, "development-rules");
}

#[test]
fn default_settings_do_not_carry_a_rule_write() {
    assert!(CodexSettings::default().rules.is_none());
}
