<script setup lang="ts">
defineOptions({ name: "ExtensionInstallationScope" });

import type { ExtensionCatalogPackage } from "~/types/relay";
import { agentDefinition } from "~/utils/agent/client";

defineProps<{
  package: ExtensionCatalogPackage;
}>();
</script>

<template>
  <span v-if="package.installed">{{ agentDefinition.label }}</span>
  <span v-else class="extension-installation-empty">-</span>
</template>

<style scoped>
.extension-installation-empty {
  color: var(--st-text-muted);
}
</style>
