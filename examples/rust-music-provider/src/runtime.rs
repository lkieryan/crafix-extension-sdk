use super::*;

pub struct Instance {
    snapshot: InstanceSnapshot,
    config: Config,
    loaded: bool,
}
impl Instance {
    pub fn new(snapshot: InstanceSnapshot, config: Config) -> Self {
        Self {
            snapshot,
            config,
            loaded: false,
        }
    }
    fn ready(&self) -> ProviderResult<()> {
        if !self.loaded {
            return Err(error(
                ErrorCode::Unavailable,
                "fixture runtime is not loaded",
            ));
        }
        Ok(())
    }
    fn identity(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}",
            self.config.label,
            self.snapshot.config.instance_id,
            self.snapshot
                .config
                .account
                .as_ref()
                .and_then(|account| account.account_subject.as_deref())
                .unwrap_or("anonymous"),
            self.snapshot
                .credential
                .as_ref()
                .map(|credential| credential.generation)
                .unwrap_or(0),
            self.snapshot.configuration_revision
        )
    }
    fn track(&self, item_id: String, name: String) -> Track {
        Track {
            item_id,
            name,
            artists: vec![ArtistRef {
                item_id: "fixture-artist".into(),
                name: "Fixture Artist".into(),
            }],
            album: None,
            duration_ms: Some(120_000),
            release_date: Some("2026-11-25".into()),
            year: Some(2026),
            genres: vec!["fixture".into()],
            track_number: Some(1),
            disc_number: Some(1),
            artwork: None,
            lyrics: Some(Lyrics {
                primary: Some("test lyrics".into()),
                ..Lyrics::default()
            }),
            external_ids: vec![ExternalId {
                kind: "fixture".into(),
                value: self.snapshot.config.instance_id.clone(),
            }],
            availability: Availability::Available,
            audio: Some(AudioHints {
                content_type: Some("audio/flac".into()),
                lossless: true,
                ..AudioHints::default()
            }),
        }
    }
    fn configured_url(&self) -> ProviderResult<String> {
        self.config
            .http_url
            .clone()
            .ok_or_else(|| error(ErrorCode::InvalidData, "fixture HTTP URL is not configured"))
    }
    fn health_value(&self) -> RuntimeHealth {
        RuntimeHealth {
            state: if self.loaded {
                RuntimeState::Ready
            } else {
                RuntimeState::Offline
            },
            message: Some(self.identity()),
            error: None,
            status_code: None,
            status_details: vec![],
        }
    }
}
impl Runtime for Instance {
    fn close(&mut self) {
        if self.loaded {
            self.loaded = false;
            lifecycle("runtime.drop-unload", &self.snapshot.config.instance_id);
        }
    }
    fn descriptor(&mut self) -> ProviderResult<RuntimeDescriptor> {
        Ok(RuntimeDescriptor {
            capability_evidence: evidence(),
            sync_policy: LibrarySyncPolicy {
                targets: vec![ContentTarget::Track],
                playlist_track_sync_ids: vec![],
                initial_delay_ms: 0,
                interval_ms: 60_000,
            },
            health: self.health_value(),
        })
    }
    fn load(&mut self, _context: &RequestContext) -> ProviderResult<()> {
        if self.config.fail_load {
            return Err(error(
                ErrorCode::Unavailable,
                "configured fixture load failure",
            ));
        }
        if !self.loaded {
            self.loaded = true;
            lifecycle("runtime.load", &self.snapshot.config.instance_id);
        }
        Ok(())
    }
    fn unload(&mut self, _context: &RequestContext) -> ProviderResult<()> {
        if self.loaded {
            self.loaded = false;
            lifecycle("runtime.unload", &self.snapshot.config.instance_id);
        }
        Ok(())
    }
    fn purge(&mut self, _context: &RequestContext) -> ProviderResult<()> {
        host::storage_delete(StorageDelete {
            key: "fixture.value".into(),
            condition: WriteCondition::Any,
        })?;
        host::cache_delete("fixture.value")?;
        Ok(())
    }
    fn health(&mut self, _context: &RequestContext) -> ProviderResult<RuntimeHealth> {
        Ok(self.health_value())
    }
    fn search(
        &mut self,
        context: &RequestContext,
        request: SearchRequest,
    ) -> ProviderResult<SearchPage> {
        self.ready()?;
        let query = request.query.as_str();
        if query == "trap" {
            panic!("controlled fixture trap");
        }
        if query == "spin" {
            loop {
                std::hint::black_box(1u64);
            }
        }
        if query == "cancel" {
            host::check_cancelled()?;
        }
        if query == "http" {
            return host::http_json::<SearchPage>(HttpRequest {
                method: HttpMethod::Get,
                url: self.configured_url()?,
                headers: vec![],
                body: vec![],
                timeout_ms: 30_000,
                max_response_bytes: 1_048_576,
            })
            .map(|response| response.body);
        }
        let mut value = query.to_owned();
        if let Some(bytes) = query.strip_prefix("storage-put:") {
            host::storage_put(StorageWrite {
                key: "fixture.value".into(),
                bytes: bytes.as_bytes().to_vec(),
                condition: WriteCondition::Any,
                expires_at_ms: None,
            })?;
        }
        if query == "storage-get" {
            value = String::from_utf8(
                host::storage_get("fixture.value")?
                    .map(|stored| stored.bytes)
                    .unwrap_or_default(),
            )
            .map_err(|_| error(ErrorCode::InvalidData, "fixture stored bytes are not UTF-8"))?;
        }
        if let Some(bytes) = query.strip_prefix("cache-put:") {
            host::cache_put(CacheWrite {
                key: "fixture.value".into(),
                bytes: bytes.as_bytes().to_vec(),
                expires_at_ms: host::now_ms()? + 60_000,
            })?;
        }
        if query == "cache-get" {
            value = String::from_utf8(host::cache_get("fixture.value")?.unwrap_or_default())
                .map_err(|_| error(ErrorCode::InvalidData, "fixture cache bytes are not UTF-8"))?;
        }
        let tracks = if request.page.limit == 0
            || request.page.cursor.is_some()
            || !request.targets.contains(&ContentTarget::Track)
        {
            vec![]
        } else {
            vec![self.track(
                "fixture-track".into(),
                format!("{}|{}|{}", self.identity(), context.request_id, value),
            )]
        };
        Ok(SearchPage {
            tracks,
            audiobooks: vec![],
            podcasts: vec![],
            podcast_episodes: vec![],
            radios: vec![],
            albums: vec![],
            artists: vec![],
            playlists: vec![],
            platform_items: vec![],
            next_cursor: None,
        })
    }
    fn platform_item_details(&mut self, _context: &RequestContext, item_id: String) -> ProviderResult<PlatformItem> {
        self.ready()?;
        let playback = match item_id.as_str() {
            "container" => None,
            "live" => Some(PlatformPlayback::Live {}),
            _ => Some(PlatformPlayback::OnDemand { duration_ms: Some(123_000) }),
        };
        Ok(PlatformItem { item_id, name: "Platform fixture".into(), subtitle: Some(self.identity()), artwork: None, availability: Availability::Available, playback })
    }
    fn track_lyrics(&mut self, _context: &RequestContext, item_id: String) -> ProviderResult<Option<Lyrics>> {
        self.ready()?;
        Ok(Some(Lyrics { primary: Some(format!("track:{item_id}")), translated: None, romanized: None, encrypted: false }))
    }
    fn platform_item_lyrics(&mut self, _context: &RequestContext, item_id: String) -> ProviderResult<Option<Lyrics>> {
        self.ready()?;
        Ok(Some(Lyrics { primary: Some(format!("platform:{item_id}")), translated: Some("translation".into()), romanized: Some("romanized".into()), encrypted: false }))
    }
    fn platform_item_relation(&mut self, context: &RequestContext, item_id: String, relation: RelationKind, page: PageRequest) -> ProviderResult<PlatformItemsPage> {
        self.ready()?;
        if relation != RelationKind::Similar { return Err(not_supported("fixture platform relation")); }
        let items = if page.limit > 0 && page.cursor.is_none() { vec![self.platform_item_details(context, format!("{item_id}:related"))?] } else { vec![] };
        Ok(PlatformItemsPage { items, next_cursor: None })
    }
    fn track_details(
        &mut self,
        _context: &RequestContext,
        item_id: String,
    ) -> ProviderResult<Track> {
        self.ready()?;
        if item_id == "missing" {
            return Err(error(ErrorCode::NotFound, "fixture track missing"));
        }
        Ok(self.track(item_id, self.identity()))
    }
    fn sync_library(
        &mut self,
        _context: &RequestContext,
        request: LibrarySyncRequest,
    ) -> ProviderResult<LibrarySyncPage> {
        self.ready()?;
        if request.target != ContentTarget::Track {
            return Err(not_supported("fixture sync target"));
        }
        let complete = request.cursor.as_deref() == Some("second");
        let item = ItemRef {
            target: ContentTarget::Track,
            item_id: "fixture-track".into(),
        };
        Ok(LibrarySyncPage {
            items: if complete {
                vec![]
            } else {
                vec![BrowseItem::Track(
                    self.track(item.item_id.clone(), self.identity()),
                )]
            },
            deleted: vec![],
            seen: if complete {
                vec![LibrarySyncSeen {
                    item,
                    metadata_revision: Some("1".into()),
                }]
            } else {
                vec![]
            },
            covered_targets: vec![ContentTarget::Track],
            next_cursor: if complete {
                None
            } else {
                Some("second".into())
            },
            completed: complete,
            coverage_complete: complete,
        })
    }
    fn resolve_stream(
        &mut self,
        _context: &RequestContext,
        request: ResolveRequest,
    ) -> ProviderResult<ResolvedStream> {
        self.ready()?;
        streams::resolve(&self.snapshot.config.instance_id, &self.config, request)
    }
    fn resolve_offline_stream(
        &mut self,
        context: &RequestContext,
        request: ResolveRequest,
    ) -> ProviderResult<ResolvedStream> {
        self.resolve_stream(context, request)
    }
    fn mutate_playlist(
        &mut self,
        _context: &RequestContext,
        mutation: PlaylistMutation,
    ) -> Result<PlaylistMutationReceipt, MutationError> {
        self.ready().map_err(|error| MutationError {
            error,
            state: CommitState::NotApplied,
            applied_item_ids: vec![],
            revision: None,
        })?;
        let PlaylistMutation::AddItems(request) = mutation else {
            return Err(MutationError {
                error: not_supported("fixture playlist mutation"),
                state: CommitState::NotApplied,
                applied_item_ids: vec![],
                revision: None,
            });
        };
        let mut ids = vec![];
        for (index, item) in request.items.iter().enumerate() {
            if item == "fail" {
                return Err(MutationError {
                    error: error(ErrorCode::Unavailable, "configured fixture partial failure"),
                    state: if ids.is_empty() {
                        CommitState::NotApplied
                    } else {
                        CommitState::PartiallyApplied
                    },
                    applied_item_ids: ids,
                    revision: Some("partial-2".into()),
                });
            }
            ids.push(format!("{}:{index}:{item}", request.playlist_id));
        }
        Ok(PlaylistMutationReceipt {
            playlist: None,
            revision: Some("2".into()),
            affected_item_ids: ids,
        })
    }
    fn mutate_membership(
        &mut self,
        _context: &RequestContext,
        mutation: MembershipMutation,
    ) -> Result<MembershipReceipt, MembershipFailure> {
        self.ready().map_err(|error| MembershipFailure {
            error,
            state: CommitState::NotApplied,
            results: vec![],
        })?;
        let mut results = vec![];
        for (index, change) in mutation.changes.into_iter().enumerate() {
            if change.item.item_id == "top-failure" {
                return Err(MembershipFailure {
                    error: error(
                        ErrorCode::Unavailable,
                        "configured membership transport failure",
                    ),
                    state: if results.is_empty() {
                        CommitState::NotApplied
                    } else {
                        CommitState::PartiallyApplied
                    },
                    results,
                });
            }
            let outcome = if change.item.item_id == "fail" {
                MembershipOutcome::Failed(MutationError {
                    error: error(ErrorCode::Forbidden, "configured item failure"),
                    state: CommitState::NotApplied,
                    applied_item_ids: vec![],
                    revision: None,
                })
            } else {
                MembershipOutcome::Applied
            };
            results.push(MembershipResult {
                change_index: index as u32,
                item: change.item,
                outcome,
            });
        }
        Ok(MembershipReceipt { results })
    }
    fn track_metadata_capabilities(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
    ) -> ProviderResult<Option<TrackMetadataCapabilities>> {
        self.ready()?;
        Ok(Some(TrackMetadataCapabilities {
            fields: vec!["title".into(), "track_number".into(), "disc_number".into()],
            target: MetadataWriteTarget::Api,
        }))
    }
    fn update_track_metadata(
        &mut self,
        _context: &RequestContext,
        mutation: TrackMetadataMutation,
    ) -> Result<TrackMetadataReceipt, MutationError> {
        self.ready().map_err(|error| MutationError {
            error,
            state: CommitState::NotApplied,
            applied_item_ids: vec![],
            revision: None,
        })?;
        let mut fields = mutation.clear_fields;
        if mutation.patch.title.is_some() {
            fields.push("title".into());
        }
        if mutation.patch.track_number.is_some() {
            fields.push("track_number".into());
        }
        if mutation.patch.disc_number.is_some() {
            fields.push("disc_number".into());
        }
        Ok(TrackMetadataReceipt {
            state: CommitState::Committed,
            applied_fields: fields,
        })
    }
}
