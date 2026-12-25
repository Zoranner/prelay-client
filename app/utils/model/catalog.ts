export type CatalogModelKind = "language" | "image";

type CatalogModelView = {
  id: string;
  vendor_id?: string | null;
  display_name: string;
  description: string | null;
};

type CatalogLanguageModelView = CatalogModelView & {
  context_window?: number | null;
  reasoning_efforts?: readonly string[] | null;
  input_modalities?: readonly string[] | null;
};

type CatalogImageModelView = CatalogModelView & {
  input_modalities?: readonly string[] | null;
  output_modalities?: readonly string[] | null;
};

export type CatalogModelSource = {
  language_models: readonly CatalogLanguageModelView[];
  image_generation_models: readonly CatalogImageModelView[];
};

export type CatalogModelRow = {
  key: string;
  kind: CatalogModelKind;
  id: string;
  vendorId: string | null;
  displayName: string;
  description: string | null;
  contextWindow: number | null;
  reasoningEfforts: string[];
  inputModalities: string[];
  outputModalities: string[];
};

const modelNameCollator = new Intl.Collator("zh-CN", {
  numeric: true,
  sensitivity: "base",
});

function modelRow(
  kind: CatalogModelKind,
  model: CatalogModelView,
): CatalogModelRow {
  const language =
    kind === "language" ? (model as CatalogLanguageModelView) : null;
  const image = kind === "image" ? (model as CatalogImageModelView) : null;
  return {
    key: `${kind}:${model.id}`,
    kind,
    id: model.id,
    vendorId: model.vendor_id?.trim() || null,
    displayName: model.display_name.trim() || model.id,
    description: model.description?.trim() || null,
    contextWindow: language?.context_window ?? null,
    reasoningEfforts: [...(language?.reasoning_efforts ?? [])],
    inputModalities: [...((language ?? image)?.input_modalities ?? [])],
    outputModalities: [...(image?.output_modalities ?? [])],
  };
}

export function catalogModelRows(
  catalog: CatalogModelSource,
  kind: CatalogModelKind,
) {
  const rows =
    kind === "language"
      ? catalog.language_models.map((model) => modelRow(kind, model))
      : catalog.image_generation_models.map((model) => modelRow(kind, model));
  return rows.sort(
    (left, right) =>
      modelNameCollator.compare(left.displayName, right.displayName) ||
      modelNameCollator.compare(left.id, right.id),
  );
}

export function filterCatalogModels(rows: CatalogModelRow[], query: string) {
  const keyword = query.trim().toLocaleLowerCase();
  return rows.filter((row) => {
    if (!keyword) return true;
    return [row.displayName, row.id, row.description ?? ""].some((value) =>
      value.toLocaleLowerCase().includes(keyword),
    );
  });
}

export function formatContextWindow(value: number | null | undefined) {
  if (value == null || value <= 0) return "—";
  if (value >= 1_000_000) return `${scaled(value / 1_000_000, 2)}M`;
  if (value >= 1_000) return `${scaled(value / 1_000, 1)}K`;
  return `${value}`;
}

function scaled(value: number, digits: number) {
  return Number(value.toFixed(digits));
}
