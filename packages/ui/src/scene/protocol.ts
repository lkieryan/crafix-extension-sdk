import { parseProtocolMessage, utf8Size } from '../internal/validate';
import { schemas } from '../internal/generated/scene/schemas';
import { maxMessageBytes, maxRange, maxSettingsBytes } from '../internal/generated/scene/constants';
import type { SceneBootstrap } from '../internal/generated/scene/SceneBootstrap';
import type { SceneRequest } from '../internal/generated/scene/SceneRequest';
import type { SceneResponse } from '../internal/generated/scene/SceneResponse';
import type { SceneEvent } from '../internal/generated/scene/SceneEvent';
import type { SceneState } from '../internal/generated/scene/SceneState';
import type { SceneEnvironment } from '../internal/generated/scene/SceneEnvironment';
import type { SceneTrack } from '../internal/generated/scene/SceneTrack';
import type { SceneLyricsLine } from '../internal/generated/scene/SceneLyricsLine';
import type { SceneSettings } from '../internal/generated/scene/SceneSettings';

export { maxMessageBytes as maxSceneMessageBytes, maxSettingsBytes as maxSceneSettingsBytes, utf8Size as sceneMessageUtf8Size };

type Messages = { bootstrap: SceneBootstrap; request: SceneRequest; response: SceneResponse; event: SceneEvent };

function requireValue(condition: boolean, field: string): void {
  if (!condition) throw new Error(`Invalid scene ${field}`);
}
function withinCharacterLimit(value: string, maximum: number): boolean {
  let count = 0;
  const characters = value[Symbol.iterator]();
  while (!characters.next().done) {
    if (++count > maximum) return false;
  }
  return true;
}
function bounded(value: string, maximum: number, field: string): void {
  requireValue(value.length > 0 && withinCharacterLimit(value, maximum) && !value.includes('\0'), field);
}
function nonnegative(value: number, field: string): void {
  requireValue(Number.isFinite(value) && value >= 0, field);
}
export function validateSceneSettingsValues(values: Readonly<SceneSettings['values']>): void {
  const entries = Object.entries(values);
  requireValue(entries.length <= 64, 'settings');
  for (const [key, item] of entries) {
    requireValue(/^[a-zA-Z0-9_-]{1,64}$/.test(key), 'settings.key');
    requireValue(typeof item === 'boolean' || typeof item === 'number' && Number.isFinite(item) || typeof item === 'string' && withinCharacterLimit(item, 4096), 'settings.value');
  }
  requireValue(utf8Size(JSON.stringify(values)) <= maxSettingsBytes, 'settings byte budget');
}
function track(value: SceneTrack): void {
  bounded(value.identity, 1024, 'track.identity');
  requireValue(utf8Size(value.title) <= 16384 && value.artists.length <= 128 && value.artists.every(artist => utf8Size(artist) <= 4096) && (value.album === null || utf8Size(value.album) <= 16384), 'track.metadata');
  if (value.duration_ms !== null) nonnegative(value.duration_ms, 'track.duration_ms');
  if (value.cover_handle !== null) bounded(value.cover_handle, 256, 'cover_handle');
}
function environment(value: SceneEnvironment): void {
  requireValue(value.revision > 0, 'environment.revision');
  bounded(value.locale, 128, 'locale');
  for (const dimension of [value.viewport.width, value.viewport.height, ...Object.values(value.host_controls_insets), value.bottom_reserve, value.monotonic_ms]) nonnegative(dimension, 'environment.dimension');
  requireValue(value.viewport.scale_factor > 0, 'viewport.scale_factor');
}
function state(value: SceneState): void {
  requireValue(value.revision > 0, 'state.revision');
  if (value.track !== null) track(value.track);
  nonnegative(value.playback.position_ms, 'playback.position_ms');
  nonnegative(value.playback.anchor_monotonic_ms, 'playback.anchor_monotonic_ms');
  requireValue(value.playback.rate >= 0 && value.playback.rate <= 16, 'playback.rate');
  bounded(value.lyrics.version, 128, 'lyrics.version');
  bounded(value.queue.version, 128, 'queue.version');
  if (value.queue.current_item_id !== null) bounded(value.queue.current_item_id, 1024, 'queue.current_item_id');
  requireValue(value.lyrics_preferences.font_scale > 0 && value.lyrics_preferences.font_scale <= 8, 'lyrics_preferences.font_scale');
  requireValue(value.capabilities.length <= 8 && new Set(value.capabilities).size === value.capabilities.length, 'state.capabilities');
}
function line(value: SceneLyricsLine): void {
  bounded(value.id, 256, 'lyrics.id');
  requireValue(utf8Size(value.text) <= 32768 && (value.translation === null || utf8Size(value.translation) <= 32768) && (value.phonetic === null || utf8Size(value.phonetic) <= 32768) && value.words.length <= 1024, 'lyrics.text');
  if (value.start_ms !== null) nonnegative(value.start_ms, 'lyrics.start_ms');
  if (value.end_ms !== null) nonnegative(value.end_ms, 'lyrics.end_ms');
  requireValue(value.start_ms === null || value.end_ms === null || value.end_ms >= value.start_ms, 'lyrics.end_ms');
  for (const word of value.words) {
    nonnegative(word.start_ms, 'word.start_ms');
    nonnegative(word.end_ms, 'word.end_ms');
    requireValue(word.end_ms >= word.start_ms && utf8Size(word.text) <= 4096, 'lyrics.word');
  }
}

