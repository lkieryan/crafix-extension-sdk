# 播放场景协议

Rust 契约定义在 [scene.rs](../rust/crates/spec/src/scene.rs)，JSON Schema 与 TypeScript 类型由 `export_contracts` 生成。场景 API 是 `1.0.0`，桥协议版本是 `1`，channel 是 `crafyx.extension.scene`，事件名是 `crafyx.extension.scene.event`。单条消息上限为 256 KiB。

整数标识、revision、数量和范围字段使用 `u32`，取值为 0 至 4294967295；请求号及状态、环境和范围响应的 revision 还须大于 0。歌曲标题和专辑名最多 16384 UTF-8 字节，每个歌手名最多 4096 字节。歌词正文、译文和音译各最多 32768 字节，每个词最多 4096 字节。标识及设置字符串按 Unicode 标量计数，设置值最多 4096 个标量。字符串不能含未配对 surrogate。

Rust `Option` 字段在 JSON 中可省略或传 `null`，含义相同。SDK 在场景解析边界统一返回 `null`，包括请求 `track_id`、状态 `track`、队列 `current_item_id`、歌曲 `album`、`duration_ms`、`cover_handle`、`favorite`，以及歌词 `start_ms`、`end_ms`、`translation` 和 `phonetic`。严格对象拒绝契约以外的字段。

## 会话和就绪

宿主用 `SceneBootstrap` 创建同进程内的独立 NSH VM。bootstrap 包含 `protocol_version`、`session_id`、`package_digest`、`scene_id`、`environment`、已授予 `capabilities`、`state` 和本场景 `settings`。`scene_id` 是宿主给出的稳定标识，作者不解析其格式。

guest 发出 `Ready { snapshot_revision }`，表示该状态对应的初始数据和布局已经可用。它不能证明用户已看见原生画面。原生容器另行向宿主确认相同 session 和状态的实际首帧。当前场景与候选场景由宿主协调，只有必要条件均满足才切换。guest 没有 `mounted` 或 `frame_ready` 命令。

作者须等待正在展示的初始图片触发 `Image.onLoad`，再用 `ViewRef.measure()` 等待数据更新后的布局，随后调用 `scene.ready()`。解析资源 URI 本身不表示图片已加载。没有歌曲或封面的合法状态直接等待布局。

停用、卸载、撤权、替换和关闭时，宿主发出 `Closed`，结束会话并释放 VM、消息订阅和资源。guest owner 释放时发送 `Detach` 并取消本地在途操作。旧 session 的事件和响应不得更改当前实例。

## 状态、文档与环境

`SceneState` 是轻量完整快照。`revision` 在状态变化时单调递增。`track.identity` 表示当前歌曲身份，`playback` 包含状态、位置毫秒、宿主单调时钟锚点、倍率和播放模式。`capabilities` 是当前歌曲实际可执行的播放操作。

`track.favorite` 为布尔值或 `null`，未确认或不支持收藏时为 `null`；是否允许切换收藏仍由 `capabilities` 中的 `toggle_favorite` 表达。

歌词摘要包含文档 `version` 与 `total_lines`；队列摘要包含独立 `version`、`total_items` 和 `current_item_id`。播放位置变化不改变歌词或队列版本。两种文档用范围读取，每段最多 128 项。歌词行保留译文、音译、行时间和逐词时间。队列项提供稳定 `item_id` 及歌曲值。

宿主可为消息大小限制返回少于请求 limit 的非空连续分段，调用方按实际数量继续读取。只有 offset 已到文档末尾时才能返回空段，不能以空成功替代剩余内容。

`SceneEnvironment` 提供主题明暗、语言、视口、缩放、减少动态效果偏好、可见状态、宿主单调时钟、宿主控制区 insets、底部保留空间和当前歌词／队列视图。环境拥有自己的 revision。歌词翻译、音译与字号偏好位于 `state.lyrics_preferences`。

## 请求和权限

`SceneRequest` 使用 `session_id`、递增 `request_id`、`snapshot_revision`、`track_id` 和带 `kind` 标签的 `command`。`SceneResponse` 回传相同 session 和请求号，以及带 `kind` 的 `result`。错误通过 `SceneResult::Error` 返回。

| command | 必要权限 | 额外约束 |
| --- | --- | --- |
| ready、detach | 无 | ready revision 与请求中的 revision 相同 |
| read_lyrics | lyrics_read | 当前歌曲身份和歌词文档版本相同 |
| read_queue | queue_read | 当前歌曲身份和队列版本相同 |
| resolve_resource | resource_read | 当前歌曲身份及会话拥有的句柄 |
| update_settings | settings_write | 本场景 settings revision 相同，完整值通过 schema |
| playback | playback_control | 当前歌曲身份相同，操作可用，队列播放另校验队列版本 |

`playback_read` 允许读取歌曲与播放状态，`settings_read` 允许读取本场景设置。场景入口仅允许这些场景权限，不能请求网络、进程、文件、秘密或音源配置能力。

宿主拒绝未来 snapshot revision。历史 revision 仅在相应身份与文档版本仍匹配时有效。位置更新后，同一歌曲与文档的范围请求仍可完成。歌词、队列或歌曲变化会取消与旧数据绑定的在途读取，迟到结果不更新界面。设置拥有独立 revision，不随歌曲进度变化失效。

`playback` 支持 `pause`、`resume`、`seek`、`next`、`previous`、`set_mode`、`toggle_favorite` 和 `start_queue_item`。请求只由明确用户操作触发。宿主按 session 和请求号去重，结束会话后拒绝旧请求。网络或桥调用失败可能意味着结果未知，guest 不自动重放写操作。

## 资源与设置

资源句柄是宿主授权的 opaque 值。`Resource` 结果提供句柄与规范 `asset:/` 来源，通过当前 VM 的 assets resolver 读取。宿主将来源限定到当前场景会话，拒绝任意本地路径、URL、Blob、路径穿越及跨会话资源访问。

JavaScript 入口与最多 64 个 chunk 必须位于同一目录，源码须为 UTF-8，总大小最多 8 MiB。嵌套 JavaScript chunk 不可执行，包检查与打包会拒绝。入口 source map 单独限为 8 MiB。同目录 `assets/` 下可嵌套图片等资源，每个资源最多 8 MiB。数值常量由 `scene.rs` 的 `MAX_SCENE_SOURCE_BYTES` 与 `MAX_SCENE_CHUNKS` 维护。

设置 schema 是包内 TOML，类型定义在 [scene_settings.rs](../rust/crates/spec/src/scene_settings.rs)。每个场景最多 64 个字段，值为 JSON-safe 布尔、数值或字符串。默认值、请求补丁和合并后保存的完整设置对象都不得超过 64 KiB，按 `JSON.stringify` 结果的 UTF-8 字节计数。`UpdateSettings` 的成功结果必须携带新的 settings revision 与实际保存的完整值；`Accepted` 不能替代保存结果。

## 开发协议兼容

[开发协议](development-protocol.md) 的握手增加可选 `scene_protocol`。场景 CLI 使用 `X-Crafyx-Scene-Protocol: 1` 请求协商，并要求响应值为 `1`；未协商时宿主省略该字段，使配置页客户端继续使用既有 page protocol。开发上传回执增加 `playback_scene_opened`，默认 false 且序列化时省略，场景开发入口要求 true。新贡献点仍使用 schema 3；不认识 `playback_scenes` 或 `playback_scene` 的旧客户端拒绝该包。
