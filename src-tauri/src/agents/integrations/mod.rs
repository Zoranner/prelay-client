pub(crate) mod codex;

use std::path::{Path, PathBuf};

use super::{AgentInstallation, AgentItem, AgentItemKind};

pub trait AgentIntegration: Sync {
    fn installations(&self) -> Vec<AgentInstallation>;
    fn scan(&self, home: &Path) -> Vec<AgentItem>;
    fn rule_target(&self, home: &Path) -> Option<PathBuf>;
    fn skill_target_root(&self, home: &Path) -> Option<PathBuf>;
    fn uninstall(
        &self,
        home: &Path,
        kind: AgentItemKind,
        name: &str,
        source_path: &str,
    ) -> Result<(), String>;
}

pub fn integration() -> &'static dyn AgentIntegration {
    &codex::CODEX
}
