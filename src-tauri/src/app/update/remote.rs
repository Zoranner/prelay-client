use prelay_protocol::ClientUpdateResponse;
use tauri::{AppHandle, Manager};

use crate::{
    identity::registration::authenticated_api,
    relay::{client::ClientError, settings::RelaySettingsStore},
    NativeState,
};

use super::{
    model::{
        current_update_target, is_newer_version, is_nsis_setup_file_name, is_safe_file_name,
        is_safe_version, now_millis, DownloadedClientUpdate, PendingUpdate, CURRENT_VERSION,
    },
    store,
};

pub(crate) async fn check_for_client_update(
    state: &NativeState,
) -> Result<Option<DownloadedClientUpdate>, ClientError> {
    let target = match current_update_target() {
        Some(target) => target,
        None => return Ok(None),
    };

    let client = authenticated_api(state).await?;
    let update_path = format!(
        "/api/client-update?platform={}&architecture={}",
        target.platform, target.architecture
    );
    let update: ClientUpdateResponse = match client.get(&update_path).await {
        Ok(update) => update,
        Err(error) if error.code() == "client_update_unavailable" => return Ok(None),
        Err(error) => return Err(error),
    };
    if !is_newer_version(&update.version, CURRENT_VERSION) {
        return Ok(None);
    }
    if !is_safe_version(&update.version)
        || !is_safe_file_name(&update.file_name)
        || !is_nsis_setup_file_name(&update.file_name)
    {
        return Err(ClientError::new(
            "invalid_client_update",
            "client update package is invalid",
        ));
    }

    Ok(Some(DownloadedClientUpdate {
        version: update.version,
        file_name: update.file_name,
    }))
}

pub(crate) async fn download_client_update(
    app: &AppHandle,
    state: &NativeState,
    update: &DownloadedClientUpdate,
) -> Result<PendingUpdate, ClientError> {
    let target = current_update_target().ok_or_else(|| {
        ClientError::new(
            "client_update_unsupported_platform",
            "client updates are only supported on Windows",
        )
    })?;
    let app_cache_dir = app
        .path()
        .app_cache_dir()
        .map_err(|error| ClientError::new("client_update_storage_error", error.to_string()))?;
    let relay_url = state
        .relay_settings
        .load()
        .map_err(|error| ClientError::new("relay_settings_error", error))?
        .filter(|url| !url.trim().is_empty())
        .ok_or_else(|| {
            ClientError::new("relay_url_not_configured", "relay URL is not configured")
        })?;
    let installer_path = store::installer_path(
        &app_cache_dir,
        &target,
        &relay_url,
        &update.version,
        &update.file_name,
    )?;
    if !store::cache_matches(
        &installer_path,
        &relay_url,
        &update.version,
        &update.file_name,
    ) {
        store::remove_installer(&installer_path);
        let download_path = format!(
            "/api/client-update/download?platform={}&architecture={}",
            target.platform, target.architecture
        );
        let bytes = {
            let client = authenticated_api(state).await?;
            client.get_bytes(&download_path).await?
        };
        store::write_installer_with_metadata(
            &installer_path,
            &relay_url,
            &update.version,
            &update.file_name,
            &bytes,
        )
        .map_err(|error| ClientError::new("client_update_storage_error", error.to_string()))?;
    }

    let pending = PendingUpdate {
        relay_url,
        version: update.version.clone(),
        file_name: update.file_name.clone(),
        downloaded_at: now_millis(),
        snoozed_until: None,
    };
    Ok(pending)
}
