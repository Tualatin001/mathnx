/**
 * Node test suite for the procedural quiz engine (no browser needed).
 * Run: node --test tests/quiz.test.mjs
 */
import test from 'node:test';
import assert from 'node:assert/strict';

import {
  createRng, numericQuestion, choiceQuestion, parseNumericAnswer,
  questionAnswerCorrect, diagnoseMistake, numericQuestion as nq,
} from '../js/quiz/core.js';
import {
  TOPIC_IDS, QUIZ_TOPICS, getTopicGenerators, generateQuestions, generateDailyMix,
  allGenerators, topicGeneratorCount, PROCEDURAL_GENERATOR_COUNT, CURATED_GENERATOR_COUNT,
  CURATED_GEM_IDS, getCuratedProblem, getGeneratorById, generateQuestionById,
} from '../js/quiz/banks.js';
import {
  recordPractice, recordUnitTest, recordFinalExam, getUnitStats, unitMastery,
  courseCompletion, resetCourseProgress, recordFinalExam as recordFinal,
  openDeepLesson, setDeepLessonComplete, toggleDeepLessonComplete, deepLessonProgress,
  getDeepLessonState,
} from '../js/quiz/course-store.js';
import { renderMathText } from '../js/math/tex.js';
import { CALCULUS_COURSE } from '../js/quiz/calc_course.js';
import { EXTRA_LESSONS } from '../js/quiz/extra_lessons.js';
import { ANIMATION_LIST } from '../js/animations/index.js';
import { PATHS, PATH_BY_ID } from '../js/quiz/paths.js';
import { LESSON_CHECK_IDS } from '../js/quiz/inline_checks.js';

// Minimal localStorage for course-store tests.
function installStorage() {
  const map = new Map();
  globalThis.localStorage = {
    getItem: (k) => (map.has(k) ? map.get(k) : null),
    setItem: (k, v) => map.set(k, String(v)),
    removeItem: (k) => map.delete(k),
    clear: () => map.clear(),
  };
}

test('core parser accepts integers, decimals, fractions and unicode minus', () => {
  assert.equal(parseNumericAnswer('42'), 42);
  assert.equal(parseNumericAnswer('  -3.5 '), -3.5);
  assert.equal(parseNumericAnswer('−3.5'), -3.5);
  assert.equal(parseNumericAnswer('3/4'), 0.75);
  assert.equal(parseNumericAnswer('= -7/2'), -3.5);
  assert.equal(parseNumericAnswer('0/5'), 0);
  assert.equal(parseNumericAnswer('1/0'), null);
  assert.equal(parseNumericAnswer('abc'), null);
  assert.equal(parseNumericAnswer(''), null);
});

test('core grades numeric questions and diagnoses exact mistake values', () => {
  const q = numericQuestion({
    question: 'q', prompt: 'test', answer: 8,
    mistakes: [
      { value: 10, tag: 'counted all roots', reason: 'There are two real roots to remove.' },
      { value: -8, tag: 'sign flip', reason: 'The answer should be positive.' },
    ],
  });
  assert.equal(questionAnswerCorrect(q, { parsed: 8 }), true);
  assert.equal(questionAnswerCorrect(q, { parsed: 8.0000001 }), true);
  assert.equal(questionAnswerCorrect(q, { parsed: 10 }), false);
  const d = diagnoseMistake(q, { raw: '10', parsed: 10 });
  assert.equal(d.specific, true);
  assert.match(d.reason, /two real roots/);
  assert.equal(diagnoseMistake(q, { raw: '7', parsed: 7 }), null);
});

test('core grades choice questions with option-specific reasons', () => {
  const rng = createRng('choice-test');
  const q = choiceQuestion({
    rng, prompt: 'Pick', solution: 'ok',
    options: [
      { text: 'A', reason: 'wrong A reason' },
      { text: 'B', correct: true, reason: 'correct reason' },
      { text: 'C', reason: 'wrong C reason' },
    ],
  });
  assert.equal(questionAnswerCorrect(q, { chosenIndex: q.correctIndex }), true);
  const wrong = (q.correctIndex + 1) % 3;
  assert.equal(questionAnswerCorrect(q, { chosenIndex: wrong }), false);
  const d = diagnoseMistake(q, { chosenIndex: wrong });
  assert.equal(d.specific, true);
  assert.ok(d.reason.length > 0);
  assert.ok(q.options.every((o) => o.reason && o.source));
});

