use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentItemKind {
    Mcp,
    Skill,
    Hook,
    Plugin,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentItemSource {
    Personal,
    Team,
    System,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentItem {
    pub kind: AgentItemKind,
    pub name: String,
    pub version: Option<String>,
    pub package: Option<String>,
    pub hook_hash: Option<String>,
    pub matcher: Option<String>,
    pub command: Option<String>,
    pub transport: Option<String>,
    pub target: Option<String>,
    pub description: Option<String>,
    pub file_count: Option<u32>,
    pub members: Vec<String>,
    pub artifacts: Vec<AgentArtifactGroup>,
    pub source: AgentItemSource,
    pub source_path: String,
    pub error_message: Option<String>,
}

/// 智能体的一种本机安装形态。同一份宿主配置可能由多种安装形态提供。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentInstallationForm {
    Cli,
    Desktop,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentInstallation {
    pub form: AgentInstallationForm,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentArtifactGroup {
    pub kind: AgentItemKind,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentStatus {
    pub installed: bool,
    /// CLI 优先；没有 CLI 时回退到桌面端版本。
    pub version: Option<String>,
    pub installations: Vec<AgentInstallation>,
}
