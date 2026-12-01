# Prelay Client

Prelay 的 Windows 桌面客户端，使用 Tauri 2、Nuxt 4 和 Tailwind 4 管理 Provider、Interface 与本机身份凭据。

## 身份

客户端注册身份时上报计算机加入的完整 DNS 域名（如 `rd.kim`），不读取 NetBIOS 域名。未加入域、处于工作组或读取失败时不上报域。

## 开发

依赖从公司内网 registry 安装，首次安装前需要具备内网访问和源认证条件。

```text
bun install --frozen-lockfile
bun run tauri dev
```

原生层通过 `crates/protocol` Git 子模块依赖 `prelay-protocol`。首次克隆后初始化子模块，再执行 Rust 构建、测试或打包：

```text
git submodule update --init --recursive
```

## 验证

```text
bun test
bun run typecheck
bun run lint
bun run format:check
bun run generate
```
