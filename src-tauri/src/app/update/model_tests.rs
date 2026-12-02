use super::model::{
    is_at_least_version, is_newer_version, is_nsis_setup_file_name, is_safe_file_name,
    is_safe_path_component, is_safe_version, parse_version,
};

#[test]
fn compares_release_versions() {
    assert!(is_newer_version("0.2.0", "0.1.0"));
    assert!(!is_newer_version("0.1.0", "0.1.0"));
    assert!(!is_newer_version("next", "0.1.0"));
    assert!(is_at_least_version("0.2.0", "0.2.0"));
    assert!(!is_at_least_version("0.1.0", "0.2.0"));
    assert_eq!(parse_version("0.2.0"), Some([0, 2, 0]));
}

#[test]
fn rejects_unsafe_versions_and_file_names() {
    assert!(is_safe_version("0.2.0"));
    assert!(!is_safe_version("../0.2.0"));
    assert!(is_safe_path_component("x64"));
    assert!(!is_safe_path_component("../x64"));
    assert!(is_safe_file_name("Prelay_0.2.0_x64-setup.exe"));
    assert!(!is_safe_file_name("../Prelay.exe"));
    assert!(!is_safe_file_name("Prelay/../../evil.exe"));
    assert!(is_nsis_setup_file_name("Prelay_0.2.0_x64-setup.exe"));
    assert!(is_nsis_setup_file_name("Prelay_0.2.0_x64-SETUP.EXE"));
    assert!(!is_nsis_setup_file_name("Prelay_0.2.0_x64.exe"));
    assert!(!is_nsis_setup_file_name("Prelay_0.2.0_x64.msi"));
}
