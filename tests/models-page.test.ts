import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import {
  catalogModelRows,
  filterCatalogModels,
  formatContextWindow,
} from "../app/utils/model/catalog";
import { modelBrandIcon } from "../app/utils/model/icons";
import {
  modelEmptyState,
  modalityIcon,
  modalityLabel,
  modalitiesTitle,
} from "../app/utils/model/display";
import { reasoningEffortLabel } from "../app/utils/model/reasoning";

const source = (path: string) =>
  readFileSync(new URL(`../app/${path}`, import.meta.url), "utf8");

const catalog = {
  language_models: [
    {
      id: "chat-model",
      vendor_id: "openai",
      display_name: "Chat Model",
      description: "General chat",
      context_window: 272000,
      reasoning_efforts: ["low", "medium", "high"],
      input_modalities: ["text", "image"],
    },
    {
      id: "alpha-model",
      vendor_id: "deepseek",
      display_name: "Alpha Model",
      description: null,
      context_window: 128000,
      reasoning_efforts: ["low", "high"],
      input_modalities: ["text"],
    },
    {
      id: "blank-name",
      display_name: " ",
      description: null,
      context_window: null,
    },
  ],
  image_generation_models: [
    {
      id: "zeta-image",
      vendor_id: "openai",
      display_name: "Zeta Image",
      description: "Draws zeta images",
      input_modalities: ["text"],
      output_modalities: ["image"],
    },
    {
      id: "image-model",
      vendor_id: "openai",
      display_name: "Image Model",
      description: "Draws images",
      input_modalities: ["text"],
      output_modalities: ["image"],
    },
  ],
};

test("侧栏提供模型入口", () => {
  const shell = source("components/dashboard/frame/Shell.vue");

  expect(shell).toContain('label: "模型"');
  expect(shell).toContain('path: "/models"');
  expect(shell).toContain('icon: "ph:cube"');
});

test("模型目录按语言与图像分别生成行并按名称排序", () => {
  const languageRows = catalogModelRows(catalog, "language");
  const imageRows = catalogModelRows(catalog, "image");

  expect(languageRows.map((row) => row.id)).toEqual([
    "alpha-model",
    "blank-name",
    "chat-model",
  ]);
  expect(languageRows[0]).toMatchObject({
    key: "language:alpha-model",
    kind: "language",
    vendorId: "deepseek",
    displayName: "Alpha Model",
    description: null,
    contextWindow: 128000,
  });
  expect(languageRows[1]).toMatchObject({
    kind: "language",
    displayName: "blank-name",
  });
  expect(languageRows[2]).toMatchObject({
    key: "language:chat-model",
    vendorId: "openai",
    displayName: "Chat Model",
    description: "General chat",
    contextWindow: 272000,
    reasoningEfforts: ["low", "medium", "high"],
    inputModalities: ["text", "image"],
    outputModalities: [],
  });
  expect(imageRows.map((row) => row.id)).toEqual(["image-model", "zeta-image"]);
  expect(imageRows[0]).toMatchObject({
    key: "image:image-model",
    kind: "image",
    vendorId: "openai",
    displayName: "Image Model",
    description: "Draws images",
    contextWindow: null,
    inputModalities: ["text"],
    outputModalities: ["image"],
  });
});

test("模型搜索在各自分类内匹配名称、ID 与描述", () => {
  const languageRows = catalogModelRows(catalog, "language");
  const imageRows = catalogModelRows(catalog, "image");

  expect(
    filterCatalogModels(languageRows, "alpha").map((row) => row.id),
  ).toEqual(["alpha-model"]);
  expect(filterCatalogModels(imageRows, "draws").map((row) => row.id)).toEqual([
    "image-model",
    "zeta-image",
  ]);
  expect(
    filterCatalogModels(languageRows, "chat-model").map((row) => row.id),
  ).toEqual(["chat-model"]);
  expect(filterCatalogModels(languageRows, "missing")).toEqual([]);
});

test("上下文窗口按紧凑单位展示且缺省显示占位符", () => {
  expect(formatContextWindow(1_000_000)).toBe("1M");
  expect(formatContextWindow(1_048_576)).toBe("1.05M");
  expect(formatContextWindow(1_050_000)).toBe("1.05M");
  expect(formatContextWindow(272_000)).toBe("272K");
  expect(formatContextWindow(512)).toBe("512");
  expect(formatContextWindow(null)).toBe("—");
});

test("推理档位使用现有中文标签", () => {
  expect(reasoningEffortLabel("low")).toBe("低");
  expect(reasoningEffortLabel("xhigh")).toBe("很高");
  expect(reasoningEffortLabel("custom")).toBe("custom");
});

test("模型按厂商匹配名称前图标", () => {
  expect(
    modelBrandIcon({
      vendorId: "deepseek",
      id: "gpt-6-luna",
      displayName: "GPT-6 Luna",
    }),
  ).toContain("deepseek.svg");
  expect(
    modelBrandIcon({
      vendorId: "unknown",
      id: "gpt-6-luna",
      displayName: "GPT-6 Luna",
    }),
  ).toBeNull();
  expect(
    modelBrandIcon({ id: "gpt-6-luna", displayName: "GPT-6 Luna" }),
  ).toContain("openai.svg");
  expect(
    modelBrandIcon({
      vendorId: "anthropic",
      id: "claude-opus-5-6",
      displayName: "Claude Opus 5.6",
    }),
  ).toContain("anthropic.svg");
  expect(
    modelBrandIcon({ id: "deepseek-flash", displayName: "DeepSeek Flash" }),
  ).toContain("deepseek.svg");
  expect(
    modelBrandIcon({ id: "qwen4-max", displayName: "Qwen4 Max" }),
  ).toContain("qwen.svg");
  expect(
    modelBrandIcon({ id: "k3.1-pro", displayName: "Kimi K3.1 Pro" }),
  ).toContain("kimi.svg");
  expect(modelBrandIcon({ id: "glm-5.4", displayName: "GLM 5.4" })).toContain(
    "zhipu.svg",
  );
  expect(
    modelBrandIcon({ id: "MiniMax-M4", displayName: "MiniMax M4" }),
  ).toContain("minimax.svg");
  expect(
    modelBrandIcon({ id: "unknown", displayName: "Unknown Model" }),
  ).toBeNull();
});

