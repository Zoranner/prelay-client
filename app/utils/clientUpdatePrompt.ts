export interface ClientUpdatePromptStatus {
  phase: string;
  version: string | null;
  windowBackground: boolean;
  workspaceKnown: boolean;
  workspaceDirty: boolean;
  extensionBusy: boolean;
  startupFailed: boolean;
  snoozedUntil: number | null;
}

export const updateBlockedCopy = {
  workspaceUnknown: "正在确认工作区状态，稍后自动恢复。",
  workspaceDirty: "请先保存或关闭未保存的修改。",
  extensionBusy: "扩展正在安装/更新中，请完成后再安装。",
  notReady: "更新尚未准备好，请稍后重试。",
} as const;

export function canInstallUpdate(status: ClientUpdatePromptStatus) {
  return (
    status.phase === "ready" &&
    status.workspaceKnown &&
    !status.workspaceDirty &&
    !status.extensionBusy
  );
}

export function updateBlockedReason(
  status: ClientUpdatePromptStatus,
): string | null {
  if (status.phase !== "ready" || canInstallUpdate(status)) return null;
  if (!status.workspaceKnown) return updateBlockedCopy.workspaceUnknown;
  if (status.workspaceDirty) return updateBlockedCopy.workspaceDirty;
  if (status.extensionBusy) return updateBlockedCopy.extensionBusy;
  return null;
}

export function updateDialogCopy(version: string | null, canInstall: boolean) {
  const copy = `Prelay ${version ?? ""} 已下载。`;
  return canInstall ? `${copy}安装会重启客户端，不影响正在进行的调用。` : copy;
}

export function shouldShowUpdatePrompt(
  status: ClientUpdatePromptStatus,
  dismissedVersion: string | null,
  now = Date.now(),
) {
  if (status.phase !== "ready" || !status.version) return false;
  if (status.windowBackground) return false;
  if (status.startupFailed) return false;
  if (!status.workspaceKnown || status.workspaceDirty || status.extensionBusy) {
    return false;
  }
  if (status.snoozedUntil !== null && now < status.snoozedUntil) return false;
  return dismissedVersion !== status.version;
}
