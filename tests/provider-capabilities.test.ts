import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

import type { Provider } from "../app/types/relay";
import { providerProtocolOptions } from "../app/utils/provider/capabilities";
import {
  protocolIcon,
  protocolIconColor,
  protocolLabel,
  providerTemplateForType,
} from "../app/utils/provider/templates";

const catalogProvider = {
  id: "example",
  name: "示例供应商",
  rating: "AA",
  auth_scheme: "bearer",
  base_url: "https://api.example.com",
  protocols: ["chat_completions", "responses", "images_generations"],
  protocol_base_urls: [
    { protocol: "chat_completions", base_url: "https://api.example.com/v1" },
  ],
  language_models: ["chat-model"],
  image_generation_models: ["image-model"],
};

const provider = (overrides: Partial<Provider> = {}): Provider => ({
  id: "provider-1",
  name: "测试供应商",
  provider_type: "openai_compatible",
  base_url: "https://api.example.com/v1",
  owner_identity_id: "identity-1",
  owner_display_name: "研发一组",
  visibility: "private",
  credential: { api_key: "sk-provider-key", api_key_masked: "sk-***" },
  upstream_protocols: ["responses"],
  capabilities: {
    protocol_base_urls: {
      responses: "https://responses.example.com/v1",
      openai: null,
    },
    tool_calls: true,
    reasoning: false,
    tool_choice: true,
    parallel_tool_calls: false,
    system_messages: true,
    structured_outputs: true,
    streaming_usage: false,
    max_context_tokens: 128000,
    max_output_tokens: 8192,
  },
  created_at: "2026-08-18T00:00:00Z",
  ...overrides,
});

test("协议测试使用服务端解析的上游协议能力", () => {
  expect(providerProtocolOptions(provider())).toEqual(["responses"]);
});

test("协议测试不再自行从供应商类型推导默认协议", () => {
  expect(
    providerProtocolOptions(
      provider({ provider_type: "custom", upstream_protocols: ["openai"] }),
    ),
  ).toEqual(["openai"]);
});

test("供应商表格按 Chat Completions、Responses 排序协议", () => {
  expect(
    providerProtocolOptions(
      provider({ upstream_protocols: ["responses", "openai"] }),
    ),
  ).toEqual(["openai", "responses"]);
});

test("供应商表格保留图像生成协议", () => {
  expect(
    providerProtocolOptions(
      provider({
        upstream_protocols: ["images_generations", "openai"],
      }),
    ),
  ).toEqual(["openai", "images_generations"]);
});

test("图像协议使用与其他协议同层的 API 名称", () => {
  expect(protocolLabel("images_generations")).toBe("Images Generations");
});

test("三种上游协议各有实心图标，未知协议回退为问号", () => {
  expect(protocolIcon("chat_completions")).toBe("ph:chat-circle-text-fill");
  expect(protocolIcon("openai")).toBe("ph:chat-circle-text-fill");
  expect(protocolIcon("responses")).toBe("ph:robot-fill");
  expect(protocolIcon("images_generations")).toBe("ph:image-fill");
  expect(protocolIcon(null)).toBe("ph:question-fill");
});

test("协议图标沿用标签调色板的颜色", () => {
  expect(protocolIconColor("chat_completions")).toBe(
    "var(--st-palette-blue-500)",
  );
  expect(protocolIconColor("responses")).toBe("var(--st-palette-cyan-500)");
  expect(protocolIconColor("images_generations")).toBe(
    "var(--st-palette-amber-500)",
  );
});

test("供应商表格协议列用徽标组件渲染，不再用标签", () => {
  const list = readFileSync(
    new URL("../app/components/providers/List.vue", import.meta.url),
    "utf8",
  );
  const cell = list.slice(
    list.indexOf("#cell-protocols"),
    list.indexOf("#cell-status"),
  );

  expect(cell).toContain("<ProtocolBadge");
  expect(cell).toContain(':protocol="protocol"');
  expect(cell).not.toContain("<Tag");
  expect(list).toContain('title: "协议", width: 128');

  // 圆角块右下角的圆形标记超出方块 3px，容器不能裁剪。
  const protocolsRule = list.slice(
    list.indexOf(".protocols {"),
    list.indexOf(".actions {", list.indexOf(".protocols {")),
  );
  expect(protocolsRule).not.toContain("overflow: hidden");
});

