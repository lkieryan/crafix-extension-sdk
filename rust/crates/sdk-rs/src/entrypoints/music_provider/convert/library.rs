use super::super::__bindings::crafix::music_provider::library as wit;
use super::super::types::library as api;

impl From<api::LibrarySyncPolicy> for wit::LibrarySyncPolicy {
    fn from(value: api::LibrarySyncPolicy) -> Self {
        Self {
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            playlist_track_sync_ids: value.playlist_track_sync_ids,
            initial_delay_ms: value.initial_delay_ms,
            interval_ms: value.interval_ms,
        }
    }
}

impl From<wit::LibrarySyncPolicy> for api::LibrarySyncPolicy {
    fn from(value: wit::LibrarySyncPolicy) -> Self {
        Self {
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            playlist_track_sync_ids: value.playlist_track_sync_ids,
            initial_delay_ms: value.initial_delay_ms,
            interval_ms: value.interval_ms,
        }
    }
}

impl From<api::LibrarySyncBaseline> for wit::LibrarySyncBaseline {
    fn from(value: api::LibrarySyncBaseline) -> Self {
        Self {
            item: value.item.into(),
            metadata_revision: value.metadata_revision,
        }
    }
}

impl From<wit::LibrarySyncBaseline> for api::LibrarySyncBaseline {
    fn from(value: wit::LibrarySyncBaseline) -> Self {
        Self {
            item: value.item.into(),
            metadata_revision: value.metadata_revision,
        }
    }
}

impl From<api::LibrarySyncRequest> for wit::LibrarySyncRequest {
    fn from(value: api::LibrarySyncRequest) -> Self {
        Self {
            target: value.target.into(),
            run_id: value.run_id,
            cursor: value.cursor,
            limit: value.limit,
            baseline: value
                .baseline
                .into_iter()
                .map(|value| value.into())
                .collect(),
            fresh: value.fresh,
        }
    }
}

impl From<wit::LibrarySyncRequest> for api::LibrarySyncRequest {
    fn from(value: wit::LibrarySyncRequest) -> Self {
        Self {
            target: value.target.into(),
            run_id: value.run_id,
            cursor: value.cursor,
            limit: value.limit,
            baseline: value
                .baseline
                .into_iter()
                .map(|value| value.into())
                .collect(),
            fresh: value.fresh,
        }
    }
}

impl From<api::LibrarySyncSeen> for wit::LibrarySyncSeen {
    fn from(value: api::LibrarySyncSeen) -> Self {
        Self {
            item: value.item.into(),
            metadata_revision: value.metadata_revision,
        }
    }
}

impl From<wit::LibrarySyncSeen> for api::LibrarySyncSeen {
    fn from(value: wit::LibrarySyncSeen) -> Self {
        Self {
            item: value.item.into(),
            metadata_revision: value.metadata_revision,
        }
    }
}

impl From<api::LibrarySyncPage> for wit::LibrarySyncPage {
    fn from(value: api::LibrarySyncPage) -> Self {
        Self {
            items: value.items.into_iter().map(|value| value.into()).collect(),
            deleted: value
                .deleted
                .into_iter()
                .map(|value| value.into())
                .collect(),
            seen: value.seen.into_iter().map(|value| value.into()).collect(),
            covered_targets: value
                .covered_targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            next_cursor: value.next_cursor,
            completed: value.completed,
            coverage_complete: value.coverage_complete,
        }
    }
}

impl From<wit::LibrarySyncPage> for api::LibrarySyncPage {
    fn from(value: wit::LibrarySyncPage) -> Self {
        Self {
            items: value.items.into_iter().map(|value| value.into()).collect(),
            deleted: value
                .deleted
                .into_iter()
                .map(|value| value.into())
                .collect(),
            seen: value.seen.into_iter().map(|value| value.into()).collect(),
            covered_targets: value
                .covered_targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            next_cursor: value.next_cursor,
            completed: value.completed,
            coverage_complete: value.coverage_complete,
        }
    }
}