test('all procedural families produce valid tasks across seeds and levels', () => {
  let count = 0;
  for (const topic of TOPIC_IDS) {
    const gens = getTopicGenerators(topic);
    assert.ok(gens.length >= 5, `${topic} has too few generators`);
    for (const { id, gen } of gens) {
      for (let level = 1; level <= 3; level++) {
        for (let seed = 1; seed <= 12; seed++) {
          const q = gen(createRng(`${id}:${level}:${seed}`), level);
          count += 1;
          assert.ok(q.prompt && q.title && q.solution && q.explain, `${id} missing fields`);
          assert.ok(Array.isArray(q.hints) && q.hints.length > 0, `${id} missing hints`);
          assert.ok(!String(q.prompt).includes('undefined'), `${id} undefined prompt`);
          assert.ok(!q.hints.some((h) => String(h).includes('undefined')), `${id} undefined hint`);
          if (q.type === 'numeric') {
            assert.ok(Number.isFinite(q.answer), `${id} non-finite answer`);
            assert.ok(Number.isFinite(parseNumericAnswer(String(q.answer))), `${id} unanswerable numeric`);
            for (const m of q.mistakes || []) {
              assert.ok(Number.isFinite(m.value), `${id} bad mistake value`);
              assert.notEqual(Math.round(m.value * 1e6), Math.round(q.answer * 1e6), `${id} mistake equals answer`);
              assert.ok(m.reason && m.reason.length > 5, `${id} mistake reason missing`);
            }
          } else {
            assert.equal(q.type, 'choice', `${id} unknown type`);
            assert.ok(q.correctIndex >= 0 && q.correctIndex < q.options.length, `${id} bad correctIndex`);
            assert.ok(q.options.every((o) => o.reason && o.source), `${id} option missing source/reason`);
            assert.ok(q.options.filter((o) => o.html === q.options[q.correctIndex].html).length >= 1);
          }
        }
      }
    }
  }
  assert.ok(count >= 90 * 3 * 12, 'expected broad generator coverage');
});

test('registry metadata is consistent', () => {
  assert.equal(QUIZ_TOPICS[0].id, 'mixed');
  assert.ok(TOPIC_IDS.length >= 8);
  assert.ok(allGenerators().length >= 90);
  assert.ok(topicGeneratorCount('calculus') >= 75);
  assert.equal(PROCEDURAL_GENERATOR_COUNT, 147);
  assert.equal(CURATED_GENERATOR_COUNT, 36);
  assert.equal(topicGeneratorCount('curated'), 36);
  assert.equal(topicGeneratorCount('linearalgebra'), 7);
  assert.equal(topicGeneratorCount('probability'), 8);
  assert.equal(allGenerators().filter((g) => g.id.startsWith('aux-')).length, 40);
  const ids = new Set();
  for (const g of allGenerators()) {
    assert.ok(!ids.has(g.id), `duplicate generator id ${g.id}`);
    ids.add(g.id);
  }
});

test('quizzes are deterministic by seed, vary by seed and respect settings', () => {
  const a = generateQuestions({ topic: 'trig', count: 6, level: 2, seed: 'same-seed' });
  const b = generateQuestions({ topic: 'trig', count: 6, level: 2, seed: 'same-seed' });
  const c = generateQuestions({ topic: 'trig', count: 6, level: 3, seed: 'other-seed' });
  assert.deepEqual(a.map((q) => q.prompt), b.map((q) => q.prompt));
  assert.equal(a.length, 6);
  assert.equal(c.length, 6);
  assert.ok(a.every((q) => q.topic === 'trig' && q.difficulty === 2 && q.topicLabel === 'Trigonometry'));
  assert.notDeepEqual(a.map((q) => q.prompt), c.map((q) => q.prompt));
  const mixed = generateQuestions({ topic: 'mixed', count: 15, level: 2, seed: 'mix' });
  assert.equal(mixed.length, 15);
  assert.ok(new Set(mixed.map((q) => q.topic)).size >= 7);
  assert.ok(mixed.filter((q) => q.curated).length <= Math.floor(15 * 0.25), 'procedural majority in mixed quiz');
  assert.ok(mixed.some((q) => q.topic === 'probability' || q.topic === 'linearalgebra' || q.topic === 'graphs'));
  const unitTest = generateQuestions({ topic: 'calculus', unit: 'limits', count: 12, level: 2, seed: 'ut' });
  assert.equal(unitTest.length, 12);
  assert.ok(unitTest.every((q) => q.unit === 'limits' && q.topic === 'calculus'));
});

