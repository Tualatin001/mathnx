#!/usr/bin/env node
/* Automated content-quality audit for the MathNX/Lattice material.
 * Reads the live app's data modules and checks for:
 *  - schema / answer / diagnosis problems across generated families
 *  - unsupported TeX commands (via the app's own renderer)
 *  - suspicious strings (NaN/undefined, double signs, raw placeholders)
 *  - curated problem and lesson quality metrics
 * Run: node aux/polish/audit_content.mjs
 */
import fs from 'node:fs';
import { execFileSync } from 'node:child_process';
import { generateQuestions, generateDailyMix, TOPIC_IDS, QUIZ_TOPICS, getTopicGenerators, allGenerators } from '../../js/quiz/banks.js';
import { CURATED_BANK_DEFS } from '../../js/quiz/curated.js';
import { CURATED_GOLD_DEFS } from '../../js/quiz/curated_gold.js';
import { CALC_UNITS } from '../../js/quiz/calculus.js';
import { CALCULUS_COURSE } from '../../js/quiz/calc_course.js';
import { EXTRA_LESSONS } from '../../js/quiz/extra_lessons.js';
import { parseNumericAnswer, questionAnswerCorrect, diagnoseMistake, createRng } from '../../js/quiz/core.js';
import { renderMathText, renderInlineMathText } from '../../js/math/tex.js';

const report = { summary: {}, problems: [], warnings: [], families: [], curated: [], lessons: [] };
const addProblem = (area, msg, detail = '') => report.problems.push({ area, msg, detail: String(detail).slice(0, 240) });
const addWarning = (area, msg, detail = '') => report.warnings.push({ area, msg, detail: String(detail).slice(0, 240) });

const UNSUPPORTED_RE = /class="tex-text">(dot|bar|overline|mapsto|bigl|bigr|implies|operatorname|frac|sqrt|vec|hat|tfrac|dfrac)<\/span>/;
const SUSPICIOUS_RE = /\bundefined\b|\bNaN\b|\$\$?[^$]*\$\$?/;

function textChecks(area, id, text) {
  if (typeof text !== 'string' || !text) return;
  if (/\bNaN\b/.test(text)) addProblem(area, `${id}: placeholder text`, text);
  if (/\+-|--\d/.test(text)) addWarning(area, `${id}: double sign in TeX text`, text.match(/.{0,22}?(?:\+-|--\d).{0,22}/)?.[0] || '');
  const html = renderMathText(text) + '\n' + renderInlineMathText(text);
  const m = html.match(UNSUPPORTED_RE);
  if (m) addProblem(area, `${id}: unsupported TeX command ${m[1]}`, text.match(new RegExp(`\\\\${m[1]}.{0,40}`))?.[0] || '');
}

