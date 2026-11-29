use super::super::__bindings::exports::crafix::music_provider::playback as wit;
use super::super::types::playback as api;

impl From<api::StreamKind> for wit::StreamKind {
    fn from(value: api::StreamKind) -> Self {
        match value {
            api::StreamKind::OnDemand => Self::OnDemand,
            api::StreamKind::Preview => Self::Preview,
            api::StreamKind::Live => Self::Live,
            api::StreamKind::AudioSource => Self::AudioSource,
        }
    }
}

impl From<wit::StreamKind> for api::StreamKind {
    fn from(value: wit::StreamKind) -> Self {
        match value {
            wit::StreamKind::OnDemand => Self::OnDemand,
            wit::StreamKind::Preview => Self::Preview,
            wit::StreamKind::Live => Self::Live,
            wit::StreamKind::AudioSource => Self::AudioSource,
        }
    }
}

impl From<api::ResolveRequest> for wit::ResolveRequest {
    fn from(value: api::ResolveRequest) -> Self {
        Self {
            item: value.item.into(),
            seek_position_ms: value.seek_position_ms,
            quality: value.quality,
            bypass_cache: value.bypass_cache,
        }
    }
}

impl From<wit::ResolveRequest> for api::ResolveRequest {
    fn from(value: wit::ResolveRequest) -> Self {
        Self {
            item: value.item.into(),
            seek_position_ms: value.seek_position_ms,
            quality: value.quality,
            bypass_cache: value.bypass_cache,
        }
    }
}

impl From<api::SoundEffectResolveRequest> for wit::SoundEffectResolveRequest {
    fn from(value: api::SoundEffectResolveRequest) -> Self {
        Self {
            item_id: value.item_id,
            bypass_cache: value.bypass_cache,
        }
    }
}

impl From<wit::SoundEffectResolveRequest> for api::SoundEffectResolveRequest {
    fn from(value: wit::SoundEffectResolveRequest) -> Self {
        Self {
            item_id: value.item_id,
            bypass_cache: value.bypass_cache,
        }
    }
}

