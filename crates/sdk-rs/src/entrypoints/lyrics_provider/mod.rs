//! Lyrics provider entrypoint.

use extension_core::lyrics;

pub trait LyricsProviderExtension: Send + Sync + 'static {
    fn new() -> Self
    where
        Self: Sized;

    fn init(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn fetch(&mut self, query: lyrics::LyricsQuery) -> Result<lyrics::LyricsBundle, String>;
}

static mut EXTENSION: Option<Box<dyn LyricsProviderExtension>> = None;

#[doc(hidden)]
pub fn register_extension(build_extension: fn() -> Box<dyn LyricsProviderExtension>) {
    unsafe { EXTENSION = Some((build_extension)()) }
}

#[cfg(target_arch = "wasm32")]
fn extension_mut() -> Option<&'static mut dyn LyricsProviderExtension> {
    #[expect(static_mut_refs)]
    unsafe {
        EXTENSION.as_deref_mut()
    }
}

#[cfg(target_arch = "wasm32")]
mod wit {
    wit_bindgen::generate!({
        skip: ["init-extension"],
        world: "lyrics-provider",
        path: "../../wit/v0.1.0",
        with: {
            "crafix:extension/host": crate::runtime::sys::bindings,
        },
    });
}

#[cfg(target_arch = "wasm32")]
use wit::crafix::extension::lyrics as wit_lyrics;

#[cfg(target_arch = "wasm32")]
fn core_query_from_wit(query: wit_lyrics::LyricsQuery) -> lyrics::LyricsQuery {
    lyrics::LyricsQuery {
        title: query.title,
        artist: query.artist,
        album: query.album,
        duration_ms: query.duration_ms,
    }
}

#[cfg(target_arch = "wasm32")]
fn wit_text_from_core(text: lyrics::LyricsText) -> wit_lyrics::LyricsText {
    wit_lyrics::LyricsText {
        raw_text: text.raw_text,
        format_hint: text.format_hint,
        language: text.language,
        source: text.source,
    }
}

#[cfg(target_arch = "wasm32")]
fn wit_bundle_from_core(bundle: lyrics::LyricsBundle) -> wit_lyrics::LyricsBundle {
    wit_lyrics::LyricsBundle {
        primary: bundle.primary.map(wit_text_from_core),
        translated: bundle.translated.map(wit_text_from_core),
        romanized: bundle.romanized.map(wit_text_from_core),
    }
}

#[cfg(target_arch = "wasm32")]
wit::export!(Component with_types_in wit);

#[cfg(target_arch = "wasm32")]
struct Component;

#[cfg(target_arch = "wasm32")]
impl wit::Guest for Component {
    fn fetch(query: wit_lyrics::LyricsQuery) -> Result<wit_lyrics::LyricsBundle, String> {
        let Some(ext) = extension_mut() else {
            return Err("extension is not registered (init-extension not called)".into());
        };

        let bundle = ext.fetch(core_query_from_wit(query))?;
        Ok(wit_bundle_from_core(bundle))
    }
}
