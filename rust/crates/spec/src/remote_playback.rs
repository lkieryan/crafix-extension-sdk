use serde::{Deserialize, Serialize};

use crate::music;

/// A controllable playback device (e.g. Spotify Connect target).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteDevice {
    pub id: String,
    pub name: String,
    /// Provider-specific device kind (e.g. "computer", "smartphone").
    pub kind: String,
    pub is_active: bool,
    #[serde(default)]
    pub volume_percent: Option<u8>,
    /// Provider-specific restriction flag (e.g. Spotify `is_restricted`).
    #[serde(default)]
    pub is_restricted: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatMode {
    Off,
    Track,
    Context,
}

/// Current remote playback state snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemotePlaybackState {
    pub is_playing: bool,
    #[serde(default)]
    pub progress_ms: Option<u32>,
    #[serde(default)]
    pub device: Option<RemoteDevice>,
    #[serde(default)]
    pub track: Option<music::Track>,
    #[serde(default)]
    pub shuffle: Option<bool>,
    #[serde(default)]
    pub repeat: Option<RepeatMode>,
    #[serde(default)]
    pub as_of_unix_ms: Option<u64>,
}
