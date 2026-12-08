<script setup lang="ts">
import type {
  BootstrapState,
  CatalogProvider,
  IdentityDirectoryEntry,
  Provider,
  UpstreamProtocol,
} from "~/types/relay";
import type { ProviderQuotaResponse } from "~/types/quota";
import type { ProviderFormPayload } from "~/composables/providerForm";
import { useProviderSharing } from "~/composables/providerSharing";
import { useRelayStore } from "~/stores/relay";
import { isOwnProvider } from "~/utils/provider/ownership";
import { type ProviderOperationResult } from "~/utils/provider/operations";
import { Button, Drawer, useConfirm, useNotification } from "@stellar/ui";
import ProviderForm from "~/components/providers/Form.vue";
import ProviderList from "~/components/providers/List.vue";
import ProviderSharingDrawer from "~/components/providers/sharing/Drawer.vue";
import PanelSection from "~/components/shell/layout/PanelSection.vue";

const { pending, invokeCommand } = useRelayCommand();
const { confirm: confirmAction } = useConfirm();
const notifications = useNotification();
const workspaceExit = useWorkspaceExitGuard();
const { bootstrap, setBootstrap } = useRelayStore();
const providers = ref<Provider[]>([]);
const quotaByProvider = ref<Record<string, ProviderQuotaResponse>>({});
const loadingQuotas = ref(false);
const catalogProviders = ref<CatalogProvider[]>([]);
const editingProvider = ref<Provider | null>(null);
const showForm = ref(false);
const loadingProviders = ref(false);
const pingStates = ref<Record<string, ProviderPingState>>({});
const identities = ref<IdentityDirectoryEntry[]>([]);
const formDirty = ref(false);
let exitRegistration: ReturnType<typeof workspaceExit.register> | undefined;
const {
  close: closeProviderSharing,
  failed: sharingFailed,
  loading: loadingSharing,
  open: openProviderSharing,
  provider: sharingProvider,
  save: saveSharing,
  saving: savingSharing,
  sharing,
  visible: showSharing,
} = useProviderSharing({
  providers,
  identities,
  loadProviders,
});

type ProviderPingState = {
  checking: boolean;
  ok?: boolean;
  latencyMs?: number | null;
};

const currentIdentityId = computed(() => bootstrap.value?.identity_id ?? "");

// 目录条目已弃用：现有模型继续可用，但配置只读且不能分享，只能删除。
// 目录数据缺失时也按不可编辑处理，避免旧缓存下误改。
const editingRetired = computed(
  () =>
    Boolean(editingProvider.value) &&
    (editingProvider.value?.deprecated === true ||
      !catalogProviders.value.some(
        (provider) => provider.id === editingProvider.value?.provider_type,
      )),
);

async function loadProviders() {
  loadingProviders.value = true;
  try {
    const [
      availableProviders,
      availableCatalogProviders,
      directory,
      bootstrapState,
    ] = await Promise.all([
      invokeCommand<Provider[]>("providers_list"),
      invokeCommand<CatalogProvider[]>("catalog_providers_list"),
      invokeCommand<IdentityDirectoryEntry[]>("identity_directory_list").catch(
        () => [],
      ),
      bootstrap.value
        ? Promise.resolve(bootstrap.value)
        : invokeCommand<BootstrapState>("bootstrap").catch(() => null),
    ]);
    providers.value = availableProviders;
    catalogProviders.value = availableCatalogProviders;
    identities.value = directory;
    if (bootstrapState) setBootstrap(bootstrapState);
    pingStates.value = Object.fromEntries(
      providers.value.map((provider) => [provider.id, { checking: false }]),
    );
    void loadQuotas();
    void Promise.all(providers.value.map(pingProvider));
  } catch {
    // The command composable exposes the error to this view.
  } finally {
    loadingProviders.value = false;
  }
}

async function loadQuotas() {
  loadingQuotas.value = true;
  try {
    const rows =
      await invokeCommand<ProviderQuotaResponse[]>("providers_quotas");
    quotaByProvider.value = Object.fromEntries(
      rows.map((row) => [row.provider_id, row]),
    );
  } catch {
    quotaByProvider.value = {};
  } finally {
    loadingQuotas.value = false;
  }
}

async function pingProvider(provider: Provider) {
  pingStates.value = {
    ...pingStates.value,
    [provider.id]: { checking: true },
  };
  try {
    const result = await invokeCommand<ProviderOperationResult>(
      "providers_ping",
      {
        providerId: provider.id,
      },
    );
    pingStates.value = {
      ...pingStates.value,
      [provider.id]: {
        checking: false,
        ok: result.ok,
        latencyMs: result.latency_ms,
      },
    };
  } catch {
    pingStates.value = {
      ...pingStates.value,
      [provider.id]: { checking: false, ok: false },
    };
  }
}

