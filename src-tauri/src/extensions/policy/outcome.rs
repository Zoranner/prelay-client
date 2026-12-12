//! 对账结果与失败描述。

use std::collections::BTreeMap;

use crate::relay::client::ClientError;

use super::super::model::HookReviewItem;

#[derive(Debug, Default, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyOutcome {
    pub uninstalled: Vec<String>,
    pub installed: Vec<String>,
    pub skipped: Vec<PolicySkip>,
    pub failed: Vec<PolicyFailure>,
    pub warnings: Vec<String>,
    pub review: Vec<HookReviewItem>,
    pub error: Option<PolicyFailure>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicySkip {
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyFailure {
    pub name: String,
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<BTreeMap<String, String>>,
}

impl PolicyFailure {
    pub(crate) fn from_error(name: &str, error: &ClientError) -> Self {
        Self {
            name: name.to_string(),
            code: error.code().to_string(),
            message: error.message.clone(),
            details: error.details.clone(),
        }
    }
}

pub(super) fn failure(name: &str, error: &ClientError) -> PolicyFailure {
    PolicyFailure::from_error(name, error)
}
