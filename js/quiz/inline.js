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
    setTimeout(() => {
      if (destroyed) return;
      const inp = container.querySelector('.ic-input');
      if (inp && !inp.disabled) { try { inp.focus({ preventScroll: true }); } catch { inp.focus(); } }
    }, 25);
  }

  function autoLineText() {
    if (!st) return '';
    if (st.phase === 'success') return 'Check complete.';
    if (st.phase === 'hint') {
      return st.editedSinceMiss && isCompleteNumber(st.raw)
        ? 'Edited — press Enter (or Check) to verify.'
        : 'Edit your answer, then press Enter to check (auto-check paused after a miss).';
    }
    return 'Type the value — auto-checks when complete · Enter checks now';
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
          const disabled = st.phase === 'success' || failed;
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
          <span class="quiz-field-key" style="background:${accent}">A</span>
          <input class="quiz-input ic-input ${st.phase === 'hint' && st.attempts > 0 ? 'is-wrong' : ''}" type="text" inputmode="decimal" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" value="${esc(st.raw || '')}" ${st.phase === 'success' ? 'disabled' : ''} aria-label="Check answer (shortcut A)" placeholder="integer, decimal or fraction">
          ${st.phase !== 'success' ? `<button type="button" class="btn btn-primary btn-sm quiz-check-btn" data-ic-submit>${icon('check', 14, 2.4)} Check <kbd>Enter</kbd></button>` : ''}
        </div>
        <div class="quiz-autoline"><span class="auto-dot" style="background:${st.phase === 'checking' ? accent : ''}"></span><span>${esc(autoLineText())}</span></div>`;
    }

    let hintRow = '';
    if (st.phase !== 'success' && hints.length && st.hintsShown < hints.length) {
      hintRow = `<div class="quiz-hint-row"><button type="button" class="quiz-hint-btn" data-ic-hint>${icon('bulb', 14)}${st.hintsShown === 0 ? 'Need a hint?' : `Next hint (${st.hintsShown + 1}/${hints.length})`}</button></div>`;
    }

    let feedback = '';
    if (st.phase === 'hint') {
      const d = st.diagnosis;
      const shownHints = hints.slice(0, Math.max(1, Math.min(st.hintsShown || 1, hints.length)));
      feedback = `<div class="quiz-feedback is-hint ${st.showSolution ? 'is-solution' : ''}">
        <div class="quiz-fb-head">
          <span class="fb-ico">${icon(st.showSolution ? 'bulb' : 'circleX', 16, 2.3)}</span>
          <strong>${st.showSolution ? 'Worked answer unlocked — finish the check' : (d?.specific ? esc(d.title) : 'Not quite — here’s a nudge')}</strong>
          <span class="fb-attempt">Attempt ${st.attempts}</span>
        </div>
        ${d?.specific && d.reason ? `<div class="quiz-diagnosis"><span class="mini-label">SLIP DIAGNOSIS</span><div>${renderInlineMathText(d.reason)}</div>${d.hint ? `<div class="quiz-targeted-hint"><span class="mini-label">TARGETED NEXT STEP</span><div>${renderInlineMathText(d.hint)}</div></div>` : ''}</div>` : ''}
        ${!st.showSolution && shownHints.length ? `<div class="quiz-hint-list"><span class="mini-label">HINT</span>${shownHints.map((h) => `<div class="quiz-hint-line">${renderInlineMathText(h)}</div>`).join('')}</div>` : ''}
        ${st.showSolution ? `<div class="quiz-solution">
          <div class="quiz-answer-reveal">Correct answer: <strong>${answerDisplayHTML(q)}</strong></div>
          <div class="mini-label">WORKED SOLUTION</div>
          <div class="quiz-solution-body">${renderMathText(q.solution || q.explain || '')}</div>
          <div class="quiz-finish-note">${isChoice ? 'Choose the correct option above to finish the check.' : 'Edit the answer and press Enter to finish the check.'}</div>
        </div>` : ''}
      </div>`;
    } else if (st.phase === 'success') {
      const last = idx >= total - 1;
      feedback = `<div class="quiz-feedback is-ok">
        <div class="quiz-fb-head">
          <span class="fb-ico">${icon('circleCheck', 16, 2.3)}</span>
          <strong>${st.attempts === 0 ? 'Correct!' : 'Solved — hint applied'}</strong>
          ${st.xp ? `<span class="fb-xp">+${st.xp} XP</span>` : ''}
        </div>
        <div class="quiz-fb-body">
          ${q.type !== 'choice' ? `<div class="quiz-answer-line">Answer: <strong>${answerDisplayHTML(q)}</strong></div>` : ''}
          <div class="quiz-explain">${renderInlineMathText(q.explain || q.solution || '')}</div>
          ${q.concept && q.concept.formula && String(q.concept.formula).trim() !== String(q.explain || '').trim() ? `<div class="quiz-concept"><span class="mini-label">${esc(q.concept.label || 'CONCEPT')}</span><span>${renderInlineMathText(q.concept.formula || '')}</span></div>` : ''}
        </div>
      </div>
      ${last
        ? `<div class="ic-done">${icon('trophy', 17)}<div><strong>Quick check complete · ${firstTryCount}/${total} first try</strong><span>This lesson is marked complete. Keep going with the worked examples, or jump to practice below.</span></div></div>`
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
        ${hintRow}
        ${feedback}
      </div>`;
  }

  function updateAutoLine(textOverride) {
    const el = container.querySelector('.ic-autoline, .quiz-autoline');
    if (!el) return;
    const span = el.querySelector('span:last-child');
    if (span) span.textContent = textOverride || autoLineText();
  }

  function scheduleAuto() {
    if (!st || st.phase === 'success') return;
    clearAuto();
    if (st.phase !== 'answering' || st.attempts > 0) { updateAutoLine(); return; }
    if (!isCompleteNumber(st.raw)) { updateAutoLine(); return; }
    updateAutoLine('Complete — checking now · Enter checks immediately');
    autoTimer = setTimeout(() => {
      autoTimer = null;
      if (!destroyed && st && st.phase === 'answering' && st.attempts === 0 && isCompleteNumber(st.raw)) submitNumeric();
    }, AUTO_MS);
  }

  function submitNumeric() {
    if (!st || st.phase === 'success' || current.type === 'choice') return;
    if (st.attempts > 0 && st.phase === 'hint' && !st.editedSinceMiss) {
      const inp = container.querySelector('.ic-input');
      if (inp) { inp.focus({ preventScroll: true }); inp.select?.(); }
      updateAutoLine('Edit your answer, then press Enter to check.');
      return;
    }
    const raw = String(st.raw || '').trim();
    const parsed = parseNumericAnswer(raw);
    if (!isCompleteNumber(raw) || parsed == null) {
      const inp = container.querySelector('.ic-input');
      if (inp) { inp.classList.add('is-invalid'); inp.focus(); }
      updateAutoLine('Enter a complete number (integer, decimal, or fraction like 3/4).');
      return;
    }
    clearAuto();
    if (questionAnswerCorrect(current, { parsed })) { finishCorrect(raw); return; }
    registerMiss({ raw, parsed, choiceIndex: null });
  }

  function submitChoice(i) {
    if (!st || st.phase === 'success' || current.type !== 'choice') return;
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
    st.editedSinceMiss = false;
    if (st.attempts >= 2) st.showSolution = true;
    st.hintsShown = Math.max(st.hintsShown, st.attempts >= 2 ? (current.hints?.length || 0) : 1);
    st.phase = 'hint';
    recordAnswer({ mode, correct: false, xp: 0 });
    render();
    if (current.type !== 'choice') {
      setTimeout(() => {
        if (destroyed) return;
        const inp = container.querySelector('.ic-input');
        if (inp) { inp.focus({ preventScroll: true }); inp.select?.(); }
      }, 20);
    }
  }

  function finishCorrect(raw) {
    const firstTry = st.attempts === 0;
    const xp = firstTry ? xpFirst : xpRetry;
    st.phase = 'success';
    st.solved = true;
    st.firstTry = firstTry;
    st.xp = xp;
    solvedCount += 1;
    if (firstTry) firstTryCount += 1;
    recordAnswer({ mode, correct: true, xp });
    results[idx] = { firstTry, attempts: st.attempts, raw, xp };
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
      if (current.type !== 'choice') {
        if (onControl && !typing) return;
        e.preventDefault();
        submitNumeric();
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
    if (current.type !== 'choice' && !typing && !onControl && /^[aA]$/.test(e.key)) {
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
