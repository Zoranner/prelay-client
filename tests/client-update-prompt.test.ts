import { expect, test } from "bun:test";

import { shouldShowUpdatePrompt } from "../app/utils/clientUpdatePrompt";

const base = {
  phase: "ready",
  version: "0.4.1",
  windowBackground: false,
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

test("snooze 到期后可以再次提示同一版本", () => {
  expect(
    shouldShowUpdatePrompt({ ...base, snoozedUntil: 2_000 }, null, 2_000),
  ).toBe(true);
  expect(shouldShowUpdatePrompt(base, "0.4.1")).toBe(false);
});
