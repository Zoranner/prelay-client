import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

test("策略同步自动执行安装、更新和卸载", () => {
  const table = readFileSync(
    new URL("../app/components/extensions/CatalogTable.vue", import.meta.url),
    "utf8",
  );
  const jobs = readFileSync(
    new URL("../app/composables/extension/installJobs.ts", import.meta.url),
    "utf8",
  );
  const updates = readFileSync(
    new URL("../app/composables/extension/updates.ts", import.meta.url),
    "utf8",
  );
  const stream = readFileSync(
    new URL("../app/composables/extension/updateStream.ts", import.meta.url),
    "utf8",
  );
  const feedback = readFileSync(
    new URL("../app/composables/extension/policyFeedback.ts", import.meta.url),
    "utf8",
  );
  const page = readFileSync(
    new URL("../app/pages/extensions.vue", import.meta.url),
    "utf8",
  );

  expect(table).not.toContain("row.policy === 'required'");
  expect(table).not.toContain("必装");
  expect(jobs).toContain('error.code !== "extension_target_unmanaged"');
  expect(jobs).toContain("extension_owned_by_other");
  expect(updates).toContain("extensions_policy_sync");
  expect(stream).toContain("extensions:policy");
  expect(stream).toContain("event.payload");
  expect(stream).not.toContain("extensions_policy_sync");
  expect(feedback).toContain("扩展策略同步失败");
  expect(feedback).toContain("扩展策略同步警告");
  expect(feedback).toContain("uninstalled");
  expect(feedback).toContain("duration: 0");
  expect(feedback).toContain("removeNotification");
  expect(feedback).not.toContain("待确认");
  expect(page).not.toContain("ExtensionPolicyReview");
});
