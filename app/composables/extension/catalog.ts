import type {
  ExtensionCatalogKind,
  ExtensionCatalogSnapshot,
  ExtensionSyncPhase,
} from "~/types/relay";

function emptyCatalog(): ExtensionCatalogSnapshot {
  return { packages: [] };
}

export const extensionCatalogKinds: ExtensionCatalogKind[] = ["rule", "plugin"];

type CatalogState = Record<ExtensionCatalogKind, ExtensionCatalogSnapshot>;
type LoadingState = Record<ExtensionCatalogKind, boolean>;
type LoadedState = Record<ExtensionCatalogKind, boolean>;

function isActivePhase(phase: ExtensionSyncPhase | null | undefined) {
  return phase === "queued" || phase === "downloading" || phase === "applying";
}

// 角标只看列表中可见的包：没有一行处于等待、下载或应用阶段时不点亮。
function hasActiveSync(catalogs: CatalogState) {
  return extensionCatalogKinds.some((kind) =>
    catalogs[kind].packages.some((extension) =>
      isActivePhase(extension.syncPhase),
    ),
  );
}

function emptyCatalogs(): CatalogState {
  return {
    rule: emptyCatalog(),
    plugin: emptyCatalog(),
  };
}

const loadPromises = new Map<ExtensionCatalogKind, Promise<void>>();
let generation = 0;

export function useExtensionCatalog() {
  const { invokeLocalCommand } = useLocalCommand();
  const catalogs = useState<CatalogState>("extension-catalog", emptyCatalogs);
  const loaded = useState<LoadedState>("extension-catalog-loaded", () => ({
    rule: false,
    plugin: false,
  }));
  const loading = useState<LoadingState>("extension-catalog-loading", () => ({
    rule: false,
    plugin: false,
  }));
  // 只有存在排队、下载或应用阶段时才为 true；导航角标读它。
  const syncing = useState<boolean>("extension-catalog-syncing", () => false);

  async function load(kind: ExtensionCatalogKind, force = false) {
    if (loaded.value[kind] && !force) return;
    if (loadPromises.has(kind)) return loadPromises.get(kind);

    loading.value[kind] = true;
    const requestGeneration = generation;
    const request = (async () => {
      try {
        const snapshot = await invokeLocalCommand<ExtensionCatalogSnapshot>(
          "extensions_list",
          { kind },
          { notify: false, trackPending: false },
        );
        if (requestGeneration === generation) {
          catalogs.value[kind] = snapshot;
          syncing.value = hasActiveSync(catalogs.value);
          loaded.value[kind] = true;
        }
      } finally {
        if (requestGeneration === generation) loading.value[kind] = false;
        loadPromises.delete(kind);
      }
    })();
    loadPromises.set(kind, request);
    return request;
  }

  function packages(kind: ExtensionCatalogKind) {
    return computed(() => catalogs.value[kind].packages);
  }

  function applyProgress(name: string, phase: ExtensionSyncPhase) {
    for (const kind of extensionCatalogKinds) {
      const snapshot = catalogs.value[kind];
      const index = snapshot.packages.findIndex(
        (extension) => extension.name === name,
      );
      if (index < 0) continue;
      const current = snapshot.packages[index];
      if (!current) continue;
      const packages = [...snapshot.packages];
      packages[index] = { ...current, syncPhase: phase };
      catalogs.value[kind] = { ...snapshot, packages };
    }
    syncing.value = hasActiveSync(catalogs.value);
  }

  function invalidate() {
    generation += 1;
    loadPromises.clear();
    catalogs.value = emptyCatalogs();
    loaded.value = { rule: false, plugin: false };
    loading.value = { rule: false, plugin: false };
    syncing.value = false;
  }

  function applySnapshot(
    kind: ExtensionCatalogKind,
    snapshot: ExtensionCatalogSnapshot,
  ) {
    catalogs.value[kind] = snapshot;
    syncing.value = hasActiveSync(catalogs.value);
    loaded.value[kind] = true;
  }

  return {
    applySnapshot,
    applyProgress,
    catalogs,
    loaded,
    loading,
    load,
    packages,
    syncing,
    invalidate,
  };
}
