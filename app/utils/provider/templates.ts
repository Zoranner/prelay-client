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

/** 下拉展示名称：有评级时附在名称后，避免另起一列。 */
export function providerTemplateLabel(
  template: Pick<ProviderTemplate, "label" | "rating">,
) {
  return template.rating
    ? `${template.label}（${template.rating}）`
    : template.label;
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

export function protocolLabel(protocol: string | null) {
  return protocol === "responses"
    ? "Responses"
    : protocol === "openai" || protocol === "chat_completions"
      ? "Chat Completions"
      : protocol === "images_generations"
        ? "Images Generations"
        : "-";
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
