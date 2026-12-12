<script setup lang="ts">
defineOptions({ name: "EndpointForm" });

import { Alert, Button, EmptyState, Input, useNotification } from "@stellar/ui";
import type { EndpointModel, Provider, RelayEndpoint } from "~/types/relay";
import { errorText, errorTitle } from "~/utils/errors";
import {
  availableEndpointModelsForProvider,
  checkEndpointMapping,
  endpointMappingProblems,
  endpointModelsForProvider,
  groupEndpointModels,
  isSharedProvider,
  moveEndpointMapping,
  modelGroupName,
  normalizeEndpointModelIdentities,
  providerOptionLabel,
  type EndpointModelGroup,
  type EndpointModelLike,
} from "~/utils/model/endpoints";
import {
  modelCatalogLabel,
  modelCatalogProviderModels,
  useModelCatalog,
} from "~/stores/modelCatalog";
import EndpointModelRow from "~/components/endpoints/models/ModelRow.vue";
import EndpointMappingPicker from "~/components/endpoints/models/MappingPicker.vue";
const props = defineProps<{
  endpoint?: RelayEndpoint | null;
  providers: Provider[];
  currentIdentityId?: string | null;
  pending?: boolean;
}>();
const emit = defineEmits<{
  save: [
    payload: {
      id?: string;
      name: string;
      protocol: string;
      models: Array<Pick<EndpointModel, "provider_id" | "upstream_model">>;
    },
  ];
  cancel: [];
  "dirty-change": [dirty: boolean];
}>();
type ModelForm = {
  provider_id: string;
  upstream_model: string;
};
type EndpointModelDraft = Omit<EndpointModel, "model_name"> &
  Pick<EndpointModel, "model_name">;
const name = ref("");
const protocol = ref("openai");
const { status: catalogStatus } = useModelCatalog();
const models = ref<EndpointModelDraft[]>([]);
const newModelForm = ref<ModelForm>(emptyModelForm());
const newProviderForm = ref<ModelForm>(emptyModelForm());
const showAddModel = ref(false);
const activeProviderGroup = ref<string | null>(null);
const notifications = useNotification();
const availableProviders = computed(() =>
  props.providers.filter(
    (provider) => modelCatalogProviderModels(provider.provider_type).length > 0,
  ),
);
const modelGroups = computed(() => groupEndpointModels(models.value));
// 供应商下架模型后，接入点里留下的旧映射会被服务端清单校验拒绝；
// 这里用同一份供应商清单提前标出来，保存前就能看到是哪个模型出问题。
const invalidMappings = computed(() =>
  catalogStatus.value === "ready"
    ? endpointMappingProblems(models.value, props.providers)
    : [],
);
const invalidSummary = computed(() => {
  const issues = new Set(invalidMappings.value.map(({ issue }) => issue));
  if (issues.has("provider_unavailable")) {
    return "该接入点引用了不可用的供应商，请移除或改选后保存。";
  }
  const reasons = [
    issues.has("model_disabled") ? "已禁用" : "",
    issues.has("model_removed") ? "已下架" : "",
  ].filter(Boolean);
  return `该接入点引用了${reasons.join("或")}的模型，请移除或改选后保存。`;
});
const providerOptions = computed(() => [
  { label: "选择供应商", value: "" },
  ...availableProviders.value.map((provider) => ({
    ...providerOptionLabel(provider, props.currentIdentityId),
  })),
]);
let initialDraft = "";
function serializeDraft() {
  return JSON.stringify({
    name: name.value,
    protocol: protocol.value,
    models: models.value,
  });
}
watch(
  () => props.endpoint,
  (current) => {
    name.value = current?.name ?? "";
    protocol.value = current?.protocol ?? "openai";
    models.value = current
      ? normalizeEndpointModelIdentities(
          current.models,
          providerTypeFor,
          modelCatalogProviderModels,
        )
      : [];
    newModelForm.value = emptyModelForm();
    newProviderForm.value = emptyModelForm();
    showAddModel.value = false;
    activeProviderGroup.value = null;
    initialDraft = serializeDraft();
    emit("dirty-change", false);
  },
  { immediate: true },
);
watch(serializeDraft, (draft) => emit("dirty-change", draft !== initialDraft));
function emptyModelForm(): ModelForm {
  return { provider_id: "", upstream_model: "" };
}
function modelsForProvider(providerId: string) {
  const provider = availableProviders.value.find(({ id }) => id === providerId);
  return provider ? endpointModelsForProvider(provider) : [];
}

