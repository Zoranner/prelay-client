# 客户端自动更新生命周期设计

## 目标

客户端更新只有一个生命周期所有者。检查、下载、待安装、安装、重启和失败重试都在 Rust 侧收敛，前端只投影状态、上报未保存修改、显示弹窗。

- 窗口可见：显示现有弹窗，保留“稍后安装”和“开始安装”。
- 窗口在托盘：自动安装，静默重启，重启后保持隐藏。
- 安装前必须同时满足：没有未保存修改、没有扩展安装/更新/卸载。
- “稍后安装”是有限期延迟：关闭窗口自动装；窗口一直开着 6 小时后再提示；下次启动先安装再显示窗口。
- 启动前消费已下载更新是独立交付切片，但复用同一个 pending 记录和安装器入口。

非目标：

- 不改 `prelay-protocol`、服务端更新接口、发布工作流和 NSIS 安装方式。
- 不在窗口可见时自动安装。
- 不为 snooze 间隔增加用户设置项。
- 不协调外部进程对扩展文件的并发修改，沿用现有宿主文件锁。
- 不重做设置页和状态栏的视觉结构。

## 现状事实

- `src-tauri/src/app/update.rs` 负责检查、下载和安装。安装器参数是 NSIS `/S /R`，启动安装器后调用 `app.exit(0)`。
- `app/composables/clientUpdate.ts` 持有前端状态机，只在 `app.vue` 启动时调用一次 `checkAndDownload`；下载完成后打开 `ClientUpdateDialog`。
- `src-tauri/src/app/mod.rs` 的启动逻辑只有带 `--autostart` 且 `silent_start=true` 才不调用 `show_main_window`。`/R` 重启不带参数，所以托盘更新会弹出主窗口。
- `src-tauri/src/preferences/tray.rs` 在关闭窗口时只读取 `minimize_to_tray` 并 `hide()`，不会检查未保存修改。
- `useWorkspaceExitGuard` 已覆盖供应商、接入点、智能体设置和桌面设置，但 `setup.vue` 的服务地址输入、供应商共享抽屉没有进入全局 dirty 判断。
- 扩展安装、更新、卸载通过 `extensions/install.rs`、`uninstall.rs` 的同步文件操作完成，本地写入由 `host_state` 的 `state.lock` 保护；后台 `reconcile` 每 30 分钟运行一次。没有全局“扩展忙”信号，手动安装只有页面级 `pending`。
- 扩展状态持久化 `PluginState::Installing` / `Removing`。当前对账把非 `Installed` 记录一律视为需要安装，`Removing` 的普通包可能被下一轮对账重新装回来；`required` 包则需要继续收敛到已安装。
- 下载缓存位于 `app_cache_dir/updates/windows/<arch>/<relay-key>/<version>/<file>`，安装包已经由服务端鉴权接口提供。
- 缓存旁写 `relayUrl`、版本、文件名、大小和 SHA-256 摘要；复用前校验，缺失或不匹配时清理重下。

## 总体架构

### 单一协调器

更新子系统由一个 Rust `UpdateCoordinator` 持有。它维护阶段、pending 记录、检查定时器、snooze 定时器和自动安装判断。启动、托盘、手动、定时、扩展空闲、未保存状态变化都只是发往协调器的事件。

```text
PendingUpdate（服务地址 / 版本 / 文件名 / snoozedUntil）
        │
  UpdateCoordinator.reduce(event, facts)
  ├─ 启动：pending 有效 → 先装再启动
  ├─ 隐藏 + 干净 + 扩展空闲 → 静默安装
  ├─ 可见 + snooze 到期 → 弹窗
  └─ 其他 → 等待并重新评估
```

### 状态所有权

| 状态 | 所有者 | 说明 |
| --- | --- | --- |
| 检查、下载、Ready、安装 | Rust `UpdateCoordinator` | 唯一生命周期 |
| 窗口前后台 | Rust 窗口事实 | `is_visible` / `is_minimized` |
| 未保存修改 | 前端 workspace guard | 单一 boolean 上报 Rust |
| 扩展忙 | Rust `ExtensionActivity` | 读写租约，不是布尔检查 |
| 弹窗、状态栏 | 前端 | 只投影状态 |

