import { test, expect, open } from 'nsh/test';
import { sceneBootstrap } from './scene-fixtures';
import { scenePositionAt, parseSceneMessage } from '../src/scene';

const channel = 'crafyx.extension.scene';
const eventName = 'crafyx.extension.scene.event';
function sceneHost(snapshot = sceneBootstrap()): { params: ReturnType<typeof sceneBootstrap>; handlers: Record<string, (request: any) => any> } {
  return { params: snapshot, handlers: { [channel]: (request: any) => {
    const command = request.command;
    let result: any = { kind: 'accepted' };
    if (command.kind === 'read_lyrics') result = { kind: 'lyrics', revision: snapshot.state.revision, version: command.version, offset: command.offset, total: 300, lines: Array.from({ length: Math.min(command.limit, 300 - command.offset) }, (_, index) => ({ id: `line-${command.offset + index}`, text: `Line ${command.offset + index}`, start_ms: (command.offset + index) * 1000, end_ms: null, translation: '译文', phonetic: 'phonetic', words: [{ start_ms: 0, end_ms: 1000, text: 'word' }] })) };
    if (command.kind === 'read_queue') result = { kind: 'queue', revision: snapshot.state.revision, version: command.version, offset: command.offset, total: 260, items: Array.from({ length: Math.min(command.limit, 260 - command.offset) }, (_, index) => ({ item_id: `item-${command.offset + index}`, track: snapshot.state.track })) };
    if (command.kind === 'resolve_resource') result = { kind: 'resource', handle: command.handle, source: 'asset:/scenes/scene-a/cover-1' };
    if (command.kind === 'update_settings') result = { kind: 'settings', settings: { revision: command.expected_revision + 1, values: command.values } };
    return { session_id: request.session_id, request_id: request.request_id, result };
  } } };
}

test('connect does not claim readiness before the author finishes initial layout', async () => {
  const app = await open('./SceneApp.tsx', { host: sceneHost() });
  expect(app.host.calls().length).toBe(0);
  await app.press('Ready');
  expect(app.shows('ready')).toBe(true);
  const request = app.host.calls()[0].data as any;
  expect(request.command.kind).toBe('ready');
  expect(request.command.snapshot_revision).toBe(4);
});

test('an empty current track reads empty documents and becomes ready without resolving artwork', async () => {
  const fixture = sceneBootstrap();
  fixture.state.track = null;
  fixture.state.lyrics.total_lines = 0;
  fixture.state.queue.total_items = 0;
  fixture.state.queue.current_item_id = null;
  fixture.state.playback.status = 'stopped';
  const app = await open('./SceneApp.tsx', { host: sceneHost(fixture) });
  expect(app.shows('track none')).toBe(true);
  await app.press('Read lyrics');
  expect(app.shows('lyrics 0 undefined')).toBe(true);
  await app.press('Read queue');
  expect(app.shows('queue 0 undefined')).toBe(true);
  expect(app.host.calls().length).toBe(0);
  await app.press('Ready');
  expect(app.shows('ready')).toBe(true);
  expect(app.host.calls().length).toBe(1);
  const request = app.host.calls()[0].data as any;
  expect(request.command.kind).toBe('ready');
  expect(request.track_id).toBe(null);
});

test('full lyrics and queue cross multiple ranges without truncation', async () => {
  const app = await open('./SceneApp.tsx', { host: sceneHost() });
  await app.press('Read lyrics');
  expect(app.shows('lyrics 300 Line 299')).toBe(true);
  await app.press('Read queue');
  expect(app.shows('queue 260 item-259')).toBe(true);
  const requests = app.host.calls().map(call => call.data as any);
  expect(requests.filter(request => request.command.kind === 'read_lyrics').length).toBe(3);
  expect(requests.filter(request => request.command.kind === 'read_queue').length).toBe(3);
});

test('a host may return shorter nonempty ranges to stay within the message limit', async () => {
  const connected = sceneHost();
  const handler = connected.handlers[channel];
  connected.handlers[channel] = request => {
    const response = handler(request);
    if (response.result.kind === 'lyrics') response.result.lines = response.result.lines.slice(0, 37);
    return response;
  };
  const app = await open('./SceneApp.tsx', { host: connected });
  await app.press('Read lyrics');
  expect(app.shows('lyrics 300 Line 299')).toBe(true);
  expect(app.host.calls().filter(call => (call.data as any).command.kind === 'read_lyrics').length).toBe(9);
});

