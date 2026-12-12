pub(crate) mod activity;
pub(crate) mod catalog;
pub(crate) mod checks;
pub(crate) mod errors;
pub(crate) mod hooks;
pub(crate) mod host_state;
pub(crate) mod install;
pub(crate) mod mcp;
pub(crate) mod mcp_manifest;
pub(crate) mod model;
pub(crate) mod ownership;
pub(crate) mod policy;
pub(crate) mod rules;
pub(crate) mod skills;
pub(crate) mod support;
pub(crate) mod sync_state;
pub(crate) mod uninstall;

pub use catalog::{list_extensions, read_extension_readme, update_all_rules};
pub use checks::spawn_update_checks;
pub use install::{install_extension, read_install_preview};
pub use model::{
    CatalogKind, ExtensionCatalogSnapshot, ExtensionInstallAction, ExtensionInstallPreview,
    ExtensionInstallRequest, ExtensionInstallResult, ExtensionKind, ExtensionPackage,
    ExtensionPreviewArtifact, HookReviewItem, SyncPhase, SyncProgressEvent,
};
pub use policy::{reconcile, PolicyOutcome};
pub(crate) use uninstall::uninstall_extension;

/// 对账逐包阶段事件；前端据此显示等待中与更新中。
pub const SYNC_EVENT: &str = "extensions:sync";

pub(crate) use model::SKILLS_PREFIX;
pub(crate) use support::{atomic_write, decode_extension_file, storage_error};

#[cfg(test)]
mod activity_tests;
#[cfg(test)]
mod install_state_tests;
#[cfg(test)]
mod policy_recovery_tests;
#[cfg(test)]
mod policy_tests;
#[cfg(test)]
mod reconcile_tests;
