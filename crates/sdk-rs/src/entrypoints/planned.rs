//! Planned extension entrypoints.
//!
//! The public WIT spec includes multiple extension types. The current Crafix runtime wires
//! these end-to-end today:
//! - `audio_provider`
//! - `storage_provider`
//! - `lyrics_provider`
//! - `playback_hook`
//!
//! Reserved (not yet wired, and not exposed as Rust APIs in this crate yet):
//! - `ai_service`
