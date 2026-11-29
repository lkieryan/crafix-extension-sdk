use super::super::__bindings::crafix::music_provider::capabilities as wit;
use super::super::types::capabilities as api;

impl From<api::SearchResultSemantics> for wit::SearchResultSemantics {
    fn from(value: api::SearchResultSemantics) -> Self {
        match value {
            api::SearchResultSemantics::TypedMedia => Self::TypedMedia,
            api::SearchResultSemantics::PlatformItems => Self::PlatformItems,
        }
    }
}

impl From<wit::SearchResultSemantics> for api::SearchResultSemantics {
    fn from(value: wit::SearchResultSemantics) -> Self {
        match value {
            wit::SearchResultSemantics::TypedMedia => Self::TypedMedia,
            wit::SearchResultSemantics::PlatformItems => Self::PlatformItems,
        }
    }
}

impl From<api::OutputKind> for wit::OutputKind {
    fn from(value: api::OutputKind) -> Self {
        match value {
            api::OutputKind::File => Self::File,
            api::OutputKind::Http => Self::Http,
            api::OutputKind::Hls => Self::Hls,
            api::OutputKind::EncryptedHttp => Self::EncryptedHttp,
            api::OutputKind::EncodedStream => Self::EncodedStream,
            api::OutputKind::RandomAccess => Self::RandomAccess,
            api::OutputKind::Multipart => Self::Multipart,
        }
    }
}

impl From<wit::OutputKind> for api::OutputKind {
    fn from(value: wit::OutputKind) -> Self {
        match value {
            wit::OutputKind::File => Self::File,
            wit::OutputKind::Http => Self::Http,
            wit::OutputKind::Hls => Self::Hls,
            wit::OutputKind::EncryptedHttp => Self::EncryptedHttp,
            wit::OutputKind::EncodedStream => Self::EncodedStream,
            wit::OutputKind::RandomAccess => Self::RandomAccess,
            wit::OutputKind::Multipart => Self::Multipart,
        }
    }
}

impl From<api::CapabilitySupport> for wit::CapabilitySupport {
    fn from(value: api::CapabilitySupport) -> Self {
        match value {
            api::CapabilitySupport::Supported => Self::Supported,
            api::CapabilitySupport::Unsupported => Self::Unsupported,
            api::CapabilitySupport::Undetermined => Self::Undetermined,
        }
    }
}

impl From<wit::CapabilitySupport> for api::CapabilitySupport {
    fn from(value: wit::CapabilitySupport) -> Self {
        match value {
            wit::CapabilitySupport::Supported => Self::Supported,
            wit::CapabilitySupport::Unsupported => Self::Unsupported,
            wit::CapabilitySupport::Undetermined => Self::Undetermined,
        }
    }
}

impl From<api::RelationKind> for wit::RelationKind {
    fn from(value: api::RelationKind) -> Self {
        match value {
            api::RelationKind::Episodes => Self::Episodes,
            api::RelationKind::Tracks => Self::Tracks,
            api::RelationKind::Albums => Self::Albums,
            api::RelationKind::TopTracks => Self::TopTracks,
            api::RelationKind::Similar => Self::Similar,
        }
    }
}

impl From<wit::RelationKind> for api::RelationKind {
    fn from(value: wit::RelationKind) -> Self {
        match value {
            wit::RelationKind::Episodes => Self::Episodes,
            wit::RelationKind::Tracks => Self::Tracks,
            wit::RelationKind::Albums => Self::Albums,
            wit::RelationKind::TopTracks => Self::TopTracks,
            wit::RelationKind::Similar => Self::Similar,
        }
    }
}

impl From<api::MutationAction> for wit::MutationAction {
    fn from(value: api::MutationAction) -> Self {
        match value {
            api::MutationAction::SetInLibrary => Self::SetInLibrary,
            api::MutationAction::SetFavorite => Self::SetFavorite,
            api::MutationAction::SetSaved => Self::SetSaved,
            api::MutationAction::SetFollowed => Self::SetFollowed,
            api::MutationAction::CreatePlaylist => Self::CreatePlaylist,
            api::MutationAction::RenamePlaylist => Self::RenamePlaylist,
            api::MutationAction::SetPlaylistDescription => Self::SetPlaylistDescription,
            api::MutationAction::AddPlaylistItems => Self::AddPlaylistItems,
            api::MutationAction::RemovePlaylistItems => Self::RemovePlaylistItems,
            api::MutationAction::ReorderPlaylistItems => Self::ReorderPlaylistItems,
            api::MutationAction::DeletePlaylist => Self::DeletePlaylist,
            api::MutationAction::TrackMetadata => Self::TrackMetadata,
            api::MutationAction::UpsertRadio => Self::UpsertRadio,
            api::MutationAction::DeleteRadio => Self::DeleteRadio,
            api::MutationAction::ImportRadios => Self::ImportRadios,
            api::MutationAction::ExportRadios => Self::ExportRadios,
        }
    }
}

