export interface ClientUpdatePromptStatus {
  phase: string;
  version: string | null;
  windowBackground: boolean;
  snoozedUntil: number | null;
}

export function shouldShowUpdatePrompt(
  status: ClientUpdatePromptStatus,
  dismissedVersion: string | null,
  now = Date.now(),
) {
  if (status.phase !== "ready" || !status.version) return false;
  if (status.windowBackground) return false;
  if (status.snoozedUntil !== null && now < status.snoozedUntil) return false;
  return dismissedVersion !== status.version;
}
