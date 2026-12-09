import { expect, test } from "bun:test";
import { installPreviewMatchesExtension } from "~/utils/extension/installPreview";
import type {
  ExtensionCatalogPackage,
  ExtensionInstallPreview,
} from "~/types/relay";

const extension: ExtensionCatalogPackage = {
  name: "filesystem-mcp",
  repository: "https://git.example.test/agents/filesystem-mcp",
  commitSha: "expected-commit",
  version: "v1.0.0",
  catalogKind: "plugin",
  artifacts: [{ kind: "mcp", fileCount: 1 }],
  installAction: "install",
  installed: false,
  policy: "normal",
};

const preview: ExtensionInstallPreview = {
  name: "filesystem-mcp",
  version: "v1.0.0",
  commitSha: "expected-commit",
  contents: [{ kind: "mcp", items: ["filesystem"] }],
};

test("安装预览必须匹配当前扩展的固定版本", () => {
  expect(installPreviewMatchesExtension(preview, extension)).toBe(true);
  expect(
    installPreviewMatchesExtension(preview, {
      ...extension,
      commitSha: "moved-tag-commit",
    }),
  ).toBe(false);
});
