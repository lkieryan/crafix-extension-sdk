use extension_sdk::entrypoints::lyrics_provider::LyricsProviderExtension;
use extension_sdk::lyrics;

struct DeniedLyricsProvider;

#[cfg(target_arch = "wasm32")]
fn denied_http_fetch() -> Result<(), String> {
    let client = extension_sdk::runtime::http::HttpClient::new();
    client
        .get("https://example.com/lyrics")
        .timeout_ms(2_000)
        .send_no_retry(&client)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn denied_http_fetch() -> Result<(), String> {
    Err("runtime APIs are only available on wasm32".into())
}

impl LyricsProviderExtension for DeniedLyricsProvider {
    fn new() -> Self {
        Self
    }

    fn fetch(&mut self, query: lyrics::LyricsQuery) -> Result<lyrics::LyricsBundle, String> {
        let title = query.title.trim();
        let artist = query.artist.trim();
        if title.is_empty() || artist.is_empty() {
            return Err("missing title/artist".into());
        }

        // This call is expected to be denied by the host (no Network capability granted).
        denied_http_fetch()?;

        Ok(lyrics::LyricsBundle {
            primary: None,
            translated: None,
            romanized: None,
        })
    }
}

extension_sdk::register_lyrics_provider_extension!(DeniedLyricsProvider);
