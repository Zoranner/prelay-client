//! 对账执行：先卸载弃用包，再安装缺失、损坏和落后的包，并逐包回报阶段。

use std::{collections::BTreeMap, path::Path};

use prelay_protocol::ExtensionInstallBundle;

use super::{
    outcome::{failure, PolicyFailure, PolicyOutcome},
    PolicyPlan,
};
use crate::{
    agents::AgentClient,
    extensions::{
        host_state::ExtensionHost,
        install::{install_prepared_bundle, validate_package_bundle},
        model::{ExtensionPackage, SyncPhase},
        uninstall::uninstall_plugin,
    },
};

#[cfg(test)]
pub(crate) fn execute(
    home: &Path,
    plan: &PolicyPlan,
    clients: &[AgentClient],
    bundles: &BTreeMap<String, ExtensionInstallBundle>,
) -> PolicyOutcome {
    execute_with_progress(home, plan, clients, bundles, &|_, _| {})
}

#[cfg(test)]
pub(crate) fn execute_with_progress(
    home: &Path,
    plan: &PolicyPlan,
    clients: &[AgentClient],
    bundles: &BTreeMap<String, ExtensionInstallBundle>,
    progress: &(dyn Fn(&str, SyncPhase) + Send + Sync),
) -> PolicyOutcome {
    let host = ExtensionHost::from_clients(clients).unwrap_or(ExtensionHost::Codex);
    let mut outcome = uninstall_phase(home, host, plan, progress);
    install_phase(
        home,
        &plan.auto_install,
        clients,
        bundles,
        &mut outcome,
        progress,
    );
    outcome
}

pub(super) fn uninstall_phase(
    home: &Path,
    host: ExtensionHost,
    plan: &PolicyPlan,
    progress: &(dyn Fn(&str, SyncPhase) + Send + Sync),
) -> PolicyOutcome {
    let mut outcome = PolicyOutcome {
        skipped: plan.skip.clone(),
        failed: plan.failures.clone(),
        ..PolicyOutcome::default()
    };
    for name in &plan.auto_uninstall {
        progress(name, SyncPhase::Applying);
        match uninstall_plugin(home, host, name) {
            Ok(()) => {
                outcome.uninstalled.push(name.clone());
                progress(name, SyncPhase::Done);
            }
            Err(error) => {
                outcome.failed.push(failure(name, &error));
                progress(name, SyncPhase::Failed);
            }
        }
    }
    outcome
}

pub(super) fn install_phase<'a>(
    home: &Path,
    packages: impl IntoIterator<Item = &'a ExtensionPackage>,
    clients: &[AgentClient],
    bundles: &BTreeMap<String, ExtensionInstallBundle>,
    outcome: &mut PolicyOutcome,
    progress: &(dyn Fn(&str, SyncPhase) + Send + Sync),
) {
    for package in packages {
        let bundle = bundles.get(&package.name);
        install_package(home, package, bundle, clients, outcome, progress);
    }
}

pub(super) fn install_package(
    home: &Path,
    package: &ExtensionPackage,
    bundle: Option<&ExtensionInstallBundle>,
    clients: &[AgentClient],
    outcome: &mut PolicyOutcome,
    progress: &(dyn Fn(&str, SyncPhase) + Send + Sync),
) {
    progress(&package.name, SyncPhase::Applying);
    let Some(bundle) = bundle else {
        outcome.failed.push(PolicyFailure {
            name: package.name.clone(),
            code: "extension_bundle_missing".to_string(),
            message: "安装包未下载。".to_string(),
        });
        progress(&package.name, SyncPhase::Failed);
        return;
    };
    if let Err(error) = validate_package_bundle(package, bundle) {
        outcome.failed.push(failure(&package.name, &error));
        progress(&package.name, SyncPhase::Failed);
        return;
    }
    match install_prepared_bundle(home, bundle, clients, true) {
        Ok(prepared) => {
            outcome.installed.push(package.name.clone());
            outcome.review.extend(prepared.review);
            if let Some(warning) = prepared.trust_warning {
                outcome.warnings.push(warning);
            }
            progress(&package.name, SyncPhase::Done);
        }
        Err(error) => {
            outcome.failed.push(failure(&package.name, &error));
            progress(&package.name, SyncPhase::Failed);
        }
    }
}
