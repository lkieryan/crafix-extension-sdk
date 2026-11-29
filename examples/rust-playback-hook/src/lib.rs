use extension_sdk::entrypoints::playback_hook::PlaybackHookExtension;
use extension_sdk::playback;

struct ExamplePlaybackHook;

impl PlaybackHookExtension for ExamplePlaybackHook {
    fn new() -> Self {
        Self
    }

    fn on_event(&mut self, envelope: playback::PlaybackHookEventEnvelope) -> Result<(), String> {
        let kind = envelope.event.kind();
        let endpoint_id = envelope.endpoint_id.as_deref().unwrap_or("<none>");
        #[cfg(target_arch = "wasm32")]
        extension_sdk::runtime::log::info(&format!(
            "playback hook received event={kind:?} endpoint_id={endpoint_id}"
        ));
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (kind, endpoint_id);
        Ok(())
    }
}

extension_sdk::register_playback_hook_extension!(ExamplePlaybackHook);
