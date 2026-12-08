<script setup lang="ts">
defineOptions({ name: "AgentWorkspaceContent" });

import { Icon, Loading, RadioGroup } from "@stellar/ui";
import type { AgentItem, AgentStatus } from "~/types/relay";
import {
  agentDefinition,
  type AgentSection,
  type AgentSectionOption,
} from "~/utils/agent/client";
import AgentIcon from "~/components/agents/AgentIcon.vue";
import AgentHookList from "~/components/agents/workspace/items/HookList.vue";
import AgentMcpList from "~/components/agents/workspace/items/McpList.vue";
import AgentPluginList from "~/components/agents/workspace/items/PluginList.vue";
import AgentRulesPreview from "~/components/agents/workspace/RulesPreview.vue";
import AgentSkillList from "~/components/agents/workspace/items/SkillList.vue";
import WorkspaceLayout from "~/components/shell/layout/WorkspaceLayout.vue";

const activeSection = defineModel<AgentSection>("activeSection", {
  required: true,
});
const props = defineProps<{
  rules: string;
  contentLoading: boolean;
  agentInstalled: boolean;
  statusLoaded: boolean;
  status: AgentStatus | null;
  itemPending: boolean;
  sectionItems: AgentItem[];
  sectionOptions: AgentSectionOption[];
}>();
const emit = defineEmits<{
  uninstall: [item: AgentItem];
}>();

const ready = computed(
  () => props.statusLoaded && !props.contentLoading && props.agentInstalled,
);
const statusLabel = computed(() => {
  if (!props.statusLoaded) return "检测中";
  if (!props.status?.installed) return "未检测到智能体";
  return props.status.version ?? "";
});

function updateActiveSection(value: string | number | boolean | null) {
  if (typeof value === "string") activeSection.value = value as AgentSection;
}
</script>

<template>
  <WorkspaceLayout :ready="ready">
    <template #status>
      <Loading
        v-if="!statusLoaded"
        visible
        text="正在检测智能体安装状态..."
      />
      <Loading
        v-else-if="contentLoading"
        visible
        text="正在读取智能体设置..."
      />
      <section v-else class="workspace-unavailable">
        <Icon icon="ph:download-simple" size="24" />
        <p>未检测到智能体</p>
        <p class="workspace-unavailable__hint">
          安装 {{ agentDefinition.label }} 后刷新。
        </p>
      </section>
    </template>
    <template #toolbar>
      <RadioGroup
        :model-value="activeSection"
        :options="sectionOptions"
        variant="button"
        @update:model-value="updateActiveSection"
      />
      <div class="agent-identity">
        <div class="agent-identity__text">
          <span class="agent-identity__name">{{ agentDefinition.label }}</span>
          <span v-if="statusLabel" class="agent-identity__status">
            {{ statusLabel }}
          </span>
        </div>
        <span class="agent-identity__icon">
          <AgentIcon :size="20" />
        </span>
      </div>
    </template>
    <AgentRulesPreview v-if="activeSection === 'rules'" :content="rules" />
    <AgentPluginList
      v-else-if="activeSection === 'plugin'"
      :items="sectionItems"
      :pending="itemPending"
      @uninstall="emit('uninstall', $event)"
    />
    <AgentMcpList
      v-else-if="activeSection === 'mcp'"
      :items="sectionItems"
      :pending="itemPending"
      @uninstall="emit('uninstall', $event)"
    />
    <AgentSkillList
      v-else-if="activeSection === 'skill'"
      :items="sectionItems"
      :pending="itemPending"
      @uninstall="emit('uninstall', $event)"
    />
    <AgentHookList
      v-else
      :items="sectionItems"
      :pending="itemPending"
      @uninstall="emit('uninstall', $event)"
    />
  </WorkspaceLayout>
</template>

<style scoped>
.workspace-unavailable {
  display: grid;
  justify-items: center;
  gap: var(--spacing-sm);
  color: var(--st-text-secondary);
}

.workspace-unavailable p {
  margin: 0;
}

.workspace-unavailable__hint {
  color: var(--st-text-muted);
  font-size: var(--text-sm);
}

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
}

.agent-identity__status {
  color: var(--st-text-muted);
  font-size: var(--text-xs);
  line-height: 1.2;
}
</style>
