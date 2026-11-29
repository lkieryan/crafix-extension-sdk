import { cleanup, type Accessor } from 'nsh';
import { createSession, ConfigurationError } from '../internal/session';
import type { PageEnvironment as EnvironmentData } from '../internal/generated/PageEnvironment';
import type { ConfigurationState as ConfigurationData } from '../internal/generated/ConfigurationState';
import type { PageAction } from '../internal/generated/PageAction';
import type { JsonValue } from '../internal/generated/serde_json/JsonValue';

export { ConfigurationError };
import type { ReadonlySnapshot } from '../internal/snapshot';
export type PageEnvironment = ReadonlySnapshot<EnvironmentData>;
export type ConfigurationState = ReadonlySnapshot<ConfigurationData>;

export type ConfigurationAction = Readonly<PageAction> & { run(): void | Promise<void> };
export type ConfigurationDraft = {
  displayName: string;
  enabled: boolean;
  publicConfig: Readonly<Record<string, ReadonlySnapshot<JsonValue>>>;
};

function wireDraft(draft: ConfigurationDraft) {
  return { display_name: draft.displayName, enabled: draft.enabled, public_config: draft.publicConfig };
}

export interface ConfigurationPage {
  readonly ready: Promise<void>;
  readonly environment: Accessor<PageEnvironment>;
  readonly state: Accessor<ConfigurationState>;
  readonly error: Accessor<ConfigurationError | null>;
  readonly configuration: {
    refresh(): Promise<void>;
    commit(draft: ConfigurationDraft): Promise<ConfigurationState>;
    authorize(draft: ConfigurationDraft): Promise<void>;
    submit(input: ReadonlySnapshot<JsonValue>): Promise<void>;
    cancelAuthorization(): Promise<void>;
    openAuthorization(): Promise<void>;
  };
  setActions(actions: readonly ConfigurationAction[]): Promise<void>;
  setDirty(dirty: boolean): Promise<void>;
  requestClose(): Promise<void>;
  dispose(): void;
}

export function connectConfigurationPage(): ConfigurationPage {
  const session = createSession();
  let actions = { revision: 0, items: new Map<string, ConfigurationAction>() };
  let nextActionRevision = 0;
  session.action((revision, id) => {
    const action = revision === actions.revision ? actions.items.get(id) : undefined;
    if (action?.enabled) Promise.resolve().then(() => { if (session.isActive() && actions.revision === revision && actions.items.get(id) === action) return action.run(); }).catch(cause => {
      session.report(cause instanceof ConfigurationError ? cause : new ConfigurationError('internal', cause instanceof Error ? cause.message : 'Page action failed'));
    });
  });
  cleanup(() => session.dispose());
  let publishingActions = false;
  const revision = () => session.configuration().revision;
  const send = async (command: () => Parameters<typeof session.call>[0], allowed: readonly string[]) => {
    await session.ready;
    const result = await session.call(command());
    if (!allowed.includes(result.kind)) throw new ConfigurationError('protocol', 'Unexpected host result for configuration operation');
    return result;
  };
  return {
    ready: session.ready, environment: session.environment, state: session.configuration, error: session.error,
    configuration: {
      refresh: async () => { await send(() => ({ kind: 'refresh' }), ['snapshot']); },
      commit: async draft => {
        const result = await send(() => ({ kind: 'commit', expected_revision: revision(), draft: wireDraft(draft) }), ['state']);
        if (result.kind !== 'state' || result.state.phase.kind !== 'committed') throw new ConfigurationError('outcome_unknown', 'The host has not confirmed the configuration commit');
        return result.state;
      },
      authorize: async draft => { await send(() => ({ kind: 'authorize', expected_revision: revision(), draft: wireDraft(draft) }), ['state']); },
      submit: async input => { await send(() => ({ kind: 'submit', expected_revision: revision(), input }), ['state']); },
      cancelAuthorization: async () => { await send(() => ({ kind: 'cancel_authorization', expected_revision: revision() }), ['state']); },
      openAuthorization: async () => { await send(() => ({ kind: 'open_authorization' }), ['accepted']); },
    },
    async setActions(next) {
      const ids = new Set(next.map(action => action.id));
      if (ids.size !== next.length || next.length > 8 || next.some(action => !action.id || !action.label)) throw new ConfigurationError('invalid_input', 'Actions need unique identifiers and labels; at most eight actions are allowed');
      if (publishingActions) throw new ConfigurationError('busy', 'Another action update is pending');
      if (nextActionRevision === 0xffffffff) throw new ConfigurationError('protocol', 'Action sequence exhausted');
      publishingActions = true;
      const previous = actions;
      const published = { revision: ++nextActionRevision, items: new Map(next.map(action => [action.id, { ...action }])) };
      actions = published;
      try {
        await send(() => ({ kind: 'set_actions', actions_revision: published.revision, actions: [...published.items.values()].map(({ id, label, icon, enabled, primary }) => ({ id, label, ...(icon !== undefined && { icon }), enabled, primary })) }), ['accepted']);
      } catch (cause) {
        actions = previous;
        throw cause;
      } finally { publishingActions = false; }
    },
    setDirty: async dirty => { await send(() => ({ kind: 'set_dirty', dirty }), ['accepted']); },
    requestClose: async () => { await send(() => ({ kind: 'request_close' }), ['closed', 'accepted']); },
    dispose() { actions.items.clear(); session.dispose(); },
  };
}

export function defineConfigurationPage<T>(render: (page: ConfigurationPage) => T): () => T {
  return () => {
    const page = connectConfigurationPage();
    cleanup(() => page.dispose());
    return render(page);
  };
}
