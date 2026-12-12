import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";

const appSource = () =>
  readFileSync(new URL("../app/app.vue", import.meta.url), "utf8");

test("client uses Nuxt Tauri and Tailwind entrypoints", () => {
  const packageJson = JSON.parse(
    readFileSync(new URL("../package.json", import.meta.url), "utf8"),
  );
  const config = readFileSync(
    new URL("../nuxt.config.ts", import.meta.url),
    "utf8",
  );

  expect(packageJson.scripts.typecheck).toBe("nuxt typecheck");
  expect(packageJson.devDependencies["@tauri-apps/cli"]).toBeDefined();
  expect(config).toContain("@tailwindcss/vite");
  expect(config).toContain('compatibilityDate: "2026-08-19"');
});

test("Tauri uses the static Nuxt output and a fixed development port", () => {
  const packageJson = JSON.parse(
    readFileSync(new URL("../package.json", import.meta.url), "utf8"),
  );
  const nuxtConfig = readFileSync(
    new URL("../nuxt.config.ts", import.meta.url),
    "utf8",
  );
  const tauriConfig = JSON.parse(
    readFileSync(
      new URL("../src-tauri/tauri.conf.json", import.meta.url),
      "utf8",
    ),
  );

  expect(packageJson.scripts.generate).toBe("nuxt generate");
  expect(nuxtConfig).toContain("ssr: false");
  expect(nuxtConfig).toContain("devServer:");
  expect(nuxtConfig).toContain("port: 18081");
  expect(nuxtConfig).toContain("strictPort: true");
  expect(tauriConfig.build.devUrl).toBe("http://localhost:18081");
  expect(tauriConfig.build.beforeBuildCommand).toBe(
    "bun run build:imagegen && bun run generate",
  );
  expect(tauriConfig.build.frontendDist).toBe("../.output/public");
});

test("管理 API 不可达时由应用根节点显示阻断层", () => {
  const app = appSource();
  const connectionError = readFileSync(
    new URL("../app/components/shell/ConnectionError.vue", import.meta.url),
    "utf8",
  );
  expect(app).toContain("useRelayManagementApiStatus");
  expect(app).toContain("managementApi.error");
  expect(app).toContain("ConnectionError");
  expect(app).toContain("NotificationContainer");
  expect(connectionError).toContain("重新加载");
  expect(connectionError).toContain("切换服务地址");
  expect(connectionError).toContain('semantic="error"');
  expect(connectionError).toContain("connection-error__actions");
});

test("桌面窗口只保留自绘标题栏和内容工作区", () => {
  const tauriConfig = readFileSync(
    new URL("../src-tauri/tauri.conf.json", import.meta.url),
    "utf8",
  );
  const titlebar = readFileSync(
    new URL("../app/components/shell/Titlebar.vue", import.meta.url),
    "utf8",
  );
  const shell = readFileSync(
    new URL("../app/components/dashboard/frame/Shell.vue", import.meta.url),
    "utf8",
  );
  const statusbar = readFileSync(
    new URL("../app/components/dashboard/frame/Statusbar.vue", import.meta.url),
    "utf8",
  );
  const capability = readFileSync(
    new URL("../src-tauri/capabilities/default.json", import.meta.url),
    "utf8",
  );
  const styles = readFileSync(
    new URL("../app/assets/css/main.css", import.meta.url),
    "utf8",
  );

  expect(tauriConfig).toContain('"decorations": false');
  expect(appSource()).toContain("AppTitlebar");
  expect(appSource()).toContain("<AppTitlebar />");
  expect(titlebar).toContain("data-tauri-drag-region");
  expect(titlebar).toContain("getCurrentWindow");
  expect(shell).not.toContain("<AppTitlebar");
  expect(shell).toContain("DashboardStatusbar");
  expect(shell).toContain("--pr-statusbar-height");
  expect(styles).toContain("--pr-statusbar-height: var(--height-status);");
  expect(capability).toContain('"core:window:allow-start-dragging"');
  expect(shell).toContain('<Sidebar variant="rail" :show-header="false">');
  expect(statusbar).toContain("dashboard-statusbar");
  expect(statusbar).toContain("getVersion");
  expect(statusbar).toContain("managementApi.error");
  expect(statusbar).toContain("ph:arrows-left-right");
  expect(statusbar).toContain('navigateTo("/setup?change=1")');
  expect(statusbar).toContain("<Button");
  expect(statusbar).toContain('size="tiny"');
  expect(statusbar).toContain("clientUpdate.check()");
  expect(statusbar).not.toContain("clientUpdate.download()");
  expect(statusbar).toContain("clientUpdate.openInstallDialog()");
  expect(statusbar).toContain('case "installing"');
  expect(statusbar).toContain("正在安装 Prelay");
});

