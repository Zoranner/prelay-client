<script setup lang="ts">
defineOptions({ name: "DashboardStatusbar" });

import { getVersion } from "@tauri-apps/api/app";
import { Button, useConfirm } from "@stellar/ui";

const props = defineProps<{
  relayUrl: string | null;
}>();

const managementApi = useRelayManagementApiStatus();
const clientUpdate = useClientUpdate();
const workspaceExit = useWorkspaceExitGuard();
const { isOpen: isConfirmOpen } = useConfirm();
const clientVersion = ref<string | null>(null);
const isSwitchingRelayAddress = ref(false);
const isConnected = computed(
  () => Boolean(props.relayUrl) && !managementApi.error.value,
);
const statusTitle = computed(() =>
  isConnected.value ? "服务地址已连接" : "服务地址不可用",
);
const updateState = computed(() => clientUpdate.status.value.phase);
const updateError = computed(() => clientUpdate.status.value.error);
const updateIcon = computed(() => {
  switch (updateState.value) {
    case "checking":
      return "ph:circle-notch";
    case "downloading":
      return "ph:circle-notch";
    case "ready":
      return updateError.value ? "ph:warning-circle" : "ph:arrow-square-in";
    case "installing":
      return "ph:circle-notch";
    case "failed":
      return "ph:warning-circle";
    default:
      return "";
  }
});
const updateTitle = computed(() => {
  switch (updateState.value) {
    case "checking":
      return "正在检查更新";
    case "downloading":
      return `正在下载 Prelay ${clientUpdate.status.value.version ?? ""}`;
    case "ready":
      return updateError.value
        ? "上次安装失败，点击重试"
        : `安装 Prelay ${clientUpdate.status.value.version ?? ""}`;
    case "installing":
      return `正在安装 Prelay ${clientUpdate.status.value.version ?? ""}`;
    case "failed":
      return "更新检查失败，点击重试";
    default:
      return "检查更新";
  }
});
const isUpdatePending = computed(
  () =>
    updateState.value === "checking" ||
    updateState.value === "downloading" ||
    updateState.value === "installing",
);

async function switchRelayAddress() {
  if (isSwitchingRelayAddress.value || isConfirmOpen.value) return;

  isSwitchingRelayAddress.value = true;
  const canExit = await workspaceExit.requestExit({
    title: "切换服务地址",
    confirmText: "放弃并切换",
    message: "切换服务地址会放弃当前修改。",
  });
  isSwitchingRelayAddress.value = false;
  if (!canExit) return;

  managementApi.clear();
  void navigateTo("/setup?change=1");
}

function checkForUpdate() {
  if (updateState.value === "idle" || updateState.value === "failed") {
    void clientUpdate.check();
  }
}

function handleUpdateAction() {
  if (updateState.value === "ready") clientUpdate.openInstallDialog();
  if (updateState.value === "failed") void clientUpdate.check();
}

onMounted(async () => {
  try {
    clientVersion.value = await getVersion();
  } catch {
    // The browser dev server does not expose the Tauri app API.
  }
});
</script>

<template>
  <footer class="dashboard-statusbar">
    <div class="dashboard-statusbar__connection">
      <span
        class="dashboard-statusbar__dot"
        :class="{ 'dashboard-statusbar__dot--connected': isConnected }"
        :title="statusTitle"
      />
      <span
        class="dashboard-statusbar__address"
        :title="relayUrl ?? '未配置服务地址'"
      >
        {{ relayUrl ?? "未配置服务地址" }}
      </span>
      <Button
        square
        size="tiny"
        variant="text"
        class="dashboard-statusbar__switch-relay"
        icon="ph:arrows-left-right"
        aria-label="切换服务地址"
        title="切换服务地址"
        :disabled="isSwitchingRelayAddress || isConfirmOpen"
        @click="switchRelayAddress"
      />
    </div>
    <div class="dashboard-statusbar__update">
      <button
        class="dashboard-statusbar__version"
        type="button"
        :title="updateTitle"
        :disabled="isUpdatePending"
        @click="checkForUpdate"
      >
        v{{ clientVersion ?? "-" }}
      </button>
      <Button
        v-if="updateIcon"
        square
        size="tiny"
        variant="text"
        :class="{
          'dashboard-statusbar__update-action--spinning': isUpdatePending,
        }"
        :icon="updateIcon"
        :disabled="isUpdatePending"
        :aria-label="updateTitle"
        :title="updateTitle"
        @click="handleUpdateAction"
      />
    </div>
  </footer>
</template>

<style scoped>
.dashboard-statusbar {
  display: flex;
  min-width: 0;
  height: var(--pr-statusbar-height);
  align-items: center;
  justify-content: space-between;
  gap: var(--spacing-md);
  padding: 0 var(--spacing-md);
  border-top: 1px solid var(--st-border-divider);
  background: var(--st-bg-header);
  color: var(--st-text-muted);
  font-family: var(--font-family-mono);
  font-size: 12px;
}

.dashboard-statusbar__connection {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: var(--spacing-sm);
}

.dashboard-statusbar__dot {
  width: 8px;
  height: 8px;
  flex: 0 0 auto;
  border-radius: 999px;
  background: var(--st-danger);
}

.dashboard-statusbar__dot--connected {
  background: var(--st-success);
}

.dashboard-statusbar__address {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dashboard-statusbar__switch-relay {
  margin-left: calc(var(--spacing-xs) - var(--spacing-sm));
}

.dashboard-statusbar__update {
  display: flex;
  flex: 0 0 auto;
  align-items: center;
  gap: var(--spacing-xs);
}

.dashboard-statusbar__version {
  padding: 0;
  border: 0;
  background: transparent;
  color: inherit;
  cursor: pointer;
  font: inherit;
}

.dashboard-statusbar__version:hover:not(:disabled) {
  color: var(--st-text-primary);
}

.dashboard-statusbar__version:focus-visible {
  outline: 1px solid var(--st-border-active);
  outline-offset: 2px;
}

.dashboard-statusbar__version:disabled {
  cursor: default;
}

.dashboard-statusbar__update-action--spinning :deep(svg) {
  animation: dashboard-statusbar-spin 0.8s linear infinite;
}

@keyframes dashboard-statusbar-spin {
  to {
    transform: rotate(1turn);
  }
}
</style>
