import type { AgentStatus } from "~/types/relay";

let statusRequest: Promise<AgentStatus | null> | undefined;

export function useAgentStatus() {
  const { invokeLocalCommand } = useLocalCommand();
  const status = useState<AgentStatus | null>(
    "agent-workspace-status",
    () => null,
  );
  const statusLoaded = useState(
    "agent-workspace-status-loaded",
    () => false,
  );
  const statusLoading = useState(
    "agent-workspace-status-loading",
    () => false,
  );

  async function refreshAgentStatus(): Promise<AgentStatus | null> {
    if (statusRequest) return statusRequest;

    statusLoaded.value = false;
    statusLoading.value = true;
    const request = (async () => {
      try {
        const value = await invokeLocalCommand<AgentStatus>(
          "agents_status",
          undefined,
          { notify: false, trackPending: false },
        );
        status.value = value;
        return value;
      } catch {
        // Local detection failure keeps the last known installation snapshot.
        return status.value;
      } finally {
        statusLoaded.value = true;
        statusLoading.value = false;
        statusRequest = undefined;
      }
    })();
    statusRequest = request;

    return request;
  }

  return {
    status,
    statusLoaded,
    statusLoading,
    refreshAgentStatus,
  };
}
