# 页面宿主协议

`rust/crates/spec/src/page.rs` 和 `surface.rs` 定义 protocol 2。`schema/` 中的 JSON Schema 与 `packages/ui/src/internal/generated/` 中的类型由 Rust 契约生成。传输通道为 `crafyx.extension.page`，事件通道为 `crafyx.extension.page.event`。单条消息最多 256 KiB，JSON 深度最多 32 层。

## 页面身份

宿主通过 NSH `host.params` 提供 `PageBootstrap`。字段 `page_id` 标识本次配置页面会话，`package_digest` 为包内原始 `checksums.json` 字节的 SHA-256。会话同时绑定当前主体、配置目标、入口和包版本。绑定、权限判断与凭据保管属于宿主。

页面 SDK 先订阅事件，再请求完整快照。后续环境按 `revision` 单调更新，配置按 `sequence` 单调更新。其他页面的事件与过期快照不会覆盖当前状态。公开快照在运行时递归冻结，在 TypeScript 中递归只读。作者使用独立状态保存草稿。

## 通用 UI surface

`nsh_ui_surface` 入口使用 `UiSurfaceBootstrap`，包含协议版本、`page_id`、`package_digest` 和 `PageEnvironment`。宿主按入口契约选择消息类型，通用 surface 与配置页共享传输通道、环境类型、关闭原因和错误类型。

作者使用 `defineUiSurface(surface => ...)` 定义页面，或在 NSH owner 内调用 `connectUiSurface()`。`ready` 等待宿主环境快照；`environment` 是只读 Accessor；`closed` 返回宿主确认的关闭原因或 `null`；`error` 返回最近一次请求或协议错误。通用 surface 不带 `ConfigurationState`。

`UiSurfaceCommand` 只接受 `refresh`、`detach` 和 `request_close`。`UiSurfaceRequest::parse` 校验消息字节限制、字段和标识符。宿主仍须核对请求是否属于当前入口、主体和会话。`requestClose()` 等待 `accepted` 或 `closed`；`accepted` 只代表宿主已接收请求，后续关闭事件才设置 `closed`。事件只有环境更新和关闭。配置操作、工具栏动作和任意宿主命令不属于该接口。

`dispose()` 和 owner 卸载取消本地等待、注销事件，并发送一次 `detach`。本地释放不会推断宿主关闭原因。宿主确认关闭后，SDK 拒绝后续请求并忽略迟到消息。宿主必须在页面失联、权限撤销或包替换时独立回收会话。

## 配置生命周期

`ConfigurationState` 包含公开配置、显示名称、启用状态、账户标签、原配置能否复用已有凭据（`can_reuse_saved_credential`）和配置阶段。阶段为 `editing`、`authorizing`、`committing`、`committed` 或 `closed`。授权阶段的步骤为输入、外部授权、进度或就绪。

所有配置写入携带宿主最近确认的 `expected_revision`。`authorize(draft)` 用公开草稿建立授权候选。`submit(input)` 只推进当前授权步骤。授权就绪不会保存配置；`commit(draft)` 仅在返回 `committed` 状态及提交回执后成功。`cancelAuthorization()` 取消候选，不修改已保存的音源。`openAuthorization` 请求宿主打开当前授权步骤中的地址，页面不提供任意外部 URL。

`PageRequest::parse` 是 Rust 宿主的输入入口。它校验消息字节限制、JSON 结构、深度、标识符长度和动作唯一性。宿主仍须校验请求是否属于当前页面、当前主体和当前授权范围，并执行版本冲突判断。

`PageError` 提供稳定错误码、可显示消息、字段错误和可选 `operation_id`。无法确认调用结果时，SDK 返回 `outcome_unknown`，不自动重发写入。作者应刷新宿主状态，确认是否已提交后再决定下一步。

页面卸载会发送 `detach`，取消本地等待并注销事件。宿主关闭、替换包、撤销权限或令牌过期时须终止页面会话。`detach` 不表示已回滚此前写入。宿主必须在页面进程失联时独立回收会话资源。

## 页面动作

宿主保留标题、导航和关闭等窗口职责。作者使用 `setActions` 注册最多八个具有唯一 ID 的动作，由宿主渲染操作区域。SDK 为每次发布生成 `actions_revision`。宿主回传动作事件时须保留该代次，防止旧按钮事件调用同 ID 的新回调。

配置页入口声明 `api_version = "2.1.0"` 后，动作可以设置 `icon: 'key'`（钥匙）或 `icon: 'check'`（勾号）。`label` 仍须提供本地化的动作名称。桌面工具栏有图标时显示图标，用 `label` 提供无障碍名称；未指定图标时显示文字。手机的「更多」菜单始终显示 `label`。只发布文字动作的页面仍可使用 API 2.0.0。

`setDirty` 告知宿主页面存在未保存草稿。`requestClose` 交由宿主处理关闭确认。动作回调由页面作者实现，写入仍通过配置 API。

## 环境

`PageEnvironment` 包含颜色方案、语义 token、字体族、字号、行高、字体资源引用、语言、文字方向、文字缩放、动效偏好、可用视口和安全区域。

`bindPageEnvironment` 使用 NSH `setTheme` 和 `setColorScheme` 应用 token、`font-sans` 与 `font-mono`。可传入作者的基础 `Theme`，宿主 token 覆盖同名值并保留作者自己的 token。非法主题通过返回的错误 Accessor 报告，后续有效更新可恢复。

字号、行高、文字缩放、方向、安全区域和动效字段由组件消费，不会自动改变作者所有样式。宿主先注册 `FontResource.handle` 对应的字体，再发送环境。页面不能把该句柄当作任意下载地址。

`NativeCatalog` 使用 `abi_version`、`platform` 和组件 ID 到契约版本号的映射。nsh-kit 的原生目录使用 `abiVersion` 字段，作者将 `native_catalog` 转成 `{ abiVersion: env.native_catalog.abi_version, platform: env.native_catalog.platform, components: env.native_catalog.components }`，再交给同一份组件库的 Provider。页面 SDK 不创建另一套组件库 Context。

使用 Crafyx UI 时，在页面 `nsh.json` 的 `theme` 指向该依赖的 `theme.json`，让 NSH 编译器识别组件使用的 token。运行时从 `crafyx-ui/theme` 导入 `theme`，调用 `bindPageEnvironment(page.environment, theme)`。

## 加载要求

宿主从已验证的包内容读取 JavaScript `bundle.js` 与关联资源。SDK 包工具拒绝 `.nshc` 字节码。NSH 的未受信字节码加载不能作为第三方页面入口。

宿主必须按入口绑定受限 bridge，不能把整个 Store、完整宿主命令集合或原生能力直接交给页面。NSH capability 声明是作者需求，实际授权由宿主决定。schema 3 的 `configuration_page` 和 `nsh_ui_surface` 均使用 `NshSurface` 位置，由入口契约区分配置页和通用界面。
