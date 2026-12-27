use std::{path::Path, process::ExitStatus};

#[cfg(windows)]
use std::path::PathBuf;

use crate::{agents::chatgpt_desktop_install_state, relay::client::ClientError};

pub(super) fn installer_arguments() -> Vec<&'static str> {
    vec!["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-"]
}

#[cfg(all(windows, test))]
pub(super) fn path_is_within_install_dir(process_path: &Path, install_dir: &Path) -> bool {
    normalize_path(install_dir).is_some_and(|install_dir| {
        normalize_path(process_path)
            .is_some_and(|process_path| process_path.starts_with(install_dir))
    })
}

#[cfg(windows)]
fn normalize_path(path: &Path) -> Option<PathBuf> {
    // 注册表安装路径可能是 junction、符号链接或 8.3 短名，进程镜像路径却是解析后的真实路径；
    // 先取最终路径再比较，否则同一目录会被判成两个不同位置。
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = resolved.to_string_lossy().replace('/', "\\");
    let text = match text.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => text.strip_prefix(r"\\?\").unwrap_or(&text).to_string(),
    };
    let text = text.trim_end_matches('\\');
    (!text.is_empty()).then(|| PathBuf::from(text.to_lowercase()))
}

pub(super) fn install_directory_has_process(install_dir: &Path) -> Result<bool, ClientError> {
    install_directory_has_process_impl(install_dir)
}

#[cfg(windows)]
fn install_directory_has_process_impl(install_dir: &Path) -> Result<bool, ClientError> {
    use windows::{
        core::PWSTR,
        Win32::{
            Foundation::{CloseHandle, HANDLE},
            System::{
                Diagnostics::ToolHelp::{
                    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
                    TH32CS_SNAPPROCESS,
                },
                Threading::{
                    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
                    PROCESS_QUERY_LIMITED_INFORMATION,
                },
            },
        },
    };

    struct Handle(HANDLE);

    impl Drop for Handle {
        fn drop(&mut self) {
            let _ = unsafe { CloseHandle(self.0) };
        }
    }

    fn process_path(process_id: u32) -> Option<PathBuf> {
        let process =
            unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) }.ok()?;
        let _process = Handle(process);
        let mut buffer = vec![0u16; 32_768];
        let mut length = buffer.len() as u32;
        unsafe {
            QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut length,
            )
        }
        .ok()?;
        let path = String::from_utf16(&buffer[..length as usize]).ok()?;
        Some(PathBuf::from(path))
    }

    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }.map_err(|error| {
        ClientError::new(
            "agent_update_process_check_failed",
            format!("unable to enumerate processes: {error}"),
        )
    })?;
    let _snapshot = Handle(snapshot);
    let Some(install_dir) = normalize_path(install_dir) else {
        return Ok(false);
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    if unsafe { Process32FirstW(snapshot, &mut entry) }.is_err() {
        return Ok(false);
    }
    loop {
        if process_path(entry.th32ProcessID)
            .and_then(|process_path| normalize_path(&process_path))
            .is_some_and(|process_path| process_path.starts_with(&install_dir))
        {
            return Ok(true);
        }
        if unsafe { Process32NextW(snapshot, &mut entry) }.is_err() {
            break;
        }
    }
    Ok(false)
}

#[cfg(not(windows))]
fn install_directory_has_process_impl(_install_dir: &Path) -> Result<bool, ClientError> {
    Ok(false)
}

pub(super) async fn install(
    installer_path: &Path,
    expected_version: &str,
) -> Result<(), ClientError> {
    if !installer_path.is_file() {
        return Err(ClientError::new(
            "agent_update_install_failed",
            "agent update installer is unavailable",
        ));
    }
    let status = tokio::process::Command::new(installer_path)
        .args(installer_arguments())
        .status()
        .await
        .map_err(|error| {
            ClientError::new(
                "agent_update_install_failed",
                format!("unable to start agent update installer: {error}"),
            )
        })?;
    ensure_success(status)?;
    let installed = chatgpt_desktop_install_state();
    if installed.offline.map(|offline| offline.version).as_deref() != Some(expected_version) {
        return Err(ClientError::new(
            "agent_update_install_failed",
            "installed agent version does not match the update version",
        ));
    }
    Ok(())
}

fn ensure_success(status: ExitStatus) -> Result<(), ClientError> {
    if status.success() {
        Ok(())
    } else {
        Err(ClientError::new(
            "agent_update_install_failed",
            format!("agent update installer exited with {status}"),
        ))
    }
}
