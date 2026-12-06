# 更新记录

## 0.3.0

schema 3 清单新增静态 Skills、MCP HTTP 或包内进程声明，以及绑定独立 NSH surface 入口的通用 UI 贡献。贡献身份现在包含扩展 ID、贡献点和贡献 ID。manifest 不授予 Skill 资源访问、MCP 凭据或本地进程执行权限。

本地 MCP 绑定 `mcp_server_stdio` 入口，程序只取入口路径，参数逐项传递，并要求入口声明精确的 `process_exec` 请求。新增 `defineUiSurface`、通用 surface 生命周期消息与对应 schema，复用 page protocol 2 的环境、关闭原因和错误类型。

## 0.2.0

扩展包采用 schema 3 多入口清单。每个入口独立声明运行契约、权限和宿主位置，音源贡献可绑定 NSH 配置页。

新增页面 protocol 1、`crafyx-extension-ui` NSHM 模块、配置生命周期和环境接口。新增共享包工具与 `crafyx-extension` CLI，提供初始化、检查、构建、签名和开发客户端。

Cargo workspace 位于 `rust/`。Rust crate 自带生成的 WIT 发行副本，根目录保留纯 TSX NSHM 入口。音乐组件使用 WIT 0.2.0 和 `register_music_provider_extension!`。

播放器集成需要迁移到多入口清单，接入页面 bridge 和开发协议。源码升级不代表远端 Git 标签或 Cargo crate 已发布。
