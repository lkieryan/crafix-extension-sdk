use serde::{Deserialize, Serialize};

use super::capabilities::CollectionKind;
use super::common::{ContentTarget, PageRequest};
use super::media::{Album, Artist, ArtworkRef, Availability, Playlist, PlaylistItem, Track};
use super::spoken::{Audiobook, Podcast, PodcastEpisode, Radio};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowseFolder {
    pub path: String,
    pub name: String,
    pub subtitle: Option<String>,
    pub translation_key: Option<String>,
    pub artwork: Option<ArtworkRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformItem {
    pub item_id: String,
    pub name: String,
    pub subtitle: Option<String>,
    pub artwork: Option<ArtworkRef>,
    pub availability: Availability,
    pub playback: Option<PlatformPlayback>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PlatformPlayback {
    OnDemand { duration_ms: Option<u64> },
    Live {},
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformItemsPage {
    pub items: Vec<PlatformItem>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrowseItem {
    Track(Track),
    Audiobook(Audiobook),
    Podcast(Podcast),
    PodcastEpisode(PodcastEpisode),
    Radio(Radio),
    Album(Album),
    Artist(Artist),
    Playlist(Playlist),
    Folder(BrowseFolder),
    PlatformItem(PlatformItem),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    pub targets: Vec<ContentTarget>,
    pub page: PageRequest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchPage {
    pub tracks: Vec<Track>,
    pub audiobooks: Vec<Audiobook>,
    pub podcasts: Vec<Podcast>,
    pub podcast_episodes: Vec<PodcastEpisode>,
    pub radios: Vec<Radio>,
    pub albums: Vec<Album>,
    pub artists: Vec<Artist>,
    pub playlists: Vec<Playlist>,
    pub platform_items: Vec<PlatformItem>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowseRequest {
    pub targets: Vec<ContentTarget>,
    pub path: Option<String>,
    pub page: PageRequest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowsePage {
    pub items: Vec<BrowseItem>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnumerateRequest {
    pub target: ContentTarget,
    pub page: PageRequest,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpandUrlRequest {
    pub url: String,
    pub page: PageRequest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TracksPage {
    pub tracks: Vec<Track>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlbumsPage {
    pub albums: Vec<Album>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtistsPage {
    pub artists: Vec<Artist>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PodcastEpisodesPage {
    pub episodes: Vec<PodcastEpisode>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistItemsRequest {
    pub playlist_id: String,
    pub page: PageRequest,
    pub expected_revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistItemsPage {
    pub items: Vec<PlaylistItem>,
    pub next_cursor: Option<String>,
    pub revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionRequest {
    pub collection: CollectionKind,
    pub page: PageRequest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionItem {
    pub item: BrowseItem,
    pub related_at_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionPage {
    pub items: Vec<CollectionItem>,
    pub next_cursor: Option<String>,
}
