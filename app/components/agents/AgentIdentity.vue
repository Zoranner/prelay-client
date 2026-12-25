<script setup lang="ts">
defineOptions({ name: "AgentIdentity" });

import type { AgentIdentity as AgentIdentityModel } from "~/utils/agent/client";
import AgentIcon from "~/components/agents/AgentIcon.vue";

defineProps<{
  identity: AgentIdentityModel;
}>();
</script>

<template>
  <div class="agent-identity">
    <div class="agent-identity__text">
      <span class="agent-identity__name">{{ identity.label }}</span>
      <span v-if="identity.version" class="agent-identity__status">
        {{ identity.version }}
      </span>
    </div>
    <span class="agent-identity__icon">
      <AgentIcon :definition="identity" :size="20" />
    </span>
  </div>
</template>

<style scoped>
.agent-identity {
  display: flex;
  flex: 0 0 auto;
  align-items: center;
  gap: var(--spacing-sm);
}

.agent-identity__text {
  display: grid;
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
  color: var(--st-text-primary);
  font-size: var(--text-sm);
  font-weight: 600;
  line-height: 1.3;
  white-space: nowrap;
}

.agent-identity__status {
  color: var(--st-text-muted);
  font-size: var(--text-xs);
  line-height: 1.2;
  white-space: nowrap;
}
</style>
