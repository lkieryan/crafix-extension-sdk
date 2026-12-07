import { test, expect } from 'nsh/test';
import { parseSceneMessage, sceneMessageUtf8Size } from '../src/scene/protocol';
import { parseProtocolMessage } from '../src/internal/validate';
import { sceneBootstrap } from './scene-fixtures';

function rejects(operation: () => unknown): boolean {
  try { operation(); return false; } catch { return true; }
}

const detach = () => ({ session_id: 'scene-a', request_id: 1, snapshot_revision: 4, track_id: null, command: { kind: 'detach' } });
const lyrics = () => ({ session_id: 'scene-a', request_id: 1, result: { kind: 'lyrics', revision: 4, version: 'v', offset: 0, total: 1, lines: [{ id: 'line', text: '', start_ms: null, end_ms: null, translation: null, phonetic: null, words: [{ start_ms: 0, end_ms: 1, text: '' }] }] } });

test('all scene uint32 identifiers revisions counts and ranges reject overflow', () => {
  const inputs: [Parameters<typeof parseSceneMessage>[0], unknown, string[]][] = [
    ['request', detach(), ['request_id', 'snapshot_revision']],
    ['request', { ...detach(), command: { kind: 'ready', snapshot_revision: 4 } }, ['command.snapshot_revision']],
    ['request', { ...detach(), command: { kind: 'update_settings', expected_revision: 0, values: {} } }, ['command.expected_revision']],
    ...['read_lyrics', 'read_queue'].map(kind => ['request', { ...detach(), command: { kind, version: 'v', offset: 0, limit: 1 } }, ['command.offset', 'command.limit']] as [ 'request', unknown, string[] ]),
    ['bootstrap', sceneBootstrap(), ['environment.revision', 'state.revision', 'state.lyrics.total_lines', 'state.queue.total_items', 'settings.revision']],
    ['response', lyrics(), ['request_id', 'result.revision', 'result.offset', 'result.total']],
    ['response', { session_id: 'scene-a', request_id: 1, result: { kind: 'queue', revision: 4, version: 'v', offset: 0, total: 0, items: [] } }, ['result.revision', 'result.offset', 'result.total']],
    ['response', { session_id: 'scene-a', request_id: 1, result: { kind: 'settings', settings: { revision: 0, values: {} } } }, ['result.settings.revision']],
  ];
  for (const [kind, input, paths] of inputs) {
    for (const path of paths) {
      for (const invalid of [-1, 1.5, 4294967296]) {
        const changed = JSON.parse(JSON.stringify(input));
        const keys = path.split('.');
        let parent = changed;
        for (const key of keys.slice(0, -1)) parent = parent[key];
        parent[keys[keys.length - 1]] = invalid;
        expect(rejects(() => parseSceneMessage(kind, changed))).toBe(true);
      }
    }
  }
  expect(parseSceneMessage('request', { ...detach(), request_id: 4294967295, snapshot_revision: 4294967295 }).request_id).toBe(4294967295);
  const snapshot = sceneBootstrap();
  snapshot.state.revision = 4294967295;
  snapshot.environment.revision = 4294967295;
  snapshot.state.lyrics.total_lines = 4294967295;
  snapshot.state.queue.total_items = 4294967295;
  snapshot.settings.revision = 4294967295;
  snapshot.state.track!.duration_ms = 1e20;
  snapshot.settings.values.number = 1e20;
  expect(parseSceneMessage('bootstrap', snapshot).state.track!.duration_ms).toBe(1e20);
  expect(parseSceneMessage('request', { ...detach(), command: { kind: 'read_queue', version: 'v', offset: 4294967294, limit: 1 } }).command.kind).toBe('read_queue');
  expect(rejects(() => parseSceneMessage('request', { ...detach(), command: { kind: 'read_queue', version: 'v', offset: 4294967295, limit: 1 } }))).toBe(true);
});

test('strict objects reject inherited schema names and references require own definitions', () => {
  for (const key of ['constructor', 'toString', '__proto__']) {
    const request = JSON.parse(JSON.stringify(detach()));
    Object.defineProperty(request, key, { value: 1, enumerable: true });
    expect(rejects(() => parseSceneMessage('request', request))).toBe(true);
    expect(rejects(() => parseProtocolMessage({ $ref: `#/$defs/${key}`, $defs: {} }, {}, 1024, 'test'))).toBe(true);
  }
});

