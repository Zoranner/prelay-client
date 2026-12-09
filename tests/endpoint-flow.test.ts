import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const endpointPage = readFileSync(
  new URL("../app/pages/endpoints.vue", import.meta.url),
  "utf8",
);
const endpointForm = readFileSync(
  new URL("../app/components/endpoints/Form.vue", import.meta.url),
  "utf8",
);
const endpointList = readFileSync(
  new URL("../app/components/endpoints/List.vue", import.meta.url),
  "utf8",
);
const endpointModelRow = readFileSync(
  new URL("../app/components/endpoints/models/ModelRow.vue", import.meta.url),
  "utf8",
);
const endpointPicker = readFileSync(
  new URL(
    "../app/components/endpoints/models/MappingPicker.vue",
    import.meta.url,
  ),
  "utf8",
);

test("接入点页面提供模型映射和 Token 重置", () => {
  expect(endpointPage).toContain('"endpoints_save"');
  expect(endpointPage).toContain('"endpoints_regenerate_token"');
  expect(endpointPage).not.toContain("https://relay.rd.kim");
  expect(endpointPage).toContain("upstream_model");
  expect(endpointPage).not.toContain("model_name: model_name");
  expect(endpointPage).not.toContain("/proxy");
  expect(endpointPage).toContain("useConfirm");
  expect(endpointPage).toContain('title: "重置 Token"');
  expect(endpointPage).toContain('confirmText: "重置"');
  expect(endpointPage).toContain("danger: true");
  expect(endpointPage).toContain("使用旧 Token 的客户端会立即失效。");
  expect(endpointPage).not.toContain("if (!confirm(`重置“${item.name}”");
  expect(endpointPage).toContain('title: "删除接入点"');
  expect(endpointPage).toContain(
    "使用该接入点的客户端会立即失效，且无法恢复。",
  );
  expect(endpointPage).not.toContain("if (!confirm(`删除接入点“${item.name}”");
});

test("接入点用右侧图标标记共享供应商", () => {
  const endpointModels = readFileSync(
    new URL("../app/utils/model/endpoints.ts", import.meta.url),
    "utf8",
  );
  expect(endpointModels).toContain("isSharedProvider");
  expect(endpointModels).toContain("shared: true");
  expect(endpointModels).not.toContain("共享自");
  expect(endpointModels).not.toContain("只读");
  expect(endpointForm).toContain("isSharedProvider");
  expect(endpointForm).not.toContain("共享自");
  expect(endpointForm).not.toContain("只读");
  expect(endpointPicker).toContain("endpoint-provider-share-icon");
  // 0.4.0 把 icon 包进 leading 容器，旧的 order 位移方案会失效。
  expect(endpointPicker).toContain("#trailing");
  expect(endpointPicker).toContain("ph:share-network");
  expect(endpointPicker).not.toContain("order: 1");
  expect(endpointPicker).toContain('aria-selected="true"');
  expect(endpointPicker).toContain("--st-text-accent");
  expect(endpointModelRow).toContain("ph:share-network");
  expect(endpointModelRow).toContain('title="共享供应商"');
  expect(endpointModelRow).toContain("model-row__name");
  expect(endpointModelRow).toContain("align-items: center");
  expect(endpointModelRow.indexOf("{{ model }}")).toBeLessThan(
    endpointModelRow.indexOf("ph:share-network"),
  );
  expect(endpointForm).toContain("providerOptions");
  expect(endpointPage).toContain(
    ':current-identity-id="bootstrap?.identity_id"',
  );
});

test("接入点引用共享 Provider 时保存 payload 仍只有原始 ID 和上游模型", () => {
  const endpointModels = readFileSync(
    new URL("../app/utils/model/endpoints.ts", import.meta.url),
    "utf8",
  );
  expect(endpointForm).toContain("provider.id");
  expect(endpointModels).toContain("value: provider.id");
  expect(endpointPage).toContain(
    "models: payload.models.map(({ provider_id, upstream_model }) =>",
  );
  expect(endpointPage).not.toContain("owner_display_name");
  expect(endpointPage).not.toContain("api_key");
  expect(endpointPage).not.toContain("read_only");
});

