/**
 * Exam Hall — timed mock papers with instant checking, hints, worked
 * solutions, personalised suggestions and a diagnostic report. Grading and
 * suggestions come from the Rust backend; prompts are typeset by the bundled
 * TeX-subset renderer.
 */
import { apiGet, apiPost, ApiUnavailableError, backendHintHTML } from '../api.js';
import { icon } from '../icons.js';
import { esc, toast, openModal, closeModal, isModalOpen } from '../ui.js';
import { getExamData, saveExamAttempt } from '../arena-store.js';
import { renderMathText, renderInlineMathText } from '../math/tex.js';
import { enterFocus, leaveFocus } from '../focus.js';
import { loadSession, saveSession, clearSession } from '../quiz/session-store.js';

const LETTERS = ['A', 'B', 'C', 'D', 'E', 'F'];

function fmtPct(v, digits = 0) {
  if (!Number.isFinite(v)) return '—';
  return `${Number(Number(v).toFixed(digits))}%`;
}
function fmtClock(secs) {
  const s = Math.max(0, Math.ceil(secs));
  const m = Math.floor(s / 60);
  const r = s % 60;
  return `${String(m).padStart(2, '0')}:${String(r).padStart(2, '0')}`;
}
function fmtDate(iso) {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return '';
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
}
function fmtSeconds(secs) {
  const s = Math.max(0, Math.round(secs));
  const m = Math.floor(s / 60);
  const r = s % 60;
  return m > 0 ? `${m}m ${String(r).padStart(2, '0')}s` : `${r}s`;
}

