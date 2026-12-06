import { cleanup, host, signal, type Accessor } from 'nsh';
import type { PageEnvironment } from '../configuration';
import type { CloseReason } from '../internal/generated/CloseReason';
import type { PageErrorCode } from '../internal/generated/PageErrorCode';
import type { UiSurfaceCommand } from '../internal/generated/UiSurfaceCommand';
import type { UiSurfaceResult } from '../internal/generated/UiSurfaceResult';
import { channel, eventName, protocolVersion } from '../internal/generated/constants';
import { parseMessage } from '../internal/validate';

export type UiSurfaceCloseReason = CloseReason;

export class UiSurfaceError extends Error {
  constructor(
    public readonly code: PageErrorCode | 'protocol' | 'disposed',
    message: string,
    public readonly fields: Readonly<Record<string, string>> = {},
    public readonly operationId: string | null = null,
  ) { super(message); this.name = 'UiSurfaceError'; }
}

export interface UiSurface {
  readonly ready: Promise<void>;
  readonly environment: Accessor<PageEnvironment>;
  readonly closed: Accessor<UiSurfaceCloseReason | null>;
  readonly error: Accessor<UiSurfaceError | null>;
  requestClose(): Promise<void>;
  dispose(): void;
}

export function connectUiSurface(): UiSurface {
  const initial = parseMessage('surface-bootstrap', host.params);
  if (initial.protocol_version !== protocolVersion || !/^[a-f0-9]{64}$/.test(initial.package_digest)) throw new UiSurfaceError('protocol', 'Unsupported or invalid UI surface bootstrap');
  const environment = signal<PageEnvironment>(initial.environment);
  const closed = signal<UiSurfaceCloseReason | null>(null);
  const error = signal<UiSurfaceError | null>(null);
  const pending = new Map<number, (cause: UiSurfaceError) => void>();
  let nextId = 0;
  let active = true;
  let unsubscribe = () => {};
  const applyEnvironment = (next: PageEnvironment) => {
    if (next.revision > environment().revision) environment.set(next);
  };
  const stop = (cause: UiSurfaceError) => {
    if (!active) return;
    active = false;
    unsubscribe();
    for (const reject of pending.values()) reject(cause);
    pending.clear();
  };
  const close = (reason: UiSurfaceCloseReason) => {
    closed.set(reason);
    stop(new UiSurfaceError('disposed', `UI surface closed: ${reason}`));
  };
  const fail = (cause: unknown) => {
    const failure = cause instanceof UiSurfaceError ? cause : new UiSurfaceError('protocol', cause instanceof Error ? cause.message : 'Invalid UI surface message');
    error.set(failure);
    if (failure.code === 'protocol') stop(failure);
    return failure;
  };

  unsubscribe = host.on<unknown>(eventName, raw => {
    if (!active) return;
    try {
      const pageId = raw !== null && typeof raw === 'object' ? Object.getOwnPropertyDescriptor(raw, 'page_id') : undefined;
      if (pageId && 'value' in pageId && typeof pageId.value === 'string' && pageId.value !== initial.page_id) return;
      const message = parseMessage('surface-event', raw);
      if (message.event.kind === 'environment') applyEnvironment(message.event.environment);
      else close(message.event.reason);
    } catch (cause) { fail(cause); }
  });
  if (!active) unsubscribe();

  const call = (command: UiSurfaceCommand): Promise<UiSurfaceResult> => {
    if (!active) return Promise.reject(new UiSurfaceError('disposed', 'UI surface is closed'));
    if (nextId === 0xffffffff) return Promise.reject(fail(new UiSurfaceError('protocol', 'UI surface request sequence exhausted')));
    const requestId = ++nextId;
    const request = parseMessage('surface-request', { page_id: initial.page_id, request_id: requestId, command });
    return new Promise((resolve, reject) => {
      pending.set(requestId, reject);
      Promise.resolve().then(() => active && pending.has(requestId) ? host.call<unknown>(channel, request, { timeout: 30000 }) : undefined).then(raw => {
        if (!pending.delete(requestId) || !active) return;
        try {
          const response = parseMessage('surface-response', raw);
          if (response.page_id !== initial.page_id || response.request_id !== requestId) throw new UiSurfaceError('protocol', 'Host response belongs to another UI surface request');
          const result = response.result;
          if (result.kind === 'error') throw new UiSurfaceError(result.error.code, result.error.message, result.error.fields, result.error.operation_id);
          if (result.kind === 'snapshot') applyEnvironment(result.environment);
          if (result.kind === 'closed') close(result.reason);
          error.set(null);
          resolve(result);
        } catch (cause) { reject(fail(cause)); }
      }, () => {
        if (!pending.delete(requestId) || !active) return;
        reject(fail(new UiSurfaceError('outcome_unknown', 'The host did not confirm the UI surface request')));
      });
    });
  };

  const ready = call({ kind: 'refresh' }).then(result => {
    if (result.kind !== 'snapshot') throw new UiSurfaceError('protocol', 'Host refresh must return a UI surface environment snapshot');
  }).catch(cause => {
    const failure = closed() === null ? fail(cause) : cause;
    stop(failure);
    throw failure;
  });
  const dispose = () => {
    if (!active) return;
    if (nextId < 0xffffffff) {
      const detach = parseMessage('surface-request', { page_id: initial.page_id, request_id: ++nextId, command: { kind: 'detach' } });
      Promise.resolve().then(() => host.call(channel, detach, { timeout: 5000 })).catch(() => console.warn('The host did not acknowledge UI surface detachment; it must clean up when the surface closes.'));
    }
    stop(new UiSurfaceError('disposed', 'UI surface was disposed'));
  };
  cleanup(dispose);
  return {
    ready, environment, closed, error,
    async requestClose() {
      await ready;
      const result = await call({ kind: 'request_close' });
      if (result.kind !== 'accepted' && result.kind !== 'closed') throw fail(new UiSurfaceError('protocol', 'Host close request must be accepted or closed'));
    },
    dispose,
  };
}

export function defineUiSurface<T>(render: (surface: UiSurface) => T): () => T {
  return () => render(connectUiSurface());
}
