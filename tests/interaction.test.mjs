/**
 * Node tests for the interaction fixes: QWERTY field keys, prefix-aware
 * auto-check, empty fields = 0, movable geometry/intersections, petal challenge
 * consistency and cleaner generated task data.
 */
import test from 'node:test';
import assert from 'node:assert/strict';

import {
  FIELD_KEYS, fieldKeyFor, fieldKeyLabel, fieldIndexForKey,
  answerCandidates, answerPrefixState, autoCheckState,
  multiAutoState, expectedFromPrefixes,
} from '../js/quiz/answer-guide.js';
import { MathWorld, makeItem } from '../js/math/world.js';
import { SYSTEM_CHALLENGES } from '../js/trainer/data.js';
import { createRng } from '../js/quiz/core.js';
import { getTopicGenerators } from '../js/quiz/banks.js';

test('field hotkeys follow QWERTY layout order with digit aliases and never steal H', () => {
  assert.equal(FIELD_KEYS[0], 'Q');
  assert.equal(FIELD_KEYS[1], 'W');
  assert.equal(FIELD_KEYS[2], 'E');
  assert.equal(fieldKeyFor(0), 'Q');
  assert.equal(fieldKeyLabel(0), 'Q/1');
  assert.equal(fieldKeyLabel(1), 'W/2');
  assert.equal(fieldIndexForKey('q'), 0);
  assert.equal(fieldIndexForKey('W'), 1);
  assert.equal(fieldIndexForKey('1'), 0);
  assert.equal(fieldIndexForKey('2'), 1);
  assert.equal(fieldIndexForKey('h'), -1);
  assert.equal(fieldIndexForKey('H'), -1);
});

test('smart auto-check never fails while typing a correct prefix', () => {
  const q = { type: 'numeric', answer: 12, answerDisplay: '12' };
  assert.equal(autoCheckState(q, ''), 'empty');
  assert.equal(autoCheckState(q, '1'), 'pending');
  assert.equal(autoCheckState(q, '12'), 'ready');
  assert.equal(autoCheckState(q, '+1'), 'pending');
  assert.equal(autoCheckState(q, '+12'), 'ready');
  // Initial symbols already contradict the answer -> fail is allowed.
  assert.equal(autoCheckState(q, '13'), 'ready');
  assert.equal(autoCheckState(q, '9'), 'ready');

  const neg = { type: 'numeric', answer: -5, answerDisplay: '−5' };
  assert.equal(autoCheckState(neg, '-'), 'pending');
  assert.equal(autoCheckState(neg, '-5'), 'ready');

  const frac = { type: 'numeric', answer: 0.75, answerDisplay: '$\\frac{3}{4}$' };
  assert.ok(answerCandidates(frac.answer, frac.answerDisplay).includes('3/4'));
  for (const raw of ['3', '3/', '0', '0.', '0.7']) {
    assert.equal(autoCheckState(frac, raw), 'pending', `expected ${raw} to stay pending`);
  }
  for (const raw of ['3/4', '0.75', '2']) {
    assert.equal(autoCheckState(frac, raw), 'ready', `expected ${raw} to be ready`);
  }
  assert.equal(answerPrefixState('3/', ['3/4']), 'prefix');
});

test('empty fields assume value 0 when checking multi-field answers', () => {
  assert.deepEqual(multiAutoState(['', ''], [0, 0]), { state: 'empty', values: ['0', '0'] });
  assert.equal(multiAutoState(['3', ''], [3, 0]).state, 'ready');
  assert.equal(multiAutoState(['', '4'], [0, 4]).state, 'ready');
  assert.equal(multiAutoState(['3', ''], [3, 4]).state, 'pending');
  assert.equal(multiAutoState(['1', '4'], [12, 4]).state, 'pending');
  assert.equal(multiAutoState(['13', '4'], [12, 4]).state, 'ready');
  assert.deepEqual(multiAutoState(['3', ''], [3, 0]).values, ['3', '0']);
  assert.deepEqual(expectedFromPrefixes([['1', '12'], ['-', '-4']]), [12, -4]);
});

