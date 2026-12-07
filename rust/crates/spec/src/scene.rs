//! Playback scenes exchange bounded values with a client-owned session.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[path = "scene/validation.rs"]
mod validation;

#[cfg(feature = "codegen")]
use {schemars::JsonSchema, ts_rs::TS};

pub const PLAYBACK_SCENE_PROTOCOL_VERSION: u32 = 1;
pub const PLAYBACK_SCENE_API_VERSION: semver::Version = semver::Version::new(1, 0, 0);
pub const PLAYBACK_SCENE_CHANNEL: &str = "crafyx.extension.scene";
pub const PLAYBACK_SCENE_EVENT: &str = "crafyx.extension.scene.event";
pub const MAX_SCENE_MESSAGE_BYTES: usize = 262_144;
pub const MAX_SCENE_SETTINGS_BYTES: usize = 65_536;
pub const MAX_SCENE_RANGE: u32 = 128;
pub const MAX_SCENE_SOURCE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_SCENE_PREVIEW_BYTES: usize = 1024 * 1024;
pub const MAX_SCENE_CHUNKS: usize = 64;

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneCapability {
    PlaybackRead,
    LyricsRead,
    QueueRead,
    ResourceRead,
    PlaybackControl,
    SettingsRead,
    SettingsWrite,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneColorScheme {
    Light,
    Dark,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneView {
    Lyrics,
    Queue,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneInsets {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneViewport {
    pub width: f64,
    pub height: f64,
    pub scale_factor: f64,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneEnvironment {
    pub revision: u32,
    pub color_scheme: SceneColorScheme,
    pub locale: String,
    pub viewport: SceneViewport,
    pub reduced_motion: bool,
    pub visible: bool,
    pub monotonic_ms: f64,
    pub host_controls_insets: SceneInsets,
    pub bottom_reserve: f64,
    pub view: SceneView,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneTrack {
    pub identity: String,
    pub title: String,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub duration_ms: Option<f64>,
    pub cover_handle: Option<String>,
    pub favorite: Option<bool>,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScenePlaybackStatus {
    Playing,
    Paused,
    Stopped,
    Buffering,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScenePlaybackMode {
    Sequence,
    RepeatAll,
    RepeatOne,
    Shuffle,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScenePlaybackAction {
    Pause,
    Resume,
    Seek,
    Next,
    Previous,
    SetMode,
    ToggleFavorite,
    StartQueueItem,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneLyricsPreferences {
    pub translation: bool,
    pub phonetic: bool,
    pub font_scale: f64,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScenePlayback {
    pub status: ScenePlaybackStatus,
    pub position_ms: f64,
    pub anchor_monotonic_ms: f64,
    pub rate: f64,
    pub mode: ScenePlaybackMode,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneLyricsSummary {
    pub version: String,
    pub total_lines: u32,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneQueueSummary {
    pub version: String,
    pub total_items: u32,
    pub current_item_id: Option<String>,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneState {
    pub revision: u32,
    pub track: Option<SceneTrack>,
    pub playback: ScenePlayback,
    pub lyrics: SceneLyricsSummary,
    pub queue: SceneQueueSummary,
    pub lyrics_preferences: SceneLyricsPreferences,
    pub capabilities: Vec<ScenePlaybackAction>,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneLyricsWord {
    pub start_ms: f64,
    pub end_ms: f64,
    pub text: String,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneLyricsLine {
    pub id: String,
    pub start_ms: Option<f64>,
    pub end_ms: Option<f64>,
    pub text: String,
    pub translation: Option<String>,
    pub phonetic: Option<String>,
    pub words: Vec<SceneLyricsWord>,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneQueueItem {
    pub item_id: String,
    pub track: SceneTrack,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneSettings {
    pub revision: u32,
    pub values: BTreeMap<String, serde_json::Value>,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneBootstrap {
    pub protocol_version: u32,
    pub session_id: String,
    pub package_digest: String,
    pub scene_id: String,
    pub environment: SceneEnvironment,
    pub capabilities: Vec<SceneCapability>,
    pub state: SceneState,
    pub settings: SceneSettings,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneRequest {
    pub session_id: String,
    pub request_id: u32,
    pub snapshot_revision: u32,
    pub track_id: Option<String>,
    pub command: SceneCommand,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SceneCommand {
    Ready {
        snapshot_revision: u32,
    },
    Detach,
    ReadLyrics {
        version: String,
        offset: u32,
        limit: u32,
    },
    ReadQueue {
        version: String,
        offset: u32,
        limit: u32,
    },
    ResolveResource {
        handle: String,
    },
    UpdateSettings {
        expected_revision: u32,
        values: BTreeMap<String, serde_json::Value>,
    },
    Playback {
        operation: ScenePlaybackOperation,
    },
}

impl SceneCommand {
    pub fn required_capability(&self) -> Option<SceneCapability> {
        match self {
            Self::Ready { .. } | Self::Detach => None,
            Self::ReadLyrics { .. } => Some(SceneCapability::LyricsRead),
            Self::ReadQueue { .. } => Some(SceneCapability::QueueRead),
            Self::ResolveResource { .. } => Some(SceneCapability::ResourceRead),
            Self::UpdateSettings { .. } => Some(SceneCapability::SettingsWrite),
            Self::Playback { .. } => Some(SceneCapability::PlaybackControl),
        }
    }
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ScenePlaybackOperation {
    Pause,
    Resume,
    Seek {
        position_ms: f64,
    },
    Next,
    Previous,
    SetMode {
        mode: ScenePlaybackMode,
    },
    ToggleFavorite,
    StartQueueItem {
        item_id: String,
        queue_version: String,
    },
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneErrorCode {
    InvalidInput,
    Conflict,
    Unauthorized,
    Unsupported,
    Expired,
    Busy,
    Unavailable,
    OutcomeUnknown,
    Internal,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneError {
    pub code: SceneErrorCode,
    pub message: String,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneResponse {
    pub session_id: String,
    pub request_id: u32,
    pub result: SceneResult,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SceneResult {
    Accepted,
    Lyrics {
        revision: u32,
        version: String,
        offset: u32,
        total: u32,
        lines: Vec<SceneLyricsLine>,
    },
    Queue {
        revision: u32,
        version: String,
        offset: u32,
        total: u32,
        items: Vec<SceneQueueItem>,
    },
    Resource {
        handle: String,
        source: String,
    },
    Settings {
        settings: SceneSettings,
    },
    Error {
        error: SceneError,
    },
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneCloseReason {
    Replaced,
    Disabled,
    Uninstalled,
    Revoked,
    Failed,
    HostClosed,
    Detached,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneEvent {
    pub session_id: String,
    pub event: SceneEventData,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SceneEventData {
    State { state: SceneState },
    Environment { environment: SceneEnvironment },
    Settings { settings: SceneSettings },
    Closed { reason: SceneCloseReason },
}

#[derive(Debug, thiserror::Error)]
pub enum SceneRequestError {
    #[error("scene request exceeds the message size limit")]
    TooLarge,
    #[error("invalid scene request JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid scene request field: {0}")]
    InvalidField(&'static str),
}

impl SceneRequest {
    pub fn parse(bytes: &[u8]) -> Result<Self, SceneRequestError> {
        if bytes.len() > MAX_SCENE_MESSAGE_BYTES {
            return Err(SceneRequestError::TooLarge);
        }
        let request: Self = serde_json::from_slice(bytes)?;
        bounded(&request.session_id, 128, "session_id")?;
        if request.request_id == 0 {
            return Err(SceneRequestError::InvalidField("request_id"));
        }
        if let Some(id) = &request.track_id {
            bounded(id, 1024, "track_id")?;
        }
        match &request.command {
            SceneCommand::ReadLyrics {
                version,
                offset,
                limit,
            }
            | SceneCommand::ReadQueue {
                version,
                offset,
                limit,
            } => {
                bounded(version, 128, "version")?;
                if *limit == 0 || *limit > MAX_SCENE_RANGE || offset.checked_add(*limit).is_none() {
                    return Err(SceneRequestError::InvalidField("range"));
                }
            }
            SceneCommand::ResolveResource { handle } => bounded(handle, 256, "handle")?,
            SceneCommand::Playback {
                operation: ScenePlaybackOperation::Seek { position_ms },
            } if !position_ms.is_finite() || *position_ms < 0.0 => {
                return Err(SceneRequestError::InvalidField("position_ms"));
            }
            SceneCommand::Playback {
                operation:
                    ScenePlaybackOperation::StartQueueItem {
                        item_id,
                        queue_version,
                    },
            } => {
                bounded(item_id, 1024, "item_id")?;
                bounded(queue_version, 128, "queue_version")?;
            }
            SceneCommand::UpdateSettings { values, .. } => validate_settings(values)?,
            _ => {}
        }
        Ok(request)
    }

    /// Document reads survive progress updates. Commands remain bound to the current track.
    pub fn check_context(
        &self,
        session_id: &str,
        state: &SceneState,
    ) -> Result<(), SceneErrorCode> {
        if self.session_id != session_id {
            return Err(SceneErrorCode::Expired);
        }
        if matches!(self.command, SceneCommand::Detach) {
            return Ok(());
        }
        if self.snapshot_revision == 0 || self.snapshot_revision > state.revision {
            return Err(SceneErrorCode::Conflict);
        }
        if !matches!(self.command, SceneCommand::UpdateSettings { .. })
            && self.track_id.as_deref() != state.track.as_ref().map(|track| track.identity.as_str())
        {
            return Err(SceneErrorCode::Conflict);
        }
        match &self.command {
            SceneCommand::Ready { snapshot_revision }
                if *snapshot_revision != self.snapshot_revision =>
            {
                Err(SceneErrorCode::Conflict)
            }
            SceneCommand::ReadLyrics { version, .. } if *version != state.lyrics.version => {
                Err(SceneErrorCode::Conflict)
            }
            SceneCommand::ReadQueue { version, .. } if *version != state.queue.version => {
                Err(SceneErrorCode::Conflict)
            }
            SceneCommand::Playback {
                operation: ScenePlaybackOperation::StartQueueItem { queue_version, .. },
            } if *queue_version != state.queue.version => Err(SceneErrorCode::Conflict),
            _ => Ok(()),
        }
    }
}

fn bounded(value: &str, maximum: usize, field: &'static str) -> Result<(), SceneRequestError> {
    if value.is_empty() || value.chars().count() > maximum || value.contains('\0') {
        return Err(SceneRequestError::InvalidField(field));
    }
    Ok(())
}

pub fn validate_settings(
    values: &BTreeMap<String, serde_json::Value>,
) -> Result<(), SceneRequestError> {
    if values.len() > 64 {
        return Err(SceneRequestError::InvalidField("settings"));
    }
    for (key, value) in values {
        bounded(key, 64, "settings.key")?;
        if !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
        {
            return Err(SceneRequestError::InvalidField("settings.key"));
        }
        if !matches!(
            value,
            serde_json::Value::Bool(_)
                | serde_json::Value::Number(_)
                | serde_json::Value::String(_)
        ) || value
            .as_str()
            .is_some_and(|text| text.chars().count() > 4096)
        {
            return Err(SceneRequestError::InvalidField("settings.value"));
        }
    }
    let mut bytes = serde_json::to_vec(values)?.len();
    for number in values.values().filter_map(serde_json::Value::as_number) {
        let value = number
            .as_f64()
            .filter(|value| value.is_finite())
            .ok_or(SceneRequestError::InvalidField("settings.value"))?;
        bytes = bytes - number.to_string().len() + json_stringify_number_bytes(value);
    }
    if bytes > MAX_SCENE_SETTINGS_BYTES {
        return Err(SceneRequestError::InvalidField("settings"));
    }
    Ok(())
}

fn json_stringify_number_bytes(value: f64) -> usize {
    let magnitude = value.abs();
    if magnitude == 0.0 {
        return 1;
    }
    let sign = usize::from(value.is_sign_negative());
    // JSON.stringify uses fixed notation in this range and a '+' for positive exponents.
    if (1e-6..1e21).contains(&magnitude) {
        sign + magnitude.to_string().len()
    } else {
        sign + format!("{magnitude:e}").len() + usize::from(magnitude >= 1e21)
    }
}
