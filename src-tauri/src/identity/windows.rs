use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WindowsIdentity {
    pub machine_id: String,
    pub account_sid: String,
    pub display_name: String,
    /// 计算机加入的 DNS 域名（如 `corp.example.com`），不是 NetBIOS 域名；
    /// 工作组、未加入域或读取失败时为 `None`。
    pub computer_domain: Option<String>,
}

pub trait IdentitySource {
    fn identity(&self) -> Result<WindowsIdentity, String>;
}

#[derive(Default)]
pub struct WindowsIdentitySource;

#[cfg(windows)]
impl IdentitySource for WindowsIdentitySource {
    fn identity(&self) -> Result<WindowsIdentity, String> {
        Ok(WindowsIdentity {
            machine_id: machine_id()?,
            account_sid: current_account_sid()?,
            display_name: current_display_name()
                .unwrap_or_else(|_| std::env::var("USERNAME").unwrap_or_default()),
            computer_domain: current_computer_domain(),
        })
    }
}

/// 读取计算机加入的 DNS 域名；工作组、未加入域或读取失败都按没有域处理。
#[cfg(windows)]
fn current_computer_domain() -> Option<String> {
    if !is_domain_joined() {
        return None;
    }

    read_dns_computer_domain()
}

/// 只判断计算机是否加入了域，不读取 `NetGetJoinInformation` 返回的 NetBIOS 域名。
#[cfg(windows)]
fn is_domain_joined() -> bool {
    use windows::{
        core::{PCWSTR, PWSTR},
        Win32::NetworkManagement::NetManagement::{
            NetApiBufferFree, NetGetJoinInformation, NetSetupDomainName, NetSetupUnknownStatus,
        },
    };

    let mut buffer = PWSTR::null();
    let mut status = NetSetupUnknownStatus;
    // NERR_Success 为 0；失败时不会分配输出缓冲区。
    let joined = unsafe { NetGetJoinInformation(PCWSTR::null(), &mut buffer, &mut status) } == 0
        && status == NetSetupDomainName;

    if !buffer.is_null() {
        unsafe {
            let _ = NetApiBufferFree(Some(buffer.as_ptr().cast()));
        }
    }

    joined
}

#[cfg(windows)]
fn read_dns_computer_domain() -> Option<String> {
    use windows::{
        core::PWSTR,
        Win32::System::SystemInformation::{ComputerNameDnsDomain, GetComputerNameExW},
    };

    let mut length = 0_u32;
    // 空缓冲区调用返回 `ERROR_MORE_DATA`，并把所需长度（含结尾 NUL）写入 length。
    let _ = unsafe { GetComputerNameExW(ComputerNameDnsDomain, None, &mut length) };
    if length == 0 {
        return None;
    }

    let mut buffer = vec![0_u16; usize::try_from(length).ok()?];
    // 成功后 length 是实际写入的字符数，不含结尾 NUL。
    if unsafe {
        GetComputerNameExW(
            ComputerNameDnsDomain,
            Some(PWSTR(buffer.as_mut_ptr())),
            &mut length,
        )
    }
    .is_err()
    {
        return None;
    }

    let length = usize::try_from(length).ok()?;
    let value = String::from_utf16(buffer.get(..length)?).ok()?;
    normalize_computer_domain(&value)
}

#[cfg(any(windows, test))]
fn normalize_computer_domain(value: &str) -> Option<String> {
    let value = value.trim().trim_end_matches('.');
    if value.is_empty() {
        None
    } else {
        Some(value.to_ascii_lowercase())
    }
}

#[cfg(windows)]
fn current_display_name() -> Result<String, String> {
    use windows::{
        core::PWSTR,
        Win32::Security::Authentication::Identity::{GetUserNameExW, NameDisplay},
    };

    let mut length = 0;
    unsafe {
        let _ = GetUserNameExW(NameDisplay, None, &mut length);
    }
    if length == 0 {
        return Err("unable to determine current Windows display name size".into());
    }

    let mut value = vec![0_u16; length as usize];
    let read = unsafe { GetUserNameExW(NameDisplay, Some(PWSTR(value.as_mut_ptr())), &mut length) };
    if !read {
        return Err(format!(
            "unable to read current Windows display name: {}",
            std::io::Error::last_os_error()
        ));
    }
    string_from_wide(&value).ok_or_else(|| "Windows display name is not valid UTF-16".into())
}

