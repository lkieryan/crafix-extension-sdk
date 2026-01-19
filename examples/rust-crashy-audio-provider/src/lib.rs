use extension_sdk::entrypoints::audio_provider::{AudioProviderExtension, Result};
use extension_sdk::{catalog, music};

struct CrashyAudioProvider;

impl AudioProviderExtension for CrashyAudioProvider {
    fn new() -> Self {
        Self
    }

    fn init(&mut self) -> Result<()> {
        Err(catalog::ProviderError {
            code: catalog::ErrorCode::Other,
            message: "intentional crash during init".into(),
            retry_after_ms: None,
        })
    }

    fn search_tracks(
        &mut self,
        _provider_id: String,
        _query: String,
        _cursor: Option<String>,
        _limit: u32,
    ) -> Result<catalog::TrackPage> {
        Ok(catalog::TrackPage {
            items: Vec::new(),
            next_cursor: None,
        })
    }

    fn resolve_track_stream(
        &mut self,
        _provider_id: String,
        _track_id: String,
    ) -> Result<music::StreamRequest> {
        Ok(music::StreamRequest {
            url: "https://example.invalid/never.mp3".to_string(),
            headers: Vec::new(),
            mime_type: Some("audio/mpeg".to_string()),
        })
    }
}

extension_sdk::register_audio_provider_extension!(CrashyAudioProvider);

