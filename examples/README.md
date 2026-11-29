# Rust 扩展示例

这些示例演示公开契约和失败行为，不包含实际第三方音源服务。作者工程由 `crafyx-extension init` 生成，模板唯一源码位于 `rust/crates/cli/templates/`。

`rust-music-provider` 演示 WIT 0.3.0 音源契约。其余正常示例包含歌词、存储、远程播放、标签和播放钩子。`rust-crashy-lyrics-provider`、`rust-crashy-fetch-lyrics-provider` 和 `rust-denied-lyrics-provider` 用于验证异常及权限拒绝。

在 SDK 根目录选择一个 package 构建，避免同时注册多个 world。

```sh
cargo build --manifest-path rust/Cargo.toml -p example-rust-music-provider --target wasm32-wasip2
```
