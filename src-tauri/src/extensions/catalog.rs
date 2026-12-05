use std::path::Path;

use prelay_protocol::{
    CatalogKind, ExtensionArtifactSummary, ExtensionInstallBundle, ExtensionKind, ExtensionPolicy,
    ExtensionSummary,
};

use super::{
    host_state::{ArtifactHealth, ExtensionHost, HostState, PluginState},
    install::{install_prepared_bundle, validate_package_bundle},
    model::{ExtensionCatalogSnapshot, ExtensionInstallAction, ExtensionPackage},
    rules,
};
use crate::{
    agents::{agent_rule_targets_with_clients, AgentClient},
    identity::registration::authenticated_api,
    relay::client::ClientError,
    NativeState,
};

pub async fn list_extensions(
    home: &Path,
    state: &NativeState,
    catalog_kind: CatalogKind,
) -> Result<ExtensionCatalogSnapshot, ClientError> {
    let summaries = {
        let client = authenticated_api(state).await?;
        load_summaries(&client, catalog_kind).await?
    };
    let mut packages = packages_from_summaries(summaries, catalog_kind);
    let clients = crate::agents::installed_agent_clients();
    let host = ExtensionHost::from_clients(&clients).unwrap_or(ExtensionHost::Codex);
    let host_state = HostState::load(home, host)?;
    for package in &mut packages {
        let (action, installed) = match package.catalog_kind {
            CatalogKind::Rule => rule_status(home, &host_state, &clients, package)?,
            CatalogKind::Plugin => plugin_status(&host_state, &clients, package),
        };
        package.install_action = action;
        package.installed_clients = installed;
        package.sync_phase = state.extension_sync.phase(&package.name);
    }
    Ok(ExtensionCatalogSnapshot { packages })
}

pub(crate) fn packages_from_summaries(
    summaries: Vec<ExtensionSummary>,
    catalog_kind: CatalogKind,
) -> Vec<ExtensionPackage> {
    summaries
        .into_iter()
        .filter(|summary| summary.policy != ExtensionPolicy::Deprecated)
        .map(|summary| ExtensionPackage {
            name: summary.name,
            repository: summary.repository,
            commit_sha: summary.latest.commit_sha,
            version: summary.latest.tag,
            catalog_kind: summary.catalog_kind.unwrap_or(catalog_kind),
            artifacts: summary.artifacts,
            install_action: ExtensionInstallAction::Install,
            installed_clients: Vec::new(),
            policy: summary.policy,
            sync_phase: None,
        })
        .collect()
}

pub(crate) async fn load_summaries(
    client: &crate::relay::client::ApiClient<'_>,
    catalog_kind: CatalogKind,
) -> Result<Vec<ExtensionSummary>, ClientError> {
    match catalog_kind {
        CatalogKind::Rule => client.get("/api/extensions/rules").await,
        CatalogKind::Plugin => match client.get("/api/extensions/plugins").await {
            Ok(summaries) => Ok(summaries),
            Err(error) if error.code() == "not_found" => {
                let mut summaries: Vec<ExtensionSummary> =
                    client.get("/api/extensions/skills").await?;
                let mcp: Vec<ExtensionSummary> = client.get("/api/extensions/mcp").await?;
                for summary in &mut summaries {
                    summary.catalog_kind = Some(CatalogKind::Plugin);
                    summary.artifacts = vec![ExtensionArtifactSummary {
                        kind: ExtensionKind::Skill,
                        file_count: 0,
                    }];
                }
                for mut summary in mcp {
                    summary.catalog_kind = Some(CatalogKind::Plugin);
                    summary.artifacts = vec![ExtensionArtifactSummary {
                        kind: ExtensionKind::Mcp,
                        file_count: 0,
                    }];
                    summaries.push(summary);
                }
                Ok(summaries)
            }
            Err(error) => Err(error),
        },
    }
}

pub async fn read_extension_readme(
    state: &NativeState,
    package: &ExtensionPackage,
) -> Result<String, ClientError> {
    let client = authenticated_api(state).await?;
    let bytes = client
        .get_bytes(&format!(
            "/api/extensions/{}/versions/{}/readme",
            package.name, package.version
        ))
        .await?;
    String::from_utf8(bytes)
        .map_err(|_| ClientError::new("invalid_response", "extension README is not UTF-8"))
}

