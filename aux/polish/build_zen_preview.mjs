#!/usr/bin/env node
/* Build a self-contained reference prototype of the calm task experience:
 *   aux/polish/zen_study.html
 * Pre-renders TeX with the app's own renderer, then embeds a tiny vanilla
 * interaction loop. No dependencies, works from file://.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { renderMathText, renderInlineMathText } from '../../js/math/tex.js';
import { INTERESTING_PROBLEMS } from '../newversion/problems/interesting_problems.js';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const byId = Object.fromEntries(INTERESTING_PROBLEMS.problems.map((p) => [p.id, p]));

function prepProblem(p) {
  const base = {
    id: p.id,
    title: p.title,
    topic: p.topic,
    type: p.type,
    prompt: renderMathText(p.prompt),
    hints: p.hints.map((h) => renderInlineMathText(h)),
    solution: renderMathText(p.solution),
    insight: renderInlineMathText(p.insight),
    minutes: p.minutes,
  };
  if (p.type === 'choice') {
    return {
      ...base,
      options: p.options.map((o, i) => ({
        html: renderInlineMathText(o),
        correct: i === p.answer,
        reason: renderInlineMathText(i === p.answer ? p.insight : (p.optionFeedback?.[i] || 'Not this one.')),
      })),
    };
  }
  return {
    ...base,
    answer: p.answer,
    display: p.display,
    tolerance: p.tolerance ?? 1e-4,
    mistakes: (p.mistakes || []).map((m) => ({
      value: m.value,
      label: m.label,
      feedback: renderInlineMathText(m.feedback),
      hint: renderInlineMathText(m.hint || ''),
    })),
  };
}

const tasks = [
  prepProblem(byId['ladder-slide']),
  prepProblem(byId['quaternion-body-diagonal']),
  prepProblem(byId['cooling-coffee']),
  prepProblem(byId['circle-lens']),
];

const html = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Lattice · Quiet practice (reference)</title>
<style>
:root {
  --bg: #F7F4EC; --ink: #24312C; --ink-2: #53635C; --muted: #89958F;
  --line: #E4DED1; --line-strong: #CFC7B6; --panel: #FCFAF5;
  --accent: #2F5D50; --accent-soft: #E6EEE9;
  --coral: #B4533A; --coral-soft: #F7E9E3;
  --emerald: #2E7A5E; --emerald-soft: #E5F0EA;
  --amber: #9A6B17; --amber-soft: #F6EFDF;
  --serif: 'Iowan Old Style', 'Palatino Linotype', Georgia, 'Times New Roman', serif;
  --sans: ui-sans-serif, system-ui, -apple-system, 'Segoe UI', 'Helvetica Neue', sans-serif;
  --mono: ui-monospace, 'SF Mono', Menlo, Consolas, monospace;
}
* { box-sizing: border-box; }
html, body { margin: 0; min-height: 100%; }
body {
  background:
    radial-gradient(1100px 500px at 50% -12%, #FFFDF7 0%, rgba(255,253,247,0) 70%),
    var(--bg);
  color: var(--ink); font-family: var(--sans); -webkit-font-smoothing: antialiased;
  min-height: 100vh; display: flex; flex-direction: column;
}
button, input { font: inherit; color: inherit; }
button { cursor: pointer; }
.zen-top {
  display: flex; align-items: center; justify-content: space-between; gap: 20px;
  padding: 22px clamp(20px, 4vw, 48px); max-width: 1080px; width: 100%; margin: 0 auto;
}
.zen-brand { display: inline-flex; align-items: baseline; gap: 10px; text-decoration: none; color: var(--ink); }
.zen-brand strong { font-family: var(--serif); font-weight: 600; font-size: 20px; letter-spacing: -0.02em; }
.zen-brand span { font-size: 10px; font-weight: 700; letter-spacing: 0.16em; text-transform: uppercase; color: var(--muted); }
.zen-progress { display: flex; align-items: center; gap: 11px; color: var(--muted); font-size: 11px; font-weight: 650; letter-spacing: 0.04em; }
.zen-dots { display: inline-flex; gap: 7px; }
.zen-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--line-strong); transition: transform .25s ease, background .25s ease; }
.zen-dot.is-current { background: var(--accent); transform: scale(1.35); }
.zen-dot.is-done { background: var(--accent); opacity: .55; }
.zen-dot.is-missed { background: #C89A86; }
.zen-stage { flex: 1; display: flex; justify-content: center; padding: clamp(16px, 5vh, 56px) clamp(20px, 4vw, 40px) 40px; }
.zen-column { width: min(720px, 100%); display: flex; flex-direction: column; justify-content: center; transition: opacity .2s ease; }
.zen-column.is-changing { opacity: 0; }
.zen-kicker { display: flex; align-items: center; gap: 8px; font-size: 10px; font-weight: 750; letter-spacing: 0.16em; text-transform: uppercase; color: var(--muted); margin-bottom: 18px; }
.zen-kicker i { width: 5px; height: 5px; border-radius: 50%; background: var(--accent); display: inline-block; }
.zen-prompt { font-family: var(--serif); font-weight: 500; font-size: clamp(23px, 2.9vw, 31px); line-height: 1.42; letter-spacing: -0.012em; margin: 0 0 30px; color: var(--ink); }
.zen-prompt p { margin: 0 0 12px; }
.zen-prompt p:last-child { margin: 0; }
.zen-prompt .tex, .zen-feedback .tex { font-family: 'Iowan Old Style', Georgia, serif; }
.zen-choices { display: flex; flex-direction: column; gap: 8px; margin: 0 0 16px; }
.zen-choice {
  display: flex; align-items: center; gap: 14px; width: 100%; text-align: left;
  padding: 14px 16px; background: transparent; border: 1px solid var(--line);
  border-radius: 12px; font-size: 15.5px; transition: border-color .15s ease, background .15s ease;
}
.zen-choice:hover:not(:disabled) { border-color: var(--line-strong); background: var(--panel); }
.zen-choice:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
.zen-choice em { font-style: normal; font-family: var(--mono); font-size: 11px; color: var(--muted); width: 14px; flex: none; }
.zen-choice.is-correct { border-color: var(--emerald); background: var(--emerald-soft); }
.zen-choice.is-wrong { border-color: #D9B3A4; background: var(--coral-soft); }
.zen-choice.is-muted { opacity: .45; }
.zen-choice:disabled { cursor: default; }
.zen-input-row { display: flex; align-items: center; gap: 14px; border-bottom: 1.5px solid var(--line-strong); padding: 6px 0 10px; transition: border-color .15s ease; margin-bottom: 10px; }
.zen-input-row:focus-within { border-color: var(--accent); }
.zen-input-row.is-wrong { border-color: var(--coral); }
.zen-input {
  flex: 1; min-width: 0; border: 0; background: transparent; outline: none;
  font-family: var(--serif); font-size: 27px; font-weight: 500; letter-spacing: -0.01em; padding: 4px 0;
}
.zen-input::placeholder { color: #AEB8B2; font-family: var(--sans); font-size: 16px; font-weight: 500; letter-spacing: 0; }
.zen-submit {
  border: 1px solid var(--line-strong); background: transparent; border-radius: 999px;
  padding: 8px 16px; font-size: 12px; font-weight: 700; color: var(--ink-2); transition: all .15s ease;
}
.zen-submit:hover { border-color: var(--accent); color: var(--accent); background: var(--accent-soft); }
.zen-submit:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
.zen-quiet-row { display: flex; justify-content: space-between; align-items: center; gap: 12px; min-height: 26px; margin-bottom: 14px; color: var(--muted); font-size: 11.5px; font-weight: 550; }
.zen-link { border: 0; background: transparent; padding: 0; color: var(--ink-2); font-size: 12px; font-weight: 650; text-decoration: underline; text-decoration-color: var(--line-strong); text-underline-offset: 3px; }
.zen-link:hover { color: var(--accent); text-decoration-color: var(--accent); }
.zen-keys { font-family: var(--mono); font-size: 10.5px; color: var(--muted); opacity: .85; }
.zen-feedback { margin-top: 4px; padding-left: 15px; border-left: 2px solid var(--line-strong); display: flex; flex-direction: column; gap: 7px; font-size: 14px; line-height: 1.55; animation: zenIn .22s ease both; }
.zen-feedback.is-wrong { border-left-color: #D5A08C; }
.zen-feedback.is-correct { border-left-color: var(--emerald); }
.zen-feedback.is-muted { border-left-color: #D8C7A5; color: var(--ink-2); }
.zen-feedback strong { font-size: 12px; font-weight: 750; letter-spacing: 0.04em; text-transform: uppercase; color: var(--coral); }
.zen-feedback.is-correct strong { color: var(--emerald); }
.zen-feedback.is-muted strong { color: var(--amber); }
.zen-feedback p { margin: 0; color: var(--ink-2); }
.zen-feedback .zen-solution { margin-top: 6px; padding: 12px 14px; background: color-mix(in srgb, var(--panel) 78%, transparent); border-radius: 10px; font-size: 13.5px; line-height: 1.55; }
.zen-feedback .zen-solution .zen-mini { display: block; font-size: 10px; font-weight: 750; letter-spacing: 0.12em; text-transform: uppercase; color: var(--muted); margin-bottom: 5px; }
.zen-next-row { margin-top: 18px; display: flex; justify-content: flex-start; animation: zenIn .22s ease both; }
.zen-next { border: 1px solid var(--accent); background: var(--accent); color: #F7F5EE; border-radius: 999px; padding: 10px 20px; font-size: 12.5px; font-weight: 700; display: inline-flex; align-items: center; gap: 8px; }
.zen-next:hover { background: #254C41; border-color: #254C41; }
.zen-next:focus-visible { outline: 2px solid var(--accent); outline-offset: 3px; }
.zen-next kbd { font-family: var(--mono); font-size: 10px; opacity: .7; font-weight: 500; }
.zen-foot { padding: 14px clamp(20px, 4vw, 48px) 24px; max-width: 1080px; width: 100%; margin: 0 auto; display: flex; justify-content: space-between; gap: 16px; color: var(--muted); font-size: 10.5px; font-weight: 550; letter-spacing: 0.02em; }
.zen-foot span { opacity: .8; }
.zen-summary { text-align: left; animation: zenIn .35s ease both; }
.zen-summary .zen-mark { width: 36px; height: 36px; border-radius: 50%; background: var(--accent-soft); color: var(--accent); display: grid; place-items: center; font-size: 16px; margin-bottom: 24px; }
.zen-summary h1 { font-family: var(--serif); font-weight: 500; font-size: clamp(32px, 4vw, 44px); letter-spacing: -0.025em; line-height: 1.12; margin: 0 0 14px; }
.zen-summary p { margin: 0 0 30px; color: var(--ink-2); font-size: 15.5px; line-height: 1.6; max-width: 52ch; font-family: var(--serif); }
.zen-summary-stats { display: flex; gap: 40px; padding: 20px 0 26px; border-top: 1px solid var(--line); border-bottom: 1px solid var(--line); margin-bottom: 28px; }
.zen-summary-stats div strong { display: block; font-family: var(--serif); font-weight: 500; font-size: 30px; letter-spacing: -0.02em; }
.zen-summary-stats div span { font-size: 10px; font-weight: 700; letter-spacing: 0.14em; text-transform: uppercase; color: var(--muted); }
.zen-review { display: flex; flex-direction: column; gap: 10px; margin-bottom: 28px; }
.zen-review-item { display: flex; gap: 10px; align-items: baseline; font-size: 13px; color: var(--ink-2); }
.zen-review-item em { font-style: normal; font-family: var(--mono); font-size: 10px; color: var(--muted); }
.zen-review-item.is-missed { color: var(--coral); }
.tex, .tex-display { font-family: 'STIX Two Text', 'Cambria Math', 'DejaVu Serif', Georgia, serif; font-size: 1.03em; line-height: 1.25; }
.tex-display { margin: 10px 0; text-align: center; }
.tex-frac { display: inline-flex; flex-direction: column; align-items: center; vertical-align: middle; font-size: .82em; line-height: 1.1; margin: 0 .12em; }
.tex-num { padding: 0 .22em .06em; border-bottom: 1px solid currentColor; }
.tex-den { padding: .06em .22em 0; }
.tex-sqrt { display: inline-flex; align-items: stretch; margin: 0 .06em; }
.sqrt-body { border-top: 1px solid currentColor; padding: .04em .12em 0 .08em; margin-top: .12em; }
.tex-matrix { display: inline-flex; align-items: stretch; gap: 4px; vertical-align: middle; margin: 0 .16em; }
.tex-matrix .mat-bracket { width: 7px; flex: none; border: 1.6px solid currentColor; }
.tex-matrix .mat-bracket.left { border-right: none; border-radius: 3.5px 0 0 3.5px; }
.tex-matrix .mat-bracket.right { border-left: none; border-radius: 0 3.5px 3.5px 0; }
.tex-matrix .mat-grid { display: inline-grid; gap: 5px 15px; padding: 3px 5px; align-items: center; justify-items: center; }
.tex-op { font-style: normal; margin-right: .14em; }
.tex-text, .tex-opname { font-family: var(--sans); font-size: .84em; font-weight: 700; }
.tex sup, .tex sub { font-size: .68em; }
.msp { display: inline-block; } .msp.thin { width: .16em; } .msp.med { width: .3em; }
@keyframes zenIn { from { opacity: 0; transform: translateY(4px); } to { opacity: 1; transform: none; } }
@media (max-width: 620px) {
  .zen-top { padding: 16px 18px; }
  .zen-brand span { display: none; }
  .zen-stage { padding-top: 16px; }
  .zen-input { font-size: 23px; }
  .zen-keys { display: none; }
  .zen-summary-stats { gap: 24px; }
  .zen-summary-stats div strong { font-size: 25px; }
}
@media (prefers-reduced-motion: reduce) { * { animation: none !important; transition: none !important; } }
</style>
</head>
<body>
<header class="zen-top">
  <a class="zen-brand" href="#" aria-label="Lattice"><strong>lattice</strong><span>quiet practice</span></a>
  <div class="zen-progress"><span class="zen-dots" id="zen-dots"></span><span id="zen-count">1 of 4</span></div>
</header>
<main class="zen-stage">
  <div class="zen-column" id="zen-column"></div>
</main>
<footer class="zen-foot">
  <span id="zen-foot-note">One task at a time. Nothing else needs your attention.</span>
  <span class="zen-keys" id="zen-keys">No timer · no rush</span>
</footer>
<script>
const TASKS = ${JSON.stringify(tasks)};
(function () {
  const col = document.getElementById('zen-column');
  const dotsEl = document.getElementById('zen-dots');
  const countEl = document.getElementById('zen-count');
  const noteEl = document.getElementById('zen-foot-note');
  let idx = 0;
  let attempts = 0;
  let hintsShown = 0;
  let solved = false;
  let solutionOpen = false;
  let failedChoices = new Set();
  let results = [];
  let started = performance.now();
  let currentInputValue = '';
  let feedback = null; // { kind, title, body, hint, solution? }
  let nextLabel = '';

  function parseNum(raw) {
    let t = String(raw ?? '').trim().replace(/[−–—]/g, '-').replace(/[,\\s]/g, '').replace(/÷/g, '/');
    if (!t) return null;
    if (t.includes('/')) {
      const parts = t.split('/');
      if (parts.length !== 2) return null;
      const a = Number(parts[0]), b = Number(parts[1]);
      if (!Number.isFinite(a) || !Number.isFinite(b) || b === 0) return null;
      return a / b;
    }
    const v = Number(t);
    return Number.isFinite(v) ? v : null;
  }

  function current() { return TASKS[idx]; }

  function renderDots() {
    dotsEl.innerHTML = TASKS.map((_, i) => {
      let cls = 'zen-dot';
      if (i < results.length) cls += results[i].firstTry ? ' is-done' : ' is-missed';
      if (i === idx && idx < TASKS.length) cls += ' is-current';
      return '<span class="' + cls + '"></span>';
    }).join('');
    countEl.textContent = idx < TASKS.length ? (idx + 1) + ' of ' + TASKS.length : TASKS.length + ' of ' + TASKS.length;
  }

  function feedbackHTML() {
    if (!feedback) return '';
    const cls = feedback.kind === 'correct' ? 'is-correct' : feedback.kind === 'hint' ? 'is-wrong' : 'is-muted';
    let inner = '';
    if (feedback.title) inner += '<strong>' + feedback.title + '</strong>';
    if (feedback.body) inner += '<p>' + feedback.body + '</p>';
    if (feedback.hint) inner += '<p>' + feedback.hint + '</p>';
    if (solutionOpen) {
      inner += '<div class="zen-solution"><span class="zen-mini">Worked solution</span>' + current().solution + '</div>';
    }
    return '<div class="zen-feedback ' + cls + '" role="status" aria-live="polite">' + inner + '</div>';
  }

  function render() {
    renderDots();
    if (idx >= TASKS.length) { renderSummary(); return; }
    const t = current();
    const isChoice = t.type === 'choice';
    let answerHTML = '';
    if (isChoice) {
      answerHTML = '<div class="zen-choices" role="group" aria-label="Choices">' + t.options.map((o, i) => {
        const failed = failedChoices.has(i);
        const cls = solved && o.correct ? 'is-correct' : failed ? 'is-wrong' : (solved ? 'is-muted' : '');
        const disabled = solved || failed;
        return '<button type="button" class="zen-choice ' + cls + '" data-choice="' + i + '" ' + (disabled ? 'disabled' : '') + '><em>' + String.fromCharCode(65 + i) + '</em><span>' + o.html + '</span></button>';
      }).join('') + '</div>';
    } else {
      answerHTML = '<div class="zen-input-row ' + (feedback && feedback.kind === 'hint' ? 'is-wrong' : '') + '" id="zen-input-row">' +
        '<input class="zen-input" id="zen-input" type="text" inputmode="decimal" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" placeholder="Your answer" value="' + escapeAttr(currentInputValue) + '" ' + (solved ? 'disabled' : '') + ' aria-label="Your answer">' +
        (solved ? '' : '<button type="button" class="zen-submit" id="zen-submit">Check</button>') + '</div>';
    }
    const hintRow = (!solved && hintsShown < t.hints.length)
      ? '<div class="zen-quiet-row"><button type="button" class="zen-link" id="zen-hint">' + (hintsShown === 0 ? 'Need a small hint?' : 'One more hint') + '</button><span class="zen-keys">' + (isChoice ? 'A–D choose' : 'Enter to check') + ' · H hint</span></div>'
      : '<div class="zen-quiet-row"><span>' + (solved ? '' : (hintsShown ? 'Hints shown' : '')) + '</span><span class="zen-keys">' + (isChoice ? 'A–D choose' : 'Enter to check') + '</span></div>';
    const nextRow = solved
      ? '<div class="zen-next-row"><button type="button" class="zen-next" id="zen-next">' + (idx === TASKS.length - 1 ? 'Finish' : 'Next') + ' <kbd>Enter</kbd></button></div>'
      : '';
    const hintsHTML = !feedback && hintsShown > 0
      ? '<div class="zen-feedback is-muted" style="margin-top:10px"><strong>Hint' + (hintsShown > 1 ? 's' : '') + '</strong>' + t.hints.slice(0, hintsShown).map((h, i) => '<p>' + (hintsShown > 1 ? (i + 1) + '. ' : '') + h + '</p>').join('') + '</div>'
      : '';
    const titleLine = t.topic + ' · ' + (t.minutes || 4) + ' min';
    col.innerHTML = '<div class="zen-kicker"><i></i>' + escapeHTML(titleLine) + '</div>' +
      '<h1 class="zen-prompt">' + t.prompt + '</h1>' +
      answerHTML + hintRow + hintsHTML + feedbackHTML() + nextRow;
    bind();
    if (!isChoice && !solved) {
      const input = document.getElementById('zen-input');
      if (input) {
        input.focus({ preventScroll: true });
        try { input.setSelectionRange(input.value.length, input.value.length); } catch (e) {}
      }
    }
  }

  function bind() {
    const input = document.getElementById('zen-input');
    if (input) {
      input.addEventListener('input', () => { currentInputValue = input.value; document.getElementById('zen-input-row')?.classList.remove('is-wrong'); });
      input.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); submitNumeric(); } });
      document.getElementById('zen-submit')?.addEventListener('click', submitNumeric);
    }
    document.querySelectorAll('[data-choice]').forEach((btn) => {
      btn.addEventListener('click', () => submitChoice(Number(btn.dataset.choice)));
    });
    document.getElementById('zen-hint')?.addEventListener('click', () => {
      if (solved || hintsShown >= current().hints.length) return;
      hintsShown += 1;
      render();
    });
    document.getElementById('zen-next')?.addEventListener('click', nextTask);
  }

  function submitNumeric() {
    if (solved) return;
    const input = document.getElementById('zen-input');
    const raw = input ? input.value : currentInputValue;
    currentInputValue = raw;
    if (!String(raw).trim()) { input?.focus(); return; }
    const t = current();
    const value = parseNum(raw);
    const correct = value !== null && Math.abs(value - t.answer) <= (t.tolerance || 1e-4);
    attempts += 1;
    if (correct) return succeed();
    if (attempts >= 2) solutionOpen = true;
    if (attempts === 1) hintsShown = Math.max(hintsShown, 1);
    const mistake = value !== null ? (t.mistakes || []).find((m) => Math.abs(value - m.value) <= Math.max(0.0015, Math.abs(m.value) * 0.01, (t.tolerance || 1e-4) * 2)) : null;
    feedback = mistake
      ? { kind: 'hint', title: mistake.label || 'A specific slip', body: mistake.feedback, hint: mistake.hint || (t.hints[0] || '') }
      : { kind: 'hint', title: 'Not quite', body: 'Re-read the setup and try the hint.', hint: t.hints[0] || '' };
    render();
    document.getElementById('zen-input')?.focus({ preventScroll: true });
  }

  function submitChoice(i) {
    if (solved || failedChoices.has(i)) return;
    const t = current();
    const opt = t.options[i];
    attempts += 1;
    if (opt.correct) return succeed();
    failedChoices.add(i);
    if (attempts >= 2) solutionOpen = true;
    if (attempts === 1) hintsShown = Math.max(hintsShown, 1);
    feedback = { kind: 'hint', title: 'Not this one', body: opt.reason, hint: t.hints[0] || '' };
    render();
  }

  function succeed() {
    const t = current();
    solved = true;
    feedback = { kind: 'correct', title: 'Correct', body: t.insight };
    results.push({ id: t.id, firstTry: attempts === 1 });
    render();
    document.getElementById('zen-next')?.focus({ preventScroll: true });
  }

  function nextTask() {
    if (idx < TASKS.length - 1) {
      col.classList.add('is-changing');
      setTimeout(() => {
        idx += 1; attempts = 0; hintsShown = 0; solved = false; solutionOpen = false; failedChoices = new Set(); feedback = null; currentInputValue = '';
        col.classList.remove('is-changing');
        render();
      }, 140);
    } else {
      idx += 1;
      render();
    }
  }

  function renderSummary() {
    const seconds = Math.round((performance.now() - started) / 1000);
    const first = results.filter((r) => r.firstTry).length;
    const mins = Math.floor(seconds / 60), secs = seconds % 60;
    col.innerHTML = '<div class="zen-summary"><div class="zen-mark">✓</div>' +
      '<h1>' + (first === TASKS.length ? 'Quiet, complete, exact.' : 'Session complete.') + '</h1>' +
      '<p>' + (first === TASKS.length ? 'Four clean solves, each on the first try. Carry the calm into whatever comes next.' : 'Mistakes are part of the practice. You stayed with each one and finished — that is how the patterns settle.') + '</p>' +
      '<div class="zen-summary-stats"><div><strong>' + first + ' / ' + TASKS.length + '</strong><span>first try</span></div><div><strong>' + (mins ? mins + 'm ' : '') + secs + 's</strong><span>quiet time</span></div></div>' +
      '<div class="zen-review">' + results.map((r, i) => '<div class="zen-review-item ' + (r.firstTry ? '' : 'is-missed') + '"><em>' + (i + 1).toString().padStart(2, '0') + '</em><span>' + TASKS[i].title + '</span></div>').join('') + '</div>' +
      '<button type="button" class="zen-next" id="zen-restart">Begin again <kbd>Enter</kbd></button></div>';
    countEl.textContent = 'complete';
    noteEl.textContent = 'Nothing else needs your attention.';
    document.getElementById('zen-restart').addEventListener('click', () => {
      idx = 0; attempts = 0; hintsShown = 0; solved = false; solutionOpen = false; failedChoices = new Set(); feedback = null; currentInputValue = '';
      results = []; started = performance.now();
      noteEl.textContent = 'One task at a time. Nothing else needs your attention.';
      render();
      document.getElementById('zen-restart')?.focus();
    });
    document.getElementById('zen-restart').focus();
  }

  function escapeHTML(s) { return String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c])); }
  function escapeAttr(s) { return escapeHTML(s).replace(/'/g, '&#39;'); }

  window.addEventListener('keydown', (e) => {
    const tag = e.target && e.target.tagName;
    if (e.key === 'Enter' && (tag === 'INPUT' || tag === 'BUTTON')) return;
    if (idx >= TASKS.length && e.key === 'Enter') { document.getElementById('zen-restart')?.click(); return; }
    if (idx >= TASKS.length) return;
    const t = current();
    if (e.key === 'Enter' && solved) { e.preventDefault(); nextTask(); return; }
    if (e.key.toLowerCase() === 'h' && !solved) { e.preventDefault(); document.getElementById('zen-hint')?.click(); return; }
    if (t.type === 'choice' && !solved) {
      const k = e.key.toLowerCase();
      let i = -1;
      if (k >= 'a' && k <= 'h') i = k.charCodeAt(0) - 97;
      if (k >= '1' && k <= '9') i = Number(k) - 1;
      if (i >= 0 && i < t.options.length) { e.preventDefault(); submitChoice(i); }
    }
  });

  render();
})();
</script>
</body>
</html>
`;
fs.writeFileSync(path.join(HERE, 'zen_study.html'), html, 'utf8');
console.log('wrote', path.join(HERE, 'zen_study.html'), `${(html.length / 1024).toFixed(1)} KB`);
