use serde_json::json;

use super::AgentInstallStatus;

#[test]
fn serializes_download_progress_for_the_frontend() {
    let value = serde_json::to_value(AgentInstallStatus::downloading("26.1.0", Some(38))).unwrap();

    assert_eq!(
        value,
        json!({
            "phase": "downloading",
            "version": "26.1.0",
            "downloadProgress": 38
        })
    );
}

#[test]
fn omits_download_progress_when_the_response_has_no_length() {
    let value = serde_json::to_value(AgentInstallStatus::downloading("26.1.0", None)).unwrap();

    assert_eq!(
        value,
        json!({
            "phase": "downloading",
            "version": "26.1.0"
        })
    );
}
