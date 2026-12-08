import { useNotification } from "@stellar/ui";
import type {
  BootstrapState,
  CatalogLanguageModelResponse,
  CodexSettings,
  RelayEndpoint,
} from "~/types/relay";
import {
  catalogLanguageModel,
  codexConnectionFor,
  managementBaseUrl,
  normalizeBaseUrl,
  type CodexConnectionDraft,
} from "~/utils/agent/connections";
import { groupEndpointModels } from "~/utils/model/endpoints";
import { modelCatalogEntry, useModelCatalog } from "~/stores/modelCatalog";
import {
  codexSettingsPayload,
  copyCodexSettings,
  createCodexSettingsDraft,
  type AgentSettingsSaveRequest,
} from "~/utils/agent/settings";
import { normalizeReasoningEffort } from "~/utils/model/reasoning";

type AgentSettingsOptions = {
  bootstrap: Readonly<Ref<BootstrapState | null>>;
  endpoints: Readonly<Ref<RelayEndpoint[]>>;
  settings: Readonly<Ref<CodexSettings | null>>;
  reloadSettings: () => Promise<void>;
  save: (request: AgentSettingsSaveRequest) => Promise<unknown>;
};

export function validatePrelayModelSelection(
  status: ReturnType<typeof useModelCatalog>["status"]["value"],
  selectedModel: string,
  endpointModelIds: string[],
  reasoningEffort = "",
) {
  if (status !== "ready") return "模型目录尚未加载完成，请稍后重试。";
  const model = modelCatalogEntry(selectedModel);
  if (
    !selectedModel ||
    !endpointModelIds.includes(selectedModel) ||
    !model ||
    !("reasoning_efforts" in model)
  ) {
    return "接入点包含目录外模型，无法保存。";
  }
  if (
    reasoningEffort.trim() !== "" &&
    !model.reasoning_efforts?.includes(reasoningEffort)
  ) {
    return "当前模型不支持所选推理强度，无法保存。";
  }
  return null;
}

export async function saveWithAgentValidation(options: {
  kind: "prelay" | null;
  status: ReturnType<typeof useModelCatalog>["status"]["value"];
  selectedModel: string;
  endpointModelIds: string[];
  reasoningEffort?: string;
  save: () => Promise<void>;
}) {
  if (options.kind === "prelay") {
    const validationError = validatePrelayModelSelection(
      options.status,
      options.selectedModel,
      options.endpointModelIds,
      options.reasoningEffort,
    );
    if (
      validationError ||
      options.endpointModelIds.some(
        (modelId) => !catalogLanguageModel(modelCatalogEntry(modelId)),
      )
    ) {
      return validationError ?? "接入点包含目录外模型，无法保存。";
    }
  }
  await options.save();
  return null;
}

export function useAgentSettings(options: AgentSettingsOptions) {
  const notifications = useNotification();
  const { status: catalogStatus } = useModelCatalog();
  const configuration = reactive(createCodexSettingsDraft());
  const draft = reactive(createCodexSettingsDraft());
  const showSettings = ref(false);
  const selectedEndpoint = computed(() =>
    options.endpoints.value.find(
      (endpoint) => endpoint.id === draft.endpoint,
    ),
  );
  function endpointOptionsForClient() {
    const endpointOptions = options.endpoints.value.map((endpoint) => ({
      value: endpoint.id,
      label: endpoint.name,
      modelCount: `${groupEndpointModels(endpoint.models).length} 个模型`,
    }));
    return endpointOptions;
  }
  const endpointOptions = computed(() => endpointOptionsForClient());
  const modelOptions = computed(() =>
    groupEndpointModels(selectedEndpoint.value?.models ?? [])
      .map((group) => catalogLanguageModel(group.catalogModel))
      .filter((model): model is CatalogLanguageModelResponse => Boolean(model))
      .map((model) => ({
        value: model.id,
        label: model.display_name,
        catalogModel: model,
      })),
  );
  const dirty = computed(
    () => JSON.stringify(draft) !== JSON.stringify(configuration),
  );

  function normalizeDraftReasoning() {
    const selected = modelOptions.value.find(
      (option) => option.value === draft.model,
    )?.catalogModel;
    if (selected && "reasoning_efforts" in selected) {
      draft.reasoningEffort = normalizeReasoningEffort(
        draft.reasoningEffort,
        selected,
      );
    }
  }

  watch(
    [() => draft.endpoint, () => draft.model, modelOptions],
    normalizeDraftReasoning,
  );

  function open(installed: boolean) {
    if (!installed) return;
    copyCodexSettings(configuration, draft);
    showSettings.value = true;
  }

  function close() {
    showSettings.value = false;
  }

  function discard() {
    copyCodexSettings(configuration, draft);
    close();
  }

  function codexConnection(): CodexConnectionDraft | null {
    const endpoint = selectedEndpoint.value;
    const relayUrl = options.bootstrap.value?.relay_url;
    if (!endpoint || !relayUrl) return null;
    return codexConnectionFor(endpoint, relayUrl);
  }

  async function save() {
    const connection = codexConnection();
    const request: AgentSettingsSaveRequest = {
      settings: codexSettingsPayload(draft),
      connection: connection ? { ...connection } : null,
    };
    let savedByValidation = false;
    if (connection?.kind === "prelay") {
      const modelIds = (
        connection as Extract<CodexConnectionDraft, { kind: "prelay" }>
      ).models.map((model) => model.id);
      const validationError = await saveWithAgentValidation({
        kind: "prelay",
        status: catalogStatus.value,
        selectedModel: draft.model,
        endpointModelIds: modelIds,
        reasoningEffort: draft.reasoningEffort,
        save: async () => {
          await options.save(request);
          savedByValidation = true;
        },
      });
      if (validationError) {
        notifications.error(validationError, {
          title: "无法保存智能体设置",
        });
        return false;
      }
    }
    if (!savedByValidation) await options.save(request);
    copyCodexSettings(draft, configuration);
    close();
    notifications.success("设置已保存");
    void options.reloadSettings();
  }

  function hydrate(value: CodexSettings) {
    const managementUrl = options.bootstrap.value?.relay_url
      ? managementBaseUrl(options.bootstrap.value.relay_url)
      : null;
    const { endpointName, baseUrl, features, ...settings } = value;
    Object.assign(configuration, settings);
    configuration.features = { ...configuration.features, ...features };
    const endpoint =
      managementUrl && baseUrl && normalizeBaseUrl(baseUrl) === managementUrl
        ? options.endpoints.value.find((item) => item.name === endpointName)
        : undefined;
    configuration.endpoint = endpoint?.id ?? "";
    copyCodexSettings(configuration, draft);
  }

  watch(
    [
      () => options.settings.value,
      () => options.endpoints.value,
      () => options.bootstrap.value?.relay_url,
    ],
    ([settings]) => {
      if (settings) hydrate(settings);
    },
    { immediate: true },
  );

  return {
    configuration,
    dirty,
    discard,
    draft,
    endpointOptions,
    modelOptions,
    open,
    save,
    showSettings,
    close,
  };
}