/// 规则包跟随目录自动更新；插件的更新由对账统一处理。
pub async fn update_all_rules(
    home: &Path,
    state: &NativeState,
) -> Result<super::model::ExtensionInstallResult, ClientError> {
    let mut catalog = list_extensions(home, state, CatalogKind::Rule).await?;
    catalog.packages.retain(|package| {
        matches!(
            package.install_action,
            ExtensionInstallAction::Update | ExtensionInstallAction::Partial
        )
    });
    if catalog.packages.is_empty() {
        return Ok(super::model::ExtensionInstallResult {
            message: "没有可更新扩展。".to_string(),
            review: Vec::new(),
            warning: None,
        });
    }

    let updated = catalog.packages.len();
    let mut warnings = Vec::new();
    for package in catalog.packages {
        let bundle: ExtensionInstallBundle = {
            let client = authenticated_api(state).await?;
            client
                .get(&format!(
                    "/api/extensions/{}/versions/{}/install",
                    package.name, package.version
                ))
                .await?
        };
        validate_package_bundle(&package, &bundle)?;
        let outcome = install_prepared_bundle(home, &bundle, &package.installed_clients, true)?;
        if let Some(warning) = outcome.trust_warning {
            warnings.push(warning);
        }
    }
    Ok(super::model::ExtensionInstallResult {
        message: format!("已更新 {updated} 个扩展。"),
        review: Vec::new(),
        warning: (!warnings.is_empty()).then(|| warnings.join(" ")),
    })
}

/// 插件只分未安装和已安装；损坏与版本落后由对账修复，不在列表里另立状态。
fn plugin_status(
    state: &HostState,
    clients: &[AgentClient],
    package: &ExtensionPackage,
) -> (ExtensionInstallAction, Vec<AgentClient>) {
    let Some(record) = state.plugin(&package.name) else {
        return (ExtensionInstallAction::Install, Vec::new());
    };
    if record.state != PluginState::Installed {
        return (ExtensionInstallAction::Install, Vec::new());
    }
    (ExtensionInstallAction::Installed, clients.to_vec())
}

