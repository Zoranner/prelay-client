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

export function extensionArtifactLabel(kind: ExtensionArtifactKind) {
  return labels[kind];
}

const icons: Record<ExtensionArtifactKind, string> = {
  skill: "ph:book-open-text",
  mcp: "ph:plugs-connected",
  hook: "ph:lightning",
  rule: "ph:notebook",
};

export function extensionArtifactIcon(kind: ExtensionArtifactKind) {
  return icons[kind];
}

export function extensionArtifactSortKey(kind: ExtensionArtifactKind) {
  return order.indexOf(kind);
}
