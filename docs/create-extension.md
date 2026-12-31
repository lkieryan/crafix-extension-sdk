# 创建音源扩展

此流程生成一个 Rust 音源内核和一个 NSH 配置页，并把两者构建为同一扩展包。模板会明确报告未实现的业务能力。请在发布前实现自己的配置校验、授权和音乐能力。

## 安装开发工具

安装 Rust，并添加 `wasm32-wasip2` target。安装目标播放器使用的 NSH 版本。以下命令在 SDK 根目录运行，安装 CLI 时会从 Cargo 下载依赖。

```sh
rustup target add wasm32-wasip2
cargo install --path rust/crates/cli --locked
```

## 初始化工程

在存放作者工程的目录运行以下命令，将路径替换为完整 SDK 源码路径。目标目录必须不存在。以下示例面向使用 NSH 0.12.0 的播放器。

```sh
crafyx-extension init my-source --sdk-path /absolute/path/to/crafix-extension-sdk --nsh-version 0.12.0
```

CLI 在 `extension.toml` 的 `[entries.configuration]` 中写入 `nsh_version = "=0.12.0"`。省略 `--nsh-version` 时默认写入 `"=0.7.0"`。请在 [SDK 支持范围](../nsh.json)内指定完整版本号，格式为 `主版本.次版本.修订号`，不能带 `=`、预发布标识或构建元数据。

在 Server Web 中提供配置页时，给 `[entries.configuration]` 的 `supported_platforms` 列表加入 `"web"`，保留 `supported_hosts = ["client"]`。省略平台列表表示允许所有平台。`web` 仅适用于配置页，音源内核运行在服务器上。Web 宿主从受信任的签名包加载与当前 NSH 版本匹配的页面。页面通过 `crafyx.extension.page` 通道请求授权和保存，网络访问由音源内核处理。

CLI 生成 `core/Cargo.toml`、`core/src/lib.rs`、`ui/configuration.tsx`、`ui/nsh.json`、`ui/tsconfig.json`、`extension.toml` 和 `extension.build.toml`。初始化运行 Cargo 锁文件生成与 NSH 类型检查，因此会解析依赖并产生锁文件。

## 实现内核和配置页

在 `core/src/lib.rs` 实现 `MusicProvider`。根据实际功能填写 `definition`，通过 `prepare` 校验和准备配置，通过 `create_runtime` 创建音源运行实例。

在 `ui/configuration.tsx` 使用 `defineConfigurationPage`。读取 `page.state()` 的公开配置并建立自己的编辑状态。将名称、启用状态和公开配置作为 `draft` 交给 `page.configuration.authorize(draft)`；`submit(input)` 只传本步授权输入。验证就绪后由用户保存，调用 `commit(draft)`。宿主把这些请求绑定到当前配置对象。页面不传目标账户或实例 ID。

调用 `bindPageEnvironment(page.environment)` 跟随宿主颜色和字体族。页面布局可读取 `viewport`、`text_scale`、`direction`、`reduced_motion` 和 `typography`。这些字段的用途见[页面协议](page-protocol.md)。

在 `extension.toml` 的包级字段中添加 `icon = "assets/brand.svg"`，即可让插件管理和没有单独指定图标的音源共用这张图。将 SVG 放到对应位置；`pack` 会自动签入该文件。尺寸和支持的绘图元素见[扩展清单](../schema/README.md)。

## 检查和构建

在作者工程根目录运行以下命令。

```sh
crafyx-extension check
crafyx-extension build --output dist/package
```

`check` 运行 Rust 测试、NSH 类型检查和完整构建。构建会校验清单绑定、WASM API 标记、组件类型和 WIT world。产物包含 `extension.toml`、`core/source.wasm` 和 `ui/bundle.js`，以及页面构建需要的资源。已有输出目录会导致失败，请选择一个新的目录。

## 生成签名包

准备一个项目目录外的 Ed25519 种子文件。文件内容为原始 32 字节或这 32 字节的 Base64。宿主需要信任与 `key-id` 对应的公钥。

```sh
crafyx-extension pack --output dist/my-source.tar.gz --key-id my-publisher --key-file /private/path/publisher.key
```

`pack` 使用 release 构建并生成确定性 tar.gz。包内 `checksums.json` 覆盖每个内容文件，`signature.json` 签署这些校验清单的原始字节。该命令拒绝覆盖已有包。

## 连接播放器开发会话

播放器必须实现[开发协议](development-protocol.md)，并提供 loopback 端口和会话令牌文件。SDK 不会自行启动或伪造播放器。

```sh
crafyx-extension dev --endpoint 127.0.0.1:9100 --token-file /private/path/development-token
```

首次连接后，CLI 构建并上传页面和内核。源码变化触发重新构建。编译失败会显示错误并继续等待修改。播放器日志和页面错误带源码位置输出到终端。使用 `--once` 执行一次上传和诊断读取。
