import type {
  ExtensionArtifactKind,
  ExtensionArtifactSummary,
} from "~/types/relay";

const labels: Record<ExtensionArtifactKind, string> = {
  skill: "Skill",
  mcp: "MCP",
  hook: "Hook",
  rule: "Rule",
};

const order: ExtensionArtifactKind[] = ["skill", "mcp", "hook", "rule"];

export function extensionArtifactLabels(artifacts: ExtensionArtifactSummary[]) {
  const present = new Set(artifacts.map((artifact) => artifact.kind));
  return order.filter((kind) => present.has(kind)).map((kind) => labels[kind]);
}
