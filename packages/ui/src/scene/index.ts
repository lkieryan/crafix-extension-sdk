import { cleanup, effect, signal, type Accessor } from 'nsh';
import { maxRange } from '../internal/generated/scene/constants';
import type { ReadonlySnapshot } from '../internal/snapshot';
import type { SceneState as State } from '../internal/generated/scene/SceneState';
import type { SceneEnvironment as Environment } from '../internal/generated/scene/SceneEnvironment';
import type { SceneSettings as Settings } from '../internal/generated/scene/SceneSettings';
import type { SceneLyricsLine as LyricsLine } from '../internal/generated/scene/SceneLyricsLine';
import type { SceneQueueItem as QueueItem } from '../internal/generated/scene/SceneQueueItem';
import type { ScenePlaybackOperation } from '../internal/generated/scene/ScenePlaybackOperation';
import type { ScenePlaybackMode } from '../internal/generated/scene/ScenePlaybackMode';
import type { SceneCapability } from '../internal/generated/scene/SceneCapability';
import type { JsonValue } from '../internal/generated/scene/serde_json/JsonValue';
import { createSceneSession, SceneError } from './session';

export { SceneError };
export { parseSceneMessage, maxSceneMessageBytes, maxSceneSettingsBytes, sceneMessageUtf8Size, validateSceneSettingsValues } from './protocol';
export type { SceneCapability, ScenePlaybackMode };
export type SceneState = ReadonlySnapshot<State>;
export type SceneEnvironment = ReadonlySnapshot<Environment>;
export type SceneSettings = ReadonlySnapshot<Settings>;
export type SceneLyricsLine = ReadonlySnapshot<LyricsLine>;
export type SceneQueueItem = ReadonlySnapshot<QueueItem>;
export type { SceneLyricsWord } from '../internal/generated/scene/SceneLyricsWord';
export type { SceneTrack } from '../internal/generated/scene/SceneTrack';
export type { ScenePlaybackAction } from '../internal/generated/scene/ScenePlaybackAction';
export type { SceneBootstrap } from '../internal/generated/scene/SceneBootstrap';
export type { SceneRequest } from '../internal/generated/scene/SceneRequest';
export type { SceneResponse } from '../internal/generated/scene/SceneResponse';
export type { SceneResult } from '../internal/generated/scene/SceneResult';
export type { SceneEvent } from '../internal/generated/scene/SceneEvent';
export type { SceneCommand } from '../internal/generated/scene/SceneCommand';
export type { SceneErrorCode } from '../internal/generated/scene/SceneErrorCode';
export type { SceneCloseReason } from '../internal/generated/scene/SceneCloseReason';
export type { ScenePlaybackOperation };
export type { SceneError as SceneProtocolError } from '../internal/generated/scene/SceneError';

export interface PlaybackScene {
  readonly state: Accessor<SceneState>;
  readonly environment: Accessor<SceneEnvironment>;
  readonly settings: Accessor<SceneSettings>;
  readonly error: Accessor<SceneError | null>;
  readonly capabilities: readonly SceneCapability[];
  /** Call after the initial data and layout are usable. The host separately confirms a native frame. */
  ready(): Promise<void>;
  readonly lyrics: {
    readRange(offset: number, limit?: number): Promise<readonly SceneLyricsLine[]>;
    readAll(): Promise<readonly SceneLyricsLine[]>;
  };
  readonly queue: {
    readRange(offset: number, limit?: number): Promise<readonly SceneQueueItem[]>;
    readAll(): Promise<readonly SceneQueueItem[]>;
  };
  readonly playback: {
    pause(): Promise<void>;
    resume(): Promise<void>;
    seek(positionMs: number): Promise<void>;
    next(): Promise<void>;
    previous(): Promise<void>;
    setMode(mode: ScenePlaybackMode): Promise<void>;
    toggleFavorite(): Promise<void>;
    startQueueItem(itemId: string): Promise<void>;
  };
  resolveResource(handle: string): Promise<string>;
  updateSettings(values: Readonly<Record<string, ReadonlySnapshot<JsonValue>>>): Promise<SceneSettings>;
  monotonicMs(): number;
  dispose(): void;
}

