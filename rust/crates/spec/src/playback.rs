use serde::{Deserialize, Serialize};

use crate::music;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackState {
    Playing,
    Paused,
    Stopped,
    Buffering,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackEventSource {
    Backend,
    User,
    External(String),
    Extension(String),
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackHookEventKind {
    PlaybackStateUpdated,
    TrackChanged,
    NowPlaying,
    Error,
    Telemetry,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum PlaybackHookEvent {
    PlaybackStateUpdated {
        state: PlaybackState,
    },
    TrackChanged {
        track_id: String,
        #[serde(default)]
        track: Option<music::Track>,
        queue_index: u32,
    },
    NowPlaying {
        #[serde(default)]
        track_id: Option<String>,
        source: PlaybackEventSource,
    },
    Error {
        message: String,
        #[serde(default)]
        retryable: bool,
    },
    Telemetry {
        event: String,
        /// JSON string payload (opaque to the extension platform).
        details_json: String,
    },
}

impl PlaybackHookEvent {
    pub fn kind(&self) -> PlaybackHookEventKind {
        match self {
            Self::PlaybackStateUpdated { .. } => PlaybackHookEventKind::PlaybackStateUpdated,
            Self::TrackChanged { .. } => PlaybackHookEventKind::TrackChanged,
            Self::NowPlaying { .. } => PlaybackHookEventKind::NowPlaying,
            Self::Error { .. } => PlaybackHookEventKind::Error,
            Self::Telemetry { .. } => PlaybackHookEventKind::Telemetry,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlaybackHookEventEnvelope {
    pub emitted_at_unix_ms: u64,
    #[serde(default)]
    #[serde(alias = "player_id")]
    pub endpoint_id: Option<String>,
    pub event: PlaybackHookEvent,
    /// Optional raw JSON representation (for forward compatibility / diagnostics).
    #[serde(default)]
    pub raw_json: Option<String>,
}
