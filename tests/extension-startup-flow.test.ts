import { expect, mock, test } from "bun:test";
import { readFileSync } from "node:fs";

const source = (path: string) =>
  readFileSync(new URL(`../app/${path}`, import.meta.url), "utf8").replace(
    /\r\n/g,
    "\n",
  );

type StateCell = { value: unknown };
const stateCells = new Map<string, StateCell>();

type NuxtGlobals = typeof globalThis & {
  useState?: <T>(key: string, init: () => T) => StateCell;
  computed?: <T>(getter: () => T) => { readonly value: T };
  useLocalCommand?: () => {
    invokeLocalCommand: (command: string) => Promise<unknown>;
  };
  useExtensionCatalog?: () => unknown;
  useExtensionPolicyFeedback?: () => unknown;
  extensionCatalogKinds?: string[];
};

const nuxt = globalThis as NuxtGlobals;

mock.module("@tauri-apps/api/event", () => ({
  listen: async () => () => {},
}));

function installNuxtState() {
  nuxt.useState = <T>(key: string, init: () => T): StateCell => {
    if (!stateCells.has(key)) stateCells.set(key, { value: init() });
    return stateCells.get(key)!;
  };
  nuxt.computed = <T>(getter: () => T) => ({
    get value() {
      return getter();
    },
  });
}

test("启动只读取目录，不自行发起策略同步", async () => {
  installNuxtState();
  nuxt.extensionCatalogKinds = ["rule", "plugin"];
  const commands: string[] = [];
  nuxt.useLocalCommand = () => ({
    invokeLocalCommand: async (command: string) => {
      commands.push(command);
      return { packages: [] };
    },
  });
  nuxt.useExtensionPolicyFeedback = () => ({
    report: () => {},
    reportFailure: () => {},
  });

  const { useExtensionCatalog } =
    await import("../app/composables/extension/catalog.ts");
  nuxt.useExtensionCatalog = useExtensionCatalog;
  useExtensionCatalog().invalidate();

  const { useExtensionUpdateStream } =
    await import("../app/composables/extension/updateStream.ts");
  await useExtensionUpdateStream().start();

  expect(commands).toEqual(["extensions_list", "extensions_list"]);
});

test("启动入口挂在事件流上，后台检查负责策略对账", () => {
  const app = source("app.vue");
  const checks = readFileSync(
    new URL("../src-tauri/src/extensions/checks.rs", import.meta.url),
    "utf8",
  );

  expect(app).toContain("extensionStream.start()");
  expect(app).not.toContain("extensions_policy_sync");
  expect(checks).toContain("crate::extensions::reconcile");
});

test("并发目录读取只发起一次扩展列表请求", async () => {
  installNuxtState();
  const commands: string[] = [];
  nuxt.useLocalCommand = () => ({
    invokeLocalCommand: async (command: string) => {
      commands.push(command);
      await new Promise((resolve) => setTimeout(resolve, 5));
      return { packages: [] };
    },
  });

  const { useExtensionCatalog } =
    await import("../app/composables/extension/catalog.ts");
  const catalog = useExtensionCatalog();
  await Promise.all([
    catalog.load("plugin", true),
    catalog.load("plugin", true),
  ]);

  expect(commands).toEqual(["extensions_list"]);
  expect(catalog.loaded.value.plugin).toBe(true);
});

test("插件刷新先读目录，策略同步在后台且并发去重", async () => {
  const events: string[] = [];
  let releasePolicy: (() => void) | undefined;
  let policyRequests = 0;
  nuxt.useLocalCommand = () => ({
    invokeLocalCommand: async (command: string) => {
      if (command === "extensions_policy_sync") {
        policyRequests += 1;
        events.push("policy");
        await new Promise<void>((resolve) => {
          releasePolicy = resolve;
        });
        return {
          uninstalled: [],
          installed: [],
          failed: [],
          warnings: [],
          review: [],
          error: null,
        };
      }
      events.push("catalog");
      await new Promise((resolve) => setTimeout(resolve, 5));
      return { packages: [] };
    },
  });
  nuxt.useExtensionCatalog = () => ({
    load: async (kind: string) => {
      events.push(`load:${kind}`);
      await new Promise((resolve) => setTimeout(resolve, 5));
    },
  });
  nuxt.useExtensionPolicyFeedback = () => ({
    report: () => {},
    reportError: () => {},
  });

  const { useExtensionUpdates } =
    await import("../app/composables/extension/updates.ts");
  const updates = useExtensionUpdates();

  await updates.refresh("plugin");
  expect(events).toEqual(["load:plugin", "policy"]);
  expect(policyRequests).toBe(1);

  await updates.refresh("plugin");
  expect(policyRequests).toBe(1);

  releasePolicy?.();
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(policyRequests).toBe(1);
  // 同步完成后回读一次插件目录，列表不留在同步前的快照上。
  expect(events.filter((event) => event === "load:plugin")).toHaveLength(3);
  expect(events[events.length - 1]).toBe("load:plugin");
});

test("并发 start 只订阅一次并只读取一轮目录", async () => {
  nuxt.extensionCatalogKinds = ["rule", "plugin"];
  const loads: string[] = [];
  nuxt.useExtensionCatalog = () => ({
    applySnapshot: () => {},
    load: async (kind: string) => {
      loads.push(kind);
      await new Promise((resolve) => setTimeout(resolve, 5));
    },
  });
  nuxt.useExtensionPolicyFeedback = () => ({
    report: () => {},
    reportFailure: () => {},
  });
  nuxt.useLocalCommand = () => ({
    invokeLocalCommand: async (command: string) => {
      throw new Error(`unexpected command: ${command}`);
    },
  });

  const { useExtensionUpdateStream } =
    await import("../app/composables/extension/updateStream.ts");
  const stream = useExtensionUpdateStream();
  await Promise.all([stream.start(), stream.start()]);

  expect(loads.sort()).toEqual(["plugin", "rule"]);
});

test("对账阶段驱动等待中、更新中与导航角标", async () => {
  installNuxtState();
  const { useExtensionCatalog } =
    await import("../app/composables/extension/catalog.ts");
  const catalog = useExtensionCatalog();
  const packageOf = (name: string) => ({
    name,
    repository: `https://example.test/agents/${name}`,
    commitSha: "a".repeat(40),
    version: "v1.0.0",
    catalogKind: "plugin" as const,
    artifacts: [],
    installAction: "installed" as const,
    installedClients: [],
    policy: "normal" as const,
    syncPhase: null,
  });
  catalog.applySnapshot("plugin", {
    packages: [packageOf("alpha"), packageOf("beta")],
  });
  // 角标跟随列表行的阶段；没有进行中的行时不点亮。
  expect(catalog.syncing.value).toBe(false);

  catalog.applyProgress("alpha", "queued");
  expect(catalog.syncing.value).toBe(true);
  expect(catalog.catalogs.value.plugin.packages[0].syncPhase).toBe("queued");

  catalog.applyProgress("alpha", "applying");
  expect(catalog.syncing.value).toBe(true);

  catalog.applyProgress("alpha", "done");
  expect(catalog.syncing.value).toBe(false);
  expect(catalog.catalogs.value.plugin.packages[1].syncPhase).toBeNull();

  catalog.applySnapshot("rule", {
    packages: [
      { ...packageOf("gamma"), catalogKind: "rule", syncPhase: "queued" },
    ],
  });
  expect(catalog.syncing.value).toBe(true);
});
