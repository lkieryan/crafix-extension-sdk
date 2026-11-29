//! Typed music provider authoring contracts. Resources belong to their creating component instance.

pub use extension_core::music_provider as types;
pub use types::*;

mod convert;
pub mod host;
mod provider;
mod resources;
mod runtime;
#[path = "setup.rs"]
mod setup_session;

pub use host::{GrantedFile, HttpBody};
pub use provider::MusicProvider;
pub use resources::{EncodedStream, RandomAccessReader};
pub use runtime::Runtime;
pub use setup_session::SetupSession;

pub type MediaSource =
    types::MediaSource<GrantedFile, Box<dyn EncodedStream>, Box<dyn RandomAccessReader>>;
pub type RandomAccessSource = types::RandomAccessSource<Box<dyn RandomAccessReader>>;
pub type StreamPart =
    types::StreamPart<GrantedFile, Box<dyn EncodedStream>, Box<dyn RandomAccessReader>>;
pub type MultipartStream =
    types::MultipartStream<GrantedFile, Box<dyn EncodedStream>, Box<dyn RandomAccessReader>>;
pub type PlaybackSource =
    types::PlaybackSource<GrantedFile, Box<dyn EncodedStream>, Box<dyn RandomAccessReader>>;
pub type ResolvedStream =
    types::ResolvedStream<GrantedFile, Box<dyn EncodedStream>, Box<dyn RandomAccessReader>>;
pub type MetadataWriteTarget = types::MetadataWriteTarget<GrantedFile>;
pub type TrackMetadataCapabilities = types::TrackMetadataCapabilities<GrantedFile>;
pub type HttpStreamingResponse = types::HttpStreamingResponse<HttpBody>;

pub fn not_supported(operation: &str) -> ProviderError {
    ProviderError {
        code: ErrorCode::NotSupported,
        message: format!("{operation} is not supported"),
        retryable: false,
        retry_after_ms: None,
    }
}

#[doc(hidden)]
pub mod __bindings {
    wit_bindgen::generate!({
        path: "wit/v0.3.0",
        world: "music-provider",
        generate_all,
        pub_export_macro: true,
    });
}

#[doc(hidden)]
pub mod __adapter;
