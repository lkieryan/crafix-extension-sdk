use super::*;

#[doc(hidden)]
pub mod wit {
    wit_bindgen::generate!({
        pub_export_macro: true,
        skip: ["init-extension"],
        world: "tag-runtime-contribution",
        path: "wit/v0.1.3",
        with: {
            "crafix:extension/host": crate::runtime::sys::bindings,
        },
    });
}

use wit::crafix::extension::catalog as wit_catalog;
use wit::crafix::extension::lyrics as wit_lyrics;
use wit::crafix::extension::tags as wit_tags;

impl From<catalog::ErrorCode> for wit_catalog::ErrorCode {
    fn from(v: catalog::ErrorCode) -> Self {
        match v {
            catalog::ErrorCode::NotSupported => Self::NotSupported,
            catalog::ErrorCode::Unauthenticated => Self::Unauthenticated,
            catalog::ErrorCode::Forbidden => Self::Forbidden,
            catalog::ErrorCode::NotFound => Self::NotFound,
            catalog::ErrorCode::InvalidArgument => Self::InvalidArgument,
            catalog::ErrorCode::Timeout => Self::Timeout,
            catalog::ErrorCode::RateLimited => Self::RateLimited,
            catalog::ErrorCode::Transient => Self::Transient,
            catalog::ErrorCode::Other => Self::Other,
        }
    }
}

impl From<catalog::ProviderError> for wit_catalog::Error {
    fn from(v: catalog::ProviderError) -> Self {
        Self {
            code: v.code.into(),
            message: v.message,
            retry_after_ms: v.retry_after_ms,
        }
    }
}

impl From<lyrics::LyricsText> for wit_lyrics::LyricsText {
    fn from(v: lyrics::LyricsText) -> Self {
        Self {
            raw_text: v.raw_text,
            format_hint: v.format_hint,
            language: v.language,
            source: v.source,
        }
    }
}

impl From<lyrics::LyricsBundle> for wit_lyrics::LyricsBundle {
    fn from(v: lyrics::LyricsBundle) -> Self {
        Self {
            primary: v.primary.map(Into::into),
            translated: v.translated.map(Into::into),
            romanized: v.romanized.map(Into::into),
        }
    }
}

impl From<tags::TagCandidate> for wit_tags::TagCandidate {
    fn from(v: tags::TagCandidate) -> Self {
        Self {
            candidate_id: v.candidate_id,
            contribution_id: v.contribution_id,
            title: v.title,
            artists: v.artists,
            album: v.album,
            album_artists: v.album_artists,
            year: v.year,
            track_no: v.track_no,
            disc_no: v.disc_no,
            cover_url: v.cover_url,
            lyrics_available: v.lyrics_available,
            confidence_hint: v.confidence_hint,
            summary: v.summary,
        }
    }
}

impl From<tags::TagCandidatePage> for wit_tags::TagCandidatePage {
    fn from(v: tags::TagCandidatePage) -> Self {
        Self {
            items: v.items.into_iter().map(Into::into).collect(),
            next_cursor: v.next_cursor,
        }
    }
}

impl From<tags::TrackTagPatch> for wit_tags::TrackTagPatch {
    fn from(v: tags::TrackTagPatch) -> Self {
        Self {
            title: v.title,
            album: v.album,
            artists: v.artists,
            album_artists: v.album_artists,
            genre: v.genre,
            year: v.year,
            track_no: v.track_no,
            disc_no: v.disc_no,
            comment: v.comment,
            language: v.language,
            release_type: v.release_type,
            lyrics: v.lyrics.map(Into::into),
            cover_url: v.cover_url,
            cover_bytes_base64: v.cover_bytes_base64,
        }
    }
}

impl From<tags::ResolvedTagPatch> for wit_tags::ResolvedTagPatch {
    fn from(v: tags::ResolvedTagPatch) -> Self {
        Self {
            patch: v.patch.into(),
            applied_fields: v.applied_fields,
            warnings: v.warnings,
            source_url: v.source_url,
            license_note: v.license_note,
        }
    }
}

fn core_query_from_wit(query: wit_tags::TagScrapeQuery) -> tags::TagScrapeQuery {
    tags::TagScrapeQuery {
        track_id: query.track_id,
        title: query.title,
        artists: query.artists,
        album: query.album,
        album_artists: query.album_artists,
        duration_ms: query.duration_ms,
        track_no: query.track_no,
        disc_no: query.disc_no,
        year: query.year,
        lyrics_snippet: query.lyrics_snippet,
        fingerprint: query.fingerprint,
        cover_hash: query.cover_hash,
        locale: query.locale,
    }
}

#[doc(hidden)]
pub struct Component;

fn internal_error(message: impl Into<String>) -> wit_catalog::Error {
    catalog::ProviderError {
        code: catalog::ErrorCode::Other,
        message: message.into(),
        retry_after_ms: None,
    }
    .into()
}

impl wit::Guest for Component {
    fn search_candidates(
        contribution_id: String,
        query: wit_tags::TagScrapeQuery,
        cursor: Option<String>,
        limit: u32,
    ) -> std::result::Result<wit_tags::TagCandidatePage, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };

        ext.search_candidates(contribution_id, core_query_from_wit(query), cursor, limit)
            .map(Into::into)
            .map_err(Into::into)
    }

    fn resolve_candidate(
        contribution_id: String,
        query: wit_tags::TagScrapeQuery,
        candidate_id: String,
    ) -> std::result::Result<wit_tags::ResolvedTagPatch, wit_catalog::Error> {
        let Some(ext) = extension_mut() else {
            return Err(internal_error(
                "extension is not registered (init-extension not called)",
            ));
        };

        ext.resolve_candidate(contribution_id, core_query_from_wit(query), candidate_id)
            .map(Into::into)
            .map_err(Into::into)
    }
}
