use super::super::{self as api, types};
use api::__bindings::{
    crafix::music_provider::mutations, exports::crafix::music_provider::playback as wit,
};
use api::resources::{ReaderResource, StreamResource};

impl From<api::MediaSource> for wit::MediaSource {
    fn from(value: api::MediaSource) -> Self {
        match value {
            types::MediaSource::File(file) => Self::File(file.into_inner()),
            types::MediaSource::AuthenticatedUrl(source) => Self::AuthenticatedUrl(source.into()),
            types::MediaSource::HlsHttp(source) => Self::HlsHttp(source.into()),
            types::MediaSource::EncryptedHttp(source) => Self::EncryptedHttp(source.into()),
            types::MediaSource::EncodedStream(stream) => {
                Self::EncodedStream(wit::EncodedStream::new(StreamResource::new(stream)))
            }
            types::MediaSource::RandomAccess(source) => Self::RandomAccess(source.into()),
        }
    }
}
impl From<api::RandomAccessSource> for wit::RandomAccessSource {
    fn from(value: api::RandomAccessSource) -> Self {
        Self {
            reader: wit::RandomAccessReader::new(ReaderResource::new(value.reader)),
            expires_at_ms: value.expires_at_ms,
        }
    }
}
impl From<api::StreamPart> for wit::StreamPart {
    fn from(value: api::StreamPart) -> Self {
        Self {
            part_index: value.part_index,
            item_id: value.item_id,
            global_start_ms: value.global_start_ms,
            duration_ms: value.duration_ms,
            source: value.source.into(),
            metadata: value.metadata.into(),
        }
    }
}
impl From<api::MultipartStream> for wit::MultipartStream {
    fn from(value: api::MultipartStream) -> Self {
        Self {
            layout_revision: value.layout_revision,
            parts: value.parts.into_iter().map(Into::into).collect(),
        }
    }
}
impl From<api::PlaybackSource> for wit::PlaybackSource {
    fn from(value: api::PlaybackSource) -> Self {
        match value {
            types::PlaybackSource::Single(source) => Self::Single(source.into()),
            types::PlaybackSource::Multipart(source) => Self::Multipart(source.into()),
        }
    }
}
impl From<api::ResolvedStream> for wit::ResolvedStream {
    fn from(value: api::ResolvedStream) -> Self {
        Self {
            source: value.source.into(),
            metadata: value.metadata.into(),
        }
    }
}
impl From<api::MetadataWriteTarget> for mutations::MetadataWriteTarget {
    fn from(value: api::MetadataWriteTarget) -> Self {
        match value {
            types::MetadataWriteTarget::Api => Self::Api,
            types::MetadataWriteTarget::GrantedFile(file) => Self::GrantedFile(file.into_inner()),
        }
    }
}
impl From<api::TrackMetadataCapabilities> for mutations::TrackMetadataCapabilities {
    fn from(value: api::TrackMetadataCapabilities) -> Self {
        Self {
            fields: value.fields,
            target: value.target.into(),
        }
    }
}
