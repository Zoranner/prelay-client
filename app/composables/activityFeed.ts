import type { Activity } from "~/types/relay";
import { createActivityFeed, type ActivityFeed } from "~/utils/activityFeed";

let feed: ActivityFeed | null = null;

export function useActivityFeed(): ActivityFeed {
  if (!feed) {
    const { invokeCommand } = useRelayCommand();
    feed = createActivityFeed({
      fetchActivities: (limit) =>
        invokeCommand<Activity[]>("stats_activities", { limit }),
    });
  }
  return feed;
}

export function clearActivityFeed() {
  feed?.clear();
}
