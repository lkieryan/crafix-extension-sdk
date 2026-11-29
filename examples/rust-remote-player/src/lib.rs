use extension_sdk::entrypoints::remote_player::{RemotePlayerExtension, Result};
use extension_sdk::{catalog, music, remote_playback};

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
struct ExampleRemotePlayer {
    active_device_id: String,
    is_playing: bool,
    current_track_id: Option<String>,
    progress_ms: Option<u32>,
    shuffle: Option<bool>,
    repeat: Option<remote_playback::RepeatMode>,
    volume_percent: Option<u8>,
}

fn track(id: &str, title: String) -> music::Track {
    music::Track {
        id: id.to_string(),
        title,
        artist: "Crafix".to_string(),
        album: Some("Example Remote Player".to_string()),
        duration_ms: Some(123_000),
        artwork_url: None,
    }
}

impl ExampleRemotePlayer {
    fn active_device(&self) -> remote_playback::RemoteDevice {
        remote_playback::RemoteDevice {
            id: self.active_device_id.clone(),
            name: "Example Device".to_string(),
            kind: "computer".to_string(),
            is_active: true,
            volume_percent: self.volume_percent,
            is_restricted: Some(false),
        }
    }
}

impl RemotePlayerExtension for ExampleRemotePlayer {
    fn new() -> Self {
        Self {
            active_device_id: "device-1".to_string(),
            is_playing: false,
            current_track_id: None,
            progress_ms: None,
            shuffle: None,
            repeat: None,
            volume_percent: Some(50),
        }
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
            authenticated: true,
            user: Some(catalog::User {
                id: Some("example-user".to_string()),
                display_name: "Example User".to_string(),
                avatar_url: None,
            }),
            expires_at_unix_ms: None,
        })
    }

    fn search_tracks(
        &mut self,
        provider_id: String,
        query: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::TrackPage> {
        let _ = (provider_id, cursor);

        let mut items = vec![
            track("track-1", format!("Example Remote: {query}")),
            track("track-2", "Example Remote: second result".to_string()),
        ];

        let max = limit as usize;
        if items.len() > max {
            items.truncate(max);
        }

        Ok(catalog::TrackPage {
            items,
            next_cursor: None,
        })
    }

    fn list_devices(&mut self, provider_id: String) -> Result<Vec<remote_playback::RemoteDevice>> {
        let _ = provider_id;
        Ok(vec![self.active_device()])
    }

    fn get_playback_state(
        &mut self,
        provider_id: String,
    ) -> Result<remote_playback::RemotePlaybackState> {
        let _ = provider_id;
        Ok(remote_playback::RemotePlaybackState {
            is_playing: self.is_playing,
            progress_ms: self.progress_ms,
            device: Some(self.active_device()),
            track: self
                .current_track_id
                .clone()
                .map(|id| track(&id, format!("Example Remote: {id}"))),
            shuffle: self.shuffle,
            repeat: self.repeat,
            as_of_unix_ms: None,
        })
    }

    fn transfer_playback(
        &mut self,
        provider_id: String,
        device_id: String,
        play: Option<bool>,
    ) -> Result<bool> {
        let _ = provider_id;
        self.active_device_id = device_id;
        if let Some(play) = play {
            self.is_playing = play;
        }
        Ok(true)
    }

    fn play_tracks(
        &mut self,
        provider_id: String,
        track_ids: Vec<String>,
        position_ms: Option<u32>,
    ) -> Result<bool> {
        let _ = provider_id;
        self.current_track_id = track_ids.into_iter().next();
        self.is_playing = true;
        self.progress_ms = position_ms;
        Ok(true)
    }

    fn pause(&mut self, provider_id: String) -> Result<bool> {
        let _ = provider_id;
        self.is_playing = false;
        Ok(true)
    }

    fn resume(&mut self, provider_id: String) -> Result<bool> {
        let _ = provider_id;
        self.is_playing = true;
        Ok(true)
    }

    fn next(&mut self, provider_id: String) -> Result<bool> {
        let _ = provider_id;
        Ok(true)
    }

    fn previous(&mut self, provider_id: String) -> Result<bool> {
        let _ = provider_id;
        Ok(true)
    }

    fn seek(&mut self, provider_id: String, position_ms: u32) -> Result<bool> {
        let _ = provider_id;
        self.progress_ms = Some(position_ms);
        Ok(true)
    }

    fn set_volume(&mut self, provider_id: String, volume_percent: u8) -> Result<bool> {
        let _ = provider_id;
        self.volume_percent = Some(volume_percent);
        Ok(true)
    }

    fn set_shuffle(&mut self, provider_id: String, enabled: bool) -> Result<bool> {
        let _ = provider_id;
        self.shuffle = Some(enabled);
        Ok(true)
    }

    fn set_repeat_mode(
        &mut self,
        provider_id: String,
        mode: remote_playback::RepeatMode,
    ) -> Result<bool> {
        let _ = provider_id;
        self.repeat = Some(mode);
        Ok(true)
    }
}

extension_sdk::register_remote_player_extension!(ExampleRemotePlayer);
