use serde::{Deserialize, Serialize};

use super::media::{ArtworkRef, AudioHints, Availability, ExternalId};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatorRef {
    pub item_id: Option<String>,
    pub name: String,
    pub sort_name: Option<String>,
    pub artwork: Option<ArtworkRef>,
    pub external_ids: Vec<ExternalId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapter {
    pub position: u32,
    pub name: String,
    pub start_ms: u64,
    pub end_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudiobookSeries {
    pub name: String,
    pub position: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PodcastExplicitness {
    Explicit,
    Clean,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PodcastEpisodeType {
    Full,
    Trailer,
    Bonus,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PodcastReadMode {
    Current,
    Stored,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Audiobook {
    pub item_id: String,
    pub name: String,
    pub sort_name: Option<String>,
    pub subtitle: Option<String>,
    pub version: Option<String>,
    pub authors: Vec<CreatorRef>,
    pub narrators: Vec<CreatorRef>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub year: Option<i32>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub series: Option<AudiobookSeries>,
    pub duration_ms: Option<u64>,
    pub chapters: Vec<Chapter>,
    pub genres: Vec<String>,
    pub artwork: Option<ArtworkRef>,
    pub external_ids: Vec<ExternalId>,
    pub availability: Availability,
    pub audio: Option<AudioHints>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Podcast {
    pub item_id: String,
    pub name: String,
    pub sort_name: Option<String>,
    pub version: Option<String>,
    pub publisher: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub copyright: Option<String>,
    pub language: Option<String>,
    pub explicit: PodcastExplicitness,
    pub total_episodes: Option<u64>,
    pub latest_episode_at_ms: Option<i64>,
    pub genres: Vec<String>,
    pub artwork: Option<ArtworkRef>,
    pub external_ids: Vec<ExternalId>,
    pub availability: Availability,
    pub in_library: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PodcastEpisode {
    pub item_id: String,
    pub podcast_id: String,
    pub podcast_name: String,
    pub name: String,
    pub sort_name: Option<String>,
    pub description: Option<String>,
    pub published_at_ms: Option<i64>,
    pub duration_ms: Option<u64>,
    pub season_number: Option<u32>,
    pub episode_number: Option<u32>,
    pub episode_type: PodcastEpisodeType,
    pub explicit: PodcastExplicitness,
    pub chapters: Vec<Chapter>,
    pub artwork: Option<ArtworkRef>,
    pub audio: Option<AudioHints>,
    pub external_ids: Vec<ExternalId>,
    pub availability: Availability,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Radio {
    pub item_id: String,
    pub name: String,
    pub sort_name: String,
    pub description: Option<String>,
    pub country_code: Option<String>,
    pub language: Option<String>,
    pub tags: Vec<String>,
    pub homepage: Option<String>,
    pub artwork: Option<ArtworkRef>,
    pub availability: Availability,
    pub in_library: bool,
    pub metadata_revision: Option<String>,
}
