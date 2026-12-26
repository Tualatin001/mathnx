/**
 * Daily Warm-up — an 8-question mixed quiz (4 arithmetic + 4 number theory).
 */
import { MODES, generateDailyQuestions } from './data.js';
import { createSession, feedbackCard } from './common.js';
import { mentalVisualSVG, ntVisualSVG } from './visuals.js';
import { icon } from '../icons.js';
import { isModalOpen, esc } from '../ui.js';

const LETTERS = ['A', 'B', 'C', 'D', 'E', 'F'];

function keypadHTML() {
  const keys = ['1', '2', '3', '4', '5', '6', '7', '8', '9', 'C', '0', '⌫'];
  return `<div class="keypad" aria-label="Number pad">
    ${keys.map((k) => `<button type="button" class="key ${k === 'C' || k === '⌫' ? 'key-util' : ''}" data-key="${k}">${k}</button>`).join('')}
  </div>`;
}

export function mountDaily(root, ctx) {
  root.dataset.ownKeys = 'true';
  const meta = MODES.daily;
  const questions = generateDailyQuestions();
  const s = createSession(root, ctx, meta, questions.length);
  let index = 0;
  let q = questions[0];
  let answered = false;
  let qStart = 0;

  const isChoice = (item) => item.answerType === 'choice';
  const isMental = (item) => item.track === 'mental';

  function stageHTML(item, revealed) {
    if (isMental(item)) {
      return `
        <div class="stage-paper mental-paper">
          <div class="stage-paper-head">
            <div><div class="eyebrow">VISUAL SCRATCHPAD</div><h3>See the structure</h3></div>
            <span class="stage-pill">${icon('calculator', 14)} ${esc(item.text)}</span>
          </div>
          <div class="viz-wrap">${mentalVisualSVG(item, revealed)}</div>
          <div class="stage-paper-foot">${icon('bulb', 15)}<span>${revealed ? 'Visual revealed — compare it with your calculation.' : 'Picture the quantities first, then type your answer.'}</span></div>
        </div>`;
    }
    return `
      <div class="stage-paper nt-paper">
        <div class="stage-paper-head">
          <div><div class="eyebrow">NUMBER THEORY LAB</div><h3>${esc(item.title || 'Number lab')}</h3></div>
          <span class="stage-pill">${icon('shapes', 14)} ${esc(item.title || 'Number lab')}</span>
        </div>
        <div class="viz-wrap">${ntVisualSVG(item, revealed)}</div>
        <div class="stage-paper-foot">${icon('bulb', 15)}<span>The diagram reveals its result once you answer.</span></div>
      </div>`;
  }

  function renderQuestion() {
    answered = false;
    q = questions[index];
    const choice = isChoice(q);
    const mental = isMental(q);
    s.panel.innerHTML = `
      <div class="round-head">
        <div class="eyebrow">${mental ? 'MENTAL MATH' : 'NUMBER THEORY'} · WARM-UP ${index + 1}</div>
        <h2 class="round-title">${esc(choice ? q.title : (q.title || (mental ? 'Solve in your head' : 'Number theory')))}</h2>
        <p class="round-sub">${choice ? 'Pick the one that fits — the diagram unlocks once you answer.' : (mental ? 'Work it out in your head. Beat 7 seconds for a <strong>+5 speed bonus</strong>.' : 'Type your answer, then press Enter.')}</p>
      </div>
      <div class="nt-card ${mental ? 'is-mental' : ''}">
        ${mental ? '<div class="mental-timer" aria-hidden="true"><span class="mental-timer-fill"></span></div>' : ''}
        <div class="nt-question">${esc(q.text).replace(/\?/g, '<span class="qmark">?</span>')}</div>
        ${choice ? `
          <div class="choice-list" id="daily-choice">
            ${q.options.map((opt, i) => `<button type="button" class="choice-btn" data-index="${i}"><span class="choice-letter">${LETTERS[i]}</span><span class="choice-text">${esc(opt)}</span><span class="choice-key">${i + 1}</span></button>`).join('')}
          </div>
        ` : `
          <label class="answer-box big-answer" for="daily-input">
            <span class="answer-eq">=</span>
            <input id="daily-input" class="answer-input" type="text" inputmode="numeric" autocomplete="off" spellcheck="false" placeholder="?" aria-label="Your answer">
          </label>
          ${keypadHTML()}
          <button class="btn btn-primary btn-lg btn-block" id="daily-check">Check answer <kbd>Enter</kbd></button>
        `}
      </div>
      <div class="round-foot-note">${icon('keyboard', 15)}<span>${choice ? 'Use <kbd>A</kbd>–<kbd>D</kbd> or <kbd>1</kbd>–<kbd>4</kbd>. <kbd>Enter</kbd> continues.' : 'Type digits or tap the keypad. <kbd>Enter</kbd> checks, then continues.'}</span></div>
    `;
    s.stage.innerHTML = stageHTML(q, false);
    qStart = performance.now();
    if (choice) {
      s.panel.querySelector('#daily-choice').addEventListener('click', (e) => {
        const btn = e.target.closest('[data-index]');
        if (btn && !answered) submitChoice(Number(btn.dataset.index));
      });
    } else {
      const input = s.panel.querySelector('#daily-input');
      input.addEventListener('input', () => {
        const clean = input.value.replace(/[^0-9]/g, '').slice(0, 8);
        if (input.value !== clean) input.value = clean;
      });
      const keypad = s.panel.querySelector('.keypad');
      keypad.addEventListener('click', (e) => {
        const btn = e.target.closest('[data-key]');
        if (!btn) return;
        const k = btn.dataset.key;
        if (k === 'C') input.value = '';
        else if (k === '⌫') input.value = input.value.slice(0, -1);
        else if (input.value.length < 8) input.value += k;
        input.focus({ preventScroll: true });
      });
      s.panel.querySelector('#daily-check').addEventListener('click', submitNumeric);
      setTimeout(() => { if (!answered) input.focus({ preventScroll: true }); }, 30);
    }
  }

  function submitNumeric() {
    if (answered || s.finished) return;
    const input = s.panel.querySelector('#daily-input');
    if (!input) return;
    const raw = input.value.trim();
    if (raw === '') { input.classList.remove('is-shake'); void input.offsetWidth; input.classList.add('is-shake'); input.focus(); return; }
    const val = Number(raw);
    const correct = val === q.answer;
    const elapsed = (performance.now() - qStart) / 1000;
    const speed = correct && isMental(q) && elapsed < 7;
    const xp = correct ? 10 + (speed ? 5 : 0) : 0;
    answered = true;
    s.record(correct, xp);
    renderAnswered({ correct, elapsed, speedBonus: speed, chosenText: String(val) });
  }

  function submitChoice(i) {
    if (answered || s.finished) return;
    const correct = i === q.correctIndex;
    answered = true;
    s.record(correct, correct ? 10 : 0);
    renderAnswered({ correct, chosenIndex: i, chosenText: q.options[i] });
  }

  function renderAnswered({ correct, elapsed = 0, speedBonus = false, chosenIndex = null, chosenText = '' }) {
    const last = index >= questions.length - 1;
    const choice = isChoice(q);
    const title = correct ? (speedBonus ? 'Quick and correct!' : 'Correct!') : (choice ? `The answer is ${LETTERS[q.correctIndex]} — ${q.options[q.correctIndex]}.` : `The answer is ${q.answer}.`);
    let block;
    if (choice) {
      block = `<div class="choice-list is-answered">
        ${q.options.map((opt, i) => {
          const isCorrect = i === q.correctIndex;
          const isChosenWrong = !correct && i === chosenIndex;
          const cls = isCorrect ? 'is-correct' : isChosenWrong ? 'is-wrong' : 'is-muted';
          return `<div class="choice-btn ${cls}"><span class="choice-letter">${LETTERS[i]}</span><span class="choice-text">${esc(opt)}</span><span class="choice-mark">${isCorrect ? icon('check', 16) : isChosenWrong ? icon('x', 15) : ''}</span></div>`;
        }).join('')}
      </div>`;
    } else {
      block = `<div class="result-pills single">
        <span class="pill ${correct ? 'pill-green' : 'pill-coral'}">${icon(correct ? 'check' : 'x', 14)} ${correct ? 'Correct' : `You answered ${esc(chosenText)}`}</span>
        <span class="pill pill-strong">Answer: ${esc(String(q.answer))}</span>
        ${speedBonus ? `<span class="pill pill-amber">${icon('bolt', 13)} +5 speed bonus</span>` : ''}
      </div>`;
    }
    s.panel.innerHTML = `
      <div class="round-head">
        <div class="eyebrow">${isMental(q) ? 'MENTAL MATH' : 'NUMBER THEORY'} · WARM-UP ${index + 1}</div>
        <h2 class="round-title">${esc(choice ? q.title : (q.title || 'Warm-up'))}</h2>
      </div>
      <div class="nt-card is-done ${isMental(q) ? 'is-mental' : ''}">
        <div class="nt-question">${esc(q.text).replace(/\?/g, '<span class="qmark">?</span>')} ${!choice && isMental(q) ? `<span class="expr-answer ${correct ? 'green' : 'coral'}">= ${q.answer}</span>` : ''}</div>
        ${block}
      </div>
      ${feedbackCard({ correct, title, body: esc(q.explain) })}
      <button class="btn btn-primary btn-lg btn-block" id="daily-next">${last ? 'See my results' : 'Next question'} ${icon('arrowRight', 16)}<kbd>Enter</kbd></button>
    `;
    s.stage.innerHTML = stageHTML(q, true);
    s.panel.querySelector('#daily-next').addEventListener('click', next);
    setTimeout(() => s.panel.querySelector('#daily-next')?.focus({ preventScroll: true }), 30);
  }

  function next() {
    if (s.finished) return;
    if (index >= questions.length - 1) {
      s.finish({ subline: 'Warm-up complete. Your daily goal just got a little closer — keep the streak alive!' });
      return;
    }
    s.advance();
    index += 1;
    renderQuestion();
  }

  function onKey(e) {
    if (s.finished || isModalOpen()) return;
    if (e.key === 'Enter') {
      e.preventDefault();
      if (answered) next();
      else if (!isChoice(q)) submitNumeric();
      return;
    }
    if (!answered && isChoice(q)) {
      const key = e.key.toLowerCase();
      let idx = -1;
      const li = ['a', 'b', 'c', 'd', 'e', 'f'].indexOf(key);
      if (li >= 0 && li < q.options.length) idx = li;
      if (['1', '2', '3', '4', '5', '6'].includes(key)) idx = Number(key) - 1;
      if (idx >= 0 && idx < q.options.length) { e.preventDefault(); submitChoice(idx); }
    }
  }
  window.addEventListener('keydown', onKey);

  renderQuestion();

  return () => { window.removeEventListener('keydown', onKey); };
}