### 关键取舍

- 不选前端编排。隐藏窗口的 WebView2 定时器会被节流，更新状态和窗口状态分散在两端，检查完再退出还会与扩展写入竞态。
- 不选扫描下载缓存。缓存可能包含多个版本、半包、旧服务地址的包，也无法携带“用户点过稍后”的意图。`PendingUpdate` 是唯一事实，缓存只是它的 artifact。
- 不选每个触发点一套安装逻辑。启动、托盘、手动共用同一个 `apply_pending_update`，避免版本校验、标记写入和失败处理漂移。
- 不选布尔忙检查。扩展操作和更新安装共用一个维护租约，避免检查完空闲后又有操作插入。

## 模型

### UpdatePhase

| 阶段 | 含义 |
| --- | --- |
| `idle` | 没有已知更新 |
| `checking` | 正在查询服务端 |
| `downloading` | 已发现新版本，正在下载 |
| `ready` | 安装包已落地，等待应用 |
| `installing` | 安装器已启动，进程即将退出 |
| `failed` | 本轮检查或下载失败，等待重试 |

`available` 不保留。下载是自动的，前端不需要在“发现版本”和“下载”之间提供第二个操作。

### PendingUpdate

`app_data_dir/Prelay/client-update-pending.json`：

```json
{
  "relayUrl": "https://relay.example.com",
  "version": "0.4.1",
  "fileName": "Prelay_0.4.1_x64-setup.exe",
  "downloadedAt": 1790000000000,
  "snoozedUntil": null
}
```

- 服务地址、版本、文件名、下载时间、snooze 截止时间。缺少服务地址的旧记录不能继续作为当前更新使用。
- 下载完成后原子写入；安装器启动后保留，直到新版本启动确认版本已前进或记录被判定无效。
- 启动时读取并校验：服务地址与当前地址一致、版本高于当前客户端、文件名安全、缓存安装包存在。
- 服务地址变化时删除 pending 和对应 relay 缓存；缓存按服务地址隔离，旧地址缓存不能被新地址复用。
- 不放 `DesktopPreferences`，它不是用户偏好。

### UpdateStatus

发给前端的快照：

```text
phase, version, fileName, errorCode, snoozedUntil,
windowBackground, workspaceKnown, workspaceDirty, extensionBusy, startupFailed
```

- `windowBackground` 由 Rust 查询窗口事实。
- `workspaceKnown`/`workspaceDirty` 来自前端上报；未收到首帧时视为未知，自动安装和提示都等待。
- `extensionBusy` 来自 `ExtensionActivity::is_idle()`，只用于展示，安装时仍以租约为准。
- `errorCode` 只携带稳定错误码，用户文案由前端 `errorCatalog` 按码渲染；原生层的中文诊断不进入状态。
- `startupFailed` 表示启动时消费已下载更新失败；本次运行不再自动安装或自动提示，只在状态栏保留失败状态。
- `snoozedUntil` 来自 pending；前端在未处于 snooze 且窗口可见时，才根据后端提示或状态快照打开弹窗，状态快照用于首帧和重挂载补提示。

### InstallOutcome

```text
started | notReady | workspaceDirty | extensionBusy |
alreadyInstalling | failed(code)
```

“稍后安装”不是 outcome，它走单独的 `defer` 命令。

### 状态机

