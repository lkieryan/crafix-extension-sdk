# 创建播放场景

播放场景是独立的 TS/TSX NSH 工程，使用 `crafyx-extension-ui/scene`。播放器向场景提供当前歌曲、封面句柄、完整歌词、播放队列、时钟锚点、环境和本场景设置。场景只接收版本化值，并通过受控命令请求播放操作。

## 创建工程

安装目标播放器使用的 NSH 版本。以下示例从 SDK 根目录运行，面向使用 NSH 0.10.0 的播放器。UI 模块 0.4.0 的远程标签发布前，使用本地源码路径。

```sh
cargo install --path rust/crates/cli
crafyx-extension init ../my-scene --template playback-scene --sdk-path "$PWD" --nsh-version 0.10.0
```

初始化生成 `ui/scene.tsx`、`ui/nsh.json`、`ui/tsconfig.json`、`scene.settings.toml`、`assets/preview.svg`、`extension.toml` 和 `extension.build.toml`，并执行 NSH 类型检查。这个模板没有 Rust 内核，也不需要 WASM target。

CLI 在 `extension.toml` 的 `[entries.scene]` 中写入 `nsh_version = "=0.10.0"`。省略 `--nsh-version` 时默认写入 `"=0.8.0"`。请在 [SDK 支持范围](../nsh.json)内指定完整版本号，格式为 `主版本.次版本.修订号`，不能带 `=`、预发布标识或构建元数据。

已有工程迁移到 NSH 0.10.0 时，将源清单中的 `nsh_version` 改为 `"=0.10.0"`，再用 NSH 0.10.0 重新构建和签名。直接修改包内清单会使签名校验失败。

远程 UI 模块版本由 `--sdk-version` 指定，默认 `0.4.0`，对应 Git 标签 `v0.4.0`。只有对应标签已发布后，才能省略 `--sdk-path` 使用远程依赖。`--sdk-path` 优先于远程版本。

## 数据与交互

`definePlaybackScene` 在 NSH owner 范围内创建独立会话。`scene.state()` 和 `scene.environment()` 是响应式值，`scene.settings()` 是宿主已确认保存的设置。

```tsx
import { mount, View, Text, type ViewRef } from 'nsh';
import { definePlaybackScene, createSceneClock } from 'crafyx-extension-ui/scene';

const Scene = definePlaybackScene(scene => {
  const position = createSceneClock(scene);
  let root: ViewRef | undefined;
  scene.lyrics.readAll().then(async lines => {
    console.info(`Loaded ${lines.length} lyric lines`);
    if (!root) throw new Error('Scene root is not attached');
    if (await root.measure()) await scene.ready();
  }).catch(error => console.warn('Initial scene data unavailable', error.code));
  return <View ref={view => { root = view; }}>
    <Text>{scene.state().track?.title ?? '没有正在播放的歌曲'}</Text>
    <Text>{Math.floor(position() / 1000)}</Text>
  </View>;
});
mount(Scene);
```

完整可交互实现由 [CLI 模板](../rust/crates/cli/templates/scene.tsx) 维护。模板显示真实歌曲、封面、完整歌词和队列；歌词点击发出 seek，队列点击发出 start_queue_item；翻译、音译、字号、歌词／队列视图跟随播放器设置。模板等初始数据和封面 `onLoad` 完成，再通过 `ViewRef.measure()` 等待布局后发送 ready。没有封面的状态直接等待布局。宿主还须独立确认原生首帧，才会切换到候选场景。

`lyrics.readRange(offset, limit)` 和 `queue.readRange(offset, limit)` 每次最多读 128 项。`readAll()` 逐段读取到文档结束。歌词保留行起止时间、逐词时间、译文和音译。文档版本与播放进度分开，位置更新不会中断同一版本的读取。

`createSceneClock(scene)` 使用宿主单调时钟锚点在本地插值。隐藏或暂停时停止帧订阅，owner 释放时清理。时钟只影响显示，seek 通过 `scene.playback.seek(positionMs)` 提交。

