use super::super::__bindings::crafix::music_provider::catalog as wit;
use super::super::types::catalog as api;

impl From<api::BrowseFolder> for wit::BrowseFolder {
    fn from(value: api::BrowseFolder) -> Self {
        Self {
            path: value.path,
            name: value.name,
            subtitle: value.subtitle,
            translation_key: value.translation_key,
            artwork: value.artwork.map(|value| value.into()),
        }
    }
}

impl From<wit::BrowseFolder> for api::BrowseFolder {
    fn from(value: wit::BrowseFolder) -> Self {
        Self {
            path: value.path,
            name: value.name,
            subtitle: value.subtitle,
            translation_key: value.translation_key,
            artwork: value.artwork.map(|value| value.into()),
        }
    }
}

impl From<api::PlatformItem> for wit::PlatformItem {
    fn from(value: api::PlatformItem) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            subtitle: value.subtitle,
            artwork: value.artwork.map(|value| value.into()),
            availability: value.availability.into(),
            playback: value.playback.map(Into::into),
        }
    }
}

impl From<wit::PlatformItem> for api::PlatformItem {
    fn from(value: wit::PlatformItem) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            subtitle: value.subtitle,
            artwork: value.artwork.map(|value| value.into()),
            availability: value.availability.into(),
            playback: value.playback.map(Into::into),
        }
    }
}

impl From<api::BrowseItem> for wit::BrowseItem {
    fn from(value: api::BrowseItem) -> Self {
        match value {
            api::BrowseItem::Track(value) => Self::Track(value.into()),
            api::BrowseItem::Audiobook(value) => Self::Audiobook(value.into()),
            api::BrowseItem::Podcast(value) => Self::Podcast(value.into()),
            api::BrowseItem::PodcastEpisode(value) => Self::PodcastEpisode(value.into()),
            api::BrowseItem::Radio(value) => Self::Radio(value.into()),
            api::BrowseItem::Album(value) => Self::Album(value.into()),
            api::BrowseItem::Artist(value) => Self::Artist(value.into()),
            api::BrowseItem::Playlist(value) => Self::Playlist(value.into()),
            api::BrowseItem::Folder(value) => Self::Folder(value.into()),
            api::BrowseItem::PlatformItem(value) => Self::PlatformItem(value.into()),
        }
    }
}

impl From<wit::BrowseItem> for api::BrowseItem {
    fn from(value: wit::BrowseItem) -> Self {
        match value {
            wit::BrowseItem::Track(value) => Self::Track(value.into()),
            wit::BrowseItem::Audiobook(value) => Self::Audiobook(value.into()),
            wit::BrowseItem::Podcast(value) => Self::Podcast(value.into()),
            wit::BrowseItem::PodcastEpisode(value) => Self::PodcastEpisode(value.into()),
            wit::BrowseItem::Radio(value) => Self::Radio(value.into()),
            wit::BrowseItem::Album(value) => Self::Album(value.into()),
            wit::BrowseItem::Artist(value) => Self::Artist(value.into()),
            wit::BrowseItem::Playlist(value) => Self::Playlist(value.into()),
            wit::BrowseItem::Folder(value) => Self::Folder(value.into()),
            wit::BrowseItem::PlatformItem(value) => Self::PlatformItem(value.into()),
        }
    }
}

impl From<api::SearchRequest> for wit::SearchRequest {
    fn from(value: api::SearchRequest) -> Self {
        Self {
            query: value.query,
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            page: value.page.into(),
        }
    }
}

impl From<wit::SearchRequest> for api::SearchRequest {
    fn from(value: wit::SearchRequest) -> Self {
        Self {
            query: value.query,
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            page: value.page.into(),
        }
    }
}

