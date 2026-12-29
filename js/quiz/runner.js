/**
 * Shared procedural quiz runner — used by the Auto Quiz generator, the Daily
 * Mix and the full Calculus course (practice, unit tests, final exam).
 *
 * Features: instant auto-check for numeric answers on the first attempt;
 * after a miss, auto-check pauses and the edited answer waits for Enter (or the
 * Check button). Letter-bound inputs and choices, hints that keep the task
 * open, mistake-specific diagnosis keyed to the observed answer, second-miss
 * worked answer, XP via the main store, optional countdown timer, and a
 * detailed review summary.
 */
import { icon } from '../icons.js';
import { esc } from '../ui.js';
import { recordAnswer, recordSession, getState } from '../store.js';
import { renderMathText, renderInlineMathText } from '../math/tex.js';
import {
  diagnoseMistake, questionAnswerCorrect, parseNumericAnswer, approx,
} from './core.js';
import { TOPIC_BY_ID } from './banks.js';
import { loadSession, saveSession, clearSession } from './session-store.js';
import { enterFocus, leaveFocus } from '../focus.js';
import { autoCheckState, normalizeNumericText } from './answer-guide.js';

const LETTERS = 'ABCDEFGH';
const AUTO_MS = 340;
const NUM_RE = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:\/[+-]?(?:\d+(?:\.\d*)?|\.\d+))?$/;

function isCompleteNumber(raw) {
  const t = String(raw ?? '').trim().replace(/[−–—]/g, '-');
  if (!t || !NUM_RE.test(t)) return false;
  if (t.includes('/')) {
    const den = t.split('/')[1];
    if (/^[+-]?0*(\.0*)?$/.test(den)) return false;
  }
  return true;
}

