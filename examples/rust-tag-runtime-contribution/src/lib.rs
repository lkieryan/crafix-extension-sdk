use extension_sdk::entrypoints::tag_runtime_contribution::{
    Result, TagRuntimeContributionExtension,
};
use extension_sdk::{catalog, lyrics, tags};

const COVER_PNG_BASE64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAABGdBTUEAALGPC/xhBQAAACBjSFJNAAB6JgAAgIQAAPoAAACA6AAAdTAAAOpgAAA6mAAAF3CculE8AAAARGVYSWZNTQAqAAAACAABh2kABAAAAAEAAAAaAAAAAAADoAEAAwAAAAEAAQAAoAIABAAAAAEAAAABoAMABAAAAAEAAAABAAAAAPkinf4AAAHJaVRYdFhNTDpjb20uYWRvYmUueG1wAAAAAAA8eDp4bXBtZXRhIHhtbG5zOng9ImFkb2JlOm5zOm1ldGEvIiB4OnhtcHRrPSJYTVAgQ29yZSA2LjAuMCI+CiAgIDxyZGY6UkRGIHhtbG5zOnJkZj0iaHR0cDovL3d3dy53My5vcmcvMTk5OS8wMi8yMi1yZGYtc3ludGF4LW5zIyI+CiAgICAgIDxyZGY6RGVzY3JpcHRpb24gcmRmOmFib3V0PSIiCiAgICAgICAgICAgIHhtbG5zOmV4aWY9Imh0dHA6Ly9ucy5hZG9iZS5jb20vZXhpZi8xLjAvIj4KICAgICAgICAgPGV4aWY6Q29sb3JTcGFjZT4xPC9leGlmOkNvbG9yU3BhY2U+CiAgICAgICAgIDxleGlmOlBpeGVsWERpbWVuc2lvbj4xNjwvZXhpZjpQaXhlbFhEaW1lbnNpb24+CiAgICAgICAgIDxleGlmOlBpeGVsWURpbWVuc2lvbj4xNjwvZXhpZjpQaXhlbFlEaW1lbnNpb24+CiAgICAgIDwvcmRmOkRlc2NyaXB0aW9uPgogICA8L3JkZjpSREY+CjwveDp4bXBtZXRhPgpqX31VAAAADUlEQVQIHWN4+uXPXAAJCgNzvaS4JgAAAABJRU5ErkJggg==";
const PREFIX_KEY: &str = "tag_runtime_contribution.example.prefix";
const LOCALE_KEY: &str = "tag_runtime_contribution.example.locale";
const TOKEN_KEY: &str = "tag_runtime_contribution.example.token";

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
struct ExampleTagRuntimeContribution;

fn invalid_argument(message: impl Into<String>) -> catalog::ProviderError {
    catalog::ProviderError {
        code: catalog::ErrorCode::InvalidArgument,
        message: message.into(),
        retry_after_ms: None,
    }
}

fn other_error(message: impl Into<String>) -> catalog::ProviderError {
    catalog::ProviderError {
        code: catalog::ErrorCode::Other,
        message: message.into(),
        retry_after_ms: None,
    }
}

#[cfg(target_arch = "wasm32")]
fn runtime_error(err: extension_sdk::runtime::error::Error) -> catalog::ProviderError {
    other_error(err.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn runtime_error(_err: ()) -> catalog::ProviderError {
    other_error("runtime APIs are only available on wasm32")
}

#[cfg(target_arch = "wasm32")]
fn setting_value(key: &str) -> std::result::Result<Option<String>, catalog::ProviderError> {
    use extension_sdk::runtime::settings::Settings;

    Settings::get(key).map_err(runtime_error)
}

#[cfg(not(target_arch = "wasm32"))]
fn setting_value(_key: &str) -> std::result::Result<Option<String>, catalog::ProviderError> {
    Ok(None)
}

#[cfg(target_arch = "wasm32")]
fn secret_value(key: &str) -> std::result::Result<Option<Vec<u8>>, catalog::ProviderError> {
    use extension_sdk::runtime::secrets::Secrets;

    Secrets::get(key).map_err(runtime_error)
}

#[cfg(not(target_arch = "wasm32"))]
fn secret_value(_key: &str) -> std::result::Result<Option<Vec<u8>>, catalog::ProviderError> {
    Ok(None)
}

#[cfg(target_arch = "wasm32")]
fn runtime_context_summary() -> std::result::Result<String, catalog::ProviderError> {
    let context = extension_sdk::runtime::context::current().map_err(runtime_error)?;
    Ok(format!(
        "host={}; platform={}; running={}; activation={}; call_id={}; caps={}; data_dir={}; cache_dir={}; logs_dir={}; temp_dir={}; extension_uri={}; storage_uri={}; global_storage_uri={}; log_uri={}; fuel={}",
        context.host_kind.as_deref().unwrap_or("unknown"),
        context.platform.as_deref().unwrap_or("unknown"),
        context.running_location.as_deref().unwrap_or("unknown"),
        context.activation_reason.as_deref().unwrap_or("none"),
        context.call_id.as_deref().unwrap_or("none"),
        context.granted_capabilities.len(),
        context.data_dir,
        context.cache_dir,
        context.logs_dir,
        context.temp_dir,
        context.extension_uri,
        context.storage_uri,
        context.global_storage_uri,
        context.log_uri,
        context.runtime_limits.fuel_per_call,
    ))
}

#[cfg(not(target_arch = "wasm32"))]
fn runtime_context_summary() -> std::result::Result<String, catalog::ProviderError> {
    Ok("host=unknown; platform=unknown; running=unknown; activation=none; call_id=none; caps=0; data_dir=data; cache_dir=cache; logs_dir=logs; temp_dir=tmp; extension_uri=crafix-extension://sandbox/extension; storage_uri=crafix-extension://sandbox/data; global_storage_uri=crafix-extension://sandbox/data/global; log_uri=crafix-extension://sandbox/logs; fuel=0".to_string())
}

fn configured_prefix() -> std::result::Result<String, catalog::ProviderError> {
    Ok(setting_value(PREFIX_KEY)?
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "tag-example".to_string()))
}

fn configured_locale() -> std::result::Result<String, catalog::ProviderError> {
    Ok(setting_value(LOCALE_KEY)?
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "en".to_string()))
}

