import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

import {
  activityErrorText,
  errorText,
  toRelayError,
} from "../app/utils/errors";

const source = (path: string) =>
  readFileSync(new URL(`../app/${path}`, import.meta.url), "utf8");
const protocolSource = () =>
  readFileSync(
    new URL("../crates/protocol/src/error.rs", import.meta.url),
    "utf8",
  );

function macroCodes(pattern: RegExp): string[] {
  const block = pattern.exec(protocolSource())?.[1] ?? "";
  return [...block.matchAll(/=> "([a-z0-9_]+)"/g)].map((match) => match[1]);
}

const protocolErrorCodes = () =>
  macroCodes(/pub enum ProtocolErrorCode \{([\s\S]*?)\n\s*\}/);
const protocolActivityErrorCodes = () =>
  macroCodes(/pub struct ActivityErrorCode \{([\s\S]*?)\n\s*\}/);

test("管理 API 错误码使用中文文案", () => {
  const codes = protocolErrorCodes();

  expect(codes.length).toBeGreaterThanOrEqual(22);
  expect(codes).toContain("service_unavailable");
  for (const code of codes) {
    const text = errorText({ code, message: "server diagnostic" });

    expect(text).not.toBe("server diagnostic");
    expect(text).not.toBe("");
    expect(text).toMatch(/[\u4e00-\u9fa5]/);
  }
});

test("客户端本地错误码使用中文文案", () => {
  for (const code of [
    "network_error",
    "credential_store_error",
    "relay_settings_error",
    "relay_url_not_configured",
    "invalid_relay_url",
    "desktop_preferences_error",
    "local_agents_error",
    "local_agent_settings_error",
    "local_extensions_error",
    "local_extensions_conflict",
    "extension_owned_by_other",
    "extension_content_modified",
    "local_extensions_readonly",
    "invalid_response",
    "invalid_request",
    "missing_device_credential",
    "client_update_storage_error",
    "client_update_install_failed",
    "client_update_not_downloaded",
    "client_update_unsupported_platform",
    "invalid_client_update",
    "forbidden",
    "rate_limited",
    "server_error",
    "upstream_connect_timeout",
    "upstream_connect_failed",
    "upstream_test_failed",
    "upstream_status",
  ]) {
    const text = errorText({ code, message: "local diagnostic" });

    expect(text).not.toBe("local diagnostic");
    expect(text).toMatch(/[\u4e00-\u9fa5]/);
  }
});

test("未识别的错误码使用通用文案，不回显服务端诊断", () => {
  const error = { code: "code_from_a_newer_server", message: "future failure" };

  expect(errorText(error)).toBe("操作失败，请稍后重试。");
  expect(errorText(error)).not.toContain("future failure");
});

test("供应商上游故障使用中性文案", () => {
  expect(
    errorText({
      code: "provider_upstream_unavailable",
      message: "upstream request failed: status=403 Forbidden",
    }),
  ).toBe("该供应商的上游服务不可用。");
});

test("已知错误码不再暴露原始诊断", () => {
  const error = {
    code: "network_error",
    message: "reqwest::Error { kind: Request }",
  };

  expect(errorText(error)).toContain("无法连接");
  expect(errorText(error)).not.toContain("reqwest");
});

test("校验失败只显示客户端固定文案，不再回显服务端句子", () => {
  const error = {
    code: "validation_failed",
    message: "模型 gpt-6-luna 不在供应商“GoToken 套餐”的模型清单里，请先移除",
  };

  expect(errorText(error)).toBe("请求内容不合法。");
  expect(errorText(error)).not.toContain("gpt-6-luna");
});

test("计算机域不允许时显示本机上报的 DNS 域名，不回显服务端诊断", () => {
  const error = {
    code: "computer_domain_not_allowed",
    message: "client computer domain is not permitted",
    computer_domain: "rd.kim",
  };

  expect(errorText(error)).toBe(
    "当前计算机所在域 rd.kim 不在允许范围内，无法连接该服务。请联系管理员确认访问权限。",
  );
  expect(errorText(error)).not.toContain("client computer domain");
});

