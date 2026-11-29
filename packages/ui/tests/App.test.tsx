import { test, expect, open } from 'nsh/test';
import { bootstrap } from './fixtures';

const channel = 'crafyx.extension.page';
const event = 'crafyx.extension.page.event';
function host(snapshot = bootstrap()) {
  return { params: snapshot, handlers: { [channel]: (request: any) => ({
    page_id: request.page_id, request_id: request.request_id,
    result: request.command.kind === 'refresh'
      ? { kind: 'snapshot', environment: { ...snapshot.environment, revision: 2, locale: 'zh-CN' }, configuration: { ...snapshot.configuration, sequence: 2, revision: 'rev-2' } }
      : request.command.kind === 'commit'
      ? { kind: 'state', state: { ...snapshot.configuration, sequence: 3, revision: 'rev-3', display_name: request.command.draft.display_name, phase: { kind: 'committed', receipt: { operation_id: 'save-1', revision: 'rev-3' } } } }
      : { kind: 'accepted' },
  }) } };
}

test('handshake obtains current environment and configuration before update', async () => {
  const app = await open('./App.tsx', { host: host() });
  await app.press('Save');
  expect(app.shows('saved')).toBe(true);
  expect(app.shows('locale zh-CN')).toBe(true);
  expect(app.shows('name Changed')).toBe(true);
  expect((app.host.calls()[1].data as any).command.expected_revision).toBe('rev-2');
});

test('environment events preserve local draft and ignore old page/revision', async () => {
  const fixture = bootstrap();
  const app = await open('./App.tsx', { host: host(fixture) });
  await app.press('Dirty');
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'environment', environment: { ...fixture.environment, revision: 3, locale: 'fr' } } });
  expect(app.shows('locale fr')).toBe(true);
  expect(app.shows('dirty')).toBe(true);
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'environment', environment: { ...fixture.environment, revision: 1, locale: 'old' } } });
  await app.host.send(event, { page_id: 'page-b', event: { kind: 'environment', environment: { ...fixture.environment, revision: 4, locale: 'other' } } });
  expect(app.shows('locale fr')).toBe(true);
});

test('dispose detaches and prevents further mutation calls', async () => {
  const app = await open('./App.tsx', { host: host() });
  await app.press('Dispose');
  await app.press('Save');
  expect(app.shows('disposed')).toBe(true);
  expect(app.host.calls().some(call => (call.data as any).command.kind === 'detach')).toBe(true);
  expect(app.host.calls().some(call => (call.data as any).command.kind === 'commit')).toBe(false);
});

test('unconfirmed mutation reports outcome unknown', async () => {
  const connected = host();
  const handler = connected.handlers[channel];
  connected.handlers[channel] = (request: any) => {
    if (request.command.kind === 'commit') throw new Error('connection lost');
    return handler(request);
  };
  const app = await open('./App.tsx', { host: connected });
  await app.press('Save');
  expect(app.host.calls().filter(call => (call.data as any).command.kind === 'commit').length).toBe(1);
  expect(app.shows('locale zh-CN')).toBe(true);
  expect(app.shows('outcome_unknown')).toBe(true);
  expect(app.shows('saved')).toBe(false);
});


test('accepted is not a configuration commit', async () => {
  const connected = host();
  const handler = connected.handlers[channel];
  connected.handlers[channel] = request => request.command.kind === 'commit'
    ? { page_id: request.page_id, request_id: request.request_id, result: { kind: 'accepted' } }
    : handler(request);
  const app = await open('./App.tsx', { host: connected });
  await app.press('Save');
  expect(app.shows('protocol')).toBe(true);
  expect(app.shows('saved')).toBe(false);
});

test('malformed event closes the channel before another write', async () => {
  const app = await open('./App.tsx', { host: host() });
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'configuration', state: { revision: 12 } } });
  await app.press('Save');
  expect(app.shows('error protocol')).toBe(true);
  expect(app.host.calls().some(call => (call.data as any).command.kind === 'commit')).toBe(false);
});

test('failed handshake prevents configuration commands', async () => {
  const connected = host();
  connected.handlers[channel] = request => ({ page_id: request.page_id, request_id: request.request_id, result: { kind: 'accepted' } });
  const app = await open('./App.tsx', { host: connected });
  await app.press('Save');
  expect(app.shows('protocol')).toBe(true);
  expect(app.host.calls().some(call => (call.data as any).command.kind === 'commit')).toBe(false);
});

test('published actions run only while their page is active', async () => {
  const app = await open('./App.tsx', { host: host() });
  await app.press('Actions');
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'action', actions_revision: 1, action_id: 'save' } });
  expect(app.shows('action ran 1')).toBe(true);
  await app.press('Dispose');
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'action', actions_revision: 1, action_id: 'save' } });
  expect(app.shows('disposed')).toBe(true);
});

test('older configuration response cannot replace a newer event', async () => {
  const fixture = bootstrap();
  const app = await open('./App.tsx', { host: host(fixture) });
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'configuration', state: { ...fixture.configuration, sequence: 20, revision: 'rev-20', display_name: 'Newer' } } });
  await app.press('Save');
  expect(app.shows('name Newer')).toBe(true);
  const update = app.host.calls().find(call => (call.data as any).command.kind === 'commit');
  expect((update?.data as any).command.expected_revision).toBe('rev-20');
});


test('owner unmount detaches the configuration session', async () => {
  const app = await open('./App.tsx', { host: host() });
  await app.press('Unmount');
  expect(app.shows('unmounted')).toBe(true);
  expect(app.host.calls().filter(call => (call.data as any).command.kind === 'detach').length).toBe(1);
});


test('an old action generation never invokes a new callback with the same id', async () => {
  const app = await open('./App.tsx', { host: host() });
  await app.press('Actions');
  await app.press('Actions');
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'action', actions_revision: 1, action_id: 'save' } });
  expect(app.shows('actions ready')).toBe(true);
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'action', actions_revision: 2, action_id: 'save' } });
  expect(app.shows('action ran 2')).toBe(true);
});


test('environment updates preserve author tokens and recover after an invalid theme', async () => {
  const fixture = bootstrap();
  const app = await open('./App.tsx', { host: host(fixture) });
  expect(app.shows('author #123456ff')).toBe(true);
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'environment', environment: { ...fixture.environment, revision: 3, color_scheme: 'dark', theme: { background: '#zz' } } } });
  expect(app.shows('theme error')).toBe(true);
  expect(app.shows('author #123456ff')).toBe(true);
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'environment', environment: { ...fixture.environment, revision: 4, color_scheme: 'dark', theme: { background: '#222222' } } } });
  expect(app.shows('theme ready')).toBe(true);
  expect(app.shows('author #654321ff')).toBe(true);
  expect(app.shows('background #222222ff')).toBe(true);
});


test('disposing an enqueued write prevents it reaching the host', async () => {
  const app = await open('./App.tsx', { host: host() });
  await app.press('Save then dispose');
  expect(app.shows('disposed')).toBe(true);
  expect(app.host.calls().some(call => (call.data as any).command.kind === 'commit')).toBe(false);
});


for (const label of ['Null', 'Array', 'Undefined', 'Infinity', 'Sparse', 'Getter', 'Cycle', 'Oversized']) {
  test(`invalid JSON ${label} never reaches the configuration host`, async () => {
    const app = await open('./Validation.tsx', { host: host() });
    await app.press(label);
    expect(app.shows('rejected')).toBe(true);
    expect(app.host.calls().some(call => (call.data as any).command.kind === 'commit')).toBe(false);
  });
}
