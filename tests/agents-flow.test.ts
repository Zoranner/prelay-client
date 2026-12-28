import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const source = (path: string) =>
  readFileSync(new URL(`../app/${path}`, import.meta.url), "utf8").replace(
    /\r\n/g,
    "\n",
  );

test("智能体工作区按安装状态、内容与设置职责分层", () => {
  const app = source("app.vue");
  const page = source("pages/agents.vue");
  const workspace = source("composables/agent/workspace.ts");
  const status = source("composables/agent/status.ts");
  const sync = source("composables/agent/sync.ts");
  const selection = source("composables/agent/pageSelection.ts");
  const agentIcon = source("components/agents/AgentIcon.vue");
  const agentInstallIcon = source("components/agents/AgentInstallIcon.vue");
  const agentIdentity = source("components/agents/AgentIdentity.vue");
  const content = source("components/agents/workspace/Content.vue");
  const installDisplay = source("utils/agent/installDisplay.ts");
  const settings = source("composables/agent/settings.ts");
  const rulesPreview = source("components/agents/workspace/RulesPreview.vue");

  expect(app).toContain("void agentWorkspace.refreshAgentStatus()");
  expect(page).toContain("useAgentWorkspace");
  expect(page).not.toContain("AgentSidebar");
  expect(page).toContain("AgentWorkspaceContent");
  expect(page).not.toContain("ExtensionLibraryContent");
  expect(page).toContain("AgentSettingsDrawer");
  expect(page).toContain("async function refreshAgentClients()");
  expect(page).toContain('@click="refreshAgentClients"');
  expect(page).toContain('@click="openSettings(agentInstalled)"');
  expect(selection).toContain("agentSectionOptions");
  expect(selection).toContain("agentSectionCounts");
  expect(selection).toContain("agentSectionOptionsWithCounts");
  expect(selection).not.toContain("activeClient");
  expect(page).not.toContain('"agents_list"');
  expect(status).toContain('"agents_status"');
  expect(workspace).toContain("useAgentStatus");
  expect(workspace).not.toContain('"agents_status"');
  expect(sync).toContain("useAgentStatus");
  expect(sync).toContain("refreshAgentStatus()");
  expect(sync).not.toContain('"agents_status"');
  expect(workspace).toContain('"agent_items_get"');
  expect(workspace).toContain('"agent_settings_get"');
  expect(workspace).not.toContain('"agents_list"');
  expect(workspace).toContain("Promise.all(");

  expect(agentIcon).toContain("agentDefinition");
  expect(agentIcon).toContain("var(--pr-monochrome-icon-filter)");
  expect(agentInstallIcon).toContain(
    "clip-path: inset(calc(100% - var(--agent-install-progress)) 0 0 0)",
  );
  expect(agentInstallIcon).toContain("agent-install-breathe");
  expect(agentInstallIcon).toContain("prefers-reduced-motion");
  expect(installDisplay).toContain("export function agentInstallDisplay");
  expect(content).toContain(
    "agentInstallDisplay(props.status, props.installStatus)",
  );
  expect(content).not.toContain("EmptyState");
  expect(content).not.toContain("Loading");
  expect(content).not.toContain("未安装智能体");
  expect(content).not.toContain("正在检测智能体安装状态...");
  expect(content).not.toContain("agentInstalled");
  expect(content).not.toContain("statusLoaded");
  expect(content).not.toContain("重新检查");
  expect(content).toContain('<Popover trigger="hover"');
  expect(content).toContain("AgentInstallIcon");
  expect(content).toContain("agent-installations__icons");
  expect(content).toContain("width: 148px;");
  expect(content).toContain("width: 280px;");
  expect(content).toContain(
    "grid-template-columns: repeat(2, minmax(0, 1fr));",
  );
  expect(content).toContain(
    ":global(body > div.fixed:has(.agent-installations__list))",
  );
  const popoverContent =
    content.match(/<template #content>([\s\S]*?)<\/template>/)?.[1] ?? "";
  expect(popoverContent.indexOf("installDisplay.chatgpt")).toBeGreaterThan(-1);
  expect(popoverContent.indexOf("installDisplay.codexCli")).toBeGreaterThan(
    popoverContent.indexOf("installDisplay.chatgpt"),
  );
  expect(content).not.toContain("ph:caret-down");
  expect(agentIdentity).toContain("identity.label");
  expect(agentIdentity).toContain("displayStatus");
  expect(agentIdentity).toContain("data-tone");
  expect(agentIdentity).toContain(
    "grid-template-columns: minmax(0, 1fr) 32px;",
  );
  expect(agentIdentity).toContain("agent-identity__icon");
  expect(content).toContain("AgentRulesPreview");
  expect(content).toContain("AgentPluginList");
  expect(content).toContain("AgentMcpList");
  expect(content).toContain("AgentSkillList");
  expect(content).toContain("AgentHookList");
  expect(page).toContain('icon="ph:sliders-horizontal"');
  expect(page).toContain('aria-label="配置"');

  expect(settings).toContain("codexConnection");
  expect(settings).not.toContain('kind: "custom"');
  expect(settings).not.toContain("customBaseUrl");
  expect(settings).not.toContain("customToken");
  expect(settings).not.toContain("openCode");
  expect(settings).not.toContain("modelName: group.name");
  expect(source("utils/agent/connections.ts")).toContain(
    "groupEndpointModels(endpoint.models)",
  );
  expect(settings).toContain(
    "modelCount: `${groupEndpointModels(endpoint.models).length} 个模型`",
  );
  expect(settings).not.toContain(
    "endpoint.models.map(({ model_name, upstream_model })",
  );
  expect(settings).toContain("copyCodexSettings(configuration, draft");
  expect(rulesPreview).toContain("MarkdownViewer");
  expect(rulesPreview).not.toContain("Textarea");
  expect(page).not.toContain("agentRules");
  expect(page).toContain("workspaceExit.register");
});

test("智能体本地操作不复用管理服务命令状态", () => {
  const page = source("pages/agents.vue");
  const workspace = source("composables/agent/workspace.ts");
  const localCommand = source("composables/command/local.ts");
  const relayCommand = source("composables/command/relay.ts");
  const nativeAgents = readFileSync(
    new URL("../src-tauri/src/agents/discovery.rs", import.meta.url),
    "utf8",
  );

  expect(page).toContain("useLocalCommand");
  expect(localCommand).toContain('from "@tauri-apps/api/core"');
  expect(localCommand).toContain('"agents_remove"');
  expect(localCommand).toContain('"agents_status"');
  expect(localCommand).toContain('"agent_items_get"');
  expect(relayCommand).not.toContain('"agents_list"');
  expect(workspace).not.toContain('"agents_versions"');
  expect(nativeAgents).toContain("CREATE_NO_WINDOW");
  expect(nativeAgents).toContain("creation_flags(CREATE_NO_WINDOW.0)");
});

test("内置技能禁用删除操作", () => {
  const display = source("utils/agent/itemDisplay.ts");

  expect(display).toContain('item.source === "system"');
  expect(display).toContain(
    "item.package === null && Boolean(item.errorMessage)",
  );
  expect(display).toContain("内置 Skill 不可卸载");
});

test("安装异常用标题后的状态图标和 tooltip 说明原因", () => {
  const error = source("components/agents/workspace/items/ItemError.vue");
  const sourceTag = source("components/agents/workspace/items/ItemSource.vue");

  expect(error).toContain("<Tooltip");
  expect(error).toContain(':content="message"');
  expect(error).toContain('icon="ph:warning-circle"');
  expect(error).toContain('role="img"');
  expect(error).toContain('tabindex="0"');
  expect(error).toContain(':aria-label="message"');
  expect(error).toContain("width: 14px");
  expect(error).toContain("height: 14px");
  expect(error).toContain("align-items: center");
  expect(error).not.toContain("<small");
  expect(sourceTag).toContain("agent-item-source-empty");
  expect(source("utils/agent/itemDisplay.ts")).toContain(
    "安装状态异常，暂不可卸载",
  );
});

test("智能体条目按类型拆分展示，Hook 使用事件和匹配条件", () => {
  const content = source("components/agents/workspace/Content.vue");
  const plugin = source("components/agents/workspace/items/PluginList.vue");
  const mcp = source("components/agents/workspace/items/McpList.vue");
  const skill = source("components/agents/workspace/items/SkillList.vue");
  const hook = source("components/agents/workspace/items/HookList.vue");

  expect(content).toContain("activeSection === 'plugin'");
  expect(content).toContain("activeSection === 'mcp'");
  expect(content).toContain("activeSection === 'skill'");
  expect(content).toContain("AgentHookList");
  expect(plugin).not.toContain("<Table");
  expect(plugin).toContain("AgentItemRow");
  expect(mcp).not.toContain("<Table");
  expect(skill).not.toContain("<Table");
  expect(hook).not.toContain("<Table");
  expect(mcp).toContain("AgentItemRow");
  expect(skill).toContain("AgentItemRow");
  expect(hook).toContain("AgentItemRow");
  expect(plugin).toContain("<EmptyState");
  expect(mcp).toContain("<EmptyState");
  expect(skill).toContain("<EmptyState");
  expect(hook).toContain("<EmptyState");
  expect(hook).toContain("const groups = computed");
  expect(hook).toContain("group.event");
  expect(hook).toContain("hookMatcher(item) || '未限定'");
  expect(hook).toContain("item.command");
  expect(hook).not.toContain("hookHash");
});

test("智能体空状态与列表容器使用同一背景", () => {
  const css = source("components/agents/workspace/items/items.css");
  const emptyState = css.match(/\.agent-empty-state \{([\s\S]*?)\}/)?.[1] ?? "";

  expect(emptyState).toContain("border: 1px solid var(--st-border-divider);");
  expect(emptyState).toContain("border-radius: var(--radius-md);");
  expect(emptyState).toContain("background: var(--st-bg-elevated);");
});

test("智能体空状态统一使用托盘图标", () => {
  for (const path of [
    "components/agents/workspace/items/PluginList.vue",
    "components/agents/workspace/items/McpList.vue",
    "components/agents/workspace/items/SkillList.vue",
    "components/agents/workspace/items/HookList.vue",
  ]) {
    expect(source(path)).toContain('icon="ph:tray"');
  }

  const rules = source("components/agents/workspace/RulesPreview.vue");
  expect(rules).toContain('icon="ph:tray"');
  expect(rules).toContain('title="暂无规则"');
  expect(rules).toContain("当前没有已安装的规则");
});

test("智能体身份长文本在固定列宽内省略显示", () => {
  const agentIdentity = source("components/agents/AgentIdentity.vue");
  const textRule =
    agentIdentity.match(/\.agent-identity__text \{([\s\S]*?)\}/)?.[1] ?? "";

  expect(textRule).toContain("grid-template-columns: minmax(0, 1fr);");
  for (const field of ["name", "status"]) {
    const rule =
      agentIdentity.match(
        new RegExp(`\\.agent-identity__${field} \\{([\\s\\S]*?)\\}`),
      )?.[1] ?? "";
    expect(rule).toContain("min-width: 0;");
    expect(rule).toContain("max-width: 100%;");
    expect(rule).toContain("overflow: hidden;");
    expect(rule).toContain("text-overflow: ellipsis;");
    expect(rule).toContain("white-space: nowrap;");
  }
});

test("规则预览使用与列表一致的面板背景", () => {
  const rulesPreview = source("components/agents/workspace/RulesPreview.vue");

  expect(rulesPreview).toContain("border: 1px solid var(--st-border-divider);");
  expect(rulesPreview).toContain("border-radius: var(--radius-md);");
  expect(rulesPreview).toContain("background: var(--st-bg-elevated);");
  expect(rulesPreview).toContain("padding: var(--spacing-lg);");
  expect(rulesPreview).toContain("margin-top: 0;");
});

test("智能体模型选项使用目录显示名且连接携带目录对象", () => {
  const settings = source("composables/agent/settings.ts");
  const agentUtils = source("utils/agent/settings.ts");
  const connections = source("utils/agent/connections.ts");

  expect(settings).toContain("label: model.display_name");
  expect(settings).toContain("catalogLanguageModel(group.catalogModel)");
  expect(settings).toContain("catalogModel");
  expect(connections).toContain("groupEndpointModels(endpoint.models)");
  expect(connections).toContain("models: endpointCatalogModels(endpoint)");
  expect(settings).toContain("codexConnectionFor(endpoint, relayUrl)");
  expect(settings).toContain("model.id");
  expect(settings).not.toContain("modelName:");
  expect(settings).not.toContain("upstreamModel:");
  expect(connections).toContain("catalogLanguageModel(group.catalogModel)");
  expect(agentUtils).toContain("CatalogLanguageModelResponse");
  expect(agentUtils).toContain("catalogModel?: CatalogLanguageModelResponse");
});

test("智能体设置表单定义了自己用到的分组与字段样式", () => {
  const contents = source("components/agents/settings/CodexForm.vue");
  // 引用失效时接入点下拉框回落到占位文案，不额外加失效标记。
  expect(contents).toContain('label="接入点"');
  expect(contents).toContain('placeholder="选择接入点"');
  for (const rule of [
    "group",
    "group-header",
    "fields",
    "rows",
    "row",
    "label",
    "value",
  ]) {
    if (contents.includes(`class="agent-settings__${rule}"`)) {
      expect(contents).toContain(`.agent-settings__${rule}`);
    }
  }
});
