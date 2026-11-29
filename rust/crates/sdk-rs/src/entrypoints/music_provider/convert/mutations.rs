use super::super::__bindings::crafix::music_provider::mutations as wit;
use super::super::types::mutations as api;

impl From<api::CommitState> for wit::CommitState {
    fn from(value: api::CommitState) -> Self {
        match value {
            api::CommitState::NotApplied => Self::NotApplied,
            api::CommitState::Committed => Self::Committed,
            api::CommitState::PartiallyApplied => Self::PartiallyApplied,
            api::CommitState::Unknown => Self::Unknown,
        }
    }
}

impl From<wit::CommitState> for api::CommitState {
    fn from(value: wit::CommitState) -> Self {
        match value {
            wit::CommitState::NotApplied => Self::NotApplied,
            wit::CommitState::Committed => Self::Committed,
            wit::CommitState::PartiallyApplied => Self::PartiallyApplied,
            wit::CommitState::Unknown => Self::Unknown,
        }
    }
}

impl From<api::MutationError> for wit::MutationError {
    fn from(value: api::MutationError) -> Self {
        Self {
            error: value.error.into(),
            state: value.state.into(),
            applied_item_ids: value.applied_item_ids,
            revision: value.revision,
        }
    }
}

impl From<wit::MutationError> for api::MutationError {
    fn from(value: wit::MutationError) -> Self {
        Self {
            error: value.error.into(),
            state: value.state.into(),
            applied_item_ids: value.applied_item_ids,
            revision: value.revision,
        }
    }
}

impl From<api::PlaylistCreate> for wit::PlaylistCreate {
    fn from(value: api::PlaylistCreate) -> Self {
        Self {
            name: value.name,
            description: value.description,
        }
    }
}

impl From<wit::PlaylistCreate> for api::PlaylistCreate {
    fn from(value: wit::PlaylistCreate) -> Self {
        Self {
            name: value.name,
            description: value.description,
        }
    }
}

impl From<api::TextChange> for wit::TextChange {
    fn from(value: api::TextChange) -> Self {
        match value {
            api::TextChange::Keep => Self::Keep,
            api::TextChange::Set(value) => Self::Set(value),
            api::TextChange::Clear => Self::Clear,
        }
    }
}

impl From<wit::TextChange> for api::TextChange {
    fn from(value: wit::TextChange) -> Self {
        match value {
            wit::TextChange::Keep => Self::Keep,
            wit::TextChange::Set(value) => Self::Set(value),
            wit::TextChange::Clear => Self::Clear,
        }
    }
}

impl From<api::PlaylistUpdate> for wit::PlaylistUpdate {
    fn from(value: api::PlaylistUpdate) -> Self {
        Self {
            playlist_id: value.playlist_id,
            name: value.name,
            description: value.description.into(),
            expected_revision: value.expected_revision,
        }
    }
}

impl From<wit::PlaylistUpdate> for api::PlaylistUpdate {
    fn from(value: wit::PlaylistUpdate) -> Self {
        Self {
            playlist_id: value.playlist_id,
            name: value.name,
            description: value.description.into(),
            expected_revision: value.expected_revision,
        }
    }
}

impl From<api::PlaylistAddItems> for wit::PlaylistAddItems {
    fn from(value: api::PlaylistAddItems) -> Self {
        Self {
            playlist_id: value.playlist_id,
            items: value.items,
            position: value.position,
            expected_revision: value.expected_revision,
        }
    }
}

impl From<wit::PlaylistAddItems> for api::PlaylistAddItems {
    fn from(value: wit::PlaylistAddItems) -> Self {
        Self {
            playlist_id: value.playlist_id,
            items: value.items,
            position: value.position,
            expected_revision: value.expected_revision,
        }
    }
}

impl From<api::PlaylistRemoval> for wit::PlaylistRemoval {
    fn from(value: api::PlaylistRemoval) -> Self {
        match value {
            api::PlaylistRemoval::Items(value) => Self::Items(value),
            api::PlaylistRemoval::Tracks(value) => Self::Tracks(value),
        }
    }
}

impl From<wit::PlaylistRemoval> for api::PlaylistRemoval {
    fn from(value: wit::PlaylistRemoval) -> Self {
        match value {
            wit::PlaylistRemoval::Items(value) => Self::Items(value),
            wit::PlaylistRemoval::Tracks(value) => Self::Tracks(value),
        }
    }
}

impl From<api::PlaylistRemoveItems> for wit::PlaylistRemoveItems {
    fn from(value: api::PlaylistRemoveItems) -> Self {
        Self {
            playlist_id: value.playlist_id,
            selection: value.selection.into(),
            expected_revision: value.expected_revision,
        }
    }
}

