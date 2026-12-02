use std::{collections::BTreeMap, path::Path};

use futures_util::stream::{self, StreamExt};
use prelay_protocol::{CatalogKind, ExtensionInstallBundle, ExtensionPolicy, ExtensionSummary};

use super::{
    catalog::load_summaries,
    hooks,
    host_state::{ArtifactHealth, ExtensionHost, HostState, PluginArtifact, PluginState},
    mcp,
    model::{ExtensionPackage, SyncPhase},
    skills,
};
use crate::{
    agents::{installed_agent_clients, AgentClient},
    identity::registration::authenticated_api,
    relay::client::ClientError,
    NativeState,
};

mod execute;
mod gate;
mod outcome;

#[cfg(test)]
pub(crate) use execute::{execute, execute_with_progress};
pub use outcome::{PolicyFailure, PolicyOutcome, PolicySkip};

use execute::{install_phase, uninstall_phase};
use outcome::failure;

#[derive(Debug, Default)]
pub(crate) struct PolicyPlan {
    pub auto_uninstall: Vec<String>,
    pub auto_install: Vec<ExtensionPackage>,
    pub skip: Vec<PolicySkip>,
    pub failures: Vec<PolicyFailure>,
    reasons: BTreeMap<String, InstallReason>,
}

/// 自动安装的原因，决定同一轮对账内的执行顺序。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
enum InstallReason {
    /// 缺失的必装包。
    #[default]
    Required,
    /// 同版本但制品缺失、损坏或缺少文件摘要。
    Repair,
    /// 版本或提交落后。
    Update,
}

/// 同时下载的安装包数量；Gitea 与企业代理都可能限流，不宜过高。
const DOWNLOAD_CONCURRENCY: usize = 3;

pub(crate) fn plan(
    home: &Path,
    host: ExtensionHost,
    packages: &[ExtensionPackage],
    clients: &[AgentClient],
) -> Result<PolicyPlan, ClientError> {
    let state = HostState::load(home, host)?;
    let mut plan = PolicyPlan::default();
    for package in packages {
        match package.policy {
            ExtensionPolicy::Normal => {
                plan_normal(home, &state, package, clients, &mut plan)?;
            }
            ExtensionPolicy::Deprecated => {
                plan_deprecated(&state, package, &mut plan);
            }
            ExtensionPolicy::Required => {
                plan_required(home, &state, package, clients, &mut plan)?;
            }
        }
    }
    // 目录里已经不存在的 Removing 记录也要完成卸载，不能因为包从目录消失而留在半状态。
    for record in &state.plugins {
        if record.state != PluginState::Removing
            || packages.iter().any(|package| package.name == record.name)
        {
            continue;
        }
        if state.is_conflicted(&record.name) {
            plan.failures.push(PolicyFailure {
                name: record.name.clone(),
                code: "local_extensions_conflict".to_string(),
                message: "扩展状态存在归属冲突，未继续卸载。".to_string(),
            });
            continue;
        }
        if state.readonly {
            plan.failures.push(PolicyFailure {
                name: record.name.clone(),
                code: "local_extensions_readonly".to_string(),
                message: "扩展状态处于只读模式，未继续卸载。".to_string(),
            });
            continue;
        }
        plan.auto_uninstall.push(record.name.clone());
    }
    plan.auto_uninstall.sort();
    plan.auto_install.sort_by(|left, right| {
        plan.reasons
            .get(&left.name)
            .cmp(&plan.reasons.get(&right.name))
            .then_with(|| left.name.cmp(&right.name))
    });
    Ok(plan)
}

fn plan_deprecated(state: &HostState, package: &ExtensionPackage, plan: &mut PolicyPlan) {
    if state
        .plugins
        .iter()
        .all(|plugin| plugin.name != package.name)
    {
        plan.skip.push(PolicySkip {
            name: package.name.clone(),
            reason: "not-installed".to_string(),
        });
        return;
    }
    if state.is_conflicted(&package.name) {
        plan.failures.push(PolicyFailure {
            name: package.name.clone(),
            code: "local_extensions_conflict".to_string(),
            message: "扩展状态存在归属冲突，未自动卸载。".to_string(),
        });
        return;
    }
    if state.readonly {
        plan.failures.push(PolicyFailure {
            name: package.name.clone(),
            code: "local_extensions_readonly".to_string(),
            message: "扩展状态处于只读模式，未自动卸载。".to_string(),
        });
        return;
    }
    plan.auto_uninstall.push(package.name.clone());
}

