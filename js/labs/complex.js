/**
 * Complex Lab — Argand plane playground (multiplication, division, function
 * maps) plus Multiply / Divide / Modulus & powers drills.
 */
import { icon } from '../icons.js';
import { labHeader, fmt } from './shared.js';
import { DrillRunner } from './drill.js';
import { mountAnimation } from '../animations/index.js';

const PERIOD = 1e-6;

function cxText(a, b) {
  const round = (v) => Math.abs(v) < PERIOD ? '0' : (Number.isInteger(v) ? String(v) : fmt(v, 2)).replace('-', '−');
  const re = round(a);
  const imAbs = Math.abs(b) < PERIOD ? 0 : (Number.isInteger(Math.abs(b)) ? String(Math.abs(b)) : fmt(Math.abs(b), 2));
  const imBody = Math.abs(Math.abs(b) - 1) < PERIOD ? 'i' : `${imAbs}i`;
  if (Math.abs(b) < PERIOD) return re;
  if (Math.abs(a) < PERIOD) return b < 0 ? `−${imBody}` : imBody;
  return `${re} ${b < 0 ? '−' : '+'} ${imBody}`;
}
function polarHTML(a, b) {
  return `${fmt(Math.hypot(a, b), 2)} · e<sup>i·${fmt(Math.atan2(b, a) * 180 / Math.PI, 1)}°</sup>`;
}

