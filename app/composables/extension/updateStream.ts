import { listen, type UnlistenFn } from "@tauri-apps/api/event";

import type {
  ExtensionCatalogKind,
  ExtensionCatalogSnapshot,
  ExtensionPolicyFailure,
  ExtensionPolicyOutcome,
} from "~/types/relay";

type CatalogEvent = {
  kind: ExtensionCatalogKind;
  snapshot: ExtensionCatalogSnapshot;
};

// 后端按固定间隔检查规则与插件的更新，只在结果变化时推送对应目录快照；
// 这里负责订阅、落到共享状态，并在启动或服务地址变化时先自行读取一次首帧。
export const EXTENSION_CATALOG_EVENT = "extensions:catalog";
export const EXTENSION_POLICY_EVENT = "extensions:policy";
export const EXTENSION_UPDATE_ERROR_EVENT = "extensions:update-error";

export function useExtensionUpdateStream() {
  const extensionCatalog = useExtensionCatalog();
  const { invokeLocalCommand } = useLocalCommand();
  const policyFeedback = useExtensionPolicyFeedback();
  let unlisten: UnlistenFn | undefined;
  let unlistenPolicy: UnlistenFn | undefined;
  let unlistenUpdateError: UnlistenFn | undefined;

  async function syncPolicies() {
    try {
      const outcome = await invokeLocalCommand<ExtensionPolicyOutcome>(
        "extensions_policy_sync",
        undefined,
        {
          notify: false,
          trackPending: false,
        },
      );
      policyFeedback.report(outcome);
    } catch (caught) {
      policyFeedback.reportError(caught);
    }
  }

  async function refresh() {
    try {
      await Promise.all(
        extensionCatalogKinds.map((kind) => extensionCatalog.load(kind, true)),
      );
    } catch {
      // 首帧读取失败不打断界面，连接问题由管理接口状态统一呈现。
    }
  }

  async function start() {
    if (!unlisten) {
      unlisten = await listen<CatalogEvent>(EXTENSION_CATALOG_EVENT, (event) =>
        extensionCatalog.applySnapshot(
          event.payload.kind,
          event.payload.snapshot,
        ),
      );
    }
    if (!unlistenPolicy) {
      unlistenPolicy = await listen<ExtensionPolicyOutcome>(
        EXTENSION_POLICY_EVENT,
        (event) => {
          policyFeedback.report(event.payload);
          void refresh();
        },
      );
    }
    if (!unlistenUpdateError) {
      unlistenUpdateError = await listen<ExtensionPolicyFailure>(
        EXTENSION_UPDATE_ERROR_EVENT,
        (event) => policyFeedback.reportFailure(event.payload),
      );
    }
    await syncPolicies();
    await refresh();
  }

  function stop() {
    unlisten?.();
    unlisten = undefined;
    unlistenPolicy?.();
    unlistenPolicy = undefined;
    unlistenUpdateError?.();
    unlistenUpdateError = undefined;
  }

  return { start, stop };
}
