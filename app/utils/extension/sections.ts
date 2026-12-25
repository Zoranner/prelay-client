import type { ExtensionCatalogKind } from "~/types/relay";

export type ExtensionSectionOption = {
  value: ExtensionCatalogKind;
  label: string;
  icon: string;
};

export function extensionSectionOptions(
  counts: Partial<Record<ExtensionCatalogKind, number>>,
): ExtensionSectionOption[] {
  return [
    {
      value: "rule",
      label: sectionLabel("规则", counts.rule),
      icon: "ph:notebook",
    },
    {
      value: "plugin",
      label: sectionLabel("插件", counts.plugin),
      icon: "ph:package",
    },
  ];
}

function sectionLabel(label: string, count: number | undefined) {
  return count == null ? label : `${label} ${count}`;
}
