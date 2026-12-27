use prelay_protocol::{AgentUpdateResponse, AgentUpdateTarget};

use super::remote::{update_path, validate_update};

fn target() -> AgentUpdateTarget {
    AgentUpdateTarget {
        platform: "windows".to_string(),
        architecture: "x64".to_string(),
    }
}

#[test]
fn builds_the_agent_update_query_path() {
    assert_eq!(
        update_path(&target()),
        "/api/updates/agent?platform=windows&architecture=x64"
    );
}

#[test]
fn accepts_a_matching_agent_update_response() {
    let package = validate_update(
        AgentUpdateResponse {
            version: "26.1.0".to_string(),
            file_name: "OpenAI.Codex_26.1.0_x64.exe".to_string(),
            download_path: "/api/updates/agent/download?platform=windows&architecture=x64"
                .to_string(),
        },
        &target(),
    )
    .unwrap();

    assert_eq!(package.version, "26.1.0");
    assert_eq!(package.file_name, "OpenAI.Codex_26.1.0_x64.exe");
}

#[test]
fn rejects_mismatched_agent_update_metadata() {
    for response in [
        AgentUpdateResponse {
            version: "26.1".to_string(),
            file_name: "OpenAI.Codex_26.1.0_x64.exe".to_string(),
            download_path: "/api/updates/agent/download?platform=windows&architecture=x64"
                .to_string(),
        },
        AgentUpdateResponse {
            version: "26.1.0".to_string(),
            file_name: "OpenAI.Codex_26.1.0_x64.msi".to_string(),
            download_path: "/api/updates/agent/download?platform=windows&architecture=x64"
                .to_string(),
        },
        AgentUpdateResponse {
            version: "26.1.0".to_string(),
            file_name: "OpenAI.Codex_26.1.0_x64.exe".to_string(),
            download_path: "/api/updates/client/download?platform=windows&architecture=x64"
                .to_string(),
        },
    ] {
        assert_eq!(
            validate_update(response, &target()).unwrap_err().code(),
            "agent_update_invalid"
        );
    }
}
