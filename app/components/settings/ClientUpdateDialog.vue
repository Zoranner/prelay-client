<script setup lang="ts">
defineOptions({ name: "ClientUpdateDialog" });

import { Button, Modal } from "@stellar/ui";

const visible = defineModel<boolean>("visible", { default: false });
const clientUpdate = useClientUpdate();
const version = computed(() => clientUpdate.status.value.version);
const updateError = computed(() => clientUpdate.status.value.error);
const workspaceExit = useWorkspaceExitGuard();
let exitRegistration: ReturnType<typeof workspaceExit.register> | undefined;

function closeImmediately() {
  clientUpdate.closeInstallDialog();
}

function requestClose() {
  if (exitRegistration) void exitRegistration.requestExit();
  else closeImmediately();
}

async function install() {
  await clientUpdate.install();
}

watch(visible, (isVisible) => {
  if (!isVisible) {
    exitRegistration?.unregister();
    exitRegistration = undefined;
    return;
  }
  exitRegistration = workspaceExit.register({
    close: closeImmediately,
    state: () => (clientUpdate.installing.value ? "blocked" : "allow"),
  });
});

onBeforeUnmount(() => exitRegistration?.unregister());
</script>

<template>
  <Modal
    :visible="visible"
    title="新版本已就绪"
    size="small"
    :blocked="clientUpdate.installing.value"
    :show-cancel="false"
    :show-confirm="false"
    @update:visible="
      (nextVisible) => (nextVisible ? (visible = true) : requestClose())
    "
  >
    <p class="client-update-dialog__copy">
      Prelay
      {{ version }}
      已下载，安装时将短暂退出，不影响其他智能体和正在进行的对话及调用。
    </p>
    <p v-if="updateError" class="client-update-dialog__error">
      上次安装未能启动，可以重试。
    </p>

    <template #footer>
      <Button :disabled="clientUpdate.installing.value" @click="requestClose">
        稍后安装
      </Button>
      <Button
        semantic="primary"
        variant="solid"
        :loading="clientUpdate.installing.value"
        @click="install"
      >
        开始安装
      </Button>
    </template>
  </Modal>
</template>

<style scoped>
.client-update-dialog__copy {
  margin: 0;
  color: var(--st-text-secondary);
  font-size: 14px;
  line-height: 1.6;
}

.client-update-dialog__error {
  margin: var(--spacing-sm) 0 0;
  color: var(--st-danger);
  font-size: 13px;
  line-height: 1.5;
}
</style>