// ===========================================================================
// Drills
// ===========================================================================
const TASKS = {
  multiply: [
    { category: 'MULTIPLY', prompt: '<p>Multiply <span class="tex">(2 + 3i)(1 + 4i)</span>. Enter the real and imaginary parts.</p>', type: 'numeric', prefix: '= (', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [-10, 11], display: '−10 + 11i', hint: 'FOIL: 2·1 + 2·4i + 3i·1 + 3i·4i. Replace i² by −1 and combine like terms.', solution: '(2 + 3i)(1 + 4i) = 2 + 8i + 3i + 12i² = 2 + 11i − 12 = −10 + 11i.', explain: 'i² = −1 turns 12i² into −12.', visual: { view: 'product', z: [2, 3], w: [1, 4] } },
    { category: 'MULTIPLY', prompt: '<p>Multiply <span class="tex">(3 − 2i)(2 + i)</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [8, -1], display: '8 − i', hint: 'FOIL: 6 + 3i − 4i − 2i². Watch the sign of −2i·i = −2i² = +2.', solution: '(3 − 2i)(2 + i) = 6 + 3i − 4i − 2i² = 6 − i + 2 = 8 − i.', explain: 'Subtracting 2i² adds 2.', visual: { view: 'product', z: [3, -2], w: [2, 1] } },
    { category: 'MULTIPLY', prompt: '<p>Multiply the conjugates <span class="tex">(1 + i)(1 − i)</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [2, 0], display: '2', hint: 'Conjugates multiply to the square of the modulus: (a + bi)(a − bi) = a² + b².', solution: '(1 + i)(1 − i) = 1 − i² = 1 + 1 = 2.', explain: 'z·z̄ = |z|² is always real and non-negative.', visual: { view: 'product', z: [1, 1], w: [1, -1] } },
    { category: 'MULTIPLY', prompt: '<p>Square <span class="tex">4 + i</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [15, 8], display: '15 + 8i', hint: '(a + bi)² = (a² − b²) + 2ab·i.', solution: '(4 + i)² = 16 + 8i + i² = 15 + 8i.', explain: 'The cross term is 2·4·1 = 8.', visual: { view: 'product', z: [4, 1], w: [4, 1] } },
    { category: 'MULTIPLY', prompt: '<p>Square <span class="tex">2 − i</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [3, -4], display: '3 − 4i', hint: '(a − bi)² = (a² − b²) − 2ab·i.', solution: '(2 − i)² = 4 − 4i + i² = 3 − 4i.', explain: 'Notice |3 − 4i| = 5, a 3–4–5 triple.', visual: { view: 'product', z: [2, -1], w: [2, -1] } },
    { category: 'MULTIPLY', prompt: '<p>Multiply <span class="tex">i(3 + 2i)</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [-2, 3], display: '−2 + 3i', hint: 'Distribute i: 3i + 2i², and i² = −1.', solution: 'i(3 + 2i) = 3i + 2i² = −2 + 3i.', explain: 'Multiplying by i rotates 90° on the Argand plane.', visual: { view: 'product', z: [3, 2], w: [0, 1] } },
    { category: 'MULTIPLY', prompt: '<p>What is <span class="tex">(1 + i)²</span>?</p>', type: 'choice', options: ['<span class="tex">2i</span>', '<span class="tex">2</span>', '<span class="tex">0</span>', '<span class="tex">1 + 2i</span>'], correct: 0, hint: '(1 + i)² = 1 + 2i + i². Replace i² by −1.', solution: '(1 + i)² = 1 + 2i − 1 = 2i.', explain: 'The real parts cancel; the cross term survives.', visual: { view: 'product', z: [1, 1], w: [1, 1] } },
    { category: 'MULTIPLY', prompt: '<p>Multiply <span class="tex">(3 + 4i)(2 − 5i)</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [26, -7], display: '26 − 7i', hint: 'FOIL six terms; the last term is 4i·(−5i) = −20i² = +20.', solution: '(3 + 4i)(2 − 5i) = 6 − 15i + 8i − 20i² = 6 − 7i + 20 = 26 − 7i.', explain: '−20i² = +20, a common sign slip.', visual: { view: 'product', z: [3, 4], w: [2, -5] } },
  ],
  divide: [
    { category: 'DIVIDE', prompt: '<p>Divide <span class="tex">(5 + 10i) ÷ (2 + i)</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [4, 3], display: '4 + 3i', hint: 'Multiply top and bottom by the conjugate 2 − i. The denominator becomes 2² + 1² = 5.', solution: '(5 + 10i)(2 − i)/5 = (10 − 5i + 20i − 10i²)/5 = (20 + 15i)/5 = 4 + 3i.', explain: 'Denominator = |2 + i|² = 5.', visual: { view: 'quotient', z: [5, 10], w: [2, 1] } },
    { category: 'DIVIDE', prompt: '<p>Divide <span class="tex">(3 + i) ÷ (1 − i)</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [1, 2], display: '1 + 2i', hint: 'The conjugate of 1 − i is 1 + i; the denominator becomes 1² + (−1)² = 2.', solution: '(3 + i)(1 + i)/2 = (3 + 3i + i + i²)/2 = (2 + 4i)/2 = 1 + 2i.', explain: 'Dividing by 1 − i scales by 1/√2 and rotates +45°.', visual: { view: 'quotient', z: [3, 1], w: [1, -1] } },
    { category: 'DIVIDE', prompt: '<p>Divide <span class="tex">(4 + 2i) ÷ (1 − i)</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [1, 3], display: '1 + 3i', hint: 'Multiply top and bottom by 1 + i; denominator 1 + 1 = 2.', solution: '(4 + 2i)(1 + i)/2 = (4 + 4i + 2i + 2i²)/2 = (2 + 6i)/2 = 1 + 3i.', explain: 'Check: (1 + 3i)(1 − i) = 4 + 2i ✓', visual: { view: 'quotient', z: [4, 2], w: [1, -1] } },
    { category: 'DIVIDE', prompt: '<p>Divide <span class="tex">(6 + 3i) ÷ 3i</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [1, -2], display: '1 − 2i', hint: '1/i = −i, so dividing by 3i is multiplying by −i/3.', solution: '(6 + 3i)(−3i)/9 = (−18i − 9i²)/9 = (9 − 18i)/9 = 1 − 2i.', explain: 'Check: 3i(1 − 2i) = 3i − 6i² = 6 + 3i ✓', visual: { view: 'quotient', z: [6, 3], w: [0, 3] } },
    { category: 'DIVIDE', prompt: '<p>Divide <span class="tex">(2 − i) ÷ (1 + 2i)</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [0, -1], display: '−i', hint: 'The conjugate of 1 + 2i is 1 − 2i; denominator 1 + 4 = 5.', solution: '(2 − i)(1 − 2i)/5 = (2 − 4i − i + 2i²)/5 = (0 − 5i)/5 = −i.', explain: 'The real part cancels to zero.', visual: { view: 'quotient', z: [2, -1], w: [1, 2] } },
    { category: 'DIVIDE', prompt: '<p>What is <span class="tex">1 / i</span>?</p>', type: 'choice', options: ['<span class="tex">−i</span>', '<span class="tex">i</span>', '<span class="tex">−1</span>', '<span class="tex">1</span>'], correct: 0, hint: 'Multiply top and bottom by −i, or use i⁻¹ = −i since i·(−i) = −i² = 1.', solution: '1/i = (1·(−i))/(i·(−i)) = −i/1 = −i.', explain: 'i and −i are reciprocals.', visual: { view: 'quotient', z: [1, 0], w: [0, 1] } },
    { category: 'DIVIDE', prompt: '<p>Divide <span class="tex">(1 + i) ÷ (1 − i)</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [0, 1], display: 'i', hint: 'Multiply top and bottom by 1 + i: denominator 2, numerator (1 + i)².', solution: '(1 + i)²/2 = (2i)/2 = i.', explain: 'Argand picture: modulus 1, angle 90°.', visual: { view: 'quotient', z: [1, 1], w: [1, -1] } },
    { category: 'DIVIDE', prompt: '<p>Divide <span class="tex">(7 − i) ÷ (2 − i)</span>.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [3, 1], display: '3 + i', hint: 'Multiply top and bottom by 2 + i; denominator 2² + (−1)² = 5.', solution: '(7 − i)(2 + i)/5 = (14 + 7i − 2i − i²)/5 = (15 + 5i)/5 = 3 + i.', explain: 'Check: (3 + i)(2 − i) = 7 − i ✓', visual: { view: 'quotient', z: [7, -1], w: [2, -1] } },
  ],
  modulus: [
    { category: 'MODULUS', prompt: '<p>Find <span class="tex">|3 + 4i|</span>.</p>', type: 'numeric', fields: [{ label: '|z|' }], answer: [5], display: '5', hint: '|a + bi| = √(a² + b²). Here 9 + 16 = 25.', solution: '|3 + 4i| = √(3² + 4²) = √25 = 5.', explain: 'A 3–4–5 Pythagorean triple.', visual: { view: 'product', z: [3, 4], w: [1, 0] } },
    { category: 'MODULUS', prompt: '<p>Find <span class="tex">|5 − 12i|</span>.</p>', type: 'numeric', fields: [{ label: '|z|' }], answer: [13], display: '13', hint: '25 + 144 = 169; take the square root.', solution: '|5 − 12i| = √(25 + 144) = √169 = 13.', explain: 'The 5–12–13 triple.', visual: { view: 'product', z: [5, -12], w: [1, 0] } },
    { category: 'MODULUS', prompt: '<p>Find the squared modulus <span class="tex">|1 + i|²</span>.</p>', type: 'numeric', fields: [{ label: '|z|²' }], answer: [2], display: '2', hint: '|a + bi|² = a² + b² — no square root needed.', solution: '|1 + i|² = 1² + 1² = 2.', explain: 'That is also (1 + i)(1 − i) = 2.', visual: { view: 'product', z: [1, 1], w: [1, -1] } },
    { category: 'MODULUS', prompt: '<p>Write <span class="tex">i²⁷</span> as a + bi. Enter the real and imaginary parts.</p>', type: 'numeric', fields: [{ label: 'real part' }, { label: 'imaginary part' }], answer: [0, -1], display: '−i', hint: 'Reduce 27 mod 4. The cycle is i, −1, −i, 1.', solution: '27 = 4·6 + 3, so i²⁷ = i³ = −i → (0, −1).', explain: 'The powers of i repeat with period 4.', visual: { view: 'product', z: [0, -1], w: [1, 0] } },
    { category: 'MODULUS', prompt: '<p>Evaluate <span class="tex">(1 + i)⁴</span>.</p>', type: 'numeric', fields: [{ label: 'value (real)' }], answer: [-4], display: '−4', hint: '(1 + i)² = 2i; now square 2i.', solution: '(1 + i)² = 2i, so (1 + i)⁴ = (2i)² = −4.', explain: 'Polar view: modulus (√2)⁴ = 4, angle 4·45° = 180° → −4.', visual: { view: 'product', z: [1, 1], w: [1, 1] } },
    { category: 'MODULUS', prompt: '<p>What does <span class="tex">|z|</span> measure on the Argand plane?</p>', type: 'choice', options: ['Distance from the origin', 'Angle from the real axis', 'The real part of z', 'The reflection across the real axis'], correct: 0, hint: '|a + bi| = √(a² + b²) is the distance formula from (0, 0) to (a, b).', solution: '|z| is the distance from (0, 0) to (a, b); arg z is the angle.', explain: 'Modulus = length, argument = direction.' },
    { category: 'MODULUS', prompt: '<p>Find the modulus of <span class="tex">z = 2(cos 30° + i sin 30°)</span>.</p>', type: 'numeric', fields: [{ label: '|z|' }], answer: [2], display: '2', hint: 'In polar form z = r(cos θ + i sin θ), the modulus is r.', solution: 'r = 2, so |z| = 2.', explain: 'The bracket cos θ + i sin θ lies on the unit circle.', visual: { view: 'function', fn: 'inv', z: [2, 0] } },
    { category: 'MODULUS', prompt: '<p>Find <span class="tex">|6 − 8i|</span>.</p>', type: 'numeric', fields: [{ label: '|z|' }], answer: [10], display: '10', hint: '36 + 64 = 100.', solution: '|6 − 8i| = √(36 + 64) = 10.', explain: 'A scaled 3–4–5 triple.', visual: { view: 'product', z: [6, -8], w: [1, 0] } },
  ],
};

const VISUALS = {
  z2: 'z²', z3: 'z³', inv: '1/z', conj: 'z̄', jouk: 'z + 1/z',
};

// ===========================================================================
// Lab mount
// ===========================================================================
export function mountComplexLab(root, ctx, lab) {
  let destroyed = false;
  let animMounted = false;
  let animCleanup = null;
  let category = 'multiply';
  let drag = null;
  const state = {
    view: 'product', // product | quotient | function
    fn: 'z2',
    z: [2, 1],
    w: [1, 2],
  };

  root.innerHTML = `
    <div class="view lab-view complex-lab" style="--lc:${lab.color}">
      ${labHeader(lab)}
      <div class="lab-layout">
        <section class="lab-panel">
          <div class="lab-cats" id="cx-cats" role="tablist">
            <button type="button" class="lab-cat is-active" data-cat="multiply">Multiply</button>
            <button type="button" class="lab-cat" data-cat="divide">Divide</button>
            <button type="button" class="lab-cat" data-cat="modulus">Modulus &amp; powers</button>
          </div>
          <div id="cx-drill"></div>
          <div class="lab-formula-card">
            <div class="eyebrow">COMPLEX FORMULAS</div>
            <div class="lab-formula-grid two">
              <span>z = a + bi, &nbsp; z̄ = a − bi</span><span>|z| = √(a² + b²)</span>
              <span>(a + bi)(c + di) = (ac − bd) + (ad + bc)i</span><span>z / w = z·w̄ / |w|²</span>
              <span>z = r e<sup>iθ</sup>, &nbsp; r = |z|, &nbsp; θ = arg z</span><span>z·w: multiply r, add θ</span>
              <span>De Moivre: (r e<sup>iθ</sup>)ⁿ = rⁿ e<sup>inθ</sup></span><span>i¹ = i, i² = −1, i³ = −i, i⁴ = 1</span>
            </div>
          </div>
        </section>
        <section class="lab-stage">
          <div class="lab-stage-head">
            <div><div class="eyebrow">ARGAND PLANE · LIVE</div><h3>Drag <em>z</em> and <em>w</em> — watch angles and lengths combine</h3></div>
            <div class="stage-chips" id="cx-chips"></div>
          </div>
          <div class="lab-canvas-wrap">
            <svg id="cx-svg" viewBox="0 0 720 500" role="img" aria-label="Interactive Argand plane"></svg>
          </div>
          <div class="lab-controls">
            <div class="lab-control-row wrap">
              <span class="lab-control-label">view</span>
              <div class="seg-toggle" id="cx-view">
                <button type="button" data-view="product" class="is-active">z · w</button>
                <button type="button" data-view="quotient">z ÷ w</button>
                <button type="button" data-view="function">f(z) map</button>
              </div>
              <div class="seg-toggle" id="cx-fns" hidden>
                ${Object.entries(VISUALS).map(([k, v]) => `<button type="button" data-fn="${k}" class="${k === 'z2' ? 'is-active' : ''}">${v}</button>`).join('')}
              </div>
              <div class="stage-presets" id="cx-presets">
                <button type="button" class="chip-btn" data-preset="rotate">×i rotation</button>
                <button type="button" class="chip-btn" data-preset="square">(1+i)²</button>
                <button type="button" class="chip-btn" data-preset="divide">÷ i</button>
                <button type="button" class="chip-btn" data-preset="reset">Reset</button>
              </div>
            </div>
            <div class="cx-live" id="cx-live"></div>
          </div>
          <div class="lab-facts-row">
            <div class="lab-fact"><span class="fact-k">Modulus</span><strong id="cx-fact-mod">—</strong><small>|z| — distance from origin</small></div>
            <div class="lab-fact"><span class="fact-k">Argument</span><strong id="cx-fact-arg">—</strong><small>arg z — counter-clockwise angle</small></div>
            <div class="lab-fact"><span class="fact-k">Polar form</span><strong id="cx-fact-polar">—</strong><small>r e<sup>iθ</sup> = r(cos θ + i sin θ)</small></div>
            <div class="lab-fact"><span class="fact-k">Euler</span><strong>e<sup>iπ</sup> + 1 = 0</strong><small>the most beautiful equation</small></div>
          </div>
          <details class="nt-anim-fold lab-anim-fold" data-lab-anim="phasor-euler">
            <summary>${icon('play', 13)} Animated explanation · Euler’s formula: rotation is a wave (aux visual pack)</summary>
            <div class="nt-anim-host" id="phasor-euler-host"></div>
          </details>
        </section>
      </div>
    </div>`;

  const svg = root.querySelector('#cx-svg');
  const drillEl = root.querySelector('#cx-drill');
  const drill = new DrillRunner(drillEl, {
    mode: 'lab:complex', accent: lab.color,
    onVisual: (task, info) => {
      if (info.stage === 'new' && task.visual) applyVisual(task.visual);
    },
  });

  function applyVisual(v) {
    if (v.view) state.view = v.view;
    if (v.fn) state.fn = v.fn;
    if (v.z) state.z = [...v.z];
    if (v.w) state.w = [...v.w];
    syncControls();
    renderStage();
  }

  function syncControls() {
    root.querySelectorAll('#cx-view button').forEach((b) => b.classList.toggle('is-active', b.dataset.view === state.view));
    const fnBar = root.querySelector('#cx-fns');
    fnBar.hidden = state.view !== 'function';
    root.querySelectorAll('#cx-fns button').forEach((b) => b.classList.toggle('is-active', b.dataset.fn === state.fn));
    const presets = root.querySelector('#cx-presets');
    presets.style.opacity = state.view === 'function' ? '0.55' : '1';
  }

  // ---- geometry helpers ----
  const W = 720, H = 500, CX = 360, CY = 250;
  let viewScale = 44;
  const scaleFor = () => state.view === 'function' ? 30 : viewScale;
  function fitScale() {
    const z = state.z, w = state.w, res = resultOf();
    const maxMag = Math.max(1.7, Math.hypot(z[0], z[1]), Math.hypot(w[0], w[1]), Math.hypot(res[0], res[1]));
    return Math.min(44, (W / 2 - 58) / maxMag, (H / 2 - 58) / maxMag);
  }
  function toWorld(evt) {
    const rect = svg.getBoundingClientRect();
    if (!rect.width || !rect.height) return null;
    const sx = W / rect.width, sy = H / rect.height;
    const px = (evt.clientX - rect.left) * sx, py = (evt.clientY - rect.top) * sy;
    const s = scaleFor();
    return [(px - CX) / s, (CY - py) / s];
  }
  function clampWorld(x, y) {
    if (state.view === 'function') return [Math.max(-7.5, Math.min(7.5, x)), Math.max(-5.2, Math.min(5.2, y))];
    return [Math.max(-7.2, Math.min(7.2, x)), Math.max(-4.6, Math.min(4.6, y))];
  }
  function applyFn(kind, x, y) {
    const r2 = x * x + y * y;
    if (kind === 'z2') return [x * x - y * y, 2 * x * y];
    if (kind === 'z3') return [x * (x * x - 3 * y * y), y * (3 * x * x - y * y)];
    if (kind === 'conj') return [x, -y];
    if (kind === 'inv') return r2 < 0.01 ? null : [x / r2, -y / r2];
    if (kind === 'jouk') return r2 < 0.03 ? null : [x + x / r2, y - y / r2];
    return [x, y];
  }
  function resultOf() {
    const z = state.z, w = state.w;
    if (state.view === 'product') {
      return [z[0] * w[0] - z[1] * w[1], z[0] * w[1] + z[1] * w[0]];
    }
    const den = w[0] * w[0] + w[1] * w[1];
    return [(z[0] * w[0] + z[1] * w[1]) / den, (z[1] * w[0] - z[0] * w[1]) / den];
  }

  function gridSVG(s) {
    let g = '';
    const step = s < 16 ? 2 : 1;
    const xMax = Math.ceil((W / 2) / (s * step)), yMax = Math.ceil((H / 2) / (s * step));
    for (let k = -xMax; k <= xMax; k++) {
      const px = CX + k * step * s;
      if (px < 16 || px > W - 16) continue;
      g += `<line x1="${px}" y1="14" x2="${px}" y2="${H - 14}" class="lab-svg-grid"/>`;
    }
    for (let k = -yMax; k <= yMax; k++) {
      const py = CY - k * step * s;
      if (py < 14 || py > H - 14) continue;
      g += `<line x1="14" y1="${py}" x2="${W - 14}" y2="${py}" class="lab-svg-grid"/>`;
    }
    return g;
  }
  function axesSVG(s) {
    return `<line x1="14" y1="${CY}" x2="${W - 14}" y2="${CY}" class="lab-svg-axis"/>` +
      `<line x1="${CX}" y1="14" x2="${CX}" y2="${H - 14}" class="lab-svg-axis"/>` +
      `<text x="${W - 26}" y="${CY - 10}" class="lab-svg-tick">Re</text>` +
      `<text x="${CX + 10}" y="26" class="lab-svg-tick">Im</text>` +
      `<text x="${CX + s - 4}" y="${CY + 18}" class="lab-svg-tick">1</text>` +
      `<text x="${CX - 18}" y="${CY - s + 4}" class="lab-svg-tick">i</text>`;
  }
  function vecSVG(a, color, label, width = 3.2, labelPos = null) {
    const s = scaleFor();
    const x = CX + a[0] * s, y = CY - a[1] * s;
    if (Math.abs(x - CX) > 4000 || Math.abs(y - CY) > 4000) return '';
    const dx = x - CX, dy = y - CY, len = Math.hypot(dx, dy);
    let labelX = x + (len > 6 ? (dx / len) * 16 : 10), labelY = y + (len > 6 ? (dy / len) * 16 : -10);
    let anchor = 'start';
    if (labelPos) {
      labelX = x + labelPos.dx; labelY = y + labelPos.dy; anchor = labelPos.anchor || 'start';
    } else if (len > 6 && dx < 0) {
      // keep labels for left-pointing vectors inside the canvas
      anchor = 'end';
      labelX = x + (dx / len) * 18;
    }
    labelX = anchor === 'end' ? Math.max(110, Math.min(W - 24, labelX)) : Math.max(24, Math.min(W - 110, labelX));
    labelY = Math.max(58, Math.min(H - 40, labelY));
    return `<line x1="${CX}" y1="${CY}" x2="${x}" y2="${y}" stroke="${color}" stroke-width="${width}" stroke-linecap="round"/>` +
      `<circle cx="${x}" cy="${y}" r="${width + 2.6}" fill="${color}" stroke="var(--panel)" stroke-width="2.5"/>` +
      `<text x="${labelX}" y="${labelY}" text-anchor="${anchor}" class="lab-svg-label" style="fill:${color}">${label}</text>`;
  }

  function renderStage() {
    if (state.view === 'function') viewScale = 30;
    else if (!drag) viewScale = fitScale();
    const s = scaleFor();
    const z = state.z, w = state.w;
    let g = `<rect x="0" y="0" width="${W}" height="${H}" fill="none"/>`;

    if (state.view === 'function') {
      // mapped grid
      g += gridSVG(s);
      g += axesSVG(s);
      const mapPath = (pts) => {
        let d = '', pen = false;
        for (const p of pts) {
          const q = applyFn(state.fn, p[0], p[1]);
          if (!q || !Number.isFinite(q[0]) || !Number.isFinite(q[1]) || Math.abs(q[0]) > 11 || Math.abs(q[1]) > 7.5) { pen = false; continue; }
          const px = CX + q[0] * s, py = CY - q[1] * s;
          d += `${pen ? 'L' : 'M'} ${px.toFixed(1)} ${py.toFixed(1)} `;
          pen = true;
        }
        return d;
      };
      // grid lines mapped
      for (let k = -8; k <= 8; k++) {
        const vPts = [], hPts = [];
        for (let t = -8; t <= 8; t += 0.12) { vPts.push([k, t]); hPts.push([t, k]); }
        const dv = mapPath(vPts), dh = mapPath(hPts);
        if (dv) g += `<path d="${dv}" fill="none" stroke="rgba(122,84,232,.20)" stroke-width="1.2"/>`;
        if (dh) g += `<path d="${dh}" fill="none" stroke="rgba(122,84,232,.20)" stroke-width="1.2"/>`;
      }
      // unit circle and radius-2 circle mapped
      const circlePts = (rad) => Array.from({ length: 121 }, (_, i) => [rad * Math.cos(i / 120 * Math.PI * 2), rad * Math.sin(i / 120 * Math.PI * 2)]);
      const dc2 = mapPath(circlePts(2));
      if (dc2) g += `<path d="${dc2}" fill="none" stroke="var(--amber)" stroke-width="1.7" stroke-dasharray="5 5" opacity=".65"/>`;
      const dc1 = mapPath(circlePts(1));
      if (dc1) g += `<path d="${dc1}" fill="none" stroke="#7A54E8" stroke-width="3" stroke-linecap="round"/>`;
      // z handle ring
      const zx = CX + z[0] * s, zy = CY - z[1] * s;
      g += `<circle cx="${zx}" cy="${zy}" r="18" fill="rgba(122,84,232,.12)" stroke="rgba(122,84,232,.4)" stroke-width="1.5" stroke-dasharray="3 3"/>`;
      g += vecSVG(z, '#FF6B4A', `z = ${cxText(z[0], z[1])}`);
      const q = applyFn(state.fn, z[0], z[1]);
      if (q && Number.isFinite(q[0]) && Number.isFinite(q[1]) && Math.abs(q[0]) < 40 && Math.abs(q[1]) < 24) {
        g += vecSVG(q, '#7A54E8', `f(z) = ${cxText(q[0], q[1])}`, 3.6);
      }
      g += `<text x="26" y="36" class="lab-svg-title">Map f(z) = ${VISUALS[state.fn]}</text>`;
      g += `<text x="26" y="${H - 26}" class="lab-svg-small muted">Drag the coral point z. The violet unit circle maps to the bold curve; the amber circle has radius 2.</text>`;
      svg.innerHTML = g;
      renderLive();
      return;
    }

    // Product / quotient Argand view
    g += gridSVG(s);
    g += `<circle cx="${CX}" cy="${CY}" r="${s}" fill="none" stroke="var(--line-strong)" stroke-width="1.5" stroke-dasharray="4 5"/>`;
    g += axesSVG(s);
    const res = resultOf();
    const color = state.view === 'product' ? '#7A54E8' : '#0E9E7B';
    const resLabel = state.view === 'product' ? 'z·w' : 'z ÷ w';
    // angle arc of result
    const ang = Math.atan2(res[1], res[0]);
    const arcR = 52;
    const ex = CX + Math.cos(ang) * arcR, ey = CY - Math.sin(ang) * arcR;
    if (Math.hypot(res[0], res[1]) > 0.2) {
      g += `<path d="M ${CX + arcR} ${CY} A ${arcR} ${arcR} 0 ${Math.abs(ang) > Math.PI ? 1 : 0} ${ang > 0 ? 0 : 1} ${ex} ${ey}" fill="none" stroke="${color}" stroke-width="2" opacity=".65"/>`;
    }
    // dashed helpers from z and w to result (parallelogram-ish)
    if (state.view === 'product') {
      const zr = [CX + z[0] * s, CY - z[1] * s], rr = [CX + res[0] * s, CY - res[1] * s];
      g += `<line x1="${rr[0]}" y1="${rr[1]}" x2="${zr[0]}" y2="${zr[1]}" stroke="var(--line-strong)" stroke-width="1.2" stroke-dasharray="3 4" opacity=".7"/>`;
      const wr = [CX + w[0] * s, CY - w[1] * s];
      g += `<line x1="${rr[0]}" y1="${rr[1]}" x2="${wr[0]}" y2="${wr[1]}" stroke="var(--line-strong)" stroke-width="1.2" stroke-dasharray="3 4" opacity=".7"/>`;
    }
    // handles rings
    g += `<circle cx="${CX + z[0] * s}" cy="${CY - z[1] * s}" r="19" fill="rgba(255,107,74,.10)" stroke="rgba(255,107,74,.35)" stroke-width="1.4" stroke-dasharray="3 3"/>`;
    g += `<circle cx="${CX + w[0] * s}" cy="${CY - w[1] * s}" r="19" fill="rgba(59,99,246,.10)" stroke="rgba(59,99,246,.35)" stroke-width="1.4" stroke-dasharray="3 3"/>`;
    g += vecSVG(z, '#FF6B4A', `z = ${cxText(z[0], z[1])}`, 3.2, { dx: 12, dy: 22, anchor: 'start' });
    g += vecSVG(w, '#3B63F6', `w = ${cxText(w[0], w[1])}`, 3.2, { dx: -12, dy: -12, anchor: 'end' });
    g += vecSVG(res, color, `${resLabel} = ${cxText(res[0], res[1])}`, 3.7);
    g += `<text x="26" y="36" class="lab-svg-title">${state.view === 'product' ? 'Multiply: add angles, multiply lengths' : 'Divide: subtract angles, divide lengths'}</text>`;
    g += `<text x="26" y="${H - 26}" class="lab-svg-small muted">Drag the coral z point or the blue w point. Snap grid: 0.5.</text>`;
    svg.innerHTML = g;
    renderLive();
  }

  function renderLive() {
    const z = state.z, w = state.w;
    const s = scaleFor();
    const chips = root.querySelector('#cx-chips');
    const live = root.querySelector('#cx-live');
    const modZ = Math.hypot(z[0], z[1]), argZ = Math.atan2(z[1], z[0]) * 180 / Math.PI;
    if (state.view === 'function') {
      const q = applyFn(state.fn, z[0], z[1]);
      chips.innerHTML = `<span class="chip coral">z = ${cxText(z[0], z[1])}</span><span class="chip violet">f(z) = ${q && Number.isFinite(q[0]) && Number.isFinite(q[1]) && Math.hypot(q[0], q[1]) < 40 ? cxText(q[0], q[1]) : 'undefined'}</span>`;
      live.innerHTML = `<div class="cx-live-box"><span class="mini-label">FUNCTION MAP</span><div class="cx-live-formula">f(z) = ${VISUALS[state.fn]} &nbsp;·&nbsp; z = ${cxText(z[0], z[1])} &nbsp;→&nbsp; f(z) = ${q && Number.isFinite(q[0]) && Number.isFinite(q[1]) && Math.hypot(q[0], q[1]) < 40 ? cxText(q[0], q[1]) : '—'}</div></div>`;
      root.querySelector('#cx-fact-mod').textContent = fmt(modZ, 2);
      root.querySelector('#cx-fact-arg').textContent = `${fmt(argZ, 1)}°`;
      root.querySelector('#cx-fact-polar').innerHTML = polarHTML(z[0], z[1]);
      return;
    }
    const res = resultOf();
    const modW = Math.hypot(w[0], w[1]), argW = Math.atan2(w[1], w[0]) * 180 / Math.PI;
    const modR = Math.hypot(res[0], res[1]), argR = Math.atan2(res[1], res[0]) * 180 / Math.PI;
    const color = state.view === 'product' ? 'violet' : 'green';
    chips.innerHTML = `<span class="chip coral">z = ${cxText(z[0], z[1])}</span><span class="chip blue">w = ${cxText(w[0], w[1])}</span><span class="chip ${color}">${state.view === 'product' ? 'z·w' : 'z/w'} = ${cxText(res[0], res[1])}</span>`;
    let formula = '';
    if (state.view === 'product') {
      formula = `(${cxText(z[0], z[1])})·(${cxText(w[0], w[1])}) = ${cxText(res[0], res[1])} &nbsp;·&nbsp; |z·w| = ${fmt(modZ, 2)}·${fmt(modW, 2)} = ${fmt(modR, 2)} &nbsp;·&nbsp; arg(z·w) = ${fmt(argZ, 1)}° + ${fmt(argW, 1)}° = ${fmt(argR, 1)}°`;
    } else {
      const den = modW * modW;
      formula = `(${cxText(z[0], z[1])}) ÷ (${cxText(w[0], w[1])}) = (${cxText(z[0], z[1])})·(${cxText(w[0], -w[1])}) / ${fmt(den, 2)} = ${cxText(res[0], res[1])} &nbsp;·&nbsp; |z/w| = ${fmt(modR, 2)}, arg = ${fmt(argR, 1)}°`;
    }
    live.innerHTML = `<div class="cx-live-box"><span class="mini-label">${state.view === 'product' ? 'LIVE PRODUCT' : 'LIVE QUOTIENT'}</span><div class="cx-live-formula">${formula}</div></div>`;
    root.querySelector('#cx-fact-mod').textContent = fmt(modZ, 2);
    root.querySelector('#cx-fact-arg').textContent = `${fmt(argZ, 1)}°`;
    root.querySelector('#cx-fact-polar').innerHTML = polarHTML(z[0], z[1]);
    void s;
  }

  // ---- dragging ----
  function updateDrag(e) {
    const p = toWorld(e);
    if (!p) return;
    const snapped = [Math.round(p[0] * 2) / 2, Math.round(p[1] * 2) / 2];
    const [x, y] = clampWorld(snapped[0], snapped[1]);
    if (drag === 'z') {
      state.z = [x, y];
    } else if (drag === 'w') {
      if (Math.abs(x) < 0.25 && Math.abs(y) < 0.25) return; // w must stay non-zero
      state.w = [x, y];
    }
    renderStage();
  }
  svg.addEventListener('pointerdown', (e) => {
    const p = toWorld(e);
    if (!p) return;
    const handles = [{ key: 'z', x: state.z[0], y: state.z[1] }];
    if (state.view !== 'function') handles.push({ key: 'w', x: state.w[0], y: state.w[1] });
    let best = null, bestD = 1.05;
    for (const h of handles) {
      const d = Math.hypot(p[0] - h.x, p[1] - h.y);
      if (d < bestD) { bestD = d; best = h.key; }
    }
    if (!best) return;
    drag = best;
    try { svg.setPointerCapture(e.pointerId); } catch { /* ignore */ }
    e.preventDefault();
    updateDrag(e);
  });
  svg.addEventListener('pointermove', (e) => { if (drag) { e.preventDefault(); updateDrag(e); } });
  const endDrag = () => { if (drag) { drag = null; renderStage(); } };
  svg.addEventListener('pointerup', endDrag);
  svg.addEventListener('pointercancel', endDrag);
  svg.addEventListener('lostpointercapture', endDrag);

  // ---- controls ----
  root.querySelectorAll('#cx-cats .lab-cat').forEach((btn) => btn.addEventListener('click', () => {
    category = btn.dataset.cat;
    root.querySelectorAll('#cx-cats .lab-cat').forEach((b) => b.classList.toggle('is-active', b === btn));
    drill.setTasks(TASKS[category]);
  }));
  root.querySelector('#cx-view').addEventListener('click', (e) => {
    const b = e.target.closest('[data-view]');
    if (!b) return;
    state.view = b.dataset.view;
    syncControls();
    renderStage();
  });
  root.querySelector('#cx-fns').addEventListener('click', (e) => {
    const b = e.target.closest('[data-fn]');
    if (!b) return;
    state.fn = b.dataset.fn;
    syncControls();
    renderStage();
  });
  root.querySelector('#cx-presets').addEventListener('click', (e) => {
    const b = e.target.closest('[data-preset]');
    if (!b) return;
    const key = b.dataset.preset;
    if (key === 'rotate') { state.view = 'product'; state.z = [2, 1]; state.w = [0, 1]; }
    else if (key === 'square') { state.view = 'product'; state.z = [1, 1]; state.w = [1, 1]; }
    else if (key === 'divide') { state.view = 'quotient'; state.z = [3, 2]; state.w = [0, 1]; }
    else if (key === 'reset') { state.view = 'product'; state.z = [2, 1]; state.w = [1, 2]; state.fn = 'z2'; }
    syncControls();
    renderStage();
  });

  root.querySelector('[data-lab-anim="phasor-euler"]')?.addEventListener('toggle', () => {
    if (animMounted || destroyed) return;
    animMounted = true;
    try {
      animCleanup = mountAnimation('phasor-euler', root.querySelector('#phasor-euler-host'));
    } catch (err) {
      console.warn('phasor-euler animation failed', err);
      root.querySelector('#phasor-euler-host').innerHTML = '<div class="calc-anim-fallback">Animation unavailable.</div>';
    }
  });
  root.querySelector('#lab-back').addEventListener('click', () => ctx.navigate('labs'));
  const onKey = (e) => {
    if (destroyed) return;
    if (e.key === 'Escape' && !document.querySelector('.modal-overlay')) ctx.navigate('labs');
  };
  window.addEventListener('keydown', onKey);

  drill.setTasks(TASKS[category]);
  syncControls();
  renderStage();

  return () => {
    destroyed = true;
    window.removeEventListener('keydown', onKey);
    drill.destroy();
    if (typeof animCleanup === 'function') animCleanup();
  };
}
