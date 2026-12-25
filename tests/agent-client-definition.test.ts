import { expect, test } from "bun:test";

import type { AgentItem } from "../app/types/relay";
import {
  agentSectionCounts,
  agentDefinition,
  agentIdentitiesFor,
  agentSectionOptions,
  agentSectionOptionsWithCounts,
} from "../app/utils/agent/client";

test("智能体只保留一个 Codex 身份", () => {
  expect(agentDefinition).toEqual({
    label: "Codex",
    icon: expect.stringContaining("codex.svg"),
  });
});

test("安装形态分别显示，Codex CLI 在左、ChatGPT 在右", () => {
  expect(
    agentIdentitiesFor({
      installed: true,
      version: "1.0.0",
      installations: [
        { form: "desktop", version: "26.1.0" },
        { form: "cli", version: "1.0.0" },
      ],
    }),
  ).toEqual([
    {
      form: "cli",
      label: "Codex CLI",
      icon: expect.stringContaining("codex.svg"),
      version: "1.0.0",
    },
    {
      form: "desktop",
      label: "ChatGPT",
      icon: expect.stringContaining("openai.svg"),
      version: "26.1.0",
    },
  ]);
  expect(
    agentIdentitiesFor({
      installed: true,
      version: "26.1.0",
      installations: [{ form: "desktop", version: "26.1.0" }],
    }),
  ).toEqual([
    {
      form: "desktop",
      label: "ChatGPT",
      icon: expect.stringContaining("openai.svg"),
      version: "26.1.0",
    },
  ]);
  expect(agentIdentitiesFor(null)).toEqual([]);
});

test("智能体内部按规则、插件、MCP、Skill、Hook 分类顺序与图标展示", () => {
  expect(agentSectionOptions).toEqual([
    { value: "rules", label: "规则", icon: "ph:notebook" },
    { value: "plugin", label: "插件", icon: "ph:package" },
    { value: "mcp", label: "MCP", icon: "ph:plugs-connected" },
    { value: "skill", label: "Skill", icon: "ph:book-open-text" },
    { value: "hook", label: "Hook", icon: "ph:lightning" },
  ]);
});

const agentItem = (overrides: Partial<AgentItem>): AgentItem => ({
  kind: "plugin",
  name: "item",
  version: null,
  package: null,
  hookHash: null,
  matcher: null,
  command: null,
  transport: null,
  target: null,
  description: null,
  fileCount: null,
  members: [],
  artifacts: [],
  source: "personal",
  sourcePath: "/tmp/item",
  errorMessage: null,
  ...overrides,
});

test("智能体分类标签为可计数分类显示数量，规则保持不带数量", () => {
  const counts = agentSectionCounts([
    agentItem({ kind: "plugin", name: "plugin-a" }),
    agentItem({ kind: "plugin", name: "plugin-b" }),
    agentItem({ kind: "mcp", name: "mcp-a" }),
    agentItem({ kind: "skill", name: "skill-a" }),
    agentItem({ kind: "hook", name: "hook-a" }),
    agentItem({ kind: "hook", name: "hook-b" }),
    agentItem({
      kind: "hook",
      name: "broken-hook",
      errorMessage: "安装状态异常",
    }),
  ]);

  expect(counts).toEqual({ plugin: 2, mcp: 1, skill: 1, hook: 2 });
  expect(agentSectionOptionsWithCounts(counts)).toEqual([
    { value: "rules", label: "规则", icon: "ph:notebook" },
    { value: "plugin", label: "插件 2", icon: "ph:package" },
    { value: "mcp", label: "MCP 1", icon: "ph:plugs-connected" },
    { value: "skill", label: "Skill 1", icon: "ph:book-open-text" },
    { value: "hook", label: "Hook 2", icon: "ph:lightning" },
  ]);
});
