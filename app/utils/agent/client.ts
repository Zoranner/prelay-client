import type { AgentItemKind } from "~/types/relay";
import codexIcon from "@lobehub/icons-static-svg/icons/codex.svg";

export type AgentSection = "rules" | AgentItemKind;
export type AgentSectionOption = {
  value: AgentSection;
  label: string;
  icon: string;
};

/** 当前唯一支持的智能体。替换实现时只改这里和宿主集成。 */
export const agentDefinition = {
  label: "Codex",
  icon: codexIcon,
} as const;

export const agentSectionOptions: AgentSectionOption[] = [
  { value: "rules", label: "规则", icon: "ph:notebook" },
  { value: "plugin", label: "插件", icon: "ph:package" },
  { value: "mcp", label: "MCP", icon: "ph:plugs-connected" },
  { value: "skill", label: "Skill", icon: "ph:book-open-text" },
  { value: "hook", label: "Hook", icon: "ph:lightning" },
];