test('controlled commands use current track and queue identity', async () => {
  const fixture = sceneBootstrap();
  const app = await open('./SceneApp.tsx', { host: sceneHost(fixture) });
  const next = { ...fixture.state, revision: 8, track: { ...fixture.state.track!, identity: 'track-2', title: 'Second track' }, queue: { ...fixture.state.queue, version: 'queue-4' } };
  await app.host.send(eventName, { session_id: 'scene-a', event: { kind: 'state', state: next } });
  await app.press('Seek'); await app.press('Start item');
  const requests = app.host.calls().map(call => call.data as any);
  expect(requests[0].snapshot_revision).toBe(8);
  expect(requests[0].track_id).toBe('track-2');
  expect(requests[0].command.operation.position_ms).toBe(2500);
  expect(requests[1].command.operation.queue_version).toBe('queue-4');
});

test('capability denial prevents host mutation calls', async () => {
  const fixture = sceneBootstrap();
  fixture.capabilities = ['playback_read'];
  const app = await open('./SceneApp.tsx', { host: sceneHost(fixture) });
  await app.press('Seek');
  expect(app.shows('unauthorized')).toBe(true);
  expect(app.host.calls().length).toBe(0);
});

test('old generations and older state revisions cannot replace current data', async () => {
  const fixture = sceneBootstrap();
  const app = await open('./SceneApp.tsx', { host: sceneHost(fixture) });
  await app.host.send(eventName, { session_id: 'scene-old', event: { kind: 'state', state: {} } });
  await app.host.send(eventName, { session_id: 'scene-a', event: { kind: 'state', state: { ...fixture.state, revision: 2, track: null } } });
  expect(app.shows('track First track')).toBe(true);
  await app.press('Next');
  expect(app.shows('next accepted')).toBe(true);
});

test('an in-flight document read survives progress and rejects a changed document', async () => {
  const fixture = sceneBootstrap();
  const connected = sceneHost(fixture);
  const handler = connected.handlers[channel];
  let app: Awaited<ReturnType<typeof open>>;
  let changeDocument = false;
  connected.handlers[channel] = async request => {
    if (request.command.kind === 'read_lyrics' && request.command.offset === 0) {
      fixture.state = { ...fixture.state, revision: fixture.state.revision + 1, playback: { ...fixture.state.playback, position_ms: 6000 }, lyrics: { ...fixture.state.lyrics, version: changeDocument ? 'lyrics-4' : 'lyrics-3' } };
      await app.host.send(eventName, { session_id: 'scene-a', event: { kind: 'state', state: fixture.state } });
    }
    return handler(request);
  };
  app = await open('./SceneApp.tsx', { host: connected });
  await app.press('Read lyrics');
  await app.waitFor('lyrics 300 Line 299');
  expect(app.shows('lyrics 300 Line 299')).toBe(true);
  changeDocument = true;
  await app.press('Read lyrics');
  await app.waitFor('conflict');
  expect(app.shows('conflict')).toBe(true);
});

for (const kind of ['lyrics', 'queue'] as const) test(`readAll rejects total changes during its final ${kind} range`, async () => {
  const fixture = sceneBootstrap();
  const connected = sceneHost(fixture);
  const handler = connected.handlers[channel];
  let app: Awaited<ReturnType<typeof open>>;
  connected.handlers[channel] = async request => {
    const response = handler(request);
    if (request.command.offset !== 256) return response;
    if (request.command.kind === 'read_lyrics') {
      fixture.state = { ...fixture.state, revision: fixture.state.revision + 1, lyrics: { ...fixture.state.lyrics, total_lines: 301 } };
      response.result.total = 301;
    } else if (request.command.kind === 'read_queue') {
      fixture.state = { ...fixture.state, revision: fixture.state.revision + 1, queue: { ...fixture.state.queue, total_items: 261 } };
      response.result.total = 261;
    }
    response.result.revision = fixture.state.revision;
    await app.host.send(eventName, { session_id: 'scene-a', event: { kind: 'state', state: fixture.state } });
    return response;
  };
  app = await open('./SceneApp.tsx', { host: connected });
  await app.press(`Read ${kind}`);
  await app.waitFor('conflict');
  expect(app.shows('conflict')).toBe(true);
  expect(app.host.calls().filter(call => (call.data as any).command.kind === `read_${kind}`).length).toBe(3);
});

