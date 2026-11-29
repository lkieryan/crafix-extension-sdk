use serde::{Deserialize, Serialize};

use super::common::ItemRef;
use super::host::HttpHeader;
use super::media::AudioHints;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamKind {
    OnDemand,
    Preview,
    Live,
    AudioSource,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolveRequest {
    pub item: ItemRef,
    pub seek_position_ms: Option<u64>,
    pub quality: Option<String>,
    pub bypass_cache: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoundEffectResolveRequest {
    pub item_id: String,
    pub bypass_cache: bool,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSource {
    pub url: String,
    pub headers: Vec<HttpHeader>,
    pub expires_at_ms: Option<i64>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedHttpSource {
    pub url: String,
    pub headers: Vec<HttpHeader>,
    pub decryption_key: String,
    pub expires_at_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamMetadata {
    pub audio: AudioHints,
    pub stream_kind: StreamKind,
    pub content_length: Option<u64>,
    pub seekable: bool,
    pub cache_key: Option<String>,
    pub media_start_ms: Option<u64>,
    pub media_end_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtworkBytes {
    pub mime_type: String,
    pub data: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtworkSource {
    PublicUrl(String),
    AuthenticatedUrl(HttpSource),
    Bytes(ArtworkBytes),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackStateEvent {
    Started,
    Progress,
    Paused,
    Stopped,
    Completed,
    Reset,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaybackProgressReport {
    pub item: ItemRef,
    pub event: PlaybackStateEvent,
    pub occurred_at_ms: i64,
    pub position_ms: Option<u64>,
    pub listened_ms: Option<u64>,
    pub duration_ms: Option<u64>,
    pub playback_speed_milli: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumePosition {
    pub position_ms: u64,
    pub duration_ms: Option<u64>,
    pub fully_played: bool,
    pub observed_at_ms: Option<i64>,
    pub playback_speed_milli: Option<u16>,
}

pub struct RandomAccessSource<R> {
    pub reader: R,
    pub expires_at_ms: Option<i64>,
}

pub enum MediaSource<F, S, R> {
    File(F),
    AuthenticatedUrl(HttpSource),
    HlsHttp(HttpSource),
    EncryptedHttp(EncryptedHttpSource),
    EncodedStream(S),
    RandomAccess(RandomAccessSource<R>),
}

pub struct StreamPart<F, S, R> {
    pub part_index: u32,
    pub item_id: String,
    pub global_start_ms: u64,
    pub duration_ms: u64,
    pub source: MediaSource<F, S, R>,
    pub metadata: StreamMetadata,
}

pub struct MultipartStream<F, S, R> {
    pub layout_revision: String,
    pub parts: Vec<StreamPart<F, S, R>>,
}

pub enum PlaybackSource<F, S, R> {
    Single(MediaSource<F, S, R>),
    Multipart(MultipartStream<F, S, R>),
}

/// 资源必须与创建它的组件 Store 一同存活，不能只传裸资源编号。
pub struct ResolvedStream<F, S, R> {
    pub source: PlaybackSource<F, S, R>,
    pub metadata: StreamMetadata,
}