test('daily mix is 10 interleaved, non-trivial procedural tasks', () => {
  for (const seed of ['daily-2026-01-01', 'daily-2026-12-26', 'daily-test-3']) {
    const mix = generateDailyMix({ seed, count: 10 });
    assert.equal(mix.length, 10);
    assert.ok(mix.every((q) => q.topic !== 'mental' && q.subtopic && q.track === 'daily'));
    const topicCount = new Set(mix.map((q) => q.topic)).size;
    assert.ok(topicCount >= 8 && topicCount <= 10, `daily mix should span 8-10 domains, got ${topicCount}`);
    assert.equal(mix.filter((q) => q.curated).length, 2, 'two curated gems per daily mix');
    const again = generateDailyMix({ seed, count: 10 });
    assert.deepEqual(mix.map((q) => q.prompt), again.map((q) => q.prompt));
    const other = generateDailyMix({ seed: `${seed}-other`, count: 10 });
    assert.notDeepEqual(mix.map((q) => q.prompt), other.map((q) => q.prompt));
    // No plain single-step arithmetic prompts like "a + b".
    assert.ok(mix.every((q) => !/^\d+\s*[+\-×÷]\s*\d+(\s*=.*)?$/.test(q.prompt.trim())));
  }
});

test('specific slip diagnoses are attached to generated numeric tasks', () => {
  // Number theory units-digit always has a shift-by-one mistake diagnosis.
  const gens = getTopicGenerators('numbertheory');
  const units = gens.find((g) => g.id === 'nt-units-digit');
  let diagnosed = 0;
  for (let seed = 1; seed <= 15; seed++) {
    const q = units.gen(createRng(`diag-${seed}`), 2);
    if ((q.mistakes || []).length > 0) {
      const m = q.mistakes[0];
      assert.ok(Number.isFinite(m.value) && m.reason.length > 10);
      const d = diagnoseMistake(q, { raw: String(m.value), parsed: m.value });
      assert.equal(d?.specific, true);
      diagnosed += 1;
    }
  }
  assert.ok(diagnosed >= 10);
  // Choice options carry a reason for every distractor.
  const trig = getTopicGenerators('trig').find((g) => g.id === 'trig-identity-choice');
  const cq = trig.gen(createRng('trig-choice'), 2);
  assert.equal(cq.type, 'choice');
  for (const [i, opt] of cq.options.entries()) {
    const d = diagnoseMistake(cq, { chosenIndex: i });
    if (i === cq.correctIndex) assert.equal(d, null);
    else assert.ok(d?.specific && d.reason.length > 8);
  }
});

