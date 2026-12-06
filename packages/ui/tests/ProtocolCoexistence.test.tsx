import { expect, test } from 'nsh/test';
import { parseMessage } from '../src/internal/validate';
import { parseSceneMessage } from '../src/scene/protocol';
import { bootstrap } from './fixtures';
import { sceneBootstrap } from './scene-fixtures';

function rejects(operation: () => unknown): boolean {
  try { operation(); return false; } catch { return true; }
}

test('configuration surface and scene bootstraps retain independent protocols through the shared validator', () => {
  const page = bootstrap();
  const { configuration, ...surface } = page;
  const scene = sceneBootstrap();
  expect(parseMessage('bootstrap', page).configuration.revision).toBe('rev-1');
  expect(parseMessage('surface-bootstrap', surface).environment.locale).toBe('en');
  expect(parseSceneMessage('bootstrap', scene).state.track!.identity).toBe('track-1');
  expect(Object.isFrozen(parseMessage('surface-bootstrap', surface).environment)).toBe(true);
  expect(Object.isFrozen(parseSceneMessage('bootstrap', scene).state)).toBe(true);
  expect(rejects(() => parseMessage('surface-bootstrap', page))).toBe(true);
  expect(rejects(() => parseMessage('bootstrap', surface))).toBe(true);
  expect(rejects(() => parseMessage('surface-bootstrap', scene))).toBe(true);
  expect(rejects(() => parseSceneMessage('bootstrap', surface))).toBe(true);
});

test('scene validator hardening preserves strict surface messages and prototype field rejection', () => {
  const response = { page_id: 'page-a', request_id: 1, result: { kind: 'accepted' } };
  expect(parseMessage('surface-response', response).result.kind).toBe('accepted');
  for (const key of ['constructor', 'toString', '__proto__']) {
    const invalid = JSON.parse(JSON.stringify(response));
    Object.defineProperty(invalid, key, { value: 1, enumerable: true });
    expect(rejects(() => parseMessage('surface-response', invalid))).toBe(true);
  }
  expect(rejects(() => parseMessage('surface-response', { ...response, result: { kind: 'configuration', state: bootstrap().configuration } }))).toBe(true);
});
