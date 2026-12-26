/**
 * Number Line — drag the endpoints of a number line (markers 0…4) onto the
 * amber target to practise reposition, scale, reflection and shear.
 */
import { MODES, NUMBERLINE_CHALLENGES } from './data.js';
import { createSession, feedbackCard } from './common.js';
import { NumberLineCanvas } from '../graph/numberline-canvas.js';
import { icon } from '../icons.js';
import { isModalOpen, esc } from '../ui.js';

function fmt(v) {
  const r = Math.round(v * 100) / 100;
  return String(Object.is(r, -0) ? 0 : r);
}

export function mountNumberLine(root, ctx) {
  root.dataset.ownKeys = 'true';
  const meta = MODES.numberline;
  const challenges = NUMBERLINE_CHALLENGES;
  const s = createSession(root, ctx, meta, challenges.length);
  let index = 0;
  let ch = challenges[0];
  let state = { solved: false, hintOpen: false };

  s.stage.innerHTML = `
    <section class="canvas-panel nl-panel" aria-label="Number line canvas">
      <div class="canvas-host"><canvas id="nl-canvas" aria-label="Your number line and the amber target"></canvas></div>
      <div class="canvas-overlay-top">
        <div class="legend-pills">
          <span class="legend-pill"><i class="sw active-line"></i>your line</span>
          <span class="legend-pill"><i class="sw target-dash"></i>target</span>
          <span class="legend-pill"><i class="sw handle-ring"></i>drag handles 0 &amp; 4</span>
        </div>
        <div class="canvas-tools">
          <button class="tool-btn" data-ng="zoom-in" title="Zoom in">${icon('plus', 17)}</button>
          <button class="tool-btn" data-ng="zoom-out" title="Zoom out">${icon('minus', 17)}</button>
          <button class="tool-btn" data-ng="reset" title="Reset view (R)">${icon('reset', 16)}</button>
        </div>
      </div>
      <div class="canvas-hint"><span class="hint-dot"></span><span>Drag the round handles at marker 0 and marker 4. Handles snap to the quarter grid and magnetise near the target.</span></div>
    </section>
  `;
  const canvas = new NumberLineCanvas(s.stage.querySelector('#nl-canvas'), {});
  s.stage.querySelectorAll('[data-ng]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const a = btn.dataset.ng;
      if (a === 'zoom-in') canvas.zoomBy(1.25);
      else if (a === 'zoom-out') canvas.zoomBy(0.8);
      else canvas.resetView();
    });
  });

  canvas.onChange = () => refreshLive();
  canvas.onCommit = () => refreshLive();

  function loadChallenge() {
    ch = challenges[index];
    state = { solved: false, hintOpen: false };
    canvas.locked = false;
    canvas.setRound(ch);
    renderPanel();
    refreshLive();
  }

  function renderPanel() {
    s.panel.innerHTML = `
      <div class="round-head">
        <div class="eyebrow">CHALLENGE ${index + 1} OF ${challenges.length} · ${esc(ch.kind.toUpperCase())}</div>
        <h2 class="round-title">${esc(ch.title)}</h2>
        <p class="round-sub">${esc(ch.prompt)}</p>
      </div>
      <div class="nl-readout-card">
        <div class="nl-endpoints">
          <div class="nl-endpoint"><span class="endpoint-tag i">T(0)</span><span class="mono" id="nl-a">(0, 0)</span></div>
          <span class="nl-link">${icon('arrowRight', 16)}</span>
          <div class="nl-endpoint"><span class="endpoint-tag j">T(4)</span><span class="mono" id="nl-b">(4, 0)</span></div>
        </div>
        <div class="nl-match-row">
          <span id="nl-match-copy">0 of 5 markers on target</span>
          <span class="nl-match-dots" id="nl-match-dots"></span>
        </div>
        <div class="nl-rule"><span class="mini-label">LIVE RULE</span><code id="nl-rule">T(n) = (0, 0) + n · (1, 0)</code></div>
      </div>
      <div id="nl-feedback"></div>
      <div id="nl-hint" class="forge-hint" hidden></div>
      <div class="forge-actions">
        <button class="btn btn-primary btn-lg" id="nl-next" disabled>Match the target to continue</button>
        <button class="btn btn-ghost btn-lg" id="nl-hint-btn">${icon('bulb', 16)} Hint</button>
        <button class="btn btn-ghost btn-icon" id="nl-reset" title="Reset the line" aria-label="Reset the number line">${icon('reset', 16)}</button>
      </div>
      <div class="round-foot-note">${icon('mouse', 15)}<span>Both handles have to land on their amber rings. Intermediate markers follow automatically.</span></div>
    `;
    s.panel.querySelector('#nl-next').addEventListener('click', nextChallenge);
    s.panel.querySelector('#nl-hint-btn').addEventListener('click', toggleHint);
    s.panel.querySelector('#nl-reset').addEventListener('click', resetLine);
  }

  function refreshLive() {
    if (s.finished) return;
    const a = canvas.start, b = canvas.end;
    const set = (id, text) => { const el = s.panel.querySelector(id); if (el) el.textContent = text; };
    set('#nl-a', `(${fmt(a.x)}, ${fmt(a.y)})`);
    set('#nl-b', `(${fmt(b.x)}, ${fmt(b.y)})`);
    const vx = (b.x - a.x) / 4, vy = (b.y - a.y) / 4;
    set('#nl-rule', `T(n) = (${fmt(a.x)}, ${fmt(a.y)}) + n · (${fmt(vx)}, ${fmt(vy)})`);
    const aligned = canvas.alignment();
    set('#nl-match-copy', `${aligned} of 5 markers on target`);
    const dots = s.panel.querySelector('#nl-match-dots');
    if (dots) {
      const cur = canvas.getMarkers(), tar = canvas.getTargetMarkers();
      dots.innerHTML = cur.map((p, i) => {
        const ok = Math.hypot(p.x - tar[i].x, p.y - tar[i].y) <= 0.22;
        return `<i class="${ok ? 'is-on' : ''}"></i>`;
      }).join('');
    }
    if (!state.solved && canvas.isSolved()) {
      state.solved = true;
      canvas.solved = true;
      canvas.locked = true;
      canvas.requestRender();
      s.record(true, meta.xp);
      renderFeedback();
      const btn = s.panel.querySelector('#nl-next');
      const last = index >= challenges.length - 1;
      btn.disabled = false;
      btn.classList.add('is-success');
      btn.innerHTML = `${last ? 'See my results' : 'Next challenge'} ${icon('arrowRight', 16)}<kbd>Enter</kbd>`;
      const fb = s.panel.querySelector('#nl-feedback');
      if (fb) fb.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
      setTimeout(() => btn.focus({ preventScroll: true }), 30);
    }
  }

  function renderFeedback() {
    const el = s.panel.querySelector('#nl-feedback');
    if (!el) return;
    if (!state.solved) { el.innerHTML = ''; return; }
    el.innerHTML = feedbackCard({
      correct: true,
      title: 'Perfect alignment!',
      body: esc(ch.explanation),
    });
  }

  function renderHint() {
    const el = s.panel.querySelector('#nl-hint');
    if (!el) return;
    el.hidden = !state.hintOpen;
    el.innerHTML = state.hintOpen ? `${icon('bulb', 16)}<span><strong>Hint:</strong> ${esc(ch.hint)}</span>` : '';
    s.panel.querySelector('#nl-hint-btn')?.classList.toggle('is-active', state.hintOpen);
  }
  function toggleHint() { if (state.solved) return; state.hintOpen = !state.hintOpen; renderHint(); }
  function resetLine() { if (state.solved) return; canvas.resetActive(); refreshLive(); }

  function nextChallenge() {
    if (s.finished || !state.solved) return;
    if (index >= challenges.length - 1) {
      s.finish({
        subline: 'You moved a whole number line with just two handles — shift, scale, reflection and shear are all the same idea.',
        actionLabel: 'Explore Transform Lab',
        action: () => ctx.navigate('transform'),
      });
      return;
    }
    s.advance();
    index += 1;
    loadChallenge();
  }

  function onKey(e) {
    if (s.finished || isModalOpen()) return;
    const t = e.target;
    const onButton = t && t.tagName === 'BUTTON';
    if (e.key === 'Enter') {
      if (onButton && !t.closest('#nl-next')) return;
      e.preventDefault();
      if (state.solved) nextChallenge();
      return;
    }
    if (e.key === 'h' || e.key === 'H') toggleHint();
    if (e.key === 'r' || e.key === 'R') canvas.resetView();
  }
  window.addEventListener('keydown', onKey);

  loadChallenge();

  return () => {
    window.removeEventListener('keydown', onKey);
    canvas.destroy();
  };
}