impl From<wit::PlaylistRemoveItems> for api::PlaylistRemoveItems {
    fn from(value: wit::PlaylistRemoveItems) -> Self {
        Self {
            playlist_id: value.playlist_id,
            selection: value.selection.into(),
            expected_revision: value.expected_revision,
        }
    }
}

impl From<api::PlaylistReorderItems> for wit::PlaylistReorderItems {
    fn from(value: api::PlaylistReorderItems) -> Self {
        Self {
            playlist_id: value.playlist_id,
            item_ids: value.item_ids,
            insert_before_item_id: value.insert_before_item_id,
            expected_revision: value.expected_revision,
        }
    }
}

impl From<wit::PlaylistReorderItems> for api::PlaylistReorderItems {
    fn from(value: wit::PlaylistReorderItems) -> Self {
        Self {
            playlist_id: value.playlist_id,
            item_ids: value.item_ids,
            insert_before_item_id: value.insert_before_item_id,
            expected_revision: value.expected_revision,
        }
    }
}

impl From<api::PlaylistDelete> for wit::PlaylistDelete {
    fn from(value: api::PlaylistDelete) -> Self {
        Self {
            playlist_id: value.playlist_id,
            expected_revision: value.expected_revision,
        }
    }
}

impl From<wit::PlaylistDelete> for api::PlaylistDelete {
    fn from(value: wit::PlaylistDelete) -> Self {
        Self {
            playlist_id: value.playlist_id,
            expected_revision: value.expected_revision,
        }
    }
}

impl From<api::PlaylistMutation> for wit::PlaylistMutation {
    fn from(value: api::PlaylistMutation) -> Self {
        match value {
            api::PlaylistMutation::Create(value) => Self::Create(value.into()),
            api::PlaylistMutation::Update(value) => Self::Update(value.into()),
            api::PlaylistMutation::AddItems(value) => Self::AddItems(value.into()),
            api::PlaylistMutation::RemoveItems(value) => Self::RemoveItems(value.into()),
            api::PlaylistMutation::ReorderItems(value) => Self::ReorderItems(value.into()),
            api::PlaylistMutation::Delete(value) => Self::Delete(value.into()),
        }
    }
}

impl From<wit::PlaylistMutation> for api::PlaylistMutation {
    fn from(value: wit::PlaylistMutation) -> Self {
        match value {
            wit::PlaylistMutation::Create(value) => Self::Create(value.into()),
            wit::PlaylistMutation::Update(value) => Self::Update(value.into()),
            wit::PlaylistMutation::AddItems(value) => Self::AddItems(value.into()),
            wit::PlaylistMutation::RemoveItems(value) => Self::RemoveItems(value.into()),
            wit::PlaylistMutation::ReorderItems(value) => Self::ReorderItems(value.into()),
            wit::PlaylistMutation::Delete(value) => Self::Delete(value.into()),
        }
    }
}

impl From<api::PlaylistMutationReceipt> for wit::PlaylistMutationReceipt {
    fn from(value: api::PlaylistMutationReceipt) -> Self {
        Self {
            playlist: value.playlist.map(|value| value.into()),
            revision: value.revision,
            affected_item_ids: value.affected_item_ids,
        }
    }
}

impl From<wit::PlaylistMutationReceipt> for api::PlaylistMutationReceipt {
    fn from(value: wit::PlaylistMutationReceipt) -> Self {
        Self {
            playlist: value.playlist.map(|value| value.into()),
            revision: value.revision,
            affected_item_ids: value.affected_item_ids,
        }
    }
}

impl From<api::MembershipKind> for wit::MembershipKind {
    fn from(value: api::MembershipKind) -> Self {
        match value {
            api::MembershipKind::InLibrary => Self::InLibrary,
            api::MembershipKind::Favorite => Self::Favorite,
            api::MembershipKind::Saved => Self::Saved,
            api::MembershipKind::Followed => Self::Followed,
        }
    }
}

impl From<wit::MembershipKind> for api::MembershipKind {
    fn from(value: wit::MembershipKind) -> Self {
        match value {
            wit::MembershipKind::InLibrary => Self::InLibrary,
            wit::MembershipKind::Favorite => Self::Favorite,
            wit::MembershipKind::Saved => Self::Saved,
            wit::MembershipKind::Followed => Self::Followed,
        }
    }
}

impl From<api::MembershipChange> for wit::MembershipChange {
    fn from(value: api::MembershipChange) -> Self {
        Self {
            item: value.item.into(),
            membership: value.membership.into(),
            enabled: value.enabled,
        }
    }
}

impl From<wit::MembershipChange> for api::MembershipChange {
    fn from(value: wit::MembershipChange) -> Self {
        Self {
            item: value.item.into(),
            membership: value.membership.into(),
            enabled: value.enabled,
        }
    }
}

