use std::fs;

use prelay_protocol::ClientUpdateTarget;
use tempfile::tempdir;

use super::{
    model::PendingUpdate,
    store::{
        clear, installer_path, load, load_valid, pending_path, read, save,
        write_installer_with_metadata,
    },
};

const RELAY_URL: &str = "https://relay.example.com";

fn pending(version: &str) -> PendingUpdate {
    PendingUpdate {
        relay_url: RELAY_URL.to_string(),
        version: version.to_string(),
        file_name: format!("Prelay_{version}_x64-setup.exe"),
        downloaded_at: 1,
        snoozed_until: None,
    }
}

fn target() -> ClientUpdateTarget {
    ClientUpdateTarget {
        platform: "windows".to_string(),
        architecture: "x64".to_string(),
    }
}

#[test]
fn saves_loads_and_clears_pending() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path();
    assert_eq!(load(app_data_dir), None);

    let record = pending("0.2.0");
    save(app_data_dir, &record).unwrap();
    assert_eq!(load(app_data_dir), Some(record));
    assert!(pending_path(app_data_dir).is_file());

    clear(app_data_dir).unwrap();
    assert_eq!(load(app_data_dir), None);
    clear(app_data_dir).unwrap();
}

#[test]
fn corrupt_pending_record_is_cleared() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    let path = pending_path(&app_data_dir);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "{not json").unwrap();

    assert!(read(&app_data_dir).is_err());
    assert_eq!(
        load_valid(
            &app_data_dir,
            &app_cache_dir,
            "0.1.0",
            &target(),
            Some(RELAY_URL)
        ),
        None
    );
    assert!(!path.exists());
}

#[test]
fn loads_only_newer_pending_with_installer_present() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    let record = pending("0.2.0");
    save(&app_data_dir, &record).unwrap();

    assert_eq!(
        load_valid(
            &app_data_dir,
            &app_cache_dir,
            "0.1.0",
            &target(),
            Some(RELAY_URL)
        ),
        None
    );

    // 缺安装包时记录已被清理，重新写入后再补齐安装包。
    save(&app_data_dir, &record).unwrap();
    let installer = installer_path(
        &app_cache_dir,
        &target(),
        RELAY_URL,
        &record.version,
        &record.file_name,
    )
    .unwrap();
    write_installer_with_metadata(
        &installer,
        RELAY_URL,
        &record.version,
        &record.file_name,
        b"installer",
    )
    .unwrap();

    assert_eq!(
        load_valid(
            &app_data_dir,
            &app_cache_dir,
            "0.1.0",
            &target(),
            Some(RELAY_URL)
        ),
        Some(record.clone())
    );
    assert_eq!(
        load_valid(
            &app_data_dir,
            &app_cache_dir,
            "0.2.0",
            &target(),
            Some(RELAY_URL)
        ),
        None
    );
}

#[test]
fn rejects_a_cache_whose_content_no_longer_matches_its_metadata() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    let record = pending("0.2.0");
    save(&app_data_dir, &record).unwrap();
    let installer = installer_path(
        &app_cache_dir,
        &target(),
        RELAY_URL,
        &record.version,
        &record.file_name,
    )
    .unwrap();
    write_installer_with_metadata(
        &installer,
        RELAY_URL,
        &record.version,
        &record.file_name,
        b"installer",
    )
    .unwrap();
    fs::write(&installer, b"tampered").unwrap();

    assert_eq!(
        load_valid(
            &app_data_dir,
            &app_cache_dir,
            "0.1.0",
            &target(),
            Some(RELAY_URL)
        ),
        None
    );
    assert!(!installer.exists());
}

#[test]
fn clears_pending_records_that_are_not_nsis_setup_packages() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    let mut record = pending("0.2.0");
    record.file_name = "Prelay_0.2.0_x64.exe".to_string();
    save(&app_data_dir, &record).unwrap();
    let installer = installer_path(
        &app_cache_dir,
        &target(),
        RELAY_URL,
        &record.version,
        &record.file_name,
    )
    .unwrap();
    write_installer_with_metadata(
        &installer,
        RELAY_URL,
        &record.version,
        &record.file_name,
        b"installer",
    )
    .unwrap();

    assert_eq!(
        load_valid(
            &app_data_dir,
            &app_cache_dir,
            "0.1.0",
            &target(),
            Some(RELAY_URL)
        ),
        None
    );
    assert_eq!(load(&app_data_dir), None);
}

#[test]
fn rejects_pending_from_another_relay_and_removes_its_cache() {
    let directory = tempdir().unwrap();
    let app_data_dir = directory.path().join("data");
    let app_cache_dir = directory.path().join("cache");
    let record = pending("0.2.0");
    save(&app_data_dir, &record).unwrap();
    let installer = installer_path(
        &app_cache_dir,
        &target(),
        RELAY_URL,
        &record.version,
        &record.file_name,
    )
    .unwrap();
    write_installer_with_metadata(
        &installer,
        RELAY_URL,
        &record.version,
        &record.file_name,
        b"installer",
    )
    .unwrap();

    assert_eq!(
        load_valid(
            &app_data_dir,
            &app_cache_dir,
            "0.1.0",
            &target(),
            Some("https://other.example.com")
        ),
        None
    );
    assert_eq!(load(&app_data_dir), None);
    assert!(!installer.exists());
}

#[test]
fn rejects_unsafe_installer_paths() {
    let installer = installer_path(
        std::path::Path::new("cache"),
        &target(),
        RELAY_URL,
        "0.2.0",
        "Prelay_0.2.0_x64-setup.exe",
    )
    .unwrap();
    assert_eq!(
        installer,
        std::path::Path::new("cache")
            .join("updates")
            .join("windows")
            .join("x64")
            .join(super::store::relay_cache_key(RELAY_URL))
            .join("0.2.0")
            .join("Prelay_0.2.0_x64-setup.exe")
    );
    assert!(installer_path(
        std::path::Path::new("cache"),
        &target(),
        RELAY_URL,
        "../0.2.0",
        "Prelay_0.2.0_x64-setup.exe",
    )
    .is_err());
}