test("接入点重新加载时移除已撤销的共享 Provider，并保留服务端错误", () => {
  expect(endpointPage).toContain('invokeCommand<Provider[]>("providers_list")');
  expect(endpointPage).toContain("await load()");
  expect(endpointPage).toContain("catch {");
  expect(endpointPage).toContain("The command composable exposes the error");
});

test("接入点模型映射只允许选择目录中有模型的供应商", () => {
  expect(endpointForm).toContain("availableProviders");
  expect(endpointForm).toContain(
    "modelCatalogProviderModels(provider.provider_type)",
  );
  expect(endpointForm).toContain("function modelsForProvider");
  expect(endpointForm).toContain("providerOptions");
});

test("接入点不允许自定义对外模型名", () => {
  expect(endpointForm).not.toContain('v-model="newModelForm.model_name"');
  expect(endpointForm).not.toContain('label="对外模型名"');
  expect(endpointForm).not.toContain("model_name: modelName");
  expect(endpointForm).toContain(
    'type EndpointModelDraft = Omit<EndpointModel, "model_name">',
  );
  expect(endpointForm).not.toContain("const modelName =");
});

test("接入点保存不依赖客户端模型目录是否已加载", () => {
  expect(endpointForm).not.toContain("!modelCatalogEntry(upstream_model)");
});

test("接入点模型列表按对外模型分组展示供应商候选", () => {
  expect(endpointForm).toContain("const modelGroups");
  expect(endpointForm).toContain('v-for="group in modelGroups"');
  expect(endpointForm).toContain("group.mappings.length");
  expect(endpointForm).toContain("group.mappings");
  expect(endpointForm).toContain("mapping.model.upstream_model");
});

