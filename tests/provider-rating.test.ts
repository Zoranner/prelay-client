import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

import type { CatalogProvider } from "../app/types/relay";
import {
  providerTemplateLabel,
  providerTemplates,
} from "../app/utils/provider/templates";

function catalogProvider(
  overrides: Partial<CatalogProvider> = {},
): CatalogProvider {
  return {
    id: "example",
    name: "示例供应商",
    rating: "AA",
    auth_scheme: "bearer",
    base_url: "https://api.example.com",
    protocols: ["chat_completions"],
    deprecated: false,
    protocol_base_urls: [],
    language_models: [],
    image_generation_models: [],
    ...overrides,
  };
}

test("目录评级随供应商模板带到表单", () => {
  const [template] = providerTemplates([catalogProvider()]);

  expect(template?.rating).toBe("AA");
});

test("未评级条目保持空评级", () => {
  const [template] = providerTemplates([catalogProvider({ rating: null })]);

  expect(template?.rating).toBeNull();
});

test("供应商下拉在名称后展示评级", () => {
  expect(providerTemplateLabel({ label: "示例供应商", rating: "AA" })).toBe(
    "示例供应商（AA）",
  );
  expect(providerTemplateLabel({ label: "示例供应商", rating: null })).toBe(
    "示例供应商",
  );
});

test("供应商表单下拉使用带评级的展示名称", () => {
  const composable = readFileSync(
    new URL("../app/composables/providerForm.ts", import.meta.url),
    "utf8",
  );

  expect(composable).toContain("providerTemplateLabel(option)");
});
