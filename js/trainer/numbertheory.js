/**
 * Number Theory — visual quiz with typed answers, multiple choice and
 * factor / clock / card diagrams that reveal their results after answering.
 */
import { MODES, generateNumberTheoryQuestions } from './data.js';
import { createSession, feedbackCard } from './common.js';
import { ntVisualSVG } from './visuals.js';
import { icon } from '../icons.js';
import { isModalOpen, esc } from '../ui.js';

const VISUAL_TITLES = {
  tiles: 'Prime factor tiles',
  clock: 'Modular clock',
  factorwall: 'Factor wall',
  cards: 'Candidate cards',
};
const VISUAL_FOOT = {
  tiles: 'Prime factors are the building blocks of gcd and lcm. The highlighted tiles appear after you answer.',
  clock: 'Remainders are positions on a clock with m hours. Count clockwise from 0.',
  factorwall: 'Prime factorisation unlocks divisor counting. The wall reveals after you answer.',
  cards: 'Test each candidate — the cards flip to show why after you answer.',
};

export function mountNumberTheory(root, ctx) {
  root.dataset.ownKeys = 'true';
  const meta = MODES.numbertheory;
  const s = createSession(root, ctx, meta, meta.total);
  const questions = generateNumberTheoryQuestions();
  let index = 0;
  let q = questions[0];
  let answered = false;

  function keypadHTML() {
    const keys = ['1', '2', '3', '4', '5', '6', '7', '8', '9', 'C', '0', '⌫'];
    return `<div class="keypad" aria-label="Number pad">
      ${keys.map((k) => `<button type="button" class="key ${k === 'C' || k === '⌫' ? 'key-util' : ''}" data-key="${k}">${k}</button>`).join('')}
    </div>`;
  }

  function stageHTML(revealed) {
    const vtype = q.visual?.type || 'cards';
    return `
      <div class="stage-paper nt-paper">
        <div class="stage-paper-head">
          <div>
            <div class="eyebrow">NUMBER THEORY LAB</div>
            <h3>${esc(VISUAL_TITLES[vtype] || 'Number lab')}</h3>
          </div>
          <span class="stage-pill">${icon('shapes', 14)} ${esc(q.title)}</span>
        </div>
        <div class="viz-wrap">${ntVisualSVG(q, revealed)}</div>
        <div class="stage-paper-foot">${icon('bulb', 15)}<span>${VISUAL_FOOT[vtype] || ''}</span></div>
      </div>
    `;
  }

  function renderQuestion() {
    answered = false;
    q = questions[index];
    const isChoice = q.answerType === 'choice';
    const letters = ['A', 'B', 'C', 'D', 'E', 'F'];
    s.panel.innerHTML = `
      <div class="round-head">
        <div class="eyebrow">NUMBER THEORY · QUESTION ${index + 1} OF ${questions.length}</div>
        <h2 class="round-title">${esc(q.title)}</h2>
        <p class="round-sub">${isChoice ? 'Pick the one that fits — the diagram unlocks once you answer.' : 'Type your answer, then press Enter.'}</p>
      </div>
      <div class="nt-card">
        <div class="nt-question">${esc(q.text)}</div>
        ${isChoice ? `
          <div class="choice-list" id="choice-list">
            ${q.options.map((opt, i) => `
              <button type="button" class="choice-btn" data-index="${i}">
                <span class="choice-letter">${letters[i]}</span>
                <span class="choice-text">${esc(opt)}</span>
                <span class="choice-key">${i + 1}</span>
              </button>
            `).join('')}
          </div>
        ` : `
          <label class="answer-box big-answer" for="nt-input">
            <span class="answer-eq">=</span>
            <input id="nt-input" class="answer-input" type="text" inputmode="numeric" autocomplete="off" autocorrect="off" spellcheck="false" placeholder="?" aria-label="Your answer">
          </label>
          ${keypadHTML()}
          <button class="btn btn-primary btn-lg btn-block" id="nt-check">Check answer <kbd>Enter</kbd></button>
        `}
      </div>
      <div id="nt-live-feedback"></div>
      <div class="round-foot-note">${icon('keyboard', 15)}<span>${isChoice ? 'Use <kbd>A</kbd>–<kbd>D</kbd> or <kbd>1</kbd>–<kbd>4</kbd> to choose. <kbd>Enter</kbd> continues.' : 'Use your keyboard or the keypad. <kbd>Enter</kbd> checks, then continues.'}</span></div>
    `;
    s.stage.innerHTML = stageHTML(false);

    if (isChoice) {
      s.panel.querySelector('#choice-list').addEventListener('click', (e) => {
        const btn = e.target.closest('[data-index]');
        if (!btn || answered) return;
        submitChoice(Number(btn.dataset.index));
      });
    } else {
      const input = s.panel.querySelector('#nt-input');
      const keypad = s.panel.querySelector('.keypad');
      input.addEventListener('input', () => {
        const clean = input.value.replace(/[^0-9]/g, '').slice(0, 8);
        if (input.value !== clean) input.value = clean;
      });
      keypad.addEventListener('click', (e) => {
        const btn = e.target.closest('[data-key]');
        if (!btn) return;
        const k = btn.dataset.key;
        if (k === 'C') input.value = '';
        else if (k === '⌫') input.value = input.value.slice(0, -1);
        else if (input.value.length < 8) input.value += k;
        input.focus({ preventScroll: true });
      });
      s.panel.querySelector('#nt-check').addEventListener('click', submitNumeric);
      setTimeout(() => { if (!answered) input.focus({ preventScroll: true }); }, 30);
    }
  }

  function submitNumeric() {
    if (answered || s.finished) return;
    const input = s.panel.querySelector('#nt-input');
    if (!input) return;
    const raw = input.value.trim();
    if (raw === '') {
      input.classList.remove('is-shake'); void input.offsetWidth; input.classList.add('is-shake');
      input.focus();
      return;
    }
    const val = Number(raw);
    const correct = val === q.answer;
    answered = true;
    s.record(correct, correct ? meta.xp : 0);
    renderAnswered({ correct, chosenText: String(val) });
  }

  function submitChoice(i) {
    if (answered || s.finished) return;
    const correct = i === q.correctIndex;
    answered = true;
    s.record(correct, correct ? meta.xp : 0);
    renderAnswered({ correct, chosenIndex: i, chosenText: q.options[i] });
  }

  function renderAnswered({ correct, chosenIndex = null, chosenText = '' }) {
    const last = index >= questions.length - 1;
    const isChoice = q.answerType === 'choice';
    const letters = ['A', 'B', 'C', 'D', 'E', 'F'];
    const title = correct ? 'Correct!' : (isChoice ? `The answer is ${letters[q.correctIndex]} — ${q.options[q.correctIndex]}.` : `The answer is ${q.answer}.`);
    let block = '';
    if (isChoice) {
      const pts = q.options.map((opt, i) => ({ opt, i }));
      if (q.type === 'prime') {
        pts.sort((a, b) => (a.i === q.correctIndex ? -1 : b.i === q.correctIndex ? 1 : 0));
      }
      block = `<div class="choice-list is-answered">
        ${q.options.map((opt, i) => {
          const isCorrect = i === q.correctIndex;
          const isChosenWrong = !correct && i === chosenIndex;
          const cls = isCorrect ? 'is-correct' : isChosenWrong ? 'is-wrong' : 'is-muted';
          return `<div class="choice-btn ${cls}">
            <span class="choice-letter">${letters[i]}</span>
            <span class="choice-text">${esc(opt)}</span>
            <span class="choice-mark">${isCorrect ? icon('check', 16) : isChosenWrong ? icon('x', 15) : ''}</span>
          </div>`;
        }).join('')}
      </div>`;
    } else {
      block = `<div class="result-pills single">
        <span class="pill ${correct ? 'pill-green' : 'pill-coral'}">${icon(correct ? 'check' : 'x', 14)} ${correct ? 'Correct' : `You answered ${esc(chosenText)}`}</span>
        <span class="pill pill-strong">Answer: ${esc(String(q.answer))}</span>
      </div>`;
    }
    s.panel.innerHTML = `
      <div class="round-head">
        <div class="eyebrow">NUMBER THEORY · QUESTION ${index + 1} OF ${questions.length}</div>
        <h2 class="round-title">${esc(q.title)}</h2>
      </div>
      <div class="nt-card is-done">
        <div class="nt-question">${esc(q.text)}</div>
        ${block}
      </div>
      ${feedbackCard({ correct, title, body: esc(q.explain) })}
      <button class="btn btn-primary btn-lg btn-block" id="nt-next">${last ? 'See my results' : 'Next question'} ${icon('arrowRight', 16)}<kbd>Enter</kbd></button>
    `;
    s.stage.innerHTML = stageHTML(true);
    s.panel.querySelector('#nt-next').addEventListener('click', next);
    setTimeout(() => s.panel.querySelector('#nt-next')?.focus({ preventScroll: true }), 30);
  }

  function next() {
    if (s.finished) return;
    if (index >= questions.length - 1) {
      s.finish({ subline: 'Number sense is built one “aha” at a time — revisit any pattern in the library or try again.' });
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
      if (answered) { next(); return; }
      if (q.answerType === 'number') submitNumeric();
      return;
    }
    if (!answered && q.answerType === 'choice') {
      const key = e.key.toLowerCase();
      let idx = -1;
      const letterIdx = ['a', 'b', 'c', 'd', 'e', 'f'].indexOf(key);
      if (letterIdx >= 0 && letterIdx < q.options.length) idx = letterIdx;
      if (['1', '2', '3', '4', '5', '6'].includes(key)) idx = Number(key) - 1;
      if (idx >= 0 && idx < q.options.length) {
        e.preventDefault();
        submitChoice(idx);
      }
    }
  }
  window.addEventListener('keydown', onKey);

  renderQuestion();

  return () => { window.removeEventListener('keydown', onKey); };
}