test("接入点模型从列表上下文新增而非底部统一编辑器", () => {
  expect(endpointPicker).toContain("Popover");
  expect(endpointPicker).toContain("model-popover");
  expect(endpointForm).toContain("添加模型");
  expect(endpointForm).toContain("新建供应商");
  expect(endpointPicker).toContain('align="right"');
  expect(endpointPicker).toContain('size="large"');
  expect(endpointPicker.match(/<template #footer>/g)?.length).toBe(1);
  expect(endpointForm.match(/<EndpointMappingPicker/g)?.length).toBe(2);
  expect(endpointForm).toContain("无可用模型");
  expect(endpointForm).not.toContain("无可用上游模型");
  expect(endpointPicker.match(/确认[\s\S]*?<\/Button/g)?.length).toBe(1);
  expect(endpointForm).not.toContain('class="model-editor"');
  expect(endpointForm).not.toContain('class="add-model-form"');
  expect(endpointForm).not.toContain('class="add-provider-form"');
});

test("接入点模型分组新增供应商时排除已绑定的上游模型", () => {
  expect(endpointForm).toContain("function availableUpstreamModels");
  expect(endpointForm).toContain("availableEndpointModelsForProvider");
  expect(endpointForm).toContain("group?.name");
  expect(endpointForm).toMatch(
    /:upstream-options="\s*upstreamModelOptions\(newProviderForm\.provider_id, group\)\s*"/,
  );
  expect(endpointForm).toContain(
    '@select-provider="selectProvider(newProviderForm, group)"',
  );
  expect(endpointForm).toContain(':provider-options="providerOptions"');
  expect(endpointForm).not.toContain("providerOptionsForGroup");
});

test("接入点模型选择器显式导入并回传选择结果", () => {
  // 目录组件名带路径前缀，缺省解析不到这个标签，模板会静默渲染为空。
  expect(endpointForm).toContain("import EndpointMappingPicker");
  expect(endpointForm).toContain(
    'from "~/components/endpoints/models/MappingPicker.vue"',
  );
  expect(endpointPicker).toContain(':model-value="providerId"');
  expect(endpointPicker).toContain(':model-value="upstreamModel"');
  expect(endpointPicker).toContain("emit('update:providerId', $event)");
  expect(endpointPicker).toContain("emit('update:upstreamModel', $event)");
  expect(endpointPicker).toContain("@change=\"emit('selectProvider')\"");
});

test("供应商下架模型后接入点标出旧映射并阻止无效保存", () => {
  expect(endpointForm).toContain("endpointMappingProblems");
  expect(endpointForm).toContain("const invalidMappings");
  expect(endpointForm).toContain(":issue=");
  // 顶部提示按实际原因生成，禁用与下架不再混为一句“已下架”。
  expect(endpointForm).toContain("invalidSummary");
  expect(endpointForm).toContain('issues.has("model_disabled") ? "已禁用"');
  expect(endpointForm).toContain('issues.has("model_removed") ? "已下架"');
  expect(endpointForm).not.toContain("invalidMappingSummary");
  expect(endpointForm).toMatch(/notifications\.error\(invalidSummary\.value/);
  expect(endpointForm).toContain('title: "无法保存接入点"');
  expect(endpointForm).toContain("<Alert");
  expect(endpointModelRow).toContain("endpointMappingIssueLabel");
  expect(endpointModelRow).not.toContain("endpointMappingIssueHint");
  // 问题映射用行级状态表达，不再在名字后挂红色胶囊。
  expect(endpointModelRow).toContain("model-row--issue");
  expect(endpointModelRow).toContain("ph:warning-circle");
  expect(endpointModelRow).not.toContain("<Tag");
});

test("新建接入点保持旧网页的名称和模型配置内容", () => {
  expect(endpointForm).not.toContain('<select v-model="protocol"');
  expect(endpointForm).not.toContain('<span class="field__label">协议</span>');
  expect(endpointPage).not.toContain("请先在供应商页面配置至少一个模型。");
  expect(endpointPage).not.toContain("hasProviderModels");
  expect(endpointPage).toContain('@click="createEndpoint"');
});

test("接入点页面的页面级命令使用简短文案", () => {
  expect(endpointPage).toContain('@click="createEndpoint"');
  expect(endpointPage).toMatch(
    /@click="createEndpoint"[\s\S]{0,40}>\s*新建\s*<\/Button>/,
  );
  expect(endpointPage).toContain('pending ? "保存中..." : "保存"');
});

test("接入点表格收缩长名称和 Token 列而保持操作列可用", () => {
  expect(endpointList).toContain('from "@stellar/ui"');
  expect(endpointList).toContain("<Table");
  expect(endpointList).toContain("endpoint-name");
  expect(endpointList).toContain('fixed: "right"');
  expect(endpointList).toContain("ellipsis: true");
  expect(endpointList).toContain("<template #empty>");
  expect(endpointList).toContain("<EmptyState");
  expect(endpointList).toContain('title="暂无接入点"');
  expect(endpointList).toContain("当前没有已创建的接入点");
  expect(endpointList).toContain(':loading="pending"');
  expect(endpointList).toContain(
    '{ key: "name", title: "名称", width: 280, ellipsis: true }',
  );
  expect(endpointList).toContain('icon-position="right"');
  expect(endpointList).toContain('icon="ph:key"');
  expect(endpointList).not.toContain('icon="ph:arrows-clockwise"');
});

test("接入点表格的模型列交给组件库标签组按宽度折叠", () => {
  expect(endpointList).not.toContain('key: "protocol"');
  expect(endpointList).not.toContain("protocolLabel");
  expect(endpointList).toContain('layout="auto"');
  expect(endpointList).toContain("<TagGroup");
  expect(endpointList).toContain("modelLabels(row)");
  expect(endpointList).not.toContain("slice(0, 3)");
  expect(endpointList).not.toContain("<Badge");
});

test("接入点编辑抽屉将操作固定在 Drawer footer", () => {
  expect(endpointForm).toContain('<form id="endpoint-form"');
  expect(endpointForm).not.toContain("form-actions");
  expect(endpointPage).not.toContain(':show-footer="false"');
  expect(endpointPage).toContain("<template #footer>");
  expect(endpointPage).toContain('form="endpoint-form"');
});

test("接入点模型显示目录或服务端显示名并保留模型 ID", () => {
  expect(endpointForm).toContain("group.displayName");
  expect(endpointForm).toContain("modelCatalogLabel");
  expect(endpointForm).toContain("model.display_name");
  expect(endpointForm).not.toContain("model_name: upstream_model");
  expect(endpointList).toContain("groupEndpointModels(row.models)");
  expect(endpointList).toContain("group.displayName");
});