| 当前 | 事件 | 下一状态 | 效果 |
| --- | --- | --- | --- |
| `idle` | 检查定时器 / 手动检查 | `checking` | 启动检查任务 |
| `checking` | 没有新版本 | `idle` | 排下一次检查 |
| `checking` | 发现新版本 | `downloading` | 启动下载任务 |
| `checking` | 检查失败 | `failed` | 记录错误，排重试 |
| `downloading` | 下载完成 | `ready` | 写 pending，评估是否提示或安装 |
| `downloading` | 下载失败 | `failed` | 记录错误，排重试 |
| `ready` | 用户稍后 | `ready` | 写 `snoozedUntil`，排 snooze 定时器 |
| `ready` | 自动安装条件满足 | `installing` | 获取独占租约，启动安装器 |
| `ready` | 手动安装条件满足 | `installing` | 获取独占租约，启动安装器 |
| `installing` | 安装器启动失败 | `ready` | 恢复 pending，返回失败 |
| `installing` | 独占租约未获取 | `ready` | 返回 `extensionBusy`，等待下一次评估 |
| `failed` | 定时器 / 手动检查 | `checking` | 重新检查 |
| 任意 | 服务地址变化 | `idle` | 清 pending 和缓存，丢弃旧 generation 的结果 |

状态转换不做持久化，重启后由 pending 记录和一次新检查恢复。

## 协调器

### Event / Effect / reduce

`reduce` 是纯函数：输入当前状态、事件和事实，输出效果列表。它不做 I/O，不读窗口，不读文件，便于按决策表单测。

```text
UpdateEvent:
  CheckTimer
  CheckRequested
  CheckFinished { generation, result }
  DownloadFinished { generation, result }
  Evaluate
  AutoInstallSettled { epoch }
  ManualInstall { reply }
  Defer
  InstallBlocked
  InstallFailed { message, reply }
  RelayChanged

UpdateEffect:
  StartCheck { generation }
  StartDownload { generation, version, fileName }
  SavePending(pending)
  Prompt { version }
  ArmAutoInstall { epoch }
  TryInstall { pending, source, relaunchHidden, reply }
  ClearPending
  ClearCache(pending)
```

`CheckFinished`、`DownloadFinished` 都带 generation。服务地址变化时 generation 递增，旧任务的结果直接丢弃，不做取消。driver 持有 30 分钟检查、30 秒兜底、snooze 截止和 3 秒沉降计时器；`reduce` 只产出一次性效果。

### 事实输入

每次 `Evaluate`、手动安装和自动安装前，driver 读取当前事实：

```text
nowMs
windowBackground = !is_visible() || is_minimized()
workspaceKnown
workspaceDirty
extensionIdle = ExtensionActivity::is_idle()
```

`windowBackground` 不靠前端猜测；隐藏、显示、最小化都由 Rust 窗口事实决定。窗口事件、dirty 上报、扩展活动变化和 30 秒兜底重试都发送 `Evaluate`。

### 触发点

| 触发 | 来源 | 行为 |
| --- | --- | --- |
| 启动检查 | `setup` 后的定时任务 | 配置了服务地址就检查 |
| 周期检查 | 30 分钟常量 | `idle` / `failed` 时重新检查 |
| 手动检查 | 状态栏 | 发送 `CheckRequested` |
| 服务地址变更 | `RelaySettingsRevision` 的 watch 版本 | 所有订阅者都收到；协调器比较 pending 来源，只有实际变化才清 pending/cache |
| 窗口隐藏 | `handle_window_event` | 发 `Evaluate` |
| 窗口显示 | `show_main_window` | 发 `Evaluate`，Ready 时允许提示 |
| 窗口最小化/恢复 | 窗口 resize 事件 + 兜底重试 | 发 `Evaluate` |
| 未保存状态变化 | 前端命令 | 更新 dirty，发 `Evaluate` |
| 扩展活动变化 | `ExtensionActivity` 的 `Notify` | 进入或结束时发 `Evaluate` |
| snooze 到期 | 定时器 | 发 `Evaluate` |
| 手动安装 | 弹窗 | 发 `ManualInstall` |
| 稍后安装 | 弹窗 | 发 `Defer` |

### 自动安装决策表

| 阶段 | 窗口 | dirty | 扩展 | 行为 |
| --- | --- | --- | --- | --- |
| `ready` | 可见 | 未知或脏 | 任意 | 等待，不提示 |
| `ready` | 可见 | 干净 | 忙 | 等待扩展空闲，不提示 |
| `ready` | 可见 | 干净 | 空闲 | snooze 到期才提示，不自动装 |
| `ready` | 隐藏/最小化 | 未知或脏 | 任意 | 等待，不装 |
| `ready` | 隐藏/最小化 | 干净 | 忙 | 等待扩展空闲 |
| `ready` | 隐藏/最小化 | 干净 | 空闲 | 自动安装，`relaunchHidden=true` |
| 非 `ready` | 任意 | 任意 | 任意 | 不安装 |

