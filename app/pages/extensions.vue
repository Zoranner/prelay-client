<script setup lang="ts">
defineOptions({ name: "ExtensionsPage" });

import { Button, RadioGroup, useConfirm, useNotification } from "@stellar/ui";
import type {
  AgentClient,
  ExtensionCatalogKind,
  ExtensionPolicyPending,
} from "~/types/relay";
import ExtensionCatalogTable from "~/components/extensions/CatalogTable.vue";
import ExtensionDetailDrawer from "~/components/extensions/DetailDrawer.vue";
import ExtensionInstallDrawer from "~/components/extensions/install/Drawer.vue";
import ExtensionPolicyReview from "~/components/extensions/PolicyReview.vue";
import PanelSection from "~/components/shell/layout/PanelSection.vue";
import { useRelayStore } from "~/stores/relay";
import { sortAgentClients } from "~/utils/agent/client";
import { errorText, toRelayError } from "~/utils/errors";

const { bootstrap } = useRelayStore();
const agentWorkspace = useAgentWorkspace();
const extensionLibrary = useExtensionLibrary({
  relayUrl: computed(() => bootstrap.value?.relay_url ?? null),
});
const {
  activeSection: extensionSection,
  loading: extensionLoading,
  openDetails: openExtensionDetails,
  openInstall: openExtensionInstall,
  packages: extensionPackages,
  refresh: refreshExtensions,
  selected: selectedExtension,
  showDetails: showExtensionDetails,
  showInstall: showExtensionInstall,
  updates: extensionUpdates,
} = extensionLibrary;
const {
  activeJobs,
  batchUpdating,
  install: installExtension,
  updateAll: updateExtensions,
} = useExtensionInstallJobs();
const policyState = useExtensionPolicyState();
const { applying: policyApplying } = policyState;
const extensionPolicyPending = policyState.pending;
const { confirm: confirmAction } = useConfirm();
const notifications = useNotification();
const { invokeLocalCommand } = useLocalCommand();

const sectionOptions: Array<{
  value: ExtensionCatalogKind;
  label: string;
  icon: string;
}> = [
  { value: "rule", label: "规则", icon: "ph:notebook" },
  { value: "plugin", label: "插件", icon: "ph:puzzle-piece" },
];
const detectedClients = computed<AgentClient[]>(() =>
  sortAgentClients(
    agentWorkspace.clientStatuses.value.map(({ client, installed }) => ({
      client,
      installed,
    })),
  )
    .filter(({ installed }) => installed)
    .map(({ client }) => client),
);

function updateSection(value: string | number | boolean | null) {
  if (typeof value === "string") {
    extensionSection.value = value as ExtensionCatalogKind;
  }
}

async function refreshExtensionsPage() {
  try {
    await Promise.all([
      refreshExtensions("rule"),
      refreshExtensions("plugin"),
      agentWorkspace.refreshClientStatuses(),
    ]);
  } catch {
    // 目录读取失败由列表空态和管理接口状态呈现。
  }
}

async function updateAllExtensions() {
  await updateExtensions(extensionPackages.value);
}

async function installExtensionFromPage(
  request: Parameters<typeof installExtension>[0],
) {
  const installed = await installExtension(request);
  await refreshExtensions("plugin");
  if (installed) {
    policyState.resolve(request.package.name, "install");
  }
}

function openPolicyInstall(item: ExtensionPolicyPending) {
  const extension = extensionPackages.value.find(
    (candidate) =>
      candidate.name === item.name && candidate.version === item.version,
  );
  if (!extension) {
    notifications.error("扩展目录已变化，请刷新后重试。", {
      title: "无法开始安装",
    });
    return;
  }
  openExtensionInstall(extension);
}

async function uninstallPolicy(item: ExtensionPolicyPending) {
  const confirmed = await confirmAction({
    title: "卸载弃用扩展",
    message: `是否卸载 ${item.name}？`,
    description:
      "卸载会删除该扩展在本机的受管 Skill、MCP 配置和 Hook。请在卸载前确认没有需要保留的本机修改。",
    confirmText: "卸载",
    danger: true,
  });
  if (!confirmed) return;
  policyApplying.value = true;
  try {
    await invokeLocalCommand("extensions_uninstall", {
      package: item.name,
    });
    policyState.resolve(item.name, "uninstall");
    notifications.success(`已卸载 ${item.name}。`);
    await refreshExtensions("plugin");
  } catch (caught) {
    notifications.error(errorText(toRelayError(caught)), {
      title: "卸载扩展失败",
    });
  } finally {
    policyApplying.value = false;
  }
}

onMounted(() => {
  // 安装目标来自本机检测结果，进入扩展页面时重新确认已安装客户端。
  void agentWorkspace.refreshClientStatuses();
});
</script>

<template>
  <main class="page-dashboard">
    <PanelSection title="扩展">
      <template #header-actions>
        <Button
          semantic="primary"
          variant="solid"
          icon="ph:arrows-clockwise"
          :disabled="extensionLoading"
          aria-label="刷新"
          title="刷新"
          @click="refreshExtensionsPage"
        >
          {{ extensionLoading ? "刷新中..." : "刷新" }}
        </Button>
      </template>
      <div class="extension-library">
        <div class="extension-library__toolbar">
          <RadioGroup
            :model-value="extensionSection"
            :options="sectionOptions"
            variant="button"
            @update:model-value="updateSection"
          />
          <div
            v-if="
              extensionSection === 'plugin' &&
              (extensionUpdates > 0 || batchUpdating)
            "
            class="extension-library__update"
          >
            <Button
              icon="ph:arrow-circle-down"
              :disabled="batchUpdating"
              @click="updateAllExtensions"
            >
              {{ batchUpdating ? "更新中..." : "全部更新" }}
            </Button>
          </div>
        </div>
        <ExtensionPolicyReview
          v-if="extensionPolicyPending.length"
          :items="extensionPolicyPending"
          :busy="policyApplying"
          @install="openPolicyInstall"
          @uninstall="uninstallPolicy"
        />
        <ExtensionCatalogTable
          :packages="extensionPackages"
          :pending="extensionLoading"
          :installing="activeJobs"
          @detail="openExtensionDetails"
          @install="openExtensionInstall"
        />
      </div>
    </PanelSection>
    <ExtensionDetailDrawer
      v-model:visible="showExtensionDetails"
      :extension="selectedExtension"
    />
    <ExtensionInstallDrawer
      v-model:visible="showExtensionInstall"
      :extension="selectedExtension"
      :detected-clients="detectedClients"
      @install="installExtensionFromPage"
    />
  </main>
</template>

<style scoped>
.page-dashboard {
  display: flex;
  height: 100%;
  min-height: 0;
  flex-direction: column;
  padding: var(--pr-dashboard-padding);
}

.extension-library {
  display: flex;
  flex: 1;
  min-height: 0;
  flex-direction: column;
  gap: var(--spacing-md);
}

.extension-library__toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--spacing-md);
}

.extension-library__update {
  display: flex;
  flex: 0 0 auto;
}
</style>
