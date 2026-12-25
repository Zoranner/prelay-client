<script setup lang="ts">
defineOptions({ name: "AgentWorkspaceContent" });

import { Button, EmptyState, Loading, Popover, RadioGroup } from "@stellar/ui";
import type { AgentItem, AgentStatus } from "~/types/relay";
import {
  agentIdentitiesFor,
  type AgentSection,
  type AgentSectionOption,
} from "~/utils/agent/client";
import AgentIcon from "~/components/agents/AgentIcon.vue";
import AgentIdentity from "~/components/agents/AgentIdentity.vue";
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
const identities = computed(() => agentIdentitiesFor(props.status));
const singleIdentity = computed(() =>
  identities.value.length === 1 ? (identities.value[0] ?? null) : null,
);
const installationLabel = computed(
  () =>
    `已安装：${identities.value
      .map((identity) =>
        identity.version
          ? `${identity.label} ${identity.version}`
          : identity.label,
      )
      .join("、")}`,
);

function updateActiveSection(value: string | number | boolean | null) {
  if (typeof value === "string") activeSection.value = value as AgentSection;
}
</script>

<template>
  <WorkspaceLayout :ready="ready">
    <template #status>
      <Loading v-if="!statusLoaded" visible text="正在检测智能体安装状态..." />
      <Loading
        v-else-if="contentLoading"
        visible
        text="正在读取智能体设置..."
      />
      <EmptyState
        v-else
        size="small"
        icon="ph:tray"
        title="未安装智能体"
        description="当前本机没有已安装的智能体"
      />
    </template>
    <template #toolbar>
      <RadioGroup
        :model-value="activeSection"
        :options="sectionOptions"
        variant="button"
        @update:model-value="updateActiveSection"
      />
      <div v-if="identities.length > 1" class="agent-installations">
        <Popover trigger="hover" position="bottom" align="right">
          <Button
            class="agent-installations__trigger"
            variant="text"
            :aria-label="installationLabel"
          >
            <span class="agent-installations__icons" aria-hidden="true">
              <span
                v-for="identity in identities"
                :key="identity.form"
                class="agent-installations__icon"
              >
                <AgentIcon :definition="identity" :size="16" />
              </span>
            </span>
          </Button>
          <template #content>
            <div class="agent-installations__list">
              <AgentIdentity
                v-for="identity in identities"
                :key="identity.form"
                :identity="identity"
              />
            </div>
          </template>
        </Popover>
      </div>
      <AgentIdentity v-else-if="singleIdentity" :identity="singleIdentity" />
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
.agent-installations {
  display: flex;
  flex: 0 0 auto;
  align-items: center;
}

.agent-installations__trigger {
  padding-inline: var(--spacing-xs);
}

.agent-installations__trigger:hover,
.agent-installations__trigger:active {
  background: transparent;
}

.agent-installations__trigger:hover .agent-installations__icons,
.agent-installations__trigger:active .agent-installations__icons {
  opacity: 0.78;
}

.agent-installations__icons {
  display: inline-flex;
  align-items: center;
  transition: opacity 120ms ease;
}

.agent-installations__icon {
  display: grid;
  width: 20px;
  height: 20px;
  place-items: center;
}

.agent-installations__icon + .agent-installations__icon {
  margin-left: -8px;
}

.agent-installations__list {
  display: flex;
  gap: var(--spacing-md);
}
</style>