fn plan_required(
    home: &Path,
    state: &HostState,
    package: &ExtensionPackage,
    clients: &[AgentClient],
    plan: &mut PolicyPlan,
) -> Result<(), ClientError> {
    plan_install_if_needed(home, state, package, clients, plan)
}

fn plan_normal(
    home: &Path,
    state: &HostState,
    package: &ExtensionPackage,
    clients: &[AgentClient],
    plan: &mut PolicyPlan,
) -> Result<(), ClientError> {
    if state
        .plugins
        .iter()
        .all(|plugin| plugin.name != package.name)
    {
        return Ok(());
    }
    if state
        .plugin(&package.name)
        .is_some_and(|record| record.state == PluginState::Removing)
    {
        if state.readonly {
            plan.failures.push(PolicyFailure {
                name: package.name.clone(),
                code: "local_extensions_readonly".to_string(),
                message: "扩展状态处于只读模式，未继续卸载。".to_string(),
            });
            return Ok(());
        }
        plan.auto_uninstall.push(package.name.clone());
        return Ok(());
    }
    plan_install_if_needed(home, state, package, clients, plan)
}

fn plan_install_if_needed(
    home: &Path,
    state: &HostState,
    package: &ExtensionPackage,
    clients: &[AgentClient],
    plan: &mut PolicyPlan,
) -> Result<(), ClientError> {
    if state.is_conflicted(&package.name) {
        plan.failures.push(PolicyFailure {
            name: package.name.clone(),
            code: "local_extensions_conflict".to_string(),
            message: "扩展状态存在归属冲突，未自动更新。".to_string(),
        });
        return Ok(());
    }
    if clients.is_empty() {
        plan.skip.push(PolicySkip {
            name: package.name.clone(),
            reason: "no-client".to_string(),
        });
        return Ok(());
    }
    let needs_install = needs_update(home, state, package)?;
    if !needs_install {
        plan.skip.push(PolicySkip {
            name: package.name.clone(),
            reason: "up-to-date".to_string(),
        });
        return Ok(());
    }
    if state.readonly {
        plan.failures.push(PolicyFailure {
            name: package.name.clone(),
            code: "local_extensions_readonly".to_string(),
            message: "扩展状态处于只读模式，未自动更新。".to_string(),
        });
        return Ok(());
    }
    let reason = install_reason(state, package);
    plan.reasons.insert(package.name.clone(), reason);
    plan.auto_install.push(package.clone());
    Ok(())
}

fn install_reason(state: &HostState, package: &ExtensionPackage) -> InstallReason {
    let Some(record) = state.plugin(&package.name) else {
        return InstallReason::Required;
    };
    if record.state != PluginState::Installed
        || record.version != package.version
        || record.commit_sha != package.commit_sha
    {
        return InstallReason::Update;
    }
    InstallReason::Repair
}

