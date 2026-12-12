import { invoke } from "@tauri-apps/api/core";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { listen } from "@tauri-apps/api/event";
import { useNotification } from "@stellar/ui";

import { errorText, toRelayError } from "~/utils/errors";
import {
  shouldShowUpdatePrompt,
  updateBlockedCopy,
} from "~/utils/clientUpdatePrompt";

export type ClientUpdatePhase =
  "idle" | "checking" | "downloading" | "ready" | "installing" | "failed";

export interface ClientUpdateStatus {
  phase: ClientUpdatePhase;
  version: string | null;
  fileName: string | null;
  errorCode: string | null;
  snoozedUntil: number | null;
  windowBackground: boolean;
  workspaceKnown: boolean;
  workspaceDirty: boolean;
  extensionBusy: boolean;
  startupFailed: boolean;
}

export type ClientUpdateInstallOutcome =
  | { outcome: "started" }
  | { outcome: "notReady" }
  | { outcome: "workspaceDirty" }
  | { outcome: "extensionBusy" }
  | { outcome: "alreadyInstalling" }
  | { outcome: "failed"; code: string };

function emptyStatus(): ClientUpdateStatus {
  return {
    phase: "idle",
    version: null,
    fileName: null,
    errorCode: null,
    snoozedUntil: null,
    windowBackground: false,
    workspaceKnown: false,
    workspaceDirty: false,
    extensionBusy: false,
    startupFailed: false,
  };
}

const status = ref<ClientUpdateStatus>(emptyStatus());
const visible = ref(false);
const dismissedVersion = ref<string | null>(null);
const installRequested = ref(false);
const installing = computed(
  () => installRequested.value || status.value.phase === "installing",
);
let started = false;
let lastReadyVersion: string | null = null;
let unlistenStatus: UnlistenFn | undefined;
let unlistenPrompt: UnlistenFn | undefined;

export function useClientUpdate() {
  const notifications = useNotification();

  async function start() {
    if (started) return;
    started = true;
    unlistenStatus = await listen<ClientUpdateStatus>(
      "client-update:status",
      (event) => applyStatus(event.payload),
    );
    unlistenPrompt = await listen<{ version: string }>(
      "client-update:prompt",
      (event) => {
        // 后端只在首次就绪或 snooze 到期时发出提示，同一版本可以再次弹出。
        dismissedVersion.value = null;
        if (status.value.version !== event.payload.version) return;
        visible.value = true;
      },
    );
    try {
      applyStatus(await invoke<ClientUpdateStatus>("client_update_status"));
    } catch {
      // 浏览器开发环境没有原生命令。
    }
  }

  function stop() {
    unlistenStatus?.();
    unlistenStatus = undefined;
    unlistenPrompt?.();
    unlistenPrompt = undefined;
    started = false;
  }

  function applyStatus(next: ClientUpdateStatus) {
    status.value = next;
    // installRequested 只表示用户发起的安装；自动安装完全由 status.phase 驱动。
    if (next.phase === "ready" && next.version) {
      if (next.version !== lastReadyVersion) {
        lastReadyVersion = next.version;
        dismissedVersion.value = null;
      }
      if (shouldShowUpdatePrompt(next, dismissedVersion.value)) {
        visible.value = true;
      }
      return;
    }
    if (next.phase !== "installing") {
      visible.value = false;
    }
  }

  async function check() {
    if (
      status.value.phase === "checking" ||
      status.value.phase === "downloading" ||
      status.value.phase === "installing"
    ) {
      return;
    }
    try {
      await invoke("client_update_check");
    } catch (caught) {
      notifications.warning(errorText(toRelayError(caught)), {
        title: "更新检查失败",
      });
    }
  }

  async function install() {
    if (installing.value) return;
    installRequested.value = true;
    try {
      const result = await invoke<ClientUpdateInstallOutcome>(
        "client_update_install",
      );
      switch (result.outcome) {
        case "started":
          return;
        case "workspaceDirty":
          installRequested.value = false;
          notifications.warning(updateBlockedCopy.workspaceDirty, {
            title: "暂时无法安装",
          });
          return;
        case "extensionBusy":
          installRequested.value = false;
          notifications.warning(updateBlockedCopy.extensionBusy, {
            title: "暂时无法安装",
          });
          return;
        case "notReady":
          installRequested.value = false;
          notifications.warning(updateBlockedCopy.notReady, {
            title: "暂时无法安装",
          });
          return;
        case "alreadyInstalling":
          installRequested.value = false;
          return;
        case "failed":
          installRequested.value = false;
          notifications.error(
            errorText({
              code: result.code,
              message: "",
            }),
            {
              title: "启动安装程序失败",
            },
          );
          return;
      }
    } catch (caught) {
      installRequested.value = false;
      notifications.error(errorText(toRelayError(caught)), {
        title: "启动安装程序失败",
      });
    }
  }

  function openInstallDialog() {
    if (status.value.phase === "ready") visible.value = true;
  }

  async function defer() {
    const version = status.value.version;
    visible.value = false;
    if (version) dismissedVersion.value = version;
    try {
      await invoke("client_update_defer");
    } catch {
      // 浏览器开发环境没有原生命令。
    }
  }

  function closeInstallDialog() {
    void defer();
  }

  return {
    check,
    closeInstallDialog,
    defer,
    install,
    installing,
    openInstallDialog,
    start,
    status,
    stop,
    visible,
  };
}
