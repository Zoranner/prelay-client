# 客户端自动更新生命周期实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 把客户端更新收敛为一个 Rust 生命周期：自动检查、下载、以 pending 记录等待应用，在可见窗口弹现有对话框，在托盘静默安装并隐藏重启，并用未保存状态和扩展活动租约阻止不安全安装。

**Architecture:** Rust `UpdateCoordinator` 持有状态机、pending、定时器和安装决策；`reduce` 是纯函数，driver 执行异步检查和安装副作用。前端只投影状态、上报未保存修改、显示弹窗。扩展安装/卸载/对账与客户端更新通过读写租约互斥。

**Tech Stack:** Tauri 2、Rust、tokio、serde、Nuxt 4、Vue 3、TypeScript、Bun。

**Spec:** `docs/superpowers/specs/2026-12-01-client-update-lifecycle-design.md`

## 全局约束

- 只修改 `prelay-client`；不改 `prelay-protocol`、`prelay-server`、发布工作流、数据库和 NSIS 安装方式。
- 保留工作区已有改动；不得覆盖、回退或混入与本次无关的变更。
- 所有源文件继续满足 `tests/source-layout.test.ts` 的 450 行上限；超限时拆测试或拆模块。
- Rust 修改后在 `prelay-client/src-tauri` 执行 `cargo fmt --all`、严格 Clippy 和 `cargo test --all-targets --all-features`。
- 前端修改后在 `prelay-client` 执行 `bun test`、`bun run lint`、`bun run typecheck`、`bun run format:check`。
- 不启动、不终止用户正在使用的 `prelay-client.exe`；本地链接被占用时记录缺口，不以其他项目的验证代替。
- 真实 NSIS 升级只能真机验证，单元测试不能替代；没有可用的高版本测试包时明确标记该检查点未通过。
- 提交、推送、打标签和发布分别需要明确授权；本计划只定义检查点，不包含提交动作。

## 前置条件

