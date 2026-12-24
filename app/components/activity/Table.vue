<script setup lang="ts">
defineOptions({ name: "ActivityRequestsTable" });

import type { Activity } from "~/types/relay";
import {
  Button,
  EmptyState,
  Icon,
  Modal,
  RadioGroup,
  Select,
  Table,
  Tag,
} from "@stellar/ui";
import { activityErrorText } from "~/utils/errors";
import { modelCatalogLabel } from "~/stores/modelCatalog";
import ProtocolBadge from "~/components/providers/ProtocolBadge.vue";

type RequestTableRow = Activity & Record<string, unknown>;

const props = defineProps<{
  limit: number;
  pending?: boolean;
  requests: Activity[];
}>();
const emit = defineEmits<{
  reload: [];
  "update:limit": [value: number];
}>();

const statusFilter = ref<"all" | "success" | "failed">("all");
const limitOptions = [
  { label: "50 条", value: 50 },
  { label: "100 条", value: 100 },
  { label: "200 条", value: 200 },
];
const statusOptions = [
  { label: "全部", value: "all" },
  { label: "成功", value: "success" },
  { label: "失败", value: "failed" },
];
const requestColumns = [
  { key: "created_at", title: "时间", width: 152, ellipsis: true },
  { key: "endpoint_name", title: "接入点", width: 100, ellipsis: true },
  { key: "model", title: "模型 / 供应商", width: 184 },
  { key: "protocol_in", title: "协议", width: 72 },
  { key: "mode", title: "模式", width: 72, ellipsis: true },
  { key: "status", title: "状态", width: 84, ellipsis: true },
  { key: "input", title: "输入", width: 108 },
  { key: "output", title: "输出", width: 108 },
  { key: "latency", title: "耗时", width: 132 },
];
const visibleRequests = computed(() =>
  statusFilter.value === "all"
    ? props.requests
    : props.requests.filter((row) => row.status === statusFilter.value),
);
const tableRows = computed<RequestTableRow[]>(
  () => visibleRequests.value as RequestTableRow[],
);
const selectedError = ref<Activity | null>(null);
const workspaceExit = useWorkspaceExitGuard();
// 两行 18px 文本加上下内边距与分隔线实测 55px；虚拟滚动用它估算尚未测量的行。
const ACTIVITY_ROW_HEIGHT = 55;
let errorExitRegistration:
  ReturnType<typeof workspaceExit.register> | undefined;
const errorDialogOpen = computed({
  get: () => selectedError.value !== null,
  set: (visible: boolean) => {
    if (!visible) selectedError.value = null;
  },
});

function modelLabel(
  displayName: string | null | undefined,
  modelId: string | null | undefined,
  fallback = "-",
) {
  return (
    displayName?.trim() || modelCatalogLabel(modelId) || modelId || fallback
  );
}

function requestedModelTitle(row: RequestTableRow) {
  return modelLabel(row.model_requested_display_name, row.model_requested);
}

// 模型列只展示请求模型与供应商；供应商自己的上游模型名不在这里重复。
function modelSupplier(row: RequestTableRow) {
  return row.provider_name || "-";
}

function modelTitle(row: RequestTableRow) {
  const requested = requestedModelTitle(row);
  const supplier = modelSupplier(row);
  return supplier !== "-" ? `${requested}\n${supplier}` : requested;
}

function formatMetric(value: number | null, unit = "") {
  return value === null ? "-" : `${value.toLocaleString()}${unit}`;
}

function openError(activity: Activity) {
  selectedError.value = activity;
}

watch(errorDialogOpen, (isOpen) => {
  if (!isOpen) {
    errorExitRegistration?.unregister();
    errorExitRegistration = undefined;
    return;
  }
  errorExitRegistration = workspaceExit.register({
    close: () => {
      selectedError.value = null;
    },
    hasDraft: () => false,
  });
});

onBeforeUnmount(() => errorExitRegistration?.unregister());

function updateLimit(value: string | number | boolean | null) {
  if (typeof value === "number") {
    emit("update:limit", value);
    emit("reload");
  }
}
</script>

