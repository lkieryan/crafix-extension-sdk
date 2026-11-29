use extension_sdk::entrypoints::lyrics_provider::LyricsProviderExtension;
use extension_sdk::lyrics;

struct ExampleLyricsProvider;

impl LyricsProviderExtension for ExampleLyricsProvider {
    fn new() -> Self {
        Self
    }

    fn fetch(&mut self, query: lyrics::LyricsQuery) -> Result<lyrics::LyricsBundle, String> {
        let title = query.title.trim();
        if title.is_empty() {
            return Err("missing title".into());
        }

        let artist = query.artist.trim();
        if artist.is_empty() {
            return Err("missing artist".into());
        }

        let mut primary = String::new();
        primary.push_str("title: ");
        primary.push_str(title);
        primary.push_str("\nartist: ");
        primary.push_str(artist);

        if let Some(album) = query
            .album
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            primary.push_str("\nalbum: ");
            primary.push_str(album);
        }
        if let Some(ms) = query.duration_ms {
            primary.push_str("\nduration_ms: ");
            primary.push_str(&ms.to_string());
        }

        Ok(lyrics::LyricsBundle {
            primary: Some(lyrics::LyricsText {
                raw_text: primary,
                format_hint: Some("plain".into()),
                language: None,
                source: Some("example".into()),
            }),
            translated: None,
            romanized: None,
        })
    }
}

extension_sdk::register_lyrics_provider_extension!(ExampleLyricsProvider);
