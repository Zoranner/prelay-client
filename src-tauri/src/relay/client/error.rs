use std::fmt;

use prelay_protocol::ProtocolErrorCode;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize)]
pub struct ClientError {
    pub code: String,
    pub message: String,
    /// 服务端按计算机域拒绝注册时，附带本机读取并上报的 DNS 域名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub computer_domain: Option<String>,
}

impl ClientError {
    pub const MISSING_DEVICE_CREDENTIAL: &'static str = "missing_device_credential";

    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            computer_domain: None,
        }
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    /// 注册被计算机域策略拒绝时，附带本机上报的域名供界面提示。
    ///
    /// 只在该错误码上附加，避免其他错误把无关的域信息带到界面。
    pub(crate) fn with_computer_domain(mut self, domain: Option<&str>) -> Self {
        if self.code == ProtocolErrorCode::ComputerDomainNotAllowed.as_str() {
            self.computer_domain = domain.map(str::to_owned);
        }
        self
    }
}

impl fmt::Display for ClientError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ClientError {}

pub fn normalize_relay_url(value: &str) -> Result<String, ClientError> {
    let value = value.trim().trim_end_matches('/');
    if !(value.starts_with("https://") || value.starts_with("http://")) {
        return Err(ClientError::new(
            "invalid_relay_url",
            "PROVIDER_RELAY_URL must be an HTTP or HTTPS URL",
        ));
    }
    Ok(value.to_owned())
}

pub(crate) fn credential_store_error(error: String) -> ClientError {
    ClientError::new("credential_store_error", error)
}

pub(crate) fn network_error(error: reqwest::Error) -> ClientError {
    let diagnostic = network_error_diagnostic(error);
    eprintln!("relay management request failed: {}", diagnostic);
    ClientError::new(
        "network_error",
        format!("unable to reach the relay management API: {diagnostic}"),
    )
}

fn network_error_diagnostic(error: reqwest::Error) -> String {
    format!("{:?}", error.without_url())
}

#[cfg(test)]
mod tests {
    use super::{network_error, network_error_diagnostic, ClientError};
    use std::net::TcpListener;

    #[test]
    fn attaches_the_local_domain_only_to_a_domain_rejection() {
        let rejected = ClientError::new("computer_domain_not_allowed", "rejected")
            .with_computer_domain(Some("rd.kim"));
        assert_eq!(rejected.computer_domain.as_deref(), Some("rd.kim"));
        let payload = serde_json::to_value(&rejected).expect("serialize a rejected domain error");
        assert_eq!(payload["computer_domain"], "rd.kim");

        let other = ClientError::new("forbidden", "rejected").with_computer_domain(Some("rd.kim"));
        assert_eq!(other.computer_domain, None);
        let payload = serde_json::to_value(&other).expect("serialize an unrelated error");
        assert!(payload.get("computer_domain").is_none());

        let unjoined =
            ClientError::new("computer_domain_not_allowed", "rejected").with_computer_domain(None);
        assert_eq!(unjoined.computer_domain, None);
    }

    #[test]
    fn network_error_logs_a_url_redacted_reqwest_diagnostic_and_keeps_a_stable_message() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("reserve unavailable relay port");
        let address = listener
            .local_addr()
            .expect("read unavailable relay address");
        drop(listener);
        let error = tauri::async_runtime::block_on(async move {
            reqwest::Client::builder()
                .no_proxy()
                .build()
                .expect("build HTTP client")
                .get(format!(
                    "http://diagnostic-user:diagnostic-secret@{address}"
                ))
                .send()
                .await
                .expect_err("unavailable relay must fail the request")
        });
        let diagnostic = network_error_diagnostic(error);

        assert!(diagnostic.contains("kind: Request"));
        assert!(diagnostic.contains("source:"));
        assert!(!diagnostic.contains("diagnostic-user"));
        assert!(!diagnostic.contains("diagnostic-secret"));

        let listener = TcpListener::bind("127.0.0.1:0").expect("reserve unavailable relay port");
        let address = listener
            .local_addr()
            .expect("read unavailable relay address");
        drop(listener);
        let error = tauri::async_runtime::block_on(async move {
            reqwest::Client::builder()
                .no_proxy()
                .build()
                .expect("build HTTP client")
                .get(format!("http://{address}"))
                .send()
                .await
                .expect_err("unavailable relay must fail the request")
        });
        let client_error = network_error(error);

        assert_eq!(client_error.code(), "network_error");
        assert!(client_error
            .message
            .starts_with("unable to reach the relay management API: reqwest::Error"));
        assert!(!client_error.message.contains("diagnostic-user"));
        assert!(!client_error.message.contains("diagnostic-secret"));
    }
}

