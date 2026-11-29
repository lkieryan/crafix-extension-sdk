# extension-sdk

Rust 作者 API 包含业务类型、运行请求上下文、宿主能力调用和 WIT 注册入口。crate 内的 `wit/` 由仓库 canonical 快照生成，可独立发布和编译。

| Feature | 注册宏 | WIT |
| --- | --- | --- |
| `component-music-provider` | `register_music_provider_extension!` | 0.3.0 |
| `component-storage-provider` | `register_storage_provider_extension!` | 0.1.3 |
| `component-lyrics-provider` | `register_lyrics_provider_extension!` | 0.1.3 |
| `component-remote-player` | `register_remote_player_extension!` | 0.1.3 |
| `component-tag-runtime-contribution` | `register_tag_runtime_contribution_extension!` | 0.1.3 |
| `component-playback-hook` | `register_playback_hook_extension!` | 0.1.3 |

每个最终组件选择一个注册入口。音源作者实现 `music_provider::MusicProvider` 与 `Runtime`，根据实际实现声明 capabilities。请求携带配置、凭据和取消等宿主上下文。沙箱授权、安装和持久化由宿主实现。

组件使用 `wasm32-wasip2`。CLI 当前验证标准 WASI 0.2.12 平台契约，业务 WIT 版本根据清单入口分别检查。配置页面由同仓 `crafyx-extension-ui` NSHM 模块提供。
