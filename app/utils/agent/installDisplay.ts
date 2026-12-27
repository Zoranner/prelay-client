import type {
  AgentInstallPhase,
  AgentInstallStatus,
  AgentStatus,
} from "~/types/relay";
import {
  agentIdentitiesFor,
  agentIdentityFor,
  type AgentIdentity,
} from "~/utils/agent/client";

export type AgentInstallIconMode =
  "missing" | "downloading" | "installing" | "installed";
export type AgentInstallTone = "default" | "warning" | "danger";

export interface AgentInstallRow {
  identity: AgentIdentity;
  status: string;
  tone: AgentInstallTone;
  label: string;
}

export interface AgentInstallDisplay {
  chatgpt: AgentInstallRow & {
    mode: AgentInstallIconMode;
    progress: number;
  };
  codexCli: AgentInstallRow | null;
  wide: boolean;
  triggerLabel: string;
}

export const AGENT_INSTALL_TRANSIENT_MS = 4_000;

export function isTransientAgentInstallPhase(
  phase: AgentInstallPhase,
): boolean {
  return phase === "deferred" || phase === "failed";
}

export function normalizeDownloadProgress(
  progress: number | null | undefined,
): number | null {
  if (typeof progress !== "number" || !Number.isFinite(progress)) return null;
  return Math.min(100, Math.max(0, Math.trunc(progress)));
}

export function agentInstallDisplay(
  status: AgentStatus | null,
  installStatus: AgentInstallStatus | null,
): AgentInstallDisplay {
  const identities = agentIdentitiesFor(status);
  const chatgpt =
    identities.find((identity) => identity.form === "desktop") ??
    agentIdentityFor("desktop", null);
  const codexIdentity =
    identities.find((identity) => identity.form === "cli") ?? null;
  const installedText = chatgpt.version !== null ? chatgpt.version : "已安装";
  const missing = {
    identity: chatgpt,
    mode: "missing" as const,
    progress: 0,
    status: "未安装",
    tone: "default" as const,
    label: "ChatGPT 未安装",
  };
  const installed = {
    identity: chatgpt,
    mode: "installed" as const,
    progress: 100,
    status: installedText,
    tone: "default" as const,
    label: `ChatGPT ${installedText}`,
  };

  let chatgptDisplay: AgentInstallDisplay["chatgpt"];
  switch (installStatus?.phase) {
    case "downloading": {
      const progress = normalizeDownloadProgress(
        installStatus.downloadProgress,
      );
      const progressText = progress === null ? "" : ` ${progress}%`;
      chatgptDisplay = {
        identity: chatgpt,
        mode: "downloading",
        progress: progress ?? 0,
        status: `正在下载${progressText}`,
        tone: "default",
        label:
          progress === null
            ? "ChatGPT 正在下载"
            : `ChatGPT 正在下载，已完成 ${progress}%`,
      };
      break;
    }
    case "installing":
      chatgptDisplay = {
        identity: chatgpt,
        mode: "installing",
        progress: 100,
        status: "正在安装...",
        tone: "default",
        label: "ChatGPT 正在安装...",
      };
      break;
    case "installed": {
      const completedText = installStatus.version ?? installedText;
      chatgptDisplay = {
        ...installed,
        status: completedText,
        label: `ChatGPT ${completedText}`,
      };
      break;
    }
    case "deferred":
      chatgptDisplay = {
        ...installed,
        status: "进程占用",
        tone: "warning",
        label: "ChatGPT 进程占用，将稍后更新",
      };
      break;
    case "failed":
      chatgptDisplay = {
        ...installed,
        status: "更新失败",
        tone: "danger",
        label: "ChatGPT 更新失败，将在下次启动时重试",
      };
      break;
    default:
      chatgptDisplay = chatgpt.version === null ? missing : installed;
  }

  const codexCli = codexIdentity
    ? {
        identity: codexIdentity,
        status: codexIdentity.version ?? "已安装",
        tone: "default" as const,
        label: `Codex CLI ${codexIdentity.version ?? "已安装"}`,
      }
    : null;
  const triggerLabel = codexCli
    ? `${chatgptDisplay.label}；${codexCli.label}`
    : chatgptDisplay.label;

  return {
    chatgpt: chatgptDisplay,
    codexCli,
    wide: codexCli !== null,
    triggerLabel,
  };
}
