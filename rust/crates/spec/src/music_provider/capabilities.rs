use serde::{Deserialize, Serialize};

use super::common::ContentTarget;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchResultSemantics {
    TypedMedia,
    PlatformItems,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputKind {
    File,
    Http,
    Hls,
    EncryptedHttp,
    EncodedStream,
    RandomAccess,
    Multipart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilitySupport {
    Supported,
    Unsupported,
    Undetermined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationKind {
    Episodes,
    Tracks,
    Albums,
    TopTracks,
    Similar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MutationAction {
    SetInLibrary,
    SetFavorite,
    SetSaved,
    SetFollowed,
    CreatePlaylist,
    RenamePlaylist,
    SetPlaylistDescription,
    AddPlaylistItems,
    RemovePlaylistItems,
    ReorderPlaylistItems,
    DeletePlaylist,
    TrackMetadata,
    UpsertRadio,
    DeleteRadio,
    ImportRadios,
    ExportRadios,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectionKind {
    OwnedPlaylists,
    SavedTracks,
    SavedAlbums,
    FollowedArtists,
    FollowedPlaylists,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchCapability {
    pub intents: Vec<ContentTarget>,
    pub results: SearchResultSemantics,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolveCapability {
    pub target: ContentTarget,
    pub outputs: Vec<OutputKind>,
    pub seek: CapabilitySupport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelationCapability {
    pub parent: ContentTarget,
    pub relation: RelationKind,
    pub child: ContentTarget,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MutationCapability {
    pub action: MutationAction,
    pub targets: Vec<ContentTarget>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Capabilities {
    pub search: Option<SearchCapability>,
    pub browse: Vec<ContentTarget>,
    pub enumerate: Vec<ContentTarget>,
    pub collections: Vec<CollectionKind>,
    pub expand_url: bool,
    pub library_sync: Vec<ContentTarget>,
    pub details: Vec<ContentTarget>,
    pub artwork: Vec<ContentTarget>,
    pub lyrics: Vec<ContentTarget>,
    pub stream_resolve: Vec<ResolveCapability>,
    pub offline_downloads: Vec<ContentTarget>,
    pub recommendations: Vec<ContentTarget>,
    pub playback_reporting: Vec<ContentTarget>,
    pub resume_position: Vec<ContentTarget>,
    pub relations: Vec<RelationCapability>,
    pub mutations: Vec<MutationCapability>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityEvidence {
    pub capabilities: Capabilities,
    pub undetermined_targets: Vec<ContentTarget>,
}
