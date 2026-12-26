/* Verify the integration modules against the main app's quiz schema/helpers. */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  parseNumericAnswer, questionAnswerCorrect, diagnoseMistake, createRng,
} from '../../../js/quiz/core.js';
import { CURATED_BANK_DEFS, getCuratedPool } from './curated_bank.js';
import { LAB_LESSONS, LAB_ANIMATIONS } from './lab_lessons.js';
import { renderMathText, renderInlineMathText } from '../../../js/math/tex.js';

const HERE = path.dirname(fileURLToPath(import.meta.url));
let failures = 0;
const fail = (m) => { failures++; console.error('FAIL:', m); };
const ok = (c, m) => { if (!c) fail(m); };
const rng = createRng('integration-test');

let numeric = 0, choice = 0, mistakeCount = 0;
for (const def of CURATED_BANK_DEFS) {
  let q;
  try { q = def.gen(rng, 2); } catch (err) { fail(`${def.id}: threw ${err.stack}`); continue; }
  ok(q && q.prompt && q.solution && Array.isArray(q.hints) && q.hints.length >= 2, `${def.id}: missing core fields`);
  ok(q.topic && q.subtopic && q.title, `${def.id}: missing metadata`);
  // prompt/solution render cleanly
  const html = renderMathText(q.prompt) + renderMathText(q.solution);
  ok(html && !html.includes('undefined') && !html.includes('NaN'), `${def.id}: bad rendered HTML`);
  if (q.type === 'numeric') {
    numeric++;
    ok(Number.isFinite(q.answer), `${def.id}: bad answer`);
    const raw = String(q.answer);
    const parsed = parseNumericAnswer(raw);
    ok(questionAnswerCorrect(q, { parsed }), `${def.id}: answer ${raw} not accepted`);
    for (const m of q.mistakes || []) {
      mistakeCount++;
      ok(Number.isFinite(m.value) && m.reason, `${def.id}: bad mistake entry`);
      const mv = parseNumericAnswer(String(m.value));
      ok(!questionAnswerCorrect(q, { parsed: mv }), `${def.id}: mistake ${m.value} graded correct`);
      const diag = diagnoseMistake(q, { raw: String(m.value), parsed: mv });
      ok(diag && diag.reason && diag.reason.length > 10, `${def.id}: mistake ${m.tag} not diagnosed`);
      ok(diag.title.includes(m.tag), `${def.id}: diagnosis title missing tag (${diag.title} vs ${m.tag})`);
    }
  } else {
    choice++;
    ok(Array.isArray(q.options) && q.options.length >= 2, `${def.id}: missing options`);
    ok(q.correctIndex >= 0 && q.correctIndex < q.options.length, `${def.id}: bad correctIndex`);
    ok(questionAnswerCorrect(q, { chosenIndex: q.correctIndex }), `${def.id}: correct option not accepted`);
    const correctOpt = q.options[q.correctIndex];
    ok(correctOpt.reason, `${def.id}: correct option lacks reason`);
    q.options.forEach((o, i) => {
      ok(o.source && o.reason, `${def.id}: option ${i} missing source/reason`);
      if (i !== q.correctIndex) {
        mistakeCount++;
        const diag = diagnoseMistake(q, { chosenIndex: i });
        ok(diag && diag.reason && diag.specific, `${def.id}: wrong option ${i} lacks diagnosis`);
      }
    });
  }
}
ok(CURATED_BANK_DEFS.length === 32, `expected 32 curated defs, got ${CURATED_BANK_DEFS.length}`);
ok(getCuratedPool('calculus').length >= 8, 'few curated calculus defs');

// Lab lessons shape + TeX rendering
const expectedLabs = ['trig', 'complex', 'quaternion', 'geometry', 'graphs', 'numbertheory'];
for (const lab of expectedLabs) {
  const l = LAB_LESSONS[lab];
  ok(l, `missing lab lesson ${lab}`);
  if (!l) continue;
  ok(l.intro && l.bigIdeas.length >= 2 && l.formulas.length >= 2 && l.example.steps.length >= 2 && l.pitfalls.length >= 2, `${lab}: lesson incomplete`);
  for (const f of l.formulas) {
    ok(f.includes('$'), `${lab}: formula should be TeX: ${f}`);
    const html = renderInlineMathText(f);
    ok(html && !/class="tex-text">(frac|sqrt|lim|sin|cos|theta|cdot|le|ge|pmod|equiv)/.test(html), `${lab}: unsupported TeX in formula: ${f}`);
  }
  for (const s of l.example.steps) {
    ok(renderInlineMathText(s), `${lab}: example step render failed`);
  }
}
for (const [lab, anim] of Object.entries(LAB_ANIMATIONS)) {
  ok(LAB_LESSONS[lab], `LAB_ANIMATIONS key ${lab} missing lesson`);
  ok(typeof anim === 'string' && anim.length > 2, `LAB_ANIMATIONS[${lab}] invalid`);
}

// Check generated bank for unsupported TeX commands (outside text{} spans)
for (const def of CURATED_BANK_DEFS) {
  const q = def.gen(rng, 2);
  const texts = [q.prompt, q.solution, ...(q.hints || []), ...(q.options || []).map((o) => o.source || ''), ...(q.mistakes || []).map((m) => m.reason || '')];
  for (const t of texts) {
    const html = renderMathText(String(t || ''));
    ok(!/class="tex-text">(dot|bar|mapsto|bigl|bigr|operatorname|frac|sqrt)<\/span>/.test(html), `${def.id}: unsupported TeX command in ${String(t).slice(0, 60)}`);
  }
}

if (failures) { console.error(`\n${failures} integration check(s) failed.`); process.exit(1); }
console.log('MathNX → Lattice integration selftest: OK ✓');
console.log(`  ${CURATED_BANK_DEFS.length} curated generators (${numeric} numeric, ${choice} choice) · ${mistakeCount} mistake-specific diagnoses verified`);
console.log(`  ${Object.keys(LAB_LESSONS).length} lab lessons · ${Object.keys(LAB_ANIMATIONS).length} lab animation links`);
console.log('  topics:', Object.entries(getCuratedPool().reduce((a, d) => { a[d.topic] = (a[d.topic] || 0) + 1; return a; }, {})).map(([k, v]) => `${k}(${v})`).join(' · '));
