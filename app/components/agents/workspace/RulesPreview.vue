<script setup lang="ts">
defineOptions({ name: "AgentRulesPreview" });

import { EmptyState, MarkdownViewer } from "@stellar/ui";

const props = defineProps<{ content: string }>();
const hasContent = computed(() => props.content.trim() !== "");
</script>

<template>
  <section class="agent-rules">
    <EmptyState
      v-if="!hasContent"
      class="agent-rules__empty"
      size="small"
      icon="ph:tray"
      title="暂无规则"
      description="当前没有已安装的规则"
    />
    <MarkdownViewer v-else :content="content" class="agent-rules__markdown" />
  </section>
</template>

<style scoped>
.agent-rules {
  display: flex;
  flex: 1;
  width: 100%;
  min-width: 0;
  min-height: 0;
  flex-direction: column;
  overflow: hidden;
  padding: var(--spacing-lg);
  border: 1px solid var(--st-border-divider);
  border-radius: var(--radius-md);
  background: var(--st-bg-elevated);
}

.agent-rules__markdown {
  min-width: 0;
  min-height: 0;
  overflow-y: auto;
}

.agent-rules__empty {
  margin: auto;
}

/* Markdown 标题自带较大的上边距，作为面板首行时去掉。 */
.agent-rules__markdown :deep(> :first-child) {
  margin-top: 0;
}
</style>
