import { expect, test } from "bun:test";

import {
  canInstallUpdate,
  shouldShowUpdatePrompt,
  updateBlockedCopy,
  updateBlockedReason,
  updateDialogCopy,
} from "../app/utils/clientUpdatePrompt";

const base = {
  phase: "ready",
  version: "0.4.1",
  windowBackground: false,
  workspaceKnown: true,
  workspaceDirty: false,
  extensionBusy: false,
  startupFailed: false,
  snoozedUntil: null,
};

test("ready 且窗口可见时打开更新提示", () => {
  expect(shouldShowUpdatePrompt(base, null)).toBe(true);
});

test("窗口在后台或 snooze 未到期时不打开更新提示", () => {
  expect(
    shouldShowUpdatePrompt({ ...base, windowBackground: true }, null),
  ).toBe(false);
  expect(
    shouldShowUpdatePrompt({ ...base, snoozedUntil: 2_000 }, null, 1_000),
  ).toBe(false);
});

test("工作区未确认、有未保存修改或扩展忙碌时不打开更新提示", () => {
  expect(shouldShowUpdatePrompt({ ...base, workspaceKnown: false }, null)).toBe(
    false,
  );
  expect(shouldShowUpdatePrompt({ ...base, workspaceDirty: true }, null)).toBe(
    false,
  );
  expect(shouldShowUpdatePrompt({ ...base, extensionBusy: true }, null)).toBe(
    false,
  );
});

test("启动安装失败后本次运行不再自动提示", () => {
  expect(shouldShowUpdatePrompt({ ...base, startupFailed: true }, null)).toBe(
    false,
  );
});

test("snooze 到期后可以再次提示同一版本", () => {
  expect(
    shouldShowUpdatePrompt({ ...base, snoozedUntil: 2_000 }, null, 2_000),
  ).toBe(true);
  expect(shouldShowUpdatePrompt(base, "0.4.1")).toBe(false);
});

test("安装门禁与阻塞原因共用同一套判定和文案", () => {
  expect(canInstallUpdate(base)).toBe(true);
  expect(canInstallUpdate({ ...base, extensionBusy: true })).toBe(false);
  expect(updateBlockedReason({ ...base, extensionBusy: true })).toBe(
    updateBlockedCopy.extensionBusy,
  );
  expect(updateBlockedReason({ ...base, workspaceDirty: true })).toBe(
    updateBlockedCopy.workspaceDirty,
  );
  expect(updateBlockedReason({ ...base, workspaceKnown: false })).toBe(
    updateBlockedCopy.workspaceUnknown,
  );
  expect(updateBlockedReason({ ...base, phase: "downloading" })).toBeNull();
});

test("只有可安装时才说明安装会重启客户端", () => {
  expect(updateDialogCopy("0.4.4", true)).toBe(
    "Prelay 0.4.4 已下载。安装会重启客户端，不影响正在进行的调用。",
  );
  expect(updateDialogCopy("0.4.4", false)).toBe("Prelay 0.4.4 已下载。");
});
