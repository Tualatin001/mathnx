/**
 * Mental Math — timed arithmetic sprint with a visual scratchpad and keypad.
 */
import { MODES, generateMentalQuestions } from './data.js';
import { createSession, feedbackCard } from './common.js';
import { mentalVisualSVG } from './visuals.js';
import { icon } from '../icons.js';
import { isModalOpen, esc } from '../ui.js';

export function mountMental(root, ctx) {
  root.dataset.ownKeys = 'true';
  const meta = MODES.mental;
  const s = createSession(root, ctx, meta, meta.total);
  const questions = generateMentalQuestions(meta.total);
  let index = 0;
  let q = questions[0];
  let answered = false;
  let qStart = 0;

  function stageHTML(revealed) {
    const foot = revealed
      ? 'Visual revealed — compare the picture with the number sentence.'
      : 'Picture the quantities first, then type your answer. The diagram reveals its result after you check.';
    return `
      <div class="stage-paper mental-paper">
        <div class="stage-paper-head">
          <div>
            <div class="eyebrow">VISUAL SCRATCHPAD</div>
            <h3>See the structure</h3>
          </div>
          <span class="stage-pill">${icon('calculator', 14)} ${q.text}</span>
        </div>
        <div class="viz-wrap">${mentalVisualSVG(q, revealed)}</div>
        <div class="stage-paper-foot">${icon('bulb', 15)}<span>${foot}</span></div>
      </div>
    `;
  }

  function keypadHTML() {
    const keys = ['1', '2', '3', '4', '5', '6', '7', '8', '9', 'C', '0', '⌫'];
    return `<div class="keypad" aria-label="Number pad">
      ${keys.map((k) => {
        const cls = k === 'C' || k === '⌫' ? 'key key-util' : 'key';
        return `<button type="button" class="${cls}" data-key="${k}">${k}</button>`;
      }).join('')}
    </div>`;
  }

  function renderQuestion() {
    answered = false;
    q = questions[index];
    s.panel.innerHTML = `
      <div class="round-head">
        <div class="eyebrow">MENTAL SPRINT</div>
        <h2 class="round-title">${esc(q.title)}</h2>
        <p class="round-sub">Work it out in your head. Beat 7 seconds for a <strong>+5 speed bonus</strong>.</p>
      </div>
      <div class="mental-card">
        <div class="mental-timer" aria-hidden="true"><span class="mental-timer-fill"></span></div>
        <div class="mental-expr" id="mental-expr">${esc(q.text)}</div>
        <label class="answer-box big-answer" for="mental-input">
          <span class="answer-eq">=</span>
          <input id="mental-input" class="answer-input" type="text" inputmode="numeric" autocomplete="off" autocorrect="off" spellcheck="false" placeholder="?" aria-label="Your answer">
        </label>
        ${keypadHTML()}
        <button class="btn btn-primary btn-lg btn-block" id="mental-check">Check answer <kbd>Enter</kbd></button>
      </div>
      <div id="mental-feedback"></div>
      <div class="round-foot-note">${icon('keyboard', 15)}<span>Type digits on your keyboard or tap the keypad. <kbd>Enter</kbd> checks, then continues.</span></div>
    `;
    s.stage.innerHTML = stageHTML(false);
    const input = s.panel.querySelector('#mental-input');
    const checkBtn = s.panel.querySelector('#mental-check');
    const keypad = s.panel.querySelector('.keypad');

    input.addEventListener('input', () => {
      const clean = input.value.replace(/[^0-9]/g, '').slice(0, 7);
      if (input.value !== clean) input.value = clean;
    });
    keypad.addEventListener('click', (e) => {
      const btn = e.target.closest('[data-key]');
      if (!btn) return;
      const k = btn.dataset.key;
      if (k === 'C') input.value = '';
      else if (k === '⌫') input.value = input.value.slice(0, -1);
      else if (input.value.length < 7) input.value += k;
      input.focus({ preventScroll: true });
    });
    checkBtn.addEventListener('click', submit);
    qStart = performance.now();
    setTimeout(() => { if (!answered) input.focus({ preventScroll: true }); }, 30);
  }

  function submit() {
    if (answered || s.finished) return;
    const input = s.panel.querySelector('#mental-input');
    if (!input) return;
    const raw = input.value.trim();
    if (raw === '') {
      input.classList.remove('is-shake');
      void input.offsetWidth;
      input.classList.add('is-shake');
      input.focus();
      return;
    }
    const val = Number(raw);
    const elapsed = (performance.now() - qStart) / 1000;
    const correct = val === q.answer;
    const speedBonus = correct && elapsed < 7;
    const xp = correct ? 10 + (speedBonus ? 5 : 0) : 0;
    answered = true;
    s.record(correct, xp);
    renderAnswered({ correct, elapsed, speedBonus });
  }

  function renderAnswered({ correct, elapsed, speedBonus }) {
    const last = index >= questions.length - 1;
    s.panel.innerHTML = `
      <div class="round-head">
        <div class="eyebrow">MENTAL SPRINT</div>
        <h2 class="round-title">${esc(q.title)}</h2>
      </div>
      <div class="mental-card is-done">
        <div class="mental-expr">${esc(q.text)} <span class="expr-answer ${correct ? 'green' : 'coral'}">= ${q.answer}</span></div>
        <div class="result-pills">
          <span class="pill ${correct ? 'pill-green' : 'pill-coral'}">${icon(correct ? 'check' : 'x', 14)} ${correct ? 'Correct' : 'Not quite'}</span>
          <span class="pill">${icon('clock', 14)} ${elapsed.toFixed(1)}s</span>
          ${speedBonus ? `<span class="pill pill-amber">${icon('bolt', 13)} +5 speed bonus</span>` : ''}
        </div>
      </div>
      ${feedbackCard({
        correct,
        title: correct ? (speedBonus ? 'Quick and correct!' : 'Correct!') : `The answer is ${q.answer}.`,
        body: esc(q.explain),
      })}
      <button class="btn btn-primary btn-lg btn-block" id="mental-next">${last ? 'See my results' : 'Next question'} ${icon('arrowRight', 16)}<kbd>Enter</kbd></button>
    `;
    s.stage.innerHTML = stageHTML(true);
    s.panel.querySelector('#mental-next').addEventListener('click', next);
    setTimeout(() => s.panel.querySelector('#mental-next')?.focus({ preventScroll: true }), 30);
  }

  function next() {
    if (s.finished) return;
    if (index >= questions.length - 1) {
      s.finish({ subline: 'Speed and accuracy grow together — a few fast rounds make the facts automatic.' });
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
      if (answered) next(); else submit();
    }
  }
  window.addEventListener('keydown', onKey);

  renderQuestion();

  return () => { window.removeEventListener('keydown', onKey); };
}
