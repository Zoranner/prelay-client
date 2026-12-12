import { useNotification } from "@stellar/ui";

import type {
  ExtensionPolicyFailure,
  ExtensionPolicyOutcome,
} from "~/types/relay";
import { errorText, errorTitle, toRelayError } from "~/utils/errors";

/**
 * 需要一直显示到冲突解除的码。
 *
 * 归属冲突通常由自动对账触发，用户处理前每轮都会再次出现；
 * 普通失败只弹一次，避免重复噪声。
 */
const PERSISTENT_CODES = new Set(["extension_owned_by_other"]);

export function useExtensionPolicyFeedback() {
  const notifications = useNotification();
  const persistent = useState<Record<string, number>>(
    "extension-policy-error-ids",
    () => ({}),
  );

  function failureText(item: ExtensionPolicyFailure) {
    return errorText({
      code: item.code,
      message: item.message,
      details: item.details,
    });
  }

  function failureTitle(item: ExtensionPolicyFailure) {
    return errorTitle(item);
  }

  function failureKey(item: ExtensionPolicyFailure) {
    return `${item.code}:${item.name}`;
  }

  function clearResolved(active: Set<string>) {
    const next = { ...persistent.value };
    let changed = false;
    for (const [key, id] of Object.entries(next)) {
      if (active.has(key)) continue;
      notifications.removeNotification(id);
      delete next[key];
      changed = true;
    }
    if (changed) persistent.value = next;
  }

  function showPersistent(item: ExtensionPolicyFailure) {
    const key = failureKey(item);
    if (persistent.value[key]) return;
    const id = notifications.error(failureText(item), {
      title: failureTitle(item) ?? "扩展同步失败",
      duration: 0,
    });
    persistent.value = { ...persistent.value, [key]: id };
  }

  function report(outcome: ExtensionPolicyOutcome) {
    const persistentFailures = outcome.failed.filter((item) =>
      PERSISTENT_CODES.has(item.code),
    );
    clearResolved(new Set(persistentFailures.map(failureKey)));
    if (outcome.error) {
      notifications.error(failureText(outcome.error), {
        title: failureTitle(outcome.error) ?? "扩展策略同步失败",
      });
    }
    for (const item of outcome.failed) {
      if (PERSISTENT_CODES.has(item.code)) {
        showPersistent(item);
        continue;
      }
      notifications.error(`${item.name}：${failureText(item)}`, {
        title: failureTitle(item) ?? "扩展策略同步失败",
      });
    }
    if (outcome.warnings.length) {
      notifications.warning([...new Set(outcome.warnings)].join(" "), {
        title: "扩展策略同步警告",
      });
    }
    if (!outcome.error && !outcome.failed.length) {
      const parts: string[] = [];
      const hooks = outcome.review.length
        ? `，写入 ${outcome.review.length} 个 Hook`
        : "";
      if (outcome.installed.length) {
        parts.push(`安装/更新 ${outcome.installed.length} 个${hooks}`);
      }
      if (outcome.uninstalled.length) {
        parts.push(`卸载 ${outcome.uninstalled.length} 个`);
      }
      if (parts.length) {
        notifications.success(`扩展策略同步完成：${parts.join("，")}。`);
      }
    }
  }

  function reportError(caught: unknown) {
    const error = toRelayError(caught);
    notifications.error(errorText(error), {
      title: errorTitle(error) ?? "扩展策略同步失败",
    });
  }

  /**
   * 自动更新失败可以持久显示到冲突解除；手动安装只提示一次，
   * 否则用户卸载占用方后还要等下一轮对账才能消掉这条通知。
   */
  function reportFailure(
    item: ExtensionPolicyFailure,
    options: { persistent?: boolean } = {},
  ) {
    if (options.persistent !== false && PERSISTENT_CODES.has(item.code)) {
      showPersistent(item);
      return;
    }
    notifications.error(failureText(item), {
      title: failureTitle(item) ?? "扩展自动更新失败",
    });
  }

  return { report, reportError, reportFailure };
}
