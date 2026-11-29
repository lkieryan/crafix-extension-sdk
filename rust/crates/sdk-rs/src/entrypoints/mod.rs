//! Extension entrypoints (public interfaces).
//!
//! Each entrypoint corresponds to a WIT "world" and defines the trait an extension
//! must implement, plus the glue code that exports it for the host.

#[cfg(feature = "component-remote-player")]
pub mod remote_player;

#[cfg(feature = "component-lyrics-provider")]
pub mod lyrics_provider;

#[cfg(feature = "component-tag-runtime-contribution")]
pub mod tag_runtime_contribution;

#[cfg(feature = "component-playback-hook")]
pub mod playback_hook;

#[cfg(feature = "component-storage-provider")]
pub mod storage_provider;

pub mod planned;

#[cfg(feature = "component-music-provider")]
pub mod music_provider;
