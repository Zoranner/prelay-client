use serde::{Deserialize, Serialize};

pub use prelay_protocol::{CatalogKind, ExtensionKind};

pub(crate) const SKILLS_PREFIX: &str = "skills/";

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionPackage {
    pub name: String,
    pub repository: String,
    pub commit_sha: String,
    pub version: String,
    pub catalog_kind: CatalogKind,
    #[serde(default)]
    pub artifacts: Vec<prelay_protocol::ExtensionArtifactSummary>,
    #[serde(default)]
    pub install_action: ExtensionInstallAction,
    #[serde(default)]
    pub installed: bool,
    #[serde(default)]
    pub policy: prelay_protocol::ExtensionPolicy,
    /// 当前对账阶段；没有进行中的动作时为 `None`。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sync_phase: Option<SyncPhase>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ExtensionInstallAction {
    #[default]
    Install,
    Partial,
    Update,
    Installed,
    Switch,
}

/// 对账单包阶段。界面只把排队映射为等待中，下载和应用映射为更新中。
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SyncPhase {
    #[default]
    Queued,
    Downloading,
    Applying,
    Done,
    Failed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncProgressEvent {
    pub name: String,
    pub phase: SyncPhase,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionCatalogSnapshot {
    pub packages: Vec<ExtensionPackage>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionInstallRequest {
    pub package: ExtensionPackage,
    pub overwrite: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionInstallResult {
    pub message: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub review: Vec<HookReviewItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HookReviewItem {
    pub event: String,
    pub matcher: Option<String>,
    pub command: String,
    pub command_windows: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionPreviewArtifact {
    pub kind: ExtensionKind,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionInstallPreview {
    pub name: String,
    pub version: String,
    pub commit_sha: String,
    pub contents: Vec<ExtensionPreviewArtifact>,
}
