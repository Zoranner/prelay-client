import type { AgentItem, CodexSettings } from "~/types/relay";
import { useAgentStatus } from "~/composables/agent/status";
import { waitForAgentSync } from "~/composables/agent/sync";

let itemsRequest: Promise<void> | undefined;

export function useAgentWorkspace() {
  const { invokeLocalCommand } = useLocalCommand();
  const { status, statusLoaded, statusLoading, refreshAgentStatus } =
    useAgentStatus();
  const items = useState<AgentItem[]>("agent-workspace-items", () => []);
  const itemsLoaded = useState("agent-workspace-items-loaded", () => false);
  const itemsLoading = useState(
    "agent-workspace-items-loading",
    () => false,
  );
  const settings = useState<CodexSettings | null>(
    "agent-workspace-settings",
    () => null,
  );
  const settingsLoading = useState(
    "agent-workspace-settings-loading",
    () => false,
  );
  const settingsLoaded = useState(
    "agent-workspace-settings-loaded",
    () => false,
  );

  async function loadItems(force = false) {
    if (!force && (itemsLoaded.value || itemsLoading.value)) {
      return;
    }
    if (itemsRequest) return itemsRequest;

    itemsLoading.value = true;
    itemsRequest = (async () => {
      try {
        items.value = await invokeLocalCommand<AgentItem[]>(
          "agent_items_get",
          undefined,
          { notify: false, trackPending: false },
        );
        itemsLoaded.value = true;
      } catch {
        // The page represents unavailable local content with an empty result.
      } finally {
        itemsLoading.value = false;
        itemsRequest = undefined;
      }
    })();

    return itemsRequest;
  }

  async function loadSettings(force = false) {
    if (!force && (settingsLoaded.value || settingsLoading.value)) {
      return;
    }

    settingsLoading.value = true;
    try {
      // 接入点改动后的对账先落盘，避免读到旧连接信息再原样写回。
      await waitForAgentSync();
      settings.value = await invokeLocalCommand<CodexSettings>(
        "agent_settings_get",
        undefined,
        { notify: false, trackPending: false },
      );
      settingsLoaded.value = true;
    } catch {
      // The page-level loading state represents unavailable local settings.
    } finally {
      settingsLoading.value = false;
    }
  }

  async function refreshAgent() {
    await Promise.all([loadItems(true), loadSettings(true)]);
  }

  async function reloadSettings() {
    await loadSettings(true);
  }

  return {
    status,
    statusLoaded,
    statusLoading,
    refreshAgentStatus,
    items,
    itemsLoading,
    settings,
    settingsLoading,
    settingsLoaded,
    refreshAgent,
    reloadSettings,
  };
}
