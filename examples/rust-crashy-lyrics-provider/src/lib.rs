use extension_sdk::entrypoints::lyrics_provider::LyricsProviderExtension;
use extension_sdk::lyrics;

struct CrashyLyricsProvider;

impl LyricsProviderExtension for CrashyLyricsProvider {
    fn new() -> Self {
        panic!("intentional init crash for crash loop backoff tests");
    }

    fn fetch(&mut self, _query: lyrics::LyricsQuery) -> Result<lyrics::LyricsBundle, String> {
        Err("unreachable".into())
    }
}

extension_sdk::register_lyrics_provider_extension!(CrashyLyricsProvider);

