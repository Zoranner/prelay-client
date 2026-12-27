/**
 * 错误码到用户文案的唯一映射。
 *
 * `message` 只写诊断；面向用户的标题与正文都由这里按 `code` 和 `details`
 * 渲染。新增码必须同时在这里给出文案，`tests/error-catalog.test.ts` 会对照
 * 原生层实际产出的码检查覆盖。
 */

export type ErrorDetails = Record<string, string>;

export interface ErrorCopy {
  /** 码级标题；调用方可以传更贴合流程的标题覆盖。 */
  title?: string;
  message: (details: ErrorDetails) => string;
}

/**
 * 服务端供应商协议测试的操作结果码。
 *
 * 这些码经 `ProviderOperationResponse.error_code` 返回，尚未进入
 * `prelay-protocol` 的稳定码枚举。集中定义在这里，文案表和覆盖检查共用一份，
 * 避免测试里再抄一遍。
 */
export const SERVER_OPERATION_CODES = [
  "upstream_connect_timeout",
  "upstream_connect_failed",
  "upstream_test_failed",
] as const;

const kindLabels: Record<string, string> = {
  skill: "Skill 名称",
  mcp: "MCP 服务名称",
  hook: "Hook",
  rule: "规则文件",
};

const actionLabels: Record<string, string> = {
  uninstall: "卸载扩展",
  update: "更新扩展",
  write: "写入",
  read: "读取",
};

function kindLabel(kind: string | undefined) {
  return (
    (kind && Object.hasOwn(kindLabels, kind) && kindLabels[kind]) || "扩展目标"
  );
}

function actionLabel(action: string | undefined) {
  return (
    (action && Object.hasOwn(actionLabels, action) && actionLabels[action]) ||
    "执行"
  );
}

function describeTarget(details: ErrorDetails) {
  return details.member
    ? `${kindLabel(details.kind)}「${details.member}」`
    : "扩展目标";
}

