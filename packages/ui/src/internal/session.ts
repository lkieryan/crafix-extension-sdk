import { host, signal, type Accessor } from 'nsh';
import type { PageCommand } from './generated/PageCommand';
import type { PageEnvironment } from './generated/PageEnvironment';
import type { ConfigurationState } from './generated/ConfigurationState';
import type { PageResult } from './generated/PageResult';
import type { PageErrorCode } from './generated/PageErrorCode';
import { parseMessage } from './validate';
import type { ReadonlySnapshot } from './snapshot';

import { channel, eventName, protocolVersion } from './generated/constants';

export class ConfigurationError extends Error {
  constructor(
    public readonly code: PageErrorCode | 'protocol' | 'disposed',
    message: string,
    public readonly fields: Readonly<Record<string, string>> = {},
    public readonly operationId: string | null = null,
  ) { super(message); this.name = 'ConfigurationError'; }
}

export interface Session {
  readonly environment: Accessor<PageEnvironment>;
  readonly configuration: Accessor<ConfigurationState>;
  readonly error: Accessor<ConfigurationError | null>;
  readonly ready: Promise<void>;
  call(command: ReadonlySnapshot<PageCommand>): Promise<PageResult>;
  isActive(): boolean;
  report(error: ConfigurationError): void;
  action(handler: (revision: number, id: string) => void): void;
  dispose(): void;
}

export function createSession(): Session {
  const initial = parseMessage('bootstrap', host.params);
  if (initial.protocol_version !== protocolVersion || !initial.page_id || !/^[a-f0-9]{64}$/.test(initial.package_digest)) throw new ConfigurationError('protocol', 'Unsupported or invalid page bootstrap');
  const environment = signal<PageEnvironment>(initial.environment);
  const configuration = signal<ConfigurationState>(initial.configuration);
  const error = signal<ConfigurationError | null>(null);
  const pending = new Map<number, (error: ConfigurationError) => void>();
  let nextId = 0;
  let active = true;
  let actionHandler: ((revision: number, id: string) => void) | undefined;
  const applyEnvironment = (next: PageEnvironment) => {
    if (next.revision > environment().revision) environment.set(next);
  };
  const applyState = (next: ConfigurationState) => {
    if (next.sequence > configuration().sequence) configuration.set(next);
  };
  const stop = (cause: ConfigurationError) => {
    if (!active) return;
    active = false;
    unsubscribe();
    actionHandler = undefined;
    for (const reject of pending.values()) reject(cause);
    pending.clear();
  };
  let unsubscribe = () => {};
  unsubscribe = host.on<unknown>(eventName, raw => {
    if (!active) return;
    try {
      const message = parseMessage('event', raw);
      if (message.page_id !== initial.page_id) return;
      switch (message.event.kind) {
        case 'environment': applyEnvironment(message.event.environment); break;
        case 'configuration': applyState(message.event.state); break;
        case 'action': actionHandler?.(message.event.actions_revision, message.event.action_id); break;
        case 'closed': close(message.event.reason); break;
      }
    } catch (cause) {
      const failure = new ConfigurationError('protocol', cause instanceof Error ? cause.message : 'Invalid host event');
      error.set(failure); stop(failure);
    }
  });

  function close(reason: Extract<PageResult, { kind: 'closed' }>['reason']) {
    stop(new ConfigurationError('disposed', `Page closed: ${reason}`));
    const previous = configuration();
    configuration.set(Object.freeze({ ...previous, phase: Object.freeze({ kind: 'closed' as const, reason }) }));
  }

  const call = (command: ReadonlySnapshot<PageCommand>): Promise<PageResult> => {
    if (!active) return Promise.reject(new ConfigurationError('disposed', 'Configuration page is closed'));
    if (nextId === 0xffffffff) return Promise.reject(new ConfigurationError('protocol', 'Page request sequence exhausted'));
    const requestId = ++nextId;
    const request = parseMessage('request', { page_id: initial.page_id, request_id: requestId, command });
    return new Promise<PageResult>((resolve, reject) => {
      pending.set(requestId, reject);
      Promise.resolve().then(() => active && pending.has(requestId) ? host.call<unknown>(channel, request, { timeout: 30000 }) : undefined).then(raw => {
        if (!pending.delete(requestId) || !active) return;
        try {
          const response = parseMessage('response', raw);
          if (response.page_id !== initial.page_id || response.request_id !== requestId) throw new ConfigurationError('protocol', 'Host response belongs to another page request');
          const result = response.result;
          if (result.kind === 'error') throw new ConfigurationError(result.error.code, result.error.message, result.error.fields, result.error.operation_id);
          if (result.kind === 'state') applyState(result.state);
          if (result.kind === 'snapshot') { applyEnvironment(result.environment); applyState(result.configuration); }
          if (result.kind === 'closed') close(result.reason);
          error.set(null); resolve(result);
        } catch (cause) {
          const failure = cause instanceof ConfigurationError ? cause : new ConfigurationError('protocol', cause instanceof Error ? cause.message : 'Invalid host response');
          error.set(failure); reject(failure);
        }
      }, () => {
        if (!pending.delete(requestId) || !active) return;
        const failure = new ConfigurationError('outcome_unknown', 'The host did not confirm the operation. Refresh its state before submitting again.');
        error.set(failure); reject(failure);
      });
    });
  };
  const ready = call({ kind: 'refresh' }).then(result => {
    if (result.kind !== 'snapshot') throw new ConfigurationError('protocol', 'Host refresh must return a complete page snapshot');
  }).catch(cause => {
    const failure = cause instanceof ConfigurationError ? cause : new ConfigurationError('protocol', 'Page handshake failed');
    error.set(failure); stop(failure); throw failure;
  });
  if (!active) unsubscribe();
  return {
    environment, configuration, error, ready, call,
    isActive: () => active,
    report: cause => error.set(cause),
    action(handler) { actionHandler = handler; },
    dispose() {
      if (!active) return;
      if (nextId < 0xffffffff) {
        const detach = parseMessage('request', { page_id: initial.page_id, request_id: ++nextId, command: { kind: 'detach' } });
        Promise.resolve().then(() => host.call(channel, detach, { timeout: 5000 })).catch(() => console.warn('The host did not acknowledge page detachment; it must clean up when the surface closes.'));
      }
      stop(new ConfigurationError('disposed', 'Configuration page was disposed; pending operations may still have committed'));
    },
  };
}