impl From<wit::MutationAction> for api::MutationAction {
    fn from(value: wit::MutationAction) -> Self {
        match value {
            wit::MutationAction::SetInLibrary => Self::SetInLibrary,
            wit::MutationAction::SetFavorite => Self::SetFavorite,
            wit::MutationAction::SetSaved => Self::SetSaved,
            wit::MutationAction::SetFollowed => Self::SetFollowed,
            wit::MutationAction::CreatePlaylist => Self::CreatePlaylist,
            wit::MutationAction::RenamePlaylist => Self::RenamePlaylist,
            wit::MutationAction::SetPlaylistDescription => Self::SetPlaylistDescription,
            wit::MutationAction::AddPlaylistItems => Self::AddPlaylistItems,
            wit::MutationAction::RemovePlaylistItems => Self::RemovePlaylistItems,
            wit::MutationAction::ReorderPlaylistItems => Self::ReorderPlaylistItems,
            wit::MutationAction::DeletePlaylist => Self::DeletePlaylist,
            wit::MutationAction::TrackMetadata => Self::TrackMetadata,
            wit::MutationAction::UpsertRadio => Self::UpsertRadio,
            wit::MutationAction::DeleteRadio => Self::DeleteRadio,
            wit::MutationAction::ImportRadios => Self::ImportRadios,
            wit::MutationAction::ExportRadios => Self::ExportRadios,
        }
    }
}

impl From<api::CollectionKind> for wit::CollectionKind {
    fn from(value: api::CollectionKind) -> Self {
        match value {
            api::CollectionKind::OwnedPlaylists => Self::OwnedPlaylists,
            api::CollectionKind::SavedTracks => Self::SavedTracks,
            api::CollectionKind::SavedAlbums => Self::SavedAlbums,
            api::CollectionKind::FollowedArtists => Self::FollowedArtists,
            api::CollectionKind::FollowedPlaylists => Self::FollowedPlaylists,
        }
    }
}

impl From<wit::CollectionKind> for api::CollectionKind {
    fn from(value: wit::CollectionKind) -> Self {
        match value {
            wit::CollectionKind::OwnedPlaylists => Self::OwnedPlaylists,
            wit::CollectionKind::SavedTracks => Self::SavedTracks,
            wit::CollectionKind::SavedAlbums => Self::SavedAlbums,
            wit::CollectionKind::FollowedArtists => Self::FollowedArtists,
            wit::CollectionKind::FollowedPlaylists => Self::FollowedPlaylists,
        }
    }
}

impl From<api::SearchCapability> for wit::SearchCapability {
    fn from(value: api::SearchCapability) -> Self {
        Self {
            intents: value
                .intents
                .into_iter()
                .map(|value| value.into())
                .collect(),
            results: value.results.into(),
        }
    }
}

impl From<wit::SearchCapability> for api::SearchCapability {
    fn from(value: wit::SearchCapability) -> Self {
        Self {
            intents: value
                .intents
                .into_iter()
                .map(|value| value.into())
                .collect(),
            results: value.results.into(),
        }
    }
}

impl From<api::ResolveCapability> for wit::ResolveCapability {
    fn from(value: api::ResolveCapability) -> Self {
        Self {
            target: value.target.into(),
            outputs: value
                .outputs
                .into_iter()
                .map(|value| value.into())
                .collect(),
            seek: value.seek.into(),
        }
    }
}

impl From<wit::ResolveCapability> for api::ResolveCapability {
    fn from(value: wit::ResolveCapability) -> Self {
        Self {
            target: value.target.into(),
            outputs: value
                .outputs
                .into_iter()
                .map(|value| value.into())
                .collect(),
            seek: value.seek.into(),
        }
    }
}

impl From<api::RelationCapability> for wit::RelationCapability {
    fn from(value: api::RelationCapability) -> Self {
        Self {
            parent: value.parent.into(),
            relation: value.relation.into(),
            child: value.child.into(),
        }
    }
}

