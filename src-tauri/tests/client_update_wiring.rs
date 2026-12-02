use std::{fs, path::PathBuf};

fn source_file(relative_path: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

#[test]
fn registers_the_client_update_lifecycle_commands() {
    let application = source_file("src/app/mod.rs");
    let commands = source_file("src/app/update/mod.rs");

    for name in [
        "client_update_status",
        "client_update_check",
        "client_update_install",
        "client_update_defer",
        "client_update_workspace_state",
    ] {
        assert!(
            application.contains(&format!("update::{name}")),
            "{name} is not registered"
        );
        assert!(
            commands.contains(&format!("fn {name}(")),
            "{name} is not defined"
        );
    }
    assert!(!application.contains("client_update_prepare"));
    assert!(!commands.contains("client_update_prepare"));
}

#[test]
fn window_changes_and_settle_reach_the_update_coordinator() {
    let application = source_file("src/app/mod.rs");
    let tray = source_file("src/preferences/tray.rs");
    let driver = source_file("src/app/update/coordinator/driver.rs");

    assert!(application.contains("preferences::tray::handle_window_event"));
    assert!(tray.contains("try_state::<UpdateCoordinator>()"));
    assert!(tray.contains("coordinator.evaluate()"));
    assert!(tray.contains("WindowEvent::Resized"));
    assert!(tray.contains("evaluate_client_update(window.app_handle())"));
    assert!(driver.contains("AUTO_INSTALL_SETTLE"));
    assert!(driver.contains("AutoInstallSettled"));
}

#[test]
fn relay_settings_changes_reach_every_consumer() {
    let settings = source_file("src/commands/settings.rs");
    let checks = source_file("src/extensions/checks.rs");
    let driver = source_file("src/app/update/coordinator/driver.rs");

    assert!(settings.contains("relay_settings_revision.bump()"));
    assert!(!settings.contains("relay_settings_changed"));
    assert!(checks.contains("relay_settings_revision.subscribe()"));
    assert!(driver.contains("relay_settings_revision.subscribe()"));
}
