use prelay_protocol::{AgentUpdateResponse, AgentUpdateTarget};

use crate::{
    app::update::model::{is_safe_file_name, parse_version},
    relay::client::ClientError,
};

#[derive(Debug)]
pub(super) struct AgentUpdatePackage {
    pub version: String,
    pub file_name: String,
    pub download_path: String,
}

pub(super) fn current_target() -> Result<AgentUpdateTarget, ClientError> {
    if !cfg!(target_os = "windows") {
        return Err(unsupported_platform());
    }
    let architecture = if cfg!(target_arch = "x86_64") {
        "x64"
    } else if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        return Err(unsupported_platform());
    };
    Ok(AgentUpdateTarget {
        platform: "windows".to_string(),
        architecture: architecture.to_string(),
    })
}

pub(super) fn update_path(target: &AgentUpdateTarget) -> String {
    format!(
        "/api/updates/agent?platform={}&architecture={}",
        target.platform, target.architecture
    )
}

pub(super) fn validate_update(
    response: AgentUpdateResponse,
    target: &AgentUpdateTarget,
) -> Result<AgentUpdatePackage, ClientError> {
    let expected_download_path = format!(
        "/api/updates/agent/download?platform={}&architecture={}",
        target.platform, target.architecture
    );
    if parse_version(&response.version).is_none()
        || !is_safe_file_name(&response.file_name)
        || !response.file_name.to_ascii_lowercase().ends_with(".exe")
        || response.download_path != expected_download_path
    {
        return Err(invalid_update());
    }
    Ok(AgentUpdatePackage {
        version: response.version,
        file_name: response.file_name,
        download_path: response.download_path,
    })
}

pub(super) fn invalid_update() -> ClientError {
    ClientError::new("agent_update_invalid", "agent update package is invalid")
}

fn unsupported_platform() -> ClientError {
    ClientError::new(
        "agent_update_unsupported_platform",
        "agent updates are only supported on Windows",
    )
}
