<script setup lang="ts">
defineOptions({ name: "ModelCatalogTable" });

import { EmptyState, Table, TagGroup } from "@stellar/ui";
import ModelModalityIcons from "~/components/models/ModalityIcons.vue";
import {
  contextWindowTitle,
  modelColumns,
  reasoningTags,
  type ModelEmptyState,
} from "~/utils/model/display";
import { formatContextWindow } from "~/utils/model/catalog";
import { modelBrandIcon } from "~/utils/model/icons";
import type { CatalogModelKind, CatalogModelRow } from "~/utils/model/catalog";

type ModelTableRow = CatalogModelRow & Record<string, unknown>;

const props = defineProps<{
  kind: CatalogModelKind;
  rows: CatalogModelRow[];
  loading: boolean;
  emptyState: ModelEmptyState;
}>();
const tableRows = computed(() => props.rows as ModelTableRow[]);
const columns = computed(() => modelColumns(props.kind));
</script>

<template>
  <Table
    class="models-table"
    :columns="columns"
    :data="tableRows"
    :loading="loading"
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
    <template v-if="kind === 'language'" #cell-context="{ row }">
      <span :title="contextWindowTitle(row.contextWindow)">
        {{ formatContextWindow(row.contextWindow) }}
      </span>
    </template>
    <template v-if="kind === 'language'" #cell-reasoning="{ row }">
      <TagGroup
        v-if="row.reasoningEfforts.length"
        :items="reasoningTags(row.reasoningEfforts)"
        size="small"
      />
      <span v-else class="models-muted">—</span>
    </template>
    <template #cell-input-modalities="{ row }">
      <ModelModalityIcons :values="row.inputModalities" />
    </template>
    <template v-if="kind === 'image'" #cell-output-modalities="{ row }">
      <ModelModalityIcons :values="row.outputModalities" />
    </template>
    <template #cell-description="{ row }">
      <span class="models-description" :title="row.description ?? undefined">
        {{ row.description || "—" }}
      </span>
    </template>
  </Table>
</template>

<style scoped src="./CatalogTable.css"></style>
