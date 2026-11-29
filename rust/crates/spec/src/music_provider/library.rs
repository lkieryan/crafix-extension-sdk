use serde::{Deserialize, Serialize};

use super::catalog::BrowseItem;
use super::common::{ContentTarget, ItemRef};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibrarySyncPolicy {
    pub targets: Vec<ContentTarget>,
    pub playlist_track_sync_ids: Vec<String>,
    pub initial_delay_ms: u64,
    pub interval_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibrarySyncBaseline {
    pub item: ItemRef,
    pub metadata_revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibrarySyncRequest {
    pub target: ContentTarget,
    pub run_id: String,
    pub cursor: Option<String>,
    pub limit: u32,
    pub baseline: Vec<LibrarySyncBaseline>,
    pub fresh: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibrarySyncSeen {
    pub item: ItemRef,
    pub metadata_revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibrarySyncPage {
    pub items: Vec<BrowseItem>,
    pub deleted: Vec<ItemRef>,
    pub seen: Vec<LibrarySyncSeen>,
    pub covered_targets: Vec<ContentTarget>,
    pub next_cursor: Option<String>,
    pub completed: bool,
    pub coverage_complete: bool,
}