test("协议徽标用圆角矩形协议底加右下角圆形厂商图标", () => {
  const badge = readFileSync(
    new URL("../app/components/providers/ProtocolBadge.vue", import.meta.url),
    "utf8",
  );

  const template = badge.slice(
    badge.indexOf("<template>"),
    badge.indexOf("</template>"),
  );
  const glyphIndex = template.indexOf('class="protocol-badge__glyph"');
  const markerIndex = template.indexOf('class="protocol-badge__marker"');
  const vendorIndex = template.indexOf('class="protocol-badge__vendor"');

  expect(badge).toContain("icons/openai.svg");
  expect(badge).toContain("protocol-badge__vendor");
  expect(badge).toContain("protocol-badge__glyph");
  expect(badge).toContain("protocol-badge__marker");
  expect(glyphIndex).toBeGreaterThan(-1);
  expect(markerIndex).toBeGreaterThan(glyphIndex);
  expect(vendorIndex).toBeGreaterThan(markerIndex);
  expect(badge).toContain('role="img"');
  expect(badge).toContain("border-radius: var(--radius-lg)");
  expect(badge).toContain("border-radius: 999px");
  expect(badge).toContain("right: -3px");
  expect(badge).toContain("bottom: -3px");
  expect(badge).toContain(':src="vendor.icon"');
  expect(badge).toContain("filter: var(--pr-monochrome-icon-filter)");
  expect(badge).not.toContain("mask-image");
  expect(badge).toContain("var(--st-table-row-bg, var(--st-bg-elevated))");
});

test("协议色用于主协议图标，右下角厂商标记保持中性", () => {
  const badge = readFileSync(
    new URL("../app/components/providers/ProtocolBadge.vue", import.meta.url),
    "utf8",
  );

  // 主体底色与描边由文字色叠加得到，不掺协议色。
  expect(badge).toContain("var(--st-text-primary) 7%");
  expect(badge).toContain("var(--st-text-primary) 12%");

  const bodyRule = badge.slice(
    badge.indexOf(".protocol-badge {"),
    badge.indexOf(".protocol-badge__glyph {"),
  );
  expect(bodyRule).not.toContain("var(--protocol-color)");

  const glyphRule = badge.slice(
    badge.indexOf(".protocol-badge__glyph {"),
    badge.indexOf(".protocol-badge__marker {"),
  );
  expect(glyphRule).toContain("var(--protocol-color)");

  const markerRule = badge.slice(
    badge.indexOf(".protocol-badge__marker {"),
    badge.indexOf(".protocol-badge__vendor {"),
  );
  expect(markerRule).not.toContain("var(--protocol-color)");
});

test("服务端目录供应商映射为表单协议、地址和模型", () => {
  expect(providerTemplateForType("example", [catalogProvider])).toEqual({
    value: "catalog:example",
    label: "示例供应商",
    rating: "AA",
    providerType: "example",
    baseUrl: "https://api.example.com",
    protocols: ["openai", "responses", "images_generations"],
    protocolBaseUrls: {
      openai: "https://api.example.com/v1",
    },
    languageModels: ["chat-model"],
    imageGenerationModels: ["image-model"],
    models: ["chat-model", "image-model"],
  });
});

test("不提供自定义供应商模板", () => {
  expect(providerTemplateForType("openai_compatible", [])).toBeUndefined();
});

test("协议条目使用带标题的圆角列表容器", () => {
  const form = readFileSync(
    new URL("../app/components/providers/Form.vue", import.meta.url),
    "utf8",
  );

  expect(form).toContain('<FormField label="支持协议">');
  expect(form).toContain(".protocol-url-row + .protocol-url-row");
  expect(form).toContain("border-top: 1px solid var(--st-border-divider);");
});