impl From<api::HttpSource> for wit::HttpSource {
    fn from(value: api::HttpSource) -> Self {
        Self {
            url: value.url,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<wit::HttpSource> for api::HttpSource {
    fn from(value: wit::HttpSource) -> Self {
        Self {
            url: value.url,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<api::EncryptedHttpSource> for wit::EncryptedHttpSource {
    fn from(value: api::EncryptedHttpSource) -> Self {
        Self {
            url: value.url,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
            decryption_key: value.decryption_key,
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<wit::EncryptedHttpSource> for api::EncryptedHttpSource {
    fn from(value: wit::EncryptedHttpSource) -> Self {
        Self {
            url: value.url,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
            decryption_key: value.decryption_key,
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<api::StreamMetadata> for wit::StreamMetadata {
    fn from(value: api::StreamMetadata) -> Self {
        Self {
            audio: value.audio.into(),
            stream_kind: value.stream_kind.into(),
            content_length: value.content_length,
            seekable: value.seekable,
            cache_key: value.cache_key,
            media_start_ms: value.media_start_ms,
            media_end_ms: value.media_end_ms,
        }
    }
}

impl From<wit::StreamMetadata> for api::StreamMetadata {
    fn from(value: wit::StreamMetadata) -> Self {
        Self {
            audio: value.audio.into(),
            stream_kind: value.stream_kind.into(),
            content_length: value.content_length,
            seekable: value.seekable,
            cache_key: value.cache_key,
            media_start_ms: value.media_start_ms,
            media_end_ms: value.media_end_ms,
        }
    }
}

impl From<api::ArtworkBytes> for wit::ArtworkBytes {
    fn from(value: api::ArtworkBytes) -> Self {
        Self {
            mime_type: value.mime_type,
            data: value.data,
        }
    }
}

impl From<wit::ArtworkBytes> for api::ArtworkBytes {
    fn from(value: wit::ArtworkBytes) -> Self {
        Self {
            mime_type: value.mime_type,
            data: value.data,
        }
    }
}

impl From<api::ArtworkSource> for wit::ArtworkSource {
    fn from(value: api::ArtworkSource) -> Self {
        match value {
            api::ArtworkSource::PublicUrl(value) => Self::PublicUrl(value),
            api::ArtworkSource::AuthenticatedUrl(value) => Self::AuthenticatedUrl(value.into()),
            api::ArtworkSource::Bytes(value) => Self::Bytes(value.into()),
        }
    }
}

impl From<wit::ArtworkSource> for api::ArtworkSource {
    fn from(value: wit::ArtworkSource) -> Self {
        match value {
            wit::ArtworkSource::PublicUrl(value) => Self::PublicUrl(value),
            wit::ArtworkSource::AuthenticatedUrl(value) => Self::AuthenticatedUrl(value.into()),
            wit::ArtworkSource::Bytes(value) => Self::Bytes(value.into()),
        }
    }
}

impl From<api::PlaybackStateEvent> for wit::PlaybackStateEvent {
    fn from(value: api::PlaybackStateEvent) -> Self {
        match value {
            api::PlaybackStateEvent::Started => Self::Started,
            api::PlaybackStateEvent::Progress => Self::Progress,
            api::PlaybackStateEvent::Paused => Self::Paused,
            api::PlaybackStateEvent::Stopped => Self::Stopped,
            api::PlaybackStateEvent::Completed => Self::Completed,
            api::PlaybackStateEvent::Reset => Self::Reset,
        }
    }
}

impl From<wit::PlaybackStateEvent> for api::PlaybackStateEvent {
    fn from(value: wit::PlaybackStateEvent) -> Self {
        match value {
            wit::PlaybackStateEvent::Started => Self::Started,
            wit::PlaybackStateEvent::Progress => Self::Progress,
            wit::PlaybackStateEvent::Paused => Self::Paused,
            wit::PlaybackStateEvent::Stopped => Self::Stopped,
            wit::PlaybackStateEvent::Completed => Self::Completed,
            wit::PlaybackStateEvent::Reset => Self::Reset,
        }
    }
}

impl From<api::PlaybackProgressReport> for wit::PlaybackProgressReport {
    fn from(value: api::PlaybackProgressReport) -> Self {
        Self {
            item: value.item.into(),
            event: value.event.into(),
            occurred_at_ms: value.occurred_at_ms,
            position_ms: value.position_ms,
            listened_ms: value.listened_ms,
            duration_ms: value.duration_ms,
            playback_speed_milli: value.playback_speed_milli,
        }
    }
}

impl From<wit::PlaybackProgressReport> for api::PlaybackProgressReport {
    fn from(value: wit::PlaybackProgressReport) -> Self {
        Self {
            item: value.item.into(),
            event: value.event.into(),
            occurred_at_ms: value.occurred_at_ms,
            position_ms: value.position_ms,
            listened_ms: value.listened_ms,
            duration_ms: value.duration_ms,
            playback_speed_milli: value.playback_speed_milli,
        }
    }
}

impl From<api::ResumePosition> for wit::ResumePosition {
    fn from(value: api::ResumePosition) -> Self {
        Self {
            position_ms: value.position_ms,
            duration_ms: value.duration_ms,
            fully_played: value.fully_played,
            observed_at_ms: value.observed_at_ms,
            playback_speed_milli: value.playback_speed_milli,
        }
    }
}

impl From<wit::ResumePosition> for api::ResumePosition {
    fn from(value: wit::ResumePosition) -> Self {
        Self {
            position_ms: value.position_ms,
            duration_ms: value.duration_ms,
            fully_played: value.fully_played,
            observed_at_ms: value.observed_at_ms,
            playback_speed_milli: value.playback_speed_milli,
        }
    }
}
