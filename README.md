# Crafyx extension SDK

SDK 将扩展的 Rust 内核、NSH 配置页面、公开契约和打包工具放在同一仓库。一个扩展包可以声明多个执行入口，每个入口独立声明运行契约、权限和宿主位置。

## 开发入口

音源作者阅读[创建音源扩展](docs/create-extension.md)，TS/TSX 场景作者阅读[创建播放场景](docs/create-playback-scene.md)。页面作者使用 `crafyx-extension-ui` NSHM 模块，内核作者使用 `extension-sdk` Rust crate。CLI `crafyx-extension` 负责初始化、检查、构建、签名和开发连接。

SDK 0.3.0 的源码消费使用 `init --sdk-path`。默认初始化依赖 Git 的 `v0.3.0` 标签，使用该方式前需要发布对应标签。播放器须实现 schema 3、多入口装配和[页面宿主协议](docs/page-protocol.md)，才能安装并打开本版扩展页面。

`SDK` 仓库、Rust crate、WIT 与 CLI 当前版本为 `0.3.0`，播放场景依赖的 `crafyx-extension-ui` NSHM 模块版本为 `0.4.0`，其对应远程标签尚未发布。

播放场景使用场景 API 1.0.0，以目标播放器的 NSH 版本构建和签名。创建时指定 `--template playback-scene --sdk-path <SDK源码路径>`。远程标签发布后，可用 `--sdk-version` 选择 UI 模块版本。场景工程只构建 TSX，复用签名包与开发连接。

连续运行 `crafyx-extension dev` 时按 Ctrl+C 会关闭本次已确认的开发预览，再退出 CLI。`--once` 只发布并打开预览后退出，预览仍由播放器持有。

## 目录

| 目录 | 职责 |
| --- | --- |
| `wit/` | 版本化的 WASM 业务契约与标准平台契约 |
| `rust/crates/spec/` | `extension-core`，清单、页面和开发协议 |
| `rust/crates/sdk-rs/` | `extension-sdk`，Rust 作者 API 与 WIT 绑定 |
| `rust/crates/package/` | `crafyx-extension-package`，摘要、签名与安全归档 |
| `rust/crates/cli/` | CLI 与唯一的工程模板源码 |
| `packages/ui/` | 页面 NSHM 模块及真实 NSH 测试 |
| `schema/` | 从 Rust 协议生成的 JSON Schema |
| `examples/` | 独立 Rust 示例和失败行为样例 |

根 `nsh.json` 发布纯 TSX NSHM 模块。Cargo workspace 位于 `rust/`，因此 NSHM 解析根目录时不会把页面 SDK 当作 Rust 原生模块。

## 契约

清单使用 schema 3，包含 Skills、MCP 连接模板和通用 NSH UI surface 贡献。静态 Skill 与 HTTP MCP 贡献不声明执行入口。本地 MCP 必须绑定 `mcp_server_stdio` 入口，以该入口的 `path` 为程序，并请求精确匹配的 `process_exec` 能力。通用 UI surface 使用独立的 `nsh_ui_surface` 入口；音源配置继续使用 `configuration_page`。这些声明不授予宿主资源、网络或进程权限。

页面桥使用 protocol 2，支持页面 API 2.0.0 和 2.1.0（配置页工具栏动作图标）；场景桥使用 protocol 1。`defineUiSurface` 为通用页面提供环境、就绪、关闭和清理接口。UI 模块声明兼容 NSH 0.7、0.8、0.9、0.10、0.11 和 0.12。扩展包的 `nsh_version` 独立声明目标播放器的运行时版本。音源业务 WIT 为 0.3.0，其他贡献按各自入口契约确定版本。CLI 的 Component 平台检查采用 WASI 0.2.12，和 Wasmtime 51 的标准 p2 world 对应。该工具链组合已用于 Rust 1.100 的 `wasm32-wasip2` 构建。其他 WASI 版本需要新增经过验证的平台契约。

参阅[清单参考](schema/README.md)、[页面协议](docs/page-protocol.md)、[场景协议](docs/scene-protocol.md)、[开发协议](docs/development-protocol.md)和[分发与维护](docs/distribution.md)。

## 许可证

项目使用 Apache-2.0，见 [LICENSE](LICENSE)。WASI 平台文件的上游来源和许可证位于 [wit/platform/wasi-0.2.12](wit/platform/wasi-0.2.12/README.md)。