test("未检测到计算机域时提示无法连接并联系管理员", () => {
  const error = {
    code: "computer_domain_not_allowed",
    message: "client computer domain is not permitted",
  };
  const text =
    "未检测到当前计算机所在域，无法连接该服务。请联系管理员确认访问权限。";

  expect(errorText(error)).toBe(text);
  expect(errorText({ ...error, computer_domain: "  " })).toBe(text);
});

test("计算机域不是字符串时按未检测到域处理", () => {
  const error = {
    code: "computer_domain_not_allowed",
    message: "client computer domain is not permitted",
    computer_domain: 42,
  };

  expect(toRelayError(error)).toEqual({
    code: "computer_domain_not_allowed",
    message: "client computer domain is not permitted",
  });
  expect(errorText(toRelayError(error))).toBe(
    "未检测到当前计算机所在域，无法连接该服务。请联系管理员确认访问权限。",
  );
});

test("非计算机域错误不显示附带的域名", () => {
  const text = errorText({
    code: "forbidden",
    message: "rejected",
    computer_domain: "rd.kim",
  });

  expect(text).toBe("当前身份没有执行该操作的权限。");
  expect(text).not.toContain("rd.kim");
});

test("原生层错误对象保留计算机域上下文", () => {
  expect(
    toRelayError({
      code: "computer_domain_not_allowed",
      message: "rejected",
      computer_domain: " rd.kim ",
    }),
  ).toEqual({
    code: "computer_domain_not_allowed",
    message: "rejected",
    computer_domain: "rd.kim",
  });

  expect(
    toRelayError({
      code: "computer_domain_not_allowed",
      message: "rejected",
      computer_domain: " ",
    }),
  ).toEqual({
    code: "computer_domain_not_allowed",
    message: "rejected",
  });
});

test("管理命令通知只使用文案层", () => {
  expect(source("composables/command/relay.ts")).toContain(
    "notifications.error(errorText(relayError)",
  );
  expect(source("composables/command/relay.ts")).not.toContain("errorReason");
});

test("旧版 HTTP 兜底消息仍转换为中文", () => {
  const error = {
    code: "http_status_only",
    message: "management API returned HTTP 404 Not Found",
  };

  expect(errorText(error)).toBe("管理服务未找到请求的管理接口（HTTP 404）。");
});

test("旧版 HTTP 503 兜底消息说明服务不可用", () => {
  expect(
    errorText({
      code: "http_status_only",
      message: "management API returned HTTP 503 Service Unavailable",
    }),
  ).toBe("管理服务暂时不可用（HTTP 503）。");
});

test("没有消息的未知错误给出兜底文案", () => {
  expect(errorText({ code: "unknown", message: "" })).toBe("发生了未知错误。");
});

test("旧版错误字符串只按行首已知码识别", () => {
  expect(
    toRelayError("network_error: unable to reach the relay management API"),
  ).toEqual({
    code: "network_error",
    message: "network_error: unable to reach the relay management API",
  });

  expect(toRelayError("request failed: not_found in cache")).toEqual({
    code: "unknown",
    message: "request failed: not_found in cache",
  });
});

test("活动记录错误码清单与客户端文案一一对应", () => {
  const codes = protocolActivityErrorCodes();

  expect(codes.length).toBeGreaterThanOrEqual(11);
  for (const code of codes) {
    expect(activityErrorText(code)).toBeTruthy();
  }

  expect(activityErrorText("code_from_a_newer_server")).toBeNull();
  expect(activityErrorText("shared_quota_exhausted")).toBeNull();
  expect(activityErrorText(null)).toBeNull();
});

test("界面展示错误时统一使用文案层", () => {
  for (const path of [
    "pages/setup.vue",
    "composables/command/relay.ts",
    "composables/command/local.ts",
    "composables/clientUpdate.ts",
  ]) {
    expect(source(path)).toContain("errorText(");
  }
  expect(source("components/shell/ConnectionError.vue")).toContain(
    "无法连接服务地址",
  );
  expect(source("composables/extension/installJobs.ts")).toContain(
    "errorText(",
  );
  expect(source("components/activity/Table.vue")).toContain(
    "activityErrorText(",
  );
  expect(source("components/activity/Table.vue")).not.toContain(
    "selectedError.error_code ??",
  );
});