test('calculus course store records practice mastery, tests and final', () => {
  installStorage();
  resetCourseProgress();
  const unitOk = unitMastery('limits', 6);
  assert.equal(unitOk.pct, 0);
  assert.equal(unitOk.testPassed, false);

  // Practice: first-try and hinted solves
  for (let i = 0; i < 5; i++) {
    recordPractice('limits', { subtopic: i === 0 ? 'lim-factor' : 'lim-infinity' }, { firstTry: i !== 3, attempts: i === 3 ? 1 : 0 });
  }
  let st = getUnitStats('limits');
  assert.equal(st.solved, 5);
  assert.equal(st.firstTry, 4);
  assert.equal(st.subtopics['lim-infinity'].seen, 4);
  assert.ok(unitMastery('limits', 6).pct > 0);

  // Failing unit test
  const failResults = Array.from({ length: 12 }, (_, i) => ({
    question: { subtopic: i < 6 ? 'lim-factor' : 'lim-sqrt' },
    firstTry: i < 6,
    attempts: i < 6 ? 0 : 1,
  }));
  let res = recordUnitTest('limits', { total: 12, firstTryCount: 6, results: failResults, timeSecs: 100 });
  assert.equal(res.passed, false);
  assert.equal(res.pct, 50);
  assert.equal(st.testPassed, false);
  assert.equal(unitMastery('limits', 6).weak.includes('lim-sqrt'), true);

  // Passing test (fresh seed scenario: same unit, new result)
  const passResults = failResults.map((r) => ({ ...r, firstTry: true, attempts: 0 }));
  res = recordUnitTest('limits', { total: 12, firstTryCount: 9, results: passResults, timeSecs: 95 });
  assert.equal(res.passed, true);
  assert.equal(res.pct, 75);
  st = getUnitStats('limits');
  assert.equal(st.testPassed, true);
  assert.ok(st.bestTestPct >= 75);
  assert.equal(unitMastery('limits', 6).pct, 100);

  // Final exam
  const finalFail = recordFinalExam({ total: 16, firstTryCount: 10, results: [], timeSecs: 600 });
  assert.equal(finalFail.passed, false);
  const finalPass = recordFinal({ total: 16, firstTryCount: 12, results: [], timeSecs: 600 });
  assert.equal(finalPass.passed, true);
  const comp = courseCompletion(['limits', 'derivatives']);
  assert.equal(comp.unitsPassed, 1);
  assert.equal(comp.finalPassed, true);
  assert.equal(comp.complete, false);

  // Persistence round-trip via localStorage JSON
  const raw = globalThis.localStorage.getItem('lattice.course.v1');
  assert.ok(raw && JSON.parse(raw).final.passed === true);
});


test('TeX renderer handles aux lesson and quiz markup', () => {
  const html = renderMathText('A *key* point: $\\bar w \\mapsto x$ and $p \\implies q$, with $\\operatorname{arg} z$.');
  assert.ok(html.includes('<em>key</em>'));
  assert.ok(html.includes('tex-overline'));
  assert.ok(html.includes('↦'));
  assert.ok(html.includes('⇒'));
  assert.ok(html.includes('<span class="tex-opname">arg</span>'));
});

test('curated mistake diagnosis carries its targeted hint', () => {
  const gens = getTopicGenerators('curated');
  const def = gens.find((g) => g.id === 'curated-last-two-7');
  assert.ok(def);
  const q = def.gen(createRng('curated-test'), 2);
  const m = q.mistakes.find((x) => x.value === 9);
  assert.ok(m);
  const d = diagnoseMistake(q, { raw: '9', parsed: 9 });
  assert.equal(d.specific, true);
  assert.match(d.reason, /units digit/i);
  assert.ok(d.hint && d.hint.length > 10);
  assert.equal(questionAnswerCorrect(q, { parsed: 49 }), true);
});


test('18 deep-dive lessons are complete and linked to valid animations', () => {
  const lessons = [...CALCULUS_COURSE.lessons, ...EXTRA_LESSONS.lessons];
  assert.equal(CALCULUS_COURSE.lessons.length, 12);
  assert.equal(EXTRA_LESSONS.lessons.length, 6);
  assert.equal(lessons.length, 18);
  const animIds = new Set(ANIMATION_LIST.map((a) => a.id));
  const ids = new Set();
  for (const l of lessons) {
    assert.ok(!ids.has(l.id), `duplicate lesson id ${l.id}`);
    ids.add(l.id);
    assert.ok(l.title && l.hook && l.subtitle, `${l.id} metadata missing`);
    assert.ok(l.objectives?.length >= 3, `${l.id} objectives missing`);
    assert.ok(l.sections?.length >= 3, `${l.id} sections missing`);
    assert.ok(l.examples?.length >= 1, `${l.id} examples missing`);
    assert.ok(l.commonMistakes?.length >= 1, `${l.id} common mistakes missing`);
    assert.ok(l.recap?.length >= 2, `${l.id} recap missing`);
    if (l.animation?.id) assert.ok(animIds.has(l.animation.id), `${l.id} animation ${l.animation.id} missing`);
  }
  assert.equal(new Set(lessons.map((l) => l.animation?.id).filter(Boolean)).size, 14);
});