export const errorMessages: Record<string, ErrorCopy> = {
  identity_already_registered: {
    message: () => "该 Windows 身份已在服务端注册，无法自动恢复。",
  },
  computer_domain_not_allowed: {
    message: (details) => {
      const domain = details.domain?.trim();
      return domain
        ? `当前计算机所在域 ${domain} 不在允许范围内，无法连接该服务。请联系管理员确认访问权限。`
        : "未检测到当前计算机所在域，无法连接该服务。请联系管理员确认访问权限。";
    },
  },
  client_update_unavailable: {
    message: () => "服务端当前没有可用的客户端更新包。",
  },
  agent_update_unavailable: {
    message: () => "服务端当前没有可用的智能体安装包。",
  },
  extension_catalog_unavailable: {
    message: () => "扩展目录暂时不可用。",
  },
  extension_content_invalid: {
    message: () => "扩展内容不合法。",
  },
  extension_not_found: {
    message: () => "没有找到该扩展。",
  },
  extension_version_not_found: {
    message: () => "没有找到该扩展版本。",
  },
  extension_install_unsupported: {
    title: "不支持本机安装",
    message: () => "该类型的扩展不支持本机安装。",
  },
  invalid_provider_sharing: {
    message: () => "供应商共享配置不合法。",
  },
  provider_sharing_not_allowed: {
    message: () => "只有供应商所有者可以管理共享。",
  },
  provider_not_visible: {
    message: () => "该供应商对当前身份不可见。",
  },
  provider_not_usable: {
    message: () => "该供应商当前不可用。",
  },
  provider_route_unavailable: {
    message: () => "该接入点没有可用的上游路由。",
  },
  provider_upstream_unavailable: {
    message: () => "该供应商的上游服务不可用。",
  },
  provider_model_retired: {
    message: () => "供应商已下架部分模型，请先移除后再保存。",
  },
  provider_type_unsupported: {
    title: "供应商类型不可用",
    message: () => "该供应商类型已在目录中停用，无法新建或编辑。",
  },
  local_provider_type_deprecated: {
    title: "供应商条目已弃用",
    message: () => "该供应商的目录条目已弃用，只能删除。",
  },
  endpoint_model_duplicate: {
    title: "模型已存在",
    message: (details) =>
      details.model
        ? `供应商已绑定模型「${details.model}」，请先移除重复项。`
        : "同一个供应商下存在重复的模型绑定，请先移除重复项。",
  },
  endpoint_model_not_in_provider_models: {
    title: "上游模型无效",
    message: (details) =>
      details.model
        ? `模型「${details.model}」不在供应商已启用的模型清单里，请先移除或改选。`
        : "所选模型不在供应商已启用的模型清单里，请先移除或改选。",
  },
  endpoint_mapping_incomplete: {
    title: "模型配置不完整",
    message: () => "请选择供应商和上游模型。",
  },
  endpoint_model_mismatch: {
    title: "模型不匹配",
    message: () => "只能添加相同名称的上游模型。",
  },
  invalid_credential: {
    message: () => "设备凭据无效，需要重新注册。",
  },
  not_found: {
    message: () => "请求的对象不存在。",
  },
  validation_failed: {
    message: () => "请求内容不合法。",
  },
  internal: {
    message: () => "服务端发生内部错误。",
  },
  service_unavailable: {
    message: () => "管理服务暂时不可用。",
  },
  forbidden: {
    message: () => "当前身份没有执行该操作的权限。",
  },
  rate_limited: {
    message: () => "请求过于频繁，请稍后重试。",
  },
  server_error: {
    message: () => "管理服务暂时不可用。",
  },
  credential_store_error: {
    message: () => "本机设备凭据文件无法读取或写入。",
  },
  relay_settings_error: {
    message: () => "本机管理服务设置无法读取或写入。",
  },
  relay_url_not_configured: {
    message: () => "尚未配置管理服务地址。",
  },
  desktop_preferences_error: {
    message: () => "本机桌面偏好设置无法读取或写入。",
  },
  local_agents_error: {
    message: () => "读取本机智能体状态失败。",
  },
  local_agent_settings_error: {
    message: () => "读写本机智能体配置失败。",
  },
  local_extensions_error: {
    message: () => "本机扩展操作失败。",
  },
  local_extensions_conflict: {
    title: "扩展状态冲突",
    message: (details) =>
      `本机扩展状态存在归属冲突，本轮未${actionLabel(details.action)}。请先在扩展页处理重复声明。`,
  },
  local_extensions_readonly: {
    title: "扩展状态只读",
    message: (details) =>
      `本机扩展状态版本高于当前客户端支持范围，无法${actionLabel(details.action)}。请升级客户端后重试。`,
  },
  invalid_response: {
    message: () => "收到的内容无法解析，操作已中止。",
  },
  invalid_request: {
    message: () => "本地请求构造失败。",
  },
  missing_device_credential: {
    message: () => "本机没有可用的设备凭据，需要重新注册。",
  },
  client_update_storage_error: {
    message: () => "更新包在本地写入失败。",
  },
  client_update_install_failed: {
    message: () => "启动安装程序失败。",
  },
  client_update_startup_install_failed: {
    message: () => "安装未完成，请重新安装。",
  },
  client_update_coordinator_unavailable: {
    message: () => "客户端更新服务暂时不可用，请重启客户端后重试。",
  },
  client_update_not_downloaded: {
    message: () => "更新包尚未下载完成。",
  },
  client_update_unsupported_platform: {
    message: () => "客户端更新只支持 Windows。",
  },
  invalid_client_update: {
    message: () => "客户端更新包不合法。",
  },
  agent_update_invalid: {
    message: () => "智能体更新包信息不合法。",
  },
  agent_update_unsupported_platform: {
    message: () => "智能体自动更新只支持 Windows。",
  },
  agent_update_process_check_failed: {
    message: () => "无法检查智能体安装目录下的进程，稍后会重试。",
  },
  agent_update_install_failed: {
    message: () => "智能体静默安装未完成，稍后会重试。",
  },
  agent_update_storage_error: {
    message: () => "智能体安装包在本地保存失败。",
  },
  download_storage_error: {
    message: () => "下载内容在本地写入失败。",
  },
  invalid_relay_url: {
    message: () => "服务地址必须是 HTTP 或 HTTPS 链接。",
  },
  extension_target_exists: {
    title: "切换本机全局规则",
    message: (details) =>
      details.owner
        ? `本机全局规则当前由 ${details.owner} 插件管理，切换规则包会替换该规则。`
        : "本机全局规则已被其他插件管理，切换会替换现有规则。",
  },
  extension_target_unmanaged: {
    title: "需要确认覆盖",
    message: (details) =>
      details.member
        ? `${describeTarget(details)}已存在，且不属于任何插件。`
        : "目标位置已有内容，且不属于任何插件。",
  },
  extension_owned_by_other: {
    title: "扩展目标冲突",
    message: (details) => {
      const target = describeTarget(details);
      if (details.package && details.owner) {
        return `${details.package} 插件与 ${details.owner} 插件在 ${target}上冲突，请先卸载 ${details.owner} 插件后重试。`;
      }
      if (!details.owner) {
        return `${target}已被其他插件占用，请先在扩展页检查已安装的插件。`;
      }
      return `${target}已被 ${details.owner} 插件占用，请先在扩展页卸载该插件后重试。`;
    },
  },
  extension_bundle_missing: {
    title: "扩展安装未完成",
    message: () => "扩展安装包没有下载完成，本次未安装。请稍后重试。",
  },
  network_error: {
    message: () => "无法连接到管理服务。",
  },
  upstream_connect_timeout: {
    message: () => "上游连接超时。",
  },
  upstream_connect_failed: {
    message: () => "无法连接上游服务。",
  },
  upstream_test_failed: {
    message: () => "上游测试失败。",
  },
  upstream_status: {
    message: () => "上游返回了错误状态。",
  },
};
