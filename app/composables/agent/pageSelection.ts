import type { AgentItem, AgentItemKind } from "~/types/relay";
import {
  agentSectionCounts,
  agentSectionOptionsWithCounts,
  type AgentSection,
  type AgentSectionOption,
} from "~/utils/agent/client";
import { hasUnresolvedError } from "~/utils/agent/itemDisplay";

type AgentPageWorkspace = {
  items: Ref<AgentItem[]>;
  itemsLoading: Ref<boolean>;
  settingsLoading: Ref<boolean>;
};

export function useAgentPageSelection(workspace: AgentPageWorkspace) {
  const activeSection = ref<AgentSection>("rules");
  const sectionCounts = computed(() =>
    agentSectionCounts(workspace.items.value),
  );
  const availableSectionOptions = computed<AgentSectionOption[]>(() =>
    agentSectionOptionsWithCounts(sectionCounts.value),
  );
  const activeKind = computed<AgentItemKind | null>(() =>
    activeSection.value === "rules" ? null : activeSection.value,
  );
  const sectionItems = computed(() =>
    activeKind.value
      ? workspace.items.value.filter(
          (item) => item.kind === activeKind.value && !hasUnresolvedError(item),
        )
      : [],
  );

  function isAgentContentLoading() {
    return workspace.itemsLoading.value || workspace.settingsLoading.value;
  }

  watch(
    availableSectionOptions,
    (options) => {
      if (!options.some(({ value }) => value === activeSection.value)) {
        activeSection.value = options[0]?.value ?? "rules";
      }
    },
    { immediate: true },
  );

  return {
    activeSection,
    availableSectionOptions,
    isAgentContentLoading,
    sectionItems,
  };
}
