use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Available,
    Unavailable,
    RegionRestricted,
    SubscriptionRequired,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalId {
    pub kind: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtworkRef {
    pub url: String,
    pub resolver_token: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AudioHints {
    pub content_type: Option<String>,
    pub codec: Option<String>,
    pub bitrate: Option<u32>,
    pub sample_rate: Option<u32>,
    pub bit_depth: Option<u16>,
    pub channels: Option<u16>,
    pub lossless: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtistRef {
    pub item_id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlbumRef {
    pub item_id: String,
    pub name: String,
    pub artists: Vec<ArtistRef>,
    pub release_date: Option<String>,
    pub year: Option<i32>,
    pub genres: Vec<String>,
    pub artwork: Option<ArtworkRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Lyrics {
    pub primary: Option<String>,
    pub translated: Option<String>,
    pub romanized: Option<String>,
    pub encrypted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSummary {
    pub id: Option<String>,
    pub display_name: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub item_id: String,
    pub name: String,
    pub artists: Vec<ArtistRef>,
    pub album: Option<AlbumRef>,
    pub duration_ms: Option<u64>,
    pub release_date: Option<String>,
    pub year: Option<i32>,
    pub genres: Vec<String>,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub artwork: Option<ArtworkRef>,
    pub lyrics: Option<Lyrics>,
    pub external_ids: Vec<ExternalId>,
    pub availability: Availability,
    pub audio: Option<AudioHints>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Album {
    pub item_id: String,
    pub name: String,
    pub artists: Vec<ArtistRef>,
    pub description: Option<String>,
    pub track_count: Option<u64>,
    pub year: Option<i32>,
    pub release_date: Option<String>,
    pub genres: Vec<String>,
    pub artwork: Option<ArtworkRef>,
    pub external_ids: Vec<ExternalId>,
    pub availability: Availability,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Artist {
    pub item_id: String,
    pub name: String,
    pub description: Option<String>,
    pub genres: Vec<String>,
    pub artwork: Option<ArtworkRef>,
    pub external_ids: Vec<ExternalId>,
    pub availability: Availability,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Playlist {
    pub item_id: String,
    pub name: String,
    pub owner: Option<UserSummary>,
    pub description: Option<String>,
    pub track_count: Option<u64>,
    pub artwork: Option<ArtworkRef>,
    pub editable: bool,
    pub dynamic: bool,
    pub favorite: bool,
    pub availability: Availability,
    pub revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistItem {
    pub item_id: String,
    pub track: Track,
    pub added_at_ms: Option<i64>,
    pub added_by: Option<UserSummary>,
}
