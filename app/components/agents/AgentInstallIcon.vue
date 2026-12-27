<script setup lang="ts">
defineOptions({ name: "AgentInstallIcon" });

import type { AgentIdentity } from "~/utils/agent/client";
import type { AgentInstallIconMode } from "~/utils/agent/installDisplay";
import AgentIcon from "~/components/agents/AgentIcon.vue";

const props = withDefaults(
  defineProps<{
    definition: AgentIdentity;
    mode: AgentInstallIconMode;
    progress?: number;
  }>(),
  {
    progress: 100,
  },
);
const progressValue = computed(() =>
  Math.min(100, Math.max(0, props.progress)),
);
</script>

<template>
  <span
    class="agent-install-icon"
    :class="`agent-install-icon--${props.mode}`"
    :style="{ '--agent-install-progress': `${progressValue}%` }"
  >
    <span
      class="agent-install-icon__layer agent-install-icon__base"
      aria-hidden="true"
    >
      <AgentIcon :definition="props.definition" :size="16" />
    </span>
    <span
      v-if="props.mode !== 'missing'"
      class="agent-install-icon__layer agent-install-icon__lit"
      aria-hidden="true"
    >
      <AgentIcon :definition="props.definition" :size="16" />
    </span>
  </span>
</template>

<style scoped>
.agent-install-icon {
  position: relative;
  display: grid;
  width: 20px;
  height: 20px;
  flex: 0 0 auto;
  place-items: center;
  isolation: isolate;
}

.agent-install-icon__layer {
  display: grid;
  position: absolute;
  inset: 2px;
  place-items: center;
  transition: opacity 120ms ease;
}

.agent-install-icon__base {
  opacity: 0.45;
}

.agent-install-icon--downloading .agent-install-icon__base,
.agent-install-icon--installing .agent-install-icon__base {
  opacity: 0.3;
}

.agent-install-icon--installed .agent-install-icon__base {
  opacity: 0;
}

.agent-install-icon__lit {
  clip-path: inset(calc(100% - var(--agent-install-progress)) 0 0 0);
  transition:
    opacity 120ms ease,
    clip-path 160ms ease;
}

.agent-install-icon--installing .agent-install-icon__lit {
  clip-path: none;
  animation: agent-install-breathe 1.35s ease-in-out infinite;
}

@keyframes agent-install-breathe {
  0%,
  100% {
    opacity: 0.22;
  }

  50% {
    opacity: 1;
  }
}

@media (prefers-reduced-motion: reduce) {
  .agent-install-icon__layer,
  .agent-install-icon__lit {
    transition: none;
  }

  .agent-install-icon--installing .agent-install-icon__lit {
    animation: none;
    opacity: 0.72;
  }
}
</style>