// ---------------------------------------------------------------------------
// 1) Procedural generator families: call every registered generator directly
// across levels 1-3 × 6 seeds so no family is under-sampled by random draws.
const allGens = allGenerators();
const familyMap = new Map(allGens.map((g) => [g.id, { id: g.id, topic: g.topic, unit: g.unit || null, samples: 0, mistakes: 0, numeric: 0, choice: 0, promptLens: [], solLens: [], hintLens: [], prompts: new Set() }]));
let totalQ = 0;
for (const g of allGens) {
  const fam = familyMap.get(g.id);
  for (const level of [1, 2, 3]) {
    for (let seed = 0; seed < 6; seed++) {
      let q;
      try {
        const rng = createRng(`audit:${g.id}:${level}:${seed}`);
        q = g.gen(rng, level);
      } catch (err) { addProblem('generators', `${g.id}: threw`, err.stack || err.message); continue; }
      if (!q) { addProblem('generators', `${g.id}: returned null`, ''); continue; }
      totalQ++;
      fam.samples++;
      const id = g.id;
      q.generatorId = q.generatorId || id;
      if (!q.prompt || !q.solution || !q.hints?.length) addProblem('generators', `${id}: missing prompt/solution/hints`, q.title || '');
      if (q.type === 'numeric') {
        fam.numeric++;
        if (!Number.isFinite(q.answer)) addProblem('generators', `${id}: non-finite answer`, q.answer);
        if (!questionAnswerCorrect(q, { parsed: parseNumericAnswer(String(q.answer)) })) addProblem('generators', `${id}: canonical answer rejected`, `${q.answer} / ${q.answerDisplay}`);
        if (q.tolerance != null && !(q.tolerance > 0)) addProblem('generators', `${id}: bad tolerance`, q.tolerance);
        for (const m of q.mistakes || []) {
          fam.mistakes++;
          if (!Number.isFinite(m.value) || !m.reason) addProblem('generators', `${id}: bad mistake entry`, JSON.stringify(m));
          if (questionAnswerCorrect(q, { parsed: parseNumericAnswer(String(m.value)) })) addProblem('generators', `${id}: mistake value equals answer`, m.value);
          if (!diagnoseMistake(q, { raw: String(m.value), parsed: parseNumericAnswer(String(m.value)) })) addProblem('generators', `${id}: mistake not diagnosed`, `${m.tag || ''} ${m.value}`);
        }
      } else if (q.type === 'choice') {
        fam.choice++;
        if (!Array.isArray(q.options) || q.options.length < 2) addProblem('generators', `${id}: fewer than 2 options`, q.options?.length);
        if (!(q.correctIndex >= 0 && q.correctIndex < (q.options?.length || 0))) addProblem('generators', `${id}: invalid correctIndex`, q.correctIndex);
        if (new Set((q.options || []).map((o) => o.source || o.html)).size !== (q.options || []).length) addProblem('generators', `${id}: duplicate options`, JSON.stringify((q.options || []).map((o) => o.source)));
        for (const [i, o] of (q.options || []).entries()) {
          if (!o.reason) addProblem('generators', `${id}: option lacks reason`, i);
          if (i !== q.correctIndex && /does not match the condition|not correct/i.test(o.reason || '')) addWarning('generators', `${id}: generic distractor reason`, o.reason);
        }
        for (const m of q.mistakes || []) fam.mistakes++;
      } else {
        addProblem('generators', `${id}: unknown type`, q.type);
      }
      if (q.prompt && q.prompt.length > 520) addWarning('generators', `${id}: long prompt (${q.prompt.length} chars)`, q.prompt.slice(0, 120));
      if (q.solution && q.solution.length > 1100) addWarning('generators', `${id}: very long solution (${q.solution.length} chars)`, q.prompt.slice(0, 80));
      if (q.hints && q.hints.some((h) => h.length > 260)) addWarning('generators', `${id}: long hint`, q.hints.find((h) => h.length > 260));
      fam.promptLens.push(q.prompt.length);
      fam.solLens.push(q.solution.length);
      fam.hintLens.push(q.hints.length);
      fam.prompts.add(q.prompt);
      for (const t of [q.prompt, q.solution, ...(q.hints || []), ...(q.mistakes || []).map((m) => `${m.reason || ''} ${m.hint || ''}`), ...(q.options || []).map((o) => `${o.source || ''} ${o.reason || ''}`)]) {
        textChecks('generators', id, t);
      }
    }
  }
}
const avg = (a) => (a.length ? Math.round(a.reduce((x, y) => x + y, 0) / a.length) : 0);
for (const fam of familyMap.values()) {
  report.families.push({
    id: fam.id, topic: fam.topic, unit: fam.unit, numeric: fam.numeric, choice: fam.choice,
    mistakesPerSample: fam.samples ? +(fam.mistakes / fam.samples).toFixed(2) : 0,
    avgPromptLen: avg(fam.promptLens), avgSolutionLen: avg(fam.solLens), avgHints: avg(fam.hintLens),
    distinctPrompts: fam.prompts.size, samples: fam.samples,
  });
  if (fam.mistakes === 0 && fam.choice === 0) addWarning('generators', `${fam.id}: no mistake-specific diagnoses`, fam.topic);
  if (fam.choice > 0 && fam.numeric > 0 && fam.samples && Array.from(fam.prompts).length === 1) addWarning('generators', `${fam.id}: single fixed prompt`, fam.topic);
}

// Daily mix composition/variety
for (let i = 0; i < 12; i++) {
  const mix = generateDailyMix({ seed: `audit-daily-${i}`, count: 10 });
  if (mix.length !== 10) addProblem('daily', `daily mix seed ${i}: expected 10`, mix.length);
  if (new Set(mix.map((q) => q.topic)).size < 5) addWarning('daily', `daily mix seed ${i}: low topic variety`, new Set(mix.map((q) => q.topic)).size);
  if (mix.filter((q) => q.meta?.curated).length < 2) addWarning('daily', `daily mix seed ${i}: fewer than 2 curated gems`, mix.filter((q) => q.meta?.curated).length);
}

