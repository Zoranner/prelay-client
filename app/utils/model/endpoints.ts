import type { EndpointModel, Provider } from "~/types/relay";
import type { CatalogModelResponse } from "~/types/relay";
import { modelCatalogEntry, modelCatalogLabel } from "~/stores/modelCatalog";
import { isSharedProvider } from "~/utils/provider/ownership";

export { isSharedProvider };

// 接入点模型按目录模型 id 归组，供应商上游名由服务端按目录映射解析后落在 upstream_model。
export type EndpointModelGroup = {
  name: string;
  displayName: string;
  catalogModel: CatalogModelResponse | undefined;
  mappings: Array<{ model: EndpointModelLike; index: number }>;
};

export type EndpointModelLike = Omit<EndpointModel, "model_name"> &
  Partial<Pick<EndpointModel, "model_name">>;

export type EndpointProviderModelOption = {
  model_name: string;
  display_name: string;
};

export type EndpointProviderOption = {
  label: string;
  value: string;
  /** 由其他身份共享而来，下拉用 trailing 插槽在右侧标记。 */
  shared?: boolean;
};

type ProviderOwnership = Pick<Provider, "owner_identity_id">;

export function providerOptionLabel(
  provider: Pick<Provider, "id" | "name"> & ProviderOwnership,
  identityId: string | null | undefined,
): EndpointProviderOption {
  return {
    label: provider.name || provider.id,
    value: provider.id,
    ...(isSharedProvider(provider, identityId) ? { shared: true } : {}),
  };
}

export function endpointModelsForProvider(provider: Provider) {
  return (provider.models ?? []).map((modelId) => ({
    model_name: modelId,
    display_name: modelCatalogLabel(modelId),
  }));
}

export function availableEndpointModelsForProvider(
  providerModels: EndpointProviderModelOption[],
  endpointModels: EndpointModelLike[],
  providerId: string,
  groupName?: string,
) {
  const usedModelNames = new Set(
    endpointModels
      .filter((model) => model.provider_id === providerId)
      .map((model) => modelGroupName(model)),
  );
  return providerModels.filter(
    (model) =>
      (!groupName || model.model_name === groupName) &&
      !usedModelNames.has(model.model_name),
  );
}

export function groupEndpointModels(
  models: EndpointModelLike[],
): EndpointModelGroup[] {
  const groups = new Map<string, EndpointModelGroup>();
  models.forEach((model, index) => {
    const name = modelGroupName(model);
    const group = groups.get(name) ?? {
      name,
      displayName: model.display_name?.trim() || modelCatalogLabel(name),
      catalogModel: modelCatalogEntry(name),
      mappings: [],
    };
    group.mappings.push({ model, index });
    groups.set(name, group);
  });
  return [...groups.values()];
}

export function modelGroupName(model: EndpointModelLike) {
  return model.model_name?.trim() || model.upstream_model.trim();
}

// 保存接口的 upstream_model 承载模型标识，服务端再换算上游名；
// 编辑回程里的上游名要还原成目录模型 id，否则再保存会被清单校验拒绝。
export function normalizeEndpointModelIdentities<T extends EndpointModelLike>(
  models: readonly T[],
  providerType: (providerId: string) => string | undefined,
  catalogModelsForProvider: (providerType: string) => Array<{ id: string }>,
): T[] {
  return models.map((model) => {
    const providerTypeId = providerType(model.provider_id);
    if (!providerTypeId) return { ...model };
    const catalogModels = catalogModelsForProvider(providerTypeId);
    const storedIdentity = model.model_name?.trim();
    const catalogModel =
      catalogModels.find((candidate) => candidate.id === storedIdentity) ??
      catalogModels.find(
        (candidate) => candidate.id === model.upstream_model.trim(),
      );
    return catalogModel
      ? { ...model, upstream_model: catalogModel.id }
      : { ...model };
  });
}