impl From<wit::RelationCapability> for api::RelationCapability {
    fn from(value: wit::RelationCapability) -> Self {
        Self {
            parent: value.parent.into(),
            relation: value.relation.into(),
            child: value.child.into(),
        }
    }
}

impl From<api::MutationCapability> for wit::MutationCapability {
    fn from(value: api::MutationCapability) -> Self {
        Self {
            action: value.action.into(),
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::MutationCapability> for api::MutationCapability {
    fn from(value: wit::MutationCapability) -> Self {
        Self {
            action: value.action.into(),
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<api::Capabilities> for wit::Capabilities {
    fn from(value: api::Capabilities) -> Self {
        Self {
            search: value.search.map(|value| value.into()),
            browse: value.browse.into_iter().map(|value| value.into()).collect(),
            enumerate: value
                .enumerate
                .into_iter()
                .map(|value| value.into())
                .collect(),
            collections: value
                .collections
                .into_iter()
                .map(|value| value.into())
                .collect(),
            expand_url: value.expand_url,
            library_sync: value
                .library_sync
                .into_iter()
                .map(|value| value.into())
                .collect(),
            details: value
                .details
                .into_iter()
                .map(|value| value.into())
                .collect(),
            artwork: value
                .artwork
                .into_iter()
                .map(|value| value.into())
                .collect(),
            lyrics: value.lyrics.into_iter().map(|value| value.into()).collect(),
            stream_resolve: value
                .stream_resolve
                .into_iter()
                .map(|value| value.into())
                .collect(),
            offline_downloads: value
                .offline_downloads
                .into_iter()
                .map(|value| value.into())
                .collect(),
            recommendations: value
                .recommendations
                .into_iter()
                .map(|value| value.into())
                .collect(),
            playback_reporting: value
                .playback_reporting
                .into_iter()
                .map(|value| value.into())
                .collect(),
            resume_position: value
                .resume_position
                .into_iter()
                .map(|value| value.into())
                .collect(),
            relations: value
                .relations
                .into_iter()
                .map(|value| value.into())
                .collect(),
            mutations: value
                .mutations
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::Capabilities> for api::Capabilities {
    fn from(value: wit::Capabilities) -> Self {
        Self {
            search: value.search.map(|value| value.into()),
            browse: value.browse.into_iter().map(|value| value.into()).collect(),
            enumerate: value
                .enumerate
                .into_iter()
                .map(|value| value.into())
                .collect(),
            collections: value
                .collections
                .into_iter()
                .map(|value| value.into())
                .collect(),
            expand_url: value.expand_url,
            library_sync: value
                .library_sync
                .into_iter()
                .map(|value| value.into())
                .collect(),
            details: value
                .details
                .into_iter()
                .map(|value| value.into())
                .collect(),
            artwork: value
                .artwork
                .into_iter()
                .map(|value| value.into())
                .collect(),
            lyrics: value.lyrics.into_iter().map(|value| value.into()).collect(),
            stream_resolve: value
                .stream_resolve
                .into_iter()
                .map(|value| value.into())
                .collect(),
            offline_downloads: value
                .offline_downloads
                .into_iter()
                .map(|value| value.into())
                .collect(),
            recommendations: value
                .recommendations
                .into_iter()
                .map(|value| value.into())
                .collect(),
            playback_reporting: value
                .playback_reporting
                .into_iter()
                .map(|value| value.into())
                .collect(),
            resume_position: value
                .resume_position
                .into_iter()
                .map(|value| value.into())
                .collect(),
            relations: value
                .relations
                .into_iter()
                .map(|value| value.into())
                .collect(),
            mutations: value
                .mutations
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<api::CapabilityEvidence> for wit::CapabilityEvidence {
    fn from(value: api::CapabilityEvidence) -> Self {
        Self {
            capabilities: value.capabilities.into(),
            undetermined_targets: value
                .undetermined_targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::CapabilityEvidence> for api::CapabilityEvidence {
    fn from(value: wit::CapabilityEvidence) -> Self {
        Self {
            capabilities: value.capabilities.into(),
            undetermined_targets: value
                .undetermined_targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{api, wit};

    #[test]
    fn playlist_name_and_description_permissions_remain_distinct_across_wit() {
        assert!(matches!(
            wit::MutationAction::from(api::MutationAction::RenamePlaylist),
            wit::MutationAction::RenamePlaylist
        ));
        assert!(matches!(
            api::MutationAction::from(wit::MutationAction::SetPlaylistDescription),
            api::MutationAction::SetPlaylistDescription
        ));
    }
}
