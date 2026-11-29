use extension_sdk::entrypoints::lyrics_provider::LyricsProviderExtension;
use extension_sdk::lyrics;

struct CrashyFetchLyricsProvider;

impl LyricsProviderExtension for CrashyFetchLyricsProvider {
    fn new() -> Self {
        Self
    }

    fn fetch(&mut self, _query: lyrics::LyricsQuery) -> Result<lyrics::LyricsBundle, String> {
        panic!("intentional fetch crash for fatal lyrics diagnostics tests");
    }
}

extension_sdk::register_lyrics_provider_extension!(CrashyFetchLyricsProvider);
