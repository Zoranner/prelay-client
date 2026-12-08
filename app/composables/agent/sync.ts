import { useNotification } from "@stellar/ui";
import type { AgentStatus, CodexSettings, RelayEndpoint } from "~/types/relay";
import { codexConnectionFor } from "~/utils/agent/connections";
import { agentDefinition } from "~/utils/agent/client";
import { modelCatalogEntry, useModelCatalog } from "~/stores/modelCatalog";
import { normalizeReasoningEffort } from "~/utils/model/reasoning";
import {
  agentSettingsForSave,
  agentModelFallback,
  linkedEndpoint,
  type AgentEndpointLinks,
} from "~/utils/agent/sync";
import { useAgentStatus } from "~/composables/agent/status";
import { useLocalCommand } from "~/composables/command/local";
import { useRelayCommand } from "~/composables/command/relay";
import { useRelayStore } from "~/stores/relay";

export type AgentRewriteStatus =
  "synced" | "unchanged" | "missing_endpoint" | "not_linked" | "skipped";

export type AgentSyncOutcome = {
  status: AgentRewriteStatus;
  fallback?: { from: string; to: string };
};

let pendingSync: Promise<AgentSyncOutcome> | null = null;

/** 智能体页读取设置前先等对账落盘，避免读到旧副本再写回去。 */
export function waitForAgentSync() {
  return pendingSync ?? Promise.resolve();
}

export function useAgentSync() {
  const notifications = useNotification();
  const { invokeCommand } = useRelayCommand();
  const { invokeLocalCommand } = useLocalCommand();
  const { refreshAgentStatus } = useAgentStatus();
  const { status: catalogStatus } = useModelCatalog();
  const { bootstrap } = useRelayStore();

  function notify(outcome: AgentSyncOutcome) {
    if (outcome.status === "synced") {
      notifications.success(
        outcome.fallback
          ? `默认模型已从 ${outcome.fallback.from} 回退为 ${outcome.fallback.to}，其余设置保持不变。`
          : "连接信息与模型清单已同步到当前接入点。",
        { title: `${agentDefinition.label} 已同步` },
      );
    }
    if (outcome.status === "missing_endpoint") {
      notifications.warning("引用的接入点已不存在，请在设置里重新选择。", {
        title: `${agentDefinition.label} 需要处理`,
      });
    }
  }

  async function syncHost(
    endpoints: RelayEndpoint[],
    links: AgentEndpointLinks,
    status: AgentStatus | null,
    relayUrl: string,
    matches?: (endpointId: string) => boolean,
  ): Promise<AgentSyncOutcome> {
    if (!status?.installed) {
      return { status: "skipped" };
    }
    const settings = await invokeLocalCommand<CodexSettings>(
      "agent_settings_get",
      undefined,
      { notify: false, trackPending: false },
    );
    const endpoint = linkedEndpoint({
      settings,
      links,
      endpoints,
      relayUrl,
    });
    if (!endpoint) {
      return {
        status: links.codex ? "missing_endpoint" : "not_linked",
      };
    }
    if (matches && !matches(endpoint.id)) {
      return { status: "skipped" };
    }
    const selection = agentModelFallback(endpoint, settings.model);
    if (!selection) return { status: "skipped" };

    const request = buildCodexRequest(
      settings,
      selection.model,
      endpoint,
      relayUrl,
    );
    const changed = await invokeLocalCommand<boolean>(
      "agent_settings_save",
      request,
      { notify: true, trackPending: false },
    );
    return {
      status: changed ? "synced" : "unchanged",
      ...(selection.fallback ? { fallback: selection.fallback } : {}),
    };
  }

  function buildCodexRequest(
    settings: CodexSettings,
    model: string,
    endpoint: RelayEndpoint,
    relayUrl: string,
  ) {
    const rest = agentSettingsForSave(settings);
    const catalogModel = modelCatalogEntry(model);
    const reasoningEffort =
      catalogModel && "reasoning_efforts" in catalogModel
        ? normalizeReasoningEffort(rest.reasoningEffort ?? "", catalogModel)
        : rest.reasoningEffort;
    return {
      settings: {
        ...rest,
        model,
        ...(reasoningEffort ? { reasoningEffort } : {}),
      },
      connection: { ...codexConnectionFor(endpoint, relayUrl) },
    };
  }

  /** 保存设置时去掉连接字段：地址与 Key 由 connection 承载，不属于设置。 */
  function settingsPayload(settings: CodexSettings) {
    return agentSettingsForSave(settings);
  }

  async function sync(
    matches?: (endpointId: string) => boolean,
  ): Promise<AgentSyncOutcome> {
    const relayUrl = bootstrap.value?.relay_url;
    if (!relayUrl || catalogStatus.value !== "ready") {
      // 目录没就绪时不做半套对账，等下一次触发。
      return { status: "skipped" };
    }
    const [links, endpoints, status] = await Promise.all([
      invokeLocalCommand<AgentEndpointLinks>(
        "agent_endpoint_links_get",
        undefined,
        {
          notify: false,
          trackPending: false,
        },
      ),
      invokeCommand<RelayEndpoint[]>("endpoints_list"),
      refreshAgentStatus(),
    ]);
    const outcome = await syncHost(endpoints, links, status, relayUrl, matches);
    notify(outcome);
    return outcome;
  }

  /** 接入点被删除后：把它写进宿主配置的地址与 Key 一并清掉。 */
  async function clear(endpoint: RelayEndpoint): Promise<AgentSyncOutcome> {
    const relayUrl = bootstrap.value?.relay_url ?? "";
    const [links, status] = await Promise.all([
      invokeLocalCommand<AgentEndpointLinks>(
        "agent_endpoint_links_get",
        undefined,
        { notify: false, trackPending: false },
      ),
      refreshAgentStatus(),
    ]);
    if (!status?.installed) return { status: "skipped" };
    const settings = await invokeLocalCommand<CodexSettings>(
      "agent_settings_get",
      undefined,
      { notify: false, trackPending: false },
    );
    // 只清引用这个接入点的宿主：记录命中，或按名字认领得上。
    const matched = linkedEndpoint({
      settings,
      links,
      endpoints: [endpoint],
      relayUrl,
    });
    if (!matched) return { status: "not_linked" };
    const changed = await invokeLocalCommand<boolean>(
      "agent_settings_save",
      {
        settings: settingsPayload(settings),
        connection: null,
      },
      { notify: true, trackPending: false },
    );
    if (changed) {
      notifications.success("已移除已删除接入点的地址与 Key。", {
        title: `${agentDefinition.label} 已解除接入`,
      });
    }
    return { status: changed ? "synced" : "unchanged" };
  }

  function track(work: () => Promise<AgentSyncOutcome>) {
    const running = pendingSync ?? Promise.resolve();
    const next = (async () => {
      await running;
      return await work();
    })();
    pendingSync = next;
    return next.finally(() => {
      if (pendingSync === next) pendingSync = null;
    });
  }

  return {
    /** 保存接入点或重置 Token 后：只对账引用这个接入点的宿主。 */
    syncEndpoint(endpointId: string) {
      return track(() => sync((id) => id === endpointId));
    },
    /** 启动、切换服务地址后：对账所有记录在案的宿主。 */
    syncAll() {
      return track(() => sync());
    },
    /** 删除接入点后：清掉宿主配置里留下的地址与 Key。 */
    clearEndpoint(endpoint: RelayEndpoint) {
      return track(() => clear(endpoint));
    },
  };
}