export function moveEndpointMapping<T extends EndpointModelLike>(
  models: readonly T[],
  index: number,
  delta: number,
): T[] {
  const current = models[index];
  if (!current) {
    return [...models];
  }
  const name = modelGroupName(current);
  const positions = models
    .map((model, position) => (modelGroupName(model) === name ? position : -1))
    .filter((position) => position !== -1);
  const position = positions.indexOf(index);
  const target = position === -1 ? -1 : (positions[position + delta] ?? -1);
  const from = models[index];
  const to = target === -1 ? undefined : models[target];
  if (!from || !to) {
    return [...models];
  }
  const next = [...models];
  next[index] = to;
  next[target] = from;
  return next;
}

export type EndpointMappingCheck = {
  providerId: string;
  upstreamModel: string;
  providerModels: EndpointProviderModelOption[];
  endpointModels: EndpointModelLike[];
  fixedModelName?: string;
};

export type EndpointMappingFailure = {
  code:
    | "endpoint_mapping_incomplete"
    | "endpoint_model_not_in_provider_models"
    | "endpoint_model_mismatch"
    | "endpoint_model_duplicate";
  details?: Record<string, string>;
};

export type EndpointMappingIssue =
  "provider_unavailable" | "model_removed" | "model_disabled";

export type EndpointMappingProvider = Pick<Provider, "id" | "name" | "models">;

export type EndpointMappingProblem = {
  model: EndpointModelLike;
  issue: EndpointMappingIssue;
};

/**
 * 已保存的映射是否还能通过服务端的供应商模型清单校验。
 *
 * 服务端按供应商自己的清单判断接入点模型：供应商下架模型后，留在接入点里的
 * 旧映射会让整次保存被拒绝，且没有任何界面提示。这里用同一份供应商清单提前
 * 找出这些映射，让用户在保存前就能看到并处理。
 */
export function endpointMappingIssue(
  model: EndpointModelLike,
  providers: readonly EndpointMappingProvider[],
): EndpointMappingIssue | null {
  const provider = providers.find(({ id }) => id === model.provider_id);
  if (!provider) {
    return "provider_unavailable";
  }
  // 保存时提交的模型标识和服务端存回的模型 ID 只要有一个还在清单里，
  // 这次保存就不会被清单校验拒绝；两个都不在才算供应商已经下架。
  const identities = [
    model.upstream_model.trim(),
    model.model_name?.trim() ?? "",
  ];
  const providerModels = provider.models ?? [];
  if (identities.some((id) => id && providerModels.includes(id))) {
    return null;
  }
  // 供应商清单里没有这个模型：目录里还在就是被供应商禁用，目录里也没有才是下架。
  return identities.some((id) => id && modelCatalogEntry(id))
    ? "model_disabled"
    : "model_removed";
}

export function endpointMappingProblems(
  models: readonly EndpointModelLike[],
  providers: readonly EndpointMappingProvider[],
): EndpointMappingProblem[] {
  return models.flatMap((model) => {
    const issue = endpointMappingIssue(model, providers);
    return issue ? [{ model, issue }] : [];
  });
}

export function endpointMappingIssueLabel(issue: EndpointMappingIssue) {
  if (issue === "provider_unavailable") return "供应商不可用";
  return issue === "model_disabled" ? "供应商模型未启用" : "模型已下架";
}

export function checkEndpointMapping(
  check: EndpointMappingCheck,
): EndpointMappingFailure | null {
  if (!check.providerId || !check.upstreamModel) {
    return { code: "endpoint_mapping_incomplete" };
  }
  if (
    !check.providerModels.some(
      (model) => model.model_name === check.upstreamModel,
    )
  ) {
    return {
      code: "endpoint_model_not_in_provider_models",
      details: { model: check.upstreamModel },
    };
  }
  if (check.fixedModelName && check.upstreamModel !== check.fixedModelName) {
    return {
      code: "endpoint_model_mismatch",
      details: { model: check.upstreamModel },
    };
  }
  if (
    check.endpointModels.some(
      (mapping) =>
        mapping.provider_id === check.providerId &&
        modelGroupName(mapping) === check.upstreamModel,
    )
  ) {
    return {
      code: "endpoint_model_duplicate",
      details: { model: check.upstreamModel },
    };
  }
  return null;
}