function normalizeTrack(value: SceneTrack): SceneTrack {
  return { ...value, album: value.album ?? null, duration_ms: value.duration_ms ?? null, cover_handle: value.cover_handle ?? null, favorite: value.favorite ?? null };
}
function normalizeState(value: SceneState): SceneState {
  return { ...value, track: value.track == null ? null : normalizeTrack(value.track), queue: { ...value.queue, current_item_id: value.queue.current_item_id ?? null } };
}
function normalizeMessage<K extends keyof Messages>(kind: K, value: Messages[K]): Messages[K] {
  switch (kind) {
    case 'bootstrap': {
      const message = value as SceneBootstrap;
      return { ...message, state: normalizeState(message.state) } as Messages[K];
    }
    case 'request': {
      const message = value as SceneRequest;
      return { ...message, track_id: message.track_id ?? null } as Messages[K];
    }
    case 'response': {
      const message = value as SceneResponse;
      const result = message.result;
      if (result.kind === 'lyrics') return { ...message, result: { ...result, lines: result.lines.map(line => ({ ...line, start_ms: line.start_ms ?? null, end_ms: line.end_ms ?? null, translation: line.translation ?? null, phonetic: line.phonetic ?? null })) } } as Messages[K];
      if (result.kind === 'queue') return { ...message, result: { ...result, items: result.items.map(item => ({ ...item, track: normalizeTrack(item.track) })) } } as Messages[K];
      return value;
    }
    case 'event': {
      const message = value as SceneEvent;
      if (message.event.kind === 'state') return { ...message, event: { ...message.event, state: normalizeState(message.event.state) } } as Messages[K];
      return value;
    }
  }
  return value;
}

export function parseSceneMessage<K extends keyof Messages>(kind: K, raw: unknown): Messages[K] {
  const value = parseProtocolMessage<Messages[K]>(schemas[kind], raw, maxMessageBytes, `scene ${kind}`, value => normalizeMessage(kind, value));
  switch (kind) {
    case 'bootstrap': {
      const message = value as SceneBootstrap;
      requireValue(message.protocol_version === 1 && /^[a-f0-9]{64}$/.test(message.package_digest), 'bootstrap');
      bounded(message.session_id, 128, 'session_id');
      bounded(message.scene_id, 512, 'scene_id');
      requireValue(message.capabilities.length <= 7 && new Set(message.capabilities).size === message.capabilities.length, 'capabilities');
      state(message.state); environment(message.environment); validateSceneSettingsValues(message.settings.values);
      break;
    }
    case 'request': {
      const message = value as SceneRequest;
      bounded(message.session_id, 128, 'session_id');
      requireValue(message.request_id > 0, 'request_id');
      if (message.track_id !== null) bounded(message.track_id, 1024, 'track_id');
      const command = message.command;
      if (command.kind === 'read_lyrics' || command.kind === 'read_queue') {
        bounded(command.version, 128, 'version');
        requireValue(command.limit > 0 && command.limit <= maxRange && command.offset + command.limit <= 0xffffffff, 'range');
      }
      if (command.kind === 'resolve_resource') bounded(command.handle, 256, 'handle');
      if (command.kind === 'update_settings') validateSceneSettingsValues(command.values);
      if (command.kind === 'playback') {
        const operation = command.operation;
        if (operation.kind === 'seek') nonnegative(operation.position_ms, 'position_ms');
        if (operation.kind === 'start_queue_item') { bounded(operation.item_id, 1024, 'item_id'); bounded(operation.queue_version, 128, 'queue_version'); }
      }
      break;
    }
    case 'response': {
      const message = value as SceneResponse;
      bounded(message.session_id, 128, 'session_id');
      requireValue(message.request_id > 0, 'request_id');
      const result = message.result;
      if (result.kind === 'lyrics' || result.kind === 'queue') {
        bounded(result.version, 128, 'version');
        const count = result.kind === 'lyrics' ? result.lines.length : result.items.length;
        requireValue(result.revision > 0 && count <= maxRange && result.offset <= result.total && result.offset + count <= result.total, 'range');
        if (result.kind === 'lyrics') result.lines.forEach(line);
        else result.items.forEach(item => { bounded(item.item_id, 1024, 'item_id'); track(item.track); });
      }
      if (result.kind === 'resource') {
        bounded(result.handle, 256, 'handle');
        requireValue(result.source.startsWith('asset:/') && result.source.slice(7).length > 0 && !/[\\:%\u0000-\u001f\u007f-\u009f?#]/.test(result.source.slice(7)) && result.source.slice(7).split('/').every(part => part !== '' && part !== '.' && part !== '..'), 'resource.source');
      }
      if (result.kind === 'settings') validateSceneSettingsValues(result.settings.values);
      if (result.kind === 'error') bounded(result.error.message, 4096, 'error.message');
      break;
    }
    case 'event': {
      const message = value as SceneEvent;
      bounded(message.session_id, 128, 'session_id');
      if (message.event.kind === 'state') state(message.event.state);
      if (message.event.kind === 'environment') environment(message.event.environment);
      if (message.event.kind === 'settings') validateSceneSettingsValues(message.event.settings.values);
      break;
    }
  }
  return value;
}