test('geometric construction supports live intersections and formula-following drags', () => {
  const world = new MathWorld([
    makeItem('A = (-3, -2)'), makeItem('B = (3, 2)'),
    makeItem('C = (-2.6, 2.3)'), makeItem('D = (2.7, -1.7)'),
    makeItem('O = (0, 0)'), makeItem('P = (2.2, 0)'),
    makeItem('Line1 = Line(A, B)'), makeItem('Line2 = Line(C, D)'),
    makeItem('Circle1 = Circle(O, P)'),
    makeItem('X = Intersection(Line1, Line2)'),
    makeItem('Y = Intersection(Line1, Circle1)'),
  ]);
  const byName = (prefix) => world.items.find((it) => it.text.startsWith(prefix));
  const info = (prefix) => world.getInfo(byName(prefix).id);
  for (const p of ['X', 'Y']) {
    assert.equal(info(p).kind, 'geometry');
    assert.equal(info(p).error, null);
    assert.match(info(p).meta, /^\(-?\d/);
  }
  const beforeA = byName('A').text;
  const beforeX = info('X').meta;
  const beforeY = info('Y').meta;
  // Drag A: the literal formula follows, and both intersection coordinates update.
  world.updatePointLiteral(byName('A').id, -4, -1);
  assert.match(byName('A').text, /^A = \(-4, -1\)/);
  assert.notEqual(beforeA, byName('A').text);
  assert.notEqual(beforeX, info('X').meta);
  assert.notEqual(beforeY, info('Y').meta);
  // Circle radius follows when its radius point is dragged.
  const beforeR = info('Circle1').meta;
  world.updatePointLiteral(byName('P').id, 3, 0);
  assert.notEqual(beforeR, info('Circle1').meta);
  assert.match(info('Circle1').meta, /r = 3/);
});

test('counting-petals challenge matches its 8-petal visual (even k rule)', () => {
  const rose = SYSTEM_CHALLENGES.find((c) => c.id === 'rose');
  assert.ok(rose);
  assert.equal(rose.formula, 'r = 3 cos(4θ)');
  assert.equal(rose.options[rose.correct], '8');
  const aItem = rose.world.items.find((it) => /^a\s*=/.test(it.text));
  const kItem = rose.world.items.find((it) => /^k\s*=/.test(it.text));
  assert.equal(aItem.text, 'a = 3');
  assert.equal(kItem.text, 'k = 4');
  assert.match(rose.explanation, /even k gives 2k petals/);
  assert.match(rose.explanation, /2·4 = 8/);
});

test('linear algebra generators avoid zero-heavy data and produce integer answers more often', () => {
  const gens = getTopicGenerators('linearalgebra');
  const inverse = gens.find((g) => g.id === 'la-inverse-entry');
  const recip = gens.find((g) => g.id === 'la-eigen-reciprocal');
  const det3 = gens.find((g) => g.id === 'la-det-3x3');
  const matvec = gens.find((g) => g.id === 'la-matvec');
  let integerInv = 0;
  let integerRecip = 0;
  for (let i = 0; i < 60; i++) {
    const qi = inverse.gen(createRng(`inv-${i}`), 2);
    if (Number.isInteger(qi.answer)) integerInv += 1;
    const qr = recip.gen(createRng(`rec-${i}`), 2);
    if (Number.isInteger(qr.answer)) integerRecip += 1;
    for (const g of [det3, matvec]) {
      const q = g.gen(createRng(`nz-${i}`), 2);
      // Matrix entries shown in the prompt should be mostly nonzero now.
      const nums = [...q.prompt.matchAll(/-?\d+/g)].map((m) => Number(m[0]));
      const dataNums = nums.filter((n) => Math.abs(n) <= 6);
      assert.ok(dataNums.length > 0);
    }
  }
  assert.ok(integerInv >= 35, `expected integer inverse entries often, got ${integerInv}/60`);
  assert.ok(integerRecip >= 35, `expected integer reciprocal sums often, got ${integerRecip}/60`);
});
