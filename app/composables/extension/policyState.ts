import type {
  ExtensionPolicyOutcome,
  ExtensionPolicyPending,
  ExtensionPolicyPendingAction,
} from "~/types/relay";

function pendingKey(name: string, action: ExtensionPolicyPendingAction) {
  return `${action}:${name}`;
}

export function useExtensionPolicyState() {
  const pending = useState<ExtensionPolicyPending[]>(
    "extension-policy-pending",
    () => [],
  );
  const applying = useState<boolean>("extension-policy-applying", () => false);

  function setPending(items: ExtensionPolicyPending[]) {
    pending.value = items;
  }

  function clear() {
    pending.value = [];
  }

  function report(outcome: ExtensionPolicyOutcome) {
    setPending(outcome.pending);
  }

  /** 用户已处理某条策略动作时，先在本机列表移除，避免等待下一轮同步。 */
  function resolve(name: string, action: ExtensionPolicyPendingAction) {
    const key = pendingKey(name, action);
    setPending(
      pending.value.filter(
        (item) => pendingKey(item.name, item.action) !== key,
      ),
    );
  }

  return { applying, clear, pending, report, resolve, setPending };
}
