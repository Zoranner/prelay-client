import type { CatalogLanguageModelResponse } from "~/types/relay";

type AgentConnectionModel = {
  modelName: string;
  upstreamModel: string;
  catalogModel?: CatalogLanguageModelResponse;
};

export type CodexSettingsDraft = {
  endpoint: string;
  model: string;
  reasoningEffort: string;
  personality: string;
  webSearch: boolean;
  sandbox: string;
  maxThreads: number;
  maxDepth: number;
  jobMaxRuntimeSeconds: number;
  networkAccess: boolean;
  shellEnvironmentInherit: string;
  windowsSandbox: string;
  features: {
    memories: boolean;
    goals: boolean;
    workspaceDependencies: boolean;
  };
  rules: string;
};

export type AgentSettingsSaveRequest = {
  settings: Record<string, unknown>;
  connection: Record<
    string,
    string | undefined | AgentConnectionModel[] | CatalogLanguageModelResponse[]
  > | null;
};

export function createCodexSettingsDraft(): CodexSettingsDraft {
  return {
    endpoint: "",
    model: "",
    reasoningEffort: "",
    personality: "pragmatic",
    webSearch: true,
    sandbox: "workspace-write",
    maxThreads: 16,
    maxDepth: 1,
    jobMaxRuntimeSeconds: 1800,
    networkAccess: true,
    shellEnvironmentInherit: "all",
    windowsSandbox: "unelevated",
    features: {
      memories: true,
      goals: true,
      workspaceDependencies: false,
    },
    rules: "",
  };
}

export function copyCodexSettings(
  source: CodexSettingsDraft,
  target: CodexSettingsDraft,
) {
  Object.assign(target, source, {
    features: { ...source.features },
  });
}

export function codexSettingsPayload(settings: CodexSettingsDraft) {
  const { reasoningEffort, rules, ...payload } = settings;

  if (reasoningEffort.trim() !== "") {
    return {
      ...payload,
      reasoningEffort,
      features: { ...payload.features },
    };
  }

  return { ...payload, features: { ...payload.features } };
}
