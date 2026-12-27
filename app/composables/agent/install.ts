import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AgentInstallStatus } from "~/types/relay";

import { useAgentStatus } from "~/composables/agent/status";
import {
  AGENT_INSTALL_TRANSIENT_MS,
  isTransientAgentInstallPhase,
} from "~/utils/agent/installDisplay";

function emptyStatus(): AgentInstallStatus {
  return {
    phase: "idle",
    version: null,
    downloadProgress: null,
    errorCode: null,
  };
}

const status = ref<AgentInstallStatus>(emptyStatus());
let started = false;
let unlistenStatus: UnlistenFn | undefined;
let transientTimer: number | undefined;
let suppressedTransientKey: string | undefined;

function transientStatusKey(value: AgentInstallStatus) {
  return [value.phase, value.version ?? "", value.errorCode ?? ""].join("|");
}

function clearTransientTimer() {
  if (transientTimer === undefined) return;
  window.clearTimeout(transientTimer);
  transientTimer = undefined;
}

export function useAgentInstall() {
  const { refreshAgentStatus } = useAgentStatus();

  function applyStatus(next: AgentInstallStatus) {
    const transient = isTransientAgentInstallPhase(next.phase);
    const transientKey = transientStatusKey(next);
    if (transient && suppressedTransientKey === transientKey) {
      status.value = emptyStatus();
      return;
    }

    clearTransientTimer();
    suppressedTransientKey = undefined;
    status.value = next;

    if (transient) {
      transientTimer = window.setTimeout(() => {
        transientTimer = undefined;
        if (
          isTransientAgentInstallPhase(status.value.phase) &&
          transientStatusKey(status.value) === transientKey
        ) {
          suppressedTransientKey = transientKey;
          status.value = emptyStatus();
        }
      }, AGENT_INSTALL_TRANSIENT_MS);
    } else if (next.phase === "installed") {
      void refreshAgentStatus();
    }
  }

  async function start() {
    if (started) return;
    started = true;
    try {
      unlistenStatus = await listen<AgentInstallStatus>(
        "agent-install:status",
        (event) => applyStatus(event.payload),
      );
    } catch {
      started = false;
      return;
    }
    try {
      applyStatus(await invoke<AgentInstallStatus>("agent_install_status"));
    } catch {
      // 浏览器开发环境没有原生命令。
    }
  }

  function stop() {
    unlistenStatus?.();
    unlistenStatus = undefined;
    started = false;
  }

  return {
    status,
    start,
    stop,
  };
}
