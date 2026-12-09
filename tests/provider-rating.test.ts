import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

import type { CatalogProvider } from "../app/types/relay";
import {
  compareProviderTemplates,
  providerTemplateOption,
  providerTemplates,
  selectableProviderTemplates,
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

test("供应商下拉把评级作为标签传入，名称保持纯文本", () => {
  const [template] = providerTemplates([catalogProvider()]);

  expect(providerTemplateOption(template!)).toEqual({
    value: "catalog:example",
    label: "示例供应商",
    tag: "AA",
    tagSemantic: "info",
  });
});

test("未评级条目不生成标签", () => {
  const [template] = providerTemplates([catalogProvider({ rating: null })]);

  expect(providerTemplateOption(template!)).toEqual({
    value: "catalog:example",
    label: "示例供应商",
  });
});

test("五档评级各自使用不同配色", () => {
  const colors = (["AAA", "AA", "A", "B", "C"] as const).map((rating) => {
    const option = providerTemplateOption({
      value: `catalog:${rating}`,
      label: rating,
      rating,
    });

    return "tagSemantic" in option ? option.tagSemantic : option.tagPalette;
  });

  expect(new Set(colors).size).toBe(5);
});

test("下拉先按评级从高到低，再按名称首字母排序", () => {
  const sorted = providerTemplates([
    catalogProvider({ id: "b-beta", name: "Beta", rating: "B" }),
    catalogProvider({ id: "aa-zeta", name: "Zeta", rating: "AA" }),
    catalogProvider({ id: "none-delta", name: "delta", rating: null }),
    catalogProvider({ id: "aaa-omega", name: "Omega", rating: "AAA" }),
    catalogProvider({ id: "aa-alpha", name: "alpha", rating: "AA" }),
  ]).sort(compareProviderTemplates);

  expect(sorted.map((template) => template.value)).toEqual([
    "catalog:aaa-omega",
    "catalog:aa-alpha",
    "catalog:aa-zeta",
    "catalog:b-beta",
    "catalog:none-delta",
  ]);
});

test("新建供应商默认取评级排序后的第一个可用条目", () => {
  const templates = selectableProviderTemplates([
    catalogProvider({
      id: "bigmodel_coding_plan",
      name: "GLM Coding Plan",
      rating: "AA",
    }),
    catalogProvider({
      id: "deepseek",
      name: "DeepSeek 开放平台",
      rating: "AAA",
    }),
    catalogProvider({
      id: "gotoken",
      name: "GoToken 套餐",
      rating: "AAA",
      deprecated: true,
    }),
  ]);

  expect(templates.map((template) => template.providerType)).toEqual([
    "deepseek",
    "bigmodel_coding_plan",
  ]);
});

test("供应商表单下拉使用排序后的模板映射为选项", () => {
  const composable = readFileSync(
    new URL("../app/composables/providerForm.ts", import.meta.url),
    "utf8",
  );

  expect(composable).toContain("selectableProviderTemplates");
  expect(composable).toContain(".map(providerTemplateOption)");
  expect(composable).toContain("providerTemplateChoices.value[0]");
});