test('metadata budgets count UTF8 bytes for Chinese and emoji', () => {
  for (const [character, width] of [['中', 3], ['🎵', 4]] as const) {
    for (const [field, maximum] of [['title', 16384], ['artists', 4096], ['album', 16384]] as const) {
      const text = character.repeat(Math.floor(maximum / width)) + 'a'.repeat(maximum % width);
      const snapshot = sceneBootstrap();
      const track = snapshot.state.track!;
      if (field === 'artists') track.artists = [text]; else track[field] = text;
      expect(parseSceneMessage('bootstrap', snapshot).state.track!.identity).toBe('track-1');
      if (field === 'artists') track.artists = [text + 'a']; else track[field] = text + 'a';
      expect(rejects(() => parseSceneMessage('bootstrap', snapshot))).toBe(true);
    }
    for (const field of ['text', 'translation', 'phonetic', 'word'] as const) {
      const maximum = field === 'word' ? 4096 : 32768;
      const text = character.repeat(Math.floor(maximum / width)) + 'a'.repeat(maximum % width);
      const response = lyrics();
      const line = response.result.lines[0];
      if (field === 'word') line.words[0].text = text; else Object.assign(line, { [field]: text });
      expect(parseSceneMessage('response', response).result.kind).toBe('lyrics');
      if (field === 'word') line.words[0].text += 'a'; else Object.assign(line, { [field]: text + 'a' });
      expect(rejects(() => parseSceneMessage('response', response))).toBe(true);
    }
  }
});

test('scene settings fit 64 KiB of UTF8 JSON in every message', () => {
  const text = '🎵'.repeat(4096);
  const values = { a: text, b: text, c: text, d: '🎵'.repeat(4088) + 'aaa' };
  expect(sceneMessageUtf8Size(JSON.stringify(values))).toBe(65_536);
  function messages(values: Record<string, string | number>): [Parameters<typeof parseSceneMessage>[0], unknown][] {
    const settings = { revision: 1, values };
    return [
      ['bootstrap', { ...sceneBootstrap(), settings }],
      ['request', { ...detach(), command: { kind: 'update_settings', expected_revision: 1, values } }],
      ['response', { session_id: 'scene-a', request_id: 1, result: { kind: 'settings', settings } }],
      ['event', { session_id: 'scene-a', event: { kind: 'settings', settings } }],
    ];
  }
  for (const [kind, message] of messages(values)) expect(rejects(() => parseSceneMessage(kind, message))).toBe(false);
  for (const d of [values.d + 'a', values.d.slice(0, -1) + '"']) {
    const tooLarge = { ...values, d };
    expect(sceneMessageUtf8Size(JSON.stringify(tooLarge))).toBe(65_537);
    for (const [kind, message] of messages(tooLarge)) expect(rejects(() => parseSceneMessage(kind, message))).toBe(true);
  }
  const numeric = { ...values, n: 0.000001, d: '🎵'.repeat(4085) + 'aa' };
  expect(sceneMessageUtf8Size(JSON.stringify(numeric))).toBe(65_536);
  for (const [kind, message] of messages(numeric)) expect(rejects(() => parseSceneMessage(kind, message))).toBe(false);
  for (const [kind, message] of messages({ ...numeric, d: numeric.d + 'a' })) expect(rejects(() => parseSceneMessage(kind, message))).toBe(true);
});

test('identifiers count Unicode scalars and all JSON strings reject unpaired surrogates', () => {
  expect(parseSceneMessage('request', { ...detach(), session_id: '🎵'.repeat(128) }).session_id).toBe('🎵'.repeat(128));
  expect(rejects(() => parseSceneMessage('request', { ...detach(), session_id: '🎵'.repeat(129) }))).toBe(true);
  for (const malformed of ['\ud800', '\udfff', 'a\ud800b', '🎵\udfff']) {
    expect(rejects(() => parseSceneMessage('request', { ...detach(), session_id: malformed }))).toBe(true);
    expect(rejects(() => parseSceneMessage('request', { ...detach(), command: { kind: 'update_settings', expected_revision: 0, values: { label: malformed } } }))).toBe(true);
    expect(rejects(() => parseProtocolMessage(true, { [malformed]: 1 }, 1024, 'test'))).toBe(true);
  }
  for (const code of [0, 31, 127, 128, 133, 159]) {
    expect(rejects(() => parseSceneMessage('response', { session_id: 'scene-a', request_id: 1, result: { kind: 'resource', handle: 'cover', source: `asset:/x${String.fromCharCode(code)}` } }))).toBe(true);
  }
  expect(parseSceneMessage('response', { session_id: 'scene-a', request_id: 1, result: { kind: 'resource', handle: 'cover', source: 'asset:/封面/🎵' } }).result.kind).toBe('resource');
});

