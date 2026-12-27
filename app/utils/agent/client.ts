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

export type AgentIdentity = AgentDefinition & {
  form: AgentInstallationForm;
  version: string | null;
};

const agentDefinitions: Record<AgentInstallationForm, AgentDefinition> = {
  cli: { label: "Codex CLI", icon: codexIcon },
  desktop: { label: "ChatGPT", icon: openaiIcon },
};

const agentIdentityOrder: AgentInstallationForm[] = ["desktop", "cli"];

/** 未检测到安装时的默认身份。替换实现时只改这里和宿主集成。 */
export const agentDefinition: AgentDefinition = {
  label: "Codex",
  icon: codexIcon,
};

export function agentIdentityFor(
  form: AgentInstallationForm,
  version: string | null,
): AgentIdentity {
  return {
    form,
    ...agentDefinitions[form],
    version,
  };
}

/** 展示检测到的安装形态；固定为 ChatGPT 在左、Codex CLI 在右。 */
export function agentIdentitiesFor(
  status: AgentStatus | null,
): AgentIdentity[] {
  const installations = status?.installations ?? [];
  return agentIdentityOrder.flatMap((form) => {
    const installation = installations.find((item) => item.form === form);
    return installation ? [agentIdentityFor(form, installation.version)] : [];
  });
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
