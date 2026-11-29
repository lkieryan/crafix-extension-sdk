# 扩展清单

`extension.toml` 使用 schema 3。包级字段包含 ID、名称、版本、描述、作者和资源。可选的顶层 `icon = "assets/brand.svg"` 指定相对包根的图标文件；CLI 会自动把它纳入签名包，不需要再写入 `assets`。执行行为放在 `entries.<id>`，贡献放在 `contributes.<point>.<id>`。

每个执行入口声明 `contract`、`path`、`api_version`、`supported_hosts` 和自己的 `capabilities`。NSH 配置页另需 `nsh_version`，且仅支持 client。页面入口是 UTF-8 JavaScript `.js` 文件。

贡献的 `entry` 引用匹配契约的内核入口。音源贡献可声明 `configuration_page` 引用配置页。主题和其他资源贡献直接引用资源，不需要虚设运行时。多个业务契约可以放在不同入口，权限不会合并为包级许可。

`manifest.schema.json` 提供结构提示。`ExtensionManifest::normalize` 同时验证贡献 registry、入口绑定、平台与 placement、API 版本和包路径。宿主和 CLI 必须使用该解析入口，不能只靠 JSON Schema 决定安装有效性。

`bootstrap.schema.json`、`request.schema.json`、`response.schema.json` 和 `event.schema.json` 定义页面消息。生成方式见[分发与维护](../docs/distribution.md)。

参见[完整双入口示例](extension.example.toml)。

图标使用不超过 64 KiB 的独立 UTF-8 SVG，须提供 `viewBox` 或显式宽高，每边的固有尺寸不得超过 4096。根元素应声明 `xmlns="http://www.w3.org/2000/svg"`。支持路径、基本形状、分组、渐变和本图内的裁剪；内联 `style` 仅支持静态绘图属性，如 `fill` 和 `stroke`。描边或填充可使用品牌色或 `currentColor`。脚本、事件、外部资源、内嵌图片、动画、样式表与字体不属于图标格式。没有声明图标时，宿主显示默认图案。
