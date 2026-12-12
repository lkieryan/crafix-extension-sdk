# {{name}}

使用 NSH {{nsh_version}} 和 `crafyx-extension-ui/scene` 编写播放场景。歌曲、封面、完整歌词和队列来自播放器当前会话。点击有时间的歌词可跳转，点击队列歌曲可播放。播放器的歌词翻译、音译、字号和歌词／队列视图会同步到场景。

在场景工程根目录运行：

```sh
crafyx-extension check --project .
crafyx-extension build --project . --output dist/package
crafyx-extension pack --project . --output dist/{{name}}.tar.gz --key-id your-key-id --key-file /outside/project/signing.key
crafyx-extension public-key --key-id your-key-id --key-file /outside/project/signing.key > dist/author-public-key.json
```

`check` 和 `build` 只构建 TSX 场景，不需要 Rust 或 WASM target。签名密钥须放在工程之外。

先启动播放器的本机开发会话。在播放器主项目的 `apps/player-client` 目录运行以下命令，并保持进程运行：

```sh
pnpm dev:extension
```

该命令启动使用独立数据目录的桌面播放器，并输出开发 endpoint 和 token 文件路径。不要复制或公开 token 内容。

另开终端，在场景工程根目录运行 `dev`，并使用播放器输出的地址和 token 文件路径：

```sh
crafyx-extension dev --project . --endpoint '<播放器输出的地址>' --token-file '<播放器输出的 token 文件路径>'
```

`dev` 通过本机回环地址连接开发会话，将场景上传到桌面播放器，并在文件变化后重新构建和打开场景。临时信任只用于开发会话。开发预览中的场景选择不会覆盖播放器已保存的 `selected_id`，场景设置仍可正常保存。

将 `author-public-key.json` 交给安装者导入作者公钥。签名与导出使用相同的 `--key-id` 和 32 字节 Ed25519 seed 文件，支持原始字节或 Base64 文本。导出的 JSON 只包含公钥。

`scene.settings.toml` 定义本场景设置，宿主验证并持久化。`assets/preview.svg` 是场景选择器中的静态预览，可替换为自己的静态图片。修改后重新构建和签名。

模板等待初始数据、封面 `onLoad` 及 `ViewRef.measure()` 完成后调用 `scene.ready()`。没有歌曲或封面时直接等待布局。播放器还会等待原生首帧才切换。场景通过版本化值和资源句柄工作，不导入播放器内部模块。资源来源是当前会话的 `asset:/` 地址，卸载或结束会话后失效。

入口与最多 64 个 JavaScript chunk 放在同一目录，UTF-8 源码总大小最多 8 MiB。source map 单独限为 8 MiB。同目录 `assets/` 可包含嵌套图片等资源，每个资源最多 8 MiB。嵌套 JavaScript chunk 会在 `check` 和 `pack` 时被拒绝。
