# {{name}}

该工程包含一个音源组件和一个自定义配置页。初始组件声明自己尚未提供音乐能力，配置校验及运行创建会返回明确的 Unsupported 错误。

在 `core/src/lib.rs` 实现音源契约，根据实现填写能力声明。配置页面位于 `ui/configuration.tsx`，通过页面 SDK 操作宿主绑定的音源会话。凭据保存和事务提交由宿主完成。

使用 `crafyx-extension check` 执行类型、Rust 测试和构建检查，使用 `crafyx-extension build` 生成可验证产物。`pack` 需要指定签名密钥文件。`dev` 需要实现 SDK 开发协议的播放器，并显式提供开发端点和会话令牌文件。
