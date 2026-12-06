import type { SceneBootstrap } from '../src/internal/generated/scene/SceneBootstrap';

export function sceneBootstrap(): SceneBootstrap {
  return {
    protocol_version: 1, session_id: 'scene-a', scene_id: 'test.scene:main', package_digest: 'ab'.repeat(32),
    environment: { revision: 1, color_scheme: 'dark', locale: 'zh-CN', viewport: { width: 1200, height: 800, scale_factor: 2 }, reduced_motion: false, visible: true, monotonic_ms: 1000, host_controls_insets: { top: 40, right: 0, bottom: 0, left: 0 }, bottom_reserve: 120, view: 'lyrics' },
    capabilities: ['playback_read', 'lyrics_read', 'queue_read', 'resource_read', 'playback_control', 'settings_read', 'settings_write'],
    state: {
      revision: 4,
      track: { identity: 'track-1', title: 'First track', artists: ['Artist'], album: 'Album', duration_ms: 120000, cover_handle: 'cover-1', favorite: false },
      playback: { status: 'playing', position_ms: 5000, anchor_monotonic_ms: 1000, rate: 1, mode: 'sequence' },
      lyrics: { version: 'lyrics-3', total_lines: 300 }, queue: { version: 'queue-2', total_items: 260, current_item_id: 'item-0' },
      lyrics_preferences: { translation: true, phonetic: false, font_scale: 1 },
      capabilities: ['pause', 'resume', 'seek', 'next', 'previous', 'set_mode', 'toggle_favorite', 'start_queue_item'],
    },
    settings: { revision: 0, values: { compact: false } },
  };
}
