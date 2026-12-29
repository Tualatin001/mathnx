/**
 * Shared lab drill runner — instant auto-check, letter-bound fields, vivid
 * hints that keep the task open, worked solution on the second miss, and
 * local XP via the main progress store. Used by the Trig, Complex, Quaternion
 * and Graph labs.
 */
import { icon } from '../icons.js';
import { esc } from '../ui.js';
import { recordAnswer, getState } from '../store.js';
import { FIELD_KEYS, fieldKeyFor, fieldKeyLabel, fieldIndexForKey, multiAutoState } from '../quiz/answer-guide.js';

const LETTERS = 'ABCDEFGH';
const AUTO_MS = 320;
const NUM_RE = /^[+-]?(\d+(\.\d*)?|\.\d+)(\/[+-]?\d+(\.\d*)?)?$/;

export function parseLooseNumber(raw) {
  let t = String(raw ?? '').trim().replace(/[−–—]/g, '-').replace(/\s+/g, '');
  if (!t) return null;
  if (t.includes('/')) {
    const [a, b] = t.split('/');
    const x = Number(a), y = Number(b);
    if (!Number.isFinite(x) || !Number.isFinite(y) || y === 0) return null;
    return x / y;
  }
  const v = Number(t.replace(/%$/, ''));
  return Number.isFinite(v) ? v : null;
}

function isComplete(raw) {
  const t = String(raw ?? '').trim();
  if (!t || !NUM_RE.test(t)) return false;
  if (t.includes('/')) {
    const den = t.split('/')[1];
    if (/^[+-]?0*(\.0*)?$/.test(den)) return false;
  }
  return true;
}

export class DrillRunner {
  constructor(container, { mode, accent = '#3B63F6', onVisual = null, xpFirst = 10, xpRetry = 5 }) {
    this.container = container;
    this.mode = mode;
    this.accent = accent;
    this.onVisual = onVisual;
    this.xpFirst = xpFirst;
    this.xpRetry = xpRetry;
    this.tasks = [];
    this.index = 0;
    this.solvedCount = 0;
    this.streak = 0;
    this.state = null;
    this.autoTimer = null;
    this.destroyed = false;
    this._onKey = (e) => this.handleKey(e);
    this._onDocDown = (e) => {
      if (!this.container.isConnected) return;
      if (!e.target.closest('.drill-card')) this.clearAuto();
    };
    window.addEventListener('keydown', this._onKey);
    this.container.classList.add('drill-host');
  }

  destroy() {
    this.destroyed = true;
    this.clearAuto();
    window.removeEventListener('keydown', this._onKey);
  }

  setTasks(tasks) {
    this.tasks = tasks || [];
    this.index = 0;
    this.loadTask();
  }

  loadTask() {
    this.clearAuto();
    if (!this.tasks.length) { this.container.innerHTML = '<div class="drill-empty">No tasks in this category yet.</div>'; return; }
    const task = this.tasks[this.index % this.tasks.length];
    const fieldCount = task.type === 'choice' ? 0 : Math.max(1, (task.fields || [{ label: 'answer' }]).length);
    this.state = {
      phase: 'answering',
      attempts: 0,
      failedOptions: new Set(),
      raw: Array.from({ length: fieldCount }, () => ''),
      showSolution: false,
      editedSinceMiss: false,
      hint: '',
      hintOpen: false,
      feedback: null,
    };
    this.task = task;
    this.render();
    this.onVisual?.(task, { stage: 'new', solved: false });
    setTimeout(() => { if (!this.destroyed && this.state?.phase === 'answering') this.focusField(0); }, 25);
  }

  clearAuto() {
    if (this.autoTimer) { clearTimeout(this.autoTimer); this.autoTimer = null; }
  }

  focusField(idx) {
    const inputs = [...this.container.querySelectorAll('.drill-input')];
    const inp = inputs[idx] || inputs[0];
    if (inp && !inp.disabled) { try { inp.focus({ preventScroll: true }); inp.select(); } catch { inp.focus(); } }
  }

