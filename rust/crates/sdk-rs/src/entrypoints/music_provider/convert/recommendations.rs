use super::super::__bindings::crafix::music_provider::recommendations as wit;
use super::super::types::recommendations as api;

impl From<api::RecommendationDisplayHint> for wit::RecommendationDisplayHint {
    fn from(value: api::RecommendationDisplayHint) -> Self {
        match value {
            api::RecommendationDisplayHint::FeaturedCandidate => Self::FeaturedCandidate,
            api::RecommendationDisplayHint::Carousel => Self::Carousel,
            api::RecommendationDisplayHint::CompactList => Self::CompactList,
            api::RecommendationDisplayHint::Auto => Self::Auto,
        }
    }
}

impl From<wit::RecommendationDisplayHint> for api::RecommendationDisplayHint {
    fn from(value: wit::RecommendationDisplayHint) -> Self {
        match value {
            wit::RecommendationDisplayHint::FeaturedCandidate => Self::FeaturedCandidate,
            wit::RecommendationDisplayHint::Carousel => Self::Carousel,
            wit::RecommendationDisplayHint::CompactList => Self::CompactList,
            wit::RecommendationDisplayHint::Auto => Self::Auto,
        }
    }
}

impl From<api::RecommendationSection> for wit::RecommendationSection {
    fn from(value: api::RecommendationSection) -> Self {
        Self {
            section_id: value.section_id,
            title: value.title,
            subtitle: value.subtitle,
            translation_key: value.translation_key,
            icon: value.icon,
            artwork: value.artwork.map(|value| value.into()),
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            enabled_by_default: value.enabled_by_default,
            display_hint: value.display_hint.into(),
            rank: value.rank,
        }
    }
}

impl From<wit::RecommendationSection> for api::RecommendationSection {
    fn from(value: wit::RecommendationSection) -> Self {
        Self {
            section_id: value.section_id,
            title: value.title,
            subtitle: value.subtitle,
            translation_key: value.translation_key,
            icon: value.icon,
            artwork: value.artwork.map(|value| value.into()),
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            enabled_by_default: value.enabled_by_default,
            display_hint: value.display_hint.into(),
            rank: value.rank,
        }
    }
}

impl From<api::RecommendationItemsRequest> for wit::RecommendationItemsRequest {
    fn from(value: api::RecommendationItemsRequest) -> Self {
        Self {
            section_id: value.section_id,
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            page: value.page.into(),
            locale: value.locale,
            refresh: value.refresh,
        }
    }
}

impl From<wit::RecommendationItemsRequest> for api::RecommendationItemsRequest {
    fn from(value: wit::RecommendationItemsRequest) -> Self {
        Self {
            section_id: value.section_id,
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            page: value.page.into(),
            locale: value.locale,
            refresh: value.refresh,
        }
    }
}

impl From<api::RecommendationItemsPage> for wit::RecommendationItemsPage {
    fn from(value: api::RecommendationItemsPage) -> Self {
        Self {
            section_id: value.section_id,
            items: value.items.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
            stale: value.stale,
        }
    }
}

impl From<wit::RecommendationItemsPage> for api::RecommendationItemsPage {
    fn from(value: wit::RecommendationItemsPage) -> Self {
        Self {
            section_id: value.section_id,
            items: value.items.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
            stale: value.stale,
        }
    }
}
