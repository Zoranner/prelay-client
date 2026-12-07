use crate::{
    agents::AgentEndpointLinksStore,
    identity::{credentials::FileCredentialStore, windows::WindowsIdentitySource},
    preferences::desktop::FileDesktopPreferencesStore,
    relay::{
        client::RegistrationGate,
        settings::{FileRelaySettingsStore, RelaySettingsRevision},
    },
};

pub struct NativeState {
    pub identity: WindowsIdentitySource,
    pub credentials: FileCredentialStore,
    pub desktop_preferences: FileDesktopPreferencesStore,
    pub relay_settings: FileRelaySettingsStore,
    pub agent_endpoint_links: AgentEndpointLinksStore,
    pub registration_gate: RegistrationGate,
    pub credential_lifecycle_gate: tokio::sync::RwLock<()>,
    /// 扩展操作与客户端更新安装之间的进程级互斥。
    pub(crate) extension_activity: crate::extensions::activity::ExtensionActivity,
    /// 扩展对账的进行中状态；列表投影和导航角标都读它。
    pub extension_sync: crate::extensions::sync_state::ExtensionSyncState,
    /// 服务地址保存或连接成功后的广播，扩展检查和客户端更新各自订阅。
    pub(crate) relay_settings_revision: RelaySettingsRevision,
    /// 管理 API 共用的 HTTP 客户端；连接池与 TLS 会话跨命令复用。
    pub(crate) http_client: reqwest::Client,
}

impl NativeState {
    pub fn for_app_data_dir(app_data_dir: std::path::PathBuf) -> Self {
        Self {
            identity: WindowsIdentitySource,
            credentials: FileCredentialStore::at(
                app_data_dir.join("Prelay").join("device-credential.json"),
            ),
            desktop_preferences: FileDesktopPreferencesStore::at(
                app_data_dir.join("Prelay").join("desktop-preferences.json"),
            ),
            relay_settings: FileRelaySettingsStore::at(
                app_data_dir.join("Prelay").join("relay-settings.json"),
            ),
            agent_endpoint_links: AgentEndpointLinksStore::at(
                app_data_dir
                    .join("Prelay")
                    .join("agent-endpoint-links.json"),
            ),
            registration_gate: RegistrationGate::default(),
            credential_lifecycle_gate: tokio::sync::RwLock::new(()),
            extension_activity: Default::default(),
            extension_sync: Default::default(),
            relay_settings_revision: Default::default(),
            http_client: reqwest::Client::new(),
        }
    }
}

impl Default for NativeState {
    fn default() -> Self {
        Self::for_app_data_dir(std::env::temp_dir())
    }
}
