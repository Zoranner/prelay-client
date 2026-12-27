mod discovery;
pub(crate) mod integrations;
pub mod items;
pub mod links;
mod model;
pub mod settings;

#[cfg(test)]
mod tests;

pub use discovery::{agent_installed, agent_status};
pub use items::{
    agent_rule_target, agent_skill_target_root, scan_agent_items, uninstall_user_item,
};
pub use links::{AgentEndpointLinks, AgentEndpointLinksStore};
pub use model::{
    AgentArtifactGroup, AgentInstallation, AgentInstallationForm, AgentItem, AgentItemKind,
    AgentItemSource, AgentStatus,
};

pub(crate) use discovery::{chatgpt_desktop_install_state, ChatgptDesktopInstall};
pub(crate) use discovery::{chatgpt_desktop_version, command_client_version, command_path};
#[cfg(all(test, windows))]
pub(crate) use discovery::{match_offline_chatgpt_install, OfflineChatgptInstall};
pub(crate) use integrations::codex::{
    mcp_manifest_fingerprint as codex_mcp_manifest_fingerprint,
    mcp_server_exists as codex_mcp_server_exists,
    mcp_server_fingerprint as codex_mcp_server_fingerprint,
    remove_mcp_server as remove_codex_mcp_server, upsert_mcp_server as upsert_codex_mcp_server,
};
pub(crate) use items::{remove_skill_directory, scan_codex};

#[cfg(all(test, windows))]
pub(crate) use discovery::{
    chatgpt_offline_install_version, chatgpt_package_version, newest_version,
};

#[cfg(test)]
pub(crate) use discovery::{agent_status_with, command_path_in, command_version_from_output};
