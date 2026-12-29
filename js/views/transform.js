/**
 * Transform Lab — play with 2×2 matrices (morph from identity) and 3×3 3D
 * maps/examples with an orbitable cube and basis vectors.
 */
import { MatrixCanvas } from '../graph/matrix-canvas.js';
import { Matrix3Canvas } from '../graph/matrix3-canvas.js';
import { icon } from '../icons.js';
import { esc, toast } from '../ui.js';

const PRESET_MATRICES = [
  { id: 'rotate', name: 'Rotate 90°', m: [[0, -1], [1, 0]], note: '(x, y) ↦ (−y, x)' },
  { id: 'shearx', name: 'Shear x', m: [[1, 1], [0, 1]], note: '(x, y) ↦ (x + y, y)' },
  { id: 'sheary', name: 'Shear y', m: [[1, 0], [1, 1]], note: '(x, y) ↦ (x, x + y)' },
  { id: 'stretch', name: 'Stretch x', m: [[2, 0], [0, 1]], note: '(x, y) ↦ (2x, y)' },
  { id: 'reflect', name: 'Reflect y = x', m: [[0, 1], [1, 0]], note: '(x, y) ↦ (y, x)' },
  { id: 'project', name: 'Projection', m: [[1, 0], [0, 0]], note: '(x, y) ↦ (x, 0)' },
];

const DEFAULT_M = [[1.5, 0.5], [0.25, 1.25]];