提示与手动安装使用同一组前置条件：工作区已确认且无未保存修改、扩展空闲。弹窗出现即表示现在可以安装；条件不满足时只保留状态栏入口，恢复后自动再提示。手动打开弹窗时，条件不满足期间主按钮禁用并说明原因。

窗口隐藏后先等 3 秒再尝试安装，避开刚刚点过的托盘菜单或扩展操作。等待期间窗口重新显示就取消本次自动安装。
自动安装启动失败时保留 pending，显示主窗口，并在状态栏和弹窗提示失败，避免用户在托盘状态只看到进程仍在。

### 手动安装

| 条件 | 结果 |
| --- | --- |
| 非 `ready` | `notReady` |
| 正在安装 | `alreadyInstalling` |
| dirty 或 dirty 未知 | `workspaceDirty` |
| 扩展忙 | `extensionBusy` |
| 以上都满足 | 获取独占地，写隐藏标记（如果窗口在后台），启动安装器，返回 `started` |

手动安装不忽略 dirty。弹窗只负责让用户选择时机，不能替用户放弃未保存内容。

### 稍后安装

- `Defer` 只对 `ready` 生效。
- 写 `snoozedUntil = now + 6h`，原子更新 pending，排 snooze 定时器。
- 窗口隐藏时 snooze 不参与判断，自动安装照常触发。
- 窗口保持可见时，snooze 到期发 `Prompt`；用户再次点稍后则重新计时。
- 从状态栏手动打开弹窗不受 snooze 限制。

## 持久化与启动

### Pending store

模块 `app/update/store.rs`：

- `read()` 区分“不存在”“损坏”和 IO 错误；损坏记录由 `load_valid()` 清理。
- `load_valid()` 读取并校验服务地址、版本、文件名、目标架构和缓存安装包存在；服务地址不一致、过期、缺包或路径不安全的记录会被清理。
- `save()` 使用原子写和 fsync；`clear()` 删除记录。
- `installer_path()` 是唯一路径来源，启动安装和运行中安装共用。
- 安装包侧车记录 relay、版本、文件名、大小和摘要；缺失、被修改或与 pending 不一致时清理重下。

### Relaunch marker

`app_data_dir/Prelay/client-update-relaunch.json`：

```json
{ "version": "0.4.1", "requestedAt": 1790000000000 }
```

- 自动安装且窗口在后台时，在启动安装器前写入。
- 启动时消费并删除；只有“当前版本不低于目标版本”且时间戳在 10 分钟内才返回 `true`。
- 安装失败、版本未变或标记过期时正常显示窗口。
- 手动安装在窗口可见时不写标记；窗口在后台时仍写隐藏标记。

### Install attempt marker

`app_data_dir/Prelay/client-update-attempt.json`：

```json
{ "relayUrl": "https://relay.example.com", "version": "0.4.1", "requestedAt": 1790000000000 }
```

- 启动安装器前原子写入；spawn 失败时清除。
- 启动时若存在同一服务地址、同一版本且 10 分钟内的尝试标记，不重复启动安装器，保留 pending 并显示主窗口提示用户；地址或版本不同时不抑制新的安装。
- 新版本启动后 pending 因版本已前进而被清理；尝试标记同时清除。

### 启动前安装

`app/update/startup.rs` 在 `show_main_window` 之前执行：

1. 读取并校验 pending；pending 的服务地址必须等于当前服务地址。
2. 根据 `start_silently` 决定是否写隐藏标记。
3. 启动 NSIS `/S /R` 并退出；新版本启动。
4. 启动器 spawn 失败、安装包缺失、来源不一致或记录无效时，恢复/清理状态并继续正常启动；spawn 失败后本会话不再自动重试，下一次启动再试。
5. 安装器启动后保留 pending 和一次性 attempt 标记；若安装器失败并回到旧版本，下一次启动不立即重复安装，显示主窗口并提示用户，标记过期后再重试。

