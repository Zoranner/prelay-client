import { listen, type UnlistenFn } from "@tauri-apps/api/event";

import type {
  ExtensionCatalogKind,
  ExtensionCatalogSnapshot,
  ExtensionPolicyFailure,
  ExtensionPolicyOutcome,
  ExtensionSyncPhase,
} from "~/types/relay";

type CatalogEvent = {
  kind: ExtensionCatalogKind;
  snapshot: ExtensionCatalogSnapshot;
};

type SyncEvent = {
  name: string;
  phase: ExtensionSyncPhase;
};

// 策略同步由原生后台检查独占：进程启动即检查一次，之后按固定间隔复查。
// 这里只订阅结果、落到共享状态，并在启动或服务地址变化时读取一次首帧目录。
export const EXTENSION_CATALOG_EVENT = "extensions:catalog";
export const EXTENSION_SYNC_EVENT = "extensions:sync";
export const EXTENSION_POLICY_EVENT = "extensions:policy";
export const EXTENSION_UPDATE_ERROR_EVENT = "extensions:update-error";

export function useExtensionUpdateStream() {
  const extensionCatalog = useExtensionCatalog();
  const policyFeedback = useExtensionPolicyFeedback();
  let unlisten: UnlistenFn | undefined;
  let unlistenSync: UnlistenFn | undefined;
  let unlistenPolicy: UnlistenFn | undefined;
  let unlistenUpdateError: UnlistenFn | undefined;
  let starting: Promise<void> | null = null;

  async function loadFirstFrame() {
    try {
      await Promise.all(
        extensionCatalogKinds.map((kind) => extensionCatalog.load(kind)),
      );
    } catch {
      // 首帧读取失败不打断界面，连接问题由管理接口状态统一呈现。
    }
  }

  async function subscribe() {
    if (!unlisten) {
      unlisten = await listen<CatalogEvent>(EXTENSION_CATALOG_EVENT, (event) =>
        extensionCatalog.applySnapshot(
          event.payload.kind,
          event.payload.snapshot,
        ),
      );
    }
    if (!unlistenSync) {
      unlistenSync = await listen<SyncEvent>(EXTENSION_SYNC_EVENT, (event) =>
        extensionCatalog.applyProgress(event.payload.name, event.payload.phase),
      );
    }
    if (!unlistenPolicy) {
      unlistenPolicy = await listen<ExtensionPolicyOutcome>(
        EXTENSION_POLICY_EVENT,
        (event) => {
          policyFeedback.report(event.payload);
        },
      );
    }
    if (!unlistenUpdateError) {
      unlistenUpdateError = await listen<ExtensionPolicyFailure>(
        EXTENSION_UPDATE_ERROR_EVENT,
        (event) => policyFeedback.reportFailure(event.payload),
      );
    }
  }

  // 启动阶段只订阅并读取首帧；并发的 start 共享同一轮，不重复发起目录读取。
  function start() {
    if (starting) return starting;
    starting = subscribe()
      .then(loadFirstFrame)
      .finally(() => {
        starting = null;
      });
    return starting;
  }

  function stop() {
    unlisten?.();
    unlisten = undefined;
    unlistenSync?.();
    unlistenSync = undefined;
    unlistenPolicy?.();
    unlistenPolicy = undefined;
    unlistenUpdateError?.();
    unlistenUpdateError = undefined;
  }

  return { start, stop };
}
