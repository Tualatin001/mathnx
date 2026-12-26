/**
 * Shared session chrome: header, progress segments, answer recording, summary.
 */
import { icon } from '../icons.js';
import { recordAnswer, recordSession, recordBest, getState } from '../store.js';
import { esc } from '../ui.js';

export function createSession(root, ctx, meta, total) {
  const state = {
    index: 0,
    correct: 0,
    wrong: 0,
    xpEarned: 0,
    streak: 0,
    bestStreak: 0,
    results: [],
    startTime: Date.now(),
    finished: false,
  };
  const mode = meta.mode;
  const accent = meta.color || 'var(--accent)';

  root.innerHTML = `
    <div class="view session-view" style="--mode-accent:${accent}">
      <header class="session-top">
        <button class="session-back" id="session-back" title="Back to Practice">${icon('arrowLeft', 17)}<span>Practice</span></button>
        <div class="session-id">
          <span class="session-ico">${icon(meta.icon, 19)}</span>
          <div>
            <div class="eyebrow">${esc(meta.eyebrow || 'PRACTICE')}</div>
            <h1>${esc(meta.title)}</h1>
          </div>
        </div>
        <div class="session-progress-wrap">
          <div class="seg-bar" id="seg-bar" aria-hidden="true"></div>
          <span class="progress-label" id="progress-label">1 of ${total}</span>
        </div>
        <div class="session-stats">
          <span class="session-stat streak" id="s-streak-wrap" title="Current streak">${icon('flame', 15)}<b id="s-streak">0</b></span>
          <span class="session-stat xp" title="XP earned this round">${icon('bolt', 14)}<b id="s-xp">0 XP</b></span>
        </div>
      </header>
      <div class="session-main" id="session-main">
        <section class="session-panel" id="session-panel" aria-live="polite"></section>
        <section class="session-stage" id="session-stage"></section>
      </div>
    </div>
  `;

  const mainEl = root.querySelector('#session-main');
  const segBar = root.querySelector('#seg-bar');
  const progressLabel = root.querySelector('#progress-label');
  const streakEl = root.querySelector('#s-streak');
  const streakWrap = root.querySelector('#s-streak-wrap');
  const xpEl = root.querySelector('#s-xp');

  root.querySelector('#session-back').addEventListener('click', () => ctx.navigate('practice'));

  function renderSegments() {
    segBar.innerHTML = '';
    for (let i = 0; i < total; i++) {
      const seg = document.createElement('span');
      seg.className = 'seg';
      if (i < state.results.length) seg.classList.add(state.results[i] ? 'is-correct' : 'is-wrong');
      else if (i === state.index && !state.finished) seg.classList.add('is-current');
      segBar.appendChild(seg);
    }
    progressLabel.textContent = state.finished
      ? `${state.correct} of ${total} correct`
      : `Question ${Math.min(state.index + 1, total)} of ${total}`;
  }

  function renderStats() {
    streakEl.textContent = String(state.streak);
    streakWrap.classList.toggle('is-lit', state.streak >= 2);
    xpEl.textContent = `+${state.xpEarned} XP`;
  }

  function record(correct, xp = 0) {
    if (state.finished) return;
    state.results[state.index] = Boolean(correct);
    if (correct) {
      state.correct += 1;
      state.streak += 1;
      state.bestStreak = Math.max(state.bestStreak, state.streak);
      state.xpEarned += xp;
      recordBest(mode, state.streak);
    } else {
      state.wrong += 1;
      state.streak = 0;
    }
    recordAnswer({ mode, correct, xp: correct ? xp : 0 });
    renderSegments();
    renderStats();
  }

  function advance() {
    state.index += 1;
    renderSegments();
    renderStats();
  }

  function updateTotal(newTotal) {
    total = newTotal;
    renderSegments();
  }

  function finish(summary = {}) {
    if (state.finished) return;
    state.finished = true;
    renderSegments();
    recordSession();
    const elapsed = Math.max(1, Math.round((Date.now() - state.startTime) / 1000));
    const mins = Math.floor(elapsed / 60);
    const secs = elapsed % 60;
    const timeStr = mins > 0 ? `${mins}m ${secs}s` : `${secs}s`;
    const answered = state.correct + state.wrong || total;
    const accuracy = answered ? Math.round((state.correct / answered) * 100) : 0;
    const headline = summary.headline || pickHeadline(accuracy, state);
    const sub = summary.subline || 'Every round makes the pattern a little clearer.';
    const raw = getState();
    mainEl.innerHTML = `
      <div class="session-summary">
        <div class="summary-ornament" aria-hidden="true">
          <span class="orb o1"></span><span class="orb o2"></span><span class="orb o3"></span>
          <span class="summary-medal">${icon(state.correct >= total * 0.7 ? 'trophy' : 'spark', 30)}</span>
        </div>
        <div class="eyebrow">ROUND COMPLETE</div>
        <h2>${esc(headline)}</h2>
        <p class="summary-sub">${esc(sub)}</p>
        <div class="summary-stats">
          <div><strong>${state.correct}<small>/${total}</small></strong><span>correct</span></div>
          <div><strong>${accuracy}<small>%</small></strong><span>accuracy</span></div>
          <div><strong>+${state.xpEarned}<small> XP</small></strong><span>earned</span></div>
          <div><strong>${timeStr}</strong><span>time</span></div>
        </div>
        <div class="summary-foot">
          <span class="summary-streak">${icon('flame', 16)} Best run: ${state.bestStreak} · Day streak: ${raw.dayStreak || 0} · Total: ${raw.xp} XP</span>
        </div>
        <div class="summary-actions">
          <button class="btn btn-ghost" id="summary-back">${icon('arrowLeft', 16)} Back to Practice</button>
          ${summary.actionLabel ? `<button class="btn btn-dark" id="summary-action">${esc(summary.actionLabel)} ${icon('arrowUpRight', 15)}</button>` : ''}
          <button class="btn btn-primary" id="summary-again">${icon('reset', 15)} Practice again</button>
        </div>
      </div>
    `;
    window.scrollTo({ top: 0, behavior: 'smooth' });
    mainEl.querySelector('#summary-back').addEventListener('click', () => ctx.navigate('practice'));
    mainEl.querySelector('#summary-again').addEventListener('click', () => ctx.navigate('practice', { mode }));
    if (summary.actionLabel && summary.action) {
      mainEl.querySelector('#summary-action').addEventListener('click', summary.action);
    }
  }

  renderSegments();
  renderStats();

  return {
    root, mainEl, panel: root.querySelector('#session-panel'), stage: root.querySelector('#session-stage'),
    state, mode, total, record, advance, finish, renderSegments, updateTotal,
    setTotal(n) { total = n; renderSegments(); },
    get index() { return state.index; },
    get finished() { return state.finished; },
  };
}

function pickHeadline(accuracy, state) {
  if (accuracy === 100) return 'Flawless round.';
  if (accuracy >= 80) return 'Beautifully done.';
  if (accuracy >= 55) return 'Strong progress.';
  return 'Good effort — keep building.';
}

export function feedbackCard({ correct, title, body, extra = '' }) {
  return `
    <div class="feedback-card ${correct ? 'is-correct' : 'is-wrong'}">
      <div class="feedback-head">
        <span class="feedback-ico">${icon(correct ? 'circleCheck' : 'circleX', 18)}</span>
        <strong>${esc(title)}</strong>
      </div>
      <p>${body}</p>
      ${extra}
    </div>
  `;
}

export function keyHint(keys, label) {
  return `<span class="inline-keyhint">${keys.map((k) => `<kbd>${esc(k)}</kbd>`).join('')} ${esc(label)}</span>`;
}