function availableUpstreamModels(
  providerId: string,
  group?: EndpointModelGroup,
) {
  return availableEndpointModelsForProvider(
    modelsForProvider(providerId),
    models.value,
    providerId,
    group?.name,
  );
}

function providerForModel(model: Pick<EndpointModel, "provider_id">) {
  return props.providers.find((provider) => provider.id === model.provider_id);
}

function providerTypeFor(providerId: string) {
  return props.providers.find((provider) => provider.id === providerId)
    ?.provider_type;
}

function upstreamModelOptions(providerId: string, group?: EndpointModelGroup) {
  const availableModels = availableUpstreamModels(providerId, group);
  return [
    {
      label: providerId
        ? availableModels.length
          ? "选择上游模型"
          : "无可用模型"
        : "先选择供应商",
      value: "",
    },
    ...availableModels.map((model) => ({
      label: model.display_name?.trim() || modelCatalogLabel(model.model_name),
      value: model.model_name,
    })),
  ];
}

function selectProvider(form: ModelForm, group?: EndpointModelGroup) {
  form.upstream_model =
    availableUpstreamModels(form.provider_id, group)[0]?.model_name ?? "";
}

function addMapping(form: ModelForm, fixedModelName?: string) {
  const upstreamModel = form.upstream_model.trim();
  const failure = checkEndpointMapping({
    providerId: form.provider_id,
    upstreamModel,
    providerModels: modelsForProvider(form.provider_id),
    endpointModels: models.value,
    fixedModelName,
  });
  if (failure) {
    notifications.error(
      errorText({
        code: failure.code,
        message: "",
        details: failure.details,
      }),
      { title: errorTitle(failure) },
    );
    return false;
  }
  models.value.push({
    model_name: fixedModelName ?? upstreamModel,
    provider_id: form.provider_id,
    upstream_model: upstreamModel,
  });
  return true;
}

function addModel() {
  if (addMapping(newModelForm.value)) {
    newModelForm.value = emptyModelForm();
    showAddModel.value = false;
  }
}

function addProvider(groupName: string) {
  if (addMapping(newProviderForm.value, groupName)) {
    newProviderForm.value = emptyModelForm();
    activeProviderGroup.value = null;
  }
}

function setModelPopover(open: boolean) {
  showAddModel.value = open;
  activeProviderGroup.value = null;
  if (!open) newModelForm.value = emptyModelForm();
}

function setProviderPopover(groupName: string, open: boolean) {
  activeProviderGroup.value = open ? groupName : null;
  showAddModel.value = false;
  newModelForm.value = emptyModelForm();
  newProviderForm.value = emptyModelForm();
}

function removeModel(index: number) {
  models.value.splice(index, 1);
}

function mappingLabel(model: EndpointModelLike) {
  return model.display_name?.trim() || modelCatalogLabel(modelGroupName(model));
}

function issueFor(model: EndpointModelLike) {
  return (
    invalidMappings.value.find((problem) => problem.model === model)?.issue ??
    null
  );
}

function mappingPosition(group: EndpointModelGroup, index: number) {
  return group.mappings.findIndex((mapping) => mapping.index === index);
}

function moveMapping(index: number, delta: number) {
  models.value = moveEndpointMapping(models.value, index, delta);
}

function submit() {
  if (!name.value.trim()) {
    notifications.error("请填写接入点名称。", { title: "接入点配置不完整" });
    return;
  }
  if (!models.value.length) {
    notifications.error("请至少新增一个模型。", { title: "接入点配置不完整" });
    return;
  }
  if (invalidMappings.value.length) {
    notifications.error(invalidSummary.value, {
      title: "无法保存接入点",
    });
    return;
  }
  emit("save", {
    ...(props.endpoint ? { id: props.endpoint.id } : {}),
    name: name.value.trim(),
    protocol: protocol.value,
    models: models.value.map(({ provider_id, upstream_model }) => ({
      provider_id,
      upstream_model,
    })),
  });
}
</script>

