use super::super::__bindings::crafix::music_provider::common as wit;
use super::super::types::common as api;

impl From<api::ContentTarget> for wit::ContentTarget {
    fn from(value: api::ContentTarget) -> Self {
        match value {
            api::ContentTarget::Track => Self::Track,
            api::ContentTarget::Audiobook => Self::Audiobook,
            api::ContentTarget::Podcast => Self::Podcast,
            api::ContentTarget::PodcastEpisode => Self::PodcastEpisode,
            api::ContentTarget::Radio => Self::Radio,
            api::ContentTarget::Album => Self::Album,
            api::ContentTarget::Artist => Self::Artist,
            api::ContentTarget::Playlist => Self::Playlist,
            api::ContentTarget::PlatformItem => Self::PlatformItem,
            api::ContentTarget::Folder => Self::Folder,
            api::ContentTarget::SoundEffect => Self::SoundEffect,
        }
    }
}

impl From<wit::ContentTarget> for api::ContentTarget {
    fn from(value: wit::ContentTarget) -> Self {
        match value {
            wit::ContentTarget::Track => Self::Track,
            wit::ContentTarget::Audiobook => Self::Audiobook,
            wit::ContentTarget::Podcast => Self::Podcast,
            wit::ContentTarget::PodcastEpisode => Self::PodcastEpisode,
            wit::ContentTarget::Radio => Self::Radio,
            wit::ContentTarget::Album => Self::Album,
            wit::ContentTarget::Artist => Self::Artist,
            wit::ContentTarget::Playlist => Self::Playlist,
            wit::ContentTarget::PlatformItem => Self::PlatformItem,
            wit::ContentTarget::Folder => Self::Folder,
            wit::ContentTarget::SoundEffect => Self::SoundEffect,
        }
    }
}

impl From<api::ErrorCode> for wit::ErrorCode {
    fn from(value: api::ErrorCode) -> Self {
        match value {
            api::ErrorCode::Unauthenticated => Self::Unauthenticated,
            api::ErrorCode::Forbidden => Self::Forbidden,
            api::ErrorCode::NotFound => Self::NotFound,
            api::ErrorCode::Timeout => Self::Timeout,
            api::ErrorCode::Cancelled => Self::Cancelled,
            api::ErrorCode::RateLimited => Self::RateLimited,
            api::ErrorCode::Unavailable => Self::Unavailable,
            api::ErrorCode::Conflict => Self::Conflict,
            api::ErrorCode::InvalidData => Self::InvalidData,
            api::ErrorCode::NotSupported => Self::NotSupported,
            api::ErrorCode::ResourceExhausted => Self::ResourceExhausted,
            api::ErrorCode::Internal => Self::Internal,
        }
    }
}

impl From<wit::ErrorCode> for api::ErrorCode {
    fn from(value: wit::ErrorCode) -> Self {
        match value {
            wit::ErrorCode::Unauthenticated => Self::Unauthenticated,
            wit::ErrorCode::Forbidden => Self::Forbidden,
            wit::ErrorCode::NotFound => Self::NotFound,
            wit::ErrorCode::Timeout => Self::Timeout,
            wit::ErrorCode::Cancelled => Self::Cancelled,
            wit::ErrorCode::RateLimited => Self::RateLimited,
            wit::ErrorCode::Unavailable => Self::Unavailable,
            wit::ErrorCode::Conflict => Self::Conflict,
            wit::ErrorCode::InvalidData => Self::InvalidData,
            wit::ErrorCode::NotSupported => Self::NotSupported,
            wit::ErrorCode::ResourceExhausted => Self::ResourceExhausted,
            wit::ErrorCode::Internal => Self::Internal,
        }
    }
}

impl From<api::ProviderError> for wit::ProviderError {
    fn from(value: api::ProviderError) -> Self {
        Self {
            code: value.code.into(),
            message: value.message,
            retryable: value.retryable,
            retry_after_ms: value.retry_after_ms,
        }
    }
}

impl From<wit::ProviderError> for api::ProviderError {
    fn from(value: wit::ProviderError) -> Self {
        Self {
            code: value.code.into(),
            message: value.message,
            retryable: value.retryable,
            retry_after_ms: value.retry_after_ms,
        }
    }
}

impl From<api::RequestContext> for wit::RequestContext {
    fn from(value: api::RequestContext) -> Self {
        Self {
            request_id: value.request_id,
            deadline_ms: value.deadline_ms,
            locale: value.locale,
            actor_user_id: value.actor_user_id,
            external_base_url: value.external_base_url,
        }
    }
}

impl From<wit::RequestContext> for api::RequestContext {
    fn from(value: wit::RequestContext) -> Self {
        Self {
            request_id: value.request_id,
            deadline_ms: value.deadline_ms,
            locale: value.locale,
            actor_user_id: value.actor_user_id,
            external_base_url: value.external_base_url,
        }
    }
}

impl From<api::ItemRef> for wit::ItemRef {
    fn from(value: api::ItemRef) -> Self {
        Self {
            target: value.target.into(),
            item_id: value.item_id,
        }
    }
}

impl From<wit::ItemRef> for api::ItemRef {
    fn from(value: wit::ItemRef) -> Self {
        Self {
            target: value.target.into(),
            item_id: value.item_id,
        }
    }
}

impl From<api::PageRequest> for wit::PageRequest {
    fn from(value: api::PageRequest) -> Self {
        Self {
            limit: value.limit,
            cursor: value.cursor,
        }
    }
}

impl From<wit::PageRequest> for api::PageRequest {
    fn from(value: wit::PageRequest) -> Self {
        Self {
            limit: value.limit,
            cursor: value.cursor,
        }
    }
}

impl From<api::KeyValue> for wit::KeyValue {
    fn from(value: api::KeyValue) -> Self {
        Self {
            key: value.key,
            value: value.value,
        }
    }
}

impl From<wit::KeyValue> for api::KeyValue {
    fn from(value: wit::KeyValue) -> Self {
        Self {
            key: value.key,
            value: value.value,
        }
    }
}
