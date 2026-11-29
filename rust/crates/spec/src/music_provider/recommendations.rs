use serde::{Deserialize, Serialize};

use super::catalog::BrowseItem;
use super::common::{ContentTarget, PageRequest};
use super::media::ArtworkRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecommendationDisplayHint {
    FeaturedCandidate,
    Carousel,
    CompactList,
    Auto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecommendationSection {
    pub section_id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub translation_key: Option<String>,
    pub icon: Option<String>,
    pub artwork: Option<ArtworkRef>,
    pub targets: Vec<ContentTarget>,
    pub enabled_by_default: bool,
    pub display_hint: RecommendationDisplayHint,
    pub rank: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecommendationItemsRequest {
    pub section_id: String,
    pub targets: Vec<ContentTarget>,
    pub page: PageRequest,
    pub locale: Option<String>,
    pub refresh: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecommendationItemsPage {
    pub section_id: String,
    pub items: Vec<BrowseItem>,
    pub next_cursor: Option<String>,
    pub stale: bool,
}
