//! Audio provider entrypoint (supported by the runtime).

use extension_core::{catalog, music};

pub type Result<T> = std::result::Result<T, catalog::ProviderError>;

fn not_supported(message: impl Into<String>) -> catalog::ProviderError {
    catalog::ProviderError {
        code: catalog::ErrorCode::NotSupported,
        message: message.into(),
        retry_after_ms: None,
    }
}

pub trait AudioProviderExtension: Send + Sync + 'static {
    fn new() -> Self
    where
        Self: Sized;

    fn init(&mut self) -> Result<()> {
        Ok(())
    }

    fn features(&mut self, provider_id: String) -> Result<catalog::ProviderFeatures> {
        let _ = provider_id;
        Ok(catalog::ProviderFeatures {
            requires_auth: false,
            supports_browse: false,
            supports_search_tracks: true,
            supports_search_albums: false,
            supports_search_artists: false,
            supports_search_playlists: false,
            supports_albums: false,
            supports_artists: false,
            supports_playlists: false,
            supports_user_library: false,
            supports_user_playlists: false,
            supports_playlist_edit: false,
            supports_saved_tracks: false,
            supports_saved_albums: false,
            supports_followed_artists: false,
            supports_followed_playlists: false,
        })
    }

    fn auth_status(&mut self, provider_id: String) -> Result<catalog::AuthStatus> {
        let _ = provider_id;
        Ok(catalog::AuthStatus {
            authenticated: false,
            user: None,
            expires_at_unix_ms: None,
        })
    }

    fn auth_start(&mut self, provider_id: String) -> Result<catalog::AuthFlow> {
        let _ = provider_id;
        Err(not_supported("auth_start is not supported"))
    }

    fn auth_logout(&mut self, provider_id: String) -> Result<bool> {
        let _ = provider_id;
        Err(not_supported("auth_logout is not supported"))
    }

    fn search_tracks(
        &mut self,
        provider_id: String,
        query: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::TrackPage>;

    fn search_albums(
        &mut self,
        provider_id: String,
        query: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::AlbumPage> {
        let _ = (provider_id, query, cursor, limit);
        Err(not_supported("search_albums is not supported"))
    }

    fn search_artists(
        &mut self,
        provider_id: String,
        query: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::ArtistPage> {
        let _ = (provider_id, query, cursor, limit);
        Err(not_supported("search_artists is not supported"))
    }

    fn search_playlists(
        &mut self,
        provider_id: String,
        query: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::PlaylistPage> {
        let _ = (provider_id, query, cursor, limit);
        Err(not_supported("search_playlists is not supported"))
    }

    fn browse_root(
        &mut self,
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::BrowsePage> {
        let _ = (provider_id, cursor, limit);
        Err(not_supported("browse_root is not supported"))
    }

    fn browse_node(
        &mut self,
        provider_id: String,
        node_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::BrowsePage> {
        let _ = (provider_id, node_id, cursor, limit);
        Err(not_supported("browse_node is not supported"))
    }

    fn get_track(&mut self, provider_id: String, track_id: String) -> Result<music::Track> {
        let _ = (provider_id, track_id);
        Err(not_supported("get_track is not supported"))
    }

    fn get_album(&mut self, provider_id: String, album_id: String) -> Result<catalog::Album> {
        let _ = (provider_id, album_id);
        Err(not_supported("get_album is not supported"))
    }

    fn get_artist(&mut self, provider_id: String, artist_id: String) -> Result<catalog::Artist> {
        let _ = (provider_id, artist_id);
        Err(not_supported("get_artist is not supported"))
    }

    fn get_playlist(
        &mut self,
        provider_id: String,
        playlist_id: String,
    ) -> Result<catalog::Playlist> {
        let _ = (provider_id, playlist_id);
        Err(not_supported("get_playlist is not supported"))
    }

    fn list_album_tracks(
        &mut self,
        provider_id: String,
        album_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::TrackPage> {
        let _ = (provider_id, album_id, cursor, limit);
        Err(not_supported("list_album_tracks is not supported"))
    }

    fn list_artist_albums(
        &mut self,
        provider_id: String,
        artist_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::AlbumPage> {
        let _ = (provider_id, artist_id, cursor, limit);
        Err(not_supported("list_artist_albums is not supported"))
    }

    fn list_artist_top_tracks(
        &mut self,
        provider_id: String,
        artist_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::TrackPage> {
        let _ = (provider_id, artist_id, cursor, limit);
        Err(not_supported("list_artist_top_tracks is not supported"))
    }

    fn list_playlist_tracks(
        &mut self,
        provider_id: String,
        playlist_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::PlaylistTrackPage> {
        let _ = (provider_id, playlist_id, cursor, limit);
        Err(not_supported("list_playlist_tracks is not supported"))
    }

    fn resolve_track_stream(
        &mut self,
        provider_id: String,
        track_id: String,
    ) -> Result<music::StreamRequest>;

    fn expand_url(
        &mut self,
        provider_id: String,
        url: String,
        limit: u32,
    ) -> Result<catalog::TrackPage> {
        let _ = (provider_id, url, limit);
        Err(not_supported("expand_url is not supported"))
    }

    fn list_user_playlists(
        &mut self,
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::PlaylistPage> {
        let _ = (provider_id, cursor, limit);
        Err(not_supported("list_user_playlists is not supported"))
    }

    fn create_user_playlist(
        &mut self,
        provider_id: String,
        name: String,
        description: Option<String>,
    ) -> Result<catalog::Playlist> {
        let _ = (provider_id, name, description);
        Err(not_supported("create_user_playlist is not supported"))
    }

    fn update_user_playlist(
        &mut self,
        provider_id: String,
        playlist_id: String,
        name: Option<String>,
        description: Option<String>,
    ) -> Result<catalog::Playlist> {
        let _ = (provider_id, playlist_id, name, description);
        Err(not_supported("update_user_playlist is not supported"))
    }

    fn delete_user_playlist(&mut self, provider_id: String, playlist_id: String) -> Result<bool> {
        let _ = (provider_id, playlist_id);
        Err(not_supported("delete_user_playlist is not supported"))
    }

    fn add_tracks_to_user_playlist(
        &mut self,
        provider_id: String,
        playlist_id: String,
        track_ids: Vec<String>,
        position: Option<u32>,
    ) -> Result<bool> {
        let _ = (provider_id, playlist_id, track_ids, position);
        Err(not_supported(
            "add_tracks_to_user_playlist is not supported",
        ))
    }

    fn remove_tracks_from_user_playlist(
        &mut self,
        provider_id: String,
        playlist_id: String,
        item_ids: Vec<String>,
        track_ids: Vec<String>,
    ) -> Result<bool> {
        let _ = (provider_id, playlist_id, item_ids, track_ids);
        Err(not_supported(
            "remove_tracks_from_user_playlist is not supported",
        ))
    }

    fn reorder_user_playlist_items(
        &mut self,
        provider_id: String,
        playlist_id: String,
        item_ids: Vec<String>,
        insert_before_item_id: Option<String>,
    ) -> Result<bool> {
        let _ = (provider_id, playlist_id, item_ids, insert_before_item_id);
        Err(not_supported(
            "reorder_user_playlist_items is not supported",
        ))
    }

    fn list_saved_tracks(
        &mut self,
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::SavedTrackPage> {
        let _ = (provider_id, cursor, limit);
        Err(not_supported("list_saved_tracks is not supported"))
    }

    fn save_tracks(&mut self, provider_id: String, track_ids: Vec<String>) -> Result<bool> {
        let _ = (provider_id, track_ids);
        Err(not_supported("save_tracks is not supported"))
    }

    fn unsave_tracks(&mut self, provider_id: String, track_ids: Vec<String>) -> Result<bool> {
        let _ = (provider_id, track_ids);
        Err(not_supported("unsave_tracks is not supported"))
    }

    fn list_saved_albums(
        &mut self,
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::SavedAlbumPage> {
        let _ = (provider_id, cursor, limit);
        Err(not_supported("list_saved_albums is not supported"))
    }

    fn save_albums(&mut self, provider_id: String, album_ids: Vec<String>) -> Result<bool> {
        let _ = (provider_id, album_ids);
        Err(not_supported("save_albums is not supported"))
    }

    fn unsave_albums(&mut self, provider_id: String, album_ids: Vec<String>) -> Result<bool> {
        let _ = (provider_id, album_ids);
        Err(not_supported("unsave_albums is not supported"))
    }

    fn list_followed_artists(
        &mut self,
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::FollowedArtistPage> {
        let _ = (provider_id, cursor, limit);
        Err(not_supported("list_followed_artists is not supported"))
    }

    fn follow_artists(&mut self, provider_id: String, artist_ids: Vec<String>) -> Result<bool> {
        let _ = (provider_id, artist_ids);
        Err(not_supported("follow_artists is not supported"))
    }

    fn unfollow_artists(&mut self, provider_id: String, artist_ids: Vec<String>) -> Result<bool> {
        let _ = (provider_id, artist_ids);
        Err(not_supported("unfollow_artists is not supported"))
    }

    fn list_followed_playlists(
        &mut self,
        provider_id: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::FollowedPlaylistPage> {
        let _ = (provider_id, cursor, limit);
        Err(not_supported("list_followed_playlists is not supported"))
    }

    fn follow_playlists(&mut self, provider_id: String, playlist_ids: Vec<String>) -> Result<bool> {
        let _ = (provider_id, playlist_ids);
        Err(not_supported("follow_playlists is not supported"))
    }

    fn unfollow_playlists(
        &mut self,
        provider_id: String,
        playlist_ids: Vec<String>,
    ) -> Result<bool> {
        let _ = (provider_id, playlist_ids);
        Err(not_supported("unfollow_playlists is not supported"))
    }
}

static mut EXTENSION: Option<Box<dyn AudioProviderExtension>> = None;

#[doc(hidden)]
pub fn register_extension(build_extension: fn() -> Box<dyn AudioProviderExtension>) {
    unsafe { EXTENSION = Some((build_extension)()) }
}

#[cfg(target_arch = "wasm32")]
fn extension_mut() -> Option<&'static mut dyn AudioProviderExtension> {
    #[expect(static_mut_refs)]
    unsafe {
        EXTENSION.as_deref_mut()
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm32;
