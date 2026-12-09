import type {
  CatalogProvider,
  ProviderRating,
  UpstreamProtocol,
} from "~/types/relay";

export type ProviderTemplate = {
  value: string;
  label: string;
  rating: ProviderRating | null;
  providerType: string;
  baseUrl: string;
  protocols: UpstreamProtocol[];
  protocolBaseUrls: Partial<Record<UpstreamProtocol, string>>;
  languageModels: string[];
  imageGenerationModels: string[];
  models: string[];
  deprecated: boolean;
  custom?: boolean;
};

export function providerTemplates(catalogProviders: CatalogProvider[]) {
  return catalogProviders.map(catalogProviderTemplate);
}

export function providerTemplateForType(
  providerType: string,
  catalogProviders: CatalogProvider[] = [],
) {
  return providerTemplates(catalogProviders).find(
    (item) => item.providerType === providerType,
  );
}

/** 评级标签配色：档位越高越靠近成功色，A 档保持中性。 */
const ratingTagStyles = {
  AAA: { tagSemantic: "success" },
  AA: { tagSemantic: "info" },
  A: { tagPalette: "gray" },
  B: { tagSemantic: "warning" },
  C: { tagSemantic: "error" },
} as const;

const ratingOrder: Record<ProviderRating, number> = {
  AAA: 0,
  AA: 1,
  A: 2,
  B: 3,
  C: 4,
};

/** 评级排序权重：档位从高到低，未评级排在已评级之后。 */
export function providerRatingRank(rating: ProviderRating | null) {
  return rating ? ratingOrder[rating] : Object.keys(ratingOrder).length;
}

/** 下拉顺序：先按评级从高到低，同档按名称首字母。 */
export function compareProviderTemplates(
  left: Pick<ProviderTemplate, "label" | "rating">,
  right: Pick<ProviderTemplate, "label" | "rating">,
) {
  const byRating =
    providerRatingRank(left.rating) - providerRatingRank(right.rating);
  if (byRating !== 0) return byRating;

  return left.label.localeCompare(right.label, "zh-CN", {
    numeric: true,
    sensitivity: "base",
  });
}

/** 表单可用模板：弃用条目仅保留当前正在编辑的供应商，顺序与下拉一致。 */
export function selectableProviderTemplates(
  catalogProviders: CatalogProvider[],
  currentProviderType?: string | null,
) {
  return providerTemplates(catalogProviders)
    .filter(
      (template) =>
        !template.deprecated || template.providerType === currentProviderType,
    )
    .sort(compareProviderTemplates);
}

/** 下拉选项：名称与评级标签分开传，评级不拼进名称文本。 */
export function providerTemplateOption(
  template: Pick<ProviderTemplate, "value" | "label" | "rating">,
) {
  const option = { value: template.value, label: template.label };
  return template.rating
    ? { ...option, tag: template.rating, ...ratingTagStyles[template.rating] }
    : option;
}

export function catalogProviderTemplate(
  provider: CatalogProvider,
): ProviderTemplate {
  const protocolBaseUrls: Partial<Record<UpstreamProtocol, string>> = {};
  for (const entry of provider.protocol_base_urls) {
    const protocol = upstreamProtocol(entry.protocol);
    if (protocol) protocolBaseUrls[protocol] = entry.base_url;
  }

  return {
    value: `catalog:${provider.id}`,
    label: provider.name,
    rating: provider.rating ?? null,
    providerType: provider.id,
    baseUrl: provider.base_url,
    protocols: provider.protocols.flatMap((protocol) => {
      const mapped = upstreamProtocol(protocol);
      return mapped ? [mapped] : [];
    }),
    protocolBaseUrls,
    languageModels: provider.language_models,
    imageGenerationModels: provider.image_generation_models,
    models: [...provider.language_models, ...provider.image_generation_models],
    deprecated: provider.deprecated,
  };
}

export type ProtocolTagPalette = "blue" | "cyan" | "violet" | "amber" | "gray";

const paletteColorVars: Record<ProtocolTagPalette, string> = {
  blue: "var(--st-palette-blue-500)",
  cyan: "var(--st-palette-cyan-500)",
  violet: "var(--st-palette-violet-500)",
  amber: "var(--st-palette-amber-500)",
  gray: "var(--st-palette-gray-500)",
};

export function protocolLabel(protocol: string | null) {
  return protocol === "responses"
    ? "Responses"
    : protocol === "openai" || protocol === "chat_completions"
      ? "Chat Completions"
      : protocol === "images_generations"
        ? "Images Generations"
        : "-";
}

/**
 * 协议图标：对话、智能体、图像生成各用一个实心图标。
 * Responses 只被 Codex 等智能体使用（wire_api = responses），用机器人表示这条专用通道。
 */
export function protocolIcon(protocol: string | null) {
  return protocol === "responses"
    ? "ph:robot-fill"
    : protocol === "openai" || protocol === "chat_completions"
      ? "ph:chat-circle-text-fill"
      : protocol === "images_generations"
        ? "ph:image-fill"
        : "ph:question-fill";
}

/** 协议色只用于徽标右下角的圆形标记，主体保持中性以突出厂商标志。 */
export function protocolIconColor(protocol: string | null) {
  return paletteColorVars[protocolTagPalette(protocol)];
}

export function protocolTagPalette(
  protocol: string | null,
): ProtocolTagPalette {
  return protocol === "responses"
    ? "cyan"
    : protocol === "openai" || protocol === "chat_completions"
      ? "blue"
      : protocol === "images_generations"
        ? "amber"
        : "gray";
}

function upstreamProtocol(protocol: string): UpstreamProtocol | null {
  switch (protocol) {
    case "chat_completions":
      return "openai";
    case "responses":
      return "responses";
    case "images_generations":
      return "images_generations";
    default:
      return null;
  }
}
