import { describe, expect, test } from "bun:test";
import type { CatalogLanguageModelResponse } from "~/types/relay";
import {
  codexSettingsPayload,
  createCodexSettingsDraft,
} from "~/utils/agent/settings";
import {
  normalizeReasoningEffort,
  reasoningEffortOptions,
} from "~/utils/model/reasoning";

function model(
  reasoning_efforts: string[] | null,
  default_reasoning_effort: string | null = null,
): CatalogLanguageModelResponse {
  return {
    id: "test-model",
    display_name: "Test model",
    description: null,
    reasoning_efforts,
    default_reasoning_effort,
    context_window: null,
    max_context_window: null,
    effective_context_window_percent: null,
    input_modalities: null,
    supports_parallel_tool_calls: null,
    supports_reasoning_summaries: null,
    supports_image_detail_original: null,
    support_verbosity: null,
    default_verbosity: null,
    apply_patch_tool_type: null,
    web_search_tool_type: null,
    supports_search_tool: null,
    truncation_policy: null,
    reasoning_summary_format: null,
    default_reasoning_summary: null,
    shell_type: null,
    visibility: null,
    supported_in_api: null,
    priority: null,
    base_instructions: null,
    experimental_supported_tools: null,
    minimal_client_version: null,
  };
}

describe("reasoning effort adapter", () => {
  test("leaves the Codex draft unset before a model is selected", () => {
    const draft = createCodexSettingsDraft();

    expect(draft.reasoningEffort).toBe("");
  });

  test("omits an empty reasoning override from the payload", () => {
    const draft = createCodexSettingsDraft();

    expect(codexSettingsPayload(draft)).not.toHaveProperty(
      "reasoningEffort",
    );

    draft.reasoningEffort = "  \t";
    expect(codexSettingsPayload(draft)).not.toHaveProperty(
      "reasoningEffort",
    );
  });

  test("omits the rules text from the settings payload", () => {
    const draft = createCodexSettingsDraft();
    draft.rules = "# Managed\n";

    expect(codexSettingsPayload(draft)).not.toHaveProperty(
      "rules",
    );
  });

  test("preserves an explicit max reasoning override in the payload", () => {
    const draft = createCodexSettingsDraft();
    draft.reasoningEffort = "max";

    expect(codexSettingsPayload(draft)).toHaveProperty(
      "reasoningEffort",
      "max",
    );
  });

  test("keeps all catalog options in server order without a follow-default option", () => {
    expect(
      reasoningEffortOptions(
        model(["none", "minimal", "low", "medium", "high", "max"], "high"),
        false,
      ),
    ).toEqual([
      { value: "none", label: "无" },
      { value: "minimal", label: "极低" },
      { value: "low", label: "低" },
      { value: "medium", label: "中" },
      { value: "high", label: "高" },
      { value: "max", label: "最高" },
    ]);
  });

  test("keeps a three-level catalog model in its declared order", () => {
    expect(
      reasoningEffortOptions(model(["low", "medium", "high"], "high"), false),
    ).toEqual([
      { value: "low", label: "低" },
      { value: "medium", label: "中" },
      { value: "high", label: "高" },
    ]);
  });

  test("returns no options for a model without reasoning support", () => {
    expect(reasoningEffortOptions(model([]), false)).toEqual([]);
    expect(reasoningEffortOptions(undefined, false)).toEqual([]);
  });

  test("uses the established generic options for custom connections", () => {
    expect(reasoningEffortOptions(model(["none", "max"], "max"), true)).toEqual(
      [
        { value: "low", label: "低" },
        { value: "medium", label: "中" },
        { value: "high", label: "高" },
        { value: "xhigh", label: "很高" },
      ],
    );
  });

  test("preserves supported values and falls back for unsupported overrides", () => {
    const catalogModel = model(["minimal", "high", "max"], "high");

    expect(normalizeReasoningEffort("max", catalogModel)).toBe("max");
    expect(normalizeReasoningEffort("medium", catalogModel)).toBe("high");
    expect(normalizeReasoningEffort("", catalogModel)).toBe("high");
    expect(normalizeReasoningEffort("high", undefined)).toBe("");
  });

  test("uses the catalog default for an empty or unsupported selection", () => {
    const catalogModel = model(["low", "medium", "high"], "medium");

    expect(normalizeReasoningEffort("", catalogModel)).toBe("medium");
    expect(normalizeReasoningEffort("max", catalogModel)).toBe("medium");
    expect(normalizeReasoningEffort("high", catalogModel)).toBe("high");
    expect(normalizeReasoningEffort("", model(["low"], null))).toBe("");
  });
});