fn needs_update(
    home: &Path,
    state: &HostState,
    package: &ExtensionPackage,
) -> Result<bool, ClientError> {
    let Some(record) = state.plugin(&package.name) else {
        return Ok(true);
    };
    if record.state != PluginState::Installed
        || record.version != package.version
        || record.commit_sha != package.commit_sha
    {
        return Ok(true);
    }
    for artifact in &record.artifacts {
        let managed = match artifact {
            PluginArtifact::Skill {
                target,
                names,
                files,
                ..
            } => {
                // 旧记录没有文件摘要，只能确认目录存在；安排一次修复把摘要补齐。
                !files.is_empty()
                    && skills::health(Path::new(target), names, files) == ArtifactHealth::Managed
            }
            PluginArtifact::Mcp {
                server_name,
                manifest_hash,
                ..
            } => mcp::health(home, server_name, manifest_hash)? == ArtifactHealth::Managed,
            PluginArtifact::Hook {
                event,
                matcher,
                handler_hash,
                ..
            } => {
                hooks::health(home, event, matcher.as_deref(), handler_hash)?
                    == ArtifactHealth::Managed
            }
        };
        if !managed {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 对账入口：计算差异、按顺序执行，并按包发布阶段。
///
/// 同一时刻只允许一轮对账。等待期间如果已有成功的对账完成，直接返回空结果：
/// 那一轮的结果已经通过事件上报，调用方不需要再跑一次，也不应该重复提示。
pub async fn reconcile(
    home: &Path,
    state: &NativeState,
    progress: &(dyn Fn(&str, SyncPhase) + Send + Sync),
) -> Result<PolicyOutcome, ClientError> {
    let run = || async {
        let _session = state.extension_sync.session();
        reconcile_locked(home, state, progress).await
    };
    match gate::run(run, |result| result.is_ok()).await {
        Some(result) => result,
        None => Ok(PolicyOutcome::default()),
    }
}

async fn reconcile_locked(
    home: &Path,
    state: &NativeState,
    progress: &(dyn Fn(&str, SyncPhase) + Send + Sync),
) -> Result<PolicyOutcome, ClientError> {
    let emit = |name: &str, phase: SyncPhase| {
        state.extension_sync.set(name, phase);
        progress(name, phase);
    };
    let clients = installed_agent_clients();
    let host = ExtensionHost::from_clients(&clients).unwrap_or(ExtensionHost::Codex);
    let summaries: Vec<ExtensionSummary> = {
        let client = authenticated_api(state).await?;
        load_summaries(&client, CatalogKind::Plugin).await?
    };
    let packages = summaries
        .iter()
        .map(|summary| ExtensionPackage {
            name: summary.name.clone(),
            repository: summary.repository.clone(),
            commit_sha: summary.latest.commit_sha.clone(),
            version: summary.latest.tag.clone(),
            catalog_kind: summary.catalog_kind.unwrap_or(CatalogKind::Plugin),
            artifacts: summary.artifacts.clone(),
            install_action: Default::default(),
            installed_clients: Vec::new(),
            policy: summary.policy,
            sync_phase: None,
        })
        .collect::<Vec<_>>();
    let planned = plan(home, host, &packages, &clients)?;
    for name in &planned.auto_uninstall {
        emit(name, SyncPhase::Queued);
    }
    for package in &planned.auto_install {
        emit(&package.name, SyncPhase::Queued);
    }
    let mut outcome = uninstall_phase(home, host, &planned, &emit);
    let requests = planned
        .auto_install
        .iter()
        .map(|package| (package.name.clone(), package.version.clone()))
        .collect::<Vec<_>>();
    // 下载并发进行，安装仍在宿主锁内逐个执行。
    let downloads = fetch_bundles(requests, DOWNLOAD_CONCURRENCY, |name, version| {
        let report = &emit;
        async move {
            report(&name, SyncPhase::Downloading);
            fetch_bundle_version(state, &name, &version).await
        }
    })
    .await;
    let mut bundles = BTreeMap::new();
    for (name, result) in downloads {
        match result {
            Ok(bundle) => {
                bundles.insert(name, bundle);
            }
            Err(error) => {
                outcome.failed.push(failure(&name, &error));
                emit(&name, SyncPhase::Failed);
            }
        }
    }
    // 下载失败的包已在下载阶段记录；安装阶段只处理已拿到安装包的包。
    let installable = planned
        .auto_install
        .iter()
        .filter(|package| bundles.contains_key(&package.name));
    install_phase(home, installable, &clients, &bundles, &mut outcome, &emit);
    outcome
        .failed
        .sort_by(|left, right| left.name.cmp(&right.name));
    Ok(outcome)
}

/// 有上限并发地下载安装包；结果按完成先后返回。
pub(super) async fn fetch_bundles<F, Fut>(
    requests: Vec<(String, String)>,
    limit: usize,
    fetch: F,
) -> Vec<(String, Result<ExtensionInstallBundle, ClientError>)>
where
    F: Fn(String, String) -> Fut + Sync,
    Fut: std::future::Future<Output = Result<ExtensionInstallBundle, ClientError>> + Send,
{
    stream::iter(requests)
        .map(|(name, version)| {
            let result_name = name.clone();
            let fetched = fetch(name, version);
            async move { (result_name, fetched.await) }
        })
        .buffer_unordered(limit)
        .collect()
        .await
}

async fn fetch_bundle_version(
    state: &NativeState,
    name: &str,
    version: &str,
) -> Result<ExtensionInstallBundle, ClientError> {
    let client = authenticated_api(state).await?;
    client
        .get(&format!(
            "/api/extensions/{name}/versions/{version}/install"
        ))
        .await
}
