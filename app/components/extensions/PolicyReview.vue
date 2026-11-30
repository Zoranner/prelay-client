<script setup lang="ts">
defineOptions({ name: "ExtensionPolicyReview" });

import { Button, TagGroup } from "@stellar/ui";
import type { ExtensionPolicyPending } from "~/types/relay";
import { extensionArtifactLabels } from "~/utils/extension/artifacts";

defineProps<{ items: ExtensionPolicyPending[]; busy?: boolean }>();
const emit = defineEmits<{
  install: [item: ExtensionPolicyPending];
  uninstall: [item: ExtensionPolicyPending];
}>();
</script>

<template>
  <section v-if="items.length" class="extension-policy">
    <header class="extension-policy__header">
      <div>
        <h2 class="extension-policy__title">策略待确认</h2>
        <p class="extension-policy__description">
          必装包包含可执行内容或弃用包需要清理时，先确认再执行。
        </p>
      </div>
      <TagGroup :items="[`${items.length} 项`]" />
    </header>
    <ul class="extension-policy__list">
      <li
        v-for="item in items"
        :key="`${item.action}:${item.name}`"
        class="extension-policy__item"
      >
        <div class="extension-policy__identity">
          <strong>{{ item.name }}</strong>
          <span>{{ item.version }}</span>
          <TagGroup :items="[item.policy === 'required' ? '必装' : '已弃用']" />
          <TagGroup :items="extensionArtifactLabels(item.artifacts)" />
        </div>
        <Button
          v-if="item.action === 'install'"
          size="small"
          :disabled="busy"
          @click="emit('install', item)"
        >
          查看并安装
        </Button>
        <Button
          v-else
          size="small"
          semantic="error"
          variant="solid"
          :disabled="busy"
          @click="emit('uninstall', item)"
        >
          卸载
        </Button>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.extension-policy {
  display: grid;
  gap: var(--spacing-sm);
  padding: var(--spacing-md);
  border: 1px solid var(--st-border-divider);
  border-radius: var(--radius-md);
  background: var(--st-bg-surface);
}

.extension-policy__header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--spacing-md);
}

.extension-policy__title {
  margin: 0;
  color: var(--st-text-primary);
  font-size: 14px;
  font-weight: 600;
}

.extension-policy__description {
  margin: var(--spacing-2xs) 0 0;
  color: var(--st-text-secondary);
  font-size: 12px;
}

.extension-policy__list {
  display: grid;
  gap: var(--spacing-xs);
  margin: 0;
  padding: 0;
  list-style: none;
}

.extension-policy__item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--spacing-md);
  min-width: 0;
  padding: var(--spacing-xs) 0;
  border-top: 1px solid var(--st-border-divider);
}

.extension-policy__identity {
  display: flex;
  min-width: 0;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--spacing-xs);
  color: var(--st-text-secondary);
}

.extension-policy__identity strong {
  min-width: 0;
  overflow: hidden;
  color: var(--st-text-primary);
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