function fmtTime(secs) {
  const s = Math.max(0, Math.round(secs));
  const m = Math.floor(s / 60);
  return `${String(m).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
}

function spillHTML(text) {
  if (!text) return '';
  return renderInlineMathText(String(text));
}

function solutionHTML(text) {
  if (!text) return '';
  return renderMathText(String(text));
}

function conceptHTML(q) {
  if (!q.concept || !q.concept.formula) return '';
  const conceptText = String(q.concept.formula).trim();
  const explainText = String(q.explain || '').trim();
  if (conceptText && conceptText === explainText) return '';
  return `<div class="quiz-concept"><span class="mini-label">${esc(q.concept.label || 'CONCEPT')}</span><span>${renderInlineMathText(q.concept.formula || '')}</span></div>`;
}

function answerDisplayHTML(q) {
  const d = q.answerDisplay ?? String(q.answer ?? '');
  if (q.type === 'choice') return renderInlineMathText(d);
  const s = String(d);
  if (s.includes('$')) return renderInlineMathText(s);
  return esc(s);
}

export class QuizRunner {
  constructor(container, options = {}) {
    this.container = container;
    this.options = options;
    this.questions = options.questions || [];
    this.meta = {
      mode: options.meta?.mode || 'quiz',
      title: options.meta?.title || 'Auto Quiz',
      eyebrow: options.meta?.eyebrow || 'PROCEDURAL QUIZ',
      icon: options.meta?.icon || 'spark',
      color: options.meta?.color || '#3B63F6',
    };
    this.xpFirst = options.xpFirst ?? 10;
    this.xpRetry = options.xpRetry ?? 5;
    this.idx = 0;
    this.results = [];
    this.xpEarned = 0;
    this.streak = 0;
    this.bestStreak = 0;
    this.attemptsTotal = 0;
    this.finished = false;
    this.destroyed = false;
    this.current = null;
    this.state = null;
    this.startedAt = Date.now();
    this.autoTimer = null;
    this.timerInterval = null;
    this.remaining = Number.isFinite(options.timerSeconds) ? Math.max(0, options.timerSeconds) : null;
    this.persistKey = options.persistKey || null;
    this.persistSignature = options.persistSignature ?? null;
    this.restoredFromStorage = false;
    this.summaryData = null;
    this.kbdHandler = (e) => this.handleKey(e);
    this._onClick = (e) => this.handleClick(e);
    this._onInput = (e) => this.handleInput(e);
    this._boundDelegated = false;
    this._focusEntered = false;
  }

  start() {
    if (!this.questions.length) {
      this.container.innerHTML = '<div class="quiz-empty">No questions available for this selection.</div>';
      return;
    }
    window.addEventListener('keydown', this.kbdHandler);
    this.bindDelegation();
    this.container.dataset.ownKeys = 'true';
    if (!this._focusEntered) { enterFocus(); this._focusEntered = true; }
    if (!this.tryRestore()) this.loadQuestion();
    this.startTimer();
  }

  clearPersisted() {
    if (this.persistKey) clearSession(this.persistKey);
  }

  snapshot() {
    const st = this.state;
    if (!st) return null;
    return {
      signature: this.persistSignature,
      idx: this.idx,
      startedAt: this.startedAt,
      remaining: this.remaining,
      xpEarned: this.xpEarned,
      streak: this.streak,
      bestStreak: this.bestStreak,
      attemptsTotal: this.attemptsTotal,
      lastXp: this.lastXp ?? null,
      results: this.results.map(({ question, ...rest }) => ({ ...rest, mistakes: (rest.mistakes || []).map((m) => ({ ...m })) })),
      state: {
        attempts: st.attempts,
        raw: st.raw,
        failed: [...(st.failed || [])],
        hintsShown: st.hintsShown,
        showSolution: Boolean(st.showSolution),
        phase: st.phase,
        diagnosis: st.diagnosis || null,
        mistakes: (st.mistakes || []).map((m) => ({ ...m })),
        editedSinceMiss: Boolean(st.editedSinceMiss),
        revealed: Boolean(st.revealed),
      },
    };
  }

  persist() {
    if (!this.persistKey || this.finished || this.destroyed || !this.state) return;
    const snap = this.snapshot();
    if (snap) saveSession(this.persistKey, snap);
  }

  tryRestore() {
    if (!this.persistKey) return false;
    const snap = loadSession(this.persistKey);
    if (!snap || snap.signature !== this.persistSignature) return false;
    if (!Number.isInteger(snap.idx) || snap.idx < 0 || snap.idx >= this.questions.length) return false;
    if (!snap.state || !Array.isArray(snap.results)) return false;
    const phase = snap.state.phase;
    if (!['answering', 'hint', 'success'].includes(phase)) return false;
    const saved = snap.state;
    this.idx = snap.idx;
    this.results = snap.results
      .filter((r) => Number.isInteger(r.index) && r.index >= 0 && r.index < this.questions.length)
      .map((r) => ({ ...r, question: this.questions[r.index], mistakes: r.mistakes || [] }));
    this.xpEarned = Number(snap.xpEarned) || 0;
    this.streak = Number(snap.streak) || 0;
    this.bestStreak = Number(snap.bestStreak) || 0;
    this.attemptsTotal = Number(snap.attemptsTotal) || 0;
    this.lastXp = Number.isFinite(snap.lastXp) ? snap.lastXp : null;
    this.startedAt = Number.isFinite(snap.startedAt) ? snap.startedAt : Date.now();
    if (Number.isFinite(snap.remaining)) this.remaining = Math.max(0, snap.remaining);
    this.current = this.questions[this.idx];
    this.state = {
      attempts: Number(saved.attempts) || 0,
      raw: String(saved.raw ?? ''),
      failed: new Set(Array.isArray(saved.failed) ? saved.failed : []),
      hintsShown: Number(saved.hintsShown) || 0,
      showSolution: Boolean(saved.showSolution),
      phase,
      diagnosis: saved.diagnosis || null,
      mistakes: Array.isArray(saved.mistakes) ? saved.mistakes : [],
      editedSinceMiss: Boolean(saved.editedSinceMiss),
      qStart: performance.now(),
      invalid: false,
      revealed: Boolean(saved.revealed),
    };
    this.restoredFromStorage = true;
    this.renderQuestion();
    if (phase !== 'success' && this.current.type !== 'choice' && !this.state.showSolution) this.focusInput();
    return true;
  }

  destroy() {
    this.destroyed = true;
    if (this._focusEntered) { leaveFocus(); this._focusEntered = false; }
    this.clearAuto();
    if (this.timerInterval) { clearInterval(this.timerInterval); this.timerInterval = null; }
    window.removeEventListener('keydown', this.kbdHandler);
    if (this._boundDelegated) {
      this.container.removeEventListener('click', this._onClick);
      this.container.removeEventListener('input', this._onInput);
      this._boundDelegated = false;
    }
  }

  bindDelegation() {
    if (this._boundDelegated) return;
    this._boundDelegated = true;
    this.container.addEventListener('click', this._onClick);
    this.container.addEventListener('input', this._onInput);
  }

  handleClick(e) {
    if (this.destroyed) return;
    const choiceBtn = e.target.closest('[data-quiz-choice]');
    if (choiceBtn && !choiceBtn.disabled) { this.submitChoice(Number(choiceBtn.dataset.quizChoice)); return; }
    const actionBtn = e.target.closest('[data-quiz-action]');
    if (actionBtn) {
      const id = actionBtn.dataset.quizAction;
      if (id === 'back') this.goBack();
      else if (id === 'retry') this.options.onRetry?.();
      else if (id === 'next') this.next();
      else if (id === 'check') this.submitNumeric();
      else if (id === 'reveal-next') this.finishRevealed();
      else if (this.summaryActions && this.summaryActions[id]) this.summaryActions[id].onClick?.();
      return;
    }
    if (e.target.closest('[data-quiz-hint]')) {
      if (this.state && this.state.phase !== 'success') {
        const hints = this.current?.hints || [];
        if (this.state.hintsShown < hints.length) this.state.hintsShown += 1;
        this.renderQuestion();
        this.focusInput();
      }
    }
  }

  handleInput(e) {
    const inp = e.target.closest('.quiz-input');
    if (!inp || !this.state || this.state.phase === 'success') return;
    const cleaned = inp.value.replace(/[^0-9.\-+/−–—]/g, '');
    if (inp.value !== cleaned) inp.value = cleaned;
    this.state.raw = cleaned;
    if (this.state.phase === 'hint') this.state.editedSinceMiss = true;
    inp.classList.remove('is-invalid', 'is-wrong');
    this.persist();
    this.scheduleAuto();
  }

  clearAuto() {
    if (this.autoTimer) { clearTimeout(this.autoTimer); this.autoTimer = null; }
  }

  startTimer() {
    if (this.remaining == null) return;
    this.updateTimer();
    this.timerInterval = setInterval(() => {
      if (this.finished || this.destroyed) return;
      this.remaining = Math.max(0, this.remaining - 0.5);
      this.updateTimer();
      if (Math.abs(this.remaining - Math.round(this.remaining)) < 0.01) this.persist();
      if (this.remaining <= 0) this.finish(true);
    }, 500);
  }

  updateTimer() {
    const el = this.container.querySelector('#quiz-timer');
    if (!el || this.remaining == null) return;
    el.textContent = fmtTime(this.remaining);
    el.classList.toggle('is-low', this.remaining <= 60);
    el.classList.toggle('is-mid', this.remaining > 60 && this.remaining <= 180);
  }

  loadQuestion() {
    this.clearAuto();
    this.current = this.questions[this.idx];
    this.state = {
      attempts: 0,
      raw: '',
      failed: new Set(),
      hintsShown: 0,
      showSolution: false,
      phase: 'answering',
      diagnosis: null,
      mistakes: [],
      editedSinceMiss: false,
      qStart: performance.now(),
      invalid: false,
      revealed: false,
    };
    this.renderQuestion();
    this.focusInput();
  }

  focusInput() {
    if (!this.current || this.current.type === 'choice' || this.state?.phase === 'success') return;
    const apply = () => {
      if (this.destroyed) return;
      const inp = this.container.querySelector('.quiz-input');
      if (inp && !inp.disabled) { try { inp.focus({ preventScroll: true }); } catch { inp.focus(); } }
    };
    apply();
    setTimeout(apply, 25);
  }

  renderRail() {
    const total = this.questions.length;
    const segs = this.questions.map((_, i) => {
      const r = this.results[i];
      let cls = 'quiz-seg';
      if (r) cls += r.firstTry ? ' is-ok' : ' is-retry';
      else if (i === this.idx && !this.finished) cls += ' is-current';
      return `<span class="${cls}"></span>`;
    }).join('');
    return segs;
  }

  renderHeader() {
    const m = this.meta;
    const total = this.questions.length;
    const timer = this.remaining != null
      ? `<span class="session-stat quiz-timer" title="Time remaining">${icon('clock', 14)}<b id="quiz-timer">${fmtTime(this.remaining)}</b></span>`
      : '';
    return `
      <header class="quiz-top">
        <button type="button" class="session-back" data-quiz-action="back" title="Leave quiz">${icon('arrowLeft', 17)}<span>${esc(this.options.backLabel || 'Back')}</span></button>
        <div class="quiz-session-title"><h1>${esc(m.title)}</h1></div>
        <div class="quiz-progress-wrap">
          <div class="quiz-rail" aria-hidden="true">${this.renderRail()}</div>
          <span class="progress-label">${this.finished ? `${this.results.length} of ${total} done` : `${Math.min(this.idx + 1, total)} of ${total}`}</span>
        </div>
        ${timer}
      </header>`;
  }

  renderQuestion() {
    if (this.destroyed || !this.current) return;
    const q = this.current;
    const st = this.state;
    const topicMeta = TOPIC_BY_ID[q.topic] || { name: q.topicLabel || 'Math', color: this.meta.color };
    const accent = topicMeta.color || this.meta.color;
    const total = this.questions.length;
    const hints = q.hints || [];
    const isChoice = q.type === 'choice';
    const isCurated = Boolean(q.curated || q.meta?.curated);
    let answerHTML = '';
    if (isChoice) {
      answerHTML = `
        <div class="quiz-choices" role="group" aria-label="Answer choices">
          ${q.options.map((opt, i) => {
            const isCorrectOpt = i === q.correctIndex;
            const failed = st.failed.has(i);
            let cls = '';
            if (st.phase === 'success' && isCorrectOpt) cls = 'is-correct';
            else if (failed) cls = 'is-wrong';
            else if (st.showSolution && isCorrectOpt) cls = 'is-correct';
            const disabled = st.phase === 'success' || failed || st.showSolution;
            return `<button type="button" class="quiz-choice ${cls}" data-quiz-choice="${i}" ${disabled ? 'disabled' : ''}>
              <span class="quiz-choice-key">${LETTERS[i]}</span>
              <span class="quiz-choice-text">${renderInlineMathText(opt.source ?? opt.html ?? '')}</span>
              ${cls === 'is-correct' ? `<span class="quiz-choice-mark">${icon('check', 15, 2.5)}</span>` : cls === 'is-wrong' ? `<span class="quiz-choice-mark">${icon('x', 14, 2.5)}</span>` : ''}
            </button>`;
          }).join('')}
        </div>`;
    } else {
      answerHTML = `
        <div class="quiz-answer-row">
          <input class="quiz-input ${st.phase === 'hint' && st.attempts > 0 ? 'is-wrong' : ''}" id="quiz-input" type="text" inputmode="decimal" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" value="${esc(st.raw || '')}" ${(st.phase === 'success' || st.showSolution) ? 'disabled' : ''} aria-label="Your answer" placeholder="Your answer">
          ${(st.phase !== 'success' && !st.showSolution) ? `<button type="button" class="quiz-check-btn" data-quiz-action="check">Check</button>` : ''}
        </div>`;
    }

    let hintHTML = '';
    if (st.phase !== 'success' && !st.showSolution && hints.length) {
      const shown = Math.min(st.hintsShown, hints.length);
      if (shown < hints.length) {
        hintHTML = `<button type="button" class="quiz-hint-btn" data-quiz-hint="1">${shown === 0 ? 'Need a hint?' : `Another hint (${shown + 1}/${hints.length})`}</button>`;
      } else if (shown > 0) {
        hintHTML = `<span class="quiz-hint-btn is-spent">Hints shown</span>`;
      }
    }
    let quietTip = '';
    if (st.phase !== 'success') {
      if (st.showSolution) quietTip = 'Enter to continue';
      else if (isChoice) quietTip = 'A–D choose';
      else quietTip = `<span id="quiz-autoline">Enter to check</span>${hints.length ? ' · <b>H</b> hint' : ''}`;
    }
    const quietRow = (hintHTML || quietTip)
      ? `<div class="quiz-quiet-row">${hintHTML || '<span></span>'}<span class="quiz-quiet-tip">${quietTip}</span></div>`
      : '';
    const shownHints = (st.phase !== 'success' && !st.showSolution && st.hintsShown > 0)
      ? hints.slice(0, Math.min(st.hintsShown, hints.length)) : [];
    const hintsHTML = shownHints.length
      ? `<div class="quiz-hint-list">${shownHints.map((h) => `<div class="quiz-hint-line">${renderInlineMathText(h)}</div>`).join('')}</div>`
      : '';

    let feedbackHTML = '';
    if (st.phase === 'hint') {
      const d = st.diagnosis;
      const hasDiag = Boolean(d?.specific && d.reason);
      if (st.showSolution) {
        feedbackHTML = `
          <div class="quiz-feedback is-hint is-solution">
            <div class="quiz-fb-head">
              <span class="fb-ico">${icon('bulb', 16, 2.3)}</span>
              <strong>Worked answer</strong>
              <span class="fb-attempt">Attempt ${st.attempts}</span>
            </div>
            ${hasDiag ? `<div class="quiz-diagnosis"><div>${renderInlineMathText(d.reason)}</div>${d.hint ? `<div class="quiz-targeted-hint"><span>Next step</span> ${renderInlineMathText(d.hint)}</div>` : ''}</div>` : ''}
            <div class="quiz-solution">
              <div class="quiz-answer-reveal">Correct answer: <strong>${answerDisplayHTML(q)}</strong></div>
              <div class="quiz-solution-body">${solutionHTML(q.solution || q.explain || '')}</div>
            </div>
            <div class="quiz-reveal-actions">
              <button type="button" class="btn btn-primary btn-lg" data-quiz-action="reveal-next" id="quiz-reveal-next">${this.idx >= total - 1 ? 'See results' : 'Continue'} ${icon('arrowRight', 15)} <kbd>Enter</kbd></button>
            </div>
          </div>`;
      } else {
        feedbackHTML = `
          <div class="quiz-feedback is-hint">
            <div class="quiz-fb-head">
              <span class="fb-ico">${icon('circleX', 16, 2.3)}</span>
              <strong>${hasDiag ? esc(d.title) : 'Not quite'}</strong>
              <span class="fb-attempt">Attempt ${st.attempts}</span>
            </div>
            ${hasDiag ? `<div class="quiz-diagnosis"><div>${renderInlineMathText(d.reason)}</div>${d.hint ? `<div class="quiz-targeted-hint"><span>Next step</span> ${renderInlineMathText(d.hint)}</div>` : ''}</div>` : ''}
          </div>`;
      }
    } else if (st.phase === 'success') {
      const firstTry = st.attempts === 0;
      feedbackHTML = `
        <div class="quiz-feedback is-ok">
          <div class="quiz-fb-head">
            <span class="fb-ico">${icon('circleCheck', 16, 2.3)}</span>
            <strong>${firstTry ? 'Correct' : st.revealed ? 'Solution reviewed' : 'Solved with the hint'}</strong>
            ${this.lastXp ? `<span class="fb-xp">+${this.lastXp} XP</span>` : ''}
          </div>
          <div class="quiz-fb-body">
            <div class="quiz-explain">${renderInlineMathText(q.explain || q.solution || '')}</div>
            ${conceptHTML(q)}
            ${st.attempts > 0 && !st.revealed && q.solution ? `<details class="quiz-worked-details"><summary>Open worked solution</summary><div>${solutionHTML(q.solution)}</div></details>` : ''}
          </div>
        </div>`;
    }

    const isLast = this.idx >= total - 1;
    const nextBtn = st.phase === 'success'
      ? `<button type="button" class="btn btn-primary btn-lg quiz-next" data-quiz-action="next" id="quiz-next">${isLast ? 'See results' : 'Next'} ${icon('arrowRight', 16)} <kbd>Enter</kbd></button>`
      : '';

    const aside = this.options.asideHTML
      ? `<aside class="quiz-aside">${this.options.asideHTML}</aside>` : '';

    const promptLen = String(q.prompt || '').length;
    this.container.innerHTML = `
      <div class="view quiz-view" style="--quiz-accent:${accent};--mode-accent:${this.meta.color}">
        ${this.renderHeader()}
        <main class="quiz-main ${aside ? 'has-aside' : ''}">
          <section class="quiz-card" data-phase="${st.phase}" aria-live="polite">
            <div class="quiz-card-top">
              <span class="quiz-topic-chip" style="--tc:${topicMeta.color || accent}">${esc(topicMeta.name || q.topicLabel || 'MATH')}</span>
              ${isCurated ? `<span class="quiz-curated-chip">${icon('star', 11)} Picked</span>` : ''}
            </div>
            <div class="quiz-prompt ${promptLen > 260 ? 'is-long' : ''}">${renderMathText(q.prompt)}</div>
            ${answerHTML}
            ${quietRow}
            ${hintsHTML}
            ${feedbackHTML}
            ${nextBtn}
          </section>
          ${aside}
        </main>
      </div>`;

    this.lastRenderedPhase = st.phase;
    this.updateTimer();
    if (st.phase === 'success') {
      setTimeout(() => { if (!this.destroyed) this.container.querySelector('#quiz-next')?.focus({ preventScroll: true }); }, 30);
    } else if (st.showSolution) {
      setTimeout(() => { if (!this.destroyed) this.container.querySelector('#quiz-reveal-next')?.focus({ preventScroll: true }); }, 30);
    } else if (q.type !== 'choice') {
      const inp = this.container.querySelector('.quiz-input');
      if (inp) {
        inp.addEventListener('keydown', (e) => {
          if (e.key === 'ArrowDown' || e.key === 'ArrowUp') e.preventDefault();
        });
      }
    }
    this.persist();
  }

  updateAutoLine(textOverride) {
    const el = this.container.querySelector('#quiz-autoline');
    if (!el) return;
    if (textOverride) { el.textContent = textOverride; return; }
    const st = this.state;
    if (!st) return;
    if (st.phase === 'checking') el.textContent = 'Checking…';
    else el.textContent = 'Enter to check';
  }

  scheduleAuto() {
    if (!this.state || this.state.phase === 'success' || this.state.showSolution) return;
    this.clearAuto();
    // Auto-check is a first-attempt convenience only. After a miss, edits wait
    // for the student's own Enter / Check action.
    if (this.state.phase !== 'answering' || this.state.attempts > 0) {
      this.updateAutoLine();
      return;
    }
    const state = autoCheckState(this.current, this.state.raw);
    if (state === 'empty') {
      this.updateAutoLine();
      return;
    }
    if (state === 'pending') {
      // Current symbols still match the start of the correct answer (or an
      // unfinished "-", "1/" or "0.") — never fail in the middle of typing.
      this.updateAutoLine('Keep typing…');
      return;
    }
    this.updateAutoLine('Checking…');
    this.autoTimer = setTimeout(() => {
      this.autoTimer = null;
      if (this.state && this.state.phase === 'answering' && this.state.attempts === 0 && autoCheckState(this.current, this.state.raw) === 'ready') {
        this.submitNumeric();
      }
    }, AUTO_MS);
  }

  submitNumeric() {
    if (!this.state || this.state.phase === 'success' || this.state.showSolution || this.current.type === 'choice') return;
    if (this.state.attempts > 0 && this.state.phase === 'hint' && !this.state.editedSinceMiss) {
      const inp0 = this.container.querySelector('.quiz-input');
      if (inp0) { inp0.focus({ preventScroll: true }); inp0.select?.(); }
      this.updateAutoLine('Edit, then Enter to check');
      return;
    }
    const rawInput = String(this.state.raw || '').trim();
    // Empty fields assume value 0 when submitted explicitly (Enter/Check).
    const raw = rawInput === '' ? '0' : rawInput;
    const parsed = parseNumericAnswer(raw);
    if (normalizeNumericText(raw) === '' || parsed == null || !isCompleteNumber(raw)) {
      const inp = this.container.querySelector('.quiz-input');
      if (inp) { inp.classList.add('is-invalid'); inp.focus(); }
      this.updateAutoLine('Enter a number (integer, decimal or fraction).');
      return;
    }
    this.clearAuto();
    const q = this.current;
    const correct = questionAnswerCorrect(q, { parsed });
    const elapsed = performance.now() - this.state.qStart;
    if (correct) {
      this.finishCorrect({ raw, elapsed });
      return;
    }
    this.registerMiss({ raw, parsed, choiceIndex: null });
  }

  submitChoice(idx) {
    if (!this.state || this.state.phase === 'success' || this.state.showSolution || this.current.type !== 'choice') return;
    if (this.state.failed.has(idx)) return;
    const q = this.current;
    if (idx === q.correctIndex) {
      this.finishCorrect({ raw: LETTERS[idx], elapsed: performance.now() - this.state.qStart });
      return;
    }
    this.state.failed.add(idx);
    this.registerMiss({ raw: LETTERS[idx], parsed: null, choiceIndex: idx });
  }

  registerMiss({ raw, parsed, choiceIndex }) {
    const q = this.current;
    const st = this.state;
    st.attempts += 1;
    this.attemptsTotal += 1;
    this.streak = 0;
    let diagnosis = diagnoseMistake(q, { raw, parsed, chosenIndex: choiceIndex });
    if (choiceIndex != null) {
      const opt = q.options?.[choiceIndex];
      diagnosis = {
        title: `Trap spotted · choice ${LETTERS[choiceIndex]}`,
        reason: opt?.reason || 'That option does not match the condition.',
        specific: true,
      };
    }
    if (!diagnosis) {
      diagnosis = {
        title: 'Not quite — specific slip not recognised',
        reason: q.hints?.[0] || 'Re-read the prompt and check each step before trying again.',
        specific: false,
      };
    }
    st.mistakes.push({
      attempt: st.attempts,
      input: raw,
      choiceIndex,
      title: diagnosis.title,
      reason: diagnosis.reason,
      hint: diagnosis.hint || null,
      specific: Boolean(diagnosis.specific),
    });
    st.diagnosis = diagnosis;
    st.lastWrongInput = raw;
    st.editedSinceMiss = false;
    if (st.attempts >= 2) st.showSolution = true;
    if (!diagnosis.specific) st.hintsShown = Math.max(st.hintsShown, 1);
    st.phase = 'hint';
    recordAnswer({ mode: this.meta.mode, correct: false, xp: 0 });
    this.renderQuestion();
    if (this.current.type !== 'choice') {
      setTimeout(() => {
        if (this.destroyed) return;
        const inp = this.container.querySelector('.quiz-input');
        if (inp) { inp.focus({ preventScroll: true }); inp.select?.(); }
      }, 20);
    }
  }

  finishRevealed() {
    if (!this.state || this.state.phase !== 'hint' || !this.state.showSolution || this.finished) return;
    this.finishCorrect({ raw: this.state.lastWrongInput || '', elapsed: performance.now() - this.state.qStart, revealed: true });
  }

  finishCorrect({ raw, elapsed, revealed = false }) {
    const q = this.current;
    const st = this.state;
    const firstTry = st.attempts === 0 && !revealed;
    const xp = firstTry ? this.xpFirst : this.xpRetry;
    this.lastXp = xp;
    this.xpEarned += xp;
    if (firstTry) {
      this.streak += 1;
      this.bestStreak = Math.max(this.bestStreak, this.streak);
    }
    st.phase = 'success';
    st.revealed = revealed;
    recordAnswer({ mode: this.meta.mode, correct: true, xp });
    const result = {
      question: q,
      index: this.idx,
      firstTry,
      attempts: st.attempts,
      mistakes: st.mistakes.slice(),
      raw,
      xp,
      revealed,
      timeMs: Math.round(elapsed),
      hintsUsed: st.hintsShown > 0,
    };
    this.results.push(result);
    this.options.onAnswer?.(q, result);
    this.renderQuestion();
  }

  next() {
    if (!this.state || this.state.phase !== 'success' || this.finished) return;
    if (this.idx >= this.questions.length - 1) { this.finish(false); return; }
    this.idx += 1;
    this.loadQuestion();
  }

  finish(timedOut = false) {
    if (this.finished) return;
    this.finished = true;
    this.clearPersisted();
    this.clearAuto();
    if (this.timerInterval) { clearInterval(this.timerInterval); this.timerInterval = null; }
    const total = this.questions.length;
    const firstTryCount = this.results.filter((r) => r.firstTry).length;
    const retryCount = this.results.filter((r) => !r.firstTry).length;
    const solvedCount = this.results.length;
    const timeSecs = Math.max(1, Math.round((Date.now() - this.startedAt) / 1000));
    const result = {
      total,
      solvedCount,
      unanswered: Math.max(0, total - solvedCount),
      firstTryCount,
      retryCount,
      attempts: this.attemptsTotal,
      xpEarned: this.xpEarned,
      timeSecs,
      timedOut,
      accuracy: Math.round((firstTryCount / Math.max(1, total)) * 100),
      bestStreak: this.bestStreak,
      results: this.results.slice(),
      questions: this.questions.slice(),
    };
    recordSession();
    let custom = {};
    try {
      custom = this.options.onFinish?.(result) || {};
    } catch (err) {
      console.error('onFinish failed', err);
    }
    this.summaryData = { result, custom };
    this.renderSummary(result, custom);
  }

  renderSummary(result, custom) {
    const m = this.meta;
    const pct = result.accuracy;
    const defaultHeadline = pct === 100 ? 'Flawless run.' : pct >= 80 ? 'Beautifully done.' : pct >= 60 ? 'Strong progress.' : pct >= 35 ? 'Good effort — review the slips.' : 'Every miss is a map. Review and retry.';
    const headline = custom.headline || defaultHeadline;
    const subline = custom.subline || (result.timedOut
      ? `Time ran out with ${result.unanswered} task${result.unanswered === 1 ? '' : 's'} unfinished. Review the worked answers below.`
      : result.solvedCount === 0 ? 'Start a fresh round — the generators will build new variants.'
        : result.attemptsTotal === 0 ? 'Every task solved on the first try. The next seed will be different — try a mixed quiz or raise the level.'
          : 'Read the slip diagnoses below, then generate a fresh set to prove the fix.');

    // Group results by topic for the breakdown.
    const topicMap = new Map();
    for (const r of result.results) {
      const key = r.question.topicLabel || TOPIC_BY_ID[r.question.topic]?.name || r.question.topic || 'Math';
      const entry = topicMap.get(key) || { name: key, total: 0, firstTry: 0 };
      entry.total += 1;
      if (r.firstTry) entry.firstTry += 1;
      topicMap.set(key, entry);
    }
    const topicRows = [...topicMap.values()].sort((a, b) => (b.firstTry / b.total) - (a.firstTry / a.total));
    const mistakes = result.results.filter((r) => r.attempts > 0 || !r.firstTry);
    const unansweredQs = result.questions.slice(result.results.length);

    const actions = [];
    if (custom.actions?.length) {
      for (const a of custom.actions) actions.push({ ...a, id: `custom-${actions.length}` });
    }
    if (this.options.onRetry) {
      actions.push({
        id: 'retry', label: custom.retryLabel || this.options.retryLabel || 'Generate fresh questions', icon: 'reset',
        primary: !custom.actions?.some((a) => a.primary), onClick: () => this.options.onRetry?.(),
      });
    }
    actions.push({
      id: 'back', label: this.options.backLabel || 'Back', icon: 'arrowLeft', ghost: true,
      onClick: () => this.goBack(),
    });
    this.summaryActions = {};
    for (const a of actions) this.summaryActions[a.id] = a;

    const actionsHTML = actions.map((a) => {
      const cls = a.primary ? 'btn btn-primary btn-lg' : a.ghost ? 'btn btn-ghost' : 'btn btn-dark';
      return `<button type="button" class="${cls}" data-quiz-action="${a.id}">${icon(a.icon || 'arrowRight', 15)} ${esc(a.label)}</button>`;
    }).join('');

    const mistakesHTML = mistakes.length ? mistakes.map((r) => {
      const q = r.question;
      const uniqueMistakes = [];
      for (const mm of r.mistakes) {
        if (!uniqueMistakes.some((x) => x.reason === mm.reason)) uniqueMistakes.push(mm);
      }
      const diagHTML = uniqueMistakes.map((mm) => `<div class="quiz-review-diag"><span class="mini-label">${mm.specific ? `YOUR SLIP · ATTEMPT ${mm.attempt}` : `NUDGE · ATTEMPT ${mm.attempt}`}</span><div>${renderInlineMathText(mm.reason)}</div>${mm.hint ? `<div class="quiz-review-hint"><strong>Next step:</strong> ${renderInlineMathText(mm.hint)}</div>` : ''}</div>`).join('');
      return `
        <article class="quiz-review-item">
          <div class="quiz-review-head">
            <span class="quiz-topic-chip" style="--tc:${(TOPIC_BY_ID[q.topic]?.color) || m.color}">${esc(q.topicLabel || TOPIC_BY_ID[q.topic]?.name || 'MATH')}</span>
            <span class="quiz-review-status">${r.attempts === 1 ? '1 miss' : `${r.attempts} misses`}${r.firstTry ? '' : ' · solved after hint'}</span>
          </div>
          <div class="quiz-review-prompt">${renderMathText(q.prompt)}</div>
          ${diagHTML}
          <details class="quiz-review-solution">
            <summary>Worked solution & answer</summary>
            <div class="quiz-review-answer">Correct answer: <strong>${answerDisplayHTML(q)}</strong></div>
            <div class="quiz-solution-body">${solutionHTML(q.solution || q.explain || '')}</div>
            ${conceptHTML(q)}
          </details>
        </article>`;
    }).join('') : `<div class="quiz-review-empty">${icon('trophy', 19)}<div><strong>No misses to review.</strong><span>Every completed task was solved first try. Generate fresh questions to keep the streak honest.</span></div></div>`;

    const unansweredHTML = unansweredQs.length ? `
      <section class="quiz-review-section">
        <h3>Unfinished tasks (${unansweredQs.length})</h3>
        <div class="quiz-review-list">
          ${unansweredQs.map((q) => `
            <article class="quiz-review-item">
              <div class="quiz-review-prompt">${renderMathText(q.prompt)}</div>
              <div class="quiz-review-answer">Answer: <strong>${answerDisplayHTML(q)}</strong></div>
              <details class="quiz-review-solution" open><summary>Worked solution</summary><div class="quiz-solution-body">${solutionHTML(q.solution || q.explain || '')}</div></details>
            </article>`).join('')}
        </div>
      </section>` : '';

    const timeStr = result.timeSecs >= 60 ? `${Math.floor(result.timeSecs / 60)}m ${result.timeSecs % 60}s` : `${result.timeSecs}s`;

    this.container.innerHTML = `
      <div class="view quiz-view quiz-summary-view" style="--quiz-accent:${m.color};--mode-accent:${m.color}">
        ${this.renderHeader()}
        <main class="quiz-summary-main">
          <section class="quiz-summary-card">
            <div class="summary-ornament" aria-hidden="true">
              <span class="orb o1"></span><span class="orb o2"></span><span class="orb o3"></span>
              <span class="summary-medal">${icon(pct >= 70 ? 'trophy' : 'spark', 30)}</span>
            </div>
            <div class="eyebrow">${esc(m.eyebrow)} · ROUND COMPLETE</div>
            <h2>${esc(headline)}</h2>
            <p class="quiz-summary-sub">${esc(subline)}</p>
            <div class="summary-stats">
              <div><strong>${result.firstTryCount}<small>/${result.total}</small></strong><span>first-try correct</span></div>
              <div><strong>${pct}<small>%</small></strong><span>first-try accuracy</span></div>
              <div><strong>+${result.xpEarned}<small> XP</small></strong><span>earned</span></div>
              <div><strong>${timeStr}</strong><span>time</span></div>
            </div>
            ${custom.extraHTML || ''}
            <div class="quiz-summary-actions">${actionsHTML}</div>
          </section>
          ${topicRows.length ? `
          <section class="quiz-topic-breakdown">
            <div class="quiz-section-head"><div class="eyebrow">TOPIC BREAKDOWN</div><h3>Where the first-try points came from</h3></div>
            <div class="quiz-topic-rows">
              ${topicRows.map((t) => {
                const p = Math.round((t.firstTry / t.total) * 100);
                return `<div class="quiz-topic-row">
                  <span class="quiz-topic-name">${esc(t.name)}</span>
                  <span class="quiz-topic-bar"><i style="width:${p}%"></i></span>
                  <span class="quiz-topic-count">${t.firstTry}/${t.total}</span>
                </div>`;
              }).join('')}
            </div>
          </section>` : ''}
          <section class="quiz-review-section">
            <div class="quiz-section-head"><div class="eyebrow">MISTAKE REVIEW</div><h3>${mistakes.length ? `${mistakes.length} task${mistakes.length === 1 ? '' : 's'} to revisit` : 'A clean sheet'}</h3></div>
            ${custom.reviewNote ? `<p class="quiz-review-note">${esc(custom.reviewNote)}</p>` : ''}
            <div class="quiz-review-list">${mistakesHTML}</div>
          </section>
          ${unansweredHTML}
        </main>
      </div>`;

    window.scrollTo({ top: 0, behavior: 'smooth' });
  }

  goBack() {
    if (this.finished || this.results.length === 0) {
      this.clearPersisted();
      this.options.onBack?.();
      return;
    }
    const ok = typeof window !== 'undefined' && typeof window.confirm === 'function'
      ? window.confirm('Leave this quiz? Your saved progress in this round will be discarded.')
      : true;
    if (ok) {
      this.clearPersisted();
      this.options.onBack?.();
    }
  }

  handleKey(e) {
    if (this.destroyed || this.finished) {
      if (this.finished && !this.destroyed) {
        if (e.key === 'Escape') { e.preventDefault(); this.goBack(); }
      }
      return;
    }
    if (document.querySelector('.modal-overlay')) return;
    const t = e.target;
    const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable);
    const onControl = t && t.closest && t.closest('button, a, [role="button"]');
    if (e.key === 'Escape') {
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      e.preventDefault();
      this.goBack();
      return;
    }
    if (e.metaKey || e.ctrlKey || e.altKey) return '';
    if (!this.current || !this.state) return;
    const st = this.state;
    if (e.key === 'Enter') {
      if (st.phase === 'success') {
        if (onControl) return;
        e.preventDefault();
        this.next();
        return;
      }
      if (st.phase === 'hint' && st.showSolution) {
        if (onControl) return;
        e.preventDefault();
        this.finishRevealed();
        return;
      }
      if (this.current.type !== 'choice') {
        e.preventDefault();
        this.submitNumeric();
      }
      return;
    }
    if ((e.key === 'h' || e.key === 'H') && st.phase !== 'success' && !st.showSolution) {
      const hints = this.current.hints || [];
      if (st.hintsShown < hints.length) {
        // Work even while the numeric answer input is focused (H is never a
        // valid numeric character), and even if a button has focus.
        e.preventDefault();
        st.hintsShown += 1;
        this.renderQuestion();
        this.focusInput();
      }
      return;
    }
    if (this.current.type === 'choice' && st.phase !== 'success') {
      if (typing && !onControl) return;
      let idx = -1;
      const k = e.key.toUpperCase();
      const letterIdx = LETTERS.indexOf(k);
      if (letterIdx >= 0 && letterIdx < this.current.options.length) idx = letterIdx;
      if (/^[1-9]$/.test(e.key)) idx = Number(e.key) - 1;
      if (idx >= 0 && idx < this.current.options.length) {
        e.preventDefault();
        this.submitChoice(idx);
      }
      return;
    }
    if (this.current.type !== 'choice' && !typing && !onControl && /^[aA]$/.test(e.key)) {
      e.preventDefault();
      this.focusInput();
    }
  }
}

export { LETTERS as QUIZ_LETTERS, parseNumericAnswer as parseQuizAnswer, approx as quizApprox };
