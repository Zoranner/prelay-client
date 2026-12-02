use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use atomic_write_file::AtomicWriteFile;
use prelay_protocol::ClientUpdateTarget;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::relay::client::ClientError;

use super::model::{
    is_newer_version, is_nsis_setup_file_name, is_safe_file_name, is_safe_path_component,
    is_safe_version, PendingUpdate,
};

const PENDING_DIRECTORY: &str = "Prelay";
const PENDING_FILE: &str = "client-update-pending.json";

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallerMetadata {
    relay_url: String,
    version: String,
    file_name: String,
    size: u64,
    sha256: String,
}

pub(crate) fn pending_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(PENDING_DIRECTORY).join(PENDING_FILE)
}

pub(crate) fn read(app_data_dir: &Path) -> io::Result<Option<PendingUpdate>> {
    match fs::read_to_string(pending_path(app_data_dir)) {
        Ok(contents) => serde_json::from_str(&contents)
            .map(Some)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
pub(crate) fn load(app_data_dir: &Path) -> Option<PendingUpdate> {
    read(app_data_dir).ok().flatten()
}

/// 读取并校验 pending；损坏、过期、缺包或路径不安全的记录会被清理。
pub(crate) fn load_valid(
    app_data_dir: &Path,
    app_cache_dir: &Path,
    current_version: &str,
    target: &ClientUpdateTarget,
    relay_url: Option<&str>,
) -> Option<PendingUpdate> {
    let pending = match read(app_data_dir) {
        Ok(Some(pending)) => pending,
        Ok(None) => return None,
        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
            eprintln!("discarding invalid client update record: {error}");
            let _ = clear(app_data_dir);
            return None;
        }
        Err(error) => {
            eprintln!("failed to read client update record: {error}");
            return None;
        }
    };
    if is_valid(&pending, app_cache_dir, current_version, target, relay_url) {
        Some(pending)
    } else {
        if let Ok(path) = installer_path(
            app_cache_dir,
            target,
            &pending.relay_url,
            &pending.version,
            &pending.file_name,
        ) {
            remove_installer(&path);
        }
        let _ = clear(app_data_dir);
        None
    }
}

pub(crate) fn save(app_data_dir: &Path, pending: &PendingUpdate) -> io::Result<()> {
    let contents = serde_json::to_vec(pending)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    write_bytes(&pending_path(app_data_dir), &contents)
}

pub(crate) fn clear(app_data_dir: &Path) -> io::Result<()> {
    match fs::remove_file(pending_path(app_data_dir)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn is_valid(
    pending: &PendingUpdate,
    app_cache_dir: &Path,
    current_version: &str,
    target: &ClientUpdateTarget,
    relay_url: Option<&str>,
) -> bool {
    relay_url.is_some_and(|relay_url| pending.relay_url == relay_url)
        && is_newer_version(&pending.version, current_version)
        && is_nsis_setup_file_name(&pending.file_name)
        && installer_path(
            app_cache_dir,
            target,
            &pending.relay_url,
            &pending.version,
            &pending.file_name,
        )
        .map(|path| {
            cache_matches(
                &path,
                &pending.relay_url,
                &pending.version,
                &pending.file_name,
            )
        })
        .unwrap_or(false)
}

pub(crate) fn installer_path(
    app_cache_dir: &Path,
    target: &ClientUpdateTarget,
    relay_url: &str,
    version: &str,
    file_name: &str,
) -> Result<PathBuf, ClientError> {
    if relay_url.trim().is_empty()
        || !is_safe_version(version)
        || !is_safe_path_component(&target.platform)
        || !is_safe_path_component(&target.architecture)
        || !is_safe_file_name(file_name)
    {
        return Err(ClientError::new(
            "invalid_client_update",
            "client update package is invalid",
        ));
    }
    Ok(app_cache_dir
        .join("updates")
        .join(&target.platform)
        .join(&target.architecture)
        .join(relay_cache_key(relay_url))
        .join(version)
        .join(file_name))
}

pub(crate) fn relay_cache_key(relay_url: &str) -> String {
    format!("{:x}", Sha256::digest(relay_url.as_bytes()))
}

pub(crate) fn write_installer_with_metadata(
    path: &Path,
    relay_url: &str,
    version: &str,
    file_name: &str,
    bytes: &[u8],
) -> io::Result<()> {
    write_bytes(path, bytes)?;
    let metadata = InstallerMetadata {
        relay_url: relay_url.to_string(),
        version: version.to_string(),
        file_name: file_name.to_string(),
        size: bytes.len() as u64,
        sha256: sha256_hex(bytes),
    };
    let contents = serde_json::to_vec(&metadata)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    write_bytes(&metadata_path(path), &contents)
}

pub(crate) fn cache_matches(path: &Path, relay_url: &str, version: &str, file_name: &str) -> bool {
    let Ok(contents) = fs::read_to_string(metadata_path(path)) else {
        return false;
    };
    let Ok(metadata) = serde_json::from_str::<InstallerMetadata>(&contents) else {
        return false;
    };
    if metadata.relay_url != relay_url
        || metadata.version != version
        || metadata.file_name != file_name
    {
        return false;
    }
    let Ok(bytes) = fs::read(path) else {
        return false;
    };
    metadata.size == bytes.len() as u64 && metadata.sha256 == sha256_hex(&bytes)
}

pub(crate) fn remove_installer(path: &Path) {
    let _ = fs::remove_file(path);
    let _ = fs::remove_file(metadata_path(path));
}

fn metadata_path(path: &Path) -> PathBuf {
    path.with_extension("json")
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub(super) fn write_bytes(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = AtomicWriteFile::open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    file.commit()
}
