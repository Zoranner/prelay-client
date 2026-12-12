//! 扩展域的统一错误构造。
//!
//! 一个错误码只表达一种用户可行动的问题；`message` 保留英文诊断，
//! 界面文案由前端按 `code` + `details` 渲染，避免同一码出现多套用户文案。

use crate::relay::client::ClientError;

pub(crate) const KIND_SKILL: &str = "skill";
pub(crate) const KIND_MCP: &str = "mcp";
pub(crate) const KIND_HOOK: &str = "hook";
pub(crate) const KIND_RULE: &str = "rule";
pub(crate) const MEMBER_GLOBAL_RULE: &str = "全局规则";

/// 目标已由另一个扩展包声明，覆盖也不能绕过。
pub(crate) fn owned_elsewhere(package: &str, owner: &str, kind: &str, member: &str) -> ClientError {
    ClientError::new(
        "extension_owned_by_other",
        format!("{package} conflicts with {owner} on {kind} {member}"),
    )
    .with_details([
        ("package", package.to_owned()),
        ("kind", kind.to_owned()),
        ("member", member.to_owned()),
        ("owner", owner.to_owned()),
    ])
}

/// 目标位置已有不受任何扩展管理的内容，确认后可以覆盖。
pub(crate) fn unmanaged_target(kind: &str, member: &str) -> ClientError {
    ClientError::new(
        "extension_target_unmanaged",
        format!("{kind} {member} exists without an owning package"),
    )
    .with_details([("kind", kind.to_owned()), ("member", member.to_owned())])
}

/// 全局规则由另一个规则包管理；切换允许，但会替换并备份原内容。
pub(crate) fn rule_owned_by_other(owner: &str) -> ClientError {
    ClientError::new(
        "extension_target_exists",
        format!("the global rule is managed by package {owner}"),
    )
    .with_details([("owner", owner.to_owned())])
}

/// 本机扩展状态存在重复声明，本轮没有继续执行。
pub(crate) fn state_conflict(action: &str) -> ClientError {
    ClientError::new(
        "local_extensions_conflict",
        "extension state has conflicting ownership",
    )
    .with_details([("action", action.to_owned())])
}

/// 本机扩展状态版本高于客户端支持范围。
pub(crate) fn readonly(action: &str) -> ClientError {
    ClientError::new(
        "local_extensions_readonly",
        "extension state is newer than this client supports",
    )
    .with_details([("action", action.to_owned())])
}

/// 安装包没有下载完成，本轮跳过。
pub(crate) fn bundle_missing() -> ClientError {
    ClientError::new(
        "extension_bundle_missing",
        "the extension bundle was not downloaded",
    )
}