资源使用 `scene.resolveResource(handle)`，返回当前会话的 `asset:/` 来源。将来源交给 NSH `Image` 等组件。资源句柄不能解释为路径、网络地址或 Blob URL。

播放 API 包含 `pause`、`resume`、`seek`、`next`、`previous`、`setMode`、`toggleFavorite` 和 `startQueueItem`。仅在用户明确操作时调用。当前状态的 `capabilities` 给出可执行操作，宿主再次验证权限、歌曲身份和队列版本。命令失败不自动重放。

## 设置与包内容

`entries.scene.settings_schema` 指向包内 TOML。示例使用下列 schema：

```toml
schema_version = 1
[fields.compact]
kind = "boolean"
title = "紧凑排版"
default = false
```

字段支持 `boolean`、`number`、`text` 和 `choice`，格式见 [场景设置 schema](../schema/scene-settings.schema.json)。`number` 要求 `minimum` 与 `maximum`，`text` 要求 `max_length`，`choice` 要求 `{value,title}` 选项。默认值必须通过相同约束。

`scene.updateSettings(values)` 提交本场景完整设置快照，等待宿主返回新的设置 revision。值仅允许布尔、有限数值和字符串。宿主验证字段与取值，并将数据限定到本包与本场景。

`contributes.playback_scenes` 的 `preview` 指向包内静态 SVG、PNG、JPEG 或 WebP 图片。包验证要求预览存在且不超过 1 MiB，预算由 `extension_core::scene::MAX_SCENE_PREVIEW_BYTES` 定义。SVG 还须满足 64 KiB 上限及静态安全检查。预览与设置、UTF-8 JavaScript 入口及 chunks 一起进入签名摘要。

入口及 chunks 须采用[场景包布局与预算](scene-protocol.md#资源与设置)。例如入口为 `ui/bundle.js` 时，chunk 放在 `ui/layout.js`，图片可放在 `ui/assets/images/cover.png`。`ui/chunks/layout.js` 不属于可执行 chunk。`check` 和 `pack` 会拒绝超限源码或嵌套 JavaScript。

## 构建、签名与开发预览

从生成的工程目录运行：

```sh
crafyx-extension check --project .
crafyx-extension build --project . --output dist/package
crafyx-extension pack --project . --output dist/my-scene.tar.gz --key-id your-key-id --key-file /outside/project/signing.key
crafyx-extension public-key --key-id your-key-id --key-file /outside/project/signing.key > dist/author-public-key.json
crafyx-extension dev --project . --endpoint 127.0.0.1:PORT --token-file /outside/project/development.token
```

`check` 执行 NSH 检查、构建和包验证。`pack` 使用工程外的 Ed25519 密钥签名。构建目录须为空或尚不存在。`dev` 只连接本机回环地址，将工程构建成临时包并交给播放器开发宿主安装和打开。开发会话的端口和令牌文件来自播放器的扩展开发设置。

`pack` 和 `public-key` 读取相同的 32 字节 Ed25519 seed，支持原始字节或 Base64 文本。`public-key` 的标准输出只有 JSON 对象，字段为 `id`、`algorithm` 和 `public_key_base64`。将导出的 JSON 交给安装者导入作者公钥，`id` 须与包签名使用的 `--key-id` 相同。JSON 只包含公钥，签名 seed 留在作者本机。

开发握手要求 `scene_protocol=1`，并等待匹配摘要和 session 的 `playback_scene_opened=true` 回执。旧客户端缺少该能力时会拒绝预览。实际安装、授权、切换、更新和卸载由播放器设备端管理。

清单仍为 schema 3，场景 API 为 1.0.0。已有 configuration_page 继续使用页面 API 2.0.0 或 2.1.0，Rust 音源 WIT 继续使用其独立版本。完整消息、生命周期与取消规则见[场景协议](scene-protocol.md)。
