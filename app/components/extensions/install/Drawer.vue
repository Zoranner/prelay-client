<script setup lang="ts">
defineOptions({ name: "ExtensionInstallDrawer" });

import { Button, Icon, Loading, Drawer, Tag } from "@stellar/ui";
import type { ExtensionCatalogPackage } from "~/types/relay";
import McpInstallForm from "~/components/extensions/install/McpForm.vue";
import { agentDefinition } from "~/utils/agent/client";
import { mcpPreviewMatchesExtension } from "~/utils/extension/mcpPreview";

const visible = defineModel<boolean>("visible", { default: false });
const props = defineProps<{
  extension: ExtensionCatalogPackage | null;
  agentInstalled: boolean;
}>();
const emit = defineEmits<{
  install: [{ package: ExtensionCatalogPackage }];
}>();
const {
  mcpPreview,
  mcpLoading: mcpPreviewLoading,
  mcpError: mcpPreviewError,
  load: loadInstallPreviews,
} = useExtensionInstallPreview();
const actionLabel = computed(() =>
  props.extension?.installAction === "update"
    ? "更新"
    : props.extension?.installAction === "switch"
      ? "切换"
      : props.extension?.installAction === "partial"
        ? "补装"
        : "安装",
);
const isMcp = computed(() =>
  props.extension?.artifacts.some((artifact) => artifact.kind === "mcp"),
);
const kindIcon = computed(() => {
  const kind = props.extension?.catalogKind;
  if (!kind) return "";
  return kind === "rule" ? "ph:notebook" : "ph:puzzle-piece";
});
const identityName = computed(() =>
  isMcp.value
    ? (mcpPreview.value?.manifest.name ?? "")
    : (props.extension?.name ?? ""),
);
const identityVersion = computed(() =>
  isMcp.value
    ? (mcpPreview.value?.version ?? "")
    : (props.extension?.version ?? ""),
);
const transportLabel = computed(() => {
  if (!isMcp.value || !mcpPreview.value) return "";
  return mcpPreview.value.manifest.transport.type === "stdio"
    ? "STDIO"
    : "HTTP";
});
const canInstall = computed(
  () =>
    props.agentInstalled &&
    Boolean(props.extension) &&
    (!isMcp.value || Boolean(mcpPreview.value)),
);

function submitInstall() {
  if (!props.extension || !canInstall.value) return;
  if (
    isMcp.value &&
    (!mcpPreview.value ||
      !mcpPreviewMatchesExtension(mcpPreview.value, props.extension))
  ) {
    return;
  }
  emit("install", { package: props.extension });
  visible.value = false;
}

watch(
  () =>
    [
      visible.value,
      props.extension?.name,
      props.extension?.version,
      props.extension?.commitSha,
      props.extension?.artifacts,
    ] as const,
  async ([isVisible]) => {
    if (!isVisible) return;
    await loadInstallPreviews(props.extension);
  },
);
</script>

<template>
  <Drawer
    :visible="visible"
    :title="`${actionLabel}扩展`"
    position="right"
    size="xlarge"
    @update:visible="(nextVisible) => (visible = nextVisible)"
  >
    <div class="extension-install-drawer">
      <header v-if="identityName" class="extension-install-drawer__identity">
        <span
          v-if="kindIcon"
          class="extension-install-drawer__identity-icon"
          aria-hidden="true"
        >
          <Icon :icon="kindIcon" size="16" />
        </span>
        <div class="extension-install-drawer__identity-body">
          <h2 class="extension-install-drawer__identity-name">
            {{ identityName }}
          </h2>
          <span
            v-if="identityVersion"
            class="extension-install-drawer__identity-version"
          >
            {{ identityVersion }}
          </span>
        </div>
        <Tag
          v-if="transportLabel"
          class="extension-install-drawer__identity-transport"
          semantic="info"
          size="small"
        >
          {{ transportLabel }}
        </Tag>
      </header>
      <div class="extension-install-drawer__target">
        <span class="extension-install-drawer__target-label">安装到智能体</span>
        <div class="extension-install-drawer__target-agent">
          <span>{{ agentDefinition.label }}</span>
          <span
            v-if="!agentInstalled"
            class="extension-install-drawer__target-hint"
          >
            未检测到智能体
          </span>
        </div>
      </div>
      <div v-if="isMcp" class="extension-install-drawer__preview">
        <Loading v-if="mcpPreviewLoading" visible text="正在读取 MCP 配置..." />
        <McpInstallForm v-else-if="mcpPreview" :preview="mcpPreview" />
        <p v-else class="extension-install-drawer__error">
          {{ mcpPreviewError }}
        </p>
      </div>
    </div>
    <template #footer>
      <div class="extension-install-drawer__footer">
        <div class="extension-install-drawer__actions">
          <Button @click="visible = false">取消</Button>
          <Button
            semantic="primary"
            variant="solid"
            :disabled="!canInstall"
            @click="submitInstall"
          >
            {{ actionLabel }}
          </Button>
        </div>
      </div>
    </template>
  </Drawer>
</template>

<style scoped>
.extension-install-drawer {
  display: flex;
  height: 100%;
  min-height: 0;
  min-width: 0;
  flex-direction: column;
  gap: var(--spacing-xl);
  padding: var(--spacing-lg);
}

.extension-install-drawer__target {
  display: flex;
  flex: 0 0 auto;
  min-width: 0;
  align-items: center;
  gap: var(--spacing-md);
}

.extension-install-drawer__target-label {
  color: var(--st-text-secondary);
  font-size: var(--text-sm);
}

.extension-install-drawer__target-agent {
  display: flex;
  align-items: baseline;
  gap: var(--spacing-sm);
  color: var(--st-text-primary);
}

.extension-install-drawer__target-hint {
  color: var(--st-text-muted);
  font-size: var(--text-sm);
}

.extension-install-drawer__identity {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: var(--spacing-md);
}

.extension-install-drawer__identity-icon {
  display: flex;
  width: 32px;
  height: 32px;
  flex: 0 0 auto;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--st-border-divider);
  border-radius: var(--radius-md);
  background: var(--st-bg-surface);
  color: var(--st-text-secondary);
}

.extension-install-drawer__identity-body {
  display: grid;
  min-width: 0;
  gap: var(--spacing-2xs);
}

.extension-install-drawer__identity-name {
  min-width: 0;
  margin: 0;
  overflow: hidden;
  color: var(--st-text-primary);
  font-size: 16px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.extension-install-drawer__identity-version {
  min-width: 0;
  overflow: hidden;
  color: var(--st-text-muted);
  font-family: var(--font-family-mono);
  font-size: var(--text-xs);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.extension-install-drawer__identity-transport {
  flex: 0 0 auto;
  margin-left: auto;
}

.extension-install-drawer__preview {
  min-height: 0;
  min-width: 0;
  flex: 1 1 auto;
  overflow-y: auto;
}

.extension-install-drawer__footer {
  display: flex;
  justify-content: flex-end;
  width: 100%;
}

.extension-install-drawer__actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: var(--spacing-sm);
}

.extension-install-drawer__error {
  margin: 0;
  color: var(--st-semantic-error);
  font-size: var(--text-sm);
}

@media (max-width: 720px) {
  .extension-install-drawer {
    padding: var(--spacing-md);
  }

  .extension-install-drawer__footer {
    justify-content: stretch;
  }

  .extension-install-drawer__actions {
    justify-content: flex-end;
  }
}
</style>