启动前安装只读本地 pending 和缓存，不联网。它是独立交付切片，不依赖托盘、dirty 和扩展租约，因为这些状态在窗口建立前都不存在。

## 安全闸门

### 未保存状态

`useWorkspaceExitGuard` 是唯一事实来源：

- 编辑面通过 `register({ close, hasDraft, isBusy })` 登记两个独立事实：`hasDraft` 是有未保存草稿，`isBusy` 是有正在进行、此刻不能离开的操作（加载、安装中）。退出时由两者推导：`isBusy` 为 `blocked`，`hasDraft` 为 `discard`，否则 `allow`。
- `hasUnsavedChanges()` 只汇总编辑面的 `hasDraft` 与 dirty sources；只阻止离开的 `isBusy`（如安装中）和确认框不算未保存修改，避免安装动作把自身状态折算成 dirty。
- `registerDirtySource(dirty)`，给只需要报告未保存修改（草稿或写入进行中）、不需要接管关闭行为的界面使用。
- `requestExit()` 全局离开时汇总 entries 与 dirty sources：有草稿的编辑面需要确认，`isBusy` 直接阻止离开。
- `setup.vue` 注册服务地址草稿；共享抽屉在可见期间注册自己的 `dirty`。
- 新增 `useClientUpdateWorkspace`，把 `hasUnsavedChanges()` 的变化通过 `client_update_workspace_state` 上报 Rust；挂载时先上报首帧。

Rust 未收到首帧时把 dirty 视为未知，自动安装等待。前端报告失败不自动放行，下一次状态变化或挂载重报。

### 扩展活动租约

`extensions/activity.rs` 提供进程级 `ExtensionActivity`：

```text
enter() -> 读租约
try_exclusive() -> Option<写租约>
is_idle() -> bool
changed() -> Future
```

实现用 `tokio::sync::RwLock<()>`、活跃计数和 `Notify`。

- 在异步编排入口持有读租约：`extensions_install` 命令、`extensions_uninstall` 命令、`extensions_policy_sync` 命令，以及后台检查循环的一轮（同时覆盖 `reconcile` 和 `update_all_rules`）。不在 `reconcile` 内部再嵌套获取读租约，避免写者等待时读锁重入死锁。
- 客户端更新安装尝试 `try_exclusive()`；拿不到就推迟，等下一次扩展活动变化或 `Evaluate`。
- 拿到写租约后持有到退出，期间新的扩展操作无法开始。
- 不取消、不杀掉扩展操作；更新永远让扩展先结束。
- 手动安装在扩展忙时返回 `extensionBusy`，不进入等待。

### 崩溃恢复

- `PluginState::Installing`：下一轮对账按需要安装处理，重新下载并覆盖。
- `PluginState::Removing` 且期望状态是 `required`：继续安装，保证必装包收敛到已安装。
- `PluginState::Removing` 且期望状态是 `normal` 或 `deprecated`：计划阶段放进 `auto_uninstall`，继续卸载，不把用户卸载的包装回来。
- 客户端更新不修改扩展状态；强制结束进程后由新版本的启动对账恢复。

## 安装器

所有安装入口收敛到 `app/update/install.rs`：

1. 校验 pending 和安装包。
2. 获取扩展独占租约。
3. 需要隐藏重启时写 relaunch marker。
4. 写入 install attempt marker；pending 保留到新版本启动确认或无效清理。
5. 启动 NSIS `/S /R`。
6. spawn 失败：清除 attempt/marker、保留 pending、返回失败；spawn 成功：退出进程。

服务端只分发 `*-setup.exe` NSIS 包，客户端安装入口也只接受该后缀；删除 MSI `/passive` 分支。未来支持 MSI 时再按 `/qn` 加回。

## 前端

`app/composables/clientUpdate.ts` 改为状态投影：

