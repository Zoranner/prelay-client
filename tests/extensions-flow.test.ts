import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { extensionSectionOptions } from "../app/utils/extension/sections";

const source = (path: string) =>
  readFileSync(new URL(`../app/${path}`, import.meta.url), "utf8").replace(
    /\r\n/g,
    "\n",
  );

test("扩展分类标签按目录加载结果显示数量", () => {
  expect(extensionSectionOptions({})).toEqual([
    { value: "rule", label: "规则", icon: "ph:notebook" },
    { value: "plugin", label: "插件", icon: "ph:package" },
  ]);
  expect(extensionSectionOptions({ rule: 3, plugin: 0 })).toEqual([
    { value: "rule", label: "规则 3", icon: "ph:notebook" },
    { value: "plugin", label: "插件 0", icon: "ph:package" },
  ]);
});

test("扩展表格显示名称、版本和可复制的仓库地址", () => {
  const catalogTable = source("components/extensions/CatalogTable.vue");

  expect(catalogTable).toContain("function repositoryUrl");
  expect(catalogTable).toContain("function copyRepositoryUrl");
  expect(catalogTable).toContain('key: "name", title: "名称"');
  expect(catalogTable).toContain('key: "source", title: "仓库地址"');
  expect(catalogTable).toContain("#cell-name");
  expect(catalogTable).toContain("#cell-contents");
  expect(catalogTable).toContain("#cell-source");
  expect(catalogTable).toContain("row.name");
  expect(catalogTable).toContain("repositoryUrl(row.repository)");
  expect(catalogTable).toContain('target="_blank"');
  expect(catalogTable).toContain('icon="ph:copy"');
  expect(catalogTable).toContain("copyRepositoryUrl(row.repository)");
  expect(catalogTable).not.toContain('icon="ph:arrow-square-out"');
  expect(catalogTable).not.toContain('key: "summary"');
  expect(catalogTable).not.toContain("row.summary");
  expect(catalogTable).toContain("return repository;");
  expect(catalogTable).not.toContain("https://git.kimo.ink/agents/");
  expect(catalogTable).toContain("const showContents");
  expect(catalogTable).toContain('key: "contents"');
  expect(catalogTable).toContain("width: CONTENTS_COLUMN_WIDTH");
  const artifactLabels = source("utils/extension/artifacts.ts");
  expect(artifactLabels).toContain('skill: "Skill"');
  expect(artifactLabels).toContain('mcp: "MCP"');
  expect(artifactLabels).toContain('hook: "Hook"');
  expect(catalogTable).toContain(
    '<TagGroup :items="extensionArtifactLabels(row.artifacts)" />',
  );
  expect(catalogTable).not.toContain("extension-catalog-artifacts");
  expect(catalogTable).not.toContain("artifact.kind.toUpperCase()");
  expect(catalogTable).toContain('row.installAction === "update"');
  expect(catalogTable).toContain('row.installAction === "partial"');
  expect(catalogTable).toContain('row.installAction === "installed"');
  expect(catalogTable).toContain('icon: "ph:arrow-circle-down"');
  expect(catalogTable).toContain('label: "更新"');
  expect(catalogTable).toContain("installAction(row).icon");
  expect(catalogTable).toContain("installingJob(row)");
  expect(catalogTable).toContain("ph:circle-notch");
  expect(catalogTable).toContain("ph:clock");
  expect(catalogTable).toContain(".iconify");
  expect(catalogTable).toContain('semantic: "primary" as const');
  expect(catalogTable).toContain('row.syncPhase === "queued"');
  expect(catalogTable).toContain('label: "等待中"');
  expect(catalogTable).toContain('label: "更新中"');
  expect(catalogTable).not.toContain("updateFirst");
  expect(catalogTable).not.toContain("安装状态");
  expect(catalogTable).not.toContain("ExtensionInstallationScope");
});