async function saveProvider(payload: ProviderFormPayload) {
  try {
    await invokeCommand("providers_save", {
      ...(payload.id ? { providerId: payload.id } : {}),
      input: {
        name: payload.name,
        provider_type: payload.provider_type,
        base_url: payload.base_url,
        api_key: payload.api_key,
        capabilities: payload.capabilities,
        models: payload.models,
      },
    });
    showForm.value = false;
    editingProvider.value = null;
    await loadProviders();
    notifications.success("供应商已保存");
  } catch {
    // The command composable exposes the error to this view.
  } finally {
    payload.api_key = "";
  }
}

async function deleteProvider(provider: Provider) {
  const confirmed = await confirmAction({
    title: "删除供应商",
    message: `供应商“${provider.name}”将被删除。`,
    description: "该供应商的模型配置会一并删除，且无法恢复。",
    confirmText: "删除",
    danger: true,
  });
  if (!confirmed) return;
  try {
    await invokeCommand("providers_delete", { providerId: provider.id });
    await loadProviders();
    notifications.success("供应商已删除");
  } catch {
    // The command composable exposes the error to this view.
  }
}

function testProtocolFromForm(input: {
  provider_type: string;
  base_url: string;
  api_key: string;
  protocol?: UpstreamProtocol;
  model?: string;
}) {
  return invokeCommand<ProviderOperationResult>("providers_test_protocol", {
    input,
  });
}

async function editProvider(provider: Provider) {
  formDirty.value = false;
  try {
    editingProvider.value = await invokeCommand<Provider>("providers_get", {
      providerId: provider.id,
    });
  } catch {
    // The command composable exposes the error to this view.
    return;
  }
  showForm.value = true;
}

function newProvider() {
  formDirty.value = false;
  editingProvider.value = null;
  showForm.value = true;
}

function closeFormImmediately() {
  formDirty.value = false;
  showForm.value = false;
  editingProvider.value = null;
}

function requestCloseForm() {
  if (exitRegistration) void exitRegistration.requestExit();
  else closeFormImmediately();
}

function updateFormVisibility(visible: boolean) {
  if (visible) showForm.value = true;
  else requestCloseForm();
}

watch(showForm, (visible) => {
  if (!visible) {
    exitRegistration?.unregister();
    exitRegistration = undefined;
    return;
  }
  exitRegistration = workspaceExit.register({
    close: closeFormImmediately,
    state: () =>
      pending.value ? "blocked" : formDirty.value ? "discard" : "allow",
  });
});

onBeforeUnmount(() => exitRegistration?.unregister());

onMounted(loadProviders);
</script>

<template>
  <main class="page-dashboard">
    <PanelSection title="供应商">
      <template #header-actions>
        <Button :disabled="loadingProviders" @click="loadProviders">
          {{ loadingProviders ? "刷新中..." : "刷新" }}
        </Button>
        <Button
          semantic="primary"
          variant="solid"
          icon="ph:plus"
          @click="newProvider"
          >新建供应商</Button
        >
      </template>
      <ProviderList
        :loading="loadingProviders"
        :quota-loading="loadingQuotas"
        :providers="providers"
        :quota-by-provider="quotaByProvider"
        :ping-states="pingStates"
        :current-identity-id="currentIdentityId"
        @edit="editProvider"
        @ping="pingProvider"
        @remove="deleteProvider"
        @share="openProviderSharing"
      />
    </PanelSection>
    <Drawer
      :visible="showForm"
      :title="editingProvider ? '编辑供应商' : '新建供应商'"
      size="xlarge"
      :blocked="pending || formDirty"
      @update:visible="updateFormVisibility"
    >
      <ProviderForm
        :provider="editingProvider"
        :catalog-providers="catalogProviders"
        :pending="pending"
        :can-edit="
          editingProvider
            ? isOwnProvider(editingProvider, currentIdentityId) &&
              !editingRetired
            : true
        "
        :can-test="
          editingProvider
            ? isOwnProvider(editingProvider, currentIdentityId)
            : true
        "
        :retired="editingRetired"
        :test-protocol="testProtocolFromForm"
        @save="saveProvider"
        @dirty-change="formDirty = $event"
        @cancel="requestCloseForm"
      />
      <template #footer>
        <Button @click="requestCloseForm">取消</Button>
        <Button
          form="provider-form"
          type="submit"
          semantic="primary"
          variant="solid"
          :disabled="pending || editingRetired"
        >
          {{ pending ? "保存中..." : "保存" }}
        </Button>
      </template>
    </Drawer>
    <ProviderSharingDrawer
      v-model:visible="showSharing"
      :provider="sharingProvider"
      :sharing="sharing"
      :identities="identities"
      :pending="savingSharing"
      :loading="loadingSharing"
      :failed="sharingFailed"
      @save-sharing="saveSharing"
      @close="closeProviderSharing"
    />
  </main>
</template>

<style scoped>
.page-dashboard {
  display: flex;
  height: 100%;
  min-height: 0;
  flex-direction: column;
  padding: var(--pr-dashboard-padding);
}
</style>