impl From<api::SearchPage> for wit::SearchPage {
    fn from(value: api::SearchPage) -> Self {
        Self {
            tracks: value.tracks.into_iter().map(|value| value.into()).collect(),
            audiobooks: value
                .audiobooks
                .into_iter()
                .map(|value| value.into())
                .collect(),
            podcasts: value
                .podcasts
                .into_iter()
                .map(|value| value.into())
                .collect(),
            podcast_episodes: value
                .podcast_episodes
                .into_iter()
                .map(|value| value.into())
                .collect(),
            radios: value.radios.into_iter().map(|value| value.into()).collect(),
            albums: value.albums.into_iter().map(|value| value.into()).collect(),
            artists: value
                .artists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            playlists: value
                .playlists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            platform_items: value
                .platform_items
                .into_iter()
                .map(|value| value.into())
                .collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<wit::SearchPage> for api::SearchPage {
    fn from(value: wit::SearchPage) -> Self {
        Self {
            tracks: value.tracks.into_iter().map(|value| value.into()).collect(),
            audiobooks: value
                .audiobooks
                .into_iter()
                .map(|value| value.into())
                .collect(),
            podcasts: value
                .podcasts
                .into_iter()
                .map(|value| value.into())
                .collect(),
            podcast_episodes: value
                .podcast_episodes
                .into_iter()
                .map(|value| value.into())
                .collect(),
            radios: value.radios.into_iter().map(|value| value.into()).collect(),
            albums: value.albums.into_iter().map(|value| value.into()).collect(),
            artists: value
                .artists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            playlists: value
                .playlists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            platform_items: value
                .platform_items
                .into_iter()
                .map(|value| value.into())
                .collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<api::BrowseRequest> for wit::BrowseRequest {
    fn from(value: api::BrowseRequest) -> Self {
        Self {
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            path: value.path,
            page: value.page.into(),
        }
    }
}

impl From<wit::BrowseRequest> for api::BrowseRequest {
    fn from(value: wit::BrowseRequest) -> Self {
        Self {
            targets: value
                .targets
                .into_iter()
                .map(|value| value.into())
                .collect(),
            path: value.path,
            page: value.page.into(),
        }
    }
}

impl From<api::BrowsePage> for wit::BrowsePage {
    fn from(value: api::BrowsePage) -> Self {
        Self {
            items: value.items.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<wit::BrowsePage> for api::BrowsePage {
    fn from(value: wit::BrowsePage) -> Self {
        Self {
            items: value.items.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<api::EnumerateRequest> for wit::EnumerateRequest {
    fn from(value: api::EnumerateRequest) -> Self {
        Self {
            target: value.target.into(),
            page: value.page.into(),
        }
    }
}

impl From<wit::EnumerateRequest> for api::EnumerateRequest {
    fn from(value: wit::EnumerateRequest) -> Self {
        Self {
            target: value.target.into(),
            page: value.page.into(),
        }
    }
}

impl From<api::ExpandUrlRequest> for wit::ExpandUrlRequest {
    fn from(value: api::ExpandUrlRequest) -> Self {
        Self {
            url: value.url,
            page: value.page.into(),
        }
    }
}

impl From<wit::ExpandUrlRequest> for api::ExpandUrlRequest {
    fn from(value: wit::ExpandUrlRequest) -> Self {
        Self {
            url: value.url,
            page: value.page.into(),
        }
    }
}

impl From<api::TracksPage> for wit::TracksPage {
    fn from(value: api::TracksPage) -> Self {
        Self {
            tracks: value.tracks.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<wit::TracksPage> for api::TracksPage {
    fn from(value: wit::TracksPage) -> Self {
        Self {
            tracks: value.tracks.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<api::AlbumsPage> for wit::AlbumsPage {
    fn from(value: api::AlbumsPage) -> Self {
        Self {
            albums: value.albums.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<wit::AlbumsPage> for api::AlbumsPage {
    fn from(value: wit::AlbumsPage) -> Self {
        Self {
            albums: value.albums.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<api::ArtistsPage> for wit::ArtistsPage {
    fn from(value: api::ArtistsPage) -> Self {
        Self {
            artists: value
                .artists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<wit::ArtistsPage> for api::ArtistsPage {
    fn from(value: wit::ArtistsPage) -> Self {
        Self {
            artists: value
                .artists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<api::PodcastEpisodesPage> for wit::PodcastEpisodesPage {
    fn from(value: api::PodcastEpisodesPage) -> Self {
        Self {
            episodes: value
                .episodes
                .into_iter()
                .map(|value| value.into())
                .collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<wit::PodcastEpisodesPage> for api::PodcastEpisodesPage {
    fn from(value: wit::PodcastEpisodesPage) -> Self {
        Self {
            episodes: value
                .episodes
                .into_iter()
                .map(|value| value.into())
                .collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<api::PlaylistItemsRequest> for wit::PlaylistItemsRequest {
    fn from(value: api::PlaylistItemsRequest) -> Self {
        Self {
            playlist_id: value.playlist_id,
            page: value.page.into(),
            expected_revision: value.expected_revision,
        }
    }
}

impl From<wit::PlaylistItemsRequest> for api::PlaylistItemsRequest {
    fn from(value: wit::PlaylistItemsRequest) -> Self {
        Self {
            playlist_id: value.playlist_id,
            page: value.page.into(),
            expected_revision: value.expected_revision,
        }
    }
}

impl From<api::PlaylistItemsPage> for wit::PlaylistItemsPage {
    fn from(value: api::PlaylistItemsPage) -> Self {
        Self {
            items: value.items.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
            revision: value.revision,
        }
    }
}

impl From<wit::PlaylistItemsPage> for api::PlaylistItemsPage {
    fn from(value: wit::PlaylistItemsPage) -> Self {
        Self {
            items: value.items.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
            revision: value.revision,
        }
    }
}

impl From<api::CollectionRequest> for wit::CollectionRequest {
    fn from(value: api::CollectionRequest) -> Self {
        Self {
            collection: value.collection.into(),
            page: value.page.into(),
        }
    }
}

impl From<wit::CollectionRequest> for api::CollectionRequest {
    fn from(value: wit::CollectionRequest) -> Self {
        Self {
            collection: value.collection.into(),
            page: value.page.into(),
        }
    }
}

impl From<api::CollectionItem> for wit::CollectionItem {
    fn from(value: api::CollectionItem) -> Self {
        Self {
            item: value.item.into(),
            related_at_ms: value.related_at_ms,
        }
    }
}

impl From<wit::CollectionItem> for api::CollectionItem {
    fn from(value: wit::CollectionItem) -> Self {
        Self {
            item: value.item.into(),
            related_at_ms: value.related_at_ms,
        }
    }
}

impl From<api::CollectionPage> for wit::CollectionPage {
    fn from(value: api::CollectionPage) -> Self {
        Self {
            items: value.items.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<wit::CollectionPage> for api::CollectionPage {
    fn from(value: wit::CollectionPage) -> Self {
        Self {
            items: value.items.into_iter().map(|value| value.into()).collect(),
            next_cursor: value.next_cursor,
        }
    }
}

impl From<api::PlatformPlayback> for wit::PlatformPlayback {
    fn from(value: api::PlatformPlayback) -> Self {
        match value {
            api::PlatformPlayback::OnDemand { duration_ms } => Self::OnDemand(duration_ms),
            api::PlatformPlayback::Live {} => Self::Live,
        }
    }
}

impl From<wit::PlatformPlayback> for api::PlatformPlayback {
    fn from(value: wit::PlatformPlayback) -> Self {
        match value {
            wit::PlatformPlayback::OnDemand(duration_ms) => Self::OnDemand { duration_ms },
            wit::PlatformPlayback::Live => Self::Live {},
        }
    }
}

impl From<api::PlatformItemsPage> for wit::PlatformItemsPage {
    fn from(value: api::PlatformItemsPage) -> Self {
        Self { items: value.items.into_iter().map(Into::into).collect(), next_cursor: value.next_cursor }
    }
}

impl From<wit::PlatformItemsPage> for api::PlatformItemsPage {
    fn from(value: wit::PlatformItemsPage) -> Self {
        Self { items: value.items.into_iter().map(Into::into).collect(), next_cursor: value.next_cursor }
    }
}