- 模块级 `status`、`visible`、`dismissedVersion`。
- 订阅 `client-update:status` 和 `client-update:prompt`，挂载时调用 `client_update_status` 取首帧。
- `check()` 调用 `client_update_check`；`install()` 调用 `client_update_install`；`defer()` 调用 `client_update_defer`。
- `client-update:prompt` 由后端决定再提示时机；`UpdateStatus.snoozedUntil` 让前端在状态首帧和重挂载时也不会绕过 snooze。前端清除本地 `dismissedVersion` 后打开弹窗，snooze 到期时同一版本可以再次弹出。
- 弹窗关闭时调用 `defer()`，不直接改 Rust 状态。
- 状态栏根据 `status.phase` 显示检查、下载、就绪、安装中和失败；就绪时点击打开弹窗，安装中不提供操作。

`ClientUpdateDialog` 保留“稍后安装”和“开始安装”。安装结果映射为：

| 结果 | 界面 |
| --- | --- |
| `started` | 保持安装中，等待进程退出 |
| `workspaceDirty` | 提示先保存或关闭未保存修改 |
| `extensionBusy` | 提示扩展操作完成后重试 |
| `notReady` / `alreadyInstalling` | 刷新状态 |
| `failed` | 按 `code` 映射前端文案，保持弹窗 |

`app.vue` 不再调用 `checkAndDownload`。启动检查、定时检查和自动安装判断都在 Rust。

## 代码结构

### Rust

```text
src-tauri/src/
  app/
    mod.rs                 # setup 顺序、窗口显示、命令注册
    state.rs               # NativeState，增加 ExtensionActivity
    update/
      mod.rs               # 对外命令、事件名、协调器句柄
      model.rs             # UpdatePhase/PendingUpdate/UpdateStatus/InstallOutcome
      store.rs             # pending JSON、路径、校验、原子读写
      remote.rs            # 鉴权检查、下载、写缓存
      install.rs           # NSIS 启动、pending 清理/恢复、退出
      relaunch.rs          # 隐藏重启标记
      startup.rs           # 启动前消费 pending
      coordinator/
        mod.rs             # 协调器公开接口和状态快照
        reducer.rs         # UpdateEvent/UpdateEffect/reduce 纯函数
        driver.rs          # 事件循环、定时器、任务、效果执行
  extensions/
    activity.rs            # 扩展读写租约
    install.rs             # 安装实现，由命令持有读租约
    uninstall.rs           # 卸载实现，由命令持有读租约
    policy.rs              # 对账实现；Removing 恢复决策
    checks.rs              # 后台循环，一轮持有读租约
  preferences/
    tray.rs                # hide/show 后通知协调器
```

所有源文件继续满足客户端 450 行上限；`coordinator` 拆成 reducer 和 driver，避免把决策和 I/O 混在一个文件。

### 前端

```text
app/
  app.vue                              # 挂载弹窗，不再发起检查
  composables/
    clientUpdate.ts                    # 状态投影、命令、弹窗开关
    clientUpdateWorkspace.ts           # 上报 hasUnsavedChanges
    workspaceExitGuard.ts              # entries + dirty sources
  components/
    settings/ClientUpdateDialog.vue    # 两个按钮和结果提示
    dashboard/frame/Statusbar.vue      # 阶段展示和手动入口
  pages/setup.vue                      # 注册地址草稿 dirty
  components/providers/sharing/Drawer.vue # 注册共享草稿 dirty
```

### 职责边界

| 文件 | 负责 | 不负责 |
| --- | --- | --- |
| `app/update/coordinator/*` | 状态机、触发点、决策 | 写文件、启动进程、读写窗口 |
| `app/update/store.rs` | pending 持久化和校验 | 判断何时安装 |
| `app/update/remote.rs` | 检查和下载 | 决定是否立即安装 |
| `app/update/install.rs` | 安装器启动和退出 | 选择安装时机 |
| `app/update/startup.rs` | 启动前一次性应用 | 周期性检查 |
| `extensions/activity.rs` | 扩展操作与更新的互斥 | 扩展安装内容 |
| `clientUpdate.ts` | UI 投影和命令调用 | 自动安装决策 |
| `workspaceExitGuard.ts` | 未保存状态事实 | 决定更新是否安装 |

