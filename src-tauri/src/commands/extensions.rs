use std::path::PathBuf;

use crate::{
    extensions::{
        install_extension, list_extensions, read_extension_readme, read_install_preview,
        uninstall_extension, CatalogKind, ExtensionCatalogSnapshot, ExtensionInstallPreview,
        ExtensionInstallRequest, ExtensionInstallResult, ExtensionPackage, SyncProgressEvent,
        SYNC_EVENT,
    },
    relay::client::ClientError,
    NativeState,
};

fn user_home() -> Result<PathBuf, ClientError> {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .ok_or_else(|| ClientError::new("local_extensions_error", "USERPROFILE is unavailable"))
}

#[tauri::command]
pub async fn extensions_list(
    state: tauri::State<'_, NativeState>,
    kind: CatalogKind,
) -> Result<ExtensionCatalogSnapshot, ClientError> {
    let home = user_home()?;
    list_extensions(&home, &state, kind).await
}

#[tauri::command]
pub async fn extension_readme(
    state: tauri::State<'_, NativeState>,
    package: ExtensionPackage,
) -> Result<String, ClientError> {
    read_extension_readme(&state, &package).await
}

#[tauri::command]
pub async fn extensions_install_preview(
    state: tauri::State<'_, NativeState>,
    package: ExtensionPackage,
) -> Result<ExtensionInstallPreview, ClientError> {
    let home = user_home()?;
    read_install_preview(&home, &state, &package).await
}

#[tauri::command]
pub async fn extensions_install(
    state: tauri::State<'_, NativeState>,
    request: ExtensionInstallRequest,
) -> Result<ExtensionInstallResult, ClientError> {
    let home = user_home()?;
    let _activity = state.extension_activity.enter().await;
    install_extension(&home, &state, &request).await
}

#[tauri::command]
pub async fn extensions_policy_sync(
    app: tauri::AppHandle,
    state: tauri::State<'_, NativeState>,
) -> Result<crate::extensions::PolicyOutcome, ClientError> {
    let home = user_home()?;
    let _activity = state.extension_activity.enter().await;
    let progress = |name: &str, phase| {
        use tauri::Emitter;
        let _ = app.emit(
            SYNC_EVENT,
            SyncProgressEvent {
                name: name.to_string(),
                phase,
            },
        );
    };
    crate::extensions::reconcile(&home, &state, &progress).await
}

#[tauri::command]
pub async fn extensions_uninstall(
    state: tauri::State<'_, NativeState>,
    package: String,
) -> Result<ExtensionInstallResult, ClientError> {
    let home = user_home()?;
    let _activity = state.extension_activity.enter().await;
    uninstall_extension(&home, &package)?;
    Ok(ExtensionInstallResult {
        message: format!("已卸载{package}。"),
        review: Vec::new(),
        warning: None,
    })
}
