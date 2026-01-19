mod features;
mod macros;

pub use extension_core::catalog;
pub use extension_core::lyrics;
pub use extension_core::music;
pub use extension_core::playback;
pub use extension_core::storage;

#[cfg(target_arch = "wasm32")]
#[unsafe(link_section = "crafix:api-version")]
#[doc(hidden)]
pub static CRAFIX_EXTENSION_API_VERSION: [u8; 6] =
    *include_bytes!(concat!(env!("OUT_DIR"), "/version_bytes"));

/// Core (non-component) WASM ABI helpers.
pub mod abi;

/// Extension entrypoints (traits + export glue).
pub mod entrypoints;

/// Host-provided runtime capabilities for extensions.
pub mod runtime;
