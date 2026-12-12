import { expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { SERVER_OPERATION_CODES } from "../app/utils/errorCatalog/messages";

/**
 * 码表覆盖检查：原生层实际产出的每个码都必须有文案，
 * 文案表里也不能留下没有生产点的死码。
 */

const clientRoot = fileURLToPath(new URL("..", import.meta.url));
const rustRoot = join(clientRoot, "src-tauri", "src");

/** 前端本地校验产生的码，不在原生层。 */
const FRONTEND_LOCAL_CODES = new Set([
  "endpoint_mapping_incomplete",
  "endpoint_model_mismatch",
  "local_provider_type_deprecated",
]);

/** 服务端未返回可解析信封时按 HTTP 状态生成的兜底码。 */
const HTTP_FALLBACK_CODES = new Set([
  "forbidden",
  "rate_limited",
  "server_error",
]);

const SERVER_OPERATION_CODE_SET = new Set<string>(SERVER_OPERATION_CODES);

/** 服务端供应商操作码的生产点；三仓并列时校验，单独检出客户端时跳过。 */
const SERVER_OPERATION_SOURCES = [
  join(
    clientRoot,
    "..",
    "prelay-server",
    "src",
    "service",
    "provider_check.rs",
  ),
  join(
    clientRoot,
    "..",
    "prelay-server",
    "src",
    "inbound",
    "api",
    "providers.rs",
  ),
];

function rustFiles(directory: string): string[] {
  return readdirSync(directory).flatMap((entry) => {
    const path = join(directory, entry);
    if (statSync(path).isDirectory()) {
      return entry === "tests" || entry.endsWith("_tests")
        ? []
        : rustFiles(path);
    }
    if (!entry.endsWith(".rs")) return [];
    if (entry.endsWith("_tests.rs") || entry === "tests.rs") return [];
    return [path];
  });
}

function producedCodes(): Set<string> {
  const codes = new Set<string>();
  for (const path of rustFiles(rustRoot)) {
    const text = readFileSync(path, "utf8");
    for (const match of text.matchAll(/ClientError::new\(\s*"([a-z0-9_]+)"/g)) {
      codes.add(match[1]);
    }
    for (const match of text.matchAll(/code: "([a-z0-9_]+)"\.to_string\(\)/g)) {
      codes.add(match[1]);
    }
    // 状态快照只带码，用 `*_CODE` 常量声明，不是 ClientError 构造点。
    for (const match of text.matchAll(
      /const [A-Z0-9_]*_CODE: &str = "([a-z0-9_]+)"/g,
    )) {
      codes.add(match[1]);
    }
    if (text.includes("ClientError::MISSING_DEVICE_CREDENTIAL")) {
      codes.add("missing_device_credential");
    }
  }
  return codes;
}

function catalogCodes(): Set<string> {
  const text = readFileSync(
    join(clientRoot, "app", "utils", "errorCatalog", "messages.ts"),
    "utf8",
  );
  const block =
    /export const errorMessages:[\s\S]*?\n\};/.exec(text)?.[0] ?? "";
  return new Set(
    [...block.matchAll(/^ {2}([a-z0-9_]+): \{/gm)].map((match) => match[1]),
  );
}

function protocolCodes(): Set<string> {
  const text = readFileSync(
    join(clientRoot, "crates", "protocol", "src", "error.rs"),
    "utf8",
  );
  const codes = new Set<string>();
  for (const name of ["ProtocolErrorCode", "V1ErrorCode"]) {
    const block =
      new RegExp(`pub enum ${name} \\{([\\s\\S]*?)\\n\\s*\\}`).exec(
        text,
      )?.[1] ?? "";
    for (const match of block.matchAll(/=> "([a-z0-9_]+)"/g)) {
      codes.add(match[1]);
    }
  }
  return codes;
}

test("原生层产出的每个错误码都有文案", () => {
  const catalog = catalogCodes();
  const allowed = new Set([...protocolCodes(), ...HTTP_FALLBACK_CODES]);
  const missing = [...producedCodes()].filter(
    (code) => !catalog.has(code) && !allowed.has(code),
  );

  expect(missing).toEqual([]);
});

test("文案表没有缺少生产点的死码", () => {
  const produced = producedCodes();
  const allowed = new Set([
    ...protocolCodes(),
    ...HTTP_FALLBACK_CODES,
    ...SERVER_OPERATION_CODE_SET,
    ...FRONTEND_LOCAL_CODES,
  ]);
  const orphaned = [...catalogCodes()].filter(
    (code) => !produced.has(code) && !allowed.has(code),
  );

  expect(orphaned).toEqual([]);
});

test("服务端供应商操作码与客户端文案保持一致", () => {
  const sources = SERVER_OPERATION_SOURCES.filter(existsSync);
  if (!sources.length) return;

  const produced = new Set<string>();
  for (const path of sources) {
    const text = readFileSync(path, "utf8");
    for (const match of text.matchAll(/"(upstream_[a-z0-9_]+)"/g)) {
      produced.add(match[1]);
    }
  }

  // 服务端可能还有协议测试之外的上游码；这里只要求出现的码都有文案，
  // 这样新增操作码会立即暴露，而不是要求两边清单完全相等。
  const catalog = catalogCodes();
  expect([...produced].filter((code) => !catalog.has(code))).toEqual([]);
});
