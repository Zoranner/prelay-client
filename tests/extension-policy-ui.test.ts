import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

test("策略同步只自动执行安全动作，危险动作进入待确认", () => {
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
  const review = readFileSync(
    new URL("../app/components/extensions/PolicyReview.vue", import.meta.url),
    "utf8",
  );
  const page = readFileSync(
    new URL("../app/pages/extensions.vue", import.meta.url),
    "utf8",
  );

  expect(table).toContain("row.policy === 'required'");
  expect(table).toContain("必装");
  expect(jobs).toContain('error.code !== "extension_target_exists"');
  expect(jobs).toContain("extension_owned_by_other");
  expect(updates).toContain("extensions_policy_sync");
  expect(stream).toContain("extensions:policy");
  expect(stream).toContain("event.payload");
  expect(stream).toContain("await syncPolicies()");
  expect(stream).toContain("reportError");
  expect(feedback).toContain("扩展策略同步失败");
  expect(feedback).toContain("扩展策略同步警告");
  expect(feedback).toContain("扩展策略待确认");
  expect(review).toContain("PolicyReview");
  expect(review).toContain("查看并安装");
  expect(review).toContain("已弃用");
  expect(page).toContain("ExtensionPolicyReview");
  expect(page).toContain("extensions_uninstall");
});