test('aux/newversion generators are adapted with hints, solutions and mistake diagnoses', () => {
  const all = allGenerators();
  const aux = all.filter((g) => g.id.startsWith('aux-'));
  assert.equal(aux.length, 40);
  assert.deepEqual(new Set(aux.map((g) => g.topic)), new Set(['calculus', 'linearalgebra', 'numbertheory', 'complex', 'quaternion', 'geometry', 'graphs']));
  const calcAux = getTopicGenerators('calculus').filter((g) => g.id.startsWith('aux-'));
  assert.equal(calcAux.length, 29);
  assert.ok(calcAux.every((g) => g.unit));
  const laAux = getTopicGenerators('linearalgebra').filter((g) => g.id.startsWith('aux-'));
  assert.equal(laAux.length, 2);
  // choice + numeric adapter check
  const choiceDef = aux.find((g) => g.id === 'aux-deriv-choice-rules');
  const cq = choiceDef.gen(createRng('aux-choice-test'), 2);
  assert.equal(cq.type, 'choice');
  assert.equal(cq.options.length, 4);
  assert.ok(cq.options.every((o) => o.reason && o.source));
  assert.ok(cq.options[cq.correctIndex].reason.length > 5);
  const mq = aux.find((g) => g.id === 'aux-la-det-2x2').gen(createRng('aux-det-test'), 2);
  assert.equal(mq.type, 'numeric');
  assert.ok(mq.hints.length >= 2 && mq.solution);
  assert.ok(mq.mistakes.length >= 1);
  const d = diagnoseMistake(mq, { raw: String(mq.mistakes[0].value), parsed: mq.mistakes[0].value });
  assert.equal(d?.specific, true);
  assert.ok(d.hint && d.hint.length > 3);
});

test('linear algebra procedural topic generates fresh matrix/eigen tasks', () => {
  const qs = generateQuestions({ topic: 'linearalgebra', count: 7, level: 2, seed: 'la-test' });
  assert.equal(qs.length, 7);
  assert.ok(qs.every((q) => q.topic === 'linearalgebra' && q.topicLabel === 'Linear Algebra'));
  assert.equal(new Set(qs.map((q) => q.subtopic)).size, 7);
  const mixed = generateQuestions({ topic: 'mixed', count: 12, seed: 'mixed-la', level: 2 });
  assert.ok(mixed.some((q) => q.topic === 'linearalgebra'));
  assert.ok(mixed.filter((q) => q.curated).length <= 3);
});

test('problem-of-the-day helper is deterministic, curated and well-formed', () => {
  const id = CURATED_GEM_IDS[0];
  const a = getCuratedProblem(id, '2026-12-26');
  const b = getCuratedProblem(id, '2026-12-26');
  assert.equal(a.generatorId, id);
  assert.equal(a.curated, true);
  assert.deepEqual(a.prompt, b.prompt);
  assert.ok(a.title && a.prompt && a.hints.length >= 2 && a.solution);
  // Unknown id falls back to a valid curated gem instead of crashing
  const fallback = getCuratedProblem('does-not-exist', 'x');
  assert.ok(fallback.curated && fallback.prompt);
});

test('deep-lesson completion tracking persists and aggregates', () => {
  installStorage();
  resetCourseProgress();
  const ids = ['calc-limits', 'calc-derivatives', 'nt-modular'];
  let prog = deepLessonProgress(ids);
  assert.equal(prog.done, 0);
  assert.equal(prog.total, 3);
  openDeepLesson('calc-limits');
  assert.ok(getDeepLessonState('calc-limits').lastOpened);
  setDeepLessonComplete('calc-limits', true);
  toggleDeepLessonComplete('calc-derivatives');
  prog = deepLessonProgress(ids);
  assert.equal(prog.done, 2);
  assert.deepEqual(prog.doneIds.sort(), ['calc-derivatives', 'calc-limits']);
  assert.equal(getDeepLessonState('nt-modular').completed, false);
  toggleDeepLessonComplete('calc-derivatives');
  assert.equal(deepLessonProgress(ids).done, 1);
  const comp = courseCompletion(['limits'], ids);
  assert.equal(comp.deepDone, 1);
  assert.equal(comp.deepTotal, 3);
});