fn rule_status(
    home: &Path,
    state: &HostState,
    clients: &[AgentClient],
    package: &ExtensionPackage,
) -> Result<(ExtensionInstallAction, Vec<AgentClient>), ClientError> {
    let targets = agent_rule_targets_with_clients(clients, home);
    let mut installed = Vec::new();
    let mut affected = Vec::new();
    let mut switchable = false;
    let mut action = ExtensionInstallAction::Install;
    for (client, target) in targets {
        let Some(entry) = state.rule_entry(&target) else {
            continue;
        };
        // 目标已由另一个规则包占用：安装本包即接管该目标。
        if entry.package != package.name {
            switchable = true;
            continue;
        }
        affected.push(client);
        if entry.state != PluginState::Installed {
            action = ExtensionInstallAction::Partial;
            continue;
        }
        if rules::health(&target, entry) != ArtifactHealth::Managed {
            action = ExtensionInstallAction::Partial;
            continue;
        }
        if entry.version != package.version || entry.commit_sha != package.commit_sha {
            action = ExtensionInstallAction::Update;
            installed.push(client);
            continue;
        }
        installed.push(client);
    }
    if action == ExtensionInstallAction::Partial {
        return Ok((action, affected));
    }
    if action == ExtensionInstallAction::Install {
        if !installed.is_empty() {
            action = ExtensionInstallAction::Installed;
        } else if switchable {
            action = ExtensionInstallAction::Switch;
        }
    }
    Ok((action, installed))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use prelay_protocol::CatalogKind;
    use tempfile::tempdir;

    use super::*;
    use crate::{
        agents::AgentClient,
        extensions::{
            host_state::{
                hash_bytes, normalize_path, write_plugin, write_rules, PluginArtifact,
                PluginRecord, PluginState, RuleEntry, RuleState, PLUGIN_SCHEMA_VERSION,
            },
            model::{ExtensionInstallAction, ExtensionPackage},
        },
    };

    fn rule_package(name: &str) -> ExtensionPackage {
        ExtensionPackage {
            name: name.to_string(),
            repository: "https://example.com/rules.git".to_string(),
            commit_sha: "abc".to_string(),
            version: "v1.0.0".to_string(),
            catalog_kind: CatalogKind::Rule,
            artifacts: Vec::new(),
            install_action: ExtensionInstallAction::Install,
            installed_clients: Vec::new(),
            policy: ExtensionPolicy::Normal,
            sync_phase: None,
        }
    }

    #[test]
    fn display_projection_drops_deprecated_packages_and_keeps_policy() {
        use prelay_protocol::ExtensionVersion;

        let summary = |name: &str, policy: ExtensionPolicy| ExtensionSummary {
            name: name.to_string(),
            repository: format!("https://example.test/agents/{name}"),
            latest: ExtensionVersion {
                tag: "v1.0.0".to_string(),
                commit_sha: "a".repeat(40),
                updated_at: "2026-11-27T00:00:00Z".to_string(),
            },
            catalog_kind: Some(CatalogKind::Plugin),
            artifacts: Vec::new(),
            policy,
        };

        let packages = packages_from_summaries(
            vec![
                summary("keep", ExtensionPolicy::Normal),
                summary("must", ExtensionPolicy::Required),
                summary("gone", ExtensionPolicy::Deprecated),
            ],
            CatalogKind::Plugin,
        );

        assert_eq!(
            packages
                .iter()
                .map(|package| package.name.as_str())
                .collect::<Vec<_>>(),
            vec!["keep", "must"]
        );
        assert_eq!(packages[1].policy, ExtensionPolicy::Required);
    }

    #[test]
    fn plugin_projection_reports_installed_when_the_catalog_moved_ahead() {
        let directory = tempdir().unwrap();
        let home = directory.path();
        let record = PluginRecord {
            schema_version: PLUGIN_SCHEMA_VERSION,
            name: "kept".to_string(),
            version: "v0.9.0".to_string(),
            commit_sha: "abc".to_string(),
            state: PluginState::Installed,
            artifacts: vec![PluginArtifact::Skill {
                target: normalize_path(&home.join(".agents").join("skills")),
                names: vec!["kept".to_string()],
                files: Vec::new(),
            }],
        };
        write_plugin(home, ExtensionHost::Codex, &record).unwrap();
        let state = HostState::load(home, ExtensionHost::Codex).unwrap();
        let mut package = rule_package("kept");
        package.catalog_kind = CatalogKind::Plugin;
        package.version = "v1.0.0".to_string();
        let clients = [AgentClient::CodexCli];

        let (action, installed) = plugin_status(&state, &clients, &package);

        assert_eq!(action, ExtensionInstallAction::Installed);
        assert_eq!(installed, clients.to_vec());
    }

    #[test]
    fn another_rule_package_offers_a_switch() {
        let directory = tempdir().unwrap();
        let home = directory.path();
        let target = home.join(".codex").join("AGENTS.md");
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, "# Alpha\n").unwrap();
        let mut rules = RuleState::default();
        rules.targets.insert(
            normalize_path(&target),
            RuleEntry {
                package: "alpha".to_string(),
                version: "v1.0.0".to_string(),
                commit_sha: "abc".to_string(),
                content_hash: hash_bytes(b"# Alpha\n"),
                state: PluginState::Installed,
            },
        );
        write_rules(home, ExtensionHost::Codex, &rules).unwrap();
        let state = HostState::load(home, ExtensionHost::Codex).unwrap();
        let clients = [AgentClient::CodexCli];

        let (action, installed) =
            rule_status(home, &state, &clients, &rule_package("beta")).unwrap();
        assert_eq!(action, ExtensionInstallAction::Switch);
        assert!(installed.is_empty());

        let (action, installed) =
            rule_status(home, &state, &clients, &rule_package("alpha")).unwrap();
        assert_eq!(action, ExtensionInstallAction::Installed);
        assert_eq!(installed, clients.to_vec());
    }

    #[test]
    fn an_outdated_rule_reports_update() {
        let directory = tempdir().unwrap();
        let home = directory.path();
        let target = home.join(".codex").join("AGENTS.md");
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, "# Alpha\n").unwrap();
        let mut rules = RuleState::default();
        rules.targets.insert(
            normalize_path(&target),
            RuleEntry {
                package: "alpha".to_string(),
                version: "v0.9.0".to_string(),
                commit_sha: "abc".to_string(),
                content_hash: hash_bytes(b"# Alpha\n"),
                state: PluginState::Installed,
            },
        );
        write_rules(home, ExtensionHost::Codex, &rules).unwrap();
        let state = HostState::load(home, ExtensionHost::Codex).unwrap();
        let clients = [AgentClient::CodexCli];

        let (action, installed) =
            rule_status(home, &state, &clients, &rule_package("alpha")).unwrap();

        assert_eq!(action, ExtensionInstallAction::Update);
        assert_eq!(installed, clients.to_vec());
    }

    #[test]
    fn a_modified_rule_reports_its_installed_client() {
        let directory = tempdir().unwrap();
        let home = directory.path();
        let target = home.join(".codex").join("AGENTS.md");
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, "# Edited\n").unwrap();
        let mut rules = RuleState::default();
        rules.targets.insert(
            normalize_path(&target),
            RuleEntry {
                package: "alpha".to_string(),
                version: "v1.0.0".to_string(),
                commit_sha: "abc".to_string(),
                content_hash: hash_bytes(b"# Original\n"),
                state: PluginState::Installed,
            },
        );
        write_rules(home, ExtensionHost::Codex, &rules).unwrap();
        let state = HostState::load(home, ExtensionHost::Codex).unwrap();
        let clients = [AgentClient::CodexCli];

        let (action, installed) =
            rule_status(home, &state, &clients, &rule_package("alpha")).unwrap();
        assert_eq!(action, ExtensionInstallAction::Partial);
        assert_eq!(installed, clients.to_vec());
    }
}
