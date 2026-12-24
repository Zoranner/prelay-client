<script setup lang="ts">
defineOptions({ name: "ClientUpdateDialog" });

import { Button, Modal } from "@stellar/ui";

import {
  canInstallUpdate,
  updateDialogCopy,
  updateBlockedReason,
} from "~/utils/clientUpdatePrompt";
import { errorText } from "~/utils/errors";

const visible = defineModel<boolean>("visible", { default: false });
const clientUpdate = useClientUpdate();
const version = computed(() => clientUpdate.status.value.version);
const updateError = computed(() => {
  const code = clientUpdate.status.value.errorCode;
  return code ? errorText({ code, message: "" }) : null;
});
const canInstall = computed(() => canInstallUpdate(clientUpdate.status.value));
const copy = computed(() => updateDialogCopy(version.value, canInstall.value));
const blockedReason = computed(() =>
  updateBlockedReason(clientUpdate.status.value),
);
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
  if (!canInstall.value) return;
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
    hasDraft: () => false,
    isBusy: () => clientUpdate.installing.value,
  });
});

onBeforeUnmount(() => exitRegistration?.unregister());
</script>

<template>
  <Modal
    :visible="visible"
    title="安装更新"
    size="small"
    :blocked="clientUpdate.installing.value"
    :show-cancel="false"
    :show-confirm="false"
    @update:visible="
      (nextVisible) => (nextVisible ? (visible = true) : requestClose())
    "
  >
    <p class="client-update-dialog__copy">
      {{ copy }}
    </p>
    <p v-if="updateError" class="client-update-dialog__error">
      {{ updateError }}
    </p>
    <p v-else-if="blockedReason" class="client-update-dialog__hint">
      {{ blockedReason }}
    </p>

    <template #footer>
      <Button :disabled="clientUpdate.installing.value" @click="requestClose">
        稍后安装
      </Button>
      <Button
        semantic="primary"
        variant="solid"
        :loading="clientUpdate.installing.value"
        :disabled="clientUpdate.installing.value || !canInstall"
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

.client-update-dialog__hint {
  margin: var(--spacing-sm) 0 0;
  color: var(--st-text-secondary);
  font-size: 13px;
  line-height: 1.5;
}
</style>
