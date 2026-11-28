<script setup lang="ts">
defineOptions({ name: "AgentRulesPreview" });

import { MarkdownViewer } from "@stellar/ui";

defineProps<{ content: string }>();
</script>

<template>
  <section class="agent-rules">
    <MarkdownViewer :content="content" class="agent-rules__markdown" />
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
}

.agent-rules__markdown {
  min-width: 0;
  min-height: 0;
  overflow-y: auto;
}
</style>
