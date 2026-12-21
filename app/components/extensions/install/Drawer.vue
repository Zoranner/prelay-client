<script setup lang="ts">
defineOptions({ name: "ExtensionInstallDrawer" });

import { Button, Icon, Loading, Drawer, TagGroup } from "@stellar/ui";
import type { ExtensionCatalogPackage } from "~/types/relay";
import {
  extensionArtifactIcon,
  extensionArtifactLabel,
  extensionArtifactSortKey,
} from "~/utils/extension/artifacts";
import { installPreviewMatchesExtension } from "~/utils/extension/installPreview";

const visible = defineModel<boolean>("visible", { default: false });
const props = defineProps<{
  extension: ExtensionCatalogPackage | null;
  agentInstalled: boolean;
}>();
const emit = defineEmits<{
  install: [{ package: ExtensionCatalogPackage }];
}>();
const {
  preview,
  loading: previewLoading,
  error: previewError,
  load: loadInstallPreview,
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
const contents = computed(
  () =>
    preview.value?.contents
      .filter((group) => group.items.length)
      .sort(
        (left, right) =>
          extensionArtifactSortKey(left.kind) -
          extensionArtifactSortKey(right.kind),
      ) ?? [],
);
const kindIcon = computed(() => {
  const kind = props.extension?.catalogKind;
  if (!kind) return "";
  return kind === "rule" ? "ph:notebook" : "ph:package";
});
const canInstall = computed(
  () =>
    props.agentInstalled && Boolean(props.extension) && Boolean(preview.value),
);

function submitInstall() {
  if (!props.extension || !canInstall.value) return;
  if (
    !preview.value ||
    !installPreviewMatchesExtension(preview.value, props.extension)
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
    await loadInstallPreview(props.extension);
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
      <header v-if="extension" class="extension-install-drawer__identity">
        <span
          v-if="kindIcon"
          class="extension-install-drawer__identity-icon"
          aria-hidden="true"
        >
          <Icon :icon="kindIcon" size="20" />
        </span>
        <div class="extension-install-drawer__identity-body">
          <h2 class="extension-install-drawer__identity-name">
            {{ extension.name }}
          </h2>
          <span
            v-if="extension.version"
            class="extension-install-drawer__identity-version"
          >
            {{ extension.version }}
          </span>
        </div>
      </header>
      <p v-if="agentInstalled" class="extension-install-drawer__intro">
        扩展将安装到智能体，您可以在新会话中开始使用。
      </p>
      <p v-else class="extension-install-drawer__error">
        当前未安装智能体，无法安装扩展。
      </p>
      <div class="extension-install-drawer__preview">
        <Loading v-if="previewLoading" visible text="正在读取扩展内容..." />
        <p v-else-if="previewError" class="extension-install-drawer__error">
          {{ previewError }}
        </p>
        <template v-else>
          <section
            v-if="contents.length"
            class="extension-install-drawer__section"
          >
            <h3 class="extension-install-drawer__section-title">包含内容</h3>
            <div class="extension-install-drawer__artifact-list">
              <div
                v-for="group in contents"
                :key="group.kind"
                class="extension-install-drawer__artifact"
              >
                <span class="extension-install-drawer__artifact-kind">
                  <Icon :icon="extensionArtifactIcon(group.kind)" size="14" />
                  {{ extensionArtifactLabel(group.kind) }}
                </span>
                <TagGroup :items="group.items" />
              </div>
            </div>
          </section>
        </template>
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

.extension-install-drawer__identity {
  display: grid;
  min-width: 0;
  grid-template-columns: 45px minmax(0, 1fr);
  align-items: start;
  gap: var(--spacing-md);
}

.extension-install-drawer__identity-icon {
  display: grid;
  width: 45px;
  height: 45px;
  place-items: center;
  border: 1px solid var(--st-border-divider);
  border-radius: var(--radius-md);
  background: var(--st-bg-surface);
  color: var(--st-primary);
}

.extension-install-drawer__identity-body {
  display: grid;
  min-width: 0;
  min-height: 42px;
  align-content: center;
  gap: var(--spacing-xs);
}

.extension-install-drawer__identity-name {
  min-width: 0;
  margin: 0;
  overflow: hidden;
  color: var(--st-text-primary);
  font-size: 16px;
  font-weight: 600;
  line-height: 1.2;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.extension-install-drawer__identity-version {
  justify-self: start;
  min-width: 0;
  padding: 1px 6px;
  border: 1px solid var(--st-border-divider);
  border-radius: var(--radius-sm);
  background: var(--st-bg-surface);
  overflow: hidden;
  color: var(--st-text-secondary);
  font-family: var(--font-family-mono);
  font-size: 11px;
  line-height: 1.6;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.extension-install-drawer__intro {
  margin: 0;
  color: var(--st-text-secondary);
  font-size: var(--text-sm);
  line-height: 1.6;
}

.extension-install-drawer__preview {
  min-height: 0;
  min-width: 0;
  flex: 1 1 auto;
  overflow-y: auto;
}

.extension-install-drawer__section {
  display: grid;
  gap: var(--spacing-sm);
}

.extension-install-drawer__section + .extension-install-drawer__section {
  margin-top: var(--spacing-xl);
}

.extension-install-drawer__section-title {
  margin: 0;
  color: var(--st-text-secondary);
  font-size: var(--text-sm);
  font-weight: 600;
}

.extension-install-drawer__artifact-list {
  border: 1px solid var(--st-border-divider);
  border-radius: var(--radius-md);
  background: var(--st-bg-surface);
}

.extension-install-drawer__artifact {
  display: grid;
  grid-template-columns: 88px minmax(0, 1fr);
  align-items: center;
  gap: var(--spacing-md);
  padding: var(--spacing-sm) var(--spacing-md);
}

.extension-install-drawer__artifact + .extension-install-drawer__artifact {
  border-top: 1px solid var(--st-border-divider);
}

.extension-install-drawer__artifact-kind {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs);
  color: var(--st-text-muted);
  font-size: var(--text-sm);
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
