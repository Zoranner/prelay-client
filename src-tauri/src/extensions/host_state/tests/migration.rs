use serde_json::json;
use tempfile::tempdir;

use super::super::{
    ensure_migrated_locked, lock, ExtensionHost, HostState, PluginArtifact, PluginState,
};
use super::write;

#[test]
fn migrates_legacy_mcp_state_with_a_matching_fingerprint() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let host = ExtensionHost::Codex;
    write(
        &home.join(".codex").join("config.toml"),
        "[mcp_servers.demo]\ncommand = \"demo\"\nenabled = true\n",
    );
    write(
        &home.join(".codex").join(".prelay").join("mcp.json"),
        &serde_json::to_string(&json!({
            "demo": {
                "serverName": "demo",
                "version": "v1.0.0",
                "commitSha": "abc",
                "manifest": {
                    "name": "demo",
                    "transport": {
                        "type": "stdio",
                        "command": ["demo"],
                        "cwd": null,
                        "environment": {},
                        "enabled": true,
                        "timeoutMs": null
                    }
                }
            }
        }))
        .unwrap(),
    );

    let _lock = lock(home, host).unwrap();
    ensure_migrated_locked(home).unwrap();
    let state = HostState::load_locked(home, host).unwrap();
    let plugin = state.plugin("demo").unwrap();
    let artifact = plugin
        .artifacts
        .iter()
        .find_map(|artifact| match artifact {
            PluginArtifact::Mcp {
                server_name,
                manifest_hash,
                ..
            } => Some((server_name, manifest_hash)),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        crate::extensions::mcp::health(home, artifact.0, artifact.1).unwrap(),
        super::super::ArtifactHealth::Managed
    );
}

#[test]
fn marks_migration_partial_when_artifact_versions_disagree() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let host = ExtensionHost::Codex;
    write(
        &home.join(".prelay").join("extensions.json"),
        &serde_json::to_string(&json!({
            "demo": {
                "version": "v1.0.0",
                "commitSha": "abc",
                "targets": {"codexCli": {"skills": ["foo"]}}
            }
        }))
        .unwrap(),
    );
    write(
        &home.join(".agents").join(".prelay").join("skill.json"),
        &serde_json::to_string(&json!({
            "demo": {"version": "v2.0.0", "commitSha": "def", "skills": ["foo"]}
        }))
        .unwrap(),
    );

    let _lock = lock(home, host).unwrap();
    ensure_migrated_locked(home).unwrap();
    let state = HostState::load_locked(home, host).unwrap();

    assert_eq!(state.plugin("demo").unwrap().state, PluginState::Installing);
}
