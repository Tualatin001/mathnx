/**
 * Linear Algebra Lab — live 2×2 linear-map workbench: transformed grid,
 * unit-square area, determinant/trace, eigenvalues and eigen-directions update
 * as you drag the four entries. Drills cover determinants, eigenvectors,
 * inverses, systems and matrix powers.
 */
import { icon } from '../icons.js';
import { labHeader, fmt } from './shared.js';
import { DrillRunner } from './drill.js';

const PRESETS = {
  symmetric: { a: 1.5, b: 1, c: 1, d: 1.5, name: 'Symmetric stretch' },
  rotation: { a: 0, b: -1, c: 1, d: 0, name: 'Rotate 90°' },
  shear: { a: 1, b: 1, c: 0, d: 1, name: 'Horizontal shear' },
  stretch: { a: 2, b: 0, c: 0, d: 0.5, name: 'Axis stretch' },
  reflect: { a: 0, b: 1, c: 1, d: 0, name: 'Reflect y = x' },
  fibonacci: { a: 1, b: 1, c: 1, d: 0, name: 'Fibonacci matrix' },
  collapse: { a: 1, b: 0.5, c: 2, d: 1, name: 'Collapse (det 0)' },
};

const LA_TASKS = {
  determinants: [
    {
      category: 'DETERMINANT', prompt: '<p>Compute the determinant of <span class="tex">A = [[2, 1], [3, 4]]</span>.</p>', type: 'numeric',
      fields: [{ label: 'det A' }], answer: [5], display: '5',
      visual: { a: 2, b: 1, c: 3, d: 4 },
      hint: 'det [[a,b],[c,d]] = ad − bc = 2·4 − 1·3.',
      solution: 'det A = (2)(4) − (1)(3) = 8 − 3 = 5.', explain: 'The determinant is the signed area scale factor; det = 5 means area is stretched by 5.',
    },
    {
      category: 'DETERMINANT', prompt: '<p>Compute <span class="tex">det [[4, −2], [3, 1]]</span>.</p>', type: 'numeric',
      fields: [{ label: 'det' }], answer: [10], display: '10',
      visual: { a: 4, b: -2, c: 3, d: 1 },
      hint: 'ad − bc = 4·1 − (−2)·3. Watch the sign of the second product.',
      solution: 'det = (4)(1) − (−2)(3) = 4 + 6 = 10.', explain: 'Subtracting a negative product adds: ad − bc = 4 − (−6) = 10.',
    },
    {
      category: 'DETERMINANT', prompt: '<p>Find the determinant of the 3×3 matrix <span class="tex">[[2, 0, 1], [0, 3, 0], [1, 0, 4]]</span>.</p>', type: 'numeric',
      fields: [{ label: 'det' }], answer: [21], display: '21',
      hint: 'Expand along the second row — two zeros make it a single cofactor.',
      solution: 'Along row 2: 3 · det[[2,1],[1,4]] = 3(8 − 1) = 21.', explain: 'Expand along a row or column with the most zeros.',
    },
    {
      category: 'DETERMINANT', prompt: '<p>A 2×2 matrix A has <span class="tex">det A = 4</span>. What is <span class="tex">det(2A)</span>?</p>', type: 'numeric',
      fields: [{ label: 'det(2A)' }], answer: [16], display: '16',
      hint: 'Scaling a 2×2 matrix by 2 scales the area (determinant) by 2² = 4.',
      solution: 'In dimension n, det(cA) = cⁿ det A. Here n = 2, so det(2A) = 2² · 4 = 16.', explain: 'Each dimension is scaled by the factor, so det scales by cⁿ.',
    },
    {
      category: 'DETERMINANT', prompt: '<p>For which value of k is <span class="tex">[[2, k], [6, 4]]</span> singular (det = 0)?</p>', type: 'numeric',
      fields: [{ label: 'k' }], answer: [4 / 3], display: '4/3',
      visual: { a: 2, b: 4 / 3, c: 6, d: 4 },
      hint: 'Set ad − bc = 0: 2·4 − k·6 = 0.',
      solution: '2·4 − 6k = 0 ⇒ 8 = 6k ⇒ k = 4/3. Then the columns are parallel and the plane collapses to a line.', explain: 'Singular ⇔ determinant 0 ⇔ linearly dependent columns.',
    },
    {
      category: 'DETERMINANT', prompt: '<p>What is the area of the parallelogram spanned by <span class="tex">(3, 1)</span> and <span class="tex">(1, 2)</span>?</p>', type: 'numeric',
      fields: [{ label: 'area' }], answer: [5], display: '5',
      visual: { a: 3, b: 1, c: 1, d: 2 },
      hint: 'The area equals |det [[3, 1], [1, 2]]| = |3·2 − 1·1|.',
      solution: '|det| = |(3)(2) − (1)(1)| = 5.', explain: 'The absolute determinant gives the area of the image of the unit square.',
    },
    {
      category: 'DETERMINANT', prompt: '<p>Which statement is true about a 2×2 matrix with determinant 0?</p>', type: 'choice',
      options: ['It collapses the plane onto a line or point', 'It is always the zero matrix', 'It rotates the plane by 90°', 'It preserves all areas'], correct: 0,
      visual: { a: 1, b: 0.5, c: 2, d: 1 },
      hint: 'A zero determinant means the columns are linearly dependent, so the image has dimension at most 1.',
      solution: 'det A = 0 ⇔ A is not invertible ⇔ the image of the plane has dimension 0 or 1 (a line or the origin).', explain: 'Area collapse: unit square maps to zero area.',
    },
    {
      category: 'DETERMINANT', prompt: '<p>If <span class="tex">det A = 5</span>, what is <span class="tex">det(A⁻¹)</span>?</p>', type: 'numeric',
      fields: [{ label: 'det(A⁻¹)' }], answer: [0.2], display: '1/5',
      hint: 'A A⁻¹ = I, and det(AB) = det A · det B.',
      solution: 'det A · det(A⁻¹) = det I = 1, so det(A⁻¹) = 1/5 = 0.2.', explain: 'The inverse map undoes the area scaling.',
    },
  ],
  eigen: [
    {
      category: 'EIGENVALUES', prompt: '<p>For <span class="tex">A = [[4, 1], [2, 3]]</span>, find the sum of the eigenvalues <span class="tex">λ₁ + λ₂</span>.</p>', type: 'numeric',
      fields: [{ label: 'λ₁ + λ₂' }], answer: [7], display: '7',
      visual: { a: 4, b: 1, c: 2, d: 3 },
      hint: 'The sum of eigenvalues equals the trace a + d.',
      solution: 'tr A = 4 + 3 = 7, so λ₁ + λ₂ = 7.', explain: 'Trace = sum of eigenvalues; determinant = product.',
    },
    {
      category: 'EIGENVALUES', prompt: '<p>For <span class="tex">A = [[4, 1], [2, 3]]</span>, find the product of the eigenvalues <span class="tex">λ₁λ₂</span>.</p>', type: 'numeric',
      fields: [{ label: 'λ₁λ₂' }], answer: [10], display: '10',
      visual: { a: 4, b: 1, c: 2, d: 3 },
      hint: 'The product of eigenvalues equals det A = 4·3 − 1·2.',
      solution: 'det A = 12 − 2 = 10, so λ₁λ₂ = 10.', explain: 'The constant term of λ² − (tr A)λ + det A is the product.',
    },
    {
      category: 'EIGENVECTORS', prompt: '<p>Which vector is an eigenvector of <span class="tex">A = [[3, 1], [0, 2]]</span>?</p>', type: 'choice',
      options: ['(1, 0), eigenvalue 3', '(0, 1), eigenvalue 3', '(1, 1), eigenvalue 2', '(2, 1), eigenvalue 1'], correct: 0,
      visual: { a: 3, b: 1, c: 0, d: 2 },
      hint: 'For an upper-triangular matrix the eigenvalues are the diagonal entries; solve (A − λI)v = 0.',
      solution: 'λ = 3: (A − 3I) = [[0,1],[0,−1]] gives y = 0, so (1,0) is an eigenvector with eigenvalue 3.', explain: 'Diagonal entries of a triangular matrix are eigenvalues; check which direction is unchanged.',
    },
    {
      category: 'EIGENVALUES', prompt: '<p>For a symmetric matrix <span class="tex">A = [[5, 2], [2, 5]]</span>, what is the larger eigenvalue?</p>', type: 'numeric',
      fields: [{ label: 'larger λ' }], answer: [7], display: '7',
      visual: { a: 5, b: 2, c: 2, d: 5 },
      hint: 'For [[a,b],[b,a]], the eigenvectors (1,1) and (1,−1) have eigenvalues a + b and a − b.',
      solution: 'A(1,1) = (7,7) = 7(1,1), and A(1,−1) = (3,−3) = 3(1,−1). The larger eigenvalue is 7.', explain: 'Symmetric matrices have real eigenvalues; the (1,1) direction adds the off-diagonal entries.',
    },
    {
      category: 'EIGENVALUES', prompt: '<p>The rotation matrix <span class="tex">R = [[0, −1], [1, 0]]</span> has eigenvalues…</p>', type: 'choice',
      options: ['±i (complex, no real eigenvectors)', '±1', '0 and 1', '2 and 1/2'], correct: 0,
      visual: { a: 0, b: -1, c: 1, d: 0 },
      hint: 'Solve λ² − (tr R)λ + det R = λ² + 1 = 0.',
      solution: 'tr R = 0 and det R = 1, so λ² + 1 = 0 and λ = ±i. A 90° rotation leaves no nonzero real direction fixed.', explain: 'Complex eigenvalues signal rotation; the discriminant tr² − 4 det is negative.',
    },
    {
      category: 'EIGENVALUES', prompt: '<p>If <span class="tex">A = [[2, 0], [5, 3]]</span>, what is its smaller eigenvalue?</p>', type: 'numeric',
      fields: [{ label: 'λ' }], answer: [2], display: '2',
      visual: { a: 2, b: 0, c: 5, d: 3 },
      hint: 'A is lower triangular: the eigenvalues are the diagonal entries 2 and 3.',
      solution: 'The characteristic polynomial is (2 − λ)(3 − λ), so the eigenvalues are 2 and 3; the smaller is 2.', explain: 'Triangular matrices reveal their eigenvalues on the diagonal.',
    },
    {
      category: 'EIGENVALUES', prompt: '<p>For <span class="tex">A = [[1, 2], [2, 1]]</span>, compute <span class="tex">λ₁² + λ₂²</span>.</p>', type: 'numeric',
      fields: [{ label: 'λ₁² + λ₂²' }], answer: [10], display: '10',
      visual: { a: 1, b: 2, c: 2, d: 1 },
      hint: 'Use λ₁² + λ₂² = (λ₁ + λ₂)² − 2λ₁λ₂ = (tr A)² − 2 det A.',
      solution: 'tr A = 2, det A = 1 − 4 = −3. Then λ₁² + λ₂² = 2² − 2(−3) = 4 + 6 = 10 (indeed λ = 3, −1).', explain: 'Symmetric sums of eigenvalues come from trace and determinant.',
    },
    {
      category: 'EIGENVECTORS', prompt: '<p>A matrix has eigenvalues 2 and 5. What is the trace of <span class="tex">A²</span>?</p>', type: 'numeric',
      fields: [{ label: 'tr(A²)' }], answer: [29], display: '29',
      hint: 'The eigenvalues of A² are the squares of the eigenvalues of A.',
      solution: 'Eigenvalues of A² are 2² = 4 and 5² = 25; the trace is their sum 29.', explain: 'Polynomials in A apply to every eigenvalue.',
    },
  ],
  systems: [
    {
      category: 'SYSTEMS', prompt: '<p>Solve <span class="tex">2x + y = 7</span>, <span class="tex">x − y = 2</span>. Find x.</p>', type: 'numeric',
      fields: [{ label: 'x' }], answer: [3], display: '3',
      visual: { a: 2, b: 1, c: 1, d: -1 },
      hint: 'Add the two equations to eliminate y: 3x = 9.',
      solution: 'Adding: (2x + y) + (x − y) = 9 ⇒ 3x = 9 ⇒ x = 3 (and y = 1).', explain: 'Elimination combines equations to remove a variable.',
    },
    {
      category: 'SYSTEMS', prompt: '<p>For <span class="tex">A = [[4, 3], [2, 1]]</span>, find the top-left entry of <span class="tex">A⁻¹</span>.</p>', type: 'numeric',
      fields: [{ label: 'entry' }], answer: [-0.5], display: '−1/2',
      visual: { a: 4, b: 3, c: 2, d: 1 },
      hint: 'det A = 4·1 − 3·2 = −2; A⁻¹ = (1/det)[[d, −b], [−c, a]].',
      solution: 'det A = −2, so A⁻¹ = (−1/2)[[1, −3], [−2, 4]] = [[−1/2, 3/2], [1, −2]]. Top-left = −1/2.', explain: 'Swap diagonal entries, negate off-diagonal, divide by determinant.',
    },
    {
      category: 'SYSTEMS', prompt: '<p>Compute the first component of <span class="tex">[[3, −1], [2, 4]] (5, −2)</span>.</p>', type: 'numeric',
      fields: [{ label: 'first component' }], answer: [17], display: '17',
      visual: { a: 3, b: -1, c: 2, d: 4 },
      hint: 'Dot the first row (3, −1) with the vector (5, −2).',
      solution: '3·5 + (−1)(−2) = 15 + 2 = 17.', explain: 'Each component of Av is the dot product of a row of A with v.',
    },
    {
      category: 'SYSTEMS', prompt: '<p>The system <span class="tex">2x + 3y = 6</span>, <span class="tex">4x + 6y = 12</span> has…</p>', type: 'choice',
      options: ['infinitely many solutions', 'exactly one solution', 'no solutions', 'exactly two solutions'], correct: 0,
      visual: { a: 2, b: 3, c: 4, d: 6 },
      hint: 'The second equation is twice the first; the rows are dependent.',
      solution: 'The second equation is 2 × the first, so both describe the same line. There are infinitely many solutions (det = 2·6 − 3·4 = 0).', explain: 'Dependent equations = same line; det = 0 with consistency gives infinitely many solutions.',
    },
    {
      category: 'SYSTEMS', prompt: '<p>A 2×2 matrix has <span class="tex">det A = 0</span>. What is its rank?</p>', type: 'choice',
      options: ['0 or 1', 'always 2', 'always 1', 'always 0'], correct: 0,
      visual: { a: 1, b: 0.5, c: 2, d: 1 },
      hint: 'A singular 2×2 matrix has linearly dependent columns; the image has dimension at most 1.',
      solution: 'det A = 0 means A is not invertible. Rank is the dimension of the image: either 1 (one independent column) or 0 (zero matrix).', explain: 'Rank + nullity = 2; a zero determinant forces nullity ≥ 1.',
    },
    {
      category: 'SYSTEMS', prompt: '<p>Find the determinant of <span class="tex">A = [[1, 2], [3, 4]]</span> after adding 2×row 1 to row 2.</p>', type: 'numeric',
      fields: [{ label: 'det after row op' }], answer: [-2], display: '−2',
      visual: { a: 1, b: 2, c: 5, d: 8 },
      hint: 'Adding a multiple of one row to another does not change the determinant.',
      solution: 'det [[1,2],[3,4]] = 4 − 6 = −2. The row operation produces [[1,2],[5,8]], whose determinant is 8 − 10 = −2 — unchanged.', explain: 'Row replacement is a determinant-preserving operation.',
    },
  ],
};