test("客户端更新在检查、下载和待安装之间保持明确状态", () => {
  const update = readFileSync(
    new URL("../app/composables/clientUpdate.ts", import.meta.url),
    "utf8",
  );
  const dialog = readFileSync(
    new URL(
      "../app/components/settings/ClientUpdateDialog.vue",
      import.meta.url,
    ),
    "utf8",
  );

  expect(update).toContain('"client_update_status"');
  expect(update).toContain('"client_update_check"');
  expect(update).toContain('"client_update_install"');
  expect(update).toContain('"client_update_defer"');
  expect(update).toContain('"client-update:status"');
  expect(update).toContain('"client-update:prompt"');
  expect(update).toContain("workspaceDirty");
  expect(update).toContain("extensionBusy");
  expect(update).toContain("workspaceKnown");
  expect(update).toContain("errorCode");
  expect(update).not.toContain('"client_update_prepare"');
  expect(update).not.toContain(
    'if (next.phase === "installing") installRequested.value = true;',
  );
  expect(update).toMatch(
    /async function defer\(\)[\s\S]{0,400}"client_update_defer"/,
  );
  expect(update).toContain("void defer()");
  expect(dialog).toContain('title="安装更新"');
  expect(dialog).toContain("稍后安装");
  expect(dialog).toContain("canInstall");
  expect(dialog).toContain("blockedReason");
  expect(dialog).toContain("errorText(");
  expect(dialog).toContain("updateDialogCopy(");
  expect(dialog).not.toContain("client-update-dialog__notice");
});

test("桌面客户端启动后自动下载可用更新并提示安装", () => {
  const update = readFileSync(
    new URL("../app/composables/clientUpdate.ts", import.meta.url),
    "utf8",
  );

  expect(appSource()).toContain("clientUpdate.start()");
  expect(appSource()).toContain("useClientUpdateWorkspace()");
  expect(appSource()).not.toContain("clientUpdate.checkAndDownload()");
  expect(update).toContain("async function start()");
  expect(update).toContain('"client_update_status"');
});