test("模型页保留两个分类、右侧搜索、刷新和模态图标", () => {
  const page = source("pages/models.vue");
  const table = source("components/models/CatalogTable.vue");
  const icons = source("components/models/ModalityIcons.vue");
  const display = source("utils/model/display.ts");

  expect(page).toContain("useModelCatalog");
  expect(page).toContain("loadModelCatalogRequest");
  expect(page).toContain("catalogModelRows");
  expect(page).toContain("filterCatalogModels");
  expect(page).toContain("modelEmptyState");
  expect(page).toContain("ModelCatalogTable");
  expect(page).toContain("RadioGroup");
  expect(page).toContain("SearchInput");
  expect(page).toContain("Button");
  expect(table).toContain("EmptyState");
  expect(page).toContain("label: `语言 ${languageRows.value.length}`");
  expect(page).toContain("label: `图像 ${imageRows.value.length}`");
  expect(page).toMatch(
    /value: "language",\s+icon: "ph:chat-circle-text",\s+label: `语言/,
  );
  expect(page).toMatch(/value: "image",\s+icon: "ph:image",\s+label: `图像/);
  expect(page).not.toContain("共 {{ tableRows.length }} 个模型");
  expect(page).not.toContain("models-count");
  expect(page).toContain("#header-actions");
  expect(page).toContain('icon="ph:arrows-clockwise"');
  expect(page).toContain('semantic="primary"');
  expect(page).toContain("catalog_models_get");
  expect(page).toContain("margin-left: auto");
  expect(display).toContain("languageColumns");
  expect(display).toContain("imageColumns");
  expect(display.match(/title: "模型", width: 184/g)).toHaveLength(2);
  expect(display).not.toContain("width: 220");
  expect(display).not.toContain("最大上下文");
  expect(display).toContain('title: "推理档位"');
  expect(display).toContain('title: "输入模态"');
  expect(display).toContain('title: "输出模态"');
  expect(table).toContain("TagGroup");
  expect(display).toContain("reasoningEffortLabel");
  expect(table).toContain("Icon");
  expect(display).toContain("modalityIcon");
  expect(table).toContain("modelBrandIcon");
  expect(table).toContain("models-name__brand");
  expect(icons).toContain('class="models-modalities"');
  expect(display).toContain("ph:text-aa");
  expect(page).toContain("ph:image");
  expect(display).toContain("ph:speaker-high");
  expect(display).toContain("ph:video");
  expect(icons).toContain(":aria-label");
  expect(table).toContain("kind === 'language'");
  expect(page).not.toContain("全部");
  expect(table).not.toContain("cell-kind");
  expect(page).not.toContain("目录供应商");
  expect(table).not.toContain("cell-providers");
  expect(page).toContain('title="模型"');
});

test("模型空状态按加载失败和搜索条件区分提示", () => {
  expect(modelEmptyState(true, "")).toEqual({
    icon: "ph:warning-circle",
    title: "无法加载模型目录",
    description: "管理服务没有返回模型目录，请检查连接后重试",
  });
  expect(modelEmptyState(false, "gpt")).toEqual({
    icon: "ph:magnifying-glass",
    title: "没有匹配的模型",
    description: "换个关键词或模型类型再试",
  });
  expect(modelEmptyState(false, "")).toEqual({
    icon: "ph:tray",
    title: "当前分类暂无模型",
    description: "服务端模型目录尚未配置这一类型的模型",
  });
});

test("模态标签和图标覆盖已知类型并回退未知类型", () => {
  expect(modalityLabel("text")).toBe("文本");
  expect(modalityLabel("unknown")).toBe("unknown");
  expect(modalityIcon("image")).toBe("ph:image");
  expect(modalityIcon("unknown")).toBe("ph:question");
  expect(modalitiesTitle(["text", "audio"])).toBe("文本、音频");
  expect(modalitiesTitle([])).toBeUndefined();
});

test("输入和输出模态统一使用图标展示", () => {
  const table = source("components/models/CatalogTable.vue");
  const icons = source("components/models/ModalityIcons.vue");

  expect(table).toContain(
    '<ModelModalityIcons :values="row.inputModalities" />',
  );
  expect(table).toContain(
    '<ModelModalityIcons :values="row.outputModalities" />',
  );
  expect(table).not.toContain("modalityText");
  expect(icons).toContain('v-for="modality in values"');
  expect(icons).toContain(':icon="modalityIcon(modality)"');
  expect(icons).toContain(':aria-label="modalityLabel(modality)"');
  expect(icons).toContain(':title="modalitiesTitle(values)"');
});

test("最右侧描述列在单元格内截断并显示省略号", () => {
  const table = source("components/models/CatalogTable.vue");
  const css = source("components/models/CatalogTable.css");

  expect(table.match(/class="models-description"/g)).toHaveLength(1);
  const ruleStart = css.indexOf(".models-description {");
  expect(ruleStart).toBeGreaterThan(-1);
  const rule = css.slice(ruleStart, css.indexOf("}", ruleStart));
  expect(rule).toContain("display: block");
  expect(rule).toContain("overflow: hidden");
  expect(rule).toContain("text-overflow: ellipsis");
  expect(rule).toContain("white-space: nowrap");
});