test('omitted scene Options normalize to null without mutating callers or relaxing strict fields', () => {
  const request = { session_id: 'scene-a', request_id: 1, snapshot_revision: 4, command: { kind: 'detach' } };
  const parsed = parseSceneMessage('request', request);
  expect(parsed.track_id).toBe(null);
  expect('track_id' in request).toBe(false);
  expect(Object.isFrozen(parsed)).toBe(true);
  const snapshot = sceneBootstrap();
  const { album, duration_ms, cover_handle, favorite, ...track } = snapshot.state.track!;
  const { current_item_id, ...queue } = snapshot.state.queue;
  const bootstrap = parseSceneMessage('bootstrap', { ...snapshot, state: { ...snapshot.state, track, queue } });
  expect(bootstrap.state.track!.album).toBe(null);
  expect(bootstrap.state.track!.duration_ms).toBe(null);
  expect(bootstrap.state.track!.cover_handle).toBe(null);
  expect(bootstrap.state.track!.favorite).toBe(null);
  expect(bootstrap.state.queue.current_item_id).toBe(null);
  const { track: ignored, ...state } = snapshot.state;
  expect(parseSceneMessage('bootstrap', { ...snapshot, state }).state.track).toBe(null);
  const event = parseSceneMessage('event', { session_id: 'scene-a', event: { kind: 'state', state } });
  expect(event.event.kind === 'state' && event.event.state.track === null).toBe(true);
  const response = parseSceneMessage('response', { session_id: 'scene-a', request_id: 1, result: { kind: 'lyrics', revision: 4, version: 'v', offset: 0, total: 1, lines: [{ id: '1', text: '歌词', words: [] }] } });
  if (response.result.kind !== 'lyrics') throw new Error('Expected lyrics');
  expect(response.result.lines[0].start_ms).toBe(null);
  expect(response.result.lines[0].end_ms).toBe(null);
  expect(response.result.lines[0].translation).toBe(null);
  expect(response.result.lines[0].phonetic).toBe(null);
  const queueResponse = parseSceneMessage('response', { session_id: 'scene-a', request_id: 1, result: { kind: 'queue', revision: 4, version: 'v', offset: 0, total: 1, items: [{ item_id: '1', track }] } });
  if (queueResponse.result.kind !== 'queue') throw new Error('Expected queue');
  expect(queueResponse.result.items[0].track.cover_handle).toBe(null);
  expect(queueResponse.result.items[0].track.favorite).toBe(null);
  expect(rejects(() => parseSceneMessage('request', { ...request, track_id: undefined }))).toBe(true);
  expect(rejects(() => parseSceneMessage('request', { ...request, extra: null }))).toBe(true);
});

test('nullable favorite preserves unknown false and true independently of playback capabilities', () => {
  for (const favorite of [null, false, true]) {
    const snapshot = sceneBootstrap();
    const track = { ...snapshot.state.track!, favorite };
    const bootstrap = parseSceneMessage('bootstrap', { ...snapshot, state: { ...snapshot.state, track } });
    expect(bootstrap.state.track!.favorite).toBe(favorite);
    expect(bootstrap.state.capabilities.includes('toggle_favorite')).toBe(true);
    const event = parseSceneMessage('event', { session_id: 'scene-a', event: { kind: 'state', state: { ...snapshot.state, track, capabilities: [] } } });
    if (event.event.kind !== 'state') throw new Error('Expected state');
    expect(event.event.state.track!.favorite).toBe(favorite);
    expect(event.event.state.capabilities.length).toBe(0);
    const queue = parseSceneMessage('response', { session_id: 'scene-a', request_id: 1, result: { kind: 'queue', revision: 4, version: 'v', offset: 0, total: 1, items: [{ item_id: '1', track }] } });
    if (queue.result.kind !== 'queue') throw new Error('Expected queue');
    expect(queue.result.items[0].track.favorite).toBe(favorite);
  }
  const snapshot = sceneBootstrap();
  expect(rejects(() => parseSceneMessage('bootstrap', { ...snapshot, state: { ...snapshot.state, track: { ...snapshot.state.track, favorite: 'unknown' } } }))).toBe(true);
});
