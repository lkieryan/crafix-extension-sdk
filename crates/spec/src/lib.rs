pub mod api;
pub mod catalog;
pub mod lyrics;
pub mod manifest;
pub mod music;
pub mod playback;
pub mod storage;
pub mod types;

pub use api::{MAX_WASM_API_VERSION, MIN_WASM_API_VERSION, WASM_API_VERSION};
pub use manifest::ExtensionProvider;
pub use manifest::ExtensionWebViewPage;
pub use manifest::{ExtensionCommand, ExtensionManifest, SchemaVersion};
pub use playback::{
    PlaybackEventSource, PlaybackHookEvent, PlaybackHookEventEnvelope, PlaybackHookEventKind,
    PlaybackState,
};
pub use types::{Capability, EntryKind, ExtensionId, ExtensionType, HostPlatform, Permission};
