import { activityErrorMessages } from "./errorCatalog/activity";
import { errorMessages, type ErrorDetails } from "./errorCatalog/messages";

export type { ErrorDetails } from "./errorCatalog/messages";

export interface RelayError {
  code: string;
  /** 诊断信息；用户可见正文由 `errorText` 按码渲染。 */
  message: string;
  /** 文案模板参数，由原生层或本地校验给出。 */
  details?: ErrorDetails;
}

const hasOwn = Object.hasOwn;

const httpStatusExplanations: Record<string, string> = {
  "400": "拒绝了请求内容",
  "401": "拒绝了当前设备凭据",
  "403": "拒绝了当前身份的访问",
  "404": "未找到请求的管理接口",
  "405": "不支持本次请求使用的方法",
  "413": "拒绝了过大的请求内容",
  "422": "拒绝了无法处理的请求内容",
  "429": "限制了请求频率",
  "500": "发生内部错误",
  "502": "收到了上游服务的错误响应",
  "503": "暂时不可用",
};

export function toRelayError(error: unknown): RelayError {
  if (typeof error === "object" && error !== null) {
    const candidate = error as Partial<RelayError> & {
      computer_domain?: unknown;
    };
    if (
      typeof candidate.code === "string" &&
      typeof candidate.message === "string"
    ) {
      const details =
        normalizeDetails(candidate.details) ?? legacyDetails(candidate);
      return {
        code: candidate.code,
        message: candidate.message,
        ...(details ? { details } : {}),
      };
    }
  }

  const message = error instanceof Error ? error.message : String(error);
  return { code: legacyCodeFromMessage(message) ?? "unknown", message };
}

/** 模板参数只接受非空字符串，避免界面出现空白占位。 */
function normalizeDetails(value: unknown): ErrorDetails | undefined {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    return undefined;
  }
  // 使用无原型对象，避免 `__proto__` 之类的键污染结果。
  const details = Object.create(null) as ErrorDetails;
  for (const [key, entry] of Object.entries(value)) {
    if (typeof entry === "string" && entry.trim()) {
      details[key] = entry.trim();
    }
  }
  return Object.keys(details).length ? details : undefined;
}

/** 兼容旧原生层把计算机域单独放在 `computer_domain` 字段。 */
function legacyDetails(candidate: {
  code?: string;
  computer_domain?: unknown;
}): ErrorDetails | undefined {
  if (
    candidate.code === "computer_domain_not_allowed" &&
    typeof candidate.computer_domain === "string" &&
    candidate.computer_domain.trim()
  ) {
    return { domain: candidate.computer_domain.trim() };
  }
  return undefined;
}

/**
 * 兼容旧版 Tauri 的 `code: message` 字符串。
 *
 * 只接受行首的已知码，不在整段消息里搜索子串；未识别的码留给兜底展示。
 */
function legacyCodeFromMessage(message: string): string | undefined {
  const match = /^([a-z][a-z0-9_]*): /.exec(message);
  if (!match) {
    return undefined;
  }
  const code = match[1];
  return code && hasOwn(errorMessages, code) ? code : undefined;
}

/** 码级标题；调用方可以再传更贴合流程的标题覆盖。 */
export function errorTitle(error: { code: string }): string | undefined {
  return hasOwn(errorMessages, error.code)
    ? errorMessages[error.code]?.title
    : undefined;
}

/**
 * 面向用户的错误正文。
 *
 * 已知码只使用文案表；服务端与原生层的 `message` 仅作诊断，
 * 只有完全未知的本地错误才原样展示，便于定位本地命令失败。
 */
export function errorText(error: RelayError): string {
  if (hasOwn(errorMessages, error.code)) {
    const copy = errorMessages[error.code];
    if (copy) {
      const details = normalizeDetails(error.details) ?? legacyDetails(error);
      return copy.message(details ?? {});
    }
  }

  const statusCode = httpStatusOf(error.message);
  if (statusCode) {
    const explanation = httpStatusExplanations[statusCode] ?? "拒绝了本次请求";
    return `管理服务${explanation}（HTTP ${statusCode}）。`;
  }

  if (error.code === "unknown") {
    return error.message || "发生了未知错误。";
  }

  return "操作失败，请稍后重试。";
}

/** 活动记录错误码的用户文案；未登记的码返回 null，由界面使用通用文案。 */
export function activityErrorText(code: string | null): string | null {
  if (!code) {
    return null;
  }
  return hasOwn(activityErrorMessages, code)
    ? (activityErrorMessages[code] ?? null)
    : null;
}

function httpStatusOf(message: string): string | undefined {
  return /^management API returned HTTP (\d{3})(?: .+)?$/.exec(message)?.[1];
}
