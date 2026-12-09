import type {
  ExtensionCatalogPackage,
  ExtensionInstallPreview,
} from "~/types/relay";

export function installPreviewMatchesExtension(
  preview: ExtensionInstallPreview,
  extension: ExtensionCatalogPackage,
) {
  return (
    preview.name === extension.name &&
    preview.version === extension.version &&
    preview.commitSha === extension.commitSha
  );
}
