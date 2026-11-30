use std::fs;

use prelay_protocol::{ExtensionArtifact, ExtensionKind};
use serde_json::json;
use tempfile::tempdir;

use crate::agents::AgentClient;

use super::super::install::install_prepared_bundle;
use super::{bundle, bundle_with_version, file};

#[test]
fn modified_mcp_requires_explicit_overwrite_on_reinstall() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let manifest = json!({
        "name": "filesystem",
        "transport": {
            "type": "stdio",
            "command": ["uvx", "mcp-server-filesystem"],
            "cwd": null,
            "environment": {},
            "enabled": true,
            "timeoutMs": null
        }
    })
    .to_string();
    let demo = bundle(
        "demo",
        vec![ExtensionArtifact {
            kind: ExtensionKind::Mcp,
            files: vec![file("server.json", &manifest)],
        }],
    );
    install_prepared_bundle(home, &demo, &[AgentClient::CodexCli], false).unwrap();

    let config_path = home.join(".codex").join("config.toml");
    let config = fs::read_to_string(&config_path).unwrap();
    fs::write(&config_path, config.replace("uvx", "other")).unwrap();

    let error = install_prepared_bundle(home, &demo, &[AgentClient::CodexCli], false).unwrap_err();
    assert_eq!(error.code(), "extension_target_exists");
    assert!(error.message.contains("filesystem"));
    assert!(fs::read_to_string(&config_path).unwrap().contains("other"));

    install_prepared_bundle(home, &demo, &[AgentClient::CodexCli], true).unwrap();
    let config = fs::read_to_string(&config_path).unwrap();
    assert!(config.contains("uvx"));
    assert!(!config.contains("other"));
}

#[test]
fn update_does_not_remove_a_user_modified_mcp_entry() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let mcp_manifest = json!({
        "name": "filesystem",
        "transport": {
            "type": "stdio",
            "command": ["uvx", "mcp-server-filesystem"],
            "cwd": null,
            "environment": {},
            "enabled": true,
            "timeoutMs": null
        }
    })
    .to_string();
    let first = bundle(
        "demo",
        vec![
            ExtensionArtifact {
                kind: ExtensionKind::Skill,
                files: vec![file("skills/foo/SKILL.md", "# Foo\n")],
            },
            ExtensionArtifact {
                kind: ExtensionKind::Mcp,
                files: vec![file("server.json", &mcp_manifest)],
            },
        ],
    );
    install_prepared_bundle(home, &first, &[AgentClient::CodexCli], false).unwrap();

    let config_path = home.join(".codex").join("config.toml");
    let config = fs::read_to_string(&config_path).unwrap();
    fs::write(&config_path, config.replace("uvx", "other")).unwrap();

    let second = bundle_with_version(
        "demo",
        "v2.0.0",
        vec![ExtensionArtifact {
            kind: ExtensionKind::Skill,
            files: vec![file("skills/foo/SKILL.md", "# Foo v2\n")],
        }],
    );
    let error =
        install_prepared_bundle(home, &second, &[AgentClient::CodexCli], false).unwrap_err();
    assert_eq!(error.code(), "extension_content_modified");
    assert!(fs::read_to_string(&config_path)
        .unwrap()
        .contains("[mcp_servers.filesystem]"));
    assert_eq!(
        fs::read_to_string(
            home.join(".agents")
                .join("skills")
                .join("foo")
                .join("SKILL.md")
        )
        .unwrap(),
        "# Foo\n"
    );
}
