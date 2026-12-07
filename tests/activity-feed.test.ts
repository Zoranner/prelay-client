import { expect, test } from "bun:test";
import type { Activity } from "../app/types/relay";
import {
  ACTIVITY_FEED_STALE_MS,
  createActivityFeed,
} from "../app/utils/activityFeed";

const rows = (count: number, prefix = "activity"): Activity[] =>
  Array.from(
    { length: count },
    (_, index) => ({ id: `${prefix}-${index}` }) as Activity,
  );

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<T>((resolvePromise, rejectPromise) => {
    resolve = resolvePromise;
    reject = rejectPromise;
  });
  return { promise, resolve, reject };
}

test("缓存有效期内进入活动页只请求一次", async () => {
  let calls = 0;
  const feed = createActivityFeed({
    fetchActivities: async () => {
      calls += 1;
      return rows(3);
    },
    now: () => 1_000,
  });

  await feed.ensureLoaded();
  expect(calls).toBe(1);
  expect(feed.activities.value).toHaveLength(3);
  expect(feed.initialLoading.value).toBe(false);

  await feed.ensureLoaded();
  expect(calls).toBe(1);
});

test("缓存过期后后台刷新期间保留旧行", async () => {
  let now = 0;
  let calls = 0;
  const pending = deferred<Activity[]>();
  const feed = createActivityFeed({
    fetchActivities: () => {
      calls += 1;
      return calls === 1 ? Promise.resolve(rows(2, "old")) : pending.promise;
    },
    now: () => now,
  });

  await feed.ensureLoaded();
  now += ACTIVITY_FEED_STALE_MS;
  const refreshing = feed.ensureLoaded();

  expect(feed.refreshing.value).toBe(true);
  expect(feed.initialLoading.value).toBe(false);
  expect(feed.activities.value.map((row) => row.id)).toEqual([
    "old-0",
    "old-1",
  ]);

  pending.resolve(rows(1, "new"));
  await refreshing;
  expect(feed.activities.value.map((row) => row.id)).toEqual(["new-0"]);
  expect(feed.refreshing.value).toBe(false);
});

test("并发进入共享同一个请求", async () => {
  let calls = 0;
  const pending = deferred<Activity[]>();
  const feed = createActivityFeed({
    fetchActivities: () => {
      calls += 1;
      return pending.promise;
    },
    now: () => 0,
  });

  const first = feed.ensureLoaded();
  const second = feed.ensureLoaded();
  expect(calls).toBe(1);

  pending.resolve(rows(1));
  await Promise.all([first, second]);
  expect(feed.activities.value).toHaveLength(1);
});

test("切换条数先截断现有行再请求新条数", async () => {
  const limits: number[] = [];
  let calls = 0;
  const pending = deferred<Activity[]>();
  const feed = createActivityFeed({
    fetchActivities: (limit) => {
      limits.push(limit);
      calls += 1;
      return calls === 1 ? Promise.resolve(rows(5)) : pending.promise;
    },
    now: () => 0,
  });

  await feed.ensureLoaded();
  const switching = feed.setLimit(2);

  expect(feed.limit.value).toBe(2);
  expect(feed.activities.value).toHaveLength(2);
  expect(limits).toEqual([100, 2]);
  expect(feed.refreshing.value).toBe(true);

  pending.resolve(rows(2, "next"));
  await switching;
  expect(feed.activities.value.map((row) => row.id)).toEqual([
    "next-0",
    "next-1",
  ]);
});

test("旧条数的响应不能覆盖新条数", async () => {
  const narrow = deferred<Activity[]>();
  const wide = deferred<Activity[]>();
  const queue = [narrow, wide];
  let index = 0;
  const feed = createActivityFeed({
    fetchActivities: () => queue[index++].promise,
    now: () => 0,
  });

  const narrowRequest = feed.setLimit(50);
  const wideRequest = feed.setLimit(200);
  expect(index).toBe(2);

  wide.resolve(rows(3, "wide"));
  await wideRequest;
  narrow.resolve(rows(1, "narrow"));
  await narrowRequest;

  expect(feed.limit.value).toBe(200);
  expect(feed.activities.value).toHaveLength(3);
});

test("清空后忽略在途响应并重置状态", async () => {
  const pending = deferred<Activity[]>();
  const feed = createActivityFeed({
    fetchActivities: () => pending.promise,
    now: () => 0,
  });

  const loading = feed.ensureLoaded();
  expect(feed.initialLoading.value).toBe(true);

  feed.clear();
  expect(feed.activities.value).toHaveLength(0);
  expect(feed.initialLoading.value).toBe(false);
  expect(feed.loadedAt.value).toBeNull();

  pending.resolve(rows(2));
  await loading;
  expect(feed.activities.value).toHaveLength(0);
});

test("刷新失败保留已有行并结束刷新状态", async () => {
  let now = 0;
  let calls = 0;
  const feed = createActivityFeed({
    fetchActivities: async () => {
      calls += 1;
      if (calls === 1) return rows(2, "old");
      throw new Error("offline");
    },
    now: () => now,
  });

  await feed.ensureLoaded();
  now += ACTIVITY_FEED_STALE_MS;
  await feed.ensureLoaded();

  expect(feed.activities.value.map((row) => row.id)).toEqual([
    "old-0",
    "old-1",
  ]);
  expect(feed.refreshing.value).toBe(false);
  expect(feed.loadedAt.value).toBe(0);
});
