import { expect, test } from "bun:test";

import type { AgentStatus } from "../app/types/relay";
import {
  AGENT_INSTALL_TRANSIENT_MS,
  agentInstallDisplay,
  isTransientAgentInstallPhase,
  normalizeDownloadProgress,
} from "../app/utils/agent/installDisplay";

const missingStatus: AgentStatus = {
  installed: false,
  version: null,
  installations: [],
};

function statusWith(installations: AgentStatus["installations"]): AgentStatus {
  return {
    installed: installations.length > 0,
    version: installations[0]?.version ?? null,
    installations,
  };
}

test("ChatGPT 未安装时仍提供主图标和弹层身份", () => {
  const display = agentInstallDisplay(missingStatus, {
    phase: "idle",
  });

  expect(display.chatgpt).toEqual({
    identity: {
      form: "desktop",
      label: "ChatGPT",
      icon: expect.stringContaining("openai.svg"),
      version: null,
    },
    mode: "missing",
    progress: 0,
    status: "未安装",
    tone: "default",
    label: "ChatGPT 未安装",
  });
  expect(display.codexCli).toBeNull();
  expect(display.wide).toBe(false);
  expect(display.triggerLabel).toBe("ChatGPT 未安装");
});

test("Codex CLI 仅在检测到时作为独立增量显示", () => {
  const display = agentInstallDisplay(
    statusWith([{ form: "cli", version: "0.174.0" }]),
    { phase: "idle" },
  );

  expect(display.chatgpt.mode).toBe("missing");
  expect(display.codexCli).toEqual({
    identity: {
      form: "cli",
      label: "Codex CLI",
      icon: expect.stringContaining("codex.svg"),
      version: "0.174.0",
    },
    status: "0.174.0",
    tone: "default",
    label: "Codex CLI 0.174.0",
  });
  expect(display.wide).toBe(true);
  expect(display.triggerLabel).toBe("ChatGPT 未安装；Codex CLI 0.174.0");
});

test("Codex CLI 缺少版本号时仍显示已安装状态", () => {
  const display = agentInstallDisplay(
    statusWith([{ form: "cli", version: null }]),
    { phase: "idle" },
  );

  expect(display.codexCli).toMatchObject({
    status: "已安装",
    label: "Codex CLI 已安装",
  });
});

test("下载状态由真实百分比驱动图标和文案", () => {
  const display = agentInstallDisplay(missingStatus, {
    phase: "downloading",
    version: "26.1.0",
    downloadProgress: 38,
  });

  expect(display.chatgpt).toMatchObject({
    mode: "downloading",
    progress: 38,
    status: "正在下载 38%",
    tone: "default",
    label: "ChatGPT 正在下载，已完成 38%",
  });
});

test("下载进度缺失时仍表达下载中，且不伪造百分比", () => {
  const display = agentInstallDisplay(missingStatus, {
    phase: "downloading",
    version: "26.1.0",
  });

  expect(display.chatgpt).toMatchObject({
    mode: "downloading",
    progress: 0,
    status: "正在下载",
    label: "ChatGPT 正在下载",
  });
});

test("下载进度只接受有效数字并限制在 0 到 100", () => {
  expect(normalizeDownloadProgress(0)).toBe(0);
  expect(normalizeDownloadProgress(38.9)).toBe(38);
  expect(normalizeDownloadProgress(100)).toBe(100);
  expect(normalizeDownloadProgress(150)).toBe(100);
  expect(normalizeDownloadProgress(-12)).toBe(0);
  expect(normalizeDownloadProgress(null)).toBeNull();
  expect(normalizeDownloadProgress(Number.NaN)).toBeNull();
});

test("安装中显示固定文案，不暴露版本号", () => {
  const display = agentInstallDisplay(missingStatus, {
    phase: "installing",
    version: "26.1.0",
  });

  expect(display.chatgpt).toMatchObject({
    mode: "installing",
    progress: 100,
    status: "正在安装...",
    label: "ChatGPT 正在安装...",
  });
  expect(display.chatgpt.status).not.toContain("26.1.0");
});

test("已安装后显示版本号，检查中保留实际安装状态", () => {
  const installed = statusWith([
    { form: "desktop", version: "26.1212.2500.0" },
    { form: "cli", version: "0.174.0" },
  ]);

  const display = agentInstallDisplay(installed, { phase: "checking" });

  expect(display.chatgpt).toMatchObject({
    mode: "installed",
    progress: 100,
    status: "26.1212.2500.0",
    label: "ChatGPT 26.1212.2500.0",
  });
  expect(display.triggerLabel).toBe(
    "ChatGPT 26.1212.2500.0；Codex CLI 0.174.0",
  );
  expect(
    agentInstallDisplay(missingStatus, { phase: "checking" }).chatgpt.mode,
  ).toBe("missing");

  const completed = agentInstallDisplay(missingStatus, {
    phase: "installed",
    version: "26.1212.2500.0",
  });
  expect(completed.chatgpt).toMatchObject({
    mode: "installed",
    progress: 100,
    status: "26.1212.2500.0",
  });
});

test("进程占用和更新失败是短暂反馈", () => {
  const deferred = agentInstallDisplay(missingStatus, {
    phase: "deferred",
    version: "26.1.0",
  });
  expect(deferred.chatgpt).toMatchObject({
    mode: "installed",
    progress: 100,
    status: "进程占用",
    tone: "warning",
    label: "ChatGPT 进程占用，将稍后更新",
  });

  const failed = agentInstallDisplay(missingStatus, {
    phase: "failed",
    errorCode: "agent_update_install_failed",
  });
  expect(failed.chatgpt).toMatchObject({
    mode: "installed",
    progress: 100,
    status: "更新失败",
    tone: "danger",
    label: "ChatGPT 更新失败，将在下次启动时重试",
  });

  expect(isTransientAgentInstallPhase("deferred")).toBe(true);
  expect(isTransientAgentInstallPhase("failed")).toBe(true);
  expect(isTransientAgentInstallPhase("downloading")).toBe(false);
  expect(AGENT_INSTALL_TRANSIENT_MS).toBe(4_000);
});

test("Codex CLI 增量与 ChatGPT 安装阶段互不影响", () => {
  const display = agentInstallDisplay(
    statusWith([{ form: "cli", version: "0.174.0" }]),
    {
      phase: "downloading",
      version: "26.1.0",
      downloadProgress: 20,
    },
  );

  expect(display.chatgpt.mode).toBe("downloading");
  expect(display.codexCli?.status).toBe("0.174.0");
  expect(display.wide).toBe(true);
});
