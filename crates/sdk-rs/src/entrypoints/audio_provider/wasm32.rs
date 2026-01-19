use super::*;

#[cfg(target_arch = "wasm32")]
mod wit {
    wit_bindgen::generate!({
        skip: ["init-extension"],
        world: "audio-provider",
        path: "../../wit/v0.1.0",
        with: {
            "crafix:extension/host": crate::runtime::sys::bindings,
        },
    });
}

#[cfg(target_arch = "wasm32")]
use wit::crafix::extension::{catalog as wit_catalog, music as wit_music};

#[cfg(target_arch = "wasm32")]
impl From<music::Track> for wit_music::Track {
    fn from(track: music::Track) -> Self {
        Self {
            id: track.id,
            title: track.title,
            artist: track.artist,
            album: track.album,
            duration_ms: track.duration_ms,
            artwork_url: track.artwork_url,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<music::StreamRequest> for wit_music::StreamRequest {
    fn from(req: music::StreamRequest) -> Self {
        Self {
            url: req.url,
            headers: req.headers,
            mime_type: req.mime_type,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::ErrorCode> for wit_catalog::ErrorCode {
    fn from(code: catalog::ErrorCode) -> Self {
        match code {
            catalog::ErrorCode::NotSupported => Self::NotSupported,
            catalog::ErrorCode::Unauthenticated => Self::Unauthenticated,
            catalog::ErrorCode::Forbidden => Self::Forbidden,
            catalog::ErrorCode::NotFound => Self::NotFound,
            catalog::ErrorCode::InvalidArgument => Self::InvalidArgument,
            catalog::ErrorCode::Timeout => Self::Timeout,
            catalog::ErrorCode::RateLimited => Self::RateLimited,
            catalog::ErrorCode::Transient => Self::Transient,
            catalog::ErrorCode::Other => Self::Other,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::ProviderError> for wit_catalog::Error {
    fn from(err: catalog::ProviderError) -> Self {
        Self {
            code: err.code.into(),
            message: err.message,
            retry_after_ms: err.retry_after_ms,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::ProviderFeatures> for wit_catalog::ProviderFeatures {
    fn from(v: catalog::ProviderFeatures) -> Self {
        Self {
            requires_auth: v.requires_auth,
            supports_browse: v.supports_browse,
            supports_search_tracks: v.supports_search_tracks,
            supports_search_albums: v.supports_search_albums,
            supports_search_artists: v.supports_search_artists,
            supports_search_playlists: v.supports_search_playlists,
            supports_albums: v.supports_albums,
            supports_artists: v.supports_artists,
            supports_playlists: v.supports_playlists,
            supports_user_library: v.supports_user_library,
            supports_user_playlists: v.supports_user_playlists,
            supports_playlist_edit: v.supports_playlist_edit,
            supports_saved_tracks: v.supports_saved_tracks,
            supports_saved_albums: v.supports_saved_albums,
            supports_followed_artists: v.supports_followed_artists,
            supports_followed_playlists: v.supports_followed_playlists,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::User> for wit_catalog::User {
    fn from(v: catalog::User) -> Self {
        Self {
            id: v.id,
            display_name: v.display_name,
            avatar_url: v.avatar_url,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::AuthStatus> for wit_catalog::AuthStatus {
    fn from(v: catalog::AuthStatus) -> Self {
        Self {
            authenticated: v.authenticated,
            user: v.user.map(Into::into),
            expires_at_unix_ms: v.expires_at_unix_ms,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::DeviceCode> for wit_catalog::DeviceCode {
    fn from(v: catalog::DeviceCode) -> Self {
        Self {
            verification_url: v.verification_url,
            user_code: v.user_code,
            expires_at_unix_ms: v.expires_at_unix_ms,
            poll_interval_ms: v.poll_interval_ms,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::AuthFlow> for wit_catalog::AuthFlow {
    fn from(v: catalog::AuthFlow) -> Self {
        match v {
            catalog::AuthFlow::None => Self::None,
            catalog::AuthFlow::ExternalUrl(url) => Self::ExternalUrl(url),
            catalog::AuthFlow::WebviewPage(page) => Self::WebviewPage(page),
            catalog::AuthFlow::DeviceCode(code) => Self::DeviceCode(code.into()),
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::Album> for wit_catalog::Album {
    fn from(v: catalog::Album) -> Self {
        Self {
            id: v.id,
            title: v.title,
            artist: v.artist,
            artwork_url: v.artwork_url,
            description: v.description,
            release_year: v.release_year,
            track_count: v.track_count,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::Artist> for wit_catalog::Artist {
    fn from(v: catalog::Artist) -> Self {
        Self {
            id: v.id,
            name: v.name,
            artwork_url: v.artwork_url,
            description: v.description,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::Playlist> for wit_catalog::Playlist {
    fn from(v: catalog::Playlist) -> Self {
        Self {
            id: v.id,
            name: v.name,
            owner: v.owner.map(Into::into),
            description: v.description,
            artwork_url: v.artwork_url,
            track_count: v.track_count,
            editable: v.editable,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::BrowseNode> for wit_catalog::BrowseNode {
    fn from(v: catalog::BrowseNode) -> Self {
        Self {
            id: v.id,
            title: v.title,
            subtitle: v.subtitle,
            artwork_url: v.artwork_url,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::BrowseItem> for wit_catalog::BrowseItem {
    fn from(v: catalog::BrowseItem) -> Self {
        match v {
            catalog::BrowseItem::Node(node) => Self::Node(node.into()),
            catalog::BrowseItem::Track(track) => Self::Track(track.into()),
            catalog::BrowseItem::Album(album) => Self::Album(album.into()),
            catalog::BrowseItem::Artist(artist) => Self::Artist(artist.into()),
            catalog::BrowseItem::Playlist(pl) => Self::Playlist(pl.into()),
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::TrackPage> for wit_catalog::TrackPage {
    fn from(v: catalog::TrackPage) -> Self {
        Self {
            items: v.items.into_iter().map(Into::into).collect(),
            next_cursor: v.next_cursor,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::AlbumPage> for wit_catalog::AlbumPage {
    fn from(v: catalog::AlbumPage) -> Self {
        Self {
            items: v.items.into_iter().map(Into::into).collect(),
            next_cursor: v.next_cursor,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::ArtistPage> for wit_catalog::ArtistPage {
    fn from(v: catalog::ArtistPage) -> Self {
        Self {
            items: v.items.into_iter().map(Into::into).collect(),
            next_cursor: v.next_cursor,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::PlaylistPage> for wit_catalog::PlaylistPage {
    fn from(v: catalog::PlaylistPage) -> Self {
        Self {
            items: v.items.into_iter().map(Into::into).collect(),
            next_cursor: v.next_cursor,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::BrowsePage> for wit_catalog::BrowsePage {
    fn from(v: catalog::BrowsePage) -> Self {
        Self {
            items: v.items.into_iter().map(Into::into).collect(),
            next_cursor: v.next_cursor,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::PlaylistTrackItem> for wit_catalog::PlaylistTrackItem {
    fn from(v: catalog::PlaylistTrackItem) -> Self {
        Self {
            item_id: v.item_id,
            track: v.track.into(),
            added_at_unix_ms: v.added_at_unix_ms,
            added_by: v.added_by.map(Into::into),
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::PlaylistTrackPage> for wit_catalog::PlaylistTrackPage {
    fn from(v: catalog::PlaylistTrackPage) -> Self {
        Self {
            items: v.items.into_iter().map(Into::into).collect(),
            next_cursor: v.next_cursor,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::SavedTrack> for wit_catalog::SavedTrack {
    fn from(v: catalog::SavedTrack) -> Self {
        Self {
            track: v.track.into(),
            saved_at_unix_ms: v.saved_at_unix_ms,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::SavedTrackPage> for wit_catalog::SavedTrackPage {
    fn from(v: catalog::SavedTrackPage) -> Self {
        Self {
            items: v.items.into_iter().map(Into::into).collect(),
            next_cursor: v.next_cursor,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::SavedAlbum> for wit_catalog::SavedAlbum {
    fn from(v: catalog::SavedAlbum) -> Self {
        Self {
            album: v.album.into(),
            saved_at_unix_ms: v.saved_at_unix_ms,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::SavedAlbumPage> for wit_catalog::SavedAlbumPage {
    fn from(v: catalog::SavedAlbumPage) -> Self {
        Self {
            items: v.items.into_iter().map(Into::into).collect(),
            next_cursor: v.next_cursor,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::FollowedArtist> for wit_catalog::FollowedArtist {
    fn from(v: catalog::FollowedArtist) -> Self {
        Self {
            artist: v.artist.into(),
            followed_at_unix_ms: v.followed_at_unix_ms,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::FollowedArtistPage> for wit_catalog::FollowedArtistPage {
    fn from(v: catalog::FollowedArtistPage) -> Self {
        Self {
            items: v.items.into_iter().map(Into::into).collect(),
            next_cursor: v.next_cursor,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::FollowedPlaylist> for wit_catalog::FollowedPlaylist {
    fn from(v: catalog::FollowedPlaylist) -> Self {
        Self {
            playlist: v.playlist.into(),
            followed_at_unix_ms: v.followed_at_unix_ms,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<catalog::FollowedPlaylistPage> for wit_catalog::FollowedPlaylistPage {
    fn from(v: catalog::FollowedPlaylistPage) -> Self {
        Self {
            items: v.items.into_iter().map(Into::into).collect(),
            next_cursor: v.next_cursor,
        }
    }
}

#[cfg(target_arch = "wasm32")]
wit::export!(Component with_types_in wit);

#[cfg(target_arch = "wasm32")]
struct Component;

#[cfg(target_arch = "wasm32")]
fn internal_error(message: impl Into<String>) -> wit_catalog::Error {
    catalog::ProviderError {
        code: catalog::ErrorCode::Other,
        message: message.into(),
        retry_after_ms: None,
    }
    .into()
}

#[cfg(target_arch = "wasm32")]
impl wit::Guest for Component {
    fn features(
        provider_id: String,
    ) -> std::result::Result<wit_catalog::ProviderFeatures, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.features(provider_id)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn auth_status(
        provider_id: String,
    ) -> std::result::Result<wit_catalog::AuthStatus, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.auth_status(provider_id)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn auth_start(
        provider_id: String,
    ) -> std::result::Result<wit_catalog::AuthFlow, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.auth_start(provider_id)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn auth_logout(provider_id: String) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.auth_logout(provider_id).map_err(Into::into)
    }

    fn search_tracks(
        provider_id: String,
        query: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::TrackPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.search_tracks(provider_id, query, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn search_albums(
        provider_id: String,
        query: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::AlbumPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.search_albums(provider_id, query, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn search_artists(
        provider_id: String,
        query: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::ArtistPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.search_artists(provider_id, query, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn search_playlists(
        provider_id: String,
        query: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::PlaylistPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.search_playlists(provider_id, query, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn browse_root(
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::BrowsePage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.browse_root(provider_id, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn browse_node(
        provider_id: String,
        node_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::BrowsePage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.browse_node(provider_id, node_id, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn get_track(
        provider_id: String,
        track_id: String,
    ) -> std::result::Result<wit_music::Track, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.get_track(provider_id, track_id)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn get_album(
        provider_id: String,
        album_id: String,
    ) -> std::result::Result<wit_catalog::Album, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.get_album(provider_id, album_id)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn get_artist(
        provider_id: String,
        artist_id: String,
    ) -> std::result::Result<wit_catalog::Artist, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.get_artist(provider_id, artist_id)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn get_playlist(
        provider_id: String,
        playlist_id: String,
    ) -> std::result::Result<wit_catalog::Playlist, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.get_playlist(provider_id, playlist_id)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn list_album_tracks(
        provider_id: String,
        album_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::TrackPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.list_album_tracks(provider_id, album_id, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn list_artist_albums(
        provider_id: String,
        artist_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::AlbumPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.list_artist_albums(provider_id, artist_id, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn list_artist_top_tracks(
        provider_id: String,
        artist_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::TrackPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.list_artist_top_tracks(provider_id, artist_id, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn list_playlist_tracks(
        provider_id: String,
        playlist_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::PlaylistTrackPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.list_playlist_tracks(provider_id, playlist_id, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn resolve_track_stream(
        provider_id: String,
        track_id: String,
    ) -> std::result::Result<wit_music::StreamRequest, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.resolve_track_stream(provider_id, track_id)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn expand_url(
        provider_id: String,
        url: String,
        limit: u32,
    ) -> std::result::Result<wit_catalog::TrackPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.expand_url(provider_id, url, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn list_user_playlists(
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::PlaylistPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.list_user_playlists(provider_id, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn create_user_playlist(
        provider_id: String,
        name: String,
        description: Option<String>,
    ) -> std::result::Result<wit_catalog::Playlist, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.create_user_playlist(provider_id, name, description)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn update_user_playlist(
        provider_id: String,
        playlist_id: String,
        name: Option<String>,
        description: Option<String>,
    ) -> std::result::Result<wit_catalog::Playlist, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.update_user_playlist(provider_id, playlist_id, name, description)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn delete_user_playlist(
        provider_id: String,
        playlist_id: String,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.delete_user_playlist(provider_id, playlist_id)
            .map_err(Into::into)
    }

    fn add_tracks_to_user_playlist(
        provider_id: String,
        playlist_id: String,
        track_ids: Vec<String>,
        position: Option<u32>,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.add_tracks_to_user_playlist(provider_id, playlist_id, track_ids, position)
            .map_err(Into::into)
    }

    fn remove_tracks_from_user_playlist(
        provider_id: String,
        playlist_id: String,
        item_ids: Vec<String>,
        track_ids: Vec<String>,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.remove_tracks_from_user_playlist(provider_id, playlist_id, item_ids, track_ids)
            .map_err(Into::into)
    }

    fn reorder_user_playlist_items(
        provider_id: String,
        playlist_id: String,
        item_ids: Vec<String>,
        insert_before_item_id: Option<String>,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.reorder_user_playlist_items(provider_id, playlist_id, item_ids, insert_before_item_id)
            .map_err(Into::into)
    }

    fn list_saved_tracks(
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::SavedTrackPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.list_saved_tracks(provider_id, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn save_tracks(
        provider_id: String,
        track_ids: Vec<String>,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.save_tracks(provider_id, track_ids).map_err(Into::into)
    }

    fn unsave_tracks(
        provider_id: String,
        track_ids: Vec<String>,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.unsave_tracks(provider_id, track_ids)
            .map_err(Into::into)
    }

    fn list_saved_albums(
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::SavedAlbumPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.list_saved_albums(provider_id, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn save_albums(
        provider_id: String,
        album_ids: Vec<String>,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.save_albums(provider_id, album_ids).map_err(Into::into)
    }

    fn unsave_albums(
        provider_id: String,
        album_ids: Vec<String>,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.unsave_albums(provider_id, album_ids)
            .map_err(Into::into)
    }

    fn list_followed_artists(
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::FollowedArtistPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.list_followed_artists(provider_id, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn follow_artists(
        provider_id: String,
        artist_ids: Vec<String>,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.follow_artists(provider_id, artist_ids)
            .map_err(Into::into)
    }

    fn unfollow_artists(
        provider_id: String,
        artist_ids: Vec<String>,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.unfollow_artists(provider_id, artist_ids)
            .map_err(Into::into)
    }

    fn list_followed_playlists(
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_catalog::FollowedPlaylistPage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.list_followed_playlists(provider_id, cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn follow_playlists(
        provider_id: String,
        playlist_ids: Vec<String>,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.follow_playlists(provider_id, playlist_ids)
            .map_err(Into::into)
    }

    fn unfollow_playlists(
        provider_id: String,
        playlist_ids: Vec<String>,
    ) -> std::result::Result<bool, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };
        ext.unfollow_playlists(provider_id, playlist_ids)
            .map_err(Into::into)
    }
}
