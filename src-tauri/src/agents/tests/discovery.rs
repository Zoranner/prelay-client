use std::fs;
#[cfg(windows)]
use std::time::{Duration, Instant};

use tempfile::tempdir;

#[cfg(windows)]
use super::super::command_client_version;
use super::super::{
    agent_status_with, command_path_in, command_version_from_output, AgentInstallation,
    AgentInstallationForm,
};
#[cfg(windows)]
use super::super::{chatgpt_offline_install_version, chatgpt_package_version, newest_version};
#[cfg(windows)]
use super::super::{match_offline_chatgpt_install, OfflineChatgptInstall};
#[cfg(windows)]
use super::write;

#[test]
fn merges_cli_and_desktop_installations_into_one_status() {
    let status = agent_status_with(|| {
        vec![
            AgentInstallation {
                form: AgentInstallationForm::Cli,
                version: Some("0.83.0".to_string()),
            },
            AgentInstallation {
                form: AgentInstallationForm::Desktop,
                version: Some("26.901.6511.0".to_string()),
            },
        ]
    });

    assert!(status.installed);
    assert_eq!(status.version.as_deref(), Some("0.83.0"));
    assert_eq!(status.installations.len(), 2);
}

#[test]
fn falls_back_to_the_desktop_version_without_a_cli() {
    let status = agent_status_with(|| {
        vec![AgentInstallation {
            form: AgentInstallationForm::Desktop,
            version: Some("26.901.6511.0".to_string()),
        }]
    });

    assert!(status.installed);
    assert_eq!(status.version.as_deref(), Some("26.901.6511.0"));
}

#[test]
fn reports_an_uninstalled_agent_when_no_installation_form_is_detected() {
    let status = agent_status_with(Vec::new);

    assert!(!status.installed);
    assert_eq!(status.version, None);
    assert!(status.installations.is_empty());
}

#[test]
fn extracts_a_semantic_version_from_command_output() {
    assert_eq!(
        command_version_from_output("codex-cli 0.83.0\n"),
        Some("0.83.0".to_string())
    );
    assert_eq!(
        command_version_from_output("Agent CLI v2.1.17\n"),
        Some("2.1.17".to_string())
    );
    assert_eq!(command_version_from_output("unknown"), None);
}

#[cfg(windows)]
#[test]
fn reads_a_version_from_a_command_that_finishes_within_five_seconds() {
    let directory = tempdir().unwrap();
    let command = directory.path().join("slow-version.cmd");
    write(
        &command,
        "@ping -n 4 127.0.0.1 >nul\r\n@echo agent 1.2.3\r\n",
    );

    let started_at = Instant::now();
    assert_eq!(command_client_version(&command), Some("1.2.3".to_string()));
    assert!(started_at.elapsed() >= Duration::from_millis(2_800));
}

#[cfg(windows)]
#[test]
fn reads_the_version_from_a_chatgpt_package_full_name() {
    assert_eq!(
        chatgpt_package_version("OpenAI.Codex_26.818.8289.0_x64__2p2nqsd0c76g0").as_deref(),
        Some("26.818.8289.0")
    );
    assert_eq!(
        chatgpt_package_version("NotCodex_99.0.0.0_x64__2p2nqsd0c76g0"),
        None
    );
    assert_eq!(
        chatgpt_package_version("OpenAI.Codex_26.818_x64__2p2nqsd0c76g0"),
        None
    );
}

#[cfg(windows)]
#[test]
fn matches_the_offline_chatgpt_installation_registration() {
    assert_eq!(
        chatgpt_offline_install_version("ChatGPT 26.901.6511.0", "OpenAI", "26.901.6511.0")
            .as_deref(),
        Some("26.901.6511.0")
    );
    assert_eq!(
        chatgpt_offline_install_version("ChatGPT 26.901.6511.0", "openai", "26.901.6511.0")
            .as_deref(),
        Some("26.901.6511.0")
    );
    assert_eq!(
        chatgpt_offline_install_version("ChatGPT 26.901.6511.0", "Other", "26.901.6511.0"),
        None
    );
    assert_eq!(
        chatgpt_offline_install_version("Codex 0.9.0", "OpenAI", "0.9.0"),
        None
    );
}

#[cfg(windows)]
#[test]
fn keeps_the_offline_installation_directory_for_process_detection() {
    assert_eq!(
        match_offline_chatgpt_install(
            "ChatGPT 26.1.0",
            "OpenAI",
            "26.1.0",
            Some(r"C:\Users\me\AppData\Local\Programs\ChatGPT")
        ),
        Some(OfflineChatgptInstall {
            version: "26.1.0".to_string(),
            install_location: Some(std::path::PathBuf::from(
                r"C:\Users\me\AppData\Local\Programs\ChatGPT"
            )),
        })
    );
    assert_eq!(
        match_offline_chatgpt_install("ChatGPT 26.1.0", "OpenAI", "26.1.0", Some("  ")),
        Some(OfflineChatgptInstall {
            version: "26.1.0".to_string(),
            install_location: None,
        })
    );
    assert_eq!(
        match_offline_chatgpt_install("ChatGPT 26.1.0", "Other", "26.1.0", None),
        None
    );
}

#[cfg(windows)]
#[test]
fn uses_the_newest_version_across_chatgpt_installation_sources() {
    assert_eq!(
        newest_version(["26.803.10989.0".to_string(), "26.901.6511.0".to_string(),]).as_deref(),
        Some("26.901.6511.0")
    );
    assert_eq!(newest_version(Vec::<String>::new()), None);
}

#[test]
fn finds_windows_command_shims_on_path() {
    let directory = tempdir().unwrap();
    let bin = directory.path().join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(bin.join("codex.cmd"), "").unwrap();

    assert!(command_path_in("codex", &[bin], &[".exe".to_string(), ".cmd".to_string()]).is_some());
    assert!(command_path_in("codex", &[], &[".exe".to_string(), ".cmd".to_string()]).is_none());
}