const FORMULAS = [
  'A = [[a, b], [c, d]]',
  'det A = ad − bc = area scale (signed)',
  'tr A = a + d = λ₁ + λ₂;  det A = λ₁λ₂',
  'char. poly: λ² − (tr A)λ + det A = 0',
  'λ = (tr A ± √(tr² − 4 det A)) / 2',
  'A⁻¹ = (1/det A) [[d, −b], [−c, a]]',
  'det(AB) = det A · det B;  det(2A) = 2² det A (2×2)',
  'singular ⇔ det A = 0 ⇔ columns dependent',
];

let laSvgSeq = 0;

export function mountLinearAlgebraLab(root, ctx, lab) {
  let destroyed = false;
  let category = 'determinants';
  const state = { a: 1.5, b: 1, c: 1, d: 1.5 };

  root.innerHTML = `
    <div class="view lab-view la-lab" style="--lc:${lab.color}">
      ${labHeader(lab)}
      <div class="lab-layout">
        <section class="lab-panel">
          <div class="lab-cats" id="la-cats" role="tablist">
            <button type="button" class="lab-cat is-active" data-cat="determinants">Determinants</button>
            <button type="button" class="lab-cat" data-cat="eigen">Eigenvectors</button>
            <button type="button" class="lab-cat" data-cat="systems">Systems &amp; inverses</button>
          </div>
          <div id="la-drill"></div>
          <div class="lab-formula-card">
            <div class="eyebrow">LINEAR ALGEBRA FORMULA SHEET</div>
            <div class="lab-formula-grid la-formula-grid">
              ${FORMULAS.map((f) => `<span>${f}</span>`).join('')}
            </div>
          </div>
        </section>
        <section class="lab-stage">
          <div class="lab-stage-head">
            <div><div class="eyebrow">2×2 LINEAR MAP · LIVE WORKBENCH</div><h3>Drag the entries. Watch the plane respond.</h3></div>
            <div class="stage-chips" id="la-readout"></div>
          </div>
          <div class="lab-canvas-wrap"><svg id="la-svg" viewBox="0 0 760 470" role="img" aria-label="Interactive 2 by 2 linear transformation with transformed grid, unit square and eigenvectors"></svg></div>
          <div class="lab-controls la-controls">
            <div class="la-slider-grid">
              <label class="lab-slider-row"><span class="lab-control-label">a (top-left) <b id="la-val-a">1.5</b></span><input type="range" id="la-a" min="-2.5" max="2.5" step="0.1" value="1.5"></label>
              <label class="lab-slider-row"><span class="lab-control-label">b (top-right) <b id="la-val-b">1.0</b></span><input type="range" id="la-b" min="-2.5" max="2.5" step="0.1" value="1"></label>
              <label class="lab-slider-row"><span class="lab-control-label">c (bottom-left) <b id="la-val-c">1.0</b></span><input type="range" id="la-c" min="-2.5" max="2.5" step="0.1" value="1"></label>
              <label class="lab-slider-row"><span class="lab-control-label">d (bottom-right) <b id="la-val-d">1.5</b></span><input type="range" id="la-d" min="-2.5" max="2.5" step="0.1" value="1.5"></label>
            </div>
            <div class="la-preset-row" id="la-presets">
              ${Object.entries(PRESETS).map(([id, p]) => `<button type="button" class="chip-btn" data-la-preset="${id}">${p.name}</button>`).join('')}
            </div>
          </div>
          <div class="lab-facts-row la-facts-row">
            <div class="lab-fact"><span class="fact-k">Determinant</span><strong id="la-fact-det">—</strong><small>signed area scale · det = ad − bc</small></div>
            <div class="lab-fact"><span class="fact-k">Trace</span><strong id="la-fact-trace">—</strong><small>sum of eigenvalues · a + d</small></div>
            <div class="lab-fact"><span class="fact-k">Eigenvalues</span><strong id="la-fact-eig">—</strong><small>roots of λ² − tr·λ + det = 0</small></div>
            <div class="lab-fact"><span class="fact-k">Behaviour</span><strong id="la-fact-type">—</strong><small>what the map does to the plane</small></div>
          </div>
        </section>
      </div>
    </div>`;

  const svg = root.querySelector('#la-svg');
  const drillEl = root.querySelector('#la-drill');
  const drill = new DrillRunner(drillEl, {
    mode: 'lab:linearalgebra',
    accent: lab.color,
    onVisual: (task, info) => {
      if (info.stage === 'new' && task.visual) {
        state.a = task.visual.a; state.b = task.visual.b; state.c = task.visual.c; state.d = task.visual.d;
        syncControls(); renderMap();
      }
    },
  });

  function syncControls() {
    root.querySelector('#la-a').value = String(state.a);
    root.querySelector('#la-b').value = String(state.b);
    root.querySelector('#la-c').value = String(state.c);
    root.querySelector('#la-d').value = String(state.d);
    root.querySelector('#la-val-a').textContent = fmt(state.a, 1);
    root.querySelector('#la-val-b').textContent = fmt(state.b, 1);
    root.querySelector('#la-val-c').textContent = fmt(state.c, 1);
    root.querySelector('#la-val-d').textContent = fmt(state.d, 1);
  }

  function eigenInfo() {
    const { a, b, c, d } = state;
    const tr = a + d, det = a * d - b * c;
    const disc = tr * tr - 4 * det;
    if (disc > 1e-7) {
      const r = Math.sqrt(disc);
      const l1 = (tr + r) / 2, l2 = (tr - r) / 2;
      return { kind: 'real', tr, det, disc, l1, l2, rows: [[l1, vecFor(l1, a, b, c, d)], [l2, vecFor(l2, a, b, c, d)]] };
    }
    if (Math.abs(disc) <= 1e-7) {
      const l = tr / 2;
      return { kind: 'repeated', tr, det, disc, l1: l, l2: l, rows: [[l, vecFor(l, a, b, c, d)]] };
    }
    const re = tr / 2, im = Math.sqrt(-disc) / 2;
    return { kind: 'complex', tr, det, disc, re, im, rows: [] };
  }

  function vecFor(lambda, a, b, c, d) {
    if (Math.abs(b) > 1e-6) return [b, lambda - a];
    if (Math.abs(c) > 1e-6) return [lambda - d, c];
    if (Math.abs(a - d) < 1e-6) return [1, 0];
    return a > d ? [1, 0] : [0, 1];
  }

  function renderMap() {
    const { a, b, c, d } = state;
    const W = 760, H = 470, cx = 380, cy = 235, scale = 52;
    const X = (x) => cx + x * scale;
    const Y = (y) => cy - y * scale;
    const P = (x, y) => `${X(x).toFixed(1)} ${Y(y).toFixed(1)}`;
    const eig = eigenInfo();
    const accent = lab.color;
    const uid = ++laSvgSeq;
    const clipId = `la-clip-${uid}`, coralId = `la-arrow-coral-${uid}`, greenId = `la-arrow-green-${uid}`;
    let g = '';
    g += `<defs><clipPath id="${clipId}"><rect x="12" y="12" width="736" height="446" rx="20"/></clipPath>
      <marker id="${coralId}" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" fill="#FF6B4A"/></marker>
      <marker id="${greenId}" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" fill="#0E9E7B"/></marker></defs>`;
    g += `<rect x="12" y="12" width="736" height="446" rx="20" class="lab-svg-panel"/>`;
    g += `<g clip-path="url(#${clipId})">`;
    // transformed lattice lines
    for (let k = -5; k <= 5; k++) {
      // image of vertical line x=k: endpoints (k,-5) and (k,5)
      const vx1 = a * k + b * -5, vy1 = c * k + d * -5;
      const vx2 = a * k + b * 5, vy2 = c * k + d * 5;
      g += `<line x1="${X(vx1).toFixed(1)}" y1="${Y(vy1).toFixed(1)}" x2="${X(vx2).toFixed(1)}" y2="${Y(vy2).toFixed(1)}" class="la-grid-line ${k === 0 ? 'is-axis' : ''}"/>`;
      // image of horizontal line y=k: endpoints (-5,k) and (5,k)
      const hx1 = a * -5 + b * k, hy1 = c * -5 + d * k;
      const hx2 = a * 5 + b * k, hy2 = c * 5 + d * k;
      g += `<line x1="${X(hx1).toFixed(1)}" y1="${Y(hy1).toFixed(1)}" x2="${X(hx2).toFixed(1)}" y2="${Y(hy2).toFixed(1)}" class="la-grid-line ${k === 0 ? 'is-axis' : ''}"/>`;
    }
    // original faint axes
    g += `<line x1="${X(-7)}" y1="${Y(0)}" x2="${X(7)}" y2="${Y(0)}" class="la-orig-axis"/><line x1="${X(0)}" y1="${Y(-5)}" x2="${X(0)}" y2="${Y(5)}" class="la-orig-axis"/>`;
    // unit square image
    const sq = [P(0, 0), P(a, c), P(a + b, c + d), P(b, d)].join(' ');
    g += `<polygon points="${sq}" fill="${accent}" fill-opacity="0.18" stroke="${accent}" stroke-width="2.4" stroke-linejoin="round"/>`;
    // eigenlines (behind basis vectors maybe)
    if (eig.kind !== 'complex') {
      const drawnDirs = [];
      eig.rows.forEach(([lam, v], i) => {
        const len = Math.hypot(v[0], v[1]);
        if (len < 1e-6) return;
        const ux = v[0] / len, uy = v[1] / len;
        // avoid duplicate line for repeated eigenvalue
        if (drawnDirs.some(([dx, dy]) => Math.abs(dx * ux + dy * uy) > 0.999)) return;
        drawnDirs.push([ux, uy]);
        const T = 6.5;
        g += `<line x1="${P(ux * -T, uy * -T).split(' ')[0]}" y1="${P(ux * -T, uy * -T).split(' ')[1]}" x2="${P(ux * T, uy * T).split(' ')[0]}" y2="${P(ux * T, uy * T).split(' ')[1]}" class="la-eigenline"/>`;
        const lx = ux * 4.2, ly = uy * 4.2;
        const tx = Math.min(W - 92, Math.max(18, X(lx)));
        const ty = Math.min(H - 22, Math.max(30, Y(ly)));
        g += `<circle cx="${X(lx * 0.62).toFixed(1)}" cy="${Y(ly * 0.62).toFixed(1)}" r="4.5" fill="#855CF8"/>`;
        g += `<text x="${(tx + 9).toFixed(1)}" y="${(ty - 8).toFixed(1)}" class="la-eigen-label">λ${eig.rows.length > 1 ? (i === 0 ? '₁' : '₂') : ''} = ${fmt(lam, 2)}</text>`;
      });
    }
    // basis vectors
    const ox = X(0), oy = Y(0);
    g += `<line x1="${ox}" y1="${oy}" x2="${X(a).toFixed(1)}" y2="${Y(c).toFixed(1)}" stroke="#FF6B4A" stroke-width="3.2" stroke-linecap="round" marker-end="url(#${coralId})"/>`;
    g += `<line x1="${ox}" y1="${oy}" x2="${X(b).toFixed(1)}" y2="${Y(d).toFixed(1)}" stroke="#0E9E7B" stroke-width="3.2" stroke-linecap="round" marker-end="url(#${greenId})"/>`;
    g += `<circle cx="${ox}" cy="${oy}" r="5" fill="var(--ink)"/>`;
    // labels
    g += `<text x="${X(a * 0.55 + 0.15).toFixed(1)}" y="${Y(c * 0.55 + 0.28).toFixed(1)}" class="la-vec-label" style="fill:#FF6B4A">Ae₁ = (${fmt(a, 1)}, ${fmt(c, 1)})</text>`;
    g += `<text x="${X(b * 0.55 - 0.2).toFixed(1)}" y="${Y(d * 0.55 - 0.35).toFixed(1)}" class="la-vec-label" style="fill:#0E9E7B">Ae₂ = (${fmt(b, 1)}, ${fmt(d, 1)})</text>`;
    if (eig.kind === 'complex') {
      g += `<text x="${cx}" y="${H - 28}" text-anchor="middle" class="la-complex-note">No real eigen-directions · complex conjugate eigenvalues ${fmt(eig.re, 2)} ± ${fmt(eig.im, 2)}i</text>`;
    }
    g += `</g>`;
    svg.innerHTML = g;

    renderReadouts(eig);
  }

  function renderReadouts(eig) {
    const { a, b, c, d } = state;
    const det = eig.det, tr = eig.tr;
    const detText = fmt(det, 2);
    const eigText = eig.kind === 'real'
      ? `λ = ${fmt(eig.l1, 2)}, ${fmt(eig.l2, 2)}`
      : eig.kind === 'repeated'
        ? `λ = ${fmt(eig.l1, 2)} (repeated)`
        : `${fmt(eig.re, 2)} ± ${fmt(eig.im, 2)}i`;
    let type = 'Invertible map';
    if (Math.abs(det) < 1e-6) type = 'Singular · collapses area';
    else if (Math.abs(det - 1) < 1e-6 && eig.kind !== 'real') type = 'Area-preserving rotation';
    else if (Math.abs(det - 1) < 1e-6) type = 'Area-preserving';
    else if (Math.abs(det + 1) < 1e-6) type = 'Area-preserving reflection';
    else if (eig.kind === 'complex') type = det > 0 ? (Math.abs(det - 1) < 0.05 ? 'Rotation' : 'Rotation + scale') : 'Rotation + reflection';
    else if (eig.kind === 'repeated') type = 'Repeated eigenvalue';
    else if (eig.l1 * eig.l2 < 0) type = 'Saddle · flips orientation';
    else if (det < 0) type = 'Flips orientation';
    else type = 'Stretch / squash';

    root.querySelector('#la-readout').innerHTML = `
      <span class="chip coral">det = ${detText}</span>
      <span class="chip blue">tr = ${fmt(tr, 2)}</span>
      <span class="chip violet">${eigText}</span>`;
    root.querySelector('#la-fact-det').textContent = detText;
    root.querySelector('#la-fact-trace').textContent = fmt(tr, 2);
    root.querySelector('#la-fact-eig').textContent = eigText;
    root.querySelector('#la-fact-type').textContent = type;
  }

  function applyPreset(id) {
    const p = PRESETS[id];
    if (!p) return;
    state.a = p.a; state.b = p.b; state.c = p.c; state.d = p.d;
    syncControls();
    renderMap();
  }

  root.querySelectorAll('#la-cats .lab-cat').forEach((btn) => btn.addEventListener('click', () => {
    category = btn.dataset.cat;
    root.querySelectorAll('#la-cats .lab-cat').forEach((b) => b.classList.toggle('is-active', b === btn));
    drill.setTasks(LA_TASKS[category]);
  }));
  ['a', 'b', 'c', 'd'].forEach((key) => {
    root.querySelector(`#la-${key}`).addEventListener('input', (e) => {
      state[key] = Number(e.target.value);
      syncControls();
      renderMap();
    });
  });
  root.querySelector('#la-presets').addEventListener('click', (e) => {
    const btn = e.target.closest('[data-la-preset]');
    if (btn) applyPreset(btn.dataset.laPreset);
  });

  root.querySelector('#lab-back').addEventListener('click', () => ctx.navigate('labs'));
  const onKey = (e) => {
    if (destroyed) return;
    if (e.key === 'Escape' && !document.querySelector('.modal-overlay')) ctx.navigate('labs');
  };
  window.addEventListener('keydown', onKey);

  drill.setTasks(LA_TASKS[category]);
  syncControls();
  renderMap();

  return () => {
    destroyed = true;
    window.removeEventListener('keydown', onKey);
    drill.destroy();
  };
}
