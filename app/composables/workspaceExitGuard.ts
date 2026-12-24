import { ref } from "vue";
import { useConfirm, useOverlayManager } from "@stellar/ui";

export type WorkspaceExitState = "allow" | "discard" | "blocked";

export interface WorkspaceExitOptions {
  confirmText?: string;
  description?: string;
  message?: string;
  title?: string;
}

interface WorkspaceExitEntry {
  close: () => void;
  /** 有未保存草稿：离开前需要确认，安装重启会丢失。 */
  hasDraft: () => boolean;
  /** 有正在进行、此刻不能离开的操作；不折算成未保存修改。 */
  isBusy?: () => boolean;
}

interface RegisteredWorkspaceExitEntry {
  id: number;
  entry: WorkspaceExitEntry;
}

interface RegisteredWorkspaceDirtySource {
  id: number;
  dirty: () => boolean;
}

const entries = ref<RegisteredWorkspaceExitEntry[]>([]);
const dirtySources = ref<RegisteredWorkspaceDirtySource[]>([]);
let nextEntryId = 0;
let nextDirtySourceId = 0;

function exitState(entry: WorkspaceExitEntry): WorkspaceExitState {
  if (entry.isBusy?.()) return "blocked";
  return entry.hasDraft() ? "discard" : "allow";
}

export function useWorkspaceExitGuard() {
  const { confirm, isOpen: isConfirmOpen } = useConfirm();
  const overlayManager = useOverlayManager();

  function register(entry: WorkspaceExitEntry) {
    const id = ++nextEntryId;
    entries.value = [...entries.value, { id, entry }];

    return {
      unregister() {
        entries.value = entries.value.filter((item) => item.id !== id);
      },
      requestExit(options?: WorkspaceExitOptions) {
        return requestEntryExit(id, options);
      },
    };
  }

  function registerDirtySource(dirty: () => boolean) {
    const id = ++nextDirtySourceId;
    dirtySources.value = [...dirtySources.value, { id, dirty }];

    return {
      unregister() {
        dirtySources.value = dirtySources.value.filter(
          (item) => item.id !== id,
        );
      },
    };
  }

  /**
   * 重启或安装会丢失、打断的工作：编辑面的草稿和 dirty source。
   * 仅阻止离开的操作（如加载、安装中）不算未保存修改。
   */
  function hasUnsavedChanges() {
    return (
      entries.value.some(({ entry }) => entry.hasDraft()) ||
      dirtySources.value.some(({ dirty }) => dirty())
    );
  }

  function confirmDiscard(options: WorkspaceExitOptions) {
    return confirm({
      title: options.title ?? "放弃未保存的修改",
      message: options.message ?? "未保存的修改不会保留。",
      description: options.description,
      confirmText: options.confirmText ?? "放弃修改",
      danger: true,
    });
  }

  async function requestEntryExit(
    id?: number,
    options: WorkspaceExitOptions = {},
  ) {
    if (isConfirmOpen.value) {
      overlayManager.emphasize();
      return false;
    }

    const entriesToClose = id
      ? entries.value.filter((item) => item.id === id)
      : [...entries.value].reverse();

    for (const current of entriesToClose) {
      const state = exitState(current.entry);
      if (state === "blocked") {
        overlayManager.emphasize();
        return false;
      }
      if (state === "discard") {
        const confirmed = await confirmDiscard(options);
        if (!confirmed) return false;
      }

      current.entry.close();
    }

    // 全局离开时，没有退出条目的草稿（setup、共享抽屉）也要确认。
    if (
      !id &&
      dirtySources.value.some(({ dirty }) => dirty()) &&
      !(await confirmDiscard(options))
    ) {
      return false;
    }

    return true;
  }

  function requestExit(options?: WorkspaceExitOptions) {
    return requestEntryExit(undefined, options);
  }

  return { hasUnsavedChanges, register, registerDirtySource, requestExit };
}
