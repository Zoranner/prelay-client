import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";

import { useWorkspaceExitGuard } from "../app/composables/workspaceExitGuard";

const guardPath = new URL(
  "../app/composables/workspaceExitGuard.ts",
  import.meta.url,
);

test("进行中的操作只阻止离开，不算未保存修改", async () => {
  const guard = useWorkspaceExitGuard();
  let busy = false;
  const registration = guard.register({
    close: () => {},
    hasDraft: () => false,
    isBusy: () => busy,
  });

  try {
    expect(guard.hasUnsavedChanges()).toBe(false);
    busy = true;
    expect(guard.hasUnsavedChanges()).toBe(false);
    expect(await guard.requestExit()).toBe(false);
    busy = false;
    expect(await guard.requestExit()).toBe(true);
  } finally {
    registration.unregister();
  }
});

test("草稿和 dirty source 计入未保存修改", () => {
  const guard = useWorkspaceExitGuard();
  let draft = false;
  let saving = false;
  const surface = guard.register({
    close: () => {},
    hasDraft: () => draft,
  });
  const source = guard.registerDirtySource(() => saving);

  try {
    expect(guard.hasUnsavedChanges()).toBe(false);
    draft = true;
    expect(guard.hasUnsavedChanges()).toBe(true);
    draft = false;
    saving = true;
    expect(guard.hasUnsavedChanges()).toBe(true);
  } finally {
    surface.unregister();
    source.unregister();
  }
  expect(guard.hasUnsavedChanges()).toBe(false);
});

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
  expect(source).toContain("hasUnsavedChanges");
  expect(source).toContain("hasDraft");
  expect(source).toContain("isBusy");
  expect(source).toContain("dirtySources");
  expect(source).not.toContain("hasPendingChanges");
});

test("智能体设置放弃修改时恢复草稿", () => {
  const source = readFileSync(
    new URL("../app/composables/agent/settings.ts", import.meta.url),
    "utf8",
  );

  expect(source).toContain("function discard()");
  expect(source).toContain("copyCodexSettings(configuration, draft)");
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
  const updateDialog = source("components/settings/ClientUpdateDialog.vue");
  expect(updateDialog).toContain("hasDraft: () => false");
  expect(updateDialog).toContain("isBusy");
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
  expect(reporter).toContain("hasUnsavedChanges");
});
