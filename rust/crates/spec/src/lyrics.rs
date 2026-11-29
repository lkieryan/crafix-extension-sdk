use serde::{Deserialize, Serialize};

/// A query for resolving lyrics via a lyrics provider extension.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricsQuery {
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub album: Option<String>,
    #[serde(default)]
    pub duration_ms: Option<u32>,
}

/// A raw lyrics payload (text + metadata).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricsText {
    pub raw_text: String,
    #[serde(default)]
    pub format_hint: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
}

/// A bundle of lyrics variants for a track (primary/translated/romanized).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricsBundle {
    #[serde(default)]
    pub primary: Option<LyricsText>,
    #[serde(default)]
    pub translated: Option<LyricsText>,
    #[serde(default)]
    pub romanized: Option<LyricsText>,
}
