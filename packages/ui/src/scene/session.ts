import { host, signal, type Accessor } from 'nsh';
import { channel, eventName } from '../internal/generated/scene/constants';
import type { SceneCommand } from '../internal/generated/scene/SceneCommand';
import type { SceneState } from '../internal/generated/scene/SceneState';
import type { SceneEnvironment } from '../internal/generated/scene/SceneEnvironment';
import type { SceneSettings } from '../internal/generated/scene/SceneSettings';
import type { SceneResult } from '../internal/generated/scene/SceneResult';
import type { SceneErrorCode } from '../internal/generated/scene/SceneErrorCode';
import type { SceneCapability } from '../internal/generated/scene/SceneCapability';
import type { ReadonlySnapshot } from '../internal/snapshot';
import { parseSceneMessage } from './protocol';

export class SceneError extends Error {
  constructor(public readonly code: SceneErrorCode | 'protocol' | 'disposed', message: string) { super(message); this.name = 'SceneError'; }
}

type Pending = { command: ReadonlySnapshot<SceneCommand>; track: string | null; reject(error: SceneError): void };
const requiredCapability = (command: ReadonlySnapshot<SceneCommand>): SceneCapability | null => {
  switch (command.kind) {
    case 'read_lyrics': return 'lyrics_read';
    case 'read_queue': return 'queue_read';
    case 'resolve_resource': return 'resource_read';
    case 'playback': return 'playback_control';
    case 'update_settings': return 'settings_write';
    default: return null;
  }
};

export interface SceneSession {
  readonly state: Accessor<SceneState>;
  readonly environment: Accessor<SceneEnvironment>;
  readonly settings: Accessor<SceneSettings>;
  readonly error: Accessor<SceneError | null>;
  readonly capabilities: readonly SceneCapability[];
  call(command: ReadonlySnapshot<SceneCommand>): Promise<SceneResult>;
  monotonicMs(): number;
  dispose(): void;
}

