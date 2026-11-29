# Crafyx extension SDK

SDK 将扩展的 Rust 内核、NSH 配置页面、公开契约和打包工具放在同一仓库。一个扩展包可以声明多个执行入口，每个入口独立声明运行契约、权限和宿主位置。

## 开发入口

先阅读[创建音源扩展](docs/create-extension.md)。页面作者使用 `crafyx-extension-ui` NSHM 模块，内核作者使用 `extension-sdk` Rust crate。CLI `crafyx-extension` 负责初始化、检查、构建、签名和开发连接。

SDK 0.3.0 的源码消费使用 `init --sdk-path`。默认初始化依赖 Git 的 `v0.3.0` 标签，使用该方式前需要发布对应标签。播放器须实现 schema 3、多入口装配和[页面宿主协议](docs/page-protocol.md)，才能安装并打开本版扩展页面。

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

清单使用 schema 3。页面桥使用 protocol 2，支持页面 API 2.0.0 和 2.1.0（工具栏动作图标）。页面运行依赖 NSH `=0.7.0`。音源业务 WIT 为 0.3.0，其他贡献按各自入口契约确定版本。CLI 的 Component 平台检查采用 WASI 0.2.12，和 Wasmtime 51 的标准 p2 world 对应。该工具链组合已用于 Rust 1.100 的 `wasm32-wasip2` 构建。其他 WASI 版本需要新增经过验证的平台契约。

参阅[清单参考](schema/README.md)、[页面协议](docs/page-protocol.md)、[开发协议](docs/development-protocol.md)和[分发与维护](docs/distribution.md)。

## 许可证

项目使用 Apache-2.0，见 [LICENSE](LICENSE)。WASI 平台文件的上游来源和许可证位于 [wit/platform/wasi-0.2.12](wit/platform/wasi-0.2.12/README.md)。