// ---------------------------------------------------------------------------
// 2) Curated problem quality metrics
// ---------------------------------------------------------------------------
for (const def of [...CURATED_BANK_DEFS, ...CURATED_GOLD_DEFS]) {
  const q = def.gen({ next: () => 0.5 }, 2);
  const meta = q.meta || {};
  report.curated.push({
    id: def.subtopic, topic: def.topic, type: q.type, title: q.title,
    promptLen: q.prompt.length, solutionLen: q.solution.length,
    hints: q.hints.length, mistakes: q.mistakes?.length || (q.type === 'choice' ? (q.options?.length || 1) - 1 : 0),
    clues: /[?]/.test(q.prompt) ? '?' : '',
    answer: q.answerDisplay,
    hasInsight: Boolean(q.explain),
  });
  if (q.prompt.length > 420) addWarning('curated', `${def.subtopic}: long prompt (${q.prompt.length})`, q.prompt.slice(0, 100));
  if (q.solution.length > 1200) addWarning('curated', `${def.subtopic}: long solution (${q.solution.length})`, '');
  if ((q.hints || []).length < 2) addWarning('curated', `${def.subtopic}: fewer than 2 hints`, '');
  if (q.type === 'numeric' && !(q.mistakes || []).length) addWarning('curated', `${def.subtopic}: no numeric mistake diagnoses`, '');
  for (const t of [q.prompt, q.solution, ...(q.hints || []), ...(q.mistakes || []).map((m) => m.reason || ''), ...(q.options || []).map((o) => `${o.source || ''} ${o.reason || ''}`)]) {
    textChecks('curated', def.subtopic, t);
  }
}
// duplicate curated titles/subtopics
const curatedTitles = new Map();
for (const c of report.curated) {
  const k = c.title.toLowerCase();
  if (curatedTitles.has(k)) addWarning('curated', `duplicate title ${c.title}`, c.id);
  curatedTitles.set(k, c.id);
}

// ---------------------------------------------------------------------------
// 3) Lessons: main CALC_UNITS + deep-dive 12 + extra 6 + lab lessons
// ---------------------------------------------------------------------------
function scanLesson(area, id, l) {
  if (!l) return;
  const texts = [];
  if (typeof l === 'string') texts.push(l);
  else {
    if (l.intro) texts.push(l.intro);
    if (l.hook) texts.push(l.hook);
    for (const k of ['bigIdeas', 'objectives', 'formulas', 'pitfalls', 'recap']) if (Array.isArray(l[k])) texts.push(...l[k]);
    if (l.example) { texts.push(l.example.title || '', l.example.problem || '', ...(l.example.steps || []), l.example.answer || ''); }
    for (const s of l.sections || []) { texts.push(s.heading || '', s.body || '', ...(s.bullets || [])); }
    for (const e of l.examples || []) { texts.push(e.title || '', e.problem || '', ...(e.steps || []), e.answer || '', e.takeaway || ''); }
    for (const m of l.commonMistakes || []) texts.push(m.mistake || '', m.why || '', m.fix || '');
    for (const m of l.commonMistakes || []) texts.push(m.mistake || '', m.why || '', m.fix || '');
    for (const f of l.furtherReading || []) texts.push(f.label || '', f.note || '');
  }
  const words = texts.join(' ').split(/\s+/).filter(Boolean).length;
  report.lessons.push({ area, id, title: l.title || id, words, formulas: (l.formulas || []).length, sections: (l.sections || []).length, examples: (l.examples || []).length + (l.example ? 1 : 0), mistakes: (l.commonMistakes || l.pitfalls || []).length });
  for (const t of texts) {
    textChecks('lessons', id, t);
    if (typeof t === 'string' && t.length > 900) addWarning('lessons', `${id}: long section/paragraph (${t.length} chars)`, t.slice(0, 100));
    // Common typo / markup risks
    if (typeof t === 'string' && /\*\*[^*]+\*\*$/.test(t) === false && detectUnbalancedBold(t)) addWarning('lessons', `${id}: unbalanced bold markup`, t.slice(0, 100));
  }
  if (words > 1400) addWarning('lessons', `${id}: very long lesson (${words} words)`, l.title || '');
}
function detectUnbalancedBold(s) { return (s.match(/\*\*/g) || []).length % 2 === 1; }
for (const u of CALC_UNITS) scanLesson('calc-unit', u.id, u.lesson);
for (const c of [CALCULUS_COURSE, EXTRA_LESSONS]) for (const l of c.lessons) scanLesson(c.id, l.id, l);

