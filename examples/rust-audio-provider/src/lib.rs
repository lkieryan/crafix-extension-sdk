use extension_sdk::entrypoints::audio_provider::{AudioProviderExtension, Result};
use extension_sdk::{catalog, music};

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
struct ExampleAudioProvider;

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

fn track(id: &str, title: String) -> music::Track {
    music::Track {
        id: id.to_string(),
        title,
        artist: "Crafix".to_string(),
        album: Some("Example Album".to_string()),
        duration_ms: Some(123_000),
        artwork_url: None,
    }
}

#[cfg(target_arch = "wasm32")]
fn handle_prompt(prompt: &str) -> std::result::Result<Option<String>, catalog::ProviderError> {
    use extension_sdk::runtime::download::{download_file, DownloadRequest};
    use extension_sdk::runtime::http::HttpClient;
    use extension_sdk::runtime::log;
    use extension_sdk::runtime::process::Command;
    use extension_sdk::runtime::secrets::Secrets;
    use extension_sdk::runtime::settings::Settings;

    if let Some(url) = prompt.strip_prefix("fetch ") {
        let url = url.trim();
        if url.is_empty() {
            return Err(invalid_argument("missing url"));
        }

        let client = HttpClient::new();
        let resp = client
            .get(url)
            .timeout_ms(5_000)
            .send_no_retry(&client)
            .map_err(runtime_error)?
            .error_for_status()
            .map_err(runtime_error)?;

        let body = String::from_utf8(resp.body).map_err(|_| other_error("response body is not valid utf-8"))?;
        return Ok(Some(body));
    }

    if let Some(url) = prompt.strip_prefix("download ") {
        let url = url.trim();
        if url.is_empty() {
            return Err(invalid_argument("missing url"));
        }

        let resp = download_file(DownloadRequest {
            url: url.to_string(),
            headers: Vec::new(),
            timeout_ms: Some(15_000),
            max_bytes: Some(1024 * 1024),
            sha256_hex: None,
            cache: true,
        })
        .map_err(runtime_error)?;

        let bytes = std::fs::read(&resp.path).map_err(|e| other_error(format!("read file failed: {e}")))?;
        let text = String::from_utf8(bytes).map_err(|_| other_error("downloaded file is not valid utf-8"))?;
        return Ok(Some(text));
    }

    if let Some(rest) = prompt.strip_prefix("exec ") {
        let rest = rest.trim();
        let (program, args) = if let Some((program, args)) = rest.split_once(' ') {
            (program.trim(), args.trim())
        } else {
            (rest, "")
        };
        if program.is_empty() {
            return Err(invalid_argument("missing program"));
        }

        let args: Vec<String> = if args.is_empty() {
            Vec::new()
        } else {
            args.split_whitespace().map(|s| s.to_string()).collect()
        };

        let resp = Command::new(program)
            .args(args)
            .timeout(std::time::Duration::from_millis(15_000))
            .max_output_bytes(1024 * 1024)
            .output()
            .map_err(runtime_error)?;

        if resp.timed_out {
            return Err(other_error("process timed out"));
        }
        if resp.exit_code != 0 {
            let stderr = String::from_utf8(resp.stderr).unwrap_or_else(|_| "<non-utf8 stderr>".to_string());
            return Err(other_error(format!("process exited with {}: {}", resp.exit_code, stderr)));
        }

        let out = String::from_utf8(resp.stdout).map_err(|_| other_error("stdout is not valid utf-8"))?;
        return Ok(Some(out));
    }

    if let Some(key) = prompt.strip_prefix("secret-has ") {
        let key = key.trim();
        let has = Secrets::has(key).map_err(runtime_error)?;
        return Ok(Some(has.to_string()));
    }

    if let Some(key) = prompt.strip_prefix("secret-get ") {
        let key = key.trim();
        let value = Secrets::get(key).map_err(runtime_error)?;
        let Some(value) = value else {
            return Ok(Some("none".to_string()));
        };

        let text = String::from_utf8(value).map_err(|_| other_error("secret value is not valid utf-8"))?;
        return Ok(Some(text));
    }

    if let Some(rest) = prompt.strip_prefix("secret-set ") {
        let rest = rest.trim();
        let (key, value) = rest
            .split_once(' ')
            .ok_or_else(|| invalid_argument("usage: secret-set <key> <value>"))?;
        Secrets::set(key.trim(), value.as_bytes()).map_err(runtime_error)?;
        return Ok(Some("ok".to_string()));
    }

    if let Some(key) = prompt.strip_prefix("secret-delete ") {
        let key = key.trim();
        let removed = Secrets::delete(key).map_err(runtime_error)?;
        return Ok(Some(removed.to_string()));
    }

    if prompt.trim() == "secret-list" {
        let keys = Secrets::list_keys().map_err(runtime_error)?;
        return Ok(Some(keys.join(",")));
    }

    if let Some(message) = prompt.strip_prefix("log ") {
        log::info(message.trim());
        return Ok(Some("ok".to_string()));
    }

    if let Some(key) = prompt.strip_prefix("setting-has ") {
        let key = key.trim();
        let has = Settings::has(key).map_err(runtime_error)?;
        return Ok(Some(has.to_string()));
    }

    if let Some(key) = prompt.strip_prefix("setting-get ") {
        let key = key.trim();
        let value = Settings::get(key).map_err(runtime_error)?;
        let Some(value) = value else {
            return Ok(Some("none".to_string()));
        };
        return Ok(Some(value));
    }

    if let Some(rest) = prompt.strip_prefix("setting-set ") {
        let rest = rest.trim();
        let (key, value) = rest
            .split_once(' ')
            .ok_or_else(|| invalid_argument("usage: setting-set <key> <value>"))?;
        Settings::set(key.trim(), value).map_err(runtime_error)?;
        return Ok(Some("ok".to_string()));
    }

    if let Some(key) = prompt.strip_prefix("setting-delete ") {
        let key = key.trim();
        let removed = Settings::delete(key).map_err(runtime_error)?;
        return Ok(Some(removed.to_string()));
    }

    if prompt.trim() == "setting-list" {
        let keys = Settings::list_keys().map_err(runtime_error)?;
        return Ok(Some(keys.join(",")));
    }

    if prompt.trim() == "setting-revision" {
        let rev = Settings::revision().map_err(runtime_error)?;
        return Ok(Some(rev.to_string()));
    }

    Ok(None)
}