impl From<api::MembershipOutcome> for wit::MembershipOutcome {
    fn from(value: api::MembershipOutcome) -> Self {
        match value {
            api::MembershipOutcome::Applied => Self::Applied,
            api::MembershipOutcome::Failed(value) => Self::Failed(value.into()),
        }
    }
}

impl From<wit::MembershipOutcome> for api::MembershipOutcome {
    fn from(value: wit::MembershipOutcome) -> Self {
        match value {
            wit::MembershipOutcome::Applied => Self::Applied,
            wit::MembershipOutcome::Failed(value) => Self::Failed(value.into()),
        }
    }
}

impl From<api::MembershipResult> for wit::MembershipResult {
    fn from(value: api::MembershipResult) -> Self {
        Self {
            change_index: value.change_index,
            item: value.item.into(),
            outcome: value.outcome.into(),
        }
    }
}

impl From<wit::MembershipResult> for api::MembershipResult {
    fn from(value: wit::MembershipResult) -> Self {
        Self {
            change_index: value.change_index,
            item: value.item.into(),
            outcome: value.outcome.into(),
        }
    }
}

impl From<api::MembershipMutation> for wit::MembershipMutation {
    fn from(value: api::MembershipMutation) -> Self {
        Self {
            changes: value
                .changes
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::MembershipMutation> for api::MembershipMutation {
    fn from(value: wit::MembershipMutation) -> Self {
        Self {
            changes: value
                .changes
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<api::MembershipReceipt> for wit::MembershipReceipt {
    fn from(value: api::MembershipReceipt) -> Self {
        Self {
            results: value
                .results
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::MembershipReceipt> for api::MembershipReceipt {
    fn from(value: wit::MembershipReceipt) -> Self {
        Self {
            results: value
                .results
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<api::MembershipFailure> for wit::MembershipFailure {
    fn from(value: api::MembershipFailure) -> Self {
        Self {
            error: value.error.into(),
            state: value.state.into(),
            results: value
                .results
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::MembershipFailure> for api::MembershipFailure {
    fn from(value: wit::MembershipFailure) -> Self {
        Self {
            error: value.error.into(),
            state: value.state.into(),
            results: value
                .results
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<api::MetadataLyrics> for wit::MetadataLyrics {
    fn from(value: api::MetadataLyrics) -> Self {
        Self {
            text: value.text,
            format: value.format,
            synced: value.synced,
            source: value.source,
            translated: value.translated,
            romanized: value.romanized,
        }
    }
}

impl From<wit::MetadataLyrics> for api::MetadataLyrics {
    fn from(value: wit::MetadataLyrics) -> Self {
        Self {
            text: value.text,
            format: value.format,
            synced: value.synced,
            source: value.source,
            translated: value.translated,
            romanized: value.romanized,
        }
    }
}

impl From<api::TrackMetadataPatch> for wit::TrackMetadataPatch {
    fn from(value: api::TrackMetadataPatch) -> Self {
        Self {
            title: value.title,
            album: value.album,
            artists: value.artists,
            album_artists: value.album_artists,
            genres: value.genres,
            year: value.year,
            track_number: value.track_number,
            disc_number: value.disc_number,
            lyrics: value.lyrics.map(|value| value.into()),
            cover_bytes: value.cover_bytes,
        }
    }
}

impl From<wit::TrackMetadataPatch> for api::TrackMetadataPatch {
    fn from(value: wit::TrackMetadataPatch) -> Self {
        Self {
            title: value.title,
            album: value.album,
            artists: value.artists,
            album_artists: value.album_artists,
            genres: value.genres,
            year: value.year,
            track_number: value.track_number,
            disc_number: value.disc_number,
            lyrics: value.lyrics.map(|value| value.into()),
            cover_bytes: value.cover_bytes,
        }
    }
}

impl From<api::TrackMetadataMutation> for wit::TrackMetadataMutation {
    fn from(value: api::TrackMetadataMutation) -> Self {
        Self {
            item_id: value.item_id,
            patch: value.patch.into(),
            clear_fields: value.clear_fields,
        }
    }
}

impl From<wit::TrackMetadataMutation> for api::TrackMetadataMutation {
    fn from(value: wit::TrackMetadataMutation) -> Self {
        Self {
            item_id: value.item_id,
            patch: value.patch.into(),
            clear_fields: value.clear_fields,
        }
    }
}

impl From<api::TrackMetadataReceipt> for wit::TrackMetadataReceipt {
    fn from(value: api::TrackMetadataReceipt) -> Self {
        Self {
            state: value.state.into(),
            applied_fields: value.applied_fields,
        }
    }
}

impl From<wit::TrackMetadataReceipt> for api::TrackMetadataReceipt {
    fn from(value: wit::TrackMetadataReceipt) -> Self {
        Self {
            state: value.state.into(),
            applied_fields: value.applied_fields,
        }
    }
}
