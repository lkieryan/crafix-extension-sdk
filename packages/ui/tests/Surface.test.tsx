import { expect, open, test } from 'nsh/test';
import { bootstrap } from './fixtures';

const channel = 'crafyx.extension.page';
const event = 'crafyx.extension.page.event';
function host() {
  const { configuration, ...snapshot } = bootstrap();
  return { params: snapshot, handlers: { [channel]: (request: any): any => ({
    page_id: request.page_id, request_id: request.request_id,
    result: request.command.kind === 'refresh'
      ? { kind: 'snapshot', environment: { ...snapshot.environment, revision: 2, locale: 'zh-CN' } }
      : { kind: 'accepted' },
  }) } };
}

test('generic surface handshake needs only the shared page environment', async () => {
  const app = await open('./Surface.tsx', { host: host() });
  expect(app.shows('ready')).toBe(true);
  expect(app.shows('locale zh-CN')).toBe(true);
  expect(app.shows('closed none')).toBe(true);
  expect(app.shows('frozen true')).toBe(true);
  expect((app.host.calls()[0].data as any).command.kind).toBe('refresh');
});

test('surface environment updates ignore stale revisions and foreign sessions', async () => {
  const app = await open('./Surface.tsx', { host: host() });
  const environment = bootstrap().environment;
  await app.host.send(event, { page_id: 'page-b', event: { kind: 'configuration', state: bootstrap().configuration } });
  for (const [page_id, revision, locale] of [
    ['page-a', 4, 'fr'], ['page-a', 3, 'old'], ['page-b', 5, 'foreign'],
  ] as const) {
    await app.host.send(event, { page_id, event: { kind: 'environment', environment: { ...environment, revision, locale } } });
  }
  expect(app.shows('locale fr')).toBe(true);
  expect(app.shows('error none')).toBe(true);
});

test('accepted close waits for a host close event and then rejects new requests', async () => {
  const app = await open('./Surface.tsx', { host: host() });
  await app.press('Close');
  expect(app.shows('close accepted')).toBe(true);
  expect(app.shows('closed none')).toBe(true);
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'closed', reason: 'revoked' } });
  expect(app.shows('closed revoked')).toBe(true);
  expect(app.shows('error none')).toBe(true);
  await app.press('Close');
  expect(app.shows('disposed')).toBe(true);
  expect(app.host.calls().filter(call => (call.data as any).command.kind === 'request_close').length).toBe(1);
});

test('a closed response records its reason without sending a detach', async () => {
  const connected = host();
  const handler = connected.handlers[channel];
  connected.handlers[channel] = request => request.command.kind === 'request_close'
    ? { page_id: request.page_id, request_id: request.request_id, result: { kind: 'closed', reason: 'host_closed' } }
    : handler(request);
  const app = await open('./Surface.tsx', { host: connected });
  await app.press('Close');
  await app.press('Dispose');
  expect(app.shows('closed host_closed')).toBe(true);
  expect(app.host.calls().some(call => (call.data as any).command.kind === 'detach')).toBe(false);
});

test('dispose detaches once and prevents queued and later close requests', async () => {
  const app = await open('./Surface.tsx', { host: host() });
  await app.press('Close then dispose');
  await app.press('Dispose');
  await app.press('Close');
  expect(app.shows('disposed')).toBe(true);
  expect(app.host.calls().filter(call => (call.data as any).command.kind === 'detach').length).toBe(1);
  expect(app.host.calls().some(call => (call.data as any).command.kind === 'request_close')).toBe(false);
});

test('unmount cleans up a surface created through defineUiSurface', async () => {
  const app = await open('./Surface.tsx', { host: host() });
  await app.press('Unmount');
  expect(app.shows('unmounted')).toBe(true);
  expect(app.host.calls().filter(call => (call.data as any).command.kind === 'detach').length).toBe(1);
});

test('closing a surface rejects an in-flight request and ignores its late response', async () => {
  const connected = host();
  const handler = connected.handlers[channel];
  let entered: () => void = () => {};
  let release: (value: unknown) => void = () => {};
  let requestId = 0;
  const pending = new Promise<void>(resolve => { entered = resolve; });
  connected.handlers[channel] = request => {
    if (request.command.kind !== 'request_close') return handler(request);
    requestId = request.request_id;
    return new Promise(resolve => { release = resolve; entered(); });
  };
  const app = await open('./Surface.tsx', { host: connected });
  const close = app.press('Close');
  await pending;
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'closed', reason: 'replaced' } });
  release({ page_id: 'page-a', request_id: requestId, result: { kind: 'snapshot', environment: { ...bootstrap().environment, revision: 99, locale: 'late' } } });
  await close;
  expect(app.shows('closed replaced')).toBe(true);
  expect(app.shows('disposed')).toBe(true);
  expect(app.shows('locale zh-CN')).toBe(true);
  expect(app.shows('locale late')).toBe(false);
});

test('configuration events cannot enter a generic surface session', async () => {
  const app = await open('./Surface.tsx', { host: host() });
  await app.host.send(event, { page_id: 'page-a', event: { kind: 'configuration', state: bootstrap().configuration } });
  await app.press('Close');
  expect(app.shows('error protocol')).toBe(true);
  expect(app.host.calls().some(call => (call.data as any).command.kind === 'request_close')).toBe(false);
});

test('a failed environment handshake prevents close requests', async () => {
  const connected = host();
  connected.handlers[channel] = request => ({ page_id: request.page_id, request_id: request.request_id, result: { kind: 'accepted' } });
  const app = await open('./Surface.tsx', { host: connected });
  await app.press('Close');
  expect(app.shows('error protocol')).toBe(true);
  expect(app.host.calls().length).toBe(1);
});

test('responses from another request terminate the surface session', async () => {
  const connected = host();
  const handler = connected.handlers[channel];
  connected.handlers[channel] = request => request.command.kind === 'request_close'
    ? { page_id: 'page-b', request_id: request.request_id, result: { kind: 'accepted' } }
    : handler(request);
  const app = await open('./Surface.tsx', { host: connected });
  await app.press('Close');
  await app.press('Close');
  expect(app.shows('error protocol')).toBe(true);
  expect(app.host.calls().filter(call => (call.data as any).command.kind === 'request_close').length).toBe(1);
});

test('host failures report the shared typed error and never replay the request', async () => {
  const connected = host();
  const handler = connected.handlers[channel];
  connected.handlers[channel] = request => request.command.kind === 'request_close'
    ? { page_id: request.page_id, request_id: request.request_id, result: { kind: 'error', error: { code: 'unauthorized', message: 'Permission revoked', fields: {}, operation_id: null } } }
    : handler(request);
  const app = await open('./Surface.tsx', { host: connected });
  await app.press('Close');
  expect(app.shows('error unauthorized')).toBe(true);
  expect(app.host.calls().filter(call => (call.data as any).command.kind === 'request_close').length).toBe(1);
});