const PRESET_MATRICES_3D = [
  { id: 'rotate-z', name: 'Rotate 90° z', m: [[0, -1, 0], [1, 0, 0], [0, 0, 1]], note: '(x, y, z) ↦ (−y, x, z)' },
  { id: 'rotate-x', name: 'Rotate 90° x', m: [[1, 0, 0], [0, 0, -1], [0, 1, 0]], note: '(x, y, z) ↦ (x, −z, y)' },
  { id: 'rotate-y', name: 'Rotate 90° y', m: [[0, 0, 1], [0, 1, 0], [-1, 0, 0]], note: '(x, y, z) ↦ (z, y, −x)' },
  { id: 'rotate-45z', name: 'Rotate 45° z', m: [[Math.SQRT1_2, -Math.SQRT1_2, 0], [Math.SQRT1_2, Math.SQRT1_2, 0], [0, 0, 1]], note: 'quarter turn · (x − y, x + y, z) / √2' },
  { id: 'shear3', name: 'Shear x by y, z', m: [[1, 1, 0.5], [0, 1, 0], [0, 0, 1]], note: '(x, y, z) ↦ (x + y + 0.5z, y, z)' },
  { id: 'stretch3', name: 'Stretch 2×1.5×0.5', m: [[2, 0, 0], [0, 1.5, 0], [0, 0, 0.5]], note: '(x, y, z) ↦ (2x, 1.5y, 0.5z)' },
  { id: 'reflect-xy', name: 'Reflect across xy', m: [[1, 0, 0], [0, 1, 0], [0, 0, -1]], note: '(x, y, z) ↦ (x, y, −z) · orientation flips' },
  { id: 'project-xy', name: 'Project onto xy', m: [[1, 0, 0], [0, 1, 0], [0, 0, 0]], note: '(x, y, z) ↦ (x, y, 0) · volume collapses to 0' },
  { id: 'stretch-z', name: 'Stretch z ×2', m: [[1, 0, 0], [0, 1, 0], [0, 0, 2]], note: '(x, y, z) ↦ (x, y, 2z)' },
];
const DEFAULT_M3 = [[1.15, 0.35, 0.15], [0, 0.95, 0.35], [0.25, 0, 1.25]];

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
function linearExpr3(a, b, c) {
  let out = '';
  for (const [coef, name] of [[a, 'x'], [b, 'y'], [c, 'z']]) {
    if (Math.abs(coef) < 1e-12) continue;
    const abs = Math.abs(coef);
    const body = `${abs === 1 ? '' : fmt(abs)}${name}`;
    if (!out) out = `${coef < 0 ? '−' : ''}${body}`;
    else out += ` ${coef < 0 ? '−' : '+'} ${body}`;
  }
  return out || '0';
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
  let matrix3 = DEFAULT_M3.map((r) => [...r]);
  let space = '2d';

  root.innerHTML = `
    <div class="view transform-view">
      <aside class="transform-panel" aria-label="Matrix controls">
        <header class="transform-head">
          <div class="eyebrow">TRANSFORM LAB</div>
          <h1>Matrices, <em>made visible.</em></h1>
          <p>Every 2×2 matrix moves the plane; every 3×3 matrix moves space. Change the numbers and watch the grid, cube and basis vectors follow.</p>
        </header>

        <div class="space-switch" role="tablist" aria-label="Dimension">
          <button type="button" class="is-active" data-space="2d" role="tab" aria-selected="true">2D plane</button>
          <button type="button" data-space="3d" role="tab" aria-selected="false">3D space <span class="space-new">3D</span></button>
        </div>

        <div class="space-panel" data-space-panel="2d">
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
        </div>

        <div class="space-panel" data-space-panel="3d" hidden>
          <section class="matrix-card">
            <div class="matrix-card-head">
              <span class="mini-label">Matrix A · 3 × 3</span>
              <span class="mini-hint">columns = images of î, ĵ, k̂</span>
            </div>
            <div class="matrix-input-wrap">
              <span class="matrix-bracket left"></span>
              <div class="matrix-fields matrix3-fields">
                ${Array.from({ length: 9 }, (_, i) => {
                  const r = Math.floor(i / 3) + 1, c = (i % 3) + 1;
                  return `<input type="number" step="0.25" inputmode="decimal" data-m3="${i}" aria-label="row ${r} column ${c} of the 3D matrix">`;
                }).join('')}
              </div>
              <span class="matrix-bracket right"></span>
            </div>
            <div class="basis-readout">
              <span class="basis-chip i"><i></i>î′ = (<b id="b3-x-0">1</b>, <b id="b3-x-1">0</b>, <b id="b3-x-2">0</b>)</span>
              <span class="basis-chip j"><i></i>ĵ′ = (<b id="b3-y-0">0</b>, <b id="b3-y-1">1</b>, <b id="b3-y-2">0</b>)</span>
              <span class="basis-chip z"><i></i>k̂′ = (<b id="b3-z-0">0</b>, <b id="b3-z-1">0</b>, <b id="b3-z-2">1</b>)</span>
            </div>
          </section>

          <section class="transform-block">
            <div class="block-head"><span class="mini-label">3D maps &amp; examples</span><span class="mini-hint">click to load</span></div>
            <div class="matrix-presets matrix3-presets" id="matrix3-presets">
              ${PRESET_MATRICES_3D.map((p) => `<button class="matrix-preset" data-preset3="${p.id}" title="${esc(p.note)}"><span>${esc(p.name)}</span></button>`).join('')}
            </div>
            <div class="preset-note" id="preset3-note"></div>
          </section>

          <section class="stats-grid" aria-label="3D matrix properties">
            <div class="stat-box"><span class="stat-label">determinant</span><strong id="stat3-det">1</strong><small id="stat3-det-note">volume scale</small></div>
            <div class="stat-box"><span class="stat-label">trace</span><strong id="stat3-trace">3</strong><small>sum of diagonal</small></div>
            <div class="stat-box"><span class="stat-label">orientation</span><strong id="stat3-orient">preserved</strong><small id="stat3-orient-note">right-handed</small></div>
            <div class="stat-box"><span class="stat-label">volume scale</span><strong id="stat3-vol">1</strong><small>|det A| · unit cube</small></div>
          </section>

          <div class="formula-strip" id="formula3-strip"></div>
          <div class="transform-3d-note"><strong>Example maps.</strong> A 3×3 matrix sends (x, y, z) to three linear combinations. Try a rotation, a shear, an axis stretch, a reflection (negative determinant) or a projection (zero determinant). Drag the 3D view to orbit the cube and axes.</div>
        </div>
      </aside>

      <section class="canvas-panel matrix-panel matrix2-panel" aria-label="Matrix transformation canvas">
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

      <section class="canvas-panel matrix-panel matrix3-panel" id="matrix3-panel" hidden aria-label="3D matrix transformation canvas">
        <div class="canvas-host"><canvas id="matrix3-canvas" aria-label="3D linear transformation of space"></canvas></div>
        <div class="canvas-overlay-top">
          <div class="legend-pills">
            <span class="legend-pill"><i class="sw square"></i>transformed cube</span>
            <span class="legend-pill"><i class="sw ghost"></i>original cube</span>
            <span class="legend-pill"><i class="sw i"></i>î′ image</span>
            <span class="legend-pill"><i class="sw j"></i>ĵ′ image</span>
            <span class="legend-pill"><i class="sw k"></i>k̂′ image</span>
          </div>
          <div class="canvas-tools">
            <button class="tool-btn" id="matrix3-zoom-in" title="Zoom in">${icon('plus', 17)}</button>
            <button class="tool-btn" id="matrix3-zoom-out" title="Zoom out">${icon('minus', 17)}</button>
            <button class="tool-btn" id="matrix3-reset-view" title="Reset 3D view">${icon('reset', 16)}</button>
          </div>
        </div>
        <div class="canvas-dock">
          <div class="cursor-readout transform-eq" id="transform3-eq">T(x, y, z) =</div>
          <div class="scale-readout wide">drag to orbit · scroll to zoom</div>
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

  const inputs = [...root.querySelectorAll('.matrix-fields:not(.matrix3-fields) input')];
  const map = { a: inputs[0], b: inputs[1], c: inputs[2], d: inputs[3] };
  const inputs3 = [...root.querySelectorAll('.matrix3-fields input')];
  const stage3 = new Matrix3Canvas(root.querySelector('#matrix3-canvas'), { matrix: matrix3 });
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
    root.querySelectorAll('#matrix-presets .matrix-preset').forEach((btn) => {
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

  root.querySelectorAll('#matrix-presets .matrix-preset').forEach((btn) => {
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

  // -------------------------------------------------------------------------
  // 3D maps & examples
  // -------------------------------------------------------------------------
  function det3(m) {
    return m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
      - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
      + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
  }
  function syncInputs3() {
    inputs3.forEach((inp, i) => {
      const v = matrix3[Math.floor(i / 3)][i % 3];
      if (document.activeElement !== inp) inp.value = fmt(v, 2);
    });
  }
  function updateReadouts3() {
    const [[a, b, c], [d, e, f], [g, h, i]] = matrix3;
    const det = det3(matrix3);
    const tr = a + e + i;
    const cols = [[a, d, g], [b, e, h], [c, f, i]];
    [['x', 0], ['y', 1], ['z', 2]].forEach(([name, ci]) => {
      cols[ci].forEach((v, ri) => {
        const el = root.querySelector(`#b3-${name}-${ri}`);
        if (el) el.textContent = fmt(v);
      });
    });
    root.querySelector('#stat3-det').textContent = fmt(det);
    root.querySelector('#stat3-trace').textContent = fmt(tr);
    const orient = det > 1e-9 ? 'preserved' : det < -1e-9 ? 'flipped' : 'collapsed';
    const orientEl = root.querySelector('#stat3-orient');
    orientEl.textContent = orient;
    orientEl.dataset.state = orient;
    root.querySelector('#stat3-orient-note').textContent = det < -1e-9 ? 'mirror image in 3D' : det > 1e-9 ? 'right-handed' : 'squashed to a plane/line';
    root.querySelector('#stat3-det-note').textContent = `signed volume ×${fmt(det)}`;
    root.querySelector('#stat3-vol').textContent = fmt(Math.abs(det));
    const formula = `(${linearExpr3(a, b, c)}, ${linearExpr3(d, e, f)}, ${linearExpr3(g, h, i)})`;
    root.querySelector('#formula3-strip').innerHTML = `<span>T(x, y, z) =</span> ${formula}`;
    root.querySelector('#transform3-eq').textContent = `T(x, y, z) = ${formula}`;
    let activeNote = 'Custom 3×3 map — edit any entry, then drag the 3D view to inspect it.';
    root.querySelectorAll('#matrix3-presets .matrix-preset').forEach((btn) => {
      const p = PRESET_MATRICES_3D.find((x) => x.id === btn.dataset.preset3);
      const same = p && p.m.every((row, r) => row.every((v, cc) => Math.abs(v - matrix3[r][cc]) < 1e-9));
      btn.classList.toggle('is-active', Boolean(same));
      if (same) activeNote = `${p.name}: ${p.note}`;
    });
    root.querySelector('#preset3-note').textContent = activeNote;
  }
  function setMatrix3(m, { fromInput = false } = {}) {
    matrix3 = m.map((r) => r.map((v) => (Number.isFinite(v) ? Math.max(-20, Math.min(20, v)) : 0)));
    stage3.setMatrix(matrix3);
    syncInputs3();
    updateReadouts3();
    void fromInput;
  }
  inputs3.forEach((inp) => {
    inp.addEventListener('input', () => {
      const vals = [];
      let ok = true;
      inputs3.forEach((el, i) => {
        if (el === inp) {
          const v = parseFloat(el.value);
          if (!Number.isFinite(v)) { ok = false; vals[i] = 0; return; }
          vals[i] = v;
        } else {
          vals[i] = matrix3[Math.floor(i / 3)][i % 3];
        }
      });
      if (!ok) return;
      setMatrix3([[vals[0], vals[1], vals[2]], [vals[3], vals[4], vals[5]], [vals[6], vals[7], vals[8]]], { fromInput: true });
    });
    inp.addEventListener('blur', () => {
      const idx = inputs3.indexOf(inp);
      inp.value = fmt(matrix3[Math.floor(idx / 3)][idx % 3], 2);
      queueMicrotask(syncInputs3);
    });
    inp.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') inp.blur();
      e.stopPropagation();
    });
  });
  root.querySelectorAll('#matrix3-presets .matrix-preset').forEach((btn) => {
    btn.addEventListener('click', () => {
      const p = PRESET_MATRICES_3D.find((x) => x.id === btn.dataset.preset3);
      if (!p) return;
      setMatrix3(p.m, { fromInput: true });
      toast(`${p.name}: ${p.note}`, 'info');
    });
  });
  root.querySelector('#matrix3-zoom-in').addEventListener('click', () => stage3.zoomBy(1.2));
  root.querySelector('#matrix3-zoom-out').addEventListener('click', () => stage3.zoomBy(0.84));
  root.querySelector('#matrix3-reset-view').addEventListener('click', () => stage3.resetView());

  function setSpace(next) {
    space = next === '3d' ? '3d' : '2d';
    root.querySelectorAll('.space-switch button').forEach((btn) => {
      const on = btn.dataset.space === space;
      btn.classList.toggle('is-active', on);
      btn.setAttribute('aria-selected', String(on));
    });
    root.querySelectorAll('[data-space-panel]').forEach((panel) => {
      panel.hidden = panel.dataset.spacePanel !== space;
    });
    const p2 = root.querySelector('.matrix2-panel');
    const p3 = root.querySelector('#matrix3-panel');
    if (p2) p2.hidden = space !== '2d';
    if (p3) p3.hidden = space !== '3d';
    if (space === '3d') {
      if (playing) stopAnim();
      stage3.resize();
      stage3.requestRender();
    } else {
      stage.resize();
      stage.requestRender();
    }
  }
  root.querySelectorAll('.space-switch button').forEach((btn) => {
    btn.addEventListener('click', () => setSpace(btn.dataset.space));
  });

  function onKey(e) {
    if (destroyed) return;
    const t = e.target;
    const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT');
    if (typing) return;
    if (t && t.closest && t.closest('button, a, [role="button"]') && (e.code === 'Space' || e.key === 'Enter')) return;
    if (e.code === 'Space' && space === '2d') {
      e.preventDefault();
      if (playing) stopAnim(); else startAnim(false);
    } else if (e.key === 'r' || e.key === 'R') {
      if (space === '3d') stage3.resetView(); else stage.resetView();
    }
  }
  window.addEventListener('keydown', onKey);

  // initialise UI and play the opening morph once
  syncInputs();
  updateReadouts();
  syncInputs3();
  updateReadouts3();
  setSpace('2d');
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
    stage3.destroy();
  };
}