test("扩展页独立成页并沿用统一分类表格与单层操作表面", () => {
  const page = source("pages/extensions.vue");
  const agentsPage = source("pages/agents.vue");
  const shell = source("components/dashboard/frame/Shell.vue");
  const selection = source("composables/agent/pageSelection.ts");
  const library = source("composables/extension/library.ts");
  const installJobs = source("composables/extension/installJobs.ts");
  const detailDrawer = source("components/extensions/DetailDrawer.vue");
  const installDrawer = source("components/extensions/install/Drawer.vue");
  const catalog = source("composables/extension/catalog.ts");
  const updates = source("composables/extension/updates.ts");
  const agentClient = source("utils/agent/client.ts");

  expect(shell).toContain(
    '{ label: "扩展", path: "/extensions", icon: "ph:storefront" }',
  );
  expect(shell).toContain(
    "v-if=\"item.path === '/extensions' && extensionSyncing\"",
  );
  expect(agentsPage).not.toContain("ExtensionLibraryContent");
  expect(page).toContain("<ExtensionCatalogTable");
  expect(page).not.toContain("installTest");
  expect(page).not.toContain("extensions_mcp_test_package");
  expect(page).not.toContain("extensionSection === 'plugin' &&");
  expect(page).not.toContain("updateAllExtensions");
  expect(page).not.toContain("全部更新");
  expect(page).not.toContain("batchUpdating");
  expect(page).not.toContain("可更新");
  expect(page).not.toContain("extension-update-hint");
  const headerActions =
    page.match(/<template #header-actions>[\s\S]*?<\/template>/)?.[0] ?? "";
  expect(headerActions).toContain('semantic="primary"');
  expect(headerActions).toContain('variant="solid"');
  expect(headerActions).toContain('icon="ph:arrows-clockwise"');
  expect(headerActions).toContain('@click="refreshExtensionsPage"');
  expect(headerActions).not.toContain("updateAllExtensions");
  const extensionToolbar =
    page.match(
      /<div class="extension-library__toolbar">[\s\S]*?<\/div>/,
    )?.[0] ?? "";
  expect(extensionToolbar).toContain("<RadioGroup");
  expect(extensionToolbar).not.toContain("updateAllExtensions");
  expect(extensionToolbar).not.toContain('semantic="primary"');
  expect(page).not.toContain(".extension-library__update");
  expect(page).toContain("<ExtensionDetailDrawer");
  expect(page).toContain("<ExtensionInstallDrawer");
  expect(page).toContain("refreshAgentStatus");
  expect(page).toContain("refreshExtensionsPage");
  expect(page).toContain('"刷新中..." : "刷新"');
  expect(page).not.toContain("#header-inline");
  expect(agentsPage).not.toContain("ExtensionLibraryContent");
  expect(agentsPage).not.toContain("<ExtensionInstallDrawer");
  expect(agentsPage).not.toContain("<ExtensionDetailDrawer");
  expect(selection).toContain("agentSectionOptions");
  expect(page).not.toContain("ph:plugs-connected");
  expect(page).toContain("useExtensionInstallJobs");
  expect(page).toContain(':installing="activeJobs"');
  expect(page).toContain('@install="installExtensionFromPage"');
  expect(agentClient).toContain("export const agentSectionOptions");
  expect(agentClient).toContain(
    '{ value: "mcp", label: "MCP", icon: "ph:plugs-connected" }',
  );
  expect(agentClient).toContain(
    '{ value: "skill", label: "Skill", icon: "ph:book-open-text" }',
  );
  expect(agentClient.indexOf('value: "mcp"')).toBeLessThan(
    agentClient.indexOf('value: "skill"'),
  );
  expect(page).not.toContain("ph:plugs-connected");
  expect(source("utils/extension/sections.ts")).toContain('value: "plugin"');
  expect(catalog).toContain("plugin: emptyCatalog()");
  expect(source("types/relay.ts")).toContain(
    "export type ExtensionCatalogPackage = ExtensionPackage;",
  );
  expect(source("types/relay.ts")).toContain(
    "packages: ExtensionCatalogPackage[];",
  );
  expect(agentClient).not.toContain('"extensions"');
  expect(agentClient).not.toContain("AgentWorkspace");
  expect(selection).not.toContain("activateExtensions");
  expect(selection).not.toContain("activeWorkspace");
  expect(library).toContain("watch(activeSection");
  expect(library).toContain("catalog.load(kind, true)");
  expect(library).toContain(
    "catalog.catalogs.value[activeSection.value].packages",
  );
  expect(library).not.toContain("catalog.packages(activeSection.value)");
  expect(library).toContain("catalog.loading.value[activeSection.value]");
  expect(library).toContain(
    "extensionCatalogKinds.map((kind) => catalog.load(kind))",
  );
  expect(library).toContain("catalog.loaded.value[kind]");
  expect(library).toContain("catalog.catalogs.value[kind].packages.length");
  expect(page).toContain("extensionSectionOptions(extensionCounts.value)");
  expect(installJobs).toContain('"extensions_install"');
  expect(page).not.toContain("batchUpdating");
  expect(source("composables/agent/itemActions.ts")).toContain(
    "agentUninstallTitle(item)",
  );
  expect(page).not.toContain("showExtensionCatalog");
  expect(page).not.toContain("<small>agents</small>");
  expect(detailDrawer).toContain("MarkdownViewer");
  expect(detailDrawer).toContain('title="扩展详情"');
  expect(detailDrawer).toContain("<template #footer>");
  expect(detailDrawer).toContain(">关闭</Button>");
  expect(detailDrawer).not.toContain("extension-detail__meta");
  expect(detailDrawer).not.toContain("risk");
  expect(detailDrawer).not.toContain(':show-footer="false"');
  expect(detailDrawer).toContain(".extension-detail__readme :deep(h2)");
  expect(detailDrawer).toContain(".extension-detail__readme :deep(p)");
  expect(detailDrawer).not.toContain("white-space: pre-wrap");
  expect(installDrawer).toContain("<Drawer");
  expect(installDrawer).not.toContain("<Modal");
  expect(installDrawer).toContain("const actionLabel");
  expect(installDrawer).toContain(
    'props.extension?.installAction === "update"',
  );
  expect(installDrawer).toContain("`${actionLabel}扩展`");
  expect(installDrawer).toContain(
    "扩展将安装到智能体，您可以在新会话中开始使用。",
  );
  expect(installDrawer).toContain("当前未安装智能体，无法安装扩展。");
  expect(installDrawer).toContain("props.agentInstalled");
  expect(installDrawer).toContain(':disabled="!canInstall"');
  expect(installDrawer).not.toContain("<MultiSelect");
  expect(installDrawer).not.toContain("synchronizeExtensionInstallSelection");
  expect(installDrawer).not.toContain("function selectClients");
  expect(installJobs).toContain("extension_target_exists");
  expect(installJobs).toContain('confirmText: "覆盖"');
  expect(installJobs).toContain("overwrite");
  expect(installJobs).toContain("if (jobs.value[name]) return");
  expect(installJobs).toContain("useState<Record<string, InstallJob>>");
  expect(installJobs).not.toContain("async function updateAll");
  expect(installJobs).not.toContain("runUpdateQueue(");
  expect(installJobs).not.toContain('label: "等待中"');
  expect(installJobs).toContain("async function install");
  expect(installDrawer).not.toContain("extensions_install");
  expect(installDrawer).not.toContain("mcpEnvironmentValues");
  expect(installDrawer).not.toContain("environment-values");
  expect(installDrawer).not.toContain("McpInstallForm");
  expect(installDrawer).toContain("extension-install-drawer__footer");
  expect(installDrawer).toContain("extension-install-drawer__identity");
  expect(installDrawer).toContain("extension-install-drawer__identity-icon");
  expect(installDrawer).toContain("extension-install-drawer__identity-name");
  expect(installDrawer).toContain("extension-install-drawer__identity-version");
  expect(installDrawer).toContain("kindIcon");
  expect(installDrawer).toContain("props.extension?.version");
  expect(installDrawer).toContain("extension-install-drawer__preview");
  expect(installDrawer).toMatch(
    /extension-install-drawer__identity[\s\S]*extension-install-drawer__intro[\s\S]*extension-install-drawer__preview[\s\S]*<template #footer>/,
  );
  expect(installDrawer).not.toMatch(/<template #footer>[\s\S]*无法安装/);
  expect(installDrawer).toMatch(
    /\.extension-install-drawer__intro \{[^}]*line-height: 1\.6/,
  );
  expect(installDrawer).toMatch(
    /\.extension-install-drawer__preview \{[^}]*overflow-y: auto/,
  );
  const previewComposable = source("composables/extension/installPreview.ts");
  expect(installDrawer).not.toContain("mcpRiskAccepted");
  expect(installDrawer).not.toContain("首次使用时可能下载依赖或启动本地进程。");
  expect(previewComposable).toContain("extensions_install_preview");
  expect(installDrawer).toContain("包含内容");
  expect(installDrawer).toContain("extension-install-drawer__artifact-list");
  expect(installDrawer).toContain("TagGroup");
  expect(installDrawer).toContain("正在读取扩展内容...");
  expect(installDrawer).toContain("useExtensionInstallPreview");
  expect(previewComposable).not.toContain("extensions_skill_preview");
  expect(previewComposable).not.toContain("extensions_hook_preview");
  expect(installDrawer).not.toContain("ExtensionContentsList");
  expect(installDrawer).not.toContain("skillPreview");
  expect(installDrawer).not.toContain("hookPreview");
  expect(installDrawer).not.toContain("hasContents");
  expect(installDrawer).not.toContain("contentsLoading");
  expect(installDrawer).toContain('emit("install", {');
  expect(updates).toContain("async function refresh");
  expect(installDrawer).not.toContain('client !== "chatgpt"');
  expect(installJobs).toContain("MCP 服务");
  expect(installDrawer).not.toContain("连接配置");
  expect(installDrawer).not.toContain("服务地址");
  expect(installDrawer).toContain("var(--st-semantic-error)");
  expect(installDrawer).not.toContain("var(--font-size-sm)");
  expect(installDrawer).not.toContain("var(--st-text-warning)");
  expect(installDrawer).not.toContain("var(--st-text-error)");
});

test("扩展目录已迁出智能体工作区", () => {
  expect(
    existsSync(
      new URL("../app/components/extensions/library", import.meta.url),
    ),
  ).toBe(false);
  expect(
    existsSync(
      new URL("../app/components/extensions/CatalogTable.vue", import.meta.url),
    ),
  ).toBe(true);
  expect(
    existsSync(new URL("../app/pages/extensions.vue", import.meta.url)),
  ).toBe(true);
});

test("扩展页面独立于智能体工作区布局", () => {
  const page = source("pages/extensions.vue");

  expect(page).toContain("<PanelSection");
  expect(page).toContain('<PanelSection title="扩展">');
  expect(page).toContain('class="extension-library__toolbar"');
  expect(page).toContain("<RadioGroup");
  expect(page).not.toContain("#header-inline");
  expect(page).toContain("<template #header-actions>");
  expect(page).not.toContain("WorkspaceLayout");
  expect(page).not.toContain("agent-sidebar");
});

test("扩展目录只负责安装，弃用包由策略自动卸载", () => {
  const catalogTable = source("components/extensions/CatalogTable.vue");
  const page = source("pages/extensions.vue");
  const pluginList = source("components/agents/workspace/items/PluginList.vue");
  const hookList = source("components/agents/workspace/items/HookList.vue");
  const uninstall = source("utils/agent/uninstall.ts");
  const localCommand = source("composables/command/local.ts");
  const nativeItems = readFileSync(
    new URL("../src-tauri/src/agents/items.rs", import.meta.url),
    "utf8",
  );
  const nativeSkillScan = readFileSync(
    new URL("../src-tauri/src/agents/items/skill_scan.rs", import.meta.url),
    "utf8",
  );
  const nativeHooks = readFileSync(
    new URL("../src-tauri/src/extensions/hooks.rs", import.meta.url),
    "utf8",
  );

  expect(catalogTable).not.toContain("canUninstall");
  expect(catalogTable).not.toContain("uninstall");
  expect(page).not.toContain("uninstallExtension");
  expect(page).not.toContain("extensions_uninstall");
  expect(page).not.toContain("卸载弃用扩展");
  expect(localCommand).toContain('"extensions_uninstall"');
  expect(localCommand).not.toContain("extensions_hook_preview");
  expect(localCommand).not.toContain("extensions_skill_preview");
  expect(uninstall).toContain("该 Skill 属于扩展包");
  expect(source("composables/agent/itemActions.ts")).toContain(
    "agentUninstallDescription(item)",
  );
  expect(pluginList).toContain("item.artifacts");
  expect(pluginList).toContain("agent-artifact-lines");
  expect(hookList).toContain("const groups = computed");
  expect(hookList).toContain("hookMatcher(item) || '未限定'");
  expect(hookList).toContain("item.command");
  expect(nativeSkillScan).toContain("fn managed_skill_owner");
  expect(nativeItems).toContain("uninstall_plugin_for_agent");
  expect(nativeHooks).not.toContain("command_file_name");
  expect(nativeHooks).toContain("name: hook.event");
  expect(nativeHooks).toContain("command: Some(hook.command)");
});

test("扩展更新检查跟随进程，前端只订阅结果并在导航提示", () => {
  const app = source("app.vue");
  const stream = source("composables/extension/updateStream.ts");
  const catalog = source("composables/extension/catalog.ts");
  const shell = source("components/dashboard/frame/Shell.vue");
  const nativeChecks = readFileSync(
    new URL("../src-tauri/src/extensions/checks.rs", import.meta.url),
    "utf8",
  );

  expect(nativeChecks).toContain("tokio::time::timeout");
  expect(nativeChecks).toContain("relay_settings_revision.subscribe()");
  expect(nativeChecks).toContain("UPDATE_CHECK_INTERVAL");
  expect(nativeChecks).toContain("extensions:catalog");
  expect(nativeChecks).toContain(
    "app.emit(CATALOG_EVENT, CatalogEvent { kind, snapshot })",
  );
  expect(nativeChecks).toContain("CatalogKind::Rule");
  expect(nativeChecks).toContain("CatalogKind::Plugin");
  expect(nativeChecks).toContain("spawn_update_checks");
  expect(app).toContain("useExtensionUpdateStream");
  expect(app).toContain("void extensionStream.start();");
  expect(app).toContain("extensionStream.stop();");
  expect(app.indexOf("void extensionStream.start();")).toBeLessThan(
    app.indexOf("unlistenTraySettings = await listen"),
  );
  expect(stream).toContain("listen<CatalogEvent>");
  expect(stream).toContain("extensionCatalog.applySnapshot(");
  expect(stream).toContain("event.payload.kind");
  expect(stream).toContain("EXTENSION_CATALOG_EVENT");
  expect(stream).toContain("applySnapshot");
  expect(stream).not.toContain("setInterval");
  expect(catalog).toContain("function applySnapshot");
  expect(catalog).toContain("function applyProgress");
  expect(catalog).toContain("syncing");
  expect(catalog).not.toContain("totalUpdateCount");
  expect(catalog).toMatch(/"rule",\s*"plugin",?/);
  expect(shell).toContain("useExtensionCatalog().syncing");
  expect(shell).toContain("#badge");
  expect(shell).toContain(
    "v-if=\"item.path === '/extensions' && extensionSyncing\"",
  );
  expect(shell).toContain("dashboard-nav-sync");
  expect(shell).toContain('aria-label="正在同步扩展"');
  expect(shell).not.toContain("dashboard-nav-notice");
  expect(shell).not.toContain("totalExtensionUpdates");
  expect(stream).toContain("EXTENSION_SYNC_EVENT");
});
