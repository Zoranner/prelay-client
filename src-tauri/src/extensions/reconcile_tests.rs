//! 对账语义：旧记录补摘要、执行顺序和阶段回报。

use std::collections::BTreeMap;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use std::time::Duration;

use prelay_protocol::ExtensionPolicy;
use tempfile::tempdir;

use crate::agents::AgentClient;

use super::{
    host_state::{
        normalize_path, write_plugin, ExtensionHost, PluginArtifact, PluginRecord, PluginState,
        PLUGIN_SCHEMA_VERSION,
    },
    install::install_prepared_bundle,
    model::SyncPhase,
    policy::{execute_with_progress, plan},
    policy_tests::{skill_bundle, skill_package},
};

#[test]
fn downloads_at_most_the_configured_number_at_once() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    let in_flight = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let requests = (0..7)
        .map(|index| (format!("pkg{index}"), "v1.0.0".to_string()))
        .collect::<Vec<_>>();

    let results = runtime.block_on(super::policy::fetch_bundles(requests, 3, |name, _| {
        let in_flight = Arc::clone(&in_flight);
        let peak = Arc::clone(&peak);
        async move {
            let current = in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(current, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(5)).await;
            in_flight.fetch_sub(1, Ordering::SeqCst);
            Ok(skill_bundle(&name, "v1.0.0", &name))
        }
    }));

    assert_eq!(results.len(), 7);
    assert_eq!(peak.load(Ordering::SeqCst), 3, "同时最多下载三个");
}

#[test]
fn repairs_a_record_without_file_hashes() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    install_prepared_bundle(
        home,
        &skill_bundle("legacy", "v1.0.0", "legacy"),
        &clients,
        false,
    )
    .unwrap();
    // 旧记录只保留目录和名字，没有文件摘要；目录仍在，健康检查会误判为受管。
    let record = PluginRecord {
        schema_version: PLUGIN_SCHEMA_VERSION,
        name: "legacy".to_string(),
        version: "v1.0.0".to_string(),
        commit_sha: "abc".to_string(),
        state: PluginState::Installed,
        artifacts: vec![PluginArtifact::Skill {
            target: normalize_path(&home.join(".agents").join("skills")),
            names: vec!["legacy".to_string()],
            files: Vec::new(),
        }],
    };
    write_plugin(home, ExtensionHost::Codex, &record).unwrap();
    let packages = vec![skill_package("legacy", "v1.0.0", ExtensionPolicy::Normal)];

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();

    assert_eq!(planned.auto_install.len(), 1, "缺少文件摘要应补齐一次");
}

#[test]
fn orders_required_repair_and_update_installs() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    install_prepared_bundle(
        home,
        &skill_bundle("outdated", "v0.9.0", "outdated"),
        &clients,
        false,
    )
    .unwrap();
    install_prepared_bundle(
        home,
        &skill_bundle("broken", "v1.0.0", "broken"),
        &clients,
        false,
    )
    .unwrap();
    std::fs::write(
        home.join(".agents")
            .join("skills")
            .join("broken")
            .join("SKILL.md"),
        "edited",
    )
    .unwrap();
    let packages = vec![
        skill_package("outdated", "v1.0.0", ExtensionPolicy::Normal),
        skill_package("broken", "v1.0.0", ExtensionPolicy::Normal),
        skill_package("missing", "v1.0.0", ExtensionPolicy::Required),
    ];

    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    let names = planned
        .auto_install
        .iter()
        .map(|package| package.name.as_str())
        .collect::<Vec<_>>();

    assert_eq!(names, vec!["missing", "broken", "outdated"]);
}

#[test]
fn reports_applying_then_failed_when_the_bundle_is_missing() {
    let directory = tempdir().unwrap();
    let home = directory.path();
    let clients = [AgentClient::CodexCli];
    let packages = vec![skill_package("must", "v1.0.0", ExtensionPolicy::Required)];
    let planned = plan(home, ExtensionHost::Codex, &packages, &clients).unwrap();
    let phases = std::sync::Mutex::new(Vec::new());

    let outcome = execute_with_progress(
        home,
        &planned,
        &clients,
        &BTreeMap::new(),
        &|name, phase| {
            phases.lock().unwrap().push((name.to_string(), phase));
        },
    );

    assert_eq!(
        phases.into_inner().unwrap(),
        vec![
            ("must".to_string(), SyncPhase::Applying),
            ("must".to_string(), SyncPhase::Failed),
        ]
    );
    assert_eq!(outcome.failed[0].code, "extension_bundle_missing");
}
