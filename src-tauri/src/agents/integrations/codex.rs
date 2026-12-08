use std::{
    fs,
    path::{Path, PathBuf},
};

use prelay_protocol::{ExtensionMcpManifest, ExtensionMcpTransport};
use toml_edit::{value, Array, DocumentMut, Item, Table, Value};

use super::{AgentIntegration, AgentItem, AgentItemKind};
use crate::agents::items::{remove_codex_config_item, write_text};
use crate::agents::{
    chatgpt_desktop_version, command_client_version, command_path, remove_skill_directory,
    scan_codex, AgentInstallation, AgentInstallationForm,
};

pub static CODEX: CodexIntegration = CodexIntegration;
pub struct CodexIntegration;

impl AgentIntegration for CodexIntegration {
    /// CLI 优先；桌面端只作为同一宿主配置的另一种安装形态。
    fn installations(&self) -> Vec<AgentInstallation> {
        let mut installations = Vec::new();
        if let Some(path) = command_path("codex") {
            installations.push(AgentInstallation {
                form: AgentInstallationForm::Cli,
                version: command_client_version(&path),
            });
        }
        if let Some(version) = chatgpt_desktop_version() {
            installations.push(AgentInstallation {
                form: AgentInstallationForm::Desktop,
                version: Some(version),
            });
        }
        installations
    }
    fn scan(&self, home: &Path) -> Vec<AgentItem> {
        scan_codex(home)
    }

    fn rule_target(&self, home: &Path) -> Option<PathBuf> {
        Some(home.join(".codex").join("AGENTS.md"))
    }

    fn skill_target_root(&self, home: &Path) -> Option<PathBuf> {
        Some(home.join(".agents").join("skills"))
    }

    fn uninstall(
        &self,
        home: &Path,
        kind: AgentItemKind,
        name: &str,
        source_path: &str,
    ) -> Result<(), String> {
        match kind {
            AgentItemKind::Mcp => remove_codex_config_item(home, "mcp_servers", name),
            AgentItemKind::Skill => remove_skill_directory(source_path),
            AgentItemKind::Hook => Err("未找到要卸载的 Hook 配置，请刷新后重试。".to_string()),
            AgentItemKind::Plugin => Err("插件需要通过扩展包记录卸载。".to_string()),
        }
    }
}

pub(crate) fn mcp_server_exists(home: &Path, name: &str) -> Result<bool, String> {
    let config_path = mcp_configuration_path(home);
    let contents = match fs::read_to_string(&config_path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("无法读取 Codex 配置：{error}")),
    };
    let document = contents
        .parse::<DocumentMut>()
        .map_err(|error| format!("Codex 配置不是有效的 TOML：{error}"))?;
    Ok(document["mcp_servers"]
        .as_table()
        .is_some_and(|servers| servers.contains_key(name)))
}

pub(crate) fn mcp_manifest_fingerprint(manifest: &ExtensionMcpManifest) -> Result<String, String> {
    fingerprint_table(&mcp_server_table(manifest)?)
}

pub(crate) fn mcp_server_fingerprint(home: &Path, name: &str) -> Result<Option<String>, String> {
    let config_path = mcp_configuration_path(home);
    let contents = match fs::read_to_string(&config_path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("无法读取 Codex 配置：{error}")),
    };
    let document = contents
        .parse::<DocumentMut>()
        .map_err(|error| format!("Codex 配置不是有效的 TOML：{error}"))?;
    let Some(table) = document["mcp_servers"]
        .as_table()
        .and_then(|servers| servers.get(name))
        .and_then(Item::as_table)
    else {
        return Ok(None);
    };
    fingerprint_table(table).map(Some)
}

pub(crate) fn upsert_mcp_server(
    home: &Path,
    manifest: &ExtensionMcpManifest,
) -> Result<(), String> {
    let config_path = mcp_configuration_path(home);
    let contents = match fs::read_to_string(&config_path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("无法读取 Codex 配置：{error}")),
    };
    let mut document = contents
        .parse::<DocumentMut>()
        .map_err(|error| format!("Codex 配置不是有效的 TOML：{error}"))?;
    if !document.as_table().contains_key("mcp_servers") {
        document["mcp_servers"] = Item::Table(Table::new());
    }
    let servers = document["mcp_servers"]
        .as_table_mut()
        .ok_or_else(|| "Codex MCP 配置不是表。".to_string())?;
    servers.insert(&manifest.name, Item::Table(mcp_server_table(manifest)?));
    write_text(&config_path, document.to_string().as_bytes())
}

pub(crate) fn remove_mcp_server(home: &Path, name: &str) -> Result<(), String> {
    remove_codex_config_item(home, "mcp_servers", name)
}

fn mcp_configuration_path(home: &Path) -> PathBuf {
    home.join(".codex").join("config.toml")
}

fn mcp_server_table(manifest: &ExtensionMcpManifest) -> Result<Table, String> {
    let mut server = Table::new();
    match &manifest.transport {
        ExtensionMcpTransport::Stdio {
            command,
            cwd,
            environment,
            enabled,
            timeout_ms,
        } => {
            let (program, arguments) = command
                .split_first()
                .filter(|(program, _)| !program.trim().is_empty())
                .ok_or_else(|| "MCP 命令不能为空。".to_string())?;
            if cwd.is_some() {
                return Err("MCP 工作目录当前不受支持。".to_string());
            }
            if environment.iter().any(|(name, value)| name != value) {
                return Err("MCP 环境变量必须使用同名引用。".to_string());
            }
            server["command"] = value(program);
            set_string_array(&mut server, "args", arguments);
            set_string_array(
                &mut server,
                "env_vars",
                &environment.keys().cloned().collect::<Vec<_>>(),
            );
            server["enabled"] = value(*enabled);
            set_timeout(&mut server, *timeout_ms)?;
        }
        ExtensionMcpTransport::Http {
            url,
            headers,
            enabled,
            timeout_ms,
        } => {
            server["url"] = value(url);
            let mut header_variables = toml_edit::InlineTable::new();
            for (header, variable) in headers {
                header_variables.insert(header, Value::from(variable.as_str()));
            }
            if !header_variables.is_empty() {
                server["env_http_headers"] = Item::Value(Value::InlineTable(header_variables));
            }
            server["enabled"] = value(*enabled);
            set_timeout(&mut server, *timeout_ms)?;
        }
    }
    Ok(server)
}

fn table_value(table: &Table) -> Result<toml::Value, String> {
    toml::from_str(&table.to_string()).map_err(|error| format!("无法比较 Codex MCP 配置：{error}"))
}

fn fingerprint_table(table: &Table) -> Result<String, String> {
    let value = table_value(table)?;
    let json = serde_json::to_value(value)
        .map_err(|error| format!("无法序列化 Codex MCP 配置：{error}"))?;
    Ok(crate::extensions::host_state::hash_json(&json))
}

fn set_string_array(table: &mut Table, key: &str, values: &[String]) {
    if values.is_empty() {
        return;
    }
    let mut array = Array::new();
    for entry in values {
        array.push(entry.as_str());
    }
    table[key] = Item::Value(Value::Array(array));
}

fn set_timeout(table: &mut Table, timeout_ms: Option<u64>) -> Result<(), String> {
    let Some(timeout_ms) = timeout_ms else {
        return Ok(());
    };
    let timeout_secs = timeout_ms.div_ceil(1_000);
    let timeout_secs =
        i64::try_from(timeout_secs).map_err(|_| "MCP 超时时间超出 Codex 支持范围。".to_string())?;
    table["tool_timeout_sec"] = value(timeout_secs);
    Ok(())
}