export function mountExams(root, ctx) {
  let destroyed = false;
  let state = null; // active exam player state
  let keyHandler = null;
  let focusOn = false;

  function setOwnKeys(v) { root.dataset.ownKeys = v ? 'true' : 'false'; }

  function setFocus(on) {
    if (on && !focusOn) { enterFocus(); focusOn = true; }
    else if (!on && focusOn) { leaveFocus(); focusOn = false; }
  }

  function teardownExam() {
    if (state?.timerInt) clearInterval(state.timerInt);
    if (state) state.destroyed = true;
    state = null;
    setFocus(false);
  }

  function renderErrorView(err, { retry, backHash = '#/exams' } = {}) {
    const offline = err instanceof ApiUnavailableError;
    root.innerHTML = `
      <div class="view exams-view exam-error-view">
        ${offline ? backendHintHTML() : `<div class="backend-offline"><div class="eyebrow">EXAM HALL ERROR</div><h2>Something interrupted the paper.</h2><p>${esc(err?.message || String(err))}</p></div>`}
        <div class="error-actions">
          ${retry ? `<button class="btn btn-primary" id="exam-error-retry">${icon('reset', 15)} Try again</button>` : ''}
          <button class="btn btn-ghost" id="exam-error-back">${icon('arrowLeft', 15)} Back to Exam Hall</button>
        </div>
      </div>`;
    root.querySelector('#exam-error-retry')?.addEventListener('click', retry);
    root.querySelector('#exam-error-back')?.addEventListener('click', () => ctx.navigate('exams'));
    void backHash;
  }

  // =========================================================================
  // Hub
  // =========================================================================
  function renderHubLoading() {
    setOwnKeys(false);
    root.innerHTML = `
      <div class="view exams-view exam-hub-loading">
        <div class="loading-ring"><span></span></div>
        <div class="eyebrow">EXAM HALL</div>
        <p>Unpacking the exam papers…</p>
      </div>`;
  }

  async function bootHub() {
    teardownExam();
    setOwnKeys(false);
    renderHubLoading();
    try {
      const data = await apiGet('/api/exams');
      if (destroyed) return;
      renderHub(data.exams || []);
    } catch (err) {
      if (destroyed) return;
      renderErrorView(err, { retry: bootHub });
    }
  }

  function renderHub(exams) {
    const records = getExamData().bests || {};
    const attempts = (getExamData().attempts || []).length;
    const bestScores = exams.map((e) => records[e.id]?.pct).filter((v) => Number.isFinite(v));
    const avgBest = bestScores.length ? bestScores.reduce((a, b) => a + b, 0) / bestScores.length : null;
    const totalQuestions = exams.reduce((a, e) => a + e.question_count, 0);

    root.innerHTML = `
      <div class="view exams-view">
        <header class="exams-hero">
          <div class="exams-hero-copy">
            <div class="eyebrow"><span class="eyebrow-dot"></span>EXAM HALL</div>
            <h1>Sit a real <em>mock exam.</em></h1>
            <p>${exams.length} compact papers modelled on the exams students actually face — linear algebra midterms, olympiad number theory, AMC/AIME sprints, calculus qualifiers, discrete maths, a trig·complex·geometry checkpoint and a MATH Level 4–5 challenge. Check each answer for a worked solution and a targeted suggestion, then finish for a full diagnostic report.</p>
          </div>
          <div class="exams-hero-side">
            <div class="exams-hero-stat"><strong>${exams.length}</strong><span>mock papers</span></div>
            <div class="exams-hero-stat"><strong>${totalQuestions}</strong><span>exam questions</span></div>
            <div class="exams-hero-stat"><strong>${avgBest === null ? '—' : fmtPct(avgBest)}</strong><span>${avgBest === null ? 'no attempts yet' : `avg best · ${attempts} attempt${attempts === 1 ? '' : 's'}`}</span></div>
          </div>
        </header>

        <div class="exam-steps">
          <div class="exam-step"><span class="step-ico" style="--c:var(--accent)">${icon('clock', 18)}</span><div><strong>1 · Attempt under the clock</strong><p>Each paper has a suggested time. The countdown auto-submits when it reaches zero; you can finish early at any point.</p></div></div>
          <div class="exam-step"><span class="step-ico" style="--c:var(--emerald)">${icon('circleCheck', 18)}</span><div><strong>2 · Check with worked solutions</strong><p>Check any answer to see whether it is right, read a full worked solution and get a suggestion for that exact skill.</p></div></div>
          <div class="exam-step"><span class="step-ico" style="--c:var(--amber)">${icon('target', 18)}</span><div><strong>3 · Get your next moves</strong><p>The final report breaks down topics, logs every attempt and points you to the right blitz, lab, calculus unit or recipe for your weak spots.</p></div></div>
        </div>

        <div class="exam-grid">
          ${exams.map((exam, idx) => {
            const accent = exam.accent || '#3B63F6';
            const best = records[exam.id];
            return `
              <article class="exam-card" style="--ec:${accent}; --i:${idx}">
                <div class="exam-card-top">
                  <span class="exam-level">${esc(exam.difficulty)}</span>
                  <span class="exam-meta-chip">${icon('clock', 13)} ${exam.duration_minutes} min</span>
                  <span class="exam-meta-chip">${icon('layers', 13)} ${exam.question_count} questions</span>
                  <span class="exam-best-chip ${best ? 'has-best' : ''}">${best ? `${icon('trophy', 12)} Best ${fmtPct(best.pct)} · ${best.correct}/${best.total}` : 'Not attempted'}</span>
                </div>
                <h2>${esc(exam.title)}</h2>
                <div class="exam-card-sub">${esc(exam.subtitle)}</div>
                <p>${esc(exam.description)}</p>
                <div class="exam-topic-chips">${(exam.topics || []).map((t) => `<span>${esc(t)}</span>`).join('')}</div>
                <div class="exam-card-foot">
                  <div class="exam-source">${icon('book', 14)}<span>${esc(exam.source)}</span></div>
                  <button class="btn btn-primary exam-start-btn" data-exam="${esc(exam.id)}">${best ? 'Retake paper' : 'Start paper'} ${icon('arrowRight', 15)}</button>
                </div>
              </article>`;
          }).join('')}
          <aside class="exam-tip-card">
            <div class="eyebrow">EXAM-DAY HABITS</div>
            <h3>How strong students use mock papers</h3>
            <ul>
              <li>${icon('check', 14, 2.4)}<span><strong>Attempt first, peek second.</strong> Give each question a real try and a written answer before opening hints.</span></li>
              <li>${icon('check', 14, 2.4)}<span><strong>Check immediately, review later.</strong> Instant solutions stop mistakes from hardening; the final report reveals patterns.</span></li>
              <li>${icon('check', 14, 2.4)}<span><strong>Drill the weakest topic.</strong> Every report routes you to the right five-minute blitz, interactive lab, calculus unit, recipe or procedural auto quiz; do it while the paper is fresh.</span></li>
              <li>${icon('check', 14, 2.4)}<span><strong>Retake after 48 hours.</strong> A higher score on the same paper proves the ideas moved into long-term memory.</span></li>
            </ul>
            <div class="exam-tip-foot">
              <button class="btn btn-dark btn-block" id="exam-tip-arena">${icon('bolt', 15)} Warm up in the Marathon Arena</button>
            </div>
          </aside>
        </div>
      </div>`;

    root.querySelectorAll('[data-exam]').forEach((btn) => btn.addEventListener('click', () => {
      ctx.navigate(`exams/${btn.dataset.exam}`);
    }));
    root.querySelector('#exam-tip-arena')?.addEventListener('click', () => ctx.navigate('marathons'));
  }

  // =========================================================================
  // Player
  // =========================================================================
  async function bootExam(examId) {
    teardownExam();
    setOwnKeys(false);
    root.innerHTML = `
      <div class="view exams-view exam-hub-loading">
        <div class="loading-ring"><span></span></div>
        <div class="eyebrow">EXAM HALL</div>
        <p>Printing your paper…</p>
      </div>`;
    try {
      const exam = await apiGet(`/api/exams/${encodeURIComponent(examId)}`);
      if (destroyed) return;
      startExam(exam);
    } catch (err) {
      if (destroyed) return;
      renderErrorView(err, { retry: () => bootExam(examId) });
    }
  }

  function examSessionKey(examId) { return `exam.${examId}`; }

  function persistExam() {
    if (!state || state.finished || state.destroyed) return;
    saveSession(examSessionKey(state.exam.id), {
      examId: state.exam.id,
      idx: state.idx,
      answers: state.answers,
      startedAt: state.startedAt,
      endAt: state.endAt,
      durationSecs: state.durationSecs,
      finished: false,
    });
  }

  function clearExamSession(examId) {
    if (examId) clearSession(examSessionKey(examId));
  }

  function startExam(exam) {
    const now = Date.now();
    const saved = loadSession(examSessionKey(exam.id));
    const hasSaved = Boolean(
      saved
      && saved.examId === exam.id
      && saved.answers && typeof saved.answers === 'object'
      && Number.isFinite(saved.endAt)
      && Number.isFinite(saved.startedAt)
      && saved.finished !== true,
    );
    if (saved && !hasSaved) clearExamSession(exam.id);
    const savedIdx = hasSaved && Number.isInteger(saved.idx) ? Math.max(0, Math.min(exam.questions.length - 1, saved.idx)) : 0;
    state = {
      exam, idx: savedIdx,
      answers: hasSaved ? saved.answers : {}, // qid -> { raw, checked, correct, feedback, hintOpen }
      startedAt: hasSaved ? saved.startedAt : now,
      endAt: hasSaved ? saved.endAt : now + exam.duration_minutes * 60 * 1000,
      durationSecs: exam.duration_minutes * 60,
      timerInt: null,
      finished: false,
      report: null,
      saveRes: null,
      destroyed: false,
      submitting: false,
      resumed: hasSaved,
    };
    setOwnKeys(true);
    setFocus(true);

    root.innerHTML = `
      <div class="view exam-player-view" style="--ec:${exam.accent || '#3B63F6'}">
        <header class="exam-top">
          <button class="session-back" id="exam-back">${icon('arrowLeft', 17)}<span>Exam Hall</span></button>
          <div class="exam-heading">
            <div class="eyebrow">${esc(exam.difficulty.toUpperCase())} · ${exam.duration_minutes} MIN PAPER</div>
            <h1>${esc(exam.title)}</h1>
          </div>
          <div class="exam-top-right">
            <div class="exam-timer" id="exam-timer" title="Time remaining">
              ${icon('clock', 16)}
              <div><strong id="exam-timer-text">${fmtClock(state.durationSecs)}</strong><small>of ${fmtClock(state.durationSecs)}</small></div>
            </div>
            <button class="btn btn-dark btn-sm" id="exam-finish">${icon('trophy', 14)} Finish exam</button>
          </div>
        </header>
        <div class="exam-body">
          <aside class="exam-side">
            <section class="exam-map-card">
              <div class="exam-map-head"><span class="mini-label">QUESTION MAP</span><span id="exam-progress-count">0 / ${exam.questions.length} checked</span></div>
              <div class="exam-grid-map" id="exam-map" role="list"></div>
              <div class="exam-map-legend">
                <span><i class="map-dot current"></i>current</span>
                <span><i class="map-dot correct"></i>correct</span>
                <span><i class="map-dot wrong"></i>review</span>
                <span><i class="map-dot touched"></i>in progress</span>
              </div>
            </section>
            <section class="exam-info-card">
              <div class="mini-label">PAPER DETAILS</div>
              <p class="exam-info-source">${icon('book', 14)} ${esc(exam.source)}</p>
              <p class="exam-info-tip">${icon('bulb', 14)} Check answers as you go to unlock worked solutions. Unchecked questions are graded from whatever is typed; blanks score 0.</p>
            </section>
            ${(exam.formula_sheet || []).length ? `
              <section class="exam-formula-card">
                <div class="mini-label">FORMULA SHEET</div>
                <div class="formula-list">
                  ${exam.formula_sheet.map((sec, i) => `<details class="formula-sec" ${i === 0 ? 'open' : ''}><summary>${esc(sec.title)}${icon('chevronDown', 14)}</summary><div class="formula-lines">${sec.lines.map((line) => `<div class="formula-line">${renderInlineMathText(line)}</div>`).join('')}</div></details>`).join('')}
                </div>
              </section>` : ''}
          </aside>
          <main class="exam-main" id="exam-main" aria-live="polite"></main>
        </div>
      </div>`;

    root.querySelector('#exam-back').addEventListener('click', confirmLeaveExam);
    root.querySelector('#exam-finish').addEventListener('click', () => finishExam(false));
    state.timerInt = setInterval(tickTimer, 200);
    tickTimer();
    renderQuestion();
  }

  function remainingMs() {
    if (!state) return 0;
    return Math.max(0, state.endAt - Date.now());
  }

  function tickTimer() {
    if (!state || state.finished) return;
    const rem = remainingMs();
    const text = root.querySelector('#exam-timer-text');
    const box = root.querySelector('#exam-timer');
    if (text) text.textContent = fmtClock(rem / 1000);
    box?.classList.toggle('is-urgent', rem <= 60000);
    if (rem <= 0) {
      toast('Time is up — submitting your paper.', 'info');
      finishExam(true);
    }
  }

  function ensureAnswer(qid) {
    if (!state.answers[qid]) state.answers[qid] = { raw: '', checked: false, correct: null, feedback: null, hintOpen: false };
    return state.answers[qid];
  }

  function currentQuestion() {
    return state.exam.questions[state.idx];
  }

  function renderMap() {
    const map = root.querySelector('#exam-map');
    if (!map || !state) return;
    const { exam } = state;
    map.innerHTML = exam.questions.map((q, i) => {
      const a = state.answers[q.id];
      let cls = '';
      if (a?.checked) cls = a.correct ? 'is-correct' : 'is-wrong';
      else if (a?.raw) cls = 'is-touched';
      if (i === state.idx) cls += ' is-current';
      const status = a?.checked ? (a.correct ? 'correct' : 'incorrect') : (a?.raw ? 'in progress' : 'not answered');
      return `<button type="button" class="exam-map-btn ${cls}" data-goto="${i}" aria-label="Question ${i + 1}: ${status}" ${i === state.idx ? 'aria-current="true"' : ''}>${i + 1}</button>`;
    }).join('');
    map.querySelectorAll('[data-goto]').forEach((btn) => btn.addEventListener('click', () => {
      state.idx = Number(btn.dataset.goto);
      renderQuestion();
    }));
    const checked = exam.questions.filter((q) => state.answers[q.id]?.checked).length;
    const countEl = root.querySelector('#exam-progress-count');
    if (countEl) countEl.textContent = `${checked} / ${exam.questions.length} checked`;
  }

  function answerSummaryText(raw, q) {
    if (!raw) return '';
    if (q.type === 'choice') {
      const i = Number(raw);
      return `${LETTERS[i] || '?'} — ${q.options?.[i] ?? ''}`;
    }
    return raw;
  }

  function renderQuestion({ focusPrimary = false } = {}) {
    if (!state || state.finished) return;
    const { exam, idx } = state;
    const q = exam.questions[idx];
    const a = ensureAnswer(q.id);
    const isLast = idx === exam.questions.length - 1;
    const main = root.querySelector('#exam-main');
    if (!main) return;
    const diffClass = q.difficulty.toLowerCase().replace(/[^a-z]/g, '');
    const primaryDisabled = !a.checked && !a.raw.trim();
    renderMap();

    let answerHTML;
    if (q.type === 'choice') {
      answerHTML = `<div class="exam-choice-list" role="group" aria-label="Answer choices">
        ${(q.options || []).map((opt, i) => {
          let cls = '';
          if (a.checked) {
            if (i === a.feedback.expected_choice_index) cls = 'is-correct';
            else if (!a.correct && String(i) === a.raw) cls = 'is-wrong';
            else cls = 'is-muted';
          } else if (String(i) === a.raw) cls = 'is-selected';
          return `<button type="button" class="exam-choice ${cls}" data-choice="${i}" ${a.checked ? 'disabled' : ''}>
            <span class="exam-choice-letter">${LETTERS[i]}</span>
            <span class="exam-choice-text">${renderInlineMathText(opt)}</span>
            <span class="exam-choice-mark">${a.checked && i === a.feedback.expected_choice_index ? icon('check', 16, 2.4) : (a.checked && !a.correct && String(i) === a.raw ? icon('x', 15, 2.4) : '')}</span>
          </button>`;
        }).join('')}
      </div>`;
    } else {
      answerHTML = `<form class="exam-answer-form" id="exam-answer-form" autocomplete="off" novalidate>
        <label class="mini-label" for="exam-input">YOUR ANSWER</label>
        <div class="exam-answer-row">
          <span class="exam-answer-eq">=</span>
          <input id="exam-input" class="exam-answer-input ${a.checked ? (a.correct ? 'is-correct' : 'is-wrong') : ''}" type="text" inputmode="decimal" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" placeholder="${q.type === 'numeric' ? 'number or fraction, e.g. 2/9' : 'your answer'}" value="${esc(a.raw)}" ${a.checked ? 'disabled' : ''} aria-label="Your answer">
          ${a.checked ? `<span class="exam-answer-badge ${a.correct ? 'ok' : 'miss'}">${icon(a.correct ? 'check' : 'x', 15, 2.4)} ${a.correct ? 'Correct' : 'Review'}</span>` : '<span class="exam-enter-hint"><kbd>Enter</kbd> to check</span>'}
        </div>
      </form>`;
    }

    const hintOpen = a.hintOpen && (q.hints || []).length > 0;
    main.innerHTML = `
      <article class="exam-question">
        <div class="exam-q-head">
          <div class="exam-q-number">Question <strong>${idx + 1}</strong><span>/ ${exam.questions.length}</span></div>
          <div class="exam-q-tags">
            <span class="exam-tag topic">${esc(q.topic)}</span>
            <span class="exam-tag skill">${esc(q.skill)}</span>
            <span class="exam-tag diff ${diffClass}">${esc(q.difficulty)}</span>
          </div>
        </div>
        <div class="exam-stem">${renderMathText(q.prompt)}</div>
        ${q.figure ? `<div class="exam-figure">${q.figure}</div>` : ''}
        <div class="exam-answer-zone">
          ${answerHTML}
        </div>
        ${(q.hints || []).length ? `
          <div class="exam-hint-box" id="exam-hint-box" ${hintOpen ? '' : 'hidden'}>
            <div class="hint-title">${icon('bulb', 15)} <span>Hint${q.hints.length > 1 ? 's' : ''}</span></div>
            <ul>${q.hints.map((h) => `<li>${renderInlineMathText(h)}</li>`).join('')}</ul>
          </div>` : ''}
        <div id="exam-feedback">${a.checked ? feedbackHTML(a.feedback, q) : ''}</div>
        <div class="exam-actions">
          <button type="button" class="btn btn-ghost" id="exam-prev" ${idx === 0 ? 'disabled' : ''}>${icon('arrowLeft', 15)} Previous</button>
          <div class="exam-actions-mid">
            ${(q.hints || []).length ? `<button type="button" class="btn btn-ghost ${hintOpen ? 'is-active' : ''}" id="exam-hint-btn">${icon('bulb', 15)} ${hintOpen ? 'Hide hint' : 'Hint'} <kbd>H</kbd></button>` : ''}
          </div>
          <div class="exam-actions-right">
            <button type="button" class="btn btn-ghost" id="exam-next-ghost">${isLast ? 'Finish exam' : (a.checked ? 'Next' : 'Skip')} ${icon('arrowRight', 15)}</button>
            <button type="button" class="btn btn-primary btn-lg ${a.checked && a.correct ? 'is-success' : ''}" id="exam-primary" ${primaryDisabled ? 'disabled' : ''}>
              ${a.checked ? `${isLast ? 'Finish exam' : 'Next question'} ${icon('arrowRight', 16)}` : `${icon('check', 17, 2.4)} Check answer <kbd>Enter</kbd>`}
            </button>
          </div>
        </div>
      </article>
    `;

    // ---- bind question controls ----
    const input = main.querySelector('#exam-input');
    const form = main.querySelector('#exam-answer-form');
    if (input && !a.checked) {
      input.addEventListener('input', () => {
        a.raw = input.value;
        persistExam();
        const prim = main.querySelector('#exam-primary');
        if (prim) prim.disabled = !a.raw.trim();
        input.classList.remove('is-invalid');
        const mapBtn = root.querySelector(`#exam-map [data-goto="${idx}"]`);
        if (mapBtn && a.raw.trim() && !mapBtn.classList.contains('is-correct') && !mapBtn.classList.contains('is-wrong')) mapBtn.classList.add('is-touched');
      });
      form?.addEventListener('submit', (e) => { e.preventDefault(); checkCurrent(); });
      setTimeout(() => { if (state && !state.finished && !state.answers[q.id]?.checked) input.focus({ preventScroll: true }); }, 20);
    }
    main.querySelectorAll('.exam-choice').forEach((btn) => {
      btn.addEventListener('click', () => {
        if (a.checked) return;
        a.raw = btn.dataset.choice;
        persistExam();
        main.querySelectorAll('.exam-choice').forEach((b) => b.classList.toggle('is-selected', b === btn));
        const prim = main.querySelector('#exam-primary');
        if (prim) { prim.disabled = false; prim.focus({ preventScroll: true }); }
        renderMap();
      });
    });
    main.querySelector('#exam-hint-btn')?.addEventListener('click', () => {
      a.hintOpen = !a.hintOpen;
      renderQuestion();
    });
    main.querySelector('#exam-prev')?.addEventListener('click', () => { if (state.idx > 0) { state.idx -= 1; renderQuestion(); } });
    main.querySelector('#exam-next-ghost')?.addEventListener('click', goNextOrFinish);
    main.querySelector('#exam-primary')?.addEventListener('click', () => {
      if (state && !state.finished) {
        if (a.checked) goNextOrFinish();
        else checkCurrent();
      }
    });
    if (focusPrimary) {
      const prim = main.querySelector('#exam-primary');
      if (prim && !prim.disabled) setTimeout(() => prim.focus({ preventScroll: true }), 30);
    }
    state.destroyed = false;
    persistExam();
  }

  async function checkCurrent() {
    if (!state || state.finished || state.submitting) return;
    const q = currentQuestion();
    const a = ensureAnswer(q.id);
    if (a.checked) return;
    const raw = a.raw.trim();
    if (!raw) {
      const inp = root.querySelector('#exam-input');
      if (inp) { inp.classList.add('is-invalid'); inp.focus(); }
      toast('Write or choose an answer before checking.', 'info');
      return;
    }
    state.submitting = true;
    const prim = root.querySelector('#exam-primary');
    if (prim) { prim.disabled = true; prim.innerHTML = '<span class="btn-spinner"></span> Checking…'; }
    try {
      const fb = await apiPost(`/api/exams/${encodeURIComponent(state.exam.id)}/check`, { question_id: q.id, answer: raw });
      if (destroyed || !state || state.finished) return;
      state.submitting = false;
      a.raw = raw;
      a.checked = true;
      a.correct = fb.correct;
      a.feedback = fb;
      renderQuestion({ focusPrimary: true });
    } catch (err) {
      if (destroyed || !state) return;
      state.submitting = false;
      toast(err instanceof ApiUnavailableError ? 'Rust backend is offline — restart it and try again.' : (err.message || 'Could not check that answer.'), 'error');
      renderQuestion();
    }
  }

  function feedbackHTML(fb, q) {
    const answerLine = fb.correct
      ? `Correct answer: <strong>${esc(fb.expected_display)}</strong>`
      : `Your answer: <strong>${esc(fb.your_display)}</strong> · Correct answer: <strong>${esc(fb.expected_display)}</strong>`;
    return `
      <div class="exam-fb-card ${fb.correct ? 'is-correct' : 'is-wrong'}">
        <div class="exam-fb-head">
          <span class="exam-fb-ico">${icon(fb.correct ? 'circleCheck' : 'circleX', 20)}</span>
          <div>
            <strong>${fb.correct ? 'Correct — nicely done.' : 'Not quite — here is the full picture.'}</strong>
            <small>${answerLine}</small>
          </div>
          <span class="exam-fb-skill">${esc(q.skill)}</span>
        </div>
        <div class="exam-fb-grid">
          <div class="exam-fb-block">
            <span class="mini-label">WORKED SOLUTION</span>
            <div class="exam-solution">${renderMathText(fb.solution)}</div>
          </div>
          <div class="exam-fb-block exam-fb-suggest">
            <span class="mini-label">SUGGESTION</span>
            <div class="exam-suggest-body">${icon('bulb', 16)}<p>${renderInlineMathText(fb.suggestion)}</p></div>
          </div>
        </div>
      </div>`;
  }

  function goNextOrFinish() {
    if (!state || state.finished) return;
    if (state.idx < state.exam.questions.length - 1) {
      state.idx += 1;
      renderQuestion();
    } else {
      finishExam(false);
    }
  }

  function confirmLeaveExam() {
    if (!state) { ctx.navigate('exams'); return; }
    const attempted = Object.values(state.answers || {}).filter((a) => a?.raw?.trim()).length;
    if (state.finished || attempted === 0) {
      clearExamSession(state.exam?.id);
      ctx.navigate('exams');
      return;
    }
    openModal(`
      <div class="confirm-card">
        <div class="confirm-icon">${icon('trophy', 22)}</div>
        <h2 id="confirm-leave-title">Leave this paper?</h2>
        <p>You have ${attempted} answer${attempted === 1 ? '' : 's'} in progress. Leaving discards this attempt without a report.</p>
        <div class="confirm-actions">
          <button class="btn btn-ghost" data-leave="stay">Keep working</button>
          <button class="btn btn-primary" data-leave="leave">Leave paper</button>
        </div>
      </div>
    `, {
      className: 'modal-confirm', labelledBy: 'confirm-leave-title',
      onMount: (card) => {
        card.querySelector('[data-leave="stay"]').addEventListener('click', closeModal);
        card.querySelector('[data-leave="leave"]').addEventListener('click', () => {
          closeModal();
          if (state) clearExamSession(state.exam.id);
          ctx.navigate('exams');
        });
      },
    });
  }

  function finishExam(auto = false) {
    if (!state || state.finished || state.submittingReport) return;
    const exam = state.exam;
    const answers = state.answers || {};
    const attempted = exam.questions.filter((q) => answers[q.id]?.raw?.trim()).length;
    const unchecked = exam.questions.filter((q) => answers[q.id]?.raw?.trim() && !answers[q.id]?.checked).length;
    if (auto) { submitPaper(); return; }
    const rem = remainingMs();
    const copy = attempted >= exam.questions.length && unchecked === 0
      ? `All ${exam.questions.length} questions have an answer. Submit your paper to see the score, topic breakdown, worked review and personalised next steps.`
      : `You have answers for ${attempted} of ${exam.questions.length} questions${unchecked ? ` (${unchecked} not checked yet — typed answers are still graded)` : ''}. Blanks score 0. You still have ${fmtClock(rem / 1000)} on the clock.`;
    openModal(`
      <div class="confirm-card">
        <div class="confirm-icon">${icon('trophy', 22)}</div>
        <h2 id="confirm-finish-title">Finish ${esc(exam.title)}?</h2>
        <p>${copy}</p>
        <div class="confirm-actions">
          <button class="btn btn-ghost" data-finish="stay">Keep working</button>
          <button class="btn btn-primary" data-finish="go">Submit paper</button>
        </div>
      </div>
    `, {
      className: 'modal-confirm', labelledBy: 'confirm-finish-title',
      onMount: (card) => {
        card.querySelector('[data-finish="stay"]').addEventListener('click', closeModal);
        card.querySelector('[data-finish="go"]').addEventListener('click', () => { closeModal(); submitPaper(); });
      },
    });
  }

  async function submitPaper() {
    if (!state || state.finished || state.submittingReport) return;
    closeModal();
    state.submittingReport = true;
    if (state.timerInt) { clearInterval(state.timerInt); state.timerInt = null; }
    const exam = state.exam;
    const elapsed = Math.min(state.durationSecs, Math.round((Date.now() - state.startedAt) / 1000));
    const payload = {};
    for (const q of exam.questions) {
      const raw = state.answers?.[q.id]?.raw?.trim();
      if (raw) payload[q.id] = raw;
    }
    // Show a lightweight finishing overlay inside the main card.
    const main = root.querySelector('#exam-main');
    if (main) {
      main.innerHTML = `<div class="exam-finishing"><div class="loading-ring"><span></span></div><div class="eyebrow">GRADING PAPER</div><h2>Marking ${exam.questions.length} questions…</h2><p>Score, topic breakdown and suggestions are on the way.</p></div>`;
    }
    try {
      const report = await apiPost(`/api/exams/${encodeURIComponent(exam.id)}/submit`, { answers: payload, elapsed_secs: elapsed });
      if (destroyed || !state) return;
      state.finished = true;
      state.submittingReport = false;
      state.report = report;
      clearExamSession(exam.id);
      const saveRes = saveExamAttempt({
        examId: exam.id, title: exam.title, correct: report.correct_count, total: report.total, pct: report.score_pct, elapsedSecs: report.elapsed_secs,
      });
      state.saveRes = saveRes;
      renderReport(report, state);
    } catch (err) {
      if (destroyed || !state) return;
      state.submittingReport = false;
      state.finished = false;
      toast(err instanceof ApiUnavailableError ? 'Rust backend went offline while grading. Your answers are still here.' : (err.message || 'Could not grade the paper.'), 'error');
      state.endAt = Date.now() + Math.max(30000, remainingMs());
      state.timerInt = setInterval(tickTimer, 200);
      tickTimer();
      renderQuestion();
    }
  }

  // =========================================================================
  // Report
  // =========================================================================
  function renderReport(report, st) {
    const exam = st.exam;
    const save = st.saveRes || { isBest: false, prevBest: null, xpGained: 0 };
    const total = report.total || 1;
    const pct = Math.max(0, Math.min(100, report.score_pct));
    const C = 2 * Math.PI * 46;
    const firstWrong = report.questions.findIndex((r) => !r.correct);
    const bestNote = save.isBest
      ? (save.prevBest ? `New best · up from ${fmtPct(save.prevBest.pct)}` : 'First score on this paper')
      : (save.prevBest ? `Personal best: ${fmtPct(save.prevBest.pct)}` : '');
    setOwnKeys(true);

    root.innerHTML = `
      <div class="view exam-report-view" style="--ec:${exam.accent || '#3B63F6'}">
        <header class="exam-report-top">
          <button class="session-back" id="rep-back">${icon('arrowLeft', 17)}<span>Exam Hall</span></button>
          <div class="eyebrow">EXAM REPORT · ${esc(exam.title.toUpperCase())}</div>
          <div class="exam-report-top-actions">
            <button class="btn btn-ghost btn-sm" id="rep-arena">${icon('bolt', 14)} Marathon Arena</button>
            <button class="btn btn-primary btn-sm" id="rep-retake">${icon('reset', 14)} Retake paper</button>
          </div>
        </header>

        <section class="rep-hero" data-tier="${esc(report.rank_tier)}">
          <div class="rep-score-wrap">
            <div class="rep-ring">
              <svg viewBox="0 0 108 108"><circle cx="54" cy="54" r="46" class="rep-ring-bg"/><circle cx="54" cy="54" r="46" class="rep-ring-fg" style="stroke-dasharray:${C.toFixed(1)};stroke-dashoffset:${(C * (1 - pct / 100)).toFixed(1)}"/></svg>
              <div class="rep-ring-label"><strong>${fmtPct(pct)}</strong><span>${report.correct_count} / ${report.total}</span></div>
            </div>
            <div class="rep-score-copy">
              <div class="eyebrow">${esc(exam.difficulty.toUpperCase())} PAPER · ${fmtSeconds(report.elapsed_secs)} USED OF ${exam.duration_minutes} MIN</div>
              <h1>${esc(report.rank)}</h1>
              <p>${esc(exam.title)} · ${report.correct_count} correct · ${report.answered_count - report.correct_count} incorrect · ${report.skipped_count} blank${report.skipped_count === 1 ? '' : 's'}</p>
              ${bestNote ? `<span class="rep-best">${icon('star', 13)} ${esc(bestNote)}${save.xpGained ? ` · +${save.xpGained} XP` : ''}</span>` : (save.xpGained ? `<span class="rep-best">${icon('bolt', 13)} +${save.xpGained} XP added to your profile</span>` : '')}
            </div>
          </div>
          <div class="rep-hero-stats">
            <div><span>Correct</span><strong>${report.correct_count}<small>/${report.total}</small></strong></div>
            <div><span>Answered</span><strong>${report.answered_count}<small>/${report.total}</small></strong></div>
            <div><span>Blank</span><strong>${report.skipped_count}</strong></div>
            <div><span>Time used</span><strong>${fmtClock(report.elapsed_secs)}</strong></div>
          </div>
        </section>

        <div class="rep-columns">
          <section class="rep-card">
            <div class="rep-card-head"><div><div class="eyebrow">TOPIC BREAKDOWN</div><h3>Where the marks came from</h3></div></div>
            <div class="rep-topics">
              ${report.by_topic.map((t) => {
                const cls = t.pct >= 75 ? 'is-strong' : t.pct >= 50 ? 'is-mid' : 'is-weak';
                return `<div class="rep-topic ${cls}">
                  <div class="rep-topic-top"><strong>${esc(t.topic)}</strong><span>${t.correct}/${t.total} · ${fmtPct(t.pct)}</span></div>
                  <div class="rep-bar"><span style="width:${Math.max(0, Math.min(100, t.pct))}%"></span></div>
                </div>`;
              }).join('')}
            </div>
          </section>
          <section class="rep-card rep-suggest-card">
            <div class="rep-card-head"><div><div class="eyebrow">YOUR NEXT MOVES</div><h3>Suggested from this paper</h3></div></div>
            <div class="rep-suggestions">
              ${report.suggestions.map((s) => `
                <div class="rep-suggestion ${s.action_kind ? 'has-action' : ''}">
                  <div class="rep-sug-icon">${icon(s.action_kind === 'marathon' ? 'bolt' : s.action_kind === 'track' ? 'target' : s.action_kind === 'recipe' ? 'function' : s.action_kind === 'lab' ? 'shapes' : s.action_kind === 'course' ? 'layers' : s.action_kind === 'quiz' ? 'shuffle' : 'bulb', 17)}</div>
                  <div class="rep-sug-copy">
                    <strong>${esc(s.title)}</strong>
                    <p>${renderInlineMathText(s.body)}</p>
                    ${s.action_kind ? `<button type="button" class="btn btn-ghost btn-sm rep-action" data-action-kind="${esc(s.action_kind)}" data-action-target="${esc(s.action_target)}">${esc(s.action_label)} ${icon('arrowRight', 14)}</button>` : ''}
                  </div>
                </div>`).join('')}
            </div>
          </section>
        </div>

        <section class="rep-review">
          <div class="rep-card-head">
            <div><div class="eyebrow">FULL REVIEW</div><h3>Every question, solution &amp; suggestion</h3></div>
            <span class="rep-review-hint">Open any row to study the worked solution</span>
          </div>
          <div class="rep-review-list">
            ${report.questions.map((r, i) => {
              const statusLabel = r.correct ? 'Correct' : (r.answered ? 'Incorrect' : 'Blank');
              const open = i === firstWrong;
              return `<details class="rep-q ${r.correct ? 'is-correct' : 'is-wrong'}" ${open ? 'open' : ''}>
                <summary>
                  <span class="rep-q-num">${i + 1}</span>
                  <span class="rep-q-ico">${icon(r.correct ? 'circleCheck' : 'circleX', 18)}</span>
                  <span class="rep-q-title"><strong>${esc(r.skill)}</strong><small>${esc(r.topic)} · ${esc(r.difficulty)}${r.answered ? '' : ' · left blank'}</small></span>
                  <span class="rep-q-ans"><small>Your answer</small><strong>${esc(r.your_answer)}</strong></span>
                  <span class="rep-q-right"><small>Correct</small><strong>${esc(r.expected_display)}</strong></span>
                  <span class="rep-q-caret">${icon('chevronDown', 16)}</span>
                </summary>
                <div class="rep-q-body">
                  <div class="rep-q-grid">
                    <div class="rep-q-question">
                      <div class="mini-label">QUESTION</div>
                      <div class="exam-stem">${renderMathText(r.prompt)}</div>
                    </div>
                    <div class="rep-q-side">
                      <div class="rep-answer-row ${r.correct ? 'ok' : 'bad'}"><span>Your answer</span><strong>${esc(r.your_answer)}</strong></div>
                      <div class="rep-answer-row ok"><span>Correct answer</span><strong>${esc(r.expected_display)}</strong></div>
                      <div class="rep-suggestion-line">${icon('bulb', 15)}<p>${renderInlineMathText(r.suggestion)}</p></div>
                    </div>
                  </div>
                  <div class="rep-solution">
                    <div class="mini-label">WORKED SOLUTION</div>
                    ${renderMathText(r.solution)}
                  </div>
                </div>
              </details>`;
            }).join('')}
          </div>
        </section>

        <div class="rep-bottom-actions">
          <button class="btn btn-ghost btn-lg" id="rep-bottom-back">${icon('arrowLeft', 16)} Back to Exam Hall</button>
          <button class="btn btn-ghost btn-lg" id="rep-bottom-arena">${icon('bolt', 16)} Marathon Arena</button>
          <button class="btn btn-primary btn-lg" id="rep-bottom-retake">${icon('reset', 16)} Retake paper</button>
        </div>
      </div>`;

    const goHub = () => ctx.navigate('exams');
    const goRetake = () => ctx.navigate(`exams/${exam.id}`);
    root.querySelector('#rep-back')?.addEventListener('click', goHub);
    root.querySelector('#rep-bottom-back')?.addEventListener('click', goHub);
    root.querySelector('#rep-retake')?.addEventListener('click', goRetake);
    root.querySelector('#rep-bottom-retake')?.addEventListener('click', goRetake);
    root.querySelector('#rep-arena')?.addEventListener('click', () => ctx.navigate('marathons'));
    root.querySelector('#rep-bottom-arena')?.addEventListener('click', () => ctx.navigate('marathons'));
    root.querySelectorAll('.rep-action').forEach((btn) => btn.addEventListener('click', () => {
      followAction(btn.dataset.actionKind, btn.dataset.actionTarget);
    }));
    setOwnKeys(true);
    window.scrollTo({ top: 0, behavior: 'smooth' });
  }

  function followAction(kind, target) {
    if (kind === 'marathon') ctx.navigate('marathons', { mode: target });
    else if (kind === 'track') ctx.navigate('practice', { mode: target });
    else if (kind === 'recipe') ctx.navigate('studio', { preset: target });
    else if (kind === 'exam') ctx.navigate(`exams/${target}`);
    else if (kind === 'library') ctx.navigate('library');
    else if (kind === 'lab') ctx.navigate(`labs/${target}`);
    else if (kind === 'course') ctx.navigate(target ? `calculus/${target}` : 'calculus');
    else if (kind === 'quiz') ctx.navigate('practice', { mode: 'quiz', ...(target && target !== 'mixed' ? { topic: target } : {}) });
    else ctx.navigate('marathons');
  }

  // =========================================================================
  // Keyboard hook (choices, Continue-by-Enter)
  // =========================================================================
  keyHandler = (e) => {
    if (destroyed || !state || state.finished || isModalOpen()) return;
    const t = e.target;
    const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable);
    const onButton = t && t.closest && t.closest('button, a, [role="button"]');
    const q = currentQuestion();
    const a = ensureAnswer(q.id);
    if ((e.key === 'h' || e.key === 'H') && !a.checked && (q.hints || []).length) {
      // Work even while the exam answer input or a button has focus.
      e.preventDefault();
      a.hintOpen = !a.hintOpen;
      renderQuestion();
      setTimeout(() => {
        const inp = root.querySelector('#exam-input');
        if (inp && !inp.disabled) { try { inp.focus({ preventScroll: true }); } catch { inp.focus(); } }
      }, 15);
      return;
    }
    if (typing) return;
    if (e.key === 'Enter') {
      if (a.checked) {
        if (onButton) return; // native click handles it
        e.preventDefault();
        goNextOrFinish();
      } else if (q.type === 'choice' && !onButton && a.raw.trim()) {
        e.preventDefault();
        checkCurrent();
      }
      return;
    }
    if (q.type === 'choice' && !a.checked && !onButton) {
      const key = e.key.toLowerCase();
      let idx = -1;
      const li = LETTERS.map((l) => l.toLowerCase()).indexOf(key);
      if (li >= 0 && li < (q.options || []).length) idx = li;
      if (['1', '2', '3', '4', '5', '6'].includes(key)) idx = Number(key) - 1;
      if (idx >= 0 && idx < (q.options || []).length) {
        e.preventDefault();
        a.raw = String(idx);
        renderQuestion();
        const prim = root.querySelector('#exam-primary');
        if (prim) { prim.disabled = false; prim.focus({ preventScroll: true }); }
      }
    }
  };
  window.addEventListener('keydown', keyHandler);

  // =========================================================================
  // Boot
  // =========================================================================
  if (ctx.params?.sub) bootExam(ctx.params.sub);
  else bootHub();

  return function cleanup() {
    destroyed = true;
    if (keyHandler) window.removeEventListener('keydown', keyHandler);
    teardownExam();
  };
}
