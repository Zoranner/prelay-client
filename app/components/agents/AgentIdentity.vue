<script setup lang="ts">
defineOptions({ name: "AgentIdentity" });

import type { AgentIdentity as AgentIdentityModel } from "~/utils/agent/client";
import type { AgentInstallTone } from "~/utils/agent/installDisplay";
import AgentIcon from "~/components/agents/AgentIcon.vue";

const props = withDefaults(
  defineProps<{
    identity: AgentIdentityModel;
    statusText?: string | null;
    tone?: AgentInstallTone;
  }>(),
  {
    statusText: null,
    tone: "default",
  },
);
const displayStatus = computed(
  () => props.statusText ?? props.identity.version,
);
</script>

<template>
  <div class="agent-identity">
    <div class="agent-identity__text">
      <span class="agent-identity__name">{{ identity.label }}</span>
      <span
        v-if="displayStatus"
        class="agent-identity__status"
        :data-tone="props.tone === 'default' ? undefined : props.tone"
      >
        {{ displayStatus }}
      </span>
    </div>
    <span class="agent-identity__icon" aria-hidden="true">
      <AgentIcon :definition="identity" :size="20" />
    </span>
  </div>
</template>

<style scoped>
.agent-identity {
  display: grid;
  width: 100%;
  min-width: 0;
  grid-template-columns: minmax(0, 1fr) 32px;
  align-items: center;
  gap: var(--spacing-sm);
}

.agent-identity__text {
  display: grid;
  width: 100%;
  min-width: 0;
  grid-template-columns: minmax(0, 1fr);
  justify-items: end;
  gap: 2px;
}

.agent-identity__icon {
  display: grid;
  width: 32px;
  height: 32px;
  flex: 0 0 auto;
  place-items: center;
  border: 1px solid var(--st-border-divider);
  border-radius: var(--radius-md);
  background: var(--st-bg-elevated);
}

.agent-identity__name {
  min-width: 0;
  max-width: 100%;
  overflow: hidden;
  color: var(--st-text-primary);
  font-size: var(--text-sm);
  font-weight: 600;
  line-height: 1.3;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.agent-identity__status {
  min-width: 0;
  max-width: 100%;
  overflow: hidden;
  color: var(--st-text-muted);
  font-size: var(--text-xs);
  font-variant-numeric: tabular-nums;
  line-height: 1.2;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.agent-identity__status[data-tone="warning"] {
  color: var(--st-warning);
}

.agent-identity__status[data-tone="danger"] {
  color: var(--st-danger);
}
</style>
