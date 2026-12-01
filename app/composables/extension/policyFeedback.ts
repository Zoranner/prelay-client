import { useNotification } from "@stellar/ui";

import type {
  ExtensionPolicyFailure,
  ExtensionPolicyOutcome,
} from "~/types/relay";
import { errorText, toRelayError } from "~/utils/errors";

export function useExtensionPolicyFeedback() {
  const notifications = useNotification();
  const persistent = useState<Record<string, number>>(
    "extension-policy-error-ids",
    () => ({}),
  );

  function failureText(item: ExtensionPolicyFailure) {
    if (item.code === "extension_owned_by_other") {
      return item.message;
    }
    return errorText({ code: item.code, message: item.message });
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
    const message =
      item.code === "extension_owned_by_other"
        ? `${item.message} 如无法处理，请联系该插件开发者。`
        : failureText(item);
    const id = notifications.error(message, {
      title: "扩展目标已被其他扩展包占用",
      duration: 0,
    });
    persistent.value = { ...persistent.value, [key]: id };
  }

  function report(outcome: ExtensionPolicyOutcome) {
    const ownershipFailures = outcome.failed.filter(
      (item) => item.code === "extension_owned_by_other",
    );
    clearResolved(new Set(ownershipFailures.map(failureKey)));
    if (outcome.error) {
      notifications.error(
        errorText({
          code: outcome.error.code,
          message: outcome.error.message,
        }),
        { title: "扩展策略同步失败" },
      );
    }
    if (outcome.failed.length) {
      for (const item of outcome.failed) {
        if (item.code === "extension_owned_by_other") {
          showPersistent(item);
          continue;
        }
        notifications.error(`${item.name}：${failureText(item)}`, {
          title: "扩展策略同步失败",
        });
      }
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
    notifications.error(errorText(toRelayError(caught)), {
      title: "扩展策略同步失败",
    });
  }

  function reportFailure(item: ExtensionPolicyFailure) {
    if (item.code === "extension_owned_by_other") {
      showPersistent(item);
      return;
    }
    notifications.error(failureText(item), {
      title: "扩展自动更新失败",
    });
  }

  return { report, reportError, reportFailure };
}
