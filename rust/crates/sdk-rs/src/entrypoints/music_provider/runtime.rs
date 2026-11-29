use super::*;

pub trait Runtime: 'static {
    /// Release local resources without remote I/O when the component resource is dropped.
    /// Use the explicit lifecycle methods for fallible remote cleanup.
    fn close(&mut self);

    fn descriptor(&mut self) -> Result<RuntimeDescriptor, ProviderError>;

    fn load(&mut self, context: &RequestContext) -> Result<(), ProviderError>;

    fn unload(&mut self, context: &RequestContext) -> Result<(), ProviderError>;

    fn purge(&mut self, context: &RequestContext) -> Result<(), ProviderError>;

    fn health(&mut self, context: &RequestContext) -> Result<RuntimeHealth, ProviderError>;

    fn search(
        &mut self,
        _context: &RequestContext,
        _request: SearchRequest,
    ) -> Result<SearchPage, ProviderError> {
        Err(not_supported("search"))
    }

    fn browse(
        &mut self,
        _context: &RequestContext,
        _request: BrowseRequest,
    ) -> Result<BrowsePage, ProviderError> {
        Err(not_supported("browse"))
    }

    fn enumerate(
        &mut self,
        _context: &RequestContext,
        _request: EnumerateRequest,
    ) -> Result<BrowsePage, ProviderError> {
        Err(not_supported("enumerate"))
    }

    fn collection(
        &mut self,
        _context: &RequestContext,
        _request: CollectionRequest,
    ) -> Result<CollectionPage, ProviderError> {
        Err(not_supported("collection"))
    }

    fn expand_url(
        &mut self,
        _context: &RequestContext,
        _request: ExpandUrlRequest,
    ) -> Result<BrowsePage, ProviderError> {
        Err(not_supported("expand_url"))
    }

    fn platform_item_details(&mut self, _context: &RequestContext, _item_id: String) -> Result<PlatformItem, ProviderError> {
        Err(not_supported("platform_item_details"))
    }

    fn platform_item_lyrics(&mut self, _context: &RequestContext, _item_id: String) -> Result<Option<Lyrics>, ProviderError> {
        Err(not_supported("platform_item_lyrics"))
    }

    fn platform_item_relation(&mut self, _context: &RequestContext, _item_id: String, _relation: RelationKind, _page: PageRequest) -> Result<PlatformItemsPage, ProviderError> {
        Err(not_supported("platform_item_relation"))
    }

    fn track_details(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
    ) -> Result<Track, ProviderError> {
        Err(not_supported("track_details"))
    }

    fn album_details(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
    ) -> Result<Album, ProviderError> {
        Err(not_supported("album_details"))
    }

    fn artist_details(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
    ) -> Result<Artist, ProviderError> {
        Err(not_supported("artist_details"))
    }

    fn playlist_details(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
    ) -> Result<Playlist, ProviderError> {
        Err(not_supported("playlist_details"))
    }

    fn audiobook_details(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
    ) -> Result<Audiobook, ProviderError> {
        Err(not_supported("audiobook_details"))
    }

    fn podcast_details(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
        _mode: PodcastReadMode,
    ) -> Result<Podcast, ProviderError> {
        Err(not_supported("podcast_details"))
    }

    fn podcast_episode_details(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
    ) -> Result<PodcastEpisode, ProviderError> {
        Err(not_supported("podcast_episode_details"))
    }

    fn radio_details(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
    ) -> Result<Radio, ProviderError> {
        Err(not_supported("radio_details"))
    }

    fn track_lyrics(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
    ) -> Result<Option<Lyrics>, ProviderError> {
        Err(not_supported("track_lyrics"))
    }

    fn track_front_cover(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
    ) -> Result<Option<ArtworkSource>, ProviderError> {
        Err(not_supported("track_front_cover"))
    }

    fn resolve_artwork(
        &mut self,
        _context: &RequestContext,
        _token: String,
    ) -> Result<ArtworkSource, ProviderError> {
        Err(not_supported("resolve_artwork"))
    }

    fn album_tracks(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
        _page: PageRequest,
    ) -> Result<TracksPage, ProviderError> {
        Err(not_supported("album_tracks"))
    }

    fn artist_tracks(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
        _page: PageRequest,
    ) -> Result<TracksPage, ProviderError> {
        Err(not_supported("artist_tracks"))
    }

    fn artist_top_tracks(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
        _page: PageRequest,
    ) -> Result<TracksPage, ProviderError> {
        Err(not_supported("artist_top_tracks"))
    }

    fn similar_tracks(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
        _page: PageRequest,
    ) -> Result<TracksPage, ProviderError> {
        Err(not_supported("similar_tracks"))
    }

    fn artist_albums(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
        _page: PageRequest,
    ) -> Result<AlbumsPage, ProviderError> {
        Err(not_supported("artist_albums"))
    }

    fn similar_artists(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
        _page: PageRequest,
    ) -> Result<ArtistsPage, ProviderError> {
        Err(not_supported("similar_artists"))
    }

    fn podcast_episodes(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
        _page: PageRequest,
        _mode: PodcastReadMode,
    ) -> Result<PodcastEpisodesPage, ProviderError> {
        Err(not_supported("podcast_episodes"))
    }

    fn playlist_items(
        &mut self,
        _context: &RequestContext,
        _request: PlaylistItemsRequest,
    ) -> Result<PlaylistItemsPage, ProviderError> {
        Err(not_supported("playlist_items"))
    }

    fn recommendation_sections(
        &mut self,
        _context: &RequestContext,
    ) -> Result<Vec<RecommendationSection>, ProviderError> {
        Err(not_supported("recommendation_sections"))
    }

    fn recommendation_items(
        &mut self,
        _context: &RequestContext,
        _request: RecommendationItemsRequest,
    ) -> Result<RecommendationItemsPage, ProviderError> {
        Err(not_supported("recommendation_items"))
    }

    fn sync_library(
        &mut self,
        _context: &RequestContext,
        _request: LibrarySyncRequest,
    ) -> Result<LibrarySyncPage, ProviderError> {
        Err(not_supported("sync_library"))
    }

    fn resolve_stream(
        &mut self,
        _context: &RequestContext,
        _request: ResolveRequest,
    ) -> Result<ResolvedStream, ProviderError> {
        Err(not_supported("resolve_stream"))
    }

    fn resolve_offline_stream(
        &mut self,
        _context: &RequestContext,
        _request: ResolveRequest,
    ) -> Result<ResolvedStream, ProviderError> {
        Err(not_supported("resolve_offline_stream"))
    }

    fn resolve_sound_effect(
        &mut self,
        _context: &RequestContext,
        _request: SoundEffectResolveRequest,
    ) -> Result<ResolvedStream, ProviderError> {
        Err(not_supported("resolve_sound_effect"))
    }

    fn report_playback(
        &mut self,
        _context: &RequestContext,
        _report: PlaybackProgressReport,
    ) -> Result<(), ProviderError> {
        Err(not_supported("report_playback"))
    }

    fn resume_position(
        &mut self,
        _context: &RequestContext,
        _item: ItemRef,
    ) -> Result<Option<ResumePosition>, ProviderError> {
        Err(not_supported("resume_position"))
    }

    fn mutate_playlist(
        &mut self,
        _context: &RequestContext,
        _mutation: PlaylistMutation,
    ) -> Result<PlaylistMutationReceipt, MutationError> {
        Err(MutationError {
            error: not_supported("mutate_playlist"),
            state: CommitState::NotApplied,
            applied_item_ids: Vec::new(),
            revision: None,
        })
    }

    fn mutate_membership(
        &mut self,
        _context: &RequestContext,
        _mutation: MembershipMutation,
    ) -> Result<MembershipReceipt, MembershipFailure> {
        Err(MembershipFailure {
            error: not_supported("mutate_membership"),
            state: CommitState::NotApplied,
            results: Vec::new(),
        })
    }

    fn track_metadata_capabilities(
        &mut self,
        _context: &RequestContext,
        _item_id: String,
    ) -> Result<Option<TrackMetadataCapabilities>, ProviderError> {
        Err(not_supported("track_metadata_capabilities"))
    }

    fn update_track_metadata(
        &mut self,
        _context: &RequestContext,
        _mutation: TrackMetadataMutation,
    ) -> Result<TrackMetadataReceipt, MutationError> {
        Err(MutationError {
            error: not_supported("update_track_metadata"),
            state: CommitState::NotApplied,
            applied_item_ids: Vec::new(),
            revision: None,
        })
    }

    fn plan_radio_mutation(
        &mut self,
        _context: &RequestContext,
        _mutation: RadioMutation,
    ) -> Result<RadioMutationPlan, ProviderError> {
        Err(not_supported("plan_radio_mutation"))
    }

    fn export_radio_m3u8(&mut self, _context: &RequestContext) -> Result<String, ProviderError> {
        Err(not_supported("export_radio_m3u8"))
    }
}