#[cfg(not(windows))]
impl IdentitySource for WindowsIdentitySource {
    fn identity(&self) -> Result<WindowsIdentity, String> {
        Err("Prelay desktop client requires Windows identity APIs".into())
    }
}

#[cfg(windows)]
fn machine_id() -> Result<String, String> {
    use windows::{
        core::PCWSTR,
        Win32::{
            Foundation::WIN32_ERROR,
            System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ},
        },
    };

    let sub_key = wide("SOFTWARE\\Microsoft\\Cryptography");
    let value_name = wide("MachineGuid");
    let mut byte_count = 0;

    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            PCWSTR::from_raw(sub_key.as_ptr()),
            PCWSTR::from_raw(value_name.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut byte_count),
        )
    };
    if status != WIN32_ERROR(0) {
        return Err(format!(
            "unable to read Windows machine identifier: {}",
            status.0
        ));
    }

    let mut value = vec![0u16; byte_count as usize / std::mem::size_of::<u16>()];
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            PCWSTR::from_raw(sub_key.as_ptr()),
            PCWSTR::from_raw(value_name.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(value.as_mut_ptr().cast()),
            Some(&mut byte_count),
        )
    };
    if status != WIN32_ERROR(0) {
        return Err(format!(
            "unable to read Windows machine identifier: {}",
            status.0
        ));
    }

    string_from_wide(&value).ok_or_else(|| "Windows machine identifier is not valid UTF-16".into())
}

#[cfg(windows)]
fn current_account_sid() -> Result<String, String> {
    use std::ptr;
    use windows::{
        core::PWSTR,
        Win32::{
            Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL},
            Security::{
                Authorization::ConvertSidToStringSidW, GetTokenInformation, TokenUser, TOKEN_QUERY,
                TOKEN_USER,
            },
            System::Threading::{GetCurrentProcess, OpenProcessToken},
        },
    };

    let mut token = HANDLE::default();
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)
            .map_err(|error| format!("unable to open current Windows account token: {error}"))?;
    }

    let result = (|| unsafe {
        let mut byte_count = 0;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut byte_count);
        if byte_count == 0 {
            return Err("unable to determine current Windows account SID size".into());
        }

        let mut token_user = vec![0u8; byte_count as usize];
        GetTokenInformation(
            token,
            TokenUser,
            Some(token_user.as_mut_ptr().cast()),
            byte_count,
            &mut byte_count,
        )
        .map_err(|error| format!("unable to read current Windows account SID: {error}"))?;

        let token_user = ptr::read_unaligned(token_user.as_ptr().cast::<TOKEN_USER>());
        let mut sid = PWSTR::null();
        ConvertSidToStringSidW(token_user.User.Sid, &mut sid)
            .map_err(|error| format!("unable to format current Windows account SID: {error}"))?;
        let sid_text = sid
            .to_string()
            .map_err(|error| format!("current Windows account SID is not valid UTF-16: {error}"));
        let _ = LocalFree(Some(HLOCAL(sid.0.cast())));
        sid_text
    })();

    unsafe {
        let _ = CloseHandle(token);
    }
    result
}

#[cfg(windows)]
fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn string_from_wide(value: &[u16]) -> Option<String> {
    let end = value.iter().position(|character| *character == 0)?;
    String::from_utf16(&value[..end]).ok()
}

#[cfg(test)]
mod tests {
    use super::normalize_computer_domain;

    #[test]
    fn normalizes_dns_domain_case_and_trailing_dot() {
        assert_eq!(
            normalize_computer_domain(" RD.KIM. "),
            Some("rd.kim".into())
        );
        assert_eq!(
            normalize_computer_domain("corp.example.com..."),
            Some("corp.example.com".into())
        );
    }

    #[test]
    fn treats_empty_or_dot_only_dns_domains_as_absent() {
        assert_eq!(normalize_computer_domain(""), None);
        assert_eq!(normalize_computer_domain("   "), None);
        assert_eq!(normalize_computer_domain(" . "), None);
    }
}
