<script setup lang="ts">
import { Button } from "@stellar/ui";
import RequestTable from "~/components/activity/Table.vue";
import PanelSection from "~/components/shell/layout/PanelSection.vue";
import { modelCatalogLabel } from "~/stores/modelCatalog";

const feed = useActivityFeed();
const { activities, limit, initialLoading, refreshing } = feed;
// 导航先画工具栏和骨架，行放到下一帧再挂载，避免切页高亮被行渲染阻塞。
const rowsReady = ref(false);
let rowsFrame = 0;
const activityRows = computed(() =>
  activities.value.map((activity) => ({
    ...activity,
    model_requested_display_name:
      activity.model_requested_display_name?.trim() ||
      modelCatalogLabel(activity.model_requested) ||
      activity.model_requested,
    model_upstream_display_name:
      activity.model_upstream_display_name?.trim() ||
      modelCatalogLabel(activity.model_upstream) ||
      activity.model_upstream,
  })),
);
const tableRows = computed(() => (rowsReady.value ? activityRows.value : []));
const tablePending = computed(() => initialLoading.value || !rowsReady.value);

onMounted(() => {
  void feed.ensureLoaded();
  rowsFrame = requestAnimationFrame(() => {
    rowsFrame = requestAnimationFrame(() => {
      rowsReady.value = true;
    });
  });
});

onBeforeUnmount(() => {
  cancelAnimationFrame(rowsFrame);
});
</script>

<template>
  <main class="page-dashboard">
    <PanelSection title="活动">
      <template #header-actions>
        <Button
          semantic="primary"
          variant="solid"
          icon="ph:arrows-clockwise"
          :disabled="initialLoading || refreshing"
          @click="feed.refresh()"
        >
          {{ initialLoading || refreshing ? "刷新中..." : "刷新" }}
        </Button>
      </template>
      <RequestTable
        :limit="limit"
        :pending="tablePending"
        :requests="tableRows"
        @update:limit="feed.setLimit"
        @reload="feed.refresh"
      />
    </PanelSection>
  </main>
</template>

<style scoped>
.page-dashboard {
  display: flex;
  height: 100%;
  min-height: 0;
  flex-direction: column;
  padding: var(--pr-dashboard-padding);
}
</style>