test('settings save waits for actual host revision and resource sources remain session assets', async () => {
  const app = await open('./SceneApp.tsx', { host: sceneHost() });
  await app.press('Save setting');
  expect(app.shows('compact true')).toBe(true);
  await app.press('Cover');
  expect(app.shows('text:asset:/scenes/scene-a/cover-1')).toBe(true);
});

test('accepted alone never confirms a settings commit and writes are not replayed', async () => {
  const connected = sceneHost();
  connected.handlers[channel] = request => ({ session_id: request.session_id, request_id: request.request_id, result: { kind: 'accepted' } });
  const app = await open('./SceneApp.tsx', { host: connected });
  await app.press('Save setting');
  expect(app.shows('outcome_unknown')).toBe(true);
  expect(app.shows('compact false')).toBe(true);
  expect(app.host.calls().length).toBe(1);
});

test('dispose rejects pending data and detaches only once', async () => {
  const app = await open('./SceneApp.tsx', { host: sceneHost() });
  await app.press('Read then dispose');
  await app.press('Dispose');
  await app.press('Seek');
  expect(app.shows('disposed')).toBe(true);
  expect(app.host.calls().filter(call => (call.data as any).command.kind === 'detach').length).toBe(1);
  expect(app.host.calls().some(call => (call.data as any).command.kind === 'playback')).toBe(false);
});

test('clock interpolates host monotonic anchor and pauses at the actual position', () => {
  const state = sceneBootstrap().state;
  expect(scenePositionAt(state, 1500)).toBe(5500);
  expect(scenePositionAt({ ...state, playback: { ...state.playback, status: 'paused' } }, 1500)).toBe(5000);
  expect(scenePositionAt(state, 500000)).toBe(120000);
});

test('protocol rejects host paths, non-finite values, and oversized ranges', () => {
  let rejected = 0;
  for (const source of ['blob:secret', '/Users/example/cover.jpg', 'https://example.invalid/cover.jpg']) {
    try { parseSceneMessage('response', { session_id: 'scene-a', request_id: 1, result: { kind: 'resource', handle: 'cover', source } }); } catch { rejected++; }
  }
  try { parseSceneMessage('bootstrap', { ...sceneBootstrap(), environment: { ...sceneBootstrap().environment, monotonic_ms: Infinity } }); } catch { rejected++; }
  try { parseSceneMessage('request', { session_id: 'scene-a', request_id: 1, snapshot_revision: 4, track_id: 'track-1', command: { kind: 'read_lyrics', version: 'v', offset: 0, limit: 129 } }); } catch { rejected++; }
  expect(rejected).toBe(5);
});

test('settings use Unicode character counts for Chinese and emoji values', () => {
  for (const character of ['景', '🎵']) {
    const value = character.repeat(4096);
    const fixture = sceneBootstrap();
    const snapshot = { ...fixture, settings: { revision: 0, values: { label: value } } };
    expect(parseSceneMessage('bootstrap', snapshot).settings.values.label).toBe(value);
    const request = { session_id: 'scene-a', request_id: 1, snapshot_revision: 4, track_id: 'track-1', command: { kind: 'update_settings', expected_revision: 0, values: { label: value } } };
    expect(parseSceneMessage('request', request).command.kind).toBe('update_settings');
    let rejected = 0;
    try { parseSceneMessage('bootstrap', { ...snapshot, settings: { revision: 0, values: { label: value + character } } }); } catch { rejected++; }
    try { parseSceneMessage('request', { ...request, command: { ...request.command, values: { label: value + character } } }); } catch { rejected++; }
    expect(rejected).toBe(2);
  }
});
