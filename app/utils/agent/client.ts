import type {
  AgentInstallationForm,
  AgentItem,
  AgentItemKind,
  AgentStatus,
} from "~/types/relay";
import codexIcon from "@lobehub/icons-static-svg/icons/codex.svg";
import openaiIcon from "@lobehub/icons-static-svg/icons/openai.svg";
import { hasUnresolvedError } from "~/utils/agent/itemDisplay";

export type AgentSection = "rules" | AgentItemKind;
export type AgentSectionOption = {
  value: AgentSection;
  label: string;
  icon: string;
};

export type AgentDefinition = {
  label: string;
  icon: string;
};

const agentDefinitions: Record<AgentInstallationForm, AgentDefinition> = {
  cli: { label: "Codex", icon: codexIcon },
  desktop: { label: "ChatGPT", icon: openaiIcon },
};

/** 未检测到安装时的默认身份。替换实现时只改这里和宿主集成。 */
export const agentDefinition: AgentDefinition = {
  label: "Codex",
  icon: codexIcon,
};

/** CLI 优先；只有桌面端时显示桌面端身份。 */
export function agentDefinitionFor(
  status: AgentStatus | null,
): AgentDefinition {
  const installations = status?.installations ?? [];
  const preferred =
    installations.find((installation) => installation.form === "cli") ??
    installations[0];
  return preferred ? agentDefinitions[preferred.form] : agentDefinition;
}

export const agentSectionOptions: AgentSectionOption[] = [
  { value: "rules", label: "规则", icon: "ph:notebook" },
  { value: "plugin", label: "插件", icon: "ph:package" },
  { value: "mcp", label: "MCP", icon: "ph:plugs-connected" },
  { value: "skill", label: "Skill", icon: "ph:book-open-text" },
  { value: "hook", label: "Hook", icon: "ph:lightning" },
];

export type AgentSectionCounts = Record<AgentItemKind, number>;

export function agentSectionCounts(items: AgentItem[]): AgentSectionCounts {
  const counts: AgentSectionCounts = {
    plugin: 0,
    mcp: 0,
    skill: 0,
    hook: 0,
  };
  for (const item of items) {
    if (!hasUnresolvedError(item)) counts[item.kind] += 1;
  }
  return counts;
}

export function agentSectionOptionsWithCounts(
  counts: AgentSectionCounts,
): AgentSectionOption[] {
  return agentSectionOptions.map((option) =>
    option.value === "rules"
      ? { ...option }
      : { ...option, label: `${option.label} ${counts[option.value]}` },
  );
}
