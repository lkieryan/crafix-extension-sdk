# extension-core

公开契约 crate，包含 schema 3 多入口清单、贡献 registry、能力声明、音乐 DTO、页面 protocol 2 与开发 protocol 1。

宿主使用 `ExtensionManifest::normalize` 验证清单，按入口契约使用 `PageRequest::parse` 或 `UiSurfaceRequest::parse` 解析页面请求。`codegen` feature 为配置页和通用 UI surface 消息生成 JSON Schema 与 TypeScript 类型。普通消费者不需启用该 feature。

详见仓库的 `docs/page-protocol.md`、`docs/development-protocol.md` 和 `schema/README.md`。
