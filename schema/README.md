# 扩展清单

`extension.toml` 使用 schema 3。包级字段包含 ID、名称、版本、描述、作者和资源。可选的顶层 `icon = "assets/brand.svg"` 指定相对包根的图标文件；CLI 会自动把它纳入签名包，不需要再写入 `assets`。执行行为放在 `entries.<id>`，贡献放在 `contributes.<point>.<id>`。

每个执行入口声明 `contract`、`path`、`api_version`、`supported_hosts` 和自己的 `capabilities`。NSH 配置页另需 `nsh_version`，且仅支持 client。页面入口是 UTF-8 JavaScript `.js` 文件。

`playback_scene` 入口使用 API `1.0.0`、`nsh_version` 和 client/UI placement，绑定 `contributes.playback_scenes`。贡献声明 `title`、`entry` 和包内静态图片 `preview`。`settings_schema` 指向场景专属 TOML，格式由 `scene-settings.schema.json` 描述。完整创建流程见[播放场景](../docs/create-playback-scene.md)。场景消息 schema 为 `scene-bootstrap`、`scene-request`、`scene-response` 和 `scene-event`。

贡献的 `entry` 引用匹配契约的内核入口。音源贡献可声明 `configuration_page` 引用配置页。主题和其他资源贡献直接引用资源，不需要虚设运行时。多个业务契约可以放在不同入口，权限不会合并为包级许可。

`skills` 是静态声明，不绑定执行入口。Skill 的 `skill_md` 必须指向包内 `SKILL.md`，`resource_roots` 声明可解析引用的包目录，`reference_operations` 列出宿主可提供的静态 `read` 或 `list` 操作。操作声明不授予文件、进程或宿主调用权限。

`mcp_servers` 的传输分为 `http` 和 `local_process`。HTTP 只声明 `endpoint`，不绑定入口。URL 不接受用户名、密码、查询或片段。本地 MCP 必须通过 `entry` 绑定 `mcp_server_stdio` 入口，入口的 `path` 是唯一程序来源，`api_version` 为 `1.0.0`。该入口必须在自己的 `capabilities` 声明精确匹配 `path` 的 `process_exec` 请求，实际执行仍由宿主检查该入口的授权状态。

本地传输可声明 `args` 字符串数组。每个元素作为独立 argv，保留空字符串、空白和 Unicode，不经过 shell 拼接。最多 128 项，每项最多 8192 UTF-8 字节，总计最多 65536 UTF-8 字节，禁止 NUL。传输不接受 `program`、headers、环境变量、凭据或授权字段。

`ui_surfaces` 表示通用 NSH 界面贡献，必须通过 `entry` 绑定 `nsh_ui_surface` 入口。该入口使用 JavaScript bundle、当前页面协议版本、client 宿主和 `nsh_version`。音源的 `configuration_page` 仍指向 `configuration_page` 入口，两种页面贡献不能互换。

规范化贡献的稳定身份由扩展 ID、贡献点和贡献 ID 组成。同一包可以在不同贡献点复用贡献 ID。`ExtensionContributionRef` 表示该身份，`ExtensionEntryRef` 继续表示扩展 ID 与入口 ID。manifest 只描述包内容；宿主根据自己的授权状态决定是否读取 Skill、连接 MCP 或执行本地程序。

`manifest.schema.json` 提供结构提示。`ExtensionManifest::normalize` 同时验证贡献 registry、入口绑定、平台与 placement、API 版本和包路径。宿主和 CLI 必须使用该解析入口，不能只靠 JSON Schema 决定安装有效性。

`bootstrap.schema.json`、`request.schema.json`、`response.schema.json` 和 `event.schema.json` 定义配置页消息。`surface-*.schema.json` 定义通用 UI surface 消息，共享 protocol 2 的环境、关闭原因和错误类型。生成方式见[分发与维护](../docs/distribution.md)。

参见[完整双入口示例](extension.example.toml)。

图标使用不超过 64 KiB 的独立 UTF-8 SVG，须提供 `viewBox` 或显式宽高，每边的固有尺寸不得超过 4096。根元素应声明 `xmlns="http://www.w3.org/2000/svg"`。支持路径、基本形状、分组、渐变和本图内的裁剪；内联 `style` 仅支持静态绘图属性，如 `fill` 和 `stroke`。描边或填充可使用品牌色或 `currentColor`。脚本、事件、外部资源、内嵌图片、动画、样式表与字体不属于图标格式。没有声明图标时，宿主显示默认图案。
