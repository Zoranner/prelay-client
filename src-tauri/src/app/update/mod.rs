use std::path::Path;

mod install;
pub(crate) mod model;
mod relaunch;
mod remote;
mod startup;
mod store;

mod coordinator;

use tauri::AppHandle;

use crate::relay::client::ClientError;

pub use coordinator::UpdateCoordinator;
pub use model::{InstallOutcome, UpdatePhase, UpdateStatus};
pub(crate) use startup::{StartupOutcome, StartupUpdateState};

#[cfg(test)]
mod install_tests;
#[cfg(test)]
mod model_tests;
#[cfg(test)]
mod relaunch_tests;
#[cfg(test)]
mod startup_tests;
#[cfg(test)]
mod store_tests;

pub(crate) fn consume_relaunch_hidden(app_data_dir: &Path) -> bool {
    relaunch::consume(app_data_dir, model::CURRENT_VERSION)
}

pub(crate) fn apply_startup_update(
    app: &AppHandle,
    app_data_dir: &Path,
    start_silently: bool,
) -> StartupOutcome {
    startup::apply_pending_update(app, app_data_dir, start_silently)
}

#[tauri::command]
pub fn client_update_status(coordinator: tauri::State<'_, UpdateCoordinator>) -> UpdateStatus {
    coordinator.status()
}

#[tauri::command]
pub async fn client_update_check(
    coordinator: tauri::State<'_, UpdateCoordinator>,
) -> Result<(), ClientError> {
    coordinator
        .check()
        .await
        .map_err(|message| ClientError::new("client_update_coordinator_unavailable", message))
}

#[tauri::command]
pub async fn client_update_install(
    coordinator: tauri::State<'_, UpdateCoordinator>,
) -> Result<InstallOutcome, ClientError> {
    Ok(coordinator.install().await)
}

#[tauri::command]
pub async fn client_update_defer(
    coordinator: tauri::State<'_, UpdateCoordinator>,
) -> Result<(), ClientError> {
    coordinator
        .defer()
        .await
        .map_err(|message| ClientError::new("client_update_coordinator_unavailable", message))
}

#[tauri::command]
pub fn client_update_workspace_state(
    coordinator: tauri::State<'_, UpdateCoordinator>,
    dirty: bool,
) {
    coordinator.set_workspace(dirty);
}
