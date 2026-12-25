<script setup lang="ts">
defineOptions({ name: "ModelModalityIcons" });

import { Icon } from "@stellar/ui";
import {
  modalitiesTitle,
  modalityIcon,
  modalityLabel,
} from "~/utils/model/display";

defineProps<{
  values: string[];
}>();
</script>

<template>
  <div class="models-modalities" :title="modalitiesTitle(values)">
    <Icon
      v-for="modality in values"
      :key="modality"
      :icon="modalityIcon(modality)"
      :aria-label="modalityLabel(modality)"
      role="img"
      size="18"
    />
    <span v-if="!values.length" class="models-muted">—</span>
  </div>
</template>

<style scoped>
.models-modalities {
  display: inline-flex;
  align-items: center;
  gap: var(--spacing-xs);
  color: var(--st-text-secondary);
}

.models-muted {
  color: var(--st-text-muted);
}
</style>