export function createSceneSession(): SceneSession {
  const initial = parseSceneMessage('bootstrap', host.params);
  const state = signal(initial.state);
  const environment = signal(initial.environment);
  const settings = signal(initial.settings);
  const error = signal<SceneError | null>(null);
  const pending = new Map<number, Pending>();
  let sequence = 0;
  let active = true;
  let localAnchor = performance.now();
  let hostAnchor = initial.environment.monotonic_ms;
  let unsubscribe = () => {};
  const identity = () => state().track?.identity ?? null;
  const stop = (failure: SceneError) => {
    if (!active) return;
    active = false; unsubscribe();
    for (const entry of pending.values()) entry.reject(failure);
    pending.clear();
  };
  const stale = (entry: Pending) => {
    if (entry.command.kind === 'update_settings' || entry.command.kind === 'detach') return false;
    if (entry.track !== identity()) return true;
    if (entry.command.kind === 'read_lyrics') return entry.command.version !== state().lyrics.version;
    if (entry.command.kind === 'read_queue') return entry.command.version !== state().queue.version;
    if (entry.command.kind === 'playback' && entry.command.operation.kind === 'start_queue_item') return entry.command.operation.queue_version !== state().queue.version;
    return false;
  };
  unsubscribe = host.on<unknown>(eventName, raw => {
    if (!active) return;
    const eventSession = raw !== null && typeof raw === 'object' ? Object.getOwnPropertyDescriptor(raw, 'session_id')?.value : undefined;
    if (typeof eventSession === 'string' && eventSession !== initial.session_id) return;
    try {
      const message = parseSceneMessage('event', raw);
      if (message.session_id !== initial.session_id) return;
      const event = message.event;
      if (event.kind === 'closed') {
        const failure = new SceneError('disposed', `Scene session closed: ${event.reason}`);
        error.set(failure); stop(failure); return;
      }
      if (event.kind === 'environment' && event.environment.revision > environment().revision) {
        hostAnchor = event.environment.monotonic_ms; localAnchor = performance.now();
        environment.set(event.environment);
      }
      if (event.kind === 'settings' && event.settings.revision > settings().revision) settings.set(event.settings);
      if (event.kind !== 'state' || event.state.revision <= state().revision) return;
      state.set(event.state);
      for (const [id, entry] of pending) {
        if (!stale(entry)) continue;
        pending.delete(id); entry.reject(new SceneError('conflict', 'Scene data changed before the operation completed'));
      }
    } catch (cause) {
      const failure = new SceneError('protocol', cause instanceof Error ? cause.message : 'Invalid scene event');
      error.set(failure); stop(failure);
    }
  });
  if (!active) unsubscribe();

  const call = (input: ReadonlySnapshot<SceneCommand>): Promise<SceneResult> => {
    if (!active) return Promise.reject(new SceneError('disposed', 'Scene session is closed'));
    if (pending.size >= 64) return Promise.reject(new SceneError('busy', 'Too many scene requests are pending'));
    if (sequence === 0xffffffff) return Promise.reject(new SceneError('protocol', 'Scene request sequence exhausted'));
    const capability = requiredCapability(input);
    if (capability !== null && !initial.capabilities.includes(capability)) return Promise.reject(new SceneError('unauthorized', 'Scene capability was not granted'));
    if (input.kind === 'playback' && !state().capabilities.includes(input.operation.kind)) return Promise.reject(new SceneError('unsupported', 'Playback operation is unavailable for the current track'));
    const request = parseSceneMessage('request', { session_id: initial.session_id, request_id: ++sequence, snapshot_revision: state().revision, track_id: identity(), command: input });
    const command = request.command;
    return new Promise<SceneResult>((resolve, reject) => {
      pending.set(request.request_id, { command, track: request.track_id, reject });
      Promise.resolve().then(() => active && pending.has(request.request_id) ? host.call<unknown>(channel, request, { timeout: 30000 }) : undefined).then(raw => {
        const entry = pending.get(request.request_id);
        if (!entry || !active) return;
        pending.delete(request.request_id);
        try {
          const response = parseSceneMessage('response', raw);
          if (response.session_id !== initial.session_id || response.request_id !== request.request_id) throw new SceneError('protocol', 'Scene response belongs to another request');
          if (stale(entry)) throw new SceneError('conflict', 'Scene data changed before the response arrived');
          const result = response.result;
          if (result.kind === 'error') throw new SceneError(result.error.code, result.error.message);
          if (command.kind === 'read_lyrics' || command.kind === 'read_queue') {
            const expectedKind = command.kind === 'read_lyrics' ? 'lyrics' : 'queue';
            if (result.kind !== expectedKind || (result.kind !== 'lyrics' && result.kind !== 'queue')) throw new SceneError('protocol', 'Scene range response has the wrong kind');
            const total = result.kind === 'lyrics' ? state().lyrics.total_lines : state().queue.total_items;
            const count = result.kind === 'lyrics' ? result.lines.length : result.items.length;
            if (result.version !== command.version || result.offset !== command.offset || result.total !== total || result.revision < request.snapshot_revision || count > Math.min(command.limit, Math.max(0, total - command.offset)) || count === 0 && command.offset < total) throw new SceneError('protocol', 'Scene range response does not match the requested document');
          } else if (command.kind === 'resolve_resource') {
            if (result.kind !== 'resource' || result.handle !== command.handle) throw new SceneError('protocol', 'Resource response does not match the requested handle');
          } else if (command.kind === 'update_settings') {
            if (result.kind !== 'settings' || result.settings.revision <= command.expected_revision) throw new SceneError('outcome_unknown', 'The host has not confirmed the settings update');
            if (result.settings.revision > settings().revision) settings.set(result.settings);
          } else if (result.kind !== 'accepted') throw new SceneError('protocol', 'Unexpected scene command response');
          error.set(null); resolve(result);
        } catch (cause) {
          const failure = cause instanceof SceneError ? cause : new SceneError('protocol', cause instanceof Error ? cause.message : 'Invalid scene response');
          error.set(failure); reject(failure);
        }
      }, () => {
        if (!pending.delete(request.request_id) || !active) return;
        const failure = new SceneError('outcome_unknown', 'The host did not confirm the scene operation');
        error.set(failure); reject(failure);
      });
    });
  };

  return {
    state, environment, settings, error, capabilities: initial.capabilities, call,
    monotonicMs: () => hostAnchor + Math.max(0, performance.now() - localAnchor),
    dispose() {
      if (!active) return;
      if (sequence < 0xffffffff) {
        const request = parseSceneMessage('request', { session_id: initial.session_id, request_id: ++sequence, snapshot_revision: state().revision, track_id: identity(), command: { kind: 'detach' } });
        Promise.resolve().then(() => host.call(channel, request, { timeout: 5000 })).catch(() => console.warn('Scene detachment was not acknowledged; the host must release the closed session'));
      }
      stop(new SceneError('disposed', 'Scene session was disposed'));
    },
  };
}
