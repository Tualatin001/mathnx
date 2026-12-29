/**
 * Matrix Forge — read a target linear transformation from the canvas and
 * write the 2×2 matrix that produces it.
 */
import { MODES, MATRIX_CHALLENGES } from './data.js';
import { createSession, feedbackCard } from './common.js';
import { MatrixCanvas } from '../graph/matrix-canvas.js';
import { icon } from '../icons.js';
import { isModalOpen, esc } from '../ui.js';

const TOL = 0.011;
const IDENTITY = [[1, 0], [0, 1]];

function fmt(v, d = 2) {
  if (!Number.isFinite(v)) return '—';
  const r = Math.round(v * 10 ** d) / 10 ** d;
  return String(Object.is(r, -0) ? 0 : r);
}
function close(m, t) {
  for (let r = 0; r < 2; r++) for (let c = 0; c < 2; c++) if (Math.abs(m[r][c] - t[r][c]) > TOL) return false;
  return true;
}

export function mountMatrix(root, ctx) {
  root.dataset.ownKeys = 'true';
  const meta = MODES.matrix;
  const challenges = MATRIX_CHALLENGES;
  const s = createSession(root, ctx, meta, challenges.length);
  let index = 0;
  let ch = challenges[0];
  let matrix = IDENTITY.map((r) => [...r]);
  let state = null;

  s.stage.innerHTML = `
    <section class="canvas-panel matrix-panel challenge-matrix-panel" aria-label="Matrix transformation canvas">
      <div class="canvas-host"><canvas id="train-matrix-canvas" aria-label="Target transformation and your matrix"></canvas></div>
      <div class="canvas-overlay-top">
        <div class="legend-pills">
          <span class="legend-pill"><i class="sw square"></i>your map</span>
          <span class="legend-pill"><i class="sw target-dash"></i>target ghost</span>
          <span class="legend-pill"><i class="sw i"></i>î′ image</span>
          <span class="legend-pill"><i class="sw j"></i>ĵ′ image</span>
        </div>
        <div class="canvas-tools">
          <button class="tool-btn" data-mg="zoom-in" title="Zoom in">${icon('plus', 17)}</button>
          <button class="tool-btn" data-mg="zoom-out" title="Zoom out">${icon('minus', 17)}</button>
          <button class="tool-btn" data-mg="reset" title="Reset view (R)">${icon('reset', 16)}</button>
        </div>
      </div>
      <div class="canvas-hint"><span class="hint-dot"></span><span>Amber dashed shape = target. Colored arrows = your matrix. Drag the plane to pan, scroll to zoom.</span></div>
    </section>
  `;
  const stage = new MatrixCanvas(s.stage.querySelector('#train-matrix-canvas'), {
    matrix, target: ch.target, showActiveLabels: false, showTargetLabels: true, showTarget: true, morphT: 1,
  });
  s.stage.querySelectorAll('[data-mg]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const a = btn.dataset.mg;
      if (a === 'zoom-in') stage.zoomBy(1.25);
      else if (a === 'zoom-out') stage.zoomBy(0.8);
      else stage.resetView();
    });
  });

  function loadChallenge() {
    ch = challenges[index];
    matrix = IDENTITY.map((r) => [...r]);
    state = { firstChecked: false, solved: false, hintOpen: false, feedback: null };
    stage.setSolved(false);
    stage.setTarget(ch.target);
    stage.setMorph(1);
    stage.setMatrix(matrix);
    stage.resetView();
    renderPanel();
    syncInputs();
    updateReadouts();
  }

  function renderPanel() {
    s.panel.innerHTML = `
      <div class="round-head">
        <div class="eyebrow">MATRIX PUZZLE ${index + 1} OF ${challenges.length}</div>
        <h2 class="round-title">${esc(ch.title)}</h2>
        <p class="round-sub">${esc(ch.prompt)} Match the amber ghost on the graph.</p>
      </div>
      <div class="matrix-card challenge-card">
        <div class="matrix-card-head">
          <span class="mini-label">YOUR MATRIX</span>
          <span class="mini-hint">columns = images of î and ĵ</span>
        </div>
        <div class="matrix-input-wrap">
          <span class="matrix-bracket left"></span>
          <div class="matrix-fields">
            <input type="number" step="0.25" inputmode="decimal" data-m="a" aria-label="a — x component of î image">
            <input type="number" step="0.25" inputmode="decimal" data-m="b" aria-label="b — x component of ĵ image">
            <input type="number" step="0.25" inputmode="decimal" data-m="c" aria-label="c — y component of î image">
            <input type="number" step="0.25" inputmode="decimal" data-m="d" aria-label="d — y component of ĵ image">
          </div>
          <span class="matrix-bracket right"></span>
        </div>
        <div class="basis-readout">
          <span class="basis-chip i"><i></i>î′ = (<b id="tm-i-x">1</b>, <b id="tm-i-y">0</b>)</span>
          <span class="basis-chip j"><i></i>ĵ′ = (<b id="tm-j-x">0</b>, <b id="tm-j-y">1</b>)</span>
        </div>
      </div>
      <div class="matrix-live-readout">
        <span class="readout-pill">det <b id="tm-det">1</b></span>
        <span class="readout-pill">area ×<b id="tm-area">1</b></span>
        <span class="readout-pill" id="tm-orient">preserved</span>
      </div>
      <div id="matrix-feedback"></div>
      <div id="matrix-hint" class="forge-hint" hidden></div>
      <div class="forge-actions">
        <button class="btn btn-primary btn-lg" id="matrix-check">Check matrix <kbd>Enter</kbd></button>
        <button class="btn btn-ghost btn-lg" id="matrix-hint-btn">${icon('bulb', 16)} Hint</button>
        <button class="btn btn-ghost btn-icon" id="matrix-reset" title="Reset to identity" aria-label="Reset matrix to identity">${icon('reset', 16)}</button>
      </div>
      <div class="round-foot-note">${icon('bulb', 15)}<span>Read the amber arrows: first column = where î lands, second column = where ĵ lands.</span></div>
    `;

    const inputs = [...s.panel.querySelectorAll('.matrix-fields input')];
    inputs.forEach((inp) => {
      inp.addEventListener('input', () => {
        if (state.solved) return;
        const vals = {};
        let ok = true;
        inputs.forEach((el) => {
          const k = el.dataset.m;
          if (el === inp) {
            const v = parseFloat(el.value);
            if (!Number.isFinite(v)) { ok = false; return; }
            vals[k] = v;
          }
        });
        if (!ok) return;
        // fill unchanged fields from current matrix
        const cur = { a: matrix[0][0], b: matrix[0][1], c: matrix[1][0], d: matrix[1][1] };
        const next = { ...cur, ...vals };
        matrix = [[next.a, next.b], [next.c, next.d]];
        stage.setMatrix(matrix);
        updateReadouts();
      });
      inp.addEventListener('blur', () => {
        const pos = { a: [0, 0], b: [0, 1], c: [1, 0], d: [1, 1] }[inp.dataset.m];
        const current = matrix[pos[0]][pos[1]];
        const v = parseFloat(inp.value);
        if (!Number.isFinite(v)) { inp.value = fmt(current); return; }
        const clamped = Math.max(-20, Math.min(20, v));
        if (!state.solved && clamped !== current) setEntry(inp.dataset.m, clamped);
        inp.value = fmt(state.solved ? current : clamped);
        queueMicrotask(syncInputs);
      });
    });

    s.panel.querySelector('#matrix-check').addEventListener('click', handleCheckOrNext);
    s.panel.querySelector('#matrix-hint-btn').addEventListener('click', toggleHint);
    s.panel.querySelector('#matrix-reset').addEventListener('click', resetMatrix);
    renderFeedback();
    renderHint();
    updateCheckLabel();
  }

  function setEntry(key, value) {
    const map = { a: [0, 0], b: [0, 1], c: [1, 0], d: [1, 1] };
    const [r, c] = map[key];
    matrix[r][c] = value;
    stage.setMatrix(matrix);
    updateReadouts();
  }

  function syncInputs() {
    const vals = { a: matrix[0][0], b: matrix[0][1], c: matrix[1][0], d: matrix[1][1] };
    s.panel.querySelectorAll('.matrix-fields input').forEach((inp) => {
      if (document.activeElement !== inp) inp.value = fmt(vals[inp.dataset.m]);
    });
  }

  function updateReadouts() {
    const [[a, b], [c, d]] = matrix;
    const det = a * d - b * c;
    const set = (id, text) => { const el = s.panel.querySelector(id); if (el) el.textContent = text; };
    set('#tm-i-x', fmt(a)); set('#tm-i-y', fmt(c)); set('#tm-j-x', fmt(b)); set('#tm-j-y', fmt(d));
    set('#tm-det', fmt(det)); set('#tm-area', fmt(Math.abs(det)));
    const orient = s.panel.querySelector('#tm-orient');
    if (orient) {
      const tag = det > 1e-9 ? 'preserved' : det < -1e-9 ? 'flipped' : 'collapsed';
      orient.textContent = `orientation ${tag}`;
      orient.dataset.state = tag;
    }
  }

  function renderHint() {
    const el = s.panel.querySelector('#matrix-hint');
    if (!el) return;
    el.hidden = !state.hintOpen;
    el.innerHTML = state.hintOpen ? `${icon('bulb', 16)}<span><strong>Hint:</strong> ${esc(ch.hint)}</span>` : '';
    s.panel.querySelector('#matrix-hint-btn')?.classList.toggle('is-active', state.hintOpen);
  }
  function toggleHint() { state.hintOpen = !state.hintOpen; renderHint(); }

  function renderFeedback() {
    const el = s.panel.querySelector('#matrix-feedback');
    if (!el) return;
    if (!state.feedback) { el.innerHTML = ''; return; }
    if (state.feedback === 'success') {
      el.innerHTML = feedbackCard({
        correct: true,
        title: 'Matrix unlocked!',
        body: `${esc(ch.explanation)} <span class="feedback-verdict">${esc(ch.verdict)}</span>`,
      });
    } else {
      el.innerHTML = feedbackCard({
        correct: false,
        title: 'Not quite — compare the arrows',
        body: 'Each column of the matrix is where a basis vector lands. Look at the amber arrowheads: the dashed amber arrow is î′ and the dotted amber arrow is ĵ′. Adjust the four numbers and check again.',
      });
    }
  }

  function updateCheckLabel() {
    const btn = s.panel.querySelector('#matrix-check');
    if (!btn) return;
    const last = index >= challenges.length - 1;
    if (state.solved) btn.innerHTML = `${last ? 'See my results' : 'Next matrix'} ${icon('arrowRight', 16)}<kbd>Enter</kbd>`;
    else btn.innerHTML = `${state.firstChecked ? 'Check again' : 'Check matrix'} <kbd>Enter</kbd>`;
    btn.classList.toggle('is-success', state.solved);
  }

  function handleCheckOrNext() {
    if (s.finished) return;
    if (state.solved) { nextChallenge(); return; }
    const pass = close(matrix, ch.target);
    if (!state.firstChecked) {
      state.firstChecked = true;
      s.record(pass, pass ? meta.xp : 0);
    }
    if (pass) {
      state.solved = true;
      state.feedback = 'success';
      stage.setMatrix(ch.target);
      stage.setSolved(true);
      matrix = ch.target.map((r) => [...r]);
      syncInputs();
      updateReadouts();
      updateCheckLabel();
      renderFeedback();
      s.panel.querySelector('#matrix-check')?.focus({ preventScroll: true });
    } else {
      state.feedback = 'fail';
      renderFeedback();
      updateCheckLabel();
    }
  }

  function resetMatrix() {
    if (state.solved) return;
    matrix = IDENTITY.map((r) => [...r]);
    stage.setMatrix(matrix);
    syncInputs();
    updateReadouts();
    if (state.feedback === 'fail') { state.feedback = null; renderFeedback(); }
  }

  function nextChallenge() {
    if (s.finished) return;
    if (index >= challenges.length - 1) {
      s.finish({
        subline: 'You translated pictures of linear maps into matrices — the core skill of linear algebra.',
        actionLabel: 'Open Transform Lab',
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
    const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA');
    if (e.key === 'Enter') {
      const onButton = t && t.tagName === 'BUTTON';
      if (onButton && !t.closest('#matrix-check')) return;
      e.preventDefault();
      handleCheckOrNext();
      return;
    }
    if (e.key === 'h' || e.key === 'H') { e.preventDefault(); toggleHint(); return; }
    if (typing) return;
    if (e.key === 'r' || e.key === 'R') stage.resetView();
  }
  window.addEventListener('keydown', onKey);

  loadChallenge();

  return () => {
    window.removeEventListener('keydown', onKey);
    stage.destroy();
  };
}
