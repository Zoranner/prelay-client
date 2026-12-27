<script setup lang="ts">
import { Button } from "@stellar/ui";
import AgentWorkspaceContent from "~/components/agents/workspace/Content.vue";
import AgentSettingsDrawer from "~/components/agents/settings/Drawer.vue";
import PanelSection from "~/components/shell/layout/PanelSection.vue";

const workspace = useAgentWorkspace();
const {
  status: agentStatus,
  statusLoaded,
  statusLoading,
  refreshAgentStatus,
  refreshAgent,
  reloadSettings,
  settings: cachedAgentSettings,
} = workspace;
const selection = useAgentPageSelection(workspace);
const { activeSection, availableSectionOptions, sectionItems } = selection;
const pageData = useAgentPageData();
const {
  bootstrap,
  endpoints,
  load: loadAgentPage,
  pending: pagePending,
} = pageData;
const { pending: agentsPending, invokeLocalCommand } = useLocalCommand();
const pending = computed(() => agentsPending.value || pagePending.value);
const agentInstall = useAgentInstall();
const { status: agentInstallStatus } = agentInstall;
const agentInstalled = computed(
  () => statusLoaded.value && Boolean(agentStatus.value?.installed),
);

const agentSettings = useAgentSettings({
  bootstrap,
  endpoints,
  reloadSettings,
  save: (request) => invokeLocalCommand("agent_settings_save", request),
  settings: cachedAgentSettings,
});
const {
  close: closeSettings,
  configuration: agentConfiguration,
  dirty: settingsDirty,
  discard: discardSettingsDraft,
  draft: settingsDraft,
  endpointOptions,
  modelOptions,
  open: openSettings,
  save: saveAgentSettings,
  showSettings,
} = agentSettings;
const activeRules = computed(() => agentConfiguration.rules);
const itemActions = useAgentItemActions({
  refreshAgent,
  remove: (request) => invokeLocalCommand("agents_remove", request),
});

const workspaceExit = useWorkspaceExitGuard();
type ExitRegistration = ReturnType<typeof workspaceExit.register>;
let settingsExitRegistration: ExitRegistration | undefined;

function requestCloseSettings() {
  if (settingsExitRegistration) {
    void settingsExitRegistration.requestExit();
    return;
  }
  closeSettings();
}

function updateSettingsVisibility(visible: boolean) {
  if (visible) showSettings.value = true;
  else requestCloseSettings();
}

async function saveSettings() {
  try {
    await saveAgentSettings();
  } catch {
    // The local command composable exposes the stable error to this view.
  }
}

async function refreshAgentClients() {
  const status = await refreshAgentStatus();
  if (status?.installed) await refreshAgent();
}

onMounted(() => {
  void loadAgentPage();
  void agentInstall.start();
});

watch(
  [statusLoaded, agentInstalled],
  ([loaded, installed]) => {
    if (loaded && installed) void refreshAgent();
  },
  { immediate: true },
);

watch(showSettings, (visible) => {
  if (!visible) {
    settingsExitRegistration?.unregister();
    settingsExitRegistration = undefined;
    return;
  }
  settingsExitRegistration = workspaceExit.register({
    close: discardSettingsDraft,
    hasDraft: () => settingsDirty.value,
    isBusy: () => pending.value,
  });
});

onBeforeUnmount(() => {
  settingsExitRegistration?.unregister();
  agentInstall.stop();
});
</script>

<template>
  <main class="page-dashboard">
    <PanelSection title="智能体">
      <template #header-actions>
        <Button
          :disabled="statusLoading"
          aria-label="刷新"
          title="刷新"
          @click="refreshAgentClients"
        >
          {{ statusLoading ? "刷新中..." : "刷新" }}
        </Button>
        <Button
          semantic="primary"
          variant="solid"
          icon="ph:sliders-horizontal"
          :disabled="!agentInstalled"
          aria-label="配置"
          title="配置"
          @click="openSettings(agentInstalled)"
        >
          配置
        </Button>
      </template>
      <div class="agent-content">
        <AgentWorkspaceContent
          v-model:active-section="activeSection"
          :rules="activeRules"
          :status="agentStatus"
          :item-pending="pending"
          :section-items="sectionItems"
          :section-options="availableSectionOptions"
          :install-status="agentInstallStatus"
          @uninstall="itemActions.uninstall"
        />
      </div>
    </PanelSection>
  </main>
  <AgentSettingsDrawer
    :visible="showSettings"
    v-model:draft="settingsDraft"
    :blocked="pending || settingsDirty"
    :endpoint-options="endpointOptions"
    :model-options="modelOptions"
    :pending="pending"
    @close="requestCloseSettings"
    @save="saveSettings"
    @update:visible="updateSettingsVisibility"
  />
</template>

<style scoped src="./agents.css"></style>
