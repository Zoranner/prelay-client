import { useNotification } from "@stellar/ui";

import type {
  ExtensionPolicyFailure,
  ExtensionPolicyOutcome,
} from "~/types/relay";
import { errorText, toRelayError } from "~/utils/errors";

export function useExtensionPolicyFeedback() {
  const notifications = useNotification();
  const policyState = useExtensionPolicyState();

  function pendingKey(item: ExtensionPolicyOutcome["pending"][number]) {
    return `${item.action}:${item.name}`;
  }

  function failureText(item: ExtensionPolicyFailure) {
    if (item.code === "extension_owned_by_other") {
      return item.message;
    }
    return errorText({ code: item.code, message: item.message });
  }

  function report(outcome: ExtensionPolicyOutcome) {
    const known = new Set(policyState.pending.value.map(pendingKey));
    const fresh = outcome.pending.filter(
      (item) => !known.has(pendingKey(item)),
    );
    policyState.report(outcome);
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
      notifications.error(
        outcome.failed
          .map((item) => `${item.name}：${failureText(item)}`)
          .join("；"),
        { title: "扩展策略同步失败" },
      );
    }
    if (outcome.warnings.length) {
      notifications.warning([...new Set(outcome.warnings)].join(" "), {
        title: "扩展策略同步警告",
      });
    }
    if (
      !outcome.error &&
      !outcome.failed.length &&
      !outcome.pending.length &&
      outcome.installed.length
    ) {
      const hooks = outcome.review.length
        ? `，写入 ${outcome.review.length} 个 Hook`
        : "";
      notifications.success(
        `扩展策略同步完成：安装 ${outcome.installed.length} 个${hooks}。`,
      );
    }
    if (!outcome.error && !outcome.failed.length && fresh.length) {
      notifications.warning(
        `有 ${fresh.length} 个扩展策略待确认，请到扩展页处理。`,
        { title: "扩展策略待确认" },
      );
    }
  }

  function reportError(caught: unknown) {
    notifications.error(errorText(toRelayError(caught)), {
      title: "扩展策略同步失败",
    });
  }

  function reportFailure(item: ExtensionPolicyFailure) {
    notifications.error(failureText(item), {
      title: "扩展自动更新失败",
    });
  }

  return { report, reportError, reportFailure };
}