// ---------------------------------------------------------------------------
// 4) Exam bank (canonical lattice-rs/data/exams.yaml) TeX + structure
// ---------------------------------------------------------------------------
try {
  const examYaml = new URL('../../lattice-rs/data/exams.yaml', import.meta.url).pathname;
  const exams = JSON.parse(execFileSync('python3', [
    '-c',
    'import sys, json, yaml; print(json.dumps(yaml.safe_load(open(sys.argv[1]))["exams"]))',
    examYaml,
  ], { encoding: 'utf8' }));
  const prompts = new Map();
  for (const ex of exams) {
    for (const q of ex.questions) {
      const id = `${ex.id}/${q.id}`;
      if (!q.prompt || !q.solution) addProblem('exams', `${id}: missing prompt/solution`);
      for (const t of [q.prompt, q.solution, ...(q.hints || []), q.suggestion_wrong || '', q.suggestion_right || '', ...(q.options || [])]) textChecks('exams', id, t);
      const norm = q.prompt.replace(/\s+/g, ' ').trim().toLowerCase();
      if (prompts.has(norm)) addWarning('exams', `duplicate prompt across exams: ${id}`, prompts.get(norm));
      prompts.set(norm, id);
      if (q.type === 'numeric') {
        if (!Number.isFinite(q.answer)) addProblem('exams', `${id}: non-finite answer`);
        const disp = String(q.display || '').replace(/[−–—]/g, '-');
        const parsed = parseNumericAnswer(disp);
        if (parsed == null) {
          // Fraction in plain text like 3/5 is parseable; if display has text/units, allowed but warn only if looks numeric mismatch
          if (/^[\d\s./+-]+$/.test(disp)) addWarning('exams', `${id}: numeric display not parseable by grader`, q.display);
        } else if (Math.abs(parsed - q.answer) > Math.max(q.tolerance ?? 1e-6, 1e-9)) {
          addProblem('exams', `${id}: display ${q.display} disagrees with answer ${q.answer}`, '');
        }
      } else {
        const n = q.options?.length || 0;
        if (!(q.answer_index >= 0 && q.answer_index < n)) addProblem('exams', `${id}: answer_index out of range`, `${q.answer_index}/${n}`);
        if (new Set(q.options || []).size !== n) addWarning('exams', `${id}: duplicate options`, '');
      }
      if ((q.hints || []).length === 0) addWarning('exams', `${id}: no hints`, '');
      if (!q.suggestion_wrong || !q.suggestion_right) addWarning('exams', `${id}: missing suggestion`, '');
    }
  }
  report.summary.exams = { papers: exams.length, questions: exams.reduce((a, e) => a + e.questions.length, 0) };
} catch (err) {
  addWarning('exams', `could not parse exam bank: ${err.message}`);
}

// ---------------------------------------------------------------------------
// Summary
// ---------------------------------------------------------------------------
report.summary = {
  ...report.summary,
  topics: TOPIC_IDS.length,
  generators: allGenerators().length,
  generatedTasksChecked: totalQ,
  familiesWithNoMistakes: report.families.filter((f) => f.mistakesPerSample === 0 && f.choice === 0).length,
  curated: report.curated.length,
  lessons: report.lessons.length,
  problems: report.problems.length,
  warnings: report.warnings.length,
};
const out = new URL('./content_audit_report.json', import.meta.url);
fs.writeFileSync(out, JSON.stringify(report, null, 2));
console.log('Audit summary:', report.summary);
if (report.problems.length) {
  console.log('\nPROBLEMS:');
  for (const p of report.problems.slice(0, 40)) console.log(` - [${p.area}] ${p.msg} :: ${p.detail}`);
}
const warnByArea = {};
for (const w of report.warnings) warnByArea[w.area] = (warnByArea[w.area] || 0) + 1;
console.log('\nWarnings by area:', warnByArea);
const warnGroups = new Map();
for (const w of report.warnings) {
  const kind = w.msg.replace(/^[^:]+: /, '').replace(/\(\d+ chars\)/, '(N chars)');
  if (!warnGroups.has(kind)) warnGroups.set(kind, []);
  warnGroups.get(kind).push(w);
}
for (const [kind, items] of [...warnGroups.entries()].sort((a, b) => b[1].length - a[1].length)) {
  console.log(`  ${items.length}× ${kind}  e.g. ${items[0].area} ${items[0].detail.slice(0, 100)}`);
}
console.log('\nFull JSON report:', 'aux/polish/content_audit_report.json');
