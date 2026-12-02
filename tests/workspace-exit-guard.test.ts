import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";

const guardPath = new URL(
  "../app/composables/workspaceExitGuard.ts",
  import.meta.url,
);

test("切换服务地址前由工作区退出守卫统一判断活动编辑面", () => {
  expect(existsSync(guardPath)).toBe(true);

  const source = readFileSync(guardPath, "utf8");
  expect(source).toContain("register");
  expect(source).toContain("requestExit");
  expect(source).toContain('"allow"');
  expect(source).toContain('"discard"');
  expect(source).toContain('"blocked"');
  expect(source).toContain("[...entries.value].reverse()");
  expect(source).toContain("for (const current of entriesToClose)");
  expect(source).toContain("registerDirtySource");
  expect(source).toContain("hasPendingChanges");
  expect(source).toContain("dirtySources");
  expect(source).toContain('entry.state() !== "allow"');
});

test("智能体设置放弃修改时恢复所有客户端草稿", () => {
  const source = readFileSync(
    new URL("../app/composables/agent/settings.ts", import.meta.url),
    "utf8",
  );

  expect(source).toContain("function discard()");
  expect(source).toContain(
    'copyAgentClientSettings(configuration, draft, "codexCli")',
  );
  expect(source).toContain(
    'copyAgentClientSettings(configuration, draft, "chatgpt")',
  );
  expect(source).not.toContain("openCode");
  expect(source).not.toContain("claudeCode");
});

test("状态栏和有草稿的编辑面都接入工作区退出守卫", () => {
  const source = (path: string) =>
    readFileSync(new URL(`../app/${path}`, import.meta.url), "utf8");

  expect(source("components/dashboard/frame/Statusbar.vue")).toContain(
    "useWorkspaceExitGuard",
  );
  expect(source("components/settings/DesktopPreferencesDialog.vue")).toContain(
    "useWorkspaceExitGuard",
  );
  expect(source("pages/providers.vue")).toContain("useWorkspaceExitGuard");
  expect(source("pages/endpoints.vue")).toContain("useWorkspaceExitGuard");
  expect(source("pages/agents.vue")).toContain("useWorkspaceExitGuard");
});

test("更新安装只消费统一的未保存状态", () => {
  const source = (path: string) =>
    readFileSync(new URL(`../app/${path}`, import.meta.url), "utf8");

  expect(source("pages/setup.vue")).toContain("registerDirtySource");
  expect(source("pages/setup.vue")).toContain("settings.relayUrl");
  expect(source("pages/setup.vue")).toContain("pending.value");
  expect(source("components/providers/sharing/Drawer.vue")).toContain(
    "registerDirtySource",
  );
  expect(source("components/providers/sharing/Drawer.vue")).toContain(
    "dirty.value",
  );
  expect(source("components/providers/sharing/Drawer.vue")).toContain(
    "Boolean(props.pending)",
  );

  const reporter = source("composables/clientUpdateWorkspace.ts");
  expect(reporter).toContain("useClientUpdateWorkspace");
  expect(reporter).toContain("client_update_workspace_state");
  expect(reporter).toContain("hasPendingChanges");
});
