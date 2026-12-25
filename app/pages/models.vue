<script setup lang="ts">
defineOptions({ name: "ModelsPage" });

import {
  Button,
  EmptyState,
  Icon,
  RadioGroup,
  SearchInput,
  Table,
  TagGroup,
} from "@stellar/ui";
import PanelSection from "~/components/shell/layout/PanelSection.vue";
import {
  loadModelCatalogRequest,
  useModelCatalog,
} from "~/stores/modelCatalog";
import type { ProviderCatalogResponse } from "~/types/relay";
import {
  catalogModelRows,
  filterCatalogModels,
  formatContextWindow,
  type CatalogModelKind,
  type CatalogModelRow,
} from "~/utils/model/catalog";
import { modelBrandIcon } from "~/utils/model/icons";
import { reasoningEffortLabel } from "~/utils/model/reasoning";

type ModelTableRow = CatalogModelRow & Record<string, unknown>;
type ModelColumn = {
  key: string;
  title: string;
  width?: number;
  minWidth?: number;
  ellipsis?: boolean;
  align?: "left" | "center" | "right";
};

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
const tableRows = computed<ModelTableRow[]>(
  () => activeRows.value as ModelTableRow[],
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
const emptyState = computed(() => {
  if (failed.value) {
    return {
      icon: "ph:warning-circle",
      title: "无法加载模型目录",
      description: "管理服务没有返回模型目录，请检查连接后重试",
    };
  }
  if (query.value.trim()) {
    return {
      icon: "ph:magnifying-glass",
      title: "没有匹配的模型",
      description: "换个关键词或模型类型再试",
    };
  }
  return {
    icon: "ph:tray",
    title: "当前分类暂无模型",
    description: "服务端模型目录尚未配置这一类型的模型",
  };
});
const languageColumns: ModelColumn[] = [
  { key: "model", title: "模型", width: 184 },
  {
    key: "context",
    title: "上下文",
    width: 100,
    align: "right",
  },
  { key: "reasoning", title: "推理档位", width: 190, ellipsis: true },
  { key: "input-modalities", title: "输入模态", width: 96 },
  { key: "description", title: "描述", minWidth: 220, ellipsis: true },
];
const imageColumns: ModelColumn[] = [
  { key: "model", title: "模型", width: 184 },
  { key: "input-modalities", title: "输入模态", width: 96 },
  { key: "output-modalities", title: "输出模态", width: 116, ellipsis: true },
  { key: "description", title: "描述", minWidth: 240, ellipsis: true },
];

function updateFilter(value: string | number | boolean | null) {
  if (value === "language" || value === "image") {
    filter.value = value;
  }
}

function contextWindowTitle(value: number | null) {
  return value === null ? undefined : `${value.toLocaleString()} tokens`;
}

const modalityLabels: Record<string, string> = {
  text: "文本",
  image: "图像",
  audio: "音频",
  video: "视频",
  file: "文件",
};

const modalityIcons: Record<string, string> = {
  text: "ph:text-aa",
  image: "ph:image",
  audio: "ph:speaker-high",
  video: "ph:video",
  file: "ph:file",
};

function modalityLabel(value: string) {
  return modalityLabels[value] ?? value;
}

function modalityIcon(value: string) {
  return modalityIcons[value] ?? "ph:question";
}

function modalitiesTitle(values: string[]) {
  return values.length ? values.map(modalityLabel).join("、") : undefined;
}

function reasoningTags(values: string[]) {
  return values.map(reasoningEffortLabel);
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
        <Table
          v-if="filter === 'language'"
          class="models-table"
          :columns="languageColumns"
          :data="tableRows"
          :loading="pending"
          fixed-header
          layout="fixed"
          row-key="key"
        >
          <template #empty>
            <EmptyState
              size="small"
              :icon="emptyState.icon"
              :title="emptyState.title"
              :description="emptyState.description"
            />
          </template>
          <template #cell-model="{ row }">
            <div class="models-name">
              <span class="models-name__icon" aria-hidden="true">
                <img
                  v-if="modelBrandIcon(row)"
                  :src="modelBrandIcon(row) ?? undefined"
                  alt=""
                  class="models-name__brand"
                />
                <Icon v-else icon="ph:cube" size="18" />
              </span>
              <div class="models-name__text">
                <span :title="row.displayName">{{ row.displayName }}</span>
                <small :title="row.id">{{ row.id }}</small>
              </div>
            </div>
          </template>
          <template #cell-context="{ row }">
            <span :title="contextWindowTitle(row.contextWindow)">
              {{ formatContextWindow(row.contextWindow) }}
            </span>
          </template>
          <template #cell-reasoning="{ row }">
            <TagGroup
              v-if="row.reasoningEfforts.length"
              :items="reasoningTags(row.reasoningEfforts)"
              size="small"
            />
            <span v-else class="models-muted">—</span>
          </template>
          <template #cell-input-modalities="{ row }">
            <div
              class="models-modalities"
              :title="modalitiesTitle(row.inputModalities)"
            >
              <Icon
                v-for="modality in row.inputModalities"
                :key="modality"
                :icon="modalityIcon(modality)"
                :aria-label="modalityLabel(modality)"
                role="img"
                size="18"
              />
              <span v-if="!row.inputModalities.length" class="models-muted">
                —
              </span>
            </div>
          </template>
          <template #cell-description="{ row }">
            <span
              class="models-description"
              :title="row.description ?? undefined"
            >
              {{ row.description || "—" }}
            </span>
          </template>
        </Table>
        <Table
          v-else
          class="models-table"
          :columns="imageColumns"
          :data="tableRows"
          :loading="pending"
          fixed-header
          layout="fixed"
          row-key="key"
        >
          <template #empty>
            <EmptyState
              size="small"
              :icon="emptyState.icon"
              :title="emptyState.title"
              :description="emptyState.description"
            />
          </template>
          <template #cell-model="{ row }">
            <div class="models-name">
              <span class="models-name__icon" aria-hidden="true">
                <img
                  v-if="modelBrandIcon(row)"
                  :src="modelBrandIcon(row) ?? undefined"
                  alt=""
                  class="models-name__brand"
                />
                <Icon v-else icon="ph:cube" size="18" />
              </span>
              <div class="models-name__text">
                <span :title="row.displayName">{{ row.displayName }}</span>
                <small :title="row.id">{{ row.id }}</small>
              </div>
            </div>
          </template>
          <template #cell-input-modalities="{ row }">
            <div
              class="models-modalities"
              :title="modalitiesTitle(row.inputModalities)"
            >
              <Icon
                v-for="modality in row.inputModalities"
                :key="modality"
                :icon="modalityIcon(modality)"
                :aria-label="modalityLabel(modality)"
                role="img"
                size="18"
              />
              <span v-if="!row.inputModalities.length" class="models-muted">
                —
              </span>
            </div>
          </template>
          <template #cell-output-modalities="{ row }">
            <span :title="modalitiesTitle(row.outputModalities)">
              {{
                row.outputModalities.length
                  ? row.outputModalities.map(modalityLabel).join("、")
                  : "—"
              }}
            </span>
          </template>
          <template #cell-description="{ row }">
            <span
              class="models-description"
              :title="row.description ?? undefined"
            >
              {{ row.description || "—" }}
            </span>
          </template>
        </Table>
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

.models-table {
  flex: 1;
  min-height: 0;
}

.models-table :deep(.relative) {
  overflow-x: auto;
}

.models-table :deep(.inline-block) {
  display: block;
  width: 100%;
  max-width: 100%;
}

.models-name {
  display: flex;
  align-items: center;
  min-width: 0;
  gap: var(--spacing-sm);
}

.models-name__icon {
  display: inline-flex;
  width: 20px;
  height: 20px;
  flex: 0 0 20px;
  align-items: center;
  justify-content: center;
  color: var(--st-text-secondary);
}

.models-name__brand {
  width: 20px;
  height: 20px;
  object-fit: contain;
  filter: var(--pr-monochrome-icon-filter);
}

.models-name__text {
  display: flex;
  min-width: 0;
  flex-direction: column;
  line-height: 1.35;
}

.models-name__text span,
.models-name__text small {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.models-name__text small {
  color: var(--st-text-secondary);
  font-family: var(--font-family-mono);
  font-size: 12px;
}

.models-modalities {
  display: inline-flex;
  align-items: center;
  gap: var(--spacing-xs);
  color: var(--st-text-secondary);
}

.models-description {
  display: block;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.models-muted {
  color: var(--st-text-muted);
}
</style>