<template>
  <form id="endpoint-form" class="endpoint-form" @submit.prevent="submit">
    <section class="form-section">
      <h3>接入点配置</h3>
      <Input v-model="name" label="名称" placeholder="Codex" />
    </section>
    <section class="form-section">
      <div class="section-header">
        <h3>模型列表</h3>
        <div class="section-header__actions">
          <span>{{ modelGroups.length }} 个</span>
          <EndpointMappingPicker
            :open="showAddModel"
            title="添加模型"
            v-model:provider-id="newModelForm.provider_id"
            v-model:upstream-model="newModelForm.upstream_model"
            :provider-options="providerOptions"
            :upstream-options="upstreamModelOptions(newModelForm.provider_id)"
            :upstream-disabled="
              !modelsForProvider(newModelForm.provider_id).length
            "
            :pending="pending"
            @update:open="setModelPopover"
            @select-provider="selectProvider(newModelForm)"
            @confirm="addModel"
          >
            <Button
              size="small"
              type="button"
              semantic="primary"
              variant="solid"
              icon="ph:plus"
              >添加</Button
            >
          </EndpointMappingPicker>
        </div>
      </div>
      <Alert
        v-if="invalidMappings.length"
        semantic="error"
        icon="ph:warning-circle"
      >
        {{ invalidSummary }}
      </Alert>
      <div class="model-list">
        <div v-for="group in modelGroups" :key="group.name" class="model-group">
          <div class="model-group__header">
            <code :title="group.name">{{ group.displayName }}</code>
            <div class="model-group__actions">
              <small>{{ group.mappings.length }} 个供应商</small>
              <EndpointMappingPicker
                :open="activeProviderGroup === group.name"
                title="新建供应商"
                v-model:provider-id="newProviderForm.provider_id"
                v-model:upstream-model="newProviderForm.upstream_model"
                :provider-options="providerOptions"
                :upstream-options="
                  upstreamModelOptions(newProviderForm.provider_id, group)
                "
                :upstream-disabled="
                  !availableUpstreamModels(newProviderForm.provider_id, group)
                    .length
                "
                :pending="pending"
                @update:open="setProviderPopover(group.name, $event)"
                @select-provider="selectProvider(newProviderForm, group)"
                @confirm="addProvider(group.name)"
              >
                <Button size="small" type="button" icon="ph:plus">
                  新增
                </Button>
              </EndpointMappingPicker>
            </div>
          </div>
          <EndpointModelRow
            v-for="mapping in group.mappings"
            :key="
              mapping.model.id ??
              `${mapping.model.provider_id}-${mapping.model.upstream_model}-${mapping.index}`
            "
            :provider="providerForModel(mapping.model)?.name ?? '已删除供应商'"
            :shared="
              isSharedProvider(
                providerForModel(mapping.model),
                currentIdentityId,
              )
            "
            :model="mappingLabel(mapping.model)"
            :issue="issueFor(mapping.model)"
            :can-move-up="mappingPosition(group, mapping.index) > 0"
            :can-move-down="
              mappingPosition(group, mapping.index) < group.mappings.length - 1
            "
            @move="moveMapping(mapping.index, $event)"
            @remove="removeModel(mapping.index)"
          />
        </div>
        <EmptyState
          v-if="!models.length"
          size="small"
          icon="ph:tray"
          title="暂无模型"
        />
      </div>
    </section>
  </form>
</template>

<style scoped>
.endpoint-form,
.form-section,
.model-list,
.model-group {
  display: grid;
  gap: var(--spacing-lg);
}
.endpoint-form {
  padding: var(--spacing-lg);
}
.form-section {
  margin: 0;
}
.form-section h3,
.form-section p {
  margin: 0;
  color: var(--st-text-primary);
  font-size: 15px;
}
.section-header,
.model-row,
.model-group__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--spacing-md);
}
.section-header__actions,
.model-group__actions {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
}
.section-header span,
.model-group__header small {
  color: var(--st-text-secondary);
}
.model-list {
  gap: var(--spacing-sm);
}
.model-group {
  gap: 0;
  border: 1px solid var(--st-border);
  border-radius: var(--radius-md);
  padding: var(--spacing-md);
}
.model-group__header {
  min-width: 0;
  margin-bottom: var(--spacing-sm);
}
.model-group__header code {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.model-row {
  min-width: 0;
  padding: var(--spacing-sm) 0 var(--spacing-sm) var(--spacing-md);
  border-top: 1px solid var(--st-border-divider);
}
</style>
