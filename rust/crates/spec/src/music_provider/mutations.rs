use serde::{Deserialize, Serialize};

use super::common::{ItemRef, ProviderError};
use super::media::Playlist;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommitState {
    NotApplied,
    Committed,
    PartiallyApplied,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MutationError {
    pub error: ProviderError,
    pub state: CommitState,
    pub applied_item_ids: Vec<String>,
    pub revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistCreate {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextChange {
    Keep,
    Set(String),
    Clear,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistUpdate {
    pub playlist_id: String,
    pub name: Option<String>,
    pub description: TextChange,
    pub expected_revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistAddItems {
    pub playlist_id: String,
    pub items: Vec<String>,
    pub position: Option<u32>,
    pub expected_revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaylistRemoval {
    Items(Vec<String>),
    Tracks(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistRemoveItems {
    pub playlist_id: String,
    pub selection: PlaylistRemoval,
    pub expected_revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistReorderItems {
    pub playlist_id: String,
    pub item_ids: Vec<String>,
    pub insert_before_item_id: Option<String>,
    pub expected_revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistDelete {
    pub playlist_id: String,
    pub expected_revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaylistMutation {
    Create(PlaylistCreate),
    Update(PlaylistUpdate),
    AddItems(PlaylistAddItems),
    RemoveItems(PlaylistRemoveItems),
    ReorderItems(PlaylistReorderItems),
    Delete(PlaylistDelete),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistMutationReceipt {
    pub playlist: Option<Playlist>,
    pub revision: Option<String>,
    pub affected_item_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MembershipKind {
    InLibrary,
    Favorite,
    Saved,
    Followed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MembershipChange {
    pub item: ItemRef,
    pub membership: MembershipKind,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MembershipOutcome {
    Applied,
    Failed(MutationError),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MembershipResult {
    pub change_index: u32,
    pub item: ItemRef,
    pub outcome: MembershipOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MembershipMutation {
    pub changes: Vec<MembershipChange>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MembershipReceipt {
    pub results: Vec<MembershipResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MembershipFailure {
    pub error: ProviderError,
    pub state: CommitState,
    pub results: Vec<MembershipResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetadataLyrics {
    pub text: String,
    pub format: Option<String>,
    pub synced: bool,
    pub source: Option<String>,
    pub translated: Option<String>,
    pub romanized: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackMetadataPatch {
    pub title: Option<String>,
    pub album: Option<String>,
    pub artists: Option<Vec<String>>,
    pub album_artists: Option<Vec<String>>,
    pub genres: Option<Vec<String>>,
    pub year: Option<String>,
    pub track_number: Option<f64>,
    pub disc_number: Option<f64>,
    pub lyrics: Option<MetadataLyrics>,
    pub cover_bytes: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackMetadataMutation {
    pub item_id: String,
    pub patch: TrackMetadataPatch,
    pub clear_fields: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackMetadataReceipt {
    pub state: CommitState,
    pub applied_fields: Vec<String>,
}

pub enum MetadataWriteTarget<F> {
    Api,
    GrantedFile(F),
}

pub struct TrackMetadataCapabilities<F> {
    pub fields: Vec<String>,
    pub target: MetadataWriteTarget<F>,
}
