/**
 * Node tests for session snapshots, unique SVG ids and UI copy regressions.
 * Run: node --test tests/*.test.mjs
 */
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { loadSession, saveSession, clearSession, sessionPrefix } from '../js/quiz/session-store.js';
import { mentalVisualSVG } from '../js/trainer/visuals.js';

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

function installStorage() {
  const map = new Map();
  globalThis.localStorage = {
    getItem: (k) => (map.has(k) ? map.get(k) : null),
    setItem: (k, v) => map.set(k, String(v)),
    removeItem: (k) => map.delete(k),
    clear: () => map.clear(),
  };
  return map;
}

test('session-store round-trips versioned snapshots and rejects corrupt data', () => {
  const map = installStorage();
  assert.equal(loadSession('missing'), null);
  assert.equal(saveSession('autoquiz', { signature: 's1', idx: 2, state: { raw: '4' } }), true);
  assert.ok(map.has(`${sessionPrefix()}autoquiz`));
  const loaded = loadSession('autoquiz');
  assert.equal(loaded.v, 1);
  assert.equal(loaded.signature, 's1');
  assert.equal(loaded.idx, 2);
  assert.equal(loaded.state.raw, '4');
  assert.ok(Number.isFinite(loaded.savedAt));

  clearSession('autoquiz');
  assert.equal(loadSession('autoquiz'), null);

  map.set(`${sessionPrefix()}broken`, '{not json');
  assert.equal(loadSession('broken'), null);
  map.set(`${sessionPrefix()}future`, JSON.stringify({ v: 99, idx: 1 }));
  assert.equal(loadSession('future'), null);
});

test('percent visual SVGs use fresh clipPath ids per render and reference their own id', () => {
  const q = { topic: 'mental', visual: { type: 'percent', p: 30, n: 80, answer: 24 }, explain: 'x' };
  const a = mentalVisualSVG(q, false);
  const b = mentalVisualSVG(q, true);
  const idOf = (svg) => (svg.match(/<clipPath id="([^"]+)"/) || [])[1];
  const refOf = (svg) => (svg.match(/clip-path="url\(#([^)]+)\)"/) || [])[1];
  const ida = idOf(a), idb = idOf(b);
  assert.ok(ida && idb && ida !== idb, `expected distinct clip ids, got ${ida} / ${idb}`);
  assert.equal(refOf(a), ida);
  assert.equal(refOf(b), idb);
});

test('dead “enter it above” copy and harness-specific build fallback stay removed', () => {
  const files = [
    'js/quiz/inline.js',
    'js/quiz/runner.js',
    'lattice-rs/crates/web/src/ui.rs',
  ];
  for (const file of files) {
    const src = fs.readFileSync(path.join(REPO, file), 'utf8');
    assert.ok(!/or enter it above/i.test(src), `${file} should not contain dead "enter it above" copy`);
    assert.ok(!/or choose the correct option/i.test(src), `${file} should not contain dead "choose the correct option" copy`);
  }
  const forbidden = ['', 'tmp', 'opencode'].join('/');
  for (const file of ['lattice-rs/xtask/src/main.rs', 'lattice-rs/scripts/build.sh']) {
    const src = fs.readFileSync(path.join(REPO, file), 'utf8');
    assert.ok(!src.includes(forbidden), `${file} must not contain a harness-specific fallback`);
  }
});
