# SDK 分发与维护

Rust crate 的发布顺序为 `extension-core`、`extension-sdk` 与 `crafyx-extension-package`、`crafyx-extension-cli`。版本均为 0.3.0。根 `nsh.json` 发布 `crafyx-extension-ui`，默认工程模板引用同仓 `v0.3.0` Git 标签。

## 生成文件

根 `wit/` 是 WIT 的唯一维护源。`scripts/sync-wit.py` 把业务快照复制到 `rust/crates/sdk-rs/wit/`，并为 CLI 生成嵌入的业务及平台 WIT。Rust crate 发布时包含这些文件，因此解包后的 SDK 不依赖原仓库路径。

在 SDK 根目录运行以下命令生成和检查协议文件。

```sh
python3 scripts/sync-wit.py
cargo run --manifest-path rust/Cargo.toml -p extension-core --features codegen --bin export_contracts -- .
python3 scripts/sync-wit.py --check
cargo run --manifest-path rust/Cargo.toml -p extension-core --features codegen --bin export_contracts -- . --check
```

`codegen` 是可选 feature。普通内核构建不需要 TypeScript 和 schema 生成依赖。生成检查比较内容、缺失文件和多余文件，不能只比较时间戳。

## 验证

以下命令在 SDK 根目录运行。

```sh
cargo test --manifest-path rust/Cargo.toml -p extension-core -p crafyx-extension-package -p crafyx-extension-cli
cargo test --manifest-path rust/Cargo.toml -p extension-sdk --features component-music-provider
nsh check packages/ui/tests
nsh test packages/ui/tests --jobs 1
```

同一个最终 WASM 产物只启用一个注册入口 feature。分别构建示例，避免 Cargo feature 合并把多个 WIT world 链接进同一二进制。

发布验收还需将 `.crate` 解包到仓库外的目录并编译消费者，运行 `init --sdk-path`、`check`、`build`、`pack`，验证签名包内容及 tamper 拒绝。真实播放器中的页面权限、配置事务、字体资源及移动端 UI 属于宿主集成验收。

## 主仓迁移

Rust 路径依赖改到 `rust/crates/*`。主仓清单调用方使用 `NormalizedExtensionManifest.entries` 逐入口装配运行时和权限。静态 Skill 和 HTTP MCP 声明不绑定执行入口。本地 MCP 通过 `entry_id` 绑定 `McpServerStdio`，程序从入口 `path` 读取，`transport.args` 逐项传递。入口的精确 `ProcessExec` 请求不代替宿主的实际授权检查。

通用 NSH UI 贡献通过 `entry_id` 绑定 `NshUiSurface`，音源仍通过 `configuration_page` 绑定 `ConfigurationPage`。使用 `ExtensionContributionRef` 作为贡献身份，使用 `ExtensionEntryRef` 表示入口引用。manifest 不授予资源读取、网络连接或进程执行权限。

宿主按入口契约采用 `PageRequest::parse` 或 `UiSurfaceRequest::parse` 作为 bridge 输入边界，并实现页面和开发协议。通用 surface 通过现有页面通道传递环境和生命周期消息，不提供配置状态。schema 2 与包级单入口字段不再由 SDK 解析。主仓需整体迁移这些调用方后再集成本 SDK 版本。
