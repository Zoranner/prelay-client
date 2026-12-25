<script setup lang="ts">
defineOptions({ name: "ExtensionsPage" });

import { Button, RadioGroup } from "@stellar/ui";
import type { ExtensionCatalogKind } from "~/types/relay";
import ExtensionCatalogTable from "~/components/extensions/CatalogTable.vue";
import ExtensionDetailDrawer from "~/components/extensions/DetailDrawer.vue";
import ExtensionInstallDrawer from "~/components/extensions/install/Drawer.vue";
import PanelSection from "~/components/shell/layout/PanelSection.vue";
import { useRelayStore } from "~/stores/relay";
import {
  extensionSectionOptions,
  type ExtensionSectionOption,
} from "~/utils/extension/sections";

const { bootstrap } = useRelayStore();
const agentWorkspace = useAgentWorkspace();
const extensionLibrary = useExtensionLibrary({
  relayUrl: computed(() => bootstrap.value?.relay_url ?? null),
});
const {
  activeSection: extensionSection,
  counts: extensionCounts,
  loading: extensionLoading,
  openDetails: openExtensionDetails,
  openInstall: openExtensionInstall,
  packages: extensionPackages,
  refresh: refreshExtensions,
  selected: selectedExtension,
  showDetails: showExtensionDetails,
  showInstall: showExtensionInstall,
} = extensionLibrary;
const { activeJobs, install: installExtension } = useExtensionInstallJobs();

const sectionOptions = computed<ExtensionSectionOption[]>(() =>
  extensionSectionOptions(extensionCounts.value),
);
const agentInstalled = computed(() =>
  Boolean(agentWorkspace.status.value?.installed),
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
      agentWorkspace.refreshAgentStatus(),
    ]);
  } catch {
    // 目录读取失败由列表空态和管理接口状态呈现。
  }
}

async function installExtensionFromPage(
  request: Parameters<typeof installExtension>[0],
) {
  await installExtension(request);
  await refreshExtensions("plugin");
}

onMounted(() => {
  // 安装目标来自本机检测结果，进入扩展页面时重新确认已安装客户端。
  void agentWorkspace.refreshAgentStatus();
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
        </div>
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
      :agent-installed="agentInstalled"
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
  gap: var(--spacing-md);
}
</style>