  render() {
    if (this.destroyed || !this.task) return;
    const task = this.task;
    const st = this.state;
    const total = this.tasks.length;
    const fields = task.fields || [{ label: 'answer' }];
    const score = getState().modes?.[this.mode]?.solved || 0;
    const answered = st.phase === 'success';
    let answerHTML = '';
    if (task.type === 'choice') {
      answerHTML = `<div class="drill-choices" role="group" aria-label="Answer choices">
        ${task.options.map((opt, i) => {
          const isCorrect = i === task.correct;
          const failed = st.failedOptions.has(i);
          let cls = '';
          if (st.phase === 'success' && isCorrect) cls = 'is-correct';
          else if (failed) cls = 'is-wrong';
          else if (st.showSolution && isCorrect) cls = 'is-correct';
          else if (st.phase === 'hint' && !failed && !(st.showSolution && isCorrect)) cls = '';
          return `<button type="button" class="drill-choice ${cls}" data-choice="${i}" ${st.phase === 'checking' || st.phase === 'success' || failed ? 'disabled' : ''}>
            <span class="drill-choice-key">${LETTERS[i]}</span>
            <span class="drill-choice-text">${opt}</span>
            ${cls === 'is-correct' ? `<span class="drill-choice-mark">${icon('check', 15, 2.5)}</span>` : cls === 'is-wrong' ? `<span class="drill-choice-mark">${icon('x', 14, 2.5)}</span>` : ''}
          </button>`;
        }).join('')}
      </div>`;
    } else {
      const fieldsHTML = fields.map((f, i) => `
        <span class="drill-field-wrap">
          <span class="field-key" style="background:${this.accent}">${fieldKeyFor(i)}</span>
          <input class="drill-input ${st.attempts > 0 && st.phase === 'hint' ? 'is-wrong' : ''}" data-idx="${i}" data-key="${fieldKeyFor(i)}" type="text" inputmode="decimal" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" value="${esc(st.raw[i] || '')}" ${st.phase === 'checking' || answered ? 'disabled' : ''} aria-label="${esc(f.label || 'answer')} (shortcut ${fieldKeyLabel(i)})" placeholder="${esc(f.placeholder || (fields.length === 1 ? 'Your answer' : ''))}">
        </span>`).join('');
      answerHTML = `
        <div class="drill-answer-row">
          ${task.prefix ? `<span class="drill-prefix">${task.prefix}</span>` : ''}
          <div class="drill-fields ${fields.length > 1 ? 'multi' : ''}">${fieldsHTML}</div>
        </div>
        <div class="drill-autoline" id="drill-autoline">
          <span class="auto-dot" style="background:${st.phase === 'checking' ? this.accent : ''}"></span>
          <span>${fields.length > 1 ? `${fieldKeyFor(0)}–${fieldKeyFor(fields.length - 1)} jump · empty fields = 0 · H hint` : 'Enter to check · empty = 0 · H hint'}</span>
        </div>`;
    }

    let feedback = '';
    if (st.feedback) {
      const fb = st.feedback;
      feedback = `<div class="drill-feedback is-${fb.tone}">
        <div class="drill-fb-head">
          <span class="fb-ico">${icon(fb.correct ? 'check' : 'bulb', 16, 2.4)}</span>
          <strong>${esc(fb.title)}</strong>
          ${fb.xp ? `<span class="fb-xp">+${fb.xp} XP</span>` : ''}
          ${fb.next ? '<span class="fb-next">Enter for next →</span>' : ''}
        </div>
        ${fb.body ? `<div class="drill-fb-body">${fb.body}</div>` : ''}
        ${fb.solution ? `<div class="drill-fb-solution"><span class="mini-label">WORKED SOLUTION</span>${fb.solution}</div>` : ''}
      </div>`;
    }
    const nextLabel = this.index >= total - 1 ? 'Practice again' : 'Next question';
    this.container.innerHTML = `
      <div class="drill-card" data-phase="${st.phase}" style="--drill-accent:${this.accent}">
        <div class="drill-top">
          <span class="eyebrow">${esc(task.category || 'DRILL')} · ${this.index + 1} / ${total}</span>
          <span class="drill-score">${icon('check', 12, 2.5)} ${score} solved${this.streak > 1 ? ` · streak ${this.streak}` : ''}</span>
        </div>
        <div class="drill-prompt">${task.prompt}</div>
        ${task.expression ? `<div class="drill-expression">${task.expression}</div>` : ''}
        ${answerHTML}
        ${task.hint && !answered ? `<div class="drill-hint-row"><button type="button" class="quiz-hint-btn" data-drill-hint>${st.hintOpen ? 'Hide hint' : (st.hint ? 'Need a hint?' : 'Show hint')} <kbd>H</kbd></button></div>${st.hintOpen ? `<div class="drill-hint-box">${esc(task.hint)}</div>` : ''}` : ''}
        ${feedback}
        ${answered ? `<button type="button" class="btn btn-primary btn-lg drill-next" id="drill-next">${nextLabel} ${icon('arrowRight', 16)} <kbd>Enter</kbd></button>` : ''}
      </div>`;

    if (task.type === 'choice') {
      this.container.querySelectorAll('.drill-choice').forEach((btn) => {
        btn.addEventListener('click', () => this.submitChoice(Number(btn.dataset.choice)));
      });
    } else {
      const inputs = [...this.container.querySelectorAll('.drill-input')];
      inputs.forEach((inp) => {
        inp.addEventListener('input', () => {
          const idx = Number(inp.dataset.idx);
          const cleaned = inp.value.replace(/[^0-9.\-+/]/g, '').replace(/−/g, '-');
          if (inp.value !== cleaned) inp.value = cleaned;
          this.state.raw[idx] = cleaned;
          if (this.state.phase === 'hint') this.state.editedSinceMiss = true;
          inp.classList.remove('is-wrong', 'is-invalid');
          this.scheduleAuto();
        });
        inp.addEventListener('keydown', (e) => {
          if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
            const idx = Number(inp.dataset.idx);
            const next = e.key === 'ArrowDown' ? Math.min(inputs.length - 1, idx + 1) : Math.max(0, idx - 1);
            if (next !== idx) { e.preventDefault(); this.focusField(next); }
          }
        });
      });
    }
    this.container.querySelector('#drill-next')?.addEventListener('click', () => this.next());
    this.container.querySelector('[data-drill-hint]')?.addEventListener('click', () => this.toggleHint());
    if (answered) setTimeout(() => this.container.querySelector('#drill-next')?.focus({ preventScroll: true }), 30);
    this.updateAutoLine();
  }

  updateAutoLine(textOverride) {
    const el = this.container.querySelector('#drill-autoline');
    if (!el) return;
    const span = el.querySelector('span:last-child');
    if (!span) return;
    const st = this.state;
    if (st.phase === 'checking') { span.textContent = 'Checking…'; return; }
    if (textOverride) { span.textContent = textOverride; return; }
    if (st.phase === 'hint') {
      span.textContent = 'Enter to check · H hint';
      return;
    }
    const fields = (this.task.fields || [{ label: 'answer' }]);
    if (st.raw.length === 1) span.textContent = 'Enter to check · empty = 0 · H hint';
    else span.textContent = `${fieldKeyFor(0)}–${fieldKeyFor(fields.length - 1)} jump · empty fields = 0 · H hint`;
  }

  expectedValues() {
    const ans = this.task?.answer;
    if (Array.isArray(ans)) return ans.map(Number);
    return [Number(ans)];
  }

  scheduleAuto() {
    if (!this.state || this.state.phase !== 'answering' || this.state.attempts > 0) {
      this.clearAuto();
      this.updateAutoLine();
      return;
    }
    this.clearAuto();
    const auto = multiAutoState(this.state.raw, this.expectedValues());
    if (auto.state === 'empty') { this.updateAutoLine(); return; }
    if (auto.state === 'pending') {
      // Still a prefix of the expected answer, or another nonzero field is
      // not filled yet: empty fields count as 0, but never fail mid-typing.
      this.updateAutoLine('Keep typing… empty fields = 0');
      return;
    }
    this.updateAutoLine('Checking…');
    this.autoTimer = setTimeout(() => {
      this.autoTimer = null;
      if (this.state && this.state.phase === 'answering' && this.state.attempts === 0
        && multiAutoState(this.state.raw, this.expectedValues()).state === 'ready') this.submitNumeric();
    }, AUTO_MS);
  }

  submitNumeric() {
    if (!this.state || !['answering', 'hint'].includes(this.state.phase)) return;
    this.clearAuto();
    if (this.state.phase === 'hint' && this.state.attempts > 0 && !this.state.editedSinceMiss) {
      this.updateAutoLine('Enter to check');
      this.focusField(0);
      return;
    }
    const rawInputs = this.state.raw.map((v) => String(v).trim());
    const bad = rawInputs.findIndex((v) => v !== '' && !isComplete(v));
    if (bad >= 0) {
      const inp = this.container.querySelectorAll('.drill-input')[bad];
      if (inp) { inp.classList.add('is-invalid'); inp.focus(); }
      this.updateAutoLine('Finish that number first.');
      return;
    }
    // Empty cells assume 0 when checking.
    const values = rawInputs.map((v) => (v === '' ? '0' : v));
    const expected = this.expectedValues();
    const correct = values.length === expected.length && values.every((v, i) => {
      const n = parseLooseNumber(v);
      return n !== null && Math.abs(n - expected[i]) <= 1e-6;
    });
    this.state.phase = 'checking';
    this.updateAutoLine('Checking…');
    this.container.querySelectorAll('.drill-input').forEach((i) => { i.disabled = true; });
    if (correct) this.finishCorrect(values.join(', '));
    else this.finishWrong(values.join(', '));
  }

  submitChoice(idx) {
    if (!this.state || !['answering', 'hint'].includes(this.state.phase)) return;
    if (this.state.failedOptions.has(idx)) return;
    if (idx === this.task.correct) { this.finishCorrect(this.task.options[idx]); return; }
    this.clearAuto();
    this.state.failedOptions.add(idx);
    this.state.attempts += 1;
    this.state.editedSinceMiss = false;
    recordAnswer({ mode: this.mode, correct: false, xp: 0 });
    this.streak = 0;
    if (this.state.attempts >= 2) this.state.showSolution = true;
    this.state.phase = 'hint';
    this.state.feedback = this.wrongFeedback();
    this.render();
    this.onVisual?.(this.task, { stage: 'hint', showSolution: this.state.showSolution, attempts: this.state.attempts });
    this.updateAutoLine();
  }

  wrongFeedback() {
    const st = this.state;
    const solution = st.showSolution
      ? `${esc(this.task.solution || '')}`
      : '';
    const body = st.showSolution
      ? `<div class="drill-answer-reveal">Correct answer: <strong>${esc(this.task.display || (this.task.type === 'choice' ? this.task.options[this.task.correct] : (this.task.answer || []).join(', ')))}</strong></div>${solution ? `<div class="drill-sol-note">${solution}</div>` : ''}`
      : `${esc(this.task.hint || 'Re-read the prompt and check one step before trying again.')}`;
    return {
      correct: false,
      tone: st.showSolution ? 'solution' : 'hint',
      title: st.showSolution ? 'Worked answer' : 'Not quite',
      body,
      solution: '',
    };
  }

  finishWrong(answerText) {
    const st = this.state;
    st.attempts += 1;
    st.editedSinceMiss = false;
    recordAnswer({ mode: this.mode, correct: false, xp: 0 });
    this.streak = 0;
    if (st.attempts >= 2) st.showSolution = true;
    st.phase = 'hint';
    st.feedback = this.wrongFeedback();
    const card = this.container.querySelector('.drill-card');
    if (card) { card.dataset.phase = 'hint'; card.classList.add('is-hint'); }
    this.render();
    this.onVisual?.(this.task, { stage: 'hint', showSolution: st.showSolution, attempts: st.attempts, answer: answerText });
    if (this.task.type !== 'choice') setTimeout(() => this.focusField(0), 20);
  }

  finishCorrect(answerText) {
    const st = this.state;
    const firstTry = st.attempts === 0;
    const xp = firstTry ? this.xpFirst : this.xpRetry;
    this.solvedCount += 1;
    this.streak = firstTry ? this.streak + 1 : 0;
    recordAnswer({ mode: this.mode, correct: true, xp });
    st.phase = 'success';
    st.feedback = {
      correct: true,
      tone: 'ok',
      title: firstTry ? 'Correct' : 'Solved with the hint',
      xp,
      body: `<div class="drill-fb-copy">${this.task.display && this.task.type !== 'choice' ? `Answer: <strong>${esc(this.task.display)}</strong>. ` : ''}${esc(this.task.explain || '')}</div>`,
      next: true,
    };
    this.render();
    this.onVisual?.(this.task, { stage: 'solved', firstTry, answer: answerText });
  }

  next() {
    if (!this.state || this.state.phase !== 'success') return;
    this.index += 1;
    if (this.index >= this.tasks.length) {
      // cycle around, keeping the drill alive
      this.index = 0;
    }
    this.loadTask();
  }

  toggleHint() {
    if (!this.state || this.state.phase === 'success' || !this.task?.hint) return;
    this.state.hintOpen = !this.state.hintOpen;
    this.render();
    if (this.task.type !== 'choice') this.focusField(0);
  }

  handleKey(e) {
    if (this.destroyed || !this.container.isConnected || !this.state) return;
    const t = e.target;
    const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT');
    const onControl = t && t.closest && t.closest('button, a, [role="button"]');
    const st = this.state;
    if (e.key === 'Enter') {
      if (st.phase === 'success') {
        if (onControl) return;
        e.preventDefault();
        this.next();
        return;
      }
      if ((st.phase === 'answering' || st.phase === 'hint') && this.task.type !== 'choice') {
        if (onControl && !t.classList?.contains('drill-input')) return;
        e.preventDefault();
        this.submitNumeric();
      }
      return;
    }
    if (e.key === 'Escape' || e.ctrlKey || e.metaKey || e.altKey) return;
    const inDrillInput = Boolean(t && t.classList?.contains('drill-input'));
    if (typing && !inDrillInput) return;
    if (e.key === 'h' || e.key === 'H') {
      if (st.phase !== 'success' && this.task?.hint) {
        e.preventDefault();
        this.toggleHint();
      }
      return;
    }
    if (!/^[a-zA-Z0-9]$/.test(e.key)) return;
    if (this.task.type === 'choice') {
      if (st.phase === 'success' || onControl) return;
      let idx = LETTERS.indexOf(e.key.toUpperCase());
      if (/^[1-9]$/.test(e.key)) idx = Number(e.key) - 1;
      if (idx >= 0 && idx < this.task.options.length) {
        e.preventDefault();
        this.submitChoice(idx);
      }
      return;
    }
    // Field keys follow QWERTY layout order: Q/W/E/R… (plus digit aliases).
    // Digits are left alone when typing inside a numeric field.
    if (inDrillInput && /^[0-9]$/.test(e.key)) return;
    if (typing && !inDrillInput) return;
    const idx = fieldIndexForKey(e.key);
    if (idx < 0) return;
    const fields = this.task.fields || [{ label: 'answer' }];
    if (idx < fields.length && ['answering', 'hint'].includes(st.phase)) {
      e.preventDefault();
      this.focusField(idx);
    }
  }
}
