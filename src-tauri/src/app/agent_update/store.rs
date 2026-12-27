use std::path::{Path, PathBuf};

use prelay_protocol::AgentUpdateTarget;
use sha2::{Digest, Sha256};

use crate::{
    app::update::model::{is_safe_file_name, is_safe_path_component, parse_version},
    identity::registration::authenticated_api,
    relay::client::ClientError,
    NativeState,
};

use super::remote::{invalid_update, AgentUpdatePackage};

pub(super) fn installer_path(
    app_cache_dir: &Path,
    target: &AgentUpdateTarget,
    relay_url: &str,
    package: &AgentUpdatePackage,
) -> Result<PathBuf, ClientError> {
    if relay_url.trim().is_empty()
        || !is_safe_path_component(&target.platform)
        || !is_safe_path_component(&target.architecture)
        || parse_version(&package.version).is_none()
        || !is_safe_file_name(&package.file_name)
    {
        return Err(invalid_update());
    }
    Ok(app_cache_dir
        .join("agent-update")
        .join(relay_cache_key(relay_url))
        .join(&target.platform)
        .join(&target.architecture)
        .join(&package.version)
        .join(&package.file_name))
}

pub(super) async fn ensure_installer<F>(
    app_cache_dir: &Path,
    state: &NativeState,
    target: &AgentUpdateTarget,
    relay_url: &str,
    package: &AgentUpdatePackage,
    on_progress: F,
) -> Result<PathBuf, ClientError>
where
    F: FnMut(u8),
{
    let path = installer_path(app_cache_dir, target, relay_url, package)?;
    if tokio::fs::try_exists(&path).await.unwrap_or(false) {
        return Ok(path);
    }
    let parent = path
        .parent()
        .ok_or_else(|| storage_error("agent update cache path is invalid"))?;
    tokio::fs::create_dir_all(parent)
        .await
        .map_err(|error| storage_error(&error.to_string()))?;
    let temporary = parent.join(format!(".{}.tmp", package.file_name));
    let _ = tokio::fs::remove_file(&temporary).await;

    let client = authenticated_api(state).await?;
    client
        .download_to_file_with_progress(&package.download_path, &temporary, on_progress)
        .await
        .map_err(map_download_error)?;

    if tokio::fs::try_exists(&path).await.unwrap_or(false) {
        let _ = tokio::fs::remove_file(&temporary).await;
        return Ok(path);
    }
    if let Err(error) = tokio::fs::rename(&temporary, &path).await {
        let _ = tokio::fs::remove_file(&temporary).await;
        return Err(storage_error(&error.to_string()));
    }
    Ok(path)
}

fn relay_cache_key(relay_url: &str) -> String {
    format!("{:x}", Sha256::digest(relay_url.as_bytes()))
}

fn map_download_error(error: ClientError) -> ClientError {
    if error.code() == "download_storage_error" {
        storage_error(&error.message)
    } else {
        error
    }
}

fn storage_error(message: &str) -> ClientError {
    ClientError::new("agent_update_storage_error", message.to_string())
}
