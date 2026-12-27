use std::path::Path;

use prelay_protocol::AgentUpdateTarget;

use super::remote::AgentUpdatePackage;
use super::store::installer_path;

fn target() -> AgentUpdateTarget {
    AgentUpdateTarget {
        platform: "windows".to_string(),
        architecture: "x64".to_string(),
    }
}

fn package() -> AgentUpdatePackage {
    AgentUpdatePackage {
        version: "26.1.0".to_string(),
        file_name: "OpenAI.Codex_26.1.0_x64.exe".to_string(),
        download_path: "/api/updates/agent/download?platform=windows&architecture=x64".to_string(),
    }
}

#[test]
fn stores_agent_packages_under_the_agent_update_cache() {
    let path = installer_path(
        Path::new("cache"),
        &target(),
        "https://relay.example",
        &package(),
    )
    .unwrap();

    assert!(path.starts_with(Path::new("cache").join("agent-update")));
    assert!(path.ends_with(
        Path::new("windows")
            .join("x64")
            .join("26.1.0")
            .join("OpenAI.Codex_26.1.0_x64.exe")
    ));
}

#[test]
fn rejects_unsafe_agent_package_components() {
    let mut invalid_package = package();
    invalid_package.file_name = "../OpenAI.Codex.exe".to_string();
    assert_eq!(
        installer_path(
            Path::new("cache"),
            &target(),
            "https://relay.example",
            &invalid_package
        )
        .unwrap_err()
        .code(),
        "agent_update_invalid"
    );
    assert!(installer_path(Path::new("cache"), &target(), " ", &package()).is_err());
}