fn secret_fingerprint() -> std::result::Result<(bool, usize), catalog::ProviderError> {
    let Some(value) = secret_value(TOKEN_KEY)? else {
        return Ok((false, 0));
    };
    Ok((true, value.len()))
}

fn fallback_title(query: &tags::TagScrapeQuery) -> String {
    query
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("Track {}", query.track_id))
}

fn fallback_album(query: &tags::TagScrapeQuery, prefix: &str) -> String {
    query
        .album
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("{prefix} Album"))
}

fn fallback_artists(query: &tags::TagScrapeQuery) -> Vec<String> {
    if !query.artists.is_empty() {
        return query.artists.clone();
    }

    vec!["Example Tag Artist".to_string()]
}

impl TagRuntimeContributionExtension for ExampleTagRuntimeContribution {
    fn new() -> Self {
        Self
    }

    fn search_candidates(
        &mut self,
        contribution_id: String,
        query: tags::TagScrapeQuery,
        _cursor: Option<String>,
        limit: u32,
    ) -> Result<tags::TagCandidatePage> {
        if query.track_id.trim().is_empty() {
            return Err(invalid_argument("track_id must not be empty"));
        }
        if limit == 0 {
            return Ok(tags::TagCandidatePage {
                items: Vec::new(),
                next_cursor: None,
            });
        }

        let prefix = configured_prefix()?;
        let locale = configured_locale()?;
        let (token_present, token_len) = secret_fingerprint()?;
        let context_summary = runtime_context_summary()?;
        let title = fallback_title(&query);
        let artists = fallback_artists(&query);
        let album = fallback_album(&query, &prefix);

        Ok(tags::TagCandidatePage {
            items: vec![tags::TagCandidate {
                candidate_id: format!("{contribution_id}::{}::primary", query.track_id),
                contribution_id,
                title: format!("{prefix} {title}"),
                artists,
                album: Some(album),
                album_artists: if query.album_artists.is_empty() {
                    vec!["Seed Album Artist".to_string()]
                } else {
                    query.album_artists.clone()
                },
                year: Some("2026".to_string()),
                track_no: Some(7),
                disc_no: Some(1),
                cover_url: Some("https://example.invalid/tag-example-cover.png".to_string()),
                lyrics_available: true,
                confidence_hint: Some(0.98),
                summary: Some(format!(
                    "prefix={prefix}; locale={locale}; token_present={token_present}; token_len={token_len}; {context_summary}"
                )),
            }],
            next_cursor: None,
        })
    }

    fn resolve_candidate(
        &mut self,
        _contribution_id: String,
        query: tags::TagScrapeQuery,
        candidate_id: String,
    ) -> Result<tags::ResolvedTagPatch> {
        if candidate_id.trim().is_empty() {
            return Err(invalid_argument("candidate_id must not be empty"));
        }

        let prefix = configured_prefix()?;
        let locale = configured_locale()?;
        let (token_present, token_len) = secret_fingerprint()?;
        let title = fallback_title(&query);
        let album = fallback_album(&query, &prefix);
        let artists = fallback_artists(&query);

        Ok(tags::ResolvedTagPatch {
            patch: tags::TrackTagPatch {
                title: Some(format!("{prefix} {title}")),
                album: Some(format!("{album} (Resolved)")),
                artists: Some(artists),
                album_artists: Some(vec!["Seed Album Artist".to_string()]),
                genre: Some(vec![
                    "integration-test".to_string(),
                    "tag-runtime-contribution".to_string(),
                ]),
                year: Some("2026".to_string()),
                track_no: Some(7),
                disc_no: Some(1),
                comment: Some(format!("resolved:{candidate_id}")),
                language: Some(locale.clone()),
                release_type: Some("single".to_string()),
                lyrics: Some(lyrics::LyricsBundle {
                    primary: Some(lyrics::LyricsText {
                        raw_text: format!(
                            "candidate={candidate_id}\nprefix={prefix}\nlocale={locale}\ntoken_present={token_present}\ntoken_len={token_len}\ntrack_id={}",
                            query.track_id
                        ),
                        format_hint: None,
                        language: Some(locale.clone()),
                        source: Some("example-tag-runtime-contribution".to_string()),
                    }),
                    translated: None,
                    romanized: None,
                }),
                cover_url: Some("https://example.invalid/tag-example-cover.png".to_string()),
                cover_bytes_base64: Some(COVER_PNG_BASE64.to_string()),
            },
            applied_fields: vec![
                "title".to_string(),
                "album".to_string(),
                "artists".to_string(),
                "album_artists".to_string(),
                "genre".to_string(),
                "year".to_string(),
                "track_no".to_string(),
                "lyrics".to_string(),
                "cover".to_string(),
            ],
            warnings: vec![
                format!("token_present={token_present}"),
                format!("token_len={token_len}"),
            ],
            source_url: Some(format!("https://example.invalid/tag/{candidate_id}")),
            license_note: Some("example-only".to_string()),
        })
    }
}

extension_sdk::register_tag_runtime_contribution_extension!(ExampleTagRuntimeContribution);