#[cfg(not(target_arch = "wasm32"))]
fn handle_prompt(_prompt: &str) -> std::result::Result<Option<String>, catalog::ProviderError> {
    Ok(None)
}

impl AudioProviderExtension for ExampleAudioProvider {
    fn new() -> Self {
        Self
    }

    fn search_tracks(
        &mut self,
        _provider_id: String,
        query: String,
        _cursor: Option<String>,
        limit: u32,
    ) -> Result<catalog::TrackPage> {
        let query = query.trim();
        if query.is_empty() {
            return Err(invalid_argument("query must not be empty"));
        }

        if let Some(out) = handle_prompt(query)? {
            return Ok(catalog::TrackPage {
                items: vec![track("track-1", out)],
                next_cursor: None,
            });
        }

        let mut tracks = vec![
            track("track-1", format!("Example: {query}")),
            music::Track {
                id: "track-2".to_string(),
                title: "Second Track".to_string(),
                artist: "Crafix".to_string(),
                album: None,
                duration_ms: None,
                artwork_url: Some("https://example.invalid/art.png".to_string()),
            },
        ];

        let max = limit as usize;
        if tracks.len() > max {
            tracks.truncate(max);
        }

        Ok(catalog::TrackPage {
            items: tracks,
            next_cursor: None,
        })
    }

    fn resolve_track_stream(
        &mut self,
        _provider_id: String,
        track_id: String,
    ) -> Result<music::StreamRequest> {
        if track_id != "track-1" && track_id != "track-2" {
            return Err(catalog::ProviderError {
                code: catalog::ErrorCode::NotFound,
                message: format!("unknown track id: {track_id}"),
                retry_after_ms: None,
            });
        }

        Ok(music::StreamRequest {
            url: format!("https://example.invalid/stream/{track_id}.mp3"),
            headers: vec![("User-Agent".to_string(), "crafix-extension-example".to_string())],
            mime_type: Some("audio/mpeg".to_string()),
        })
    }
}

extension_sdk::register_audio_provider_extension!(ExampleAudioProvider);