test("模型目录随服务地址切换重新加载且旧请求不能覆盖新目录", () => {
  const app = appSource();

  expect(app).not.toContain("let modelCatalogLoaded = false;");
  expect(app).toContain("let modelCatalogUrl: string | null = null;");
  expect(app).toContain("let modelCatalogRequestId = 0;");
  expect(app).toMatch(
    /const requestId = \+\+modelCatalogRequestId;[\s\S]{0,500}requestId === modelCatalogRequestId/,
  );
  expect(app).toMatch(
    /watch\(relayUrl, \(url\) => \{[\s\S]{0,260}modelCatalogUrl = null;[\s\S]{0,260}modelCatalogRequestId \+= 1;/,
  );
});

test("仪表盘趋势图按需加载 ECharts", () => {
  const chart = readFileSync(
    new URL(
      "../app/components/dashboard/charts/TokenTrend.vue",
      import.meta.url,
    ),
    "utf8",
  );

  expect(chart).toContain('await import("./echarts")');
  expect(chart).not.toContain('import * as echarts from "echarts"');
});

test("仪表盘趋势图将输出堆叠在输入之上", () => {
  const chart = readFileSync(
    new URL(
      "../app/components/dashboard/charts/TokenTrend.vue",
      import.meta.url,
    ),
    "utf8",
  );

  expect(chart).toMatch(
    /name: "输入"[\s\S]{0,180}stack: "token-usage"[\s\S]{0,180}name: "输出"[\s\S]{0,180}stack: "token-usage"/,
  );
});

test("仪表盘周趋势显示小时刻度", () => {
  const chart = readFileSync(
    new URL(
      "../app/components/dashboard/charts/TokenTrend.vue",
      import.meta.url,
    ),
    "utf8",
  );

  expect(chart).toContain(
    'props.range === "this_week" || props.range === "last_week"',
  );
  expect(chart).toContain("formatToParts");
  expect(chart).toContain("hour12: false");
  expect(chart).toContain('`${value("month")}/${value("day")} ${hour}`');
});

test("桌面和网页标题栏复用 Prelay 图标资产", () => {
  const tauriConfig = JSON.parse(
    readFileSync(
      new URL("../src-tauri/tauri.conf.json", import.meta.url),
      "utf8",
    ),
  );
  const titlebar = readFileSync(
    new URL("../app/components/shell/Titlebar.vue", import.meta.url),
    "utf8",
  );

  expect(tauriConfig.bundle.icon).toEqual(["icons/icon.ico", "icons/icon.png"]);
  expect(
    existsSync(
      new URL("../app/assets/images/prelay-icon.png", import.meta.url),
    ),
  ).toBe(true);
  expect(titlebar).toContain(
    'import prelayIcon from "~/assets/images/prelay-icon.png"',
  );
  expect(titlebar).toContain('<img :src="prelayIcon" alt=""');
  expect(titlebar).not.toContain(">PR</span>");
  expect(titlebar).toMatch(
    /class="window-action-close"[\s\S]{0,120}variant="ghost"/,
  );
});

test("仪表盘头像使用 DiceBear Cutouts 预设", () => {
  const packageJson = JSON.parse(
    readFileSync(new URL("../package.json", import.meta.url), "utf8"),
  );
  const shell = readFileSync(
    new URL("../app/components/dashboard/frame/Shell.vue", import.meta.url),
    "utf8",
  );
  const avatar = readFileSync(
    new URL("../app/utils/ui/avatar.ts", import.meta.url),
    "utf8",
  );

  expect(packageJson.dependencies["@dicebear/core"]).toBe("10.5.0");
  expect(packageJson.dependencies["@dicebear/styles"]).toBe("10.5.0");
  expect(packageJson.dependencies["@dicebear/identicon"]).toBeUndefined();
  expect(avatar).toContain(
    'import cutouts from "@dicebear/styles/cutouts.json"',
  );
  expect(avatar).toContain("new Style(cutouts)");
  expect(avatar).toContain("new DiceBearAvatar(cutoutsStyle");
  expect(shell).toContain("identityAvatarSrc");
  expect(shell).toContain("bootstrap.value?.identity_id");
});

test("托盘设置菜单打开桌面偏好弹窗", () => {
  const app = appSource();

  expect(app).toContain('listen("tray:open-settings"');
  expect(app).toContain("DesktopPreferencesDialog");
  expect(app).toContain("desktopPreferencesDialog.open()");
  expect(app).toContain("unlistenTraySettings");
});

test("全局浮层始终为窗口边框、标题栏和状态栏保留安全区", () => {
  const styles = readFileSync(
    new URL("../app/assets/css/main.css", import.meta.url),
    "utf8",
  );
  const config = readFileSync(
    new URL("../nuxt.config.ts", import.meta.url),
    "utf8",
  );

  expect(appSource()).not.toContain("pr-desktop-shell");
  expect(styles).not.toContain('@import "@stellar/ui/styles"');
  expect(config).toContain('"@stellar/ui/nuxt"');
  expect(config).not.toContain("modules:done");
  expect(styles).toMatch(
    /:root\s*\{[\s\S]*--st-overlay-inset:\s*calc\(var\(--pr-titlebar-height\) \+ 1px\) 1px\s+calc\(var\(--pr-statusbar-height\) \+ 1px\) 1px;/,
  );
  expect(styles).not.toContain(".pr-desktop-shell");
});

test("客户端仅使用组件库已定义的主题令牌", () => {
  const styles = readFileSync(
    new URL("../app/assets/css/main.css", import.meta.url),
    "utf8",
  );
  const diagnostics = readFileSync(
    new URL("../app/components/activity/Table.vue", import.meta.url),
    "utf8",
  );
  const agents = readFileSync(
    new URL(
      "../app/components/agents/workspace/items/ItemError.vue",
      import.meta.url,
    ),
    "utf8",
  );
  const statusbar = readFileSync(
    new URL("../app/components/dashboard/frame/Statusbar.vue", import.meta.url),
    "utf8",
  );

  expect(styles).not.toContain("--pr-dashboard-gap");
  expect(diagnostics).not.toContain("--st-color-warning");
  expect(agents).not.toContain("--st-text-danger");
  expect(statusbar).not.toContain("--st-border-focus");
});

test("设置入口打开桌面偏好弹窗", () => {
  const titlebar = readFileSync(
    new URL("../app/components/shell/Titlebar.vue", import.meta.url),
    "utf8",
  );
  const preferences = readFileSync(
    new URL("../app/composables/preferences/desktop.ts", import.meta.url),
    "utf8",
  );

  expect(preferences).toContain('"desktop_preferences_get"');
  expect(preferences).toContain('"desktop_preferences_save"');
  expect(preferences).toContain("applyTheme,");
  expect(titlebar).toContain("useDesktopPreferencesDialog");
  expect(titlebar).toContain("openDesktopPreferences");
  expect(titlebar).toMatch(
    /icon="ph:gear-six"[\s\S]{0,240}aria-label="设置"[\s\S]{0,240}@click="openDesktopPreferences"[\s\S]{0,240}icon="ph:minus"/,
  );
});
