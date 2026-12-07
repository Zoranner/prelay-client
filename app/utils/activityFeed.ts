import { ref, shallowRef, type Ref, type ShallowRef } from "vue";

import type { Activity } from "~/types/relay";

export const ACTIVITY_FEED_STALE_MS = 30_000;
export const ACTIVITY_FEED_DEFAULT_LIMIT = 100;

type LoadMode = "initial" | "refresh";

export interface ActivityFeedOptions {
  fetchActivities: (limit: number) => Promise<Activity[]>;
  now?: () => number;
}

export interface ActivityFeed {
  activities: ShallowRef<Activity[]>;
  limit: Ref<number>;
  loadedAt: Ref<number | null>;
  initialLoading: Ref<boolean>;
  refreshing: Ref<boolean>;
  ensureLoaded: () => Promise<void>;
  refresh: () => Promise<void>;
  setLimit: (next: number) => Promise<void>;
  clear: () => void;
}

interface PendingRequest {
  requestId: number;
  promise: Promise<void>;
}

export function createActivityFeed({
  fetchActivities,
  now = Date.now,
}: ActivityFeedOptions): ActivityFeed {
  const activities = shallowRef<Activity[]>([]);
  const limit = ref(ACTIVITY_FEED_DEFAULT_LIMIT);
  const loadedAt = ref<number | null>(null);
  const initialLoading = ref(false);
  const refreshing = ref(false);
  const inFlight = new Map<number, PendingRequest>();
  let requestId = 0;

  async function execute(id: number, targetLimit: number) {
    try {
      const rows = await fetchActivities(targetLimit);
      if (id !== requestId) return;
      activities.value = rows;
      loadedAt.value = now();
    } catch {
      // 失败保留旧数据，错误由命令层统一呈现。
    } finally {
      if (id === requestId) {
        initialLoading.value = false;
        refreshing.value = false;
      }
    }
  }

  function request(targetLimit: number, mode: LoadMode): Promise<void> {
    const pending = inFlight.get(targetLimit);
    // 只有仍然有效的请求才能复用；切换条数后旧请求的结果会被丢弃。
    if (pending && pending.requestId === requestId) return pending.promise;

    const id = ++requestId;
    if (mode === "initial") {
      initialLoading.value = true;
    } else {
      refreshing.value = true;
    }

    const current = execute(id, targetLimit).finally(() => {
      if (inFlight.get(targetLimit)?.promise === current) {
        inFlight.delete(targetLimit);
      }
    });
    inFlight.set(targetLimit, { requestId: id, promise: current });
    return current;
  }

  function ensureLoaded(): Promise<void> {
    if (loadedAt.value === null) {
      return request(limit.value, "initial");
    }
    if (now() - loadedAt.value >= ACTIVITY_FEED_STALE_MS) {
      return request(limit.value, "refresh");
    }
    return Promise.resolve();
  }

  function refresh(): Promise<void> {
    return request(
      limit.value,
      loadedAt.value === null ? "initial" : "refresh",
    );
  }

  function setLimit(next: number): Promise<void> {
    if (next === limit.value) return Promise.resolve();
    limit.value = next;
    if (activities.value.length > next) {
      activities.value = activities.value.slice(0, next);
    }
    return request(next, loadedAt.value === null ? "initial" : "refresh");
  }

  function clear(): void {
    requestId += 1;
    inFlight.clear();
    activities.value = [];
    limit.value = ACTIVITY_FEED_DEFAULT_LIMIT;
    loadedAt.value = null;
    initialLoading.value = false;
    refreshing.value = false;
  }

  return {
    activities,
    limit,
    loadedAt,
    initialLoading,
    refreshing,
    ensureLoaded,
    refresh,
    setLimit,
    clear,
  };
}
