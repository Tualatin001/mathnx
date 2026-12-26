/**
 * Transform Lab — play with 2×2 matrices, morph from the identity and see
 * the grid, unit square and basis vectors move.
 */
import { MatrixCanvas } from '../graph/matrix-canvas.js';
import { icon } from '../icons.js';
import { toast } from '../ui.js';

const PRESET_MATRICES = [
  { id: 'rotate', name: 'Rotate 90°', m: [[0, -1], [1, 0]], note: '(x, y) ↦ (−y, x)' },
  { id: 'shearx', name: 'Shear x', m: [[1, 1], [0, 1]], note: '(x, y) ↦ (x + y, y)' },
  { id: 'sheary', name: 'Shear y', m: [[1, 0], [1, 1]], note: '(x, y) ↦ (x, x + y)' },
  { id: 'stretch', name: 'Stretch x', m: [[2, 0], [0, 1]], note: '(x, y) ↦ (2x, y)' },
  { id: 'reflect', name: 'Reflect y = x', m: [[0, 1], [1, 0]], note: '(x, y) ↦ (y, x)' },
  { id: 'project', name: 'Projection', m: [[1, 0], [0, 0]], note: '(x, y) ↦ (x, 0)' },
];

const DEFAULT_M = [[1.5, 0.5], [0.25, 1.25]];

function fmt(v, d = 2) {
  if (!Number.isFinite(v)) return '—';
  const r = Math.round(v * 10 ** d) / 10 ** d;
  return String(Object.is(r, -0) ? 0 : r);
}

function linearExpr(a, b) {
  const xPart = a === 0 ? '' : `${a === 1 ? '' : a === -1 ? '−' : fmt(a)}x`;
  let yPart = '';
  if (b !== 0) {
    const abs = Math.abs(b);
    const coeff = abs === 1 ? '' : fmt(abs);
    if (!xPart) yPart = `${b < 0 ? '−' : ''}${coeff}y`;
    else yPart = ` ${b < 0 ? '−' : '+'} ${coeff}y`;
  }
  if (!xPart && !yPart) return '0';
  return `${xPart}${yPart}`;
}

