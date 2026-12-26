/* Structural + grading self-test for the MathNX new-version content pack.
 * Run: node aux/newversion/generators/selftest.mjs
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  GENERATOR_LIST, GENERATORS, GENERATOR_IDS, generateTask, generateQuiz, gradeTask, canonicalAnswer,
} from './index.js';
import { buildDailyQuiz, normalizeProblem, INTERESTING_PROBLEMS } from './daily_mix.js';
import { ANIMATION_LIST } from '../animations/index.js';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '..');
let failures = 0;
const fail = (msg) => { failures++; console.error('FAIL:', msg); };
const ok = (cond, msg) => { if (!cond) fail(msg); };

// 1) Every generator self-consistency across seeds
let taskCount = 0;
const promptVariety = new Map();
const answerVariety = new Map();
for (const gen of GENERATOR_LIST) {
  promptVariety.set(gen.id, new Set());
  answerVariety.set(gen.id, new Set());
  for (let seed = 1; seed <= 25; seed++) {
    let task;
    try { task = generateTask(gen.id, seed); } catch (err) { fail(`${gen.id}: seed ${seed} threw ${err.stack}`); continue; }
    taskCount++;
    ok(task.id === `${gen.id}:${seed}`, `${gen.id}: bad id`);
    ok(task.generator === gen.id, `${gen.id}: generator field mismatch`);
    ok(typeof task.prompt === 'string' && task.prompt.length > 10, `${gen.id}/${seed}: prompt missing`);
    ok(Array.isArray(task.hints) && task.hints.length >= 2, `${gen.id}/${seed}: expected >=2 hints`);
    ok(typeof task.solution === 'string' && task.solution.length > 15, `${gen.id}/${seed}: solution missing`);
    ok(typeof task.insight === 'string' && task.insight.length > 5, `${gen.id}/${seed}: insight missing`);
    ok(['numeric', 'choice'].includes(task.type), `${gen.id}/${seed}: bad type`);
    promptVariety.get(gen.id).add(task.prompt);
    if (task.type === 'numeric') {
      ok(Number.isFinite(task.answer), `${gen.id}/${seed}: non-finite answer`);
      ok(typeof task.display === 'string' && task.display.length > 0, `${gen.id}/${seed}: display missing`);
      ok(task.hints.every((h) => typeof h === 'string' && h.trim()), `${gen.id}/${seed}: empty hint`);
      ok(task.solution && !task.solution.includes('undefined') && !task.solution.includes('NaN'), `${gen.id}/${seed}: suspicious solution`);
      answerVariety.get(gen.id).add(String(task.answer));
      const canon = canonicalAnswer(task);
      const g = gradeTask(task, canon);
      ok(g.correct, `${gen.id}/${seed}: canonical answer '${canon}' rejected (expected ${task.answer}, display ${task.display})`);
      const wrong = gradeTask(task, 'definitely-not-a-number');
      ok(!wrong.correct, `${gen.id}/${seed}: garbage accepted`);
      for (const m of task.mistakes || []) {
        ok(Number.isFinite(m.value), `${gen.id}/${seed}: non-finite mistake value`);
        ok(Math.abs(m.value - task.answer) > 1e-9, `${gen.id}/${seed}: mistake equals answer (${m.value})`);
        const dm = gradeTask(task, String(m.value));
        ok(!dm.correct, `${gen.id}/${seed}: mistake value ${m.value} graded correct`);
        ok(dm.feedback && dm.feedback.length > 10, `${gen.id}/${seed}: mistake ${m.label} lacks feedback`);
        ok(dm.label === m.label, `${gen.id}/${seed}: mistake diagnosis did not match ${m.label} (got ${dm.label})`);
      }
    } else {
      ok(Array.isArray(task.options) && task.options.length >= 2, `${gen.id}/${seed}: choice options missing`);
      ok(new Set(task.options).size === task.options.length, `${gen.id}/${seed}: duplicate choice options`);
      ok(Number.isInteger(task.correctIndex) && task.correctIndex >= 0 && task.correctIndex < task.options.length, `${gen.id}/${seed}: bad correctIndex`);
      answerVariety.get(gen.id).add(String(task.correctIndex));
      const g = gradeTask(task, String.fromCharCode(65 + task.correctIndex));
      ok(g.correct, `${gen.id}/${seed}: canonical choice answer rejected`);
      for (const m of task.mistakes || []) {
        ok(Number.isInteger(m.option) && m.option >= 0 && m.option < task.options.length, `${gen.id}/${seed}: bad mistake option`);
        ok(m.option !== task.correctIndex, `${gen.id}/${seed}: mistake option is correct`);
        const dm = gradeTask(task, String(m.option + 1));
        ok(!dm.correct, `${gen.id}/${seed}: wrong option ${m.option + 1} graded correct`);
        ok(dm.feedback && dm.feedback.length > 8, `${gen.id}/${seed}: choice wrong option lacks feedback`);
      }
    }
    // determinism
    const again = generateTask(gen.id, seed);
    ok(again.prompt === task.prompt && again.answer === task.answer, `${gen.id}/${seed}: not deterministic`);
  }
  ok(promptVariety.get(gen.id).size >= 5, `${gen.id}: low prompt variety (${promptVariety.get(gen.id).size})`);
  ok(answerVariety.get(gen.id).size >= 3, `${gen.id}: low answer variety (${answerVariety.get(gen.id).size})`);
}

// 2) Quiz + daily mix checks
for (let seed = 1; seed <= 20; seed++) {
  const quiz = generateQuiz({ seed, count: 8 });
  ok(quiz.length === 8, `generateQuiz seed ${seed}: expected 8, got ${quiz.length}`);
  ok(new Set(quiz.map((t) => t.generator)).size >= 5, `generateQuiz seed ${seed}: low variety`);
  ok(quiz.some((t) => t.type === 'choice'), `generateQuiz seed ${seed}: no choice task`);
  const daily = buildDailyQuiz({ seed, count: 8, curatedCount: 2 });
  ok(daily.length === 8, `daily seed ${seed}: expected 8, got ${daily.length}`);
  ok(daily.filter((t) => t.source === 'curated').length === 2, `daily seed ${seed}: curated count mismatch`);
  ok(new Set(daily.map((t) => t.topic)).size >= 4, `daily seed ${seed}: not enough topic variety`);
  for (const task of daily) {
    const canon = canonicalAnswer(task);
    ok(gradeTask(task, canon).correct, `daily seed ${seed}: ${task.generator} canonical rejected`);
    for (const m of task.mistakes || []) {
      const raw = task.type === 'choice' ? String(m.option + 1) : String(m.value);
      const g = gradeTask(task, raw);
      ok(!g.correct, `daily seed ${seed}: ${task.generator} mistake graded correct`);
    }
  }
}

// 3) Curated problems sanity
ok(INTERESTING_PROBLEMS.problems.length >= 30, 'expected 30+ curated problems');
for (const p of INTERESTING_PROBLEMS.problems) {
  const t = normalizeProblem(p);
  ok(t && t.prompt && t.solution && t.hints.length >= 2, `problem ${p.id}: incomplete`);
  ok(gradeTask(t, canonicalAnswer(t)).correct, `problem ${p.id}: canonical answer rejected`);
  for (const m of p.mistakes || []) {
    const raw = t.type === 'choice' ? String(m.option + 1) : String(m.value);
    const g = gradeTask(t, raw);
    ok(!g.correct, `problem ${p.id}: mistake ${m.label} graded correct`);
    ok(g.feedback && g.feedback.length > 15, `problem ${p.id}: mistake ${m.label} has weak feedback`);
  }
  const n = normalizeProblem(p);
  // choice problems store answer index; normalize uses that
  void n;
}

// 4) Content references: course JSON vs generators/problems/animations
const calc = JSON.parse(fs.readFileSync(path.resolve(ROOT, 'course/calculus_course.json'), 'utf8'));
const extra = JSON.parse(fs.readFileSync(path.resolve(ROOT, 'course/extra_lessons.json'), 'utf8'));
const animIds = new Set(ANIMATION_LIST.map((a) => a.id));
const problemIds = new Set(INTERESTING_PROBLEMS.problems.map((p) => p.id));
const genIds = new Set(GENERATOR_IDS);
const lessonIds = new Set();
for (const course of [calc, extra]) {
  for (const m of course.modules) {
    for (const id of m.lessons) ok(!lessonIds.has(id), `duplicate lesson ${id}`), lessonIds.add(id);
  }
  for (const lesson of course.lessons) {
    ok(lessonIds.has(lesson.id), `lesson ${lesson.id} not in modules`);
    ok(lesson.sections.length >= 3, `lesson ${lesson.id}: too few sections`);
    ok(lesson.examples.length >= 1, `lesson ${lesson.id}: no examples`);
    ok(lesson.commonMistakes.length >= 2, `lesson ${lesson.id}: too few common mistakes`);
    ok(lesson.practice.generators.every((id) => genIds.has(id)), `lesson ${lesson.id}: unknown generator refs ${lesson.practice.generators.filter((id) => !genIds.has(id))}`);
    ok(lesson.practice.interesting.every((id) => problemIds.has(id)), `lesson ${lesson.id}: unknown problem refs ${lesson.practice.interesting.filter((id) => !problemIds.has(id))}`);
    if (lesson.animation) {
      ok(animIds.has(lesson.animation.id), `lesson ${lesson.id}: unknown animation ${lesson.animation.id}`);
    }
    for (const s of lesson.sections) {
      ok(s.heading && s.body, `lesson ${lesson.id}: section missing heading/body`);
    }
  }
}
for (const lesson of [...calc.lessons, ...extra.lessons]) {
  // every animation is used by a lesson and every lesson animation exists
  void lesson;
}
const referencedAnims = new Set();
for (const course of [calc, extra]) for (const l of course.lessons) if (l.animation) referencedAnims.add(l.animation.id);
for (const id of animIds) ok(referencedAnims.has(id), `animation ${id} is not referenced by any lesson`);

// 5) TeX-light sanity on lesson/problem strings: balanced $ signs and no stray crude placeholders
function checkMathDelimiters(label, text) {
  if (typeof text !== 'string') return;
  const count = (text.match(/(?<!\\)\$/g) || []).length;
  ok(count % 2 === 0, `${label}: odd number of $ delimiters`);
  ok(!/\bNaN\b/.test(text), `${label}: contains NaN`);
}
for (const course of [calc, extra]) {
  for (const l of course.lessons) {
    checkMathDelimiters(`lesson ${l.id} hook`, l.hook);
    for (const s of l.sections) checkMathDelimiters(`lesson ${l.id} / ${s.heading}`, s.body);
    for (const e of l.examples) {
      checkMathDelimiters(`lesson ${l.id} example ${e.title}`, e.problem);
      e.steps.forEach((st, i) => checkMathDelimiters(`lesson ${l.id} example ${e.title} step ${i}`, st));
    }
  }
}
for (const p of INTERESTING_PROBLEMS.problems) {
  checkMathDelimiters(`problem ${p.id} prompt`, p.prompt);
  checkMathDelimiters(`problem ${p.id} solution`, p.solution);
  p.hints.forEach((h, i) => checkMathDelimiters(`problem ${p.id} hint ${i}`, h));
}

const byTopic = {};
for (const g of GENERATOR_LIST) byTopic[g.topic] = (byTopic[g.topic] || 0) + 1;

if (failures) {
  console.error(`\n${failures} check(s) failed.`);
  process.exit(1);
}
console.log(`MathNX content selftest: OK ✓`);
console.log(`  ${GENERATOR_LIST.length} generators · ${taskCount} generated tasks checked (25 seeds each)`);
console.log(`  ${INTERESTING_PROBLEMS.problems.length} curated interesting problems`);
console.log(`  ${calc.lessons.length} calculus lessons + ${extra.lessons.length} extra lessons`);
console.log(`  ${ANIMATION_LIST.length} animated explanations`);
console.log(`  topics: ${Object.entries(byTopic).map(([k, v]) => `${k}(${v})`).join(' · ')}`);
