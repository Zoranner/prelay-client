<script setup lang="ts">
defineOptions({ name: "AgentWorkspaceContent" });

import { Button, Popover, RadioGroup } from "@stellar/ui";
import type { AgentInstallStatus, AgentItem, AgentStatus } from "~/types/relay";
import { agentInstallDisplay } from "~/utils/agent/installDisplay";
import {
  type AgentSection,
  type AgentSectionOption,
} from "~/utils/agent/client";
import AgentIcon from "~/components/agents/AgentIcon.vue";
import AgentIdentity from "~/components/agents/AgentIdentity.vue";
import AgentInstallIcon from "~/components/agents/AgentInstallIcon.vue";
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
  status: AgentStatus | null;
  installStatus: AgentInstallStatus | null;
  itemPending: boolean;
  sectionItems: AgentItem[];
  sectionOptions: AgentSectionOption[];
}>();
const emit = defineEmits<{
  uninstall: [item: AgentItem];
}>();

const installDisplay = computed(() =>
  agentInstallDisplay(props.status, props.installStatus),
);

function updateActiveSection(value: string | number | boolean | null) {
  if (typeof value === "string") activeSection.value = value as AgentSection;
}
</script>

<template>
  <WorkspaceLayout>
    <template #toolbar>
      <RadioGroup
        :model-value="activeSection"
        :options="sectionOptions"
        variant="button"
        @update:model-value="updateActiveSection"
      />
      <div class="agent-installations">
        <Popover trigger="hover" position="bottom" align="right">
          <Button
            class="agent-installations__trigger"
            variant="text"
            :aria-label="installDisplay.triggerLabel"
          >
            <span class="agent-installations__icons" aria-hidden="true">
              <span
                class="agent-installations__icon agent-installations__icon--primary"
              >
                <AgentInstallIcon
                  :definition="installDisplay.chatgpt.identity"
                  :mode="installDisplay.chatgpt.mode"
                  :progress="installDisplay.chatgpt.progress"
                />
              </span>
              <span
                v-if="installDisplay.codexCli"
                class="agent-installations__icon"
              >
                <AgentIcon
                  :definition="installDisplay.codexCli.identity"
                  :size="16"
                />
              </span>
            </span>
          </Button>
          <template #content>
            <div
              class="agent-installations__list"
              :class="{
                'agent-installations__list--wide': installDisplay.wide,
              }"
            >
              <AgentIdentity
                :identity="installDisplay.chatgpt.identity"
                :status-text="installDisplay.chatgpt.status"
                :tone="installDisplay.chatgpt.tone"
              />
              <AgentIdentity
                v-if="installDisplay.codexCli"
                :identity="installDisplay.codexCli.identity"
                :status-text="installDisplay.codexCli.status"
                :tone="installDisplay.codexCli.tone"
              />
            </div>
          </template>
        </Popover>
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
.agent-installations {
  display: flex;
  flex: 0 0 auto;
  align-items: center;
}

.agent-installations__trigger {
  width: 40px;
  height: 28px;
  padding: 0 4px;
  border-radius: var(--radius-md);
}

.agent-installations__trigger:hover,
.agent-installations__trigger:active {
  background: transparent;
}

.agent-installations__trigger:hover .agent-installations__icons,
.agent-installations__trigger:active .agent-installations__icons {
  opacity: 0.78;
}

.agent-installations__trigger:focus-visible {
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--st-primary) 30%, transparent);
}

.agent-installations__icons {
  display: inline-flex;
  align-items: center;
  isolation: isolate;
  transition: opacity 120ms ease;
}

.agent-installations__icon {
  display: grid;
  position: relative;
  width: 20px;
  height: 20px;
  flex: 0 0 auto;
  place-items: center;
}

.agent-installations__icon--primary {
  z-index: 2;
  filter: drop-shadow(0 0 0.75px var(--st-bg-base));
}

.agent-installations__icon + .agent-installations__icon {
  margin-left: -8px;
}

.agent-installations__list {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: var(--spacing-md);
}

.agent-installations__list--wide {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

/* @stellar/ui Popover 默认最小宽度为 200px，按原型固定单列与双列宽度。 */
:global(body > div.fixed:has(.agent-installations__list)) {
  min-width: 0;
  width: 148px;
}

:global(body > div.fixed:has(.agent-installations__list--wide)) {
  width: 280px;
}

@media (prefers-reduced-motion: reduce) {
  .agent-installations__icons {
    transition: none;
  }
}
</style>