pub(crate) async fn response_error(response: reqwest::Response) -> ClientError {
    let status = response.status();
    let parsed = response
        .json::<ServerErrorEnvelope>()
        .await
        .ok()
        .map(|body| body.error.into_parts());
    compose_error(status, parsed)
}

fn compose_error(
    status: StatusCode,
    parsed: Option<(Option<String>, Option<String>)>,
) -> ClientError {
    let (server_code, server_message) = parsed.unwrap_or_default();
    let code = server_code.unwrap_or_else(|| status_code(status).to_owned());
    let message = if code == ProtocolErrorCode::Internal.as_str() {
        None
    } else {
        server_message
    }
    .unwrap_or_else(|| {
        if code == ProtocolErrorCode::IdentityAlreadyRegistered.as_str() {
            "this Windows identity is already registered and cannot be restored automatically"
                .into()
        } else {
            let reason = status.canonical_reason().unwrap_or("Unknown Status");
            format!("management API returned HTTP {} {reason}", status.as_u16())
        }
    });
    ClientError::new(code, message)
}

/// 客户端本地兜底码：服务端未返回可解析信封时按 HTTP 状态生成。
///
/// `forbidden`、`rate_limited`、`server_error` 不在管理 API 稳定码表中，
/// 其余分支复用 `ProtocolErrorCode` 的稳定取值。
fn status_code(status: StatusCode) -> &'static str {
    match status {
        StatusCode::UNAUTHORIZED => ProtocolErrorCode::InvalidCredential.as_str(),
        StatusCode::FORBIDDEN => "forbidden",
        StatusCode::NOT_FOUND => ProtocolErrorCode::NotFound.as_str(),
        StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => {
            ProtocolErrorCode::ValidationFailed.as_str()
        }
        StatusCode::TOO_MANY_REQUESTS => "rate_limited",
        status if status.is_server_error() => "server_error",
        _ => ProtocolErrorCode::Internal.as_str(),
    }
}

#[derive(Deserialize)]
struct ServerErrorEnvelope {
    error: ServerErrorBody,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ServerErrorBody {
    Structured {
        code: Option<String>,
        message: Option<String>,
    },
    Message(String),
}

impl ServerErrorBody {
    fn into_parts(self) -> (Option<String>, Option<String>) {
        match self {
            Self::Structured { code, message } => {
                (code, message.filter(|message| !message.trim().is_empty()))
            }
            Self::Message(message) => (None, (!message.trim().is_empty()).then_some(message)),
        }
    }
}

#[cfg(test)]
mod envelope_tests {
    use super::{compose_error, status_code, ServerErrorEnvelope};

    #[test]
    fn reads_the_management_error_envelope_with_its_code() {
        let envelope: ServerErrorEnvelope = serde_json::from_value(serde_json::json!({
            "error": {
                "code": "provider_not_visible",
                "message": "provider is not visible to identity"
            }
        }))
        .expect("management error envelope must parse");

        assert_eq!(
            envelope.error.into_parts(),
            (
                Some("provider_not_visible".to_string()),
                Some("provider is not visible to identity".to_string())
            )
        );
    }

    #[test]
    fn keeps_reading_unknown_codes_from_a_newer_server() {
        let envelope: ServerErrorEnvelope = serde_json::from_value(serde_json::json!({
            "error": { "code": "code_from_a_newer_server", "message": "future failure" }
        }))
        .expect("unknown codes must stay parseable");

        assert_eq!(
            envelope.error.into_parts(),
            (
                Some("code_from_a_newer_server".to_string()),
                Some("future failure".to_string())
            )
        );
    }

    #[test]
    fn still_reads_a_message_only_error_body() {
        let envelope: ServerErrorEnvelope =
            serde_json::from_value(serde_json::json!({ "error": "上游请求失败: 403 Forbidden" }))
                .expect("message-only error bodies must stay parseable");

        assert_eq!(
            envelope.error.into_parts(),
            (None, Some("上游请求失败: 403 Forbidden".to_string()))
        );
    }

    #[test]
    fn keeps_a_stable_code_from_a_5xx_envelope() {
        let error = compose_error(
            reqwest::StatusCode::SERVICE_UNAVAILABLE,
            Some((
                Some("provider_route_unavailable".to_string()),
                Some("no route is available".to_string()),
            )),
        );

        assert_eq!(error.code(), "provider_route_unavailable");
        assert_eq!(error.message, "no route is available");
    }

    #[test]
    fn falls_back_to_status_codes_without_an_envelope() {
        assert_eq!(status_code(reqwest::StatusCode::FORBIDDEN), "forbidden");
        assert_eq!(
            status_code(reqwest::StatusCode::TOO_MANY_REQUESTS),
            "rate_limited"
        );

        let error = compose_error(reqwest::StatusCode::BAD_GATEWAY, None);

        assert_eq!(error.code(), "server_error");
        assert!(error
            .message
            .starts_with("management API returned HTTP 502"));
    }
}
