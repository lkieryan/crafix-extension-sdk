use super::*;
use wire::crafix::music_provider::{
    capabilities, catalog, common, configuration, library, media, mutations, radio, recommendations, spoken,
};

impl guest::GuestRuntime for RuntimeResource {
    fn descriptor(&self) -> Result<configuration::RuntimeDescriptor, common::ProviderError> {
        self.0
            .borrow_mut()
            .descriptor()
            .map(Into::into)
            .map_err(Into::into)
    }

    fn load(&self, context: common::RequestContext) -> Result<(), common::ProviderError> {
        self.0
            .borrow_mut()
            .load(&context.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn unload(&self, context: common::RequestContext) -> Result<(), common::ProviderError> {
        self.0
            .borrow_mut()
            .unload(&context.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn purge(&self, context: common::RequestContext) -> Result<(), common::ProviderError> {
        self.0
            .borrow_mut()
            .purge(&context.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn health(
        &self,
        context: common::RequestContext,
    ) -> Result<configuration::RuntimeHealth, common::ProviderError> {
        self.0
            .borrow_mut()
            .health(&context.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn search(
        &self,
        context: common::RequestContext,
        request: catalog::SearchRequest,
    ) -> Result<catalog::SearchPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .search(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn browse(
        &self,
        context: common::RequestContext,
        request: catalog::BrowseRequest,
    ) -> Result<catalog::BrowsePage, common::ProviderError> {
        self.0
            .borrow_mut()
            .browse(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn enumerate(
        &self,
        context: common::RequestContext,
        request: catalog::EnumerateRequest,
    ) -> Result<catalog::BrowsePage, common::ProviderError> {
        self.0
            .borrow_mut()
            .enumerate(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn collection(
        &self,
        context: common::RequestContext,
        request: catalog::CollectionRequest,
    ) -> Result<catalog::CollectionPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .collection(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn expand_url(
        &self,
        context: common::RequestContext,
        request: catalog::ExpandUrlRequest,
    ) -> Result<catalog::BrowsePage, common::ProviderError> {
        self.0
            .borrow_mut()
            .expand_url(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn platform_item_details(&self, context: common::RequestContext, item_id: String) -> Result<catalog::PlatformItem, common::ProviderError> {
        self.0.borrow_mut().platform_item_details(&context.into(), item_id).map(Into::into).map_err(Into::into)
    }

    fn platform_item_lyrics(&self, context: common::RequestContext, item_id: String) -> Result<Option<media::Lyrics>, common::ProviderError> {
        self.0.borrow_mut().platform_item_lyrics(&context.into(), item_id).map(|value| value.map(Into::into)).map_err(Into::into)
    }

    fn platform_item_relation(&self, context: common::RequestContext, item_id: String, relation: capabilities::RelationKind, page: common::PageRequest) -> Result<catalog::PlatformItemsPage, common::ProviderError> {
        self.0.borrow_mut().platform_item_relation(&context.into(), item_id, relation.into(), page.into()).map(Into::into).map_err(Into::into)
    }

    fn track_details(
        &self,
        context: common::RequestContext,
        item_id: String,
    ) -> Result<media::Track, common::ProviderError> {
        self.0
            .borrow_mut()
            .track_details(&context.into(), item_id.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn album_details(
        &self,
        context: common::RequestContext,
        item_id: String,
    ) -> Result<media::Album, common::ProviderError> {
        self.0
            .borrow_mut()
            .album_details(&context.into(), item_id.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn artist_details(
        &self,
        context: common::RequestContext,
        item_id: String,
    ) -> Result<media::Artist, common::ProviderError> {
        self.0
            .borrow_mut()
            .artist_details(&context.into(), item_id.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn playlist_details(
        &self,
        context: common::RequestContext,
        item_id: String,
    ) -> Result<media::Playlist, common::ProviderError> {
        self.0
            .borrow_mut()
            .playlist_details(&context.into(), item_id.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn audiobook_details(
        &self,
        context: common::RequestContext,
        item_id: String,
    ) -> Result<spoken::Audiobook, common::ProviderError> {
        self.0
            .borrow_mut()
            .audiobook_details(&context.into(), item_id.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn podcast_details(
        &self,
        context: common::RequestContext,
        item_id: String,
        mode: spoken::PodcastReadMode,
    ) -> Result<spoken::Podcast, common::ProviderError> {
        self.0
            .borrow_mut()
            .podcast_details(&context.into(), item_id.into(), mode.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn podcast_episode_details(
        &self,
        context: common::RequestContext,
        item_id: String,
    ) -> Result<spoken::PodcastEpisode, common::ProviderError> {
        self.0
            .borrow_mut()
            .podcast_episode_details(&context.into(), item_id.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn radio_details(
        &self,
        context: common::RequestContext,
        item_id: String,
    ) -> Result<spoken::Radio, common::ProviderError> {
        self.0
            .borrow_mut()
            .radio_details(&context.into(), item_id.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn track_lyrics(
        &self,
        context: common::RequestContext,
        item_id: String,
    ) -> Result<Option<media::Lyrics>, common::ProviderError> {
        self.0
            .borrow_mut()
            .track_lyrics(&context.into(), item_id.into())
            .map(|value| value.map(Into::into))
            .map_err(Into::into)
    }

    fn track_front_cover(
        &self,
        context: common::RequestContext,
        item_id: String,
    ) -> Result<Option<playback::ArtworkSource>, common::ProviderError> {
        self.0
            .borrow_mut()
            .track_front_cover(&context.into(), item_id.into())
            .map(|value| value.map(Into::into))
            .map_err(Into::into)
    }

    fn resolve_artwork(
        &self,
        context: common::RequestContext,
        token: String,
    ) -> Result<playback::ArtworkSource, common::ProviderError> {
        self.0
            .borrow_mut()
            .resolve_artwork(&context.into(), token.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn album_tracks(
        &self,
        context: common::RequestContext,
        item_id: String,
        page: common::PageRequest,
    ) -> Result<catalog::TracksPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .album_tracks(&context.into(), item_id.into(), page.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn artist_tracks(
        &self,
        context: common::RequestContext,
        item_id: String,
        page: common::PageRequest,
    ) -> Result<catalog::TracksPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .artist_tracks(&context.into(), item_id.into(), page.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn artist_top_tracks(
        &self,
        context: common::RequestContext,
        item_id: String,
        page: common::PageRequest,
    ) -> Result<catalog::TracksPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .artist_top_tracks(&context.into(), item_id.into(), page.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn similar_tracks(
        &self,
        context: common::RequestContext,
        item_id: String,
        page: common::PageRequest,
    ) -> Result<catalog::TracksPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .similar_tracks(&context.into(), item_id.into(), page.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn artist_albums(
        &self,
        context: common::RequestContext,
        item_id: String,
        page: common::PageRequest,
    ) -> Result<catalog::AlbumsPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .artist_albums(&context.into(), item_id.into(), page.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn similar_artists(
        &self,
        context: common::RequestContext,
        item_id: String,
        page: common::PageRequest,
    ) -> Result<catalog::ArtistsPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .similar_artists(&context.into(), item_id.into(), page.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn podcast_episodes(
        &self,
        context: common::RequestContext,
        item_id: String,
        page: common::PageRequest,
        mode: spoken::PodcastReadMode,
    ) -> Result<catalog::PodcastEpisodesPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .podcast_episodes(&context.into(), item_id.into(), page.into(), mode.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn playlist_items(
        &self,
        context: common::RequestContext,
        request: catalog::PlaylistItemsRequest,
    ) -> Result<catalog::PlaylistItemsPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .playlist_items(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn recommendation_sections(
        &self,
        context: common::RequestContext,
    ) -> Result<Vec<recommendations::RecommendationSection>, common::ProviderError> {
        self.0
            .borrow_mut()
            .recommendation_sections(&context.into())
            .map(|value| value.into_iter().map(Into::into).collect())
            .map_err(Into::into)
    }

    fn recommendation_items(
        &self,
        context: common::RequestContext,
        request: recommendations::RecommendationItemsRequest,
    ) -> Result<recommendations::RecommendationItemsPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .recommendation_items(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn sync_library(
        &self,
        context: common::RequestContext,
        request: library::LibrarySyncRequest,
    ) -> Result<library::LibrarySyncPage, common::ProviderError> {
        self.0
            .borrow_mut()
            .sync_library(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn resolve_stream(
        &self,
        context: common::RequestContext,
        request: playback::ResolveRequest,
    ) -> Result<playback::ResolvedStream, common::ProviderError> {
        self.0
            .borrow_mut()
            .resolve_stream(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn resolve_offline_stream(
        &self,
        context: common::RequestContext,
        request: playback::ResolveRequest,
    ) -> Result<playback::ResolvedStream, common::ProviderError> {
        self.0
            .borrow_mut()
            .resolve_offline_stream(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn resolve_sound_effect(
        &self,
        context: common::RequestContext,
        request: playback::SoundEffectResolveRequest,
    ) -> Result<playback::ResolvedStream, common::ProviderError> {
        self.0
            .borrow_mut()
            .resolve_sound_effect(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn report_playback(
        &self,
        context: common::RequestContext,
        report: playback::PlaybackProgressReport,
    ) -> Result<(), common::ProviderError> {
        self.0
            .borrow_mut()
            .report_playback(&context.into(), report.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn resume_position(
        &self,
        context: common::RequestContext,
        item: common::ItemRef,
    ) -> Result<Option<playback::ResumePosition>, common::ProviderError> {
        self.0
            .borrow_mut()
            .resume_position(&context.into(), item.into())
            .map(|value| value.map(Into::into))
            .map_err(Into::into)
    }

    fn mutate_playlist(
        &self,
        context: common::RequestContext,
        mutation: mutations::PlaylistMutation,
    ) -> Result<mutations::PlaylistMutationReceipt, mutations::MutationError> {
        self.0
            .borrow_mut()
            .mutate_playlist(&context.into(), mutation.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn mutate_membership(
        &self,
        context: common::RequestContext,
        mutation: mutations::MembershipMutation,
    ) -> Result<mutations::MembershipReceipt, mutations::MembershipFailure> {
        self.0
            .borrow_mut()
            .mutate_membership(&context.into(), mutation.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn track_metadata_capabilities(
        &self,
        context: common::RequestContext,
        item_id: String,
    ) -> Result<Option<mutations::TrackMetadataCapabilities>, common::ProviderError> {
        self.0
            .borrow_mut()
            .track_metadata_capabilities(&context.into(), item_id.into())
            .map(|value| value.map(Into::into))
            .map_err(Into::into)
    }

    fn update_track_metadata(
        &self,
        context: common::RequestContext,
        mutation: mutations::TrackMetadataMutation,
    ) -> Result<mutations::TrackMetadataReceipt, mutations::MutationError> {
        self.0
            .borrow_mut()
            .update_track_metadata(&context.into(), mutation.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn plan_radio_mutation(
        &self,
        context: common::RequestContext,
        mutation: radio::RadioMutation,
    ) -> Result<radio::RadioMutationPlan, common::ProviderError> {
        self.0
            .borrow_mut()
            .plan_radio_mutation(&context.into(), mutation.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn export_radio_m3u8(
        &self,
        context: common::RequestContext,
    ) -> Result<String, common::ProviderError> {
        self.0
            .borrow_mut()
            .export_radio_m3u8(&context.into())
            .map(Into::into)
            .map_err(Into::into)
    }
}
