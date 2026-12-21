import type {
  ExtensionCatalogPackage,
  ExtensionInstallPreview,
} from "~/types/relay";
import { installPreviewMatchesExtension } from "~/utils/extension/installPreview";
import { errorText, toRelayError } from "~/utils/errors";

export function useExtensionInstallPreview() {
  const { invokeLocalCommand } = useLocalCommand();
  const preview = ref<ExtensionInstallPreview | null>(null);
  const loading = ref(false);
  const error = ref("");
  let request = 0;

  function reset() {
    preview.value = null;
    loading.value = false;
    error.value = "";
  }

  async function load(extension: ExtensionCatalogPackage | null) {
    const current = ++request;
    reset();
    if (!extension) return;

    loading.value = true;
    try {
      const value = await invokeLocalCommand<ExtensionInstallPreview>(
        "extensions_install_preview",
        { package: extension },
        { notify: false, trackPending: false },
      );
      if (
        current === request &&
        installPreviewMatchesExtension(value, extension)
      ) {
        preview.value = value;
      }
    } catch (caught) {
      if (current === request) error.value = errorText(toRelayError(caught));
    } finally {
      if (current === request) loading.value = false;
    }
  }

  return {
    preview,
    loading,
    error,
    reset,
    load,
  };
}
