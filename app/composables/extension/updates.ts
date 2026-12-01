import type {
  ExtensionCatalogKind,
  ExtensionPolicyOutcome,
} from "~/types/relay";

// 并发的插件刷新共享同一次策略同步；它只作为后台动作，不阻塞目录读取。
let pendingPolicySync: Promise<void> | null = null;

export function useExtensionUpdates() {
  const extensionCatalog = useExtensionCatalog();
  const { invokeLocalCommand } = useLocalCommand();
  const policyFeedback = useExtensionPolicyFeedback();

  function syncPoliciesInBackground() {
    if (pendingPolicySync) return pendingPolicySync;
    pendingPolicySync = (async () => {
      let outcome: ExtensionPolicyOutcome;
      try {
        outcome = await invokeLocalCommand<ExtensionPolicyOutcome>(
          "extensions_policy_sync",
          undefined,
          {
            notify: false,
            trackPending: false,
          },
        );
      } catch (caught) {
        policyFeedback.reportError(caught);
        return;
      }
      policyFeedback.report(outcome);
      // 对账结果落在本地记录里，目录必须回读才反映新状态。
      try {
        await extensionCatalog.load("plugin", true);
      } catch {
        // 回读失败不覆盖已完成的同步结果，由下次刷新或列表空态呈现。
      }
    })().finally(() => {
      pendingPolicySync = null;
    });
    return pendingPolicySync;
  }

  // 扩展页刷新时目录先读并展示；插件策略同步随后在后台进行。
  async function refresh(kind: ExtensionCatalogKind) {
    const catalog = extensionCatalog.load(kind, true);
    if (kind === "plugin") void syncPoliciesInBackground();
    await catalog;
  }

  return { refresh };
}
