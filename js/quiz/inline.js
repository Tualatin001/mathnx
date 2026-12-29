/**
 * Compact inline “Quick check” widget embedded in deep-dive lessons.
 * First-try auto-check, hint and mistake diagnosis on a miss, auto-check
 * pauses after a miss (edit + Enter / Check), worked answer on the second
 * miss, and an onAllDone callback when every check is solved.
 */
import { icon } from '../icons.js';
import { esc } from '../ui.js';
import { renderMathText, renderInlineMathText } from '../math/tex.js';
import { parseNumericAnswer, questionAnswerCorrect, diagnoseMistake } from './core.js';
import { recordAnswer } from '../store.js';
import { autoCheckState, normalizeNumericText } from './answer-guide.js';

const LETTERS = 'ABCDEFGH';
const AUTO_MS = 320;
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

function answerDisplayHTML(q) {
  const d = q.answerDisplay ?? String(q.answer ?? '');
  if (q.type === 'choice') return renderInlineMathText(d);
  const s = String(d);
  return s.includes('$') ? renderInlineMathText(s) : esc(s);
}

export function mountInlineCheck(container, {
  questions = [], accent = '#7A54E8', onAllDone = null,
  mode = 'inline-check', label = 'QUICK CHECK', xpFirst = 10, xpRetry = 5,
} = {}) {
  let destroyed = false;
  let idx = 0;
  let solvedCount = 0;
  let firstTryCount = 0;
  let completed = false;
  let autoTimer = null;
  const results = [];
  let current = null;
  let st = null;

  function clearAuto() {
    if (autoTimer) { clearTimeout(autoTimer); autoTimer = null; }
  }

  function loadQuestion() {
    clearAuto();
    current = questions[idx];
    st = {
      phase: 'answering', attempts: 0, raw: '', failed: new Set(),
      editedSinceMiss: false, hintsShown: 0, showSolution: false,
      diagnosis: null, mistakes: [], solved: false, firstTry: false, xp: 0,
    };
    render();
    focusInput();
  }

  function focusInput() {
    if (!current || current.type === 'choice' || st?.phase === 'success') return;
    const apply = () => {
      if (destroyed) return;
      const inp = container.querySelector('.ic-input');
      if (inp && !inp.disabled) { try { inp.focus({ preventScroll: true }); } catch { inp.focus(); } }
    };
    apply();
    setTimeout(apply, 25);
  }

  function autoLineText() {
    if (!st) return '';
    if (st.phase === 'success') return '';
    return 'Enter to check';
  }

  function render() {
    if (destroyed || !current) return;
    const q = current;
    const total = questions.length;
    const isChoice = q.type === 'choice';
    const hints = q.hints || [];
    let answerHTML = '';
    if (isChoice) {
      answerHTML = `<div class="quiz-choices" role="group" aria-label="Answer choices">
        ${q.options.map((opt, i) => {
          const isCorrect = i === q.correctIndex;
          const failed = st.failed.has(i);
          let cls = '';
          if (st.phase === 'success' && isCorrect) cls = 'is-correct';
          else if (failed) cls = 'is-wrong';
          else if (st.showSolution && isCorrect) cls = 'is-correct';
          const disabled = st.phase === 'success' || failed || st.showSolution;
          return `<button type="button" class="quiz-choice ${cls}" data-ic-choice="${i}" ${disabled ? 'disabled' : ''}>
            <span class="quiz-choice-key">${LETTERS[i]}</span>
            <span class="quiz-choice-text">${renderInlineMathText(opt.source ?? opt.html ?? '')}</span>
            ${cls === 'is-correct' ? `<span class="quiz-choice-mark">${icon('check', 15, 2.5)}</span>` : cls === 'is-wrong' ? `<span class="quiz-choice-mark">${icon('x', 14, 2.5)}</span>` : ''}
          </button>`;
        }).join('')}
      </div>`;
    } else {
      answerHTML = `
        <div class="quiz-answer-row ic-answer-row">
          <input class="quiz-input ic-input ${st.phase === 'hint' && st.attempts > 0 ? 'is-wrong' : ''}" type="text" inputmode="decimal" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" value="${esc(st.raw || '')}" ${(st.phase === 'success' || st.showSolution) ? 'disabled' : ''} aria-label="Your answer" placeholder="Your answer">
          ${(st.phase !== 'success' && !st.showSolution) ? `<button type="button" class="quiz-check-btn" data-ic-submit>Check</button>` : ''}
        </div>`;
    }

    let hintHTML = '';
    if (st.phase !== 'success' && !st.showSolution && hints.length && st.hintsShown < hints.length) {
      hintHTML = `<button type="button" class="quiz-hint-btn" data-ic-hint>${st.hintsShown === 0 ? 'Need a hint?' : `Another hint (${st.hintsShown + 1}/${hints.length})`}</button>`;
    }
    let quietTip = '';
    if (st.phase !== 'success') {
      if (st.showSolution) quietTip = 'Enter to continue';
      else if (isChoice) quietTip = 'A–D choose';
      else quietTip = `<span id="quiz-autoline">${esc(autoLineText())}</span>${hints.length ? ' · <b>H</b> hint' : ''}`;
    }
    const quietRow = (hintHTML || quietTip)
      ? `<div class="quiz-quiet-row">${hintHTML || '<span></span>'}<span class="quiz-quiet-tip">${quietTip}</span></div>`
      : '';
    const shownHints = (st.phase !== 'success' && !st.showSolution && st.hintsShown > 0)
      ? hints.slice(0, Math.min(st.hintsShown, hints.length)) : [];
    const hintsHTML = shownHints.length
      ? `<div class="quiz-hint-list">${shownHints.map((h) => `<div class="quiz-hint-line">${renderInlineMathText(h)}</div>`).join('')}</div>`
      : '';

    let feedback = '';
    if (st.phase === 'hint') {
      const d = st.diagnosis;
      const hasDiag = Boolean(d?.specific && d.reason);
      if (st.showSolution) {
        feedback = `<div class="quiz-feedback is-hint is-solution">
          <div class="quiz-fb-head">
            <span class="fb-ico">${icon('bulb', 16, 2.3)}</span>
            <strong>Worked answer</strong>
            <span class="fb-attempt">Attempt ${st.attempts}</span>
          </div>
          ${hasDiag ? `<div class="quiz-diagnosis"><div>${renderInlineMathText(d.reason)}</div>${d.hint ? `<div class="quiz-targeted-hint"><span>Next step</span> ${renderInlineMathText(d.hint)}</div>` : ''}</div>` : ''}
          <div class="quiz-solution">
            <div class="quiz-answer-reveal">Correct answer: <strong>${answerDisplayHTML(q)}</strong></div>
            <div class="quiz-solution-body">${renderMathText(q.solution || q.explain || '')}</div>
          </div>
          <div class="quiz-reveal-actions">
            <button type="button" class="btn btn-primary btn-sm" data-ic-continue>${idx >= total - 1 ? 'Finish check' : 'Continue'} ${icon('arrowRight', 14)} <kbd>Enter</kbd></button>
          </div>
        </div>`;
      } else {
        feedback = `<div class="quiz-feedback is-hint">
          <div class="quiz-fb-head">
            <span class="fb-ico">${icon('circleX', 16, 2.3)}</span>
            <strong>${hasDiag ? esc(d.title) : 'Not quite'}</strong>
            <span class="fb-attempt">Attempt ${st.attempts}</span>
          </div>
          ${hasDiag ? `<div class="quiz-diagnosis"><div>${renderInlineMathText(d.reason)}</div>${d.hint ? `<div class="quiz-targeted-hint"><span>Next step</span> ${renderInlineMathText(d.hint)}</div>` : ''}</div>` : ''}
        </div>`;
      }
    } else if (st.phase === 'success') {
      const last = idx >= total - 1;
      feedback = `<div class="quiz-feedback is-ok">
        <div class="quiz-fb-head">
          <span class="fb-ico">${icon('circleCheck', 16, 2.3)}</span>
          <strong>${st.attempts === 0 ? 'Correct' : st.revealed ? 'Solution reviewed' : 'Solved with the hint'}</strong>
          ${st.xp ? `<span class="fb-xp">+${st.xp} XP</span>` : ''}
        </div>
        <div class="quiz-fb-body">
          <div class="quiz-explain">${renderInlineMathText(q.explain || q.solution || '')}</div>
          ${q.concept && q.concept.formula && String(q.concept.formula).trim() !== String(q.explain || '').trim() ? `<div class="quiz-concept"><span class="mini-label">${esc(q.concept.label || 'CONCEPT')}</span><span>${renderInlineMathText(q.concept.formula || '')}</span></div>` : ''}
        </div>
      </div>
      ${last
        ? `<div class="ic-done">${icon('trophy', 17)}<div><strong>Quick check complete · ${firstTryCount}/${total} first try</strong><span>Lesson complete. Continue with the worked examples or practice below.</span></div></div>`
        : `<button type="button" class="btn btn-primary btn-sm ic-next" data-ic-next>Next check ${icon('arrowRight', 14)} <kbd>Enter</kbd></button>`}`;
    }

    const dots = questions.map((_, i) => {
      const done = results[i];
      return `<span class="ic-dot ${done ? (done.firstTry ? 'is-ok' : 'is-retry') : i === idx ? 'is-current' : ''}"></span>`;
    }).join('');

    container.innerHTML = `
      <div class="inline-check" style="--quiz-accent:${accent};--ic:${accent}">
        <div class="ic-top">
          <span class="eyebrow">${esc(label)} · ${idx + 1} OF ${total} · ${esc(current.topicLabel || current.title || 'CHECK')}</span>
          <div class="ic-dots" aria-hidden="true">${dots}</div>
        </div>
        <div class="quiz-prompt ic-prompt">${renderMathText(q.prompt)}</div>
        ${answerHTML}
        ${quietRow}
        ${hintsHTML}
        ${feedback}
      </div>`;
  }

  function updateAutoLine(textOverride) {
    const el = container.querySelector('#quiz-autoline');
    if (el) el.textContent = textOverride || autoLineText();
  }

  function scheduleAuto() {
    if (!st || st.phase === 'success' || st.showSolution) return;
    clearAuto();
    if (st.phase !== 'answering' || st.attempts > 0) { updateAutoLine(); return; }
    const state = autoCheckState(current, st.raw);
    if (state === 'empty') { updateAutoLine(); return; }
    if (state === 'pending') { updateAutoLine('Keep typing…'); return; }
    updateAutoLine('Checking…');
    autoTimer = setTimeout(() => {
      autoTimer = null;
      if (!destroyed && st && st.phase === 'answering' && st.attempts === 0 && autoCheckState(current, st.raw) === 'ready') submitNumeric();
    }, AUTO_MS);
  }

  function submitNumeric() {
    if (!st || st.phase === 'success' || st.showSolution || current.type === 'choice') return;
    if (st.attempts > 0 && st.phase === 'hint' && !st.editedSinceMiss) {
      const inp = container.querySelector('.ic-input');
      if (inp) { inp.focus({ preventScroll: true }); inp.select?.(); }
      updateAutoLine('Edit, then Enter to check');
      return;
    }
    const rawInput = String(st.raw || '').trim();
    // Empty fields assume value 0 when submitted explicitly (Enter/Check).
    const raw = rawInput === '' ? '0' : rawInput;
    const parsed = parseNumericAnswer(raw);
    if (normalizeNumericText(raw) === '' || !isCompleteNumber(raw) || parsed == null) {
      const inp = container.querySelector('.ic-input');
      if (inp) { inp.classList.add('is-invalid'); inp.focus(); }
      updateAutoLine('Enter a number (integer, decimal or fraction).');
      return;
    }
    clearAuto();
    if (questionAnswerCorrect(current, { parsed })) { finishCorrect(raw); return; }
    registerMiss({ raw, parsed, choiceIndex: null });
  }

  function submitChoice(i) {
    if (!st || st.phase === 'success' || st.showSolution || current.type !== 'choice') return;
    if (st.failed.has(i)) return;
    if (i === current.correctIndex) { finishCorrect(LETTERS[i]); return; }
    st.failed.add(i);
    registerMiss({ raw: LETTERS[i], parsed: null, choiceIndex: i });
  }

  function registerMiss({ raw, parsed, choiceIndex }) {
    st.attempts += 1;
    let diagnosis;
    if (choiceIndex != null) {
      const opt = current.options?.[choiceIndex];
      diagnosis = { title: `Trap spotted · choice ${LETTERS[choiceIndex]}`, reason: opt?.reason || 'That option does not match the condition.', specific: true };
    } else {
      diagnosis = diagnoseMistake(current, { raw, parsed, chosenIndex: null });
      if (!diagnosis) diagnosis = { title: 'Not quite — specific slip not recognised', reason: current.hints?.[0] || 'Re-read the prompt and try again.', specific: false };
    }
    st.mistakes.push({ attempt: st.attempts, input: raw, title: diagnosis.title, reason: diagnosis.reason, hint: diagnosis.hint || null, specific: Boolean(diagnosis.specific) });
    st.diagnosis = diagnosis;
    st.lastWrongRaw = raw;
    st.editedSinceMiss = false;
    if (st.attempts >= 2) st.showSolution = true;
    if (!diagnosis.specific) st.hintsShown = Math.max(st.hintsShown, 1);
    st.phase = 'hint';
    recordAnswer({ mode, correct: false, xp: 0 });
    render();
    if (current.type !== 'choice') {
      setTimeout(() => {
        if (destroyed) return;
        if (st.showSolution) {
          const cont = container.querySelector('[data-ic-continue]');
          if (cont) cont.focus({ preventScroll: true });
          return;
        }
        const inp = container.querySelector('.ic-input');
        if (inp) { inp.focus({ preventScroll: true }); inp.select?.(); }
      }, 20);
    }
  }

  function finishRevealed() {
    if (!st || st.phase !== 'hint' || !st.showSolution) return;
    finishCorrect(st.lastWrongRaw || '', true);
  }

  function finishCorrect(raw, revealed = false) {
    const firstTry = st.attempts === 0 && !revealed;
    const xp = firstTry ? xpFirst : xpRetry;
    st.phase = 'success';
    st.solved = true;
    st.firstTry = firstTry;
    st.revealed = revealed;
    st.xp = xp;
    solvedCount += 1;
    if (firstTry) firstTryCount += 1;
    recordAnswer({ mode, correct: true, xp });
    results[idx] = { firstTry, attempts: st.attempts, raw, xp, revealed };
    render();
    if (solvedCount >= questions.length && !completed) {
      completed = true;
      try { onAllDone?.({ firstTryCount, total: questions.length }); } catch (err) { console.warn('inline check callback failed', err); }
    }
  }

  function next() {
    if (!st || st.phase !== 'success' || idx >= questions.length - 1) return;
    idx += 1;
    loadQuestion();
  }

  const onClick = (e) => {
    if (destroyed || !st) return;
    const choiceBtn = e.target.closest('[data-ic-choice]');
    if (choiceBtn && !choiceBtn.disabled) { submitChoice(Number(choiceBtn.dataset.icChoice)); return; }
    if (e.target.closest('[data-ic-submit]')) { submitNumeric(); return; }
    if (e.target.closest('[data-ic-continue]')) { finishRevealed(); return; }
    if (e.target.closest('[data-ic-hint]')) {
      if (st.phase !== 'success' && st.hintsShown < (current.hints?.length || 0)) {
        st.hintsShown += 1;
        render();
        focusInput();
      }
      return;
    }
    if (e.target.closest('[data-ic-next]')) { next(); }
  };

  const onInput = (e) => {
    const inp = e.target.closest('.ic-input');
    if (!inp || !st || st.phase === 'success') return;
    const cleaned = inp.value.replace(/[^0-9.\-+/−–—]/g, '');
    if (inp.value !== cleaned) inp.value = cleaned;
    st.raw = cleaned;
    if (st.phase === 'hint') st.editedSinceMiss = true;
    inp.classList.remove('is-invalid', 'is-wrong');
    scheduleAuto();
  };

  const onKey = (e) => {
    if (destroyed || !st || !container.isConnected) return;
    if (document.querySelector('.modal-overlay')) return;
    const t = e.target;
    const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable);
    const onControl = t && t.closest && t.closest('button, a, [role="button"]');
    if (e.key === 'Enter') {
      if (st.phase === 'success') {
        if (onControl) return;
        e.preventDefault();
        if (idx < questions.length - 1) next();
        return;
      }
      if (st.phase === 'hint' && st.showSolution) {
        if (onControl) return;
        e.preventDefault();
        finishRevealed();
        return;
      }
      if (current.type !== 'choice') {
        if (onControl && !typing) return;
        e.preventDefault();
        submitNumeric();
      }
      return;
    }
    if ((e.key === 'h' || e.key === 'H') && st.phase !== 'success' && !st.showSolution) {
      const hintCount = current.hints?.length || 0;
      if (st.hintsShown < hintCount) {
        // Work even while the numeric input or a button has focus.
        e.preventDefault();
        st.hintsShown += 1;
        render();
        focusInput();
      }
      return;
    }
    if (current.type === 'choice' && st.phase !== 'success') {
      if (typing) return;
      let i = -1;
      const k = e.key.toUpperCase();
      const li = LETTERS.indexOf(k);
      if (li >= 0 && li < current.options.length) i = li;
      if (/^[1-9]$/.test(e.key)) i = Number(e.key) - 1;
      if (i >= 0 && i < current.options.length) { e.preventDefault(); submitChoice(i); }
      return;
    }
    if (current.type !== 'choice' && !typing && !onControl && /^(?:[aA]|[qQ1])$/.test(e.key)) {
      e.preventDefault();
      focusInput();
    }
  };

  container.addEventListener('click', onClick);
  container.addEventListener('input', onInput);
  window.addEventListener('keydown', onKey);

  if (!questions.length) {
    container.innerHTML = '<div class="calc-anim-fallback">Quick check is not available for this lesson yet.</div>';
  } else {
    loadQuestion();
  }

  return () => {
    destroyed = true;
    clearAuto();
    container.removeEventListener('click', onClick);
    container.removeEventListener('input', onInput);
    window.removeEventListener('keydown', onKey);
  };
}
