use super::*;

pub struct Bytes {
    id: String,
    bytes: Vec<u8>,
    position: usize,
    closed: bool,
}
impl Bytes {
    pub fn new(id: String, bytes: Vec<u8>) -> Self {
        Self {
            id,
            bytes,
            position: 0,
            closed: false,
        }
    }
    fn open(&self, max_bytes: u32) -> ProviderResult<()> {
        if self.closed {
            return Err(error(ErrorCode::InvalidData, "fixture reader closed"));
        }
        if max_bytes == 0 {
            return Err(error(ErrorCode::InvalidData, "read size must be positive"));
        }
        Ok(())
    }
    fn finish(&mut self) -> ProviderResult<()> {
        if !self.closed {
            self.closed = true;
            lifecycle("media.close", &self.id);
        }
        Ok(())
    }
}
impl EncodedStream for Bytes {
    fn read(&mut self, max_bytes: u32) -> ProviderResult<Option<Vec<u8>>> {
        self.open(max_bytes)?;
        if self.position == self.bytes.len() {
            return Ok(None);
        }
        let end = self
            .position
            .saturating_add(max_bytes as usize)
            .min(self.bytes.len());
        let chunk = self.bytes[self.position..end].to_vec();
        self.position = end;
        Ok(Some(chunk))
    }
    fn close(&mut self) -> ProviderResult<()> {
        self.finish()
    }
}
impl RandomAccessReader for Bytes {
    fn content_length(&mut self) -> ProviderResult<u64> {
        self.open(1)?;
        Ok(self.bytes.len() as u64)
    }
    fn read_at(&mut self, offset: u64, max_bytes: u32) -> ProviderResult<Vec<u8>> {
        self.open(max_bytes)?;
        if offset >= self.bytes.len() as u64 {
            return Ok(vec![]);
        }
        let start = offset as usize;
        Ok(self.bytes[start
            ..start
                .saturating_add(max_bytes as usize)
                .min(self.bytes.len())]
            .to_vec())
    }
    fn close(&mut self) -> ProviderResult<()> {
        self.finish()
    }
}
fn metadata(length: u64, seekable: bool) -> StreamMetadata {
    StreamMetadata {
        audio: AudioHints {
            content_type: Some("application/octet-stream".into()),
            ..AudioHints::default()
        },
        stream_kind: StreamKind::OnDemand,
        content_length: Some(length),
        seekable,
        cache_key: None,
        media_start_ms: None,
        media_end_ms: None,
    }
}
pub fn resolve(
    id: &str,
    config: &Config,
    request: ResolveRequest,
) -> ProviderResult<ResolvedStream> {
    let bytes = format!("{}|{id}|fixture-media", config.label).into_bytes();
    let length = bytes.len() as u64;
    let http = || {
        config
            .http_url
            .clone()
            .map(|url| HttpSource {
                url,
                headers: vec![HttpHeader {
                    name: "x-fixture-account".into(),
                    value: id.into(),
                }],
                expires_at_ms: Some(4_000_000_000_000),
            })
            .ok_or_else(|| error(ErrorCode::InvalidData, "fixture HTTP URL is not configured"))
    };
    let source = match request.item.item_id.as_str() {
        "encoded" => MediaSource::EncodedStream(Box::new(Bytes::new(id.into(), bytes))),
        "reader" => MediaSource::RandomAccess(RandomAccessSource {
            reader: Box::new(Bytes::new(id.into(), bytes)),
            expires_at_ms: None,
        }),
        "file" => MediaSource::File(host::open_file(
            config.file_grant.as_deref().ok_or_else(|| {
                error(
                    ErrorCode::InvalidData,
                    "fixture file grant is not configured",
                )
            })?,
            FileAccess::Read,
        )?),
        "temp-file" => {
            let file = host::create_temp_file()?;
            file.write_all_at(0, &bytes)?;
            file.flush()?;
            MediaSource::File(file)
        }
        "http" => MediaSource::AuthenticatedUrl(http()?),
        "hls" => MediaSource::HlsHttp(http()?),
        "encrypted" => {
            let source = http()?;
            MediaSource::EncryptedHttp(EncryptedHttpSource {
                url: source.url,
                headers: source.headers,
                decryption_key: "fixture-test-key".into(),
                expires_at_ms: source.expires_at_ms,
            })
        }
        "http-stream" => {
            let source = http()?;
            let response = host::http_open(HttpStreamRequest {
                method: HttpMethod::Get,
                url: source.url,
                headers: source.headers,
                body: vec![],
                connect_timeout_ms: 30_000,
                read_timeout_ms: 30_000,
                max_response_bytes: None,
            })?;
            MediaSource::EncodedStream(Box::new(response.body))
        }
        "multipart" => {
            let parts = (0..2)
                .map(|index| StreamPart {
                    part_index: index,
                    item_id: format!("part-{index}"),
                    global_start_ms: index as u64 * 1_000,
                    duration_ms: 1_000,
                    source: MediaSource::RandomAccess(RandomAccessSource {
                        reader: Box::new(Bytes::new(format!("{id}:{index}"), bytes.clone())),
                        expires_at_ms: None,
                    }),
                    metadata: metadata(length, true),
                })
                .collect();
            return Ok(ResolvedStream {
                source: PlaybackSource::Multipart(MultipartStream {
                    layout_revision: "fixture-layout-1".into(),
                    parts,
                }),
                metadata: metadata(length * 2, true),
            });
        }
        _ => return Err(error(ErrorCode::NotFound, "unknown fixture media source")),
    };
    Ok(ResolvedStream {
        source: PlaybackSource::Single(source),
        metadata: metadata(length, request.item.item_id == "reader"),
    })
}
