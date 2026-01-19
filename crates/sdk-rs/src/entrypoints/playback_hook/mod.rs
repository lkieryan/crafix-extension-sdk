//! Playback hook entrypoint.

use extension_core::playback;

#[cfg(target_arch = "wasm32")]
use extension_core::music;

pub trait PlaybackHookExtension: Send + Sync + 'static {
    fn new() -> Self
    where
        Self: Sized;

    fn init(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn on_event(&mut self, envelope: playback::PlaybackHookEventEnvelope) -> Result<(), String>;
}

static mut EXTENSION: Option<Box<dyn PlaybackHookExtension>> = None;

#[doc(hidden)]
pub fn register_extension(build_extension: fn() -> Box<dyn PlaybackHookExtension>) {
    unsafe { EXTENSION = Some((build_extension)()) }
}

#[cfg(target_arch = "wasm32")]
fn extension_mut() -> Option<&'static mut dyn PlaybackHookExtension> {
    #[expect(static_mut_refs)]
    unsafe {
        EXTENSION.as_deref_mut()
    }
}

#[cfg(target_arch = "wasm32")]
mod wit {
    wit_bindgen::generate!({
        skip: ["init-extension"],
        world: "playback-hook",
        path: "../../wit/v0.1.0",
        with: {
            "crafix:extension/host": crate::runtime::sys::bindings,
        },
    });
}

#[cfg(target_arch = "wasm32")]
use wit::crafix::extension::{music as wit_music, playback as wit_playback};

#[cfg(target_arch = "wasm32")]
fn core_track_from_wit(track: wit_music::Track) -> music::Track {
    music::Track {
        id: track.id,
        title: track.title,
        artist: track.artist,
        album: track.album,
        duration_ms: track.duration_ms,
        artwork_url: track.artwork_url,
    }
}

#[cfg(target_arch = "wasm32")]
fn core_source_from_wit(source: wit_playback::EventSource) -> playback::PlaybackEventSource {
    match source {
        wit_playback::EventSource::Backend => playback::PlaybackEventSource::Backend,
        wit_playback::EventSource::User => playback::PlaybackEventSource::User,
        wit_playback::EventSource::External(id) => playback::PlaybackEventSource::External(id),
        wit_playback::EventSource::Extension(id) => playback::PlaybackEventSource::Extension(id),
    }
}

#[cfg(target_arch = "wasm32")]
fn core_state_from_wit(state: wit_playback::PlaybackState) -> playback::PlaybackState {
    match state {
        wit_playback::PlaybackState::Playing => playback::PlaybackState::Playing,
        wit_playback::PlaybackState::Paused => playback::PlaybackState::Paused,
        wit_playback::PlaybackState::Stopped => playback::PlaybackState::Stopped,
        wit_playback::PlaybackState::Buffering => playback::PlaybackState::Buffering,
    }
}

#[cfg(target_arch = "wasm32")]
fn core_event_from_wit(event: wit_playback::PlaybackEvent) -> playback::PlaybackHookEvent {
    match event {
        wit_playback::PlaybackEvent::PlaybackStateUpdated(e) => {
            playback::PlaybackHookEvent::PlaybackStateUpdated {
                state: core_state_from_wit(e.state),
                version: e.version,
            }
        }
        wit_playback::PlaybackEvent::TrackChanged(e) => playback::PlaybackHookEvent::TrackChanged {
            track_id: e.track_id,
            track: e.track.map(core_track_from_wit),
            queue_index: e.queue_index,
        },
        wit_playback::PlaybackEvent::NowPlaying(e) => playback::PlaybackHookEvent::NowPlaying {
            track_id: e.track_id,
            source: core_source_from_wit(e.source),
        },
        wit_playback::PlaybackEvent::Error(e) => playback::PlaybackHookEvent::Error {
            message: e.message,
            retryable: e.retryable,
        },
        wit_playback::PlaybackEvent::Telemetry(e) => playback::PlaybackHookEvent::Telemetry {
            event: e.event,
            details_json: e.details_json,
        },
    }
}

#[cfg(target_arch = "wasm32")]
fn core_envelope_from_wit(
    envelope: wit_playback::PlaybackEventEnvelope,
) -> playback::PlaybackHookEventEnvelope {
    playback::PlaybackHookEventEnvelope {
        emitted_at_unix_ms: envelope.emitted_at_unix_ms,
        player_id: envelope.player_id,
        event: core_event_from_wit(envelope.event),
        raw_json: envelope.raw_json,
    }
}

#[cfg(target_arch = "wasm32")]
wit::export!(Component with_types_in wit);

#[cfg(target_arch = "wasm32")]
struct Component;

#[cfg(target_arch = "wasm32")]
impl wit::Guest for Component {
    fn on_event(envelope: wit_playback::PlaybackEventEnvelope) -> Result<bool, String> {
        let Some(ext) = extension_mut() else {
            return Err("extension is not registered (init-extension not called)".into());
        };

        ext.on_event(core_envelope_from_wit(envelope))?;
        Ok(true)
    }
}
