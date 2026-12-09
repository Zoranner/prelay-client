<script setup lang="ts">
defineOptions({ name: "AgentIcon" });

import {
  agentDefinition,
  type AgentDefinition,
} from "~/utils/agent/client";

const props = withDefaults(
  defineProps<{
    definition?: AgentDefinition;
    muted?: boolean;
    size?: number;
  }>(),
  {
    definition: () => agentDefinition,
    muted: false,
    size: 28,
  },
);
</script>

<template>
  <img
    :src="props.definition.icon"
    :alt="props.definition.label"
    class="agent-icon"
    :class="{
      'agent-icon--muted': props.muted,
    }"
    :style="{ width: `${props.size}px`, height: `${props.size}px` }"
  />
</template>

<style scoped>
.agent-icon {
  display: block;
  object-fit: contain;
  filter: var(--pr-monochrome-icon-filter);
}

.agent-icon--muted {
  filter: var(--pr-monochrome-icon-filter) grayscale(1);
  opacity: 0.45;
}
</style>
