import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const source = (path: string) =>
  readFileSync(new URL(`../app/${path}`, import.meta.url), "utf8").replace(
    /\r\n/g,
    "\n",
  );

test("智能体页面只编排路由级状态，展示和设置由领域组件承担", () => {
  const page = source("pages/agents.vue");
  const shell = source("components/dashboard/frame/Shell.vue");
  const clientContent = source("components/agents/workspace/Content.vue");
  const install = source("composables/agent/install.ts");
  const nativeApp = readFileSync(
    new URL("../src-tauri/src/app/mod.rs", import.meta.url),
    "utf8",
  );
  const extensionsPage = source("pages/extensions.vue");
  const selection = source("composables/agent/pageSelection.ts");
  const drawer = source("components/agents/settings/Drawer.vue");
  const installDrawer = source("components/extensions/install/Drawer.vue");

  expect(shell).toContain(
    '{ label: "智能体", path: "/agents", icon: "ph:robot" }',
  );
  expect(page).toContain('title="智能体"');
  expect(page).toContain("availableSectionOptions");
  expect(page).not.toContain("AgentSidebar");
  expect(page).toContain("AgentWorkspaceContent");
  expect(page).not.toContain("ExtensionLibraryContent");
  expect(page).toContain("AgentSettingsDrawer");
  expect(page).toContain('aria-label="配置"');
  expect(page).toContain('@click="openSettings(agentInstalled)"');
  expect(shell).toContain(
    '{ label: "扩展", path: "/extensions", icon: "ph:storefront" }',
  );
  expect(extensionsPage).toContain("<ExtensionCatalogTable");
  expect(extensionsPage).toContain("<ExtensionInstallDrawer");
  expect(extensionsPage).toContain("<ExtensionDetailDrawer");
  expect(clientContent).toContain("@update:model-value");
  expect(clientContent).toContain("activeSection === 'plugin'");
  expect(clientContent).toContain("AgentHookList");
  expect(clientContent).not.toContain("showItemStatus");
  expect(clientContent).toContain("AgentIdentity");
  expect(clientContent).toContain("Popover");
  expect(clientContent).not.toContain('aria-label="配置"');
  expect(page).toContain("agentInstall.start()");
  expect(page).toContain("agentInstall.stop()");
  expect(install).toContain('"agent-install:status"');
  expect(install).toContain('"agent_install_status"');
  expect(install).toContain("refreshAgentStatus");
  expect(install).toContain("AGENT_INSTALL_TRANSIENT_MS");
  expect(install).toContain("suppressedTransientKey");
  expect(install).toContain("window.setTimeout");
  expect(clientContent).toContain("installStatus");
  expect(clientContent).toContain("agentInstallDisplay");
  expect(clientContent).not.toContain("检测到智能体安装目录下的进程");
  expect(clientContent).not.toContain("安装更新");
  expect(clientContent).not.toContain("重新检查");
  expect(nativeApp).toContain("agent_update::agent_install_status");
  expect(nativeApp).toContain("agent_update::start");
  expect(extensionsPage).toContain("@update:model-value");
  expect(extensionsPage).toContain("<ExtensionCatalogTable");
  expect(selection).toContain("agentSectionOptions");
  expect(selection).toContain("AgentSectionOption");
  expect(clientContent).not.toContain('icon="ph:gear-six"');
  expect(drawer).toContain("CodexSettingsForm");
  expect(drawer).not.toContain("OpenCodeSettingsForm");
  expect(drawer).not.toContain("ClaudeCodeSettingsForm");
  expect(installDrawer).not.toContain("claudeCode");
  expect(drawer).toContain("agent-settings-form");
});

test("智能体页面只保留分区选择，不再维护客户端列表", () => {
  const selection = source("composables/agent/pageSelection.ts");

  expect(selection).toContain(
    'const activeSection = ref<AgentSection>("rules")',
  );
  expect(selection).not.toContain("activeClient");
  expect(selection).not.toContain("agentClients");
  expect(selection).not.toContain("sortAgentClients");
  expect(selection).not.toContain("AgentWorkspace");
});

test("接入点目录或服务地址晚于本机配置返回时重新反推智能体接入点", () => {
  const settings = source("composables/agent/settings.ts");

  expect(settings).toContain("endpointOptionsForClient");
  expect(settings).toContain("watch(");
  expect(settings).toContain("if (settings) hydrate(settings);");
  expect(settings).toContain("() => options.settings.value");
  expect(settings).not.toContain("openCode");
});

test("智能体配置是主操作，刷新保留加载反馈", () => {
  const page = source("pages/agents.vue");
  const headerActions =
    page.match(/<template #header-actions>[\s\S]*?<\/template>/)?.[0] ?? "";
  const buttons = headerActions.split("<Button").slice(1);
  const refreshButton =
    buttons.find((block) => block.includes('aria-label="刷新"')) ?? "";
  const settingsButton =
    buttons.find((block) => block.includes('aria-label="配置"')) ?? "";

  expect(settingsButton).toContain('semantic="primary"');
  expect(settingsButton).toContain('variant="solid"');
  expect(settingsButton).toContain('icon="ph:sliders-horizontal"');
  expect(settingsButton).toContain('@click="openSettings(agentInstalled)"');
  expect(refreshButton).not.toContain('semantic="primary"');
  expect(refreshButton).not.toContain('variant="solid"');
  expect(refreshButton).not.toContain("icon=");
  expect(refreshButton).toContain(':disabled="statusLoading"');
  expect(refreshButton).toContain('@click="refreshAgentClients"');
});

test("规则区只渲染预览，不再提供编辑入口", () => {
  const rulesPreview = source("components/agents/workspace/RulesPreview.vue");

  expect(rulesPreview).toContain("defineProps<{ content: string }>");
  expect(rulesPreview).toContain("MarkdownViewer");
  expect(rulesPreview).not.toContain("Textarea");
  expect(rulesPreview).not.toContain("defineModel");
  expect(rulesPreview).not.toContain("syncRulesScroll");
  expect(rulesPreview).not.toContain("agent-rules__editor");
  expect(source("components/agents/workspace/Content.vue")).not.toContain(
    "padding-top: var(--spacing-md);",
  );
});

test("Codex 设置表单独立承载连接、执行和运行环境字段", () => {
  const form = source("components/agents/settings/CodexForm.vue");

  expect(form).toContain("defineModel<CodexSettingsDraft>");
  expect(form).toContain("模型与接入");
  expect(form).toContain("执行与网络");
  expect(form).toContain("协作与记忆");
  expect(form).toContain("运行环境");
  expect(form).toContain("最大并发智能体");
  expect(form).toContain("工作区网络访问");
  expect(form).toContain("Shell 环境继承");
  expect(form).toContain("Windows 沙箱");
  expect(form).not.toContain("customToken");
  expect(form).not.toContain('type="password"');
  expect(form).not.toContain("customBaseUrl");
});