- 设计以 `docs/superpowers/specs/2026-12-01-client-update-lifecycle-design.md` 为准；实现中发现设计前提不成立时停止并先改 spec。
- 当前客户端版本是 `0.4.0`，`package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 必须保持一致。
- 最终真机升级需要一个高于当前版本、能由测试服务端 `/api/client-update` 返回的 NSIS `*-setup.exe`。测试版本号只用于本地构建，不作为发布提交。
- 真机测试使用独立测试服务地址和测试身份；不修改生产部署状态。

## 交付顺序

先落无行为变化的共享原语和两个独立安全闸门，再接协调器；这样协调器第一次接线时就带着 dirty 和扩展租约，不产生可发布的中间状态。

| 检查点 | 交付 | 依赖 |
| --- | --- | --- |
| 共享原语 | update 模块拆分、pending store、安装器入口、relaunch marker | 无 |
| 启动前安装 | 启动阶段消费 pending | 共享原语 |
| 扩展租约 | `ExtensionActivity`、命令/循环入口接入、`Removing` 恢复 | 无 |
| 未保存状态 | workspace dirty registry、setup/共享抽屉接入 | 无 |
| 协调器 | `UpdateCoordinator`、远程检查/下载、前端投影 | 共享原语、扩展租约、dirty |
| 托盘安装 | hide/show 触发、隐藏重启 | 协调器 |
| 稍后与收口 | 6 小时 snooze、再次提示、启动覆盖、真机验证 | 托盘安装 |

### 拆分 update 模块与共享原语

**目标:** 把 `app/update.rs` 拆成职责明确的模块，建立 pending、relaunch marker 和唯一安装器入口；旧命令行为保持不变，只增加 pending 落盘。

**Files:**

- Create: `prelay-client/src-tauri/src/app/update/mod.rs`
- Create: `prelay-client/src-tauri/src/app/update/model.rs`
- Create: `prelay-client/src-tauri/src/app/update/store.rs`
- Create: `prelay-client/src-tauri/src/app/update/remote.rs`
- Create: `prelay-client/src-tauri/src/app/update/install.rs`
- Create: `prelay-client/src-tauri/src/app/update/relaunch.rs`
- Delete: `prelay-client/src-tauri/src/app/update.rs`（内容迁移到模块）
- Modify: `prelay-client/src-tauri/src/app/mod.rs`
- Test: `prelay-client/src-tauri/src/app/update/*_tests.rs` 或模块内 `#[cfg(test)]`

**Interfaces:**

- `PendingUpdate { relayUrl, version, fileName, downloadedAt, snoozedUntil }`；`store::{load, save, clear, validate, installer_path}`。
- `relaunch::{write, consume}`；版本 + 时间戳双条件。
- `install::{installer_launch, launch}`；只保留 NSIS `/S /R`。
- `remote::{check, download}`；下载完成返回 `PendingUpdate`。
- 旧 `client_update_prepare`、`client_update_install` 继续存在，内部改走新模块。

- [ ] **Step 1: 写失败测试**

为 store 增加 round-trip、非法 JSON、版本/文件名安全、缓存缺失校验测试；为 marker 增加有效、过期、版本不符测试；把现有 MSI 参数测试改成“MSI 被拒绝”，断言只接受 `*-setup.exe`。

- [ ] **Step 2: 运行目标测试确认失败**

在 `prelay-client/src-tauri` 运行 `cargo test app::update`。预期新测试因模块和 pending/marker 尚不存在而失败。

- [ ] **Step 3: 拆分并接线**

迁移检查、下载、安装和版本/路径校验；下载成功后由协调器写 pending；安装入口写入 attempt marker 并保留 pending；手动安装不写 relaunch marker；删除 MSI `/passive` 分支。

- [ ] **Step 4: 运行模块门禁**

运行 `cargo fmt --all`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo test --all-targets --all-features`，以及 `bun test tests/app-shell.test.ts`（旧前端命令仍应可用）。

**检查点:** 旧更新流程可用；下载后多出一个 pending 文件；没有启动前消费。

**回退:** 回退模块拆分和 pending 写入；pending/marker 是新增文件，不影响旧状态。

### 启动前应用 pending

**目标:** 应用启动时先消费已下载更新，成功则以新版本启动；无效或失败时继续正常启动。

**Files:**

- Create: `prelay-client/src-tauri/src/app/update/startup.rs`
- Modify: `prelay-client/src-tauri/src/app/mod.rs`
- Modify: `prelay-client/src-tauri/src/app/update/install.rs`（启动失败恢复 pending）
- Test: `prelay-client/src-tauri/src/app/update/startup_tests.rs`

**Interfaces:**

- `StartupOutcome::{Started, NotApplicable, Failed}`。
- `apply_pending_update(app, start_silently) -> StartupOutcome`。
- `setup` 在创建托盘和显示窗口前调用；`Started` 时不再显示窗口，进程退出等待安装器重启。

- [ ] **Step 1: 写失败测试**

覆盖有效 pending → 启动安装动作、版本不新/包缺失 → 正常启动、`start_silently` → 写隐藏 marker、spawn 失败 → 恢复 pending 且本会话抑制自动重试。把 spawn 抽成可注入函数，测试不真正执行安装器。

- [ ] **Step 2: 实现启动顺序**

先计算 `start_silently`（`--autostart` + `silent_start`），再消费 relaunch marker 并 OR 进去；然后调用 `apply_pending_update`。成功时跳过托盘和 `show_main_window`。

- [ ] **Step 3: 防止启动循环**

spawn 失败时恢复 pending，但在本会话标记 `startup_failed`，协调器不得立即再次自动安装；下一次启动再试。

- [ ] **Step 4: 运行门禁**

运行 Rust fmt/Clippy/全量测试。真实安装器验证留到最终检查点。

**检查点:** 有有效 pending 时，下一次启动先安装；无 pending 时正常启动。

**回退:** 移除 setup 调用即可恢复“启动不消费 pending”；pending 文件保留不影响旧逻辑。

### 扩展活动租约与卸载恢复

**目标:** 扩展安装、更新、卸载和后台对账与客户端更新互斥；未完成的扩展状态按期望收敛，不把用户卸载的普通包装回来。

**Files:**

- Create: `prelay-client/src-tauri/src/extensions/activity.rs`
- Modify: `prelay-client/src-tauri/src/app/state.rs`
- Modify: `prelay-client/src-tauri/src/commands/extensions.rs`
- Modify: `prelay-client/src-tauri/src/extensions/checks.rs`
- Modify: `prelay-client/src-tauri/src/extensions/policy.rs`
- Test: `prelay-client/src-tauri/src/extensions/activity_tests.rs`、`policy_recovery_tests.rs`

**Interfaces:**

- `ExtensionActivity::{enter, try_exclusive, is_idle, changed}`；`enter` 返回读租约，`try_exclusive` 返回可选写租约。
- 读租约在异步编排入口持有：`extensions_install`、`extensions_uninstall`、`extensions_policy_sync`，以及后台循环一轮（同时覆盖 `reconcile` 和 `update_all_rules`）。
- 不在 `reconcile` 内部嵌套读租约；避免写者等待时读锁重入死锁。
- `Removing` + `required` 继续安装；`Removing` + `normal` / `deprecated` 进入 `auto_uninstall`。

- [ ] **Step 1: 写失败测试**

覆盖两个读租约并存、写租约等待读租约、活动变化通知、`Removing` 普通包计划为卸载；保留现有 `Removing` required 重装测试。

- [ ] **Step 2: 实现租约**

在 `NativeState` 增加 `ExtensionActivity`；用 `tokio::sync::RwLock`、活跃计数和 `Notify`。命令入口和后台循环持锁，内部同步文件操作不重复加锁。

- [ ] **Step 3: 调整 Removing 决策**

在 `plan_normal` 处理 `Removing` 时进入 `auto_uninstall`；`plan_required` 保持安装；`plan_deprecated` 已卸载的路径保持。

- [ ] **Step 4: 运行门禁**

运行 Rust fmt、严格 Clippy、`cargo test --all-targets --all-features`。如果新增测试使文件超过 450 行，拆到独立测试模块。

**检查点:** 扩展操作串行安全；协调器可以用 `try_exclusive` 判断能否安装；`Removing` 普通包不被重装。

**回退:** 回退租约接入；`ExtensionActivity` 是新增结构，不影响旧扩展流程。

### 未保存状态统一登记

**目标:** `useWorkspaceExitGuard` 成为未保存修改的唯一事实来源，覆盖 setup 和共享抽屉。

**Files:**

- Modify: `prelay-client/app/composables/workspaceExitGuard.ts`
- Create: `prelay-client/app/composables/clientUpdateWorkspace.ts`
- Modify: `prelay-client/app/pages/setup.vue`
- Modify: `prelay-client/app/components/providers/sharing/Drawer.vue`
- Test: `prelay-client/tests/workspace-exit-guard.test.ts`

**Interfaces:**

- `registerDirtySource(dirty: () => boolean)` 返回 `unregister`。
- `hasPendingChanges()` 汇总 `isConfirmOpen`、现有 `entries` 和 dirty sources；`blocked` 也算未保存。
- `useClientUpdateWorkspace()` 监听 `hasPendingChanges()`，通过 `client_update_workspace_state` 上报；挂载时先报首帧。该命令在协调器检查点接线。

- [ ] **Step 1: 写失败测试**

覆盖 entry `discard`/`blocked`、dirty source 增加/移除、setup 地址草稿、共享抽屉草稿；断言 `hasPendingChanges` 不会漏掉 `blocked`。

- [ ] **Step 2: 实现 registry 与两处接入**

`setup.vue` 以保存的服务地址为基线，草稿变化即 dirty；共享抽屉在可见期间注册自己的 `dirty`。两者只报告 dirty，不改变原有 close 行为。

- [ ] **Step 3: 运行前端门禁**

运行 `bun test tests/workspace-exit-guard.test.ts`、`bun run lint`、`bun run typecheck`、`bun run format:check`。

**检查点:** 任何未保存界面都能被一个 boolean 查询到；尚未接入 Rust。

**回退:** 移除 dirty sources 和注册点即可恢复旧 guard。

### 更新协调器与前端投影

**目标:** 用 Rust `UpdateCoordinator` 取代前端更新状态机；检查、下载、Ready、手动安装和状态事件全部由 Rust 驱动。

**Files:**

- Create: `prelay-client/src-tauri/src/app/update/coordinator/mod.rs`
- Create: `prelay-client/src-tauri/src/app/update/coordinator/reducer.rs`
- Create: `prelay-client/src-tauri/src/app/update/coordinator/driver.rs`
- Modify: `prelay-client/src-tauri/src/app/update/{mod,model,remote,store}.rs`
- Modify: `prelay-client/src-tauri/src/app/mod.rs`
- Modify: `prelay-client/app/composables/clientUpdate.ts`
- Modify: `prelay-client/app/composables/clientUpdateWorkspace.ts`
- Modify: `prelay-client/app/components/settings/ClientUpdateDialog.vue`
- Modify: `prelay-client/app/components/dashboard/frame/Statusbar.vue`
- Modify: `prelay-client/app/app.vue`
- Test: `prelay-client/src-tauri/src/app/update/coordinator/reducer_tests.rs`
- Test: `prelay-client/tests/app-shell.test.ts`、`tests/client-update-flow.test.ts`（按现有测试组织命名）

**Interfaces:**

- `UpdatePhase { idle, checking, downloading, ready, installing, failed }`。
- 命令：`client_update_status`、`client_update_check`、`client_update_install`、`client_update_workspace_state`。
- 事件：`client-update:status`、`client-update:prompt`。
- `InstallOutcome { started, notReady, workspaceDirty, extensionBusy, alreadyInstalling, failed }`。
- `reduce(state, event, facts) -> Vec<Effect>`；driver 执行 `StartCheck`、`StartDownload`、`SavePending`、`Prompt`、`ArmAutoInstall`、`TryInstall` 等效果。

- [ ] **Step 1: 写 reducer 失败测试**

按决策表覆盖：Ready + 可见 + snooze 未到期 → 不提示；Ready + 隐藏 + 干净 + 扩展空闲 → 安装；隐藏 + dirty/未知 → 等待；隐藏 + 扩展忙 → 等待；手动 + dirty → `workspaceDirty`；手动 + 扩展忙 → `extensionBusy`；服务地址变化 → 丢弃旧 generation。

- [ ] **Step 2: 实现 reducer 和 driver**

`reduce` 不读文件、不读窗口；driver 在 `Evaluate` 前读取窗口事实和 `ExtensionActivity`。检查/下载任务带回 generation，旧结果丢弃。状态变化通过 `watch` 或快照发布，Tauri 事件由 driver 发送。

- [ ] **Step 3: 接入安装效果**

`TryInstall` 先 `try_exclusive`；成功则调用 `install::launch`，失败返回 `extensionBusy` 并排重试。启动前安装失败的会话通过 `suppress_auto_install` 传入协调器，避免本会话再次自动安装。

- [ ] **Step 4: 前端投影**

重写 `clientUpdate.ts`：订阅状态/提示事件，`client_update_status` 取首帧，`check/install` 调用新命令；`ClientUpdateDialog` 保留两个按钮并映射安装结果；`Statusbar` 映射 checking/downloading/ready/installing；`app.vue` 删除 `checkAndDownload` 并挂载 `useClientUpdateWorkspace`。本检查点的“稍后”只需要本地关闭并记录 `dismissedVersion`，Rust snooze 在最终检查点接入，避免中间检查点重复弹窗。

- [ ] **Step 5: 删除旧入口**

删除 `client_update_prepare` 和旧 `client_update_install(version, fileName)` 调用路径，更新 `app-shell` 测试和错误文案；不保留双轨。

- [ ] **Step 6: 运行门禁**

运行 Rust fmt/Clippy/全量测试，以及 `bun test`、`bun run lint`、`bun run typecheck`、`bun run format:check`。

**检查点:** 启动检查由 Rust 完成；可见时弹窗；手动安装被 dirty/扩展忙拦截；前端不再持有更新生命周期。

**回退:** 回退本检查点的新命令和前端投影，恢复旧 `client_update_prepare` 路径；pending/marker 文件不影响旧版本。

### 托盘自动安装与隐藏重启

**目标:** 窗口隐藏或最小化时自动安装并在重启后保持隐藏；可见时仍然只提示。

**Files:**

- Modify: `prelay-client/src-tauri/src/app/mod.rs`
- Modify: `prelay-client/src-tauri/src/preferences/tray.rs`
- Modify: `prelay-client/src-tauri/src/app/update/coordinator/driver.rs`
- Modify: `prelay-client/src-tauri/src/app/update/install.rs`
- Test: `prelay-client/src-tauri/src/app/update/coordinator/auto_install_tests.rs`
- Test: `prelay-client/src-tauri/src/app/update/install_tests.rs`

**Interfaces:**

- `handle_window_event` / `show_main_window` 在隐藏、显示后通知协调器 `Evaluate`。
- `WindowEvent::Resized` 也发 `Evaluate`，最小化由 `is_minimized()` 事实判断；30 秒兜底重试覆盖漏事件。
- 自动安装：隐藏后 3 秒 settle，重新确认窗口仍隐藏、dirty 干净、扩展空闲，再 `try_exclusive`；成功写 relaunch marker 并退出。
- 手动安装使用 `relaunch_hidden = window_background`，当前可见路径不写 marker。

- [ ] **Step 1: 写失败测试**

覆盖隐藏触发自动安装、3 秒内窗口恢复取消、扩展忙等待、手动可见安装不写 marker、隐藏调用写 marker、自动安装写 marker、`Removing`/租约组合。

- [ ] **Step 2: 接入窗口事件**

在 `tray.rs` 的 hide/show 和 `app/mod.rs` 的窗口事件中发 `Evaluate`；协调器每次重新读取 `is_visible()` / `is_minimized()`，不依赖前端状态。

- [ ] **Step 3: 实现安装效果**

自动安装获取独占租约，写 relaunch/attempt marker，保留 pending，spawn NSIS `/S /R`，退出；spawn 失败清 attempt marker、保留 pending、返回失败并排重试。

- [ ] **Step 4: 运行门禁**

运行 Rust fmt/Clippy/全量测试；前端无需改动时只跑现有 Bun 门禁。

**检查点:** 托盘更新不弹窗、不抢焦点；可见更新仍然弹窗。

**回退:** 移除窗口事件触发和自动安装效果，保留协调器和手动安装。

### 稍后 6 小时、再次提示与最终收口

**目标:** 完成“稍后安装”的有限期语义：关闭窗口自动装、可见窗口 6 小时后再次提示、下次启动先安装再显示。

**Files:**

- Modify: `prelay-client/src-tauri/src/app/update/model.rs`
- Modify: `prelay-client/src-tauri/src/app/update/store.rs`
- Modify: `prelay-client/src-tauri/src/app/update/coordinator/reducer.rs`
- Modify: `prelay-client/src-tauri/src/app/update/coordinator/driver.rs`
- Modify: `prelay-client/src-tauri/src/app/update/mod.rs`
- Modify: `prelay-client/app/composables/clientUpdate.ts`
- Modify: `prelay-client/app/components/settings/ClientUpdateDialog.vue`
- Test: `prelay-client/src-tauri/src/app/update/coordinator/snooze_tests.rs`
- Test: `prelay-client/tests/client-update-flow.test.ts`

**Interfaces:**

- `client_update_defer` 写 `snoozedUntil = now + 6h`，持久化 pending，排 snooze 定时器。
- 可见且 snooze 到期才发 `client-update:prompt`；隐藏和启动安装都不受 snooze 限制。
- 前端关闭弹窗时调用 `defer`，记录 `dismissedVersion`，同一版本不重复自动弹。

- [ ] **Step 1: 写失败测试**

用可注入时钟覆盖 snooze 未到期不提示、到期提示、再次 defer 重置、隐藏忽略 snooze、启动安装忽略 snooze、手动状态栏打开不受限制。

- [ ] **Step 2: 实现 defer 与提示**

在 reducer 增加 `Defer` 事件和 snooze 定时器；driver 在到期时发 `Evaluate`；前端关闭弹窗调用 `client_update_defer`，`client-update:prompt` 只对未 dismiss 的版本打开。

- [ ] **Step 3: 启动覆盖**

确认启动前安装路径不读 snooze；安装失败时本会话不立即自动重试，保留 pending 供下一次启动。

- [ ] **Step 4: 全量门禁**

运行 Rust fmt/Clippy/`cargo test --all-targets --all-features`；运行 `bun test`、`bun run lint`、`bun run typecheck`、`bun run format:check`；在客户端根运行 `bun run generate` 确认离线 bundle 可生成。

- [ ] **Step 5: 真机升级验证**

用高版本 NSIS 测试包验证：可见弹窗→稍后→关闭到托盘自动装→重启隐藏；可见直接装→重启显示；静默启动→自动装→仍隐藏；setup/共享抽屉脏→推迟；扩展安装中→推迟；退出后下次启动先装；第二次启动单实例不重复安装。用前台其他窗口确认不抢焦点。

**检查点:** 上述真实路径全部通过；任何一条无法执行时记录为未验证，不把局部通过写成完成。

**回退:** 回退 defer/snooze 和提示逻辑，保留托盘自动安装；pending 的 `snoozedUntil` 字段对旧记录缺省兼容。

## 风险与未决项

- 真机测试依赖高版本 NSIS 测试包和测试服务地址；准备不到时最终检查点保持未通过。
- 本地全量 Rust 测试可能被运行中的 `prelay-client.exe` 锁住；保留该验证缺口，不终止用户进程。
- 450 行上限可能要求把 reducer 测试、policy 恢复测试拆成独立文件；不为通过限制弱化断言。
- 启动前安装会先退出旧进程；安装器失败时本会话不自动重试，用户需要重新启动一次。
- 单实例和安装器重启存在竞态，最终真机验证必须覆盖。
- 计划基于当前已确认设计；实现中若发现 `Removing`、租约边界或状态机前提不成立，停止并先修订 spec，不在实现中静默改变方案。

## 实施状态

- 检查点“共享原语”到“稍后与收口”的代码已完成：pending/marker、启动前安装、扩展租约、未保存状态、协调器、托盘自动安装、6 小时 snooze 和再次提示均已接线。
- 评审后整改已完成：服务地址变更改为 `watch` 版本广播，`UpdatePhase::Installing` 成为安装中的唯一状态，安装器只接受 `*-setup.exe`。
- 独立评审后的加固已完成：pending 记录服务地址来源，缓存按 relay 隔离并校验侧车摘要，stale 下载不会写回 pending，启动/运行中安装校验来源；安装 attempt marker 覆盖启动失败和重复尝试，自动安装失败显示主窗口；前端使用 `snoozedUntil` 尊重后端的 snooze，setup/共享抽屉把保存中状态计入 dirty。
- 本地门禁通过：`cargo fmt --check`、严格 Clippy、`cargo test --lib`（184）、前端 `bun test`（267）、lint、typecheck、format、generate。
- 真机 NSIS 升级验证未执行：需要高版本测试包和测试服务地址。
- `cargo test --all-targets` 未完成：运行中的 `prelay-client.exe` 锁住 `target/debug/prelay-client.exe`；`client_update_wiring` 已用独立 `rustc --test` 编译执行通过（3 项），但 `cargo test --test client_update_wiring` 仍因构建主 exe 被锁未执行。
