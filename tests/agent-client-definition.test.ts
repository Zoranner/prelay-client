import { expect, test } from "bun:test";

import {
  agentDefinition,
  agentDefinitionFor,
  agentSectionOptions,
} from "../app/utils/agent/client";

test("智能体只保留一个 Codex 身份", () => {
  expect(agentDefinition).toEqual({
    label: "Codex",
    icon: expect.stringContaining("codex.svg"),
  });
});

test("身份按已安装形态显示，CLI 优先于桌面端", () => {
  expect(
    agentDefinitionFor({
      installed: true,
      version: "1.2.3",
      installations: [{ form: "desktop", version: "1.2.3" }],
    }),
  ).toEqual({
    label: "ChatGPT",
    icon: expect.stringContaining("openai.svg"),
  });
  expect(
    agentDefinitionFor({
      installed: true,
      version: "1.0.0",
      installations: [
        { form: "desktop", version: "1.2.3" },
        { form: "cli", version: "1.0.0" },
      ],
    }),
  ).toEqual({
    label: "Codex",
    icon: expect.stringContaining("codex.svg"),
  });
  expect(agentDefinitionFor(null).label).toBe("Codex");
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