<template>
  <div class="activity-table">
    <div class="activity-toolbar">
      <div class="activity-toolbar__controls">
        <RadioGroup
          v-model="statusFilter"
          aria-label="状态筛选"
          :options="statusOptions"
          variant="button"
        />
        <Select
          class="activity-toolbar__limit"
          aria-label="显示条数"
          :model-value="limit"
          :options="limitOptions"
          @update:model-value="updateLimit"
        />
      </div>

      <Table
        class="activity-table__grid"
        :columns="requestColumns"
        :data="tableRows"
        :loading="pending"
        layout="fixed"
        row-key="id"
        fixed-header
        virtual
        :estimated-row-height="ACTIVITY_ROW_HEIGHT"
      >
        <template #empty>
          <EmptyState
            size="small"
            icon="ph:tray"
            title="暂无活动"
            description="当前时间范围内没有调用记录"
          />
        </template>
        <template #cell-endpoint_name="{ row }">
          <span
            class="activity-content-nowrap"
            :title="row.endpoint_name ?? '-'"
            >{{ row.endpoint_name ?? "-" }}</span
          >
        </template>
        <template #cell-model="{ row }">
          <div class="activity-model" :title="modelTitle(row)">
            <span class="activity-model__requested">{{
              requestedModelTitle(row)
            }}</span>
            <span class="activity-model__provider">{{
              modelSupplier(row)
            }}</span>
          </div>
        </template>
        <template #cell-protocol_in="{ row }">
          <ProtocolBadge v-if="row.protocol_in" :protocol="row.protocol_in" />
          <span v-else>-</span>
        </template>
        <template #cell-mode="{ row }">
          {{
            row.is_streaming === null
              ? "-"
              : row.is_streaming
                ? "流式"
                : "非流式"
          }}
        </template>
        <template #cell-status="{ row }">
          <div class="activity-status">
            <Tag
              :semantic="row.status === 'failed' ? 'error' : 'success'"
              size="small"
            >
              {{ row.http_status ?? row.status }}
            </Tag>
            <Button
              v-if="row.status === 'failed'"
              square
              size="tiny"
              variant="text"
              icon="ph:bug"
              aria-label="查看活动错误"
              title="查看活动错误"
              @click="openError(row)"
            />
          </div>
        </template>
        <template #cell-input="{ row }">
          <div class="activity-metric">
            <span class="activity-metric__value">
              <Icon icon="ph:arrow-down-left" />
              {{ formatMetric(row.input_tokens) }}
            </span>
            <span
              class="activity-metric__detail"
              :title="`缓存读 ${formatMetric(row.cache_read_tokens)}`"
            >
              <Icon icon="ph:database" />
              {{ formatMetric(row.cache_read_tokens) }}
            </span>
          </div>
        </template>
        <template #cell-output="{ row }">
          <div class="activity-metric">
            <span class="activity-metric__value">
              <Icon icon="ph:arrow-up-right" />
              {{ formatMetric(row.output_tokens) }}
            </span>
            <span
              class="activity-metric__detail"
              :title="`缓存写 ${formatMetric(row.cache_write_tokens)}`"
            >
              <Icon icon="ph:database" />
              {{ formatMetric(row.cache_write_tokens) }}
            </span>
          </div>
        </template>
        <template #cell-latency="{ row }">
          <div class="activity-metric">
            <span class="activity-metric__value">
              <Icon icon="ph:timer" />
              首 {{ formatMetric(row.first_token_ms, " ms") }}
            </span>
            <span class="activity-metric__detail">
              <Icon icon="ph:clock" />
              总 {{ formatMetric(row.latency_ms, " ms") }}
            </span>
          </div>
        </template>
        <template #cell-created_at="{ row }">
          {{ new Date(row.created_at).toLocaleString() }}
        </template>
      </Table>
    </div>
  </div>

  <Modal
    v-model:visible="errorDialogOpen"
    title="错误详情"
    size="large"
    :show-cancel="false"
    :show-confirm="false"
  >
    <div v-if="selectedError" class="activity-error-detail">
      <dl>
        <div>
          <dt>状态码</dt>
          <dd>{{ selectedError.http_status ?? "-" }}</dd>
        </div>
        <div>
          <dt>错误信息</dt>
          <dd>
            {{
              activityErrorText(selectedError.error_code) ??
              "该活动未返回可识别的错误信息。"
            }}
          </dd>
        </div>
        <div v-if="selectedError.error_code">
          <dt>错误码</dt>
          <dd>{{ selectedError.error_code }}</dd>
        </div>
        <div v-if="selectedError.error_message">
          <dt>诊断详情</dt>
          <dd class="activity-error-detail__message">
            {{ selectedError.error_message }}
          </dd>
        </div>
      </dl>
    </div>
    <template #footer>
      <Button @click="errorDialogOpen = false">关闭</Button>
    </template>
  </Modal>
</template>

<style scoped src="./Table.css"></style>
