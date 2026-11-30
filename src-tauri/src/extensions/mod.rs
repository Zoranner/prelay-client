pub(crate) mod catalog;
pub(crate) mod checks;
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
pub(crate) mod uninstall;

pub use catalog::{list_extensions, read_extension_readme, update_all_extensions};
pub use checks::spawn_update_checks;
pub use install::{install_extension, read_mcp_install_manifest};
pub use model::{
    CatalogKind, ExtensionCatalogSnapshot, ExtensionInstallAction, ExtensionInstallRequest,
    ExtensionInstallResult, ExtensionKind, ExtensionPackage, HookReviewItem, McpInstallPreview,
};
pub use policy::{sync as sync_policies, PolicyOutcome};
pub(crate) use uninstall::uninstall_extension;

pub(crate) use model::SKILLS_PREFIX;
pub(crate) use support::{atomic_write, decode_extension_file, storage_error};

#[cfg(test)]
mod install_state_tests;
#[cfg(test)]
mod policy_tests;