## 影响面

- Rust：`app/update.rs` 拆为 `app/update/`；`app/mod.rs` 调整 setup 顺序；`app/state.rs` 增加扩展租约；`preferences/tray.rs` 增加窗口事件通知；扩展安装、卸载、对账、规则更新接入租约；`policy` 增加 `Removing` 恢复。
- 前端：`clientUpdate.ts` 重写为投影；`ClientUpdateDialog`、`Statusbar`、`app.vue` 调整；`workspaceExitGuard` 增加 dirty source；`setup.vue` 和共享抽屉注册 dirty。
- 测试：Rust 决策表和租约测试（含命令/循环入口持锁、无嵌套读锁）；前端 dirty、弹窗、状态栏测试；真机 NSIS 升级验证。
- 协议、服务端、数据库、发布工作流不变。

## 验证

- Rust 单测：状态机转换（含 `installing` 投影和 blocked/failed 回退）、决策表每一行、generation 丢弃旧结果、snooze 到期、pending 校验与清理、marker 版本/过期、租约互斥和活动唤醒、`Removing` 计划为卸载。
- 前端测试：`hasUnsavedChanges` 覆盖编辑面草稿、dirty source 与进行中操作；状态事件映射；稍后/开始/忙/脏的结果；`app-shell` 不再依赖 `client_update_prepare`。
- 真机升级：可见弹窗→稍后→关闭到托盘自动装→重启隐藏；可见直接装→重启显示；静默启动→自动装→仍隐藏；脏表单→推迟；扩展安装中→推迟；强制结束进程→下次启动恢复。
- 命令：`cargo fmt`、严格 Clippy、`cargo test --all-targets --all-features`，以及 `bun test`、`bun run lint`、`bun run typecheck`、`bun run format:check`。真实 NSIS 行为只能真机验证，单元测试不替代。

## 风险与回退

- 启动前安装会先退出旧进程。安装器失败时用户需要重新启动一次；通过启动前校验、保留 pending、install attempt marker 和本会话抑制自动重试避免循环。
- 隐藏窗口的 WebView2 定时器不可靠：检查、安装决策和重试都在 Rust。
- 租约范围过大可能让更新等待较久：扩展操作有 HTTP 超时；更新只等待，不抢断，超时后保持 `ready` 等下一次触发。
- dirty 覆盖不全：setup 和共享抽屉纳入统一 registry，并用测试锁定。
- marker 误判：版本和时间戳双条件，启动时消费。
- 单实例与安装器重启竞态：真机验证；单实例插件先处理第二实例，启动安装只在第一个实例执行。
- 回退：不改协议和持久数据，代码回退即可；旧版本会忽略新的 pending 和 marker 文件。

## 交付切片

| 切片 | 内容 | 依赖 | 独立验收 |
| --- | --- | --- | --- |
| 共享原语 | pending store、安装器启动、relaunch marker、版本校验 | 无 | 单测覆盖读写、校验、marker |
| 启动前安装 | `startup.rs`、`setup` 顺序 | 共享原语 | 有效 pending 先装；无效则正常启动 |
| 协调器与远程 | `UpdateCoordinator`、检查/下载、状态事件、前端投影 | 共享原语 | 启动检查、下载、Ready、失败重试 |
| 扩展租约 | `ExtensionActivity`、命令/循环入口接入、`Removing` 恢复 | 无 | 扩展操作互斥；Removing 普通包不被重装、required 包仍收敛；空闲可唤醒 |
| dirty 与手动安装 | workspace dirty registry、安装结果 | 协调器 | 脏状态阻止安装；手动结果正确映射 |
| 托盘自动安装 | hide/show 触发、隐藏标记、静默重启 | 协调器、dirty、租约 | 托盘更新不弹窗、不抢焦点 |
| 稍后与启动覆盖 | snooze、6 小时再提示、启动安装 | 托盘自动安装 | 稍后到期再提示；下次启动先装 |

前三个切片可以先落地并独立验证；后四个共享同一个协调器状态，不新增第二套更新流程。