export function connectPlaybackScene(): PlaybackScene {
  const session = createSceneSession();
  cleanup(() => session.dispose());
  const playback = async (operation: ScenePlaybackOperation) => { await session.call({ kind: 'playback', operation }); };
  const readLyrics = async (offset: number, limit: number, version: string): Promise<readonly SceneLyricsLine[]> => {
    const result = await session.call({ kind: 'read_lyrics', version, offset, limit });
    if (result.kind !== 'lyrics') throw new SceneError('protocol', 'Expected a lyrics range');
    return result.lines;
  };
  const readQueue = async (offset: number, limit: number, version: string): Promise<readonly SceneQueueItem[]> => {
    const result = await session.call({ kind: 'read_queue', version, offset, limit });
    if (result.kind !== 'queue') throw new SceneError('protocol', 'Expected a queue range');
    return result.items;
  };
  return {
    state: session.state, environment: session.environment, settings: session.settings, error: session.error, capabilities: session.capabilities,
    async ready() { await session.call({ kind: 'ready', snapshot_revision: session.state().revision }); },
    lyrics: {
      readRange: (offset, limit = maxRange) => readLyrics(offset, limit, session.state().lyrics.version),
      async readAll() {
        const summary = session.state().lyrics;
        const identity = session.state().track?.identity ?? null;
        const lines: SceneLyricsLine[] = [];
        while (lines.length < summary.total_lines) {
          const page = await readLyrics(lines.length, Math.min(maxRange, summary.total_lines - lines.length), summary.version);
          if ((session.state().track?.identity ?? null) !== identity || session.state().lyrics.version !== summary.version || session.state().lyrics.total_lines !== summary.total_lines) throw new SceneError('conflict', 'Lyrics changed while reading the complete document');
          if (page.length === 0) throw new SceneError('protocol', 'Lyrics range ended before the complete document');
          lines.push(...page);
        }
        return Object.freeze(lines);
      },
    },
    queue: {
      readRange: (offset, limit = maxRange) => readQueue(offset, limit, session.state().queue.version),
      async readAll() {
        const summary = session.state().queue;
        const identity = session.state().track?.identity ?? null;
        const items: SceneQueueItem[] = [];
        while (items.length < summary.total_items) {
          const page = await readQueue(items.length, Math.min(maxRange, summary.total_items - items.length), summary.version);
          if ((session.state().track?.identity ?? null) !== identity || session.state().queue.version !== summary.version || session.state().queue.total_items !== summary.total_items) throw new SceneError('conflict', 'Queue changed while reading the complete document');
          if (page.length === 0) throw new SceneError('protocol', 'Queue range ended before the complete document');
          items.push(...page);
        }
        return Object.freeze(items);
      },
    },
    playback: {
      pause: () => playback({ kind: 'pause' }), resume: () => playback({ kind: 'resume' }),
      seek: position_ms => playback({ kind: 'seek', position_ms }), next: () => playback({ kind: 'next' }), previous: () => playback({ kind: 'previous' }),
      setMode: mode => playback({ kind: 'set_mode', mode }), toggleFavorite: () => playback({ kind: 'toggle_favorite' }),
      startQueueItem: item_id => playback({ kind: 'start_queue_item', item_id, queue_version: session.state().queue.version }),
    },
    async resolveResource(handle) {
      const result = await session.call({ kind: 'resolve_resource', handle });
      if (result.kind !== 'resource') throw new SceneError('protocol', 'Expected a resource source');
      return result.source;
    },
    async updateSettings(values) {
      const result = await session.call({ kind: 'update_settings', expected_revision: session.settings().revision, values });
      if (result.kind !== 'settings') throw new SceneError('protocol', 'Expected saved scene settings');
      return result.settings;
    },
    monotonicMs: session.monotonicMs, dispose: session.dispose,
  };
}

export function definePlaybackScene<T>(render: (scene: PlaybackScene) => T): () => T {
  return () => render(connectPlaybackScene());
}

export function scenePositionAt(state: SceneState, monotonicMs: number): number {
  const elapsed = state.playback.status === 'playing' && Number.isFinite(monotonicMs) ? Math.max(0, monotonicMs - state.playback.anchor_monotonic_ms) * state.playback.rate : 0;
  const position = Math.max(0, state.playback.position_ms + elapsed);
  return state.track?.duration_ms == null ? position : Math.min(state.track.duration_ms, position);
}

/** The frame subscription exists only while the scene is visible and playing. */
export function createSceneClock(scene: PlaybackScene): Accessor<number> {
  const position = signal(scenePositionAt(scene.state(), scene.monotonicMs()));
  effect(() => {
    const state = scene.state();
    const visible = scene.environment().visible;
    position.set(scenePositionAt(state, scene.monotonicMs()));
    if (!visible || state.playback.status !== 'playing') return;
    let frame = 0;
    const tick = () => { position.set(scenePositionAt(state, scene.monotonicMs())); frame = requestAnimationFrame(tick); };
    frame = requestAnimationFrame(tick);
    cleanup(() => cancelAnimationFrame(frame));
  });
  return position;
}

export function activeLyricsLine(lines: readonly SceneLyricsLine[], positionMs: number): number {
  let active = -1;
  for (let index = 0; index < lines.length; index++) {
    const start = lines[index].start_ms;
    if (start !== null && start <= positionMs && (lines[index].end_ms === null || positionMs < lines[index].end_ms!)) active = index;
  }
  return active;
}
