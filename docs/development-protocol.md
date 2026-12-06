# 扩展开发协议

`rust/crates/spec/src/development.rs` 定义开发协议 1。CLI 使用数值 loopback IP 和显式端口连接，禁用 HTTP 代理和重定向。每个请求携带令牌文件中的 Bearer token。

## 握手

`GET /v1/extension-development` 返回 `DevelopmentHandshake`。客户端要求 `protocol_version = 1`、`manifest_schema = 3`、`page_protocol = 2`。不支持这些值时连接失败。

播放场景工程在 GET 请求携带 `X-Crafyx-Scene-Protocol: 1`，并要求响应中的可选字段 `scene_protocol = 1`。宿主仅对协商该协议的请求发送此字段，以兼容拒绝未知字段的旧配置页 CLI。旧宿主缺少该字段时，配置页仍可开发，场景开发连接会被拒绝。

## 上传

`PUT /v1/extension-development` 接收 `DevelopmentPackage`。`files` 按包内相对路径存放 Base64 内容，`checksums_base64` 包含 `Checksums::to_bytes` 产生的原始清单。`package_digest` 等于 `crafyx_extension_package::package_digest` 对这些清单字节计算的 SHA-256。

宿主验证文件路径、大小、数量、清单和每个文件摘要。开发会话通过令牌授权，上传内容不带发布者签名。该协议不能作为普通用户的免签安装接口。

成功响应为 `DevelopmentReceipt`，包含非空 `session_id`、匹配的 `package_digest`，以及与工程入口对应的打开状态。配置页要求 `configuration_page_opened = true`，播放场景要求 `playback_scene_opened = true`。宿主仅在目标界面实际打开后确认。播放场景须同时通过 guest ready 和可信原生首帧确认。替换上传时，宿主负责结束上一版本的页面或场景会话。

## 日志

`GET /v1/extension-development/events?session_id=...&after=...` 返回 `DevelopmentEvents`。`next_cursor` 单调递增。每条日志的 `sequence` 大于请求游标，且不大于响应游标。日志包括 `level`、`source`、`message` 和可选文件、行、列。

`state` 为 `active` 或 `closed`。CLI 按游标读取并显示日志，收到关闭状态时报告会话结束。`--once` 在上传确认后读取一次日志并退出，页面会话由宿主生命周期继续管理。持续开发模式每秒检查一次源码与日志。

宿主端开发服务、实际页面装配和授权界面由播放器提供。SDK 的 CLI 和类型不替代这些实现。
