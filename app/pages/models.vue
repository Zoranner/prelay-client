<script setup lang="ts">
defineOptions({ name: "ModelsPage" });

import { Button, RadioGroup, SearchInput } from "@stellar/ui";
import ModelCatalogTable from "~/components/models/CatalogTable.vue";
import PanelSection from "~/components/shell/layout/PanelSection.vue";
import {
  loadModelCatalogRequest,
  useModelCatalog,
} from "~/stores/modelCatalog";
import type { ProviderCatalogResponse } from "~/types/relay";
import {
  catalogModelRows,
  filterCatalogModels,
  type CatalogModelKind,
} from "~/utils/model/catalog";
import { modelEmptyState } from "~/utils/model/display";

const { catalog, status } = useModelCatalog();
const { invokeCommand } = useRelayCommand();
const filter = ref<CatalogModelKind>("language");
const query = ref("");
const refreshing = ref(false);

const languageRows = computed(() =>
  catalogModelRows(catalog.value, "language"),
);
const imageRows = computed(() => catalogModelRows(catalog.value, "image"));
const activeRows = computed(() =>
  filterCatalogModels(
    filter.value === "language" ? languageRows.value : imageRows.value,
    query.value,
  ),
);
const pending = computed(
  () => status.value === "idle" || status.value === "loading",
);
const failed = computed(() => status.value === "error");
const filterOptions = computed(() => [
  {
    value: "language",
    icon: "ph:chat-circle-text",
    label: `语言 ${languageRows.value.length}`,
  },
  {
    value: "image",
    icon: "ph:image",
    label: `图像 ${imageRows.value.length}`,
  },
]);
const emptyState = computed(() => modelEmptyState(failed.value, query.value));

function updateFilter(value: string | number | boolean | null) {
  if (value === "language" || value === "image") {
    filter.value = value;
  }
}

async function refreshModels() {
  if (refreshing.value) return;
  refreshing.value = true;
  try {
    await loadModelCatalogRequest(
      () => invokeCommand<ProviderCatalogResponse>("catalog_models_get"),
      () => true,
    );
  } finally {
    refreshing.value = false;
  }
}
</script>

<template>
  <main class="page-models">
    <PanelSection title="模型">
      <template #header-actions>
        <Button
          semantic="primary"
          variant="solid"
          icon="ph:arrows-clockwise"
          :disabled="refreshing || pending"
          @click="refreshModels"
        >
          {{ refreshing ? "刷新中..." : "刷新" }}
        </Button>
      </template>
      <div class="models-page">
        <div class="models-toolbar">
          <RadioGroup
            :model-value="filter"
            :options="filterOptions"
            variant="button"
            @update:model-value="updateFilter"
          />
          <SearchInput
            :model-value="query"
            class="models-search"
            placeholder="搜索模型名称、ID 或描述"
            clearable
            @update:model-value="query = $event"
          />
        </div>
        <ModelCatalogTable
          :kind="filter"
          :rows="activeRows"
          :loading="pending"
          :empty-state="emptyState"
        />
      </div>
    </PanelSection>
  </main>
</template>

<style scoped>
.page-models {
  display: flex;
  height: 100%;
  min-height: 0;
  flex-direction: column;
  padding: var(--pr-dashboard-padding);
}

.models-page {
  display: flex;
  flex: 1;
  min-height: 0;
  flex-direction: column;
  gap: var(--spacing-md);
}

.models-toolbar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: var(--spacing-md);
}

.models-search {
  margin-left: auto;
  width: min(320px, 100%);
}
</style>
