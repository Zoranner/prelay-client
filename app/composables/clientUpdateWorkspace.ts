import { invoke, isTauri } from "@tauri-apps/api/core";

import { useWorkspaceExitGuard } from "~/composables/workspaceExitGuard";

/**
 * 把工作区未保存状态同步给客户端更新协调器。
 *
 * 协调器只消费一个 boolean；具体哪些编辑面有草稿或写入进行中由 workspaceExitGuard 汇总。
 */
export function useClientUpdateWorkspace() {
  const workspaceExit = useWorkspaceExitGuard();
  const dirty = computed(() => workspaceExit.hasUnsavedChanges());
  let lastReported: boolean | undefined;

  watch(
    dirty,
    (value) => {
      if (lastReported === value) return;
      lastReported = value;
      if (!isTauri()) return;
      void invoke("client_update_workspace_state", { dirty: value }).catch(
        () => {
          // 上报失败时保持未知，下一次状态变化时重试。
          lastReported = undefined;
        },
      );
    },
    { immediate: true },
  );

  return { dirty };
}