export function mountTransform(root, ctx) {
  let destroyed = false;
  let matrix = DEFAULT_M.map((r) => [...r]);
  let morphT = 0;
  let playing = true;
  let ghostOnce = true;
  let dir = 1;
  let raf = null;
  let lastTs = 0;

  root.innerHTML = `
    <div class="view transform-view">
      <aside class="transform-panel" aria-label="Matrix controls">
        <header class="transform-head">
          <div class="eyebrow">TRANSFORM LAB</div>
          <h1>Matrices, <em>made visible.</em></h1>
          <p>Every 2×2 matrix is a recipe for moving the plane. Change the numbers and watch the grid, unit square and basis vectors follow.</p>
        </header>

        <section class="matrix-card">
          <div class="matrix-card-head">
            <span class="mini-label">Matrix A</span>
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
            <span class="basis-chip i"><i></i>î′ = (<b id="b-i-x">1.5</b>, <b id="b-i-y">0.25</b>)</span>
            <span class="basis-chip j"><i></i>ĵ′ = (<b id="b-j-x">0.5</b>, <b id="b-j-y">1.25</b>)</span>
          </div>
        </section>

        <section class="transform-block">
          <div class="block-head"><span class="mini-label">Morph from identity</span><span class="mini-value" id="morph-val">0%</span></div>
          <input type="range" id="morph-range" class="morph-range" min="0" max="1" step="0.005" value="0" aria-label="Morph between identity and matrix A">
          <div class="morph-foot"><span>I</span><span>A</span></div>
        </section>

        <section class="transform-block">
          <div class="block-head"><span class="mini-label">Quick maps</span><span class="mini-hint">click to load</span></div>
          <div class="matrix-presets" id="matrix-presets">
            ${PRESET_MATRICES.map((p) => `<button class="matrix-preset" data-preset="${p.id}" title="${p.note}"><span>${p.name}</span></button>`).join('')}
          </div>
        </section>

        <section class="stats-grid" aria-label="Matrix properties">
          <div class="stat-box"><span class="stat-label">determinant</span><strong id="stat-det">1</strong><small id="stat-det-note">area scale</small></div>
          <div class="stat-box"><span class="stat-label">trace</span><strong id="stat-trace">2</strong><small>sum of diagonal</small></div>
          <div class="stat-box"><span class="stat-label">orientation</span><strong id="stat-orient">preserved</strong><small id="stat-orient-note">unit square</small></div>
          <div class="stat-box"><span class="stat-label">eigenvalues</span><strong id="stat-eig" class="stat-eig">1, 1</strong><small>real or complex</small></div>
        </section>

        <div class="formula-strip" id="formula-strip"></div>

        <button class="btn btn-primary btn-block" id="practice-btn">${icon('target', 17)} Practice in Matrix Forge ${icon('arrowRight', 16)}</button>
      </aside>

      <section class="canvas-panel matrix-panel" aria-label="Matrix transformation canvas">
        <div class="canvas-host"><canvas id="matrix-canvas" aria-label="Linear transformation of the plane"></canvas></div>
        <div class="canvas-overlay-top">
          <div class="legend-pills">
            <span class="legend-pill"><i class="sw square"></i>unit square</span>
            <span class="legend-pill"><i class="sw ghost"></i>original square</span>
            <span class="legend-pill"><i class="sw i"></i>î′ image</span>
            <span class="legend-pill"><i class="sw j"></i>ĵ′ image</span>
          </div>
          <div class="canvas-tools">
            <button class="tool-btn" id="matrix-zoom-in" title="Zoom in">${icon('plus', 17)}</button>
            <button class="tool-btn" id="matrix-zoom-out" title="Zoom out">${icon('minus', 17)}</button>
            <button class="tool-btn" id="matrix-reset-view" title="Reset view (R)">${icon('reset', 16)}</button>
          </div>
        </div>
        <div class="canvas-dock">
          <div class="cursor-readout transform-eq">T(x, y) = (1 − t)·I + t·A</div>
          <div class="transport" id="morph-transport">
            <button class="transport-btn" id="morph-play" title="Play / pause morph (Space)">${icon('pause', 16)}</button>
            <span class="transport-label" id="morph-play-label">Morphing</span>
          </div>
          <div class="scale-readout">drag to pan · scroll to zoom</div>
        </div>
      </section>
    </div>
  `;

  const canvasEl = root.querySelector('#matrix-canvas');
  const stage = new MatrixCanvas(canvasEl, {
    matrix,
    morphT: 0,
    showActiveLabels: true,
    showTarget: false,
  });

  const inputs = [...root.querySelectorAll('.matrix-fields input')];
  const map = { a: inputs[0], b: inputs[1], c: inputs[2], d: inputs[3] };
  const morphRange = root.querySelector('#morph-range');
  const morphVal = root.querySelector('#morph-val');
  const playBtn = root.querySelector('#morph-play');
  const playLabel = root.querySelector('#morph-play-label');
  const transport = root.querySelector('#morph-transport');

  function stopAnim() {
    playing = false;
    if (raf) cancelAnimationFrame(raf);
    raf = null;
    syncPlayUI();
  }

  function syncPlayUI() {
    playBtn.innerHTML = icon(playing ? 'pause' : 'play', 16);
    playLabel.textContent = playing ? 'Morphing' : 'Play morph';
    transport.classList.toggle('is-playing', playing);
  }

  function startAnim(once = false) {
    if (once) { ghostOnce = true; dir = 1; if (morphT >= 1) morphT = 0; }
    else {
      ghostOnce = false;
      if (morphT >= 1) dir = -1; else if (morphT <= 0) dir = 1;
      else if (!dir) dir = 1;
    }
    playing = true;
    lastTs = 0;
    syncPlayUI();
    const step = (ts) => {
      if (!playing || destroyed) return;
      if (!lastTs) lastTs = ts;
      const dt = Math.min(0.05, (ts - lastTs) / 1000);
      lastTs = ts;
      morphT += dir * dt * (ghostOnce ? 0.72 : 0.55);
      if (morphT >= 1) {
        morphT = 1;
        if (ghostOnce) { playing = false; raf = null; syncPlayUI(); applyMorph(); return; }
        dir = -1;
      } else if (morphT <= 0) {
        morphT = 0;
        dir = 1;
      }
      applyMorph();
      raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
  }

  function applyMorph() {
    stage.setMorph(morphT);
    morphRange.value = String(morphT);
    morphVal.textContent = `${Math.round(morphT * 100)}%`;
    morphRange.style.setProperty('--pct', `${morphT * 100}%`);
  }

  function syncInputs() {
    inputs.forEach((inp, i) => {
      const v = matrix[Math.floor(i / 2)][i % 2];
      if (document.activeElement !== inp) inp.value = fmt(v, 2);
    });
  }

  function updateReadouts() {
    const [[a, b], [c, d]] = matrix;
    const det = a * d - b * c;
    const tr = a + d;
    root.querySelector('#b-i-x').textContent = fmt(a);
    root.querySelector('#b-i-y').textContent = fmt(c);
    root.querySelector('#b-j-x').textContent = fmt(b);
    root.querySelector('#b-j-y').textContent = fmt(d);
    root.querySelector('#stat-det').textContent = fmt(det);
    root.querySelector('#stat-trace').textContent = fmt(tr);
    const orient = det > 1e-9 ? 'preserved' : det < -1e-9 ? 'flipped' : 'collapsed';
    const orientEl = root.querySelector('#stat-orient');
    orientEl.textContent = orient;
    orientEl.dataset.state = orient;
    root.querySelector('#stat-det-note').textContent = `area scale ×${fmt(Math.abs(det))}`;
    root.querySelector('#stat-orient-note').textContent = det < -1e-9 ? 'mirror image' : det > 1e-9 ? 'same handedness' : 'squashed flat';
    const disc = tr * tr - 4 * det;
    let eig = '';
    if (disc >= -1e-9) {
      const sq = Math.sqrt(Math.max(0, disc));
      const l1 = (tr + sq) / 2, l2 = (tr - sq) / 2;
      eig = Math.abs(l1 - l2) < 1e-7 ? `${fmt(l1)} (double)` : `${fmt(l1)}, ${fmt(l2)}`;
    } else {
      const re = fmt(tr / 2), im = fmt(Math.sqrt(-disc) / 2);
      eig = `${re} ± ${im}i`;
    }
    root.querySelector('#stat-eig').textContent = eig;
    root.querySelector('#formula-strip').innerHTML = `<span>T(x, y) =</span> (${linearExpr(a, b)}, ${linearExpr(c, d)})`;
    // active preset highlight
    root.querySelectorAll('.matrix-preset').forEach((btn) => {
      const p = PRESET_MATRICES.find((x) => x.id === btn.dataset.preset);
      const same = p && p.m.every((row, r) => row.every((v, cc) => Math.abs(v - matrix[r][cc]) < 1e-9));
      btn.classList.toggle('is-active', Boolean(same));
    });
  }

  function setMatrix(m, { animate = false, fromInput = false } = {}) {
    matrix = m.map((r) => r.map((v) => (Number.isFinite(v) ? Math.max(-20, Math.min(20, v)) : 0)));
    stage.setMatrix(matrix);
    syncInputs();
    updateReadouts();
    if (animate) {
      stopAnim();
      morphT = 1;
      applyMorph();
    } else if (fromInput) {
      if (playing) stopAnim();
      morphT = 1;
      applyMorph();
    }
  }

  inputs.forEach((inp) => {
    inp.addEventListener('input', () => {
      const vals = {};
      let ok = true;
      inputs.forEach((el) => {
        const key = el.dataset.m;
        if (el === inp) {
          const v = parseFloat(el.value);
          if (!Number.isFinite(v)) { ok = false; return; }
          vals[key] = v;
        } else {
          vals[key] = matrix[el === map.a || el === map.b ? 0 : 1][el === map.a || el === map.c ? 0 : 1];
        }
      });
      if (!ok) return;
      setMatrix([[vals.a, vals.b], [vals.c, vals.d]], { fromInput: true });
    });
    inp.addEventListener('blur', () => {
      const idx = inputs.indexOf(inp);
      inp.value = fmt(matrix[Math.floor(idx / 2)][idx % 2], 2);
      queueMicrotask(syncInputs);
    });
    inp.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') inp.blur();
      e.stopPropagation();
    });
  });

  root.querySelectorAll('.matrix-preset').forEach((btn) => {
    btn.addEventListener('click', () => {
      const p = PRESET_MATRICES.find((x) => x.id === btn.dataset.preset);
      if (!p) return;
      setMatrix(p.m, { fromInput: true });
      stopAnim();
      morphT = 0;
      applyMorph();
      startAnim(true);
      toast(`${p.name}: ${p.note}`, 'info');
    });
  });

  morphRange.addEventListener('input', () => {
    stopAnim();
    ghostOnce = false;
    morphT = parseFloat(morphRange.value);
    applyMorph();
  });

  playBtn.addEventListener('click', () => {
    if (playing) { stopAnim(); return; }
    startAnim(false);
  });

  root.querySelector('#matrix-zoom-in').addEventListener('click', () => stage.zoomBy(1.25));
  root.querySelector('#matrix-zoom-out').addEventListener('click', () => stage.zoomBy(0.8));
  root.querySelector('#matrix-reset-view').addEventListener('click', () => stage.resetView());
  root.querySelector('#practice-btn').addEventListener('click', () => ctx.navigate('practice', { mode: 'matrix' }));

  function onKey(e) {
    if (destroyed) return;
    const t = e.target;
    const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT');
    if (typing) return;
    if (t && t.closest && t.closest('button, a, [role="button"]') && (e.code === 'Space' || e.key === 'Enter')) return;
    if (e.code === 'Space') {
      e.preventDefault();
      if (playing) stopAnim(); else startAnim(false);
    } else if (e.key === 'r' || e.key === 'R') {
      stage.resetView();
    }
  }
  window.addEventListener('keydown', onKey);

  // initialise UI and play the opening morph once
  syncInputs();
  updateReadouts();
  stage.setMorph(0);
  morphRange.style.setProperty('--pct', '0%');
  syncPlayUI();
  requestAnimationFrame(() => startAnim(true));

  return function cleanup() {
    destroyed = true;
    playing = false;
    if (raf) cancelAnimationFrame(raf);
    window.removeEventListener('keydown', onKey);
    stage.destroy();
  };
}
