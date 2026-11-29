//! 音源组件的公开业务契约，不依赖宿主运行时或内核实现。
//! 实例身份、配置版本、凭据代次与权限由宿主持有。

pub mod capabilities;
pub mod catalog;
pub mod common;
pub mod configuration;
pub mod credentials;
pub mod forms;
pub mod host;
pub mod library;
pub mod media;
pub mod mutations;
pub mod playback;
pub mod radio;
pub mod recommendations;
pub mod setup;
pub mod spoken;

pub use capabilities::*;
pub use catalog::*;
pub use common::*;
pub use configuration::*;
pub use credentials::*;
pub use forms::*;
pub use host::*;
pub use library::*;
pub use media::*;
pub use mutations::*;
pub use playback::*;
pub use radio::*;
pub use recommendations::*;
pub use setup::*;
pub use spoken::*;