test('probability & counting topic generates exact answers and diagnoses slips', () => {
  const qs = generateQuestions({ topic: 'probability', count: 8, level: 2, seed: 'prob-check' });
  assert.equal(qs.length, 8);
  assert.ok(qs.every((q) => q.topic === 'probability' && q.topicLabel === 'Probability & Counting'));
  const gens = getTopicGenerators('probability');
  for (const g of gens) {
    const q = g.gen(createRng(`${g.id}:test`), 2);
    assert.equal(q.type, 'numeric');
    assert.ok(Number.isFinite(q.answer), `${g.id} answer`);
    assert.ok(q.hints.length >= 2 && q.solution && q.explain);
    assert.ok((q.mistakes || []).length >= 2, `${g.id} mistakes`);
    assert.ok(q.mistakes.every((m) => Number.isFinite(m.value) && m.reason));
  }
});


test('guided learning paths link only to real lessons, curated problems and units', () => {
  assert.ok(PATHS.length >= 6);
  assert.equal(new Set(PATHS.map((p) => p.id)).size, PATHS.length);
  const deepIds = new Set([...CALCULUS_COURSE.lessons, ...EXTRA_LESSONS.lessons].map((l) => l.id));
  const curatedIds = new Set(CURATED_GEM_IDS);
  for (const path of PATHS) {
    assert.ok(PATH_BY_ID[path.id]);
    assert.ok(path.title && path.eyebrow && path.blurb && path.outcome);
    assert.ok(path.steps.length >= 4, `${path.id} should have a real sequence`);
    for (const step of path.steps) {
      assert.ok(step.title && step.href && step.href.startsWith('#/'), `${path.id} bad step`);
      if (step.kind === 'deep') assert.ok(deepIds.has(step.id), `${path.id} unknown deep lesson ${step.id}`);
      if (step.kind === 'problem') assert.ok(curatedIds.has(step.id), `${path.id} unknown curated problem ${step.id}`);
    }
  }
});

test('every deep-dive lesson has two inline quick checks from real generators', () => {
  const deepIds = [...CALCULUS_COURSE.lessons, ...EXTRA_LESSONS.lessons].map((l) => l.id);
  assert.equal(Object.keys(LESSON_CHECK_IDS).length, 18);
  for (const id of deepIds) {
    const checks = LESSON_CHECK_IDS[id];
    assert.ok(Array.isArray(checks) && checks.length === 2, `${id} should have 2 checks`);
    for (const gid of checks) {
      assert.ok(getGeneratorById(gid), `${id} check generator ${gid} missing`);
      const q = generateQuestionById(gid, `${id}:test`, 2);
      assert.ok(q && q.prompt && q.hints.length && q.solution, `${id} check question invalid`);
      assert.ok(q.type === 'numeric' || q.type === 'choice');
    }
  }
});

test('generated prompts, hints and solutions avoid double-sign TeX artifacts', () => {
  const bad = /--\d|\+-|\\cdot\s*-/;
  const fields = (q) => [
    ['prompt', q.prompt], ['solution', q.solution], ['explain', q.explain],
    ...(q.hints || []).map((h, i) => [`hint ${i}`, h]),
    ...(q.mistakes || []).flatMap((m, i) => [[`mistake ${i}`, m.reason || ''], [`hint ${i}`, m.hint || '']]),
    ...(q.options || []).map((o, i) => [`option ${i}`, o.source || o.html || '']),
  ];
  const inspect = (label, q) => {
    for (const [field, text] of fields(q)) {
      const m = typeof text === 'string' ? text.match(bad) : null;
      assert.equal(m, null, `${label} ${field} has ${m?.[0]}: ${String(text).slice(0, 90)}`);
    }
  };
  for (const g of allGenerators()) {
    for (const level of [1, 2, 3]) {
      for (let s = 0; s < 6; s++) {
        inspect(g.id, g.gen(createRng(`tex:${g.id}:${level}:${s}`), level));
      }
    }
  }
  for (const id of CURATED_GEM_IDS) inspect(id, getCuratedProblem(id, 'tex-check'));
});
