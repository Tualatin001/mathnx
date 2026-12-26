/**
 * Quaternion Lab — live 3D rotation stage (q v q*), algebra table for
 * add/subtract/multiply/conjugate, drills and the bigger picture: n-dimensional
 * complex numbers, use-cases and beautiful facts.
 */
import { icon } from '../icons.js';
import { labHeader, fmt, clamp } from './shared.js';
import { DrillRunner } from './drill.js';

const NAMES = ['', 'i', 'j', 'k'];

function quatText(q) {
  let out = '';
  q.forEach((c, i) => {
    const r = Math.abs(c) < 1e-9 ? 0 : Math.round(c * 1000) / 1000;
    if (!r) return;
    const abs = Math.abs(r);
    const body = i === 0 ? fmt(abs, 2) : (Math.abs(abs - 1) < 1e-9 ? NAMES[i] : `${fmt(abs, 2)}${NAMES[i]}`);
    if (!out) out = (r < 0 ? '−' : '') + body;
    else out += (r < 0 ? ' − ' : ' + ') + body;
  });
  return out || '0';
}
function qmul(a, b) {
  return [
    a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
    a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
    a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
    a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
  ];
}
function qconj(q) { return [q[0], -q[1], -q[2], -q[3]]; }
function qnorm(q) { return Math.hypot(q[0], q[1], q[2], q[3]); }
function qrot(q, v) {
  const p = [0, v[0], v[1], v[2]];
  const r = qmul(qmul(q, p), qconj(q));
  return [r[1], r[2], r[3]];
}
function fmtVec3(v) { return `(${fmt(v[0], 2)}, ${fmt(v[1], 2)}, ${fmt(v[2], 2)})`; }

// ===========================================================================
// Drills
// ===========================================================================
const F4 = [{ label: 'real part' }, { label: 'i part' }, { label: 'j part' }, { label: 'k part' }];
const F3 = [{ label: 'x' }, { label: 'y' }, { label: 'z' }];

const TASKS = {
  addsub: [
    { category: 'ADD & SUBTRACT', prompt: '<p>Let <span class="tex">q = 1 + 2i + 3j + 4k</span> and <span class="tex">r = 5 + 6i + 7j + 8k</span>. Compute <span class="tex">q + r</span>.</p>', type: 'numeric', fields: F4, answer: [6, 8, 10, 12], display: '6 + 8i + 10j + 12k', hint: 'Add the 1, i, j and k components separately — vector addition in ℝ⁴.', solution: 'q + r = (1+5) + (2+6)i + (3+7)j + (4+8)k = 6 + 8i + 10j + 12k.' },
    { category: 'ADD & SUBTRACT', prompt: '<p>Let <span class="tex">q = 3 − i + 2j − 5k</span> and <span class="tex">r = −2 + 4i − j + 3k</span>. Compute <span class="tex">q + r</span>.</p>', type: 'numeric', fields: F4, answer: [1, 3, 1, -2], display: '1 + 3i + j − 2k', hint: 'Add matching components; watch signs: −5k + 3k = −2k.', solution: 'Real: 3 − 2 = 1; i: −1 + 4 = 3; j: 2 − 1 = 1; k: −5 + 3 = −2.' },
    { category: 'ADD & SUBTRACT', prompt: '<p>Let <span class="tex">q = 4 + 2i − 3j + k</span> and <span class="tex">r = 1 + 2i + 3j + 4k</span>. Compute <span class="tex">q − r</span>.</p>', type: 'numeric', fields: F4, answer: [3, 0, -6, -3], display: '3 − 6j − 3k', hint: 'Subtract each slot: q − r = q + (−r). The i parts cancel.', solution: 'q − r = (4−1) + (2−2)i + (−3−3)j + (1−4)k = 3 − 6j − 3k.' },
    { category: 'ADD & SUBTRACT', prompt: '<p>Compute <span class="tex">2q</span> for <span class="tex">q = 1 + 2i + 3j + 4k</span>.</p>', type: 'numeric', fields: F4, answer: [2, 4, 6, 8], display: '2 + 4i + 6j + 8k', hint: 'Multiply each of the four components by 2.', solution: '2q = 2 + 4i + 6j + 8k.' },
    { category: 'ADD & SUBTRACT', prompt: '<p>Which quaternion is the conjugate of <span class="tex">2 − 3i + j − 4k</span>?</p>', type: 'choice', options: ['<span class="tex">2 + 3i − j + 4k</span>', '<span class="tex">−2 + 3i − j + 4k</span>', '<span class="tex">2 + 3i + j − 4k</span>', '<span class="tex">2 − 3i − j + 4k</span>'], correct: 0, hint: 'Conjugate negates the i, j and k components but keeps the real part.', solution: 'q* = 2 + 3i − j + 4k. The real part stays 2.', explain: 'q·q* = |q|² = 4 + 9 + 1 + 16 = 30.' },
    { category: 'ADD & SUBTRACT', prompt: '<p>Let <span class="tex">q = 2 + i − j + 3k</span> and <span class="tex">r = 1 − i + 2j − k</span>. Compute <span class="tex">q − r</span>.</p>', type: 'numeric', fields: F4, answer: [1, 2, -3, 4], display: '1 + 2i − 3j + 4k', hint: 'Subtract slotwise: 1 − (−1) = 2 in the i slot; −1 − 2 = −3 in j.', solution: 'q − r = (2−1) + (1−(−1))i + (−1−2)j + (3−(−1))k = 1 + 2i − 3j + 4k.' },
  ],
  multiply: [
    { category: 'MULTIPLY', prompt: '<p>Compute the product <span class="tex">i · j</span> as a quaternion.</p>', type: 'numeric', fields: F4, answer: [0, 0, 0, 1], display: 'k', hint: 'The defining rule is ijk = −1, with i² = j² = k² = −1. Multiply ij by k: (ij)k = −1 → ij = ?', solution: 'By definition ij = k. Check: (ij)k = k² = −1 = ijk ✓', explain: 'Cyclic order i → j → k → i gives +1; anti-cyclic gives −1.' },
    { category: 'MULTIPLY', prompt: '<p>Compute the product <span class="tex">j · i</span>.</p>', type: 'numeric', fields: F4, answer: [0, 0, 0, -1], display: '−k', hint: 'Quaternion multiplication is not commutative: ji = −(ij).', solution: 'ji = −k because ij = k and ji = −ij.', explain: 'Order matters — a classic sign trap.' },
    { category: 'MULTIPLY', prompt: '<p>Compute <span class="tex">(1 + i + j + k)²</span>.</p>', type: 'numeric', fields: F4, answer: [-2, 2, 2, 2], display: '−2 + 2i + 2j + 2k', hint: 'Expand: 1² + i² + j² + k² = 1 − 3 = −2 for the real part. Cross terms: 2(ij + ik + ji + jk + ki + kj) grouped carefully.', solution: '(1+i+j+k)² = 1+i²+j²+k² + 2i+2j+2k + ij+ji+ik+ki+jk+kj = −2 + 2i + 2j + 2k (all mixed pairs cancel).', explain: 'For q = 1 + v with v² = −3, q² = 1 + 2v + v² = −2 + 2v.' },
    { category: 'MULTIPLY', prompt: '<p>Compute <span class="tex">(1 + 2i + 3j + 4k)(5 + 6i + 7j + 8k)</span>.</p>', type: 'numeric', fields: F4, answer: [-60, 12, 30, 24], display: '−60 + 12i + 30j + 24k', hint: 'Real = 1·5 − 2·6 − 3·7 − 4·8. For i: a₁b₂ + b₁a₂ + c₁d₂ − d₁c₂. Use the full Hamilton formula.', solution: 'q·r = (5 − 12 − 21 − 32) + (6 + 10 + 24 − 28)i + (7 − 16 + 15 + 24)j + (8 + 14 − 18 + 20)k = −60 + 12i + 30j + 24k.', explain: 'A canonical example used in the Playbook.' },
    { category: 'MULTIPLY', prompt: '<p>Compute <span class="tex">i(j + k)</span>.</p>', type: 'numeric', fields: F4, answer: [0, 0, -1, 1], display: '−j + k', hint: 'Distribute: i·j + i·k. Use ij = k and ik = −j.', solution: 'i(j + k) = ij + ik = k − j = −j + k.', explain: 'Right-multiplication moves basis vectors around the cycle.' },
    { category: 'MULTIPLY', prompt: '<p>Compute <span class="tex">(1 + i)(1 + j)</span>.</p>', type: 'numeric', fields: F4, answer: [1, 1, 1, 1], display: '1 + i + j + k', hint: 'FOIL: 1 + j + i + ij.', solution: '(1 + i)(1 + j) = 1 + j + i + ij = 1 + i + j + k.', explain: 'ij = k, so all four basis elements appear.' },
    { category: 'MULTIPLY', prompt: '<p>Compute <span class="tex">(2 − i)(3 + k)</span>.</p>', type: 'numeric', fields: F4, answer: [6, -3, 1, 2], display: '6 − 3i + j + 2k', hint: 'FOIL: 6 + 2k − 3i − ik. Since ik = −j, −ik = +j.', solution: '(2 − i)(3 + k) = 6 + 2k − 3i − ik = 6 − 3i + j + 2k.', explain: 'Watch ik = −j (anti-cyclic).' },
  ],
  rotation: [
    { category: 'ROTATION', prompt: '<p>Let <span class="tex">q = cos 45° + k sin 45°</span>. Where does <span class="tex">v = i</span> land under <span class="tex">q v q*</span>?</p>', type: 'numeric', fields: F3, answer: [0, 1, 0], display: '(0, 1, 0) = j', hint: 'q encodes θ = 90° about the z-axis (k). A right-handed 90° turn about z sends the x-axis i → j.', solution: 'q v q* = j = (0, 1, 0).', explain: 'Half-angle 45° doubles to a 90° physical rotation.', visual: { axis: [0, 0, 1], angle: 90, v: [1, 0, 0] } },
    { category: 'ROTATION', prompt: '<p>Let <span class="tex">q = cos 45° + i sin 45°</span>. Where does <span class="tex">v = j</span> land?</p>', type: 'numeric', fields: F3, answer: [0, 0, 1], display: '(0, 0, 1) = k', hint: 'This is a 90° right-handed rotation about the x-axis (i): y-axis j → z-axis k.', solution: 'q j q* = k = (0, 0, 1).', explain: 'Axis i, angle 90°: j → k → −j.', visual: { axis: [1, 0, 0], angle: 90, v: [0, 1, 0] } },
    { category: 'ROTATION', prompt: '<p>Let <span class="tex">q = cos 90° + k sin 90° = k</span>. Where does <span class="tex">v = i</span> land?</p>', type: 'numeric', fields: F3, answer: [-1, 0, 0], display: '(−1, 0, 0) = −i', hint: 'cos 90° = 0 and sin 90° = 1, so this is a 180° rotation about k. The x-axis flips.', solution: 'k i k* = k i (−k) = j(−k) = −i = (−1, 0, 0).', explain: 'Half-angle 90° → physical angle 180°.', visual: { axis: [0, 0, 1], angle: 180, v: [1, 0, 0] } },
    { category: 'ROTATION', prompt: '<p>What does the unit quaternion <span class="tex">q = cos(θ/2) + u sin(θ/2)</span> represent?</p>', type: 'choice', options: ['Rotation by θ about unit axis u', 'Rotation by θ/2 about u', 'Rotation by 2θ about u', 'Rotation by θ about axis u/2'], correct: 0, hint: 'The half-angle is in the quaternion; the conjugation q v q* doubles it to the physical angle θ.', solution: 'q v q* rotates v by θ about the unit axis u.', explain: 'Half-angle parameters make quaternion multiplication compose rotations cleanly.' },
    { category: 'ROTATION', prompt: '<p>What is the difference between the rotations encoded by <span class="tex">q</span> and <span class="tex">−q</span>?</p>', type: 'choice', options: ['None — they give the same rotation', 'They are opposite rotations', '−q is not a valid rotation', 'They differ by 180°'], correct: 0, hint: 'In q v q*, both q and q* flip sign, and (−1)(−1) = +1.', solution: '(−q) v (−q)* = q v q*, so q and −q give the same rotation.', explain: 'Unit quaternions double-cover SO(3): S³ → SO(3) is two-to-one.' },
    { category: 'ROTATION', prompt: '<p>Let <span class="tex">q = ½ + ½(i + j + k)</span>. Where does <span class="tex">v = i</span> land?</p>', type: 'numeric', fields: F3, answer: [0, 1, 0], display: '(0, 1, 0) = j', hint: 'This unit quaternion is a 120° rotation about the diagonal (1, 1, 1). That symmetry cycles the axes i → j → k → i.', solution: 'q i q* = j = (0, 1, 0). (q and −q give the same rotation.)', explain: 'A 120° rotation about (1,1,1) permutes the three coordinate axes.', visual: { axis: [0.5774, 0.5774, 0.5774], angle: 120, v: [1, 0, 0] } },
    { category: 'ROTATION', prompt: '<p>Which physical rotation does <span class="tex">q = cos 45° + k sin 45°</span> represent?</p>', type: 'choice', options: ['90° about the z-axis', '45° about the z-axis', '180° about the z-axis', '90° about the x-axis'], correct: 0, hint: 'q has half-angle θ/2 = 45°, so θ = 90°. The vector part points along k = z-axis.', solution: 'θ = 2·45° = 90° about the z-axis (k).', explain: 'The axis comes from the vector part; the angle is twice the half-angle.', visual: { axis: [0, 0, 1], angle: 90, v: [1, 0, 0] } },
  ],
};

// ===========================================================================
// Lab mount
// ===========================================================================
export function mountQuaternionLab(root, ctx, lab) {
  let destroyed = false;
  let category = 'addsub';
  let qa = [1, 2, 3, 4];
  let ra = [5, 6, 7, 8];
  const rot = { axis: [0, 0, 1], angle: 90, v: [1, 0, 0], yaw: 0.62, pitch: 0.38 };
  let camDrag = null;

  root.innerHTML = `
    <div class="view lab-view quaternion-lab" style="--lc:${lab.color}">
      ${labHeader(lab)}
      <div class="lab-layout">
        <section class="lab-panel">
          <div class="lab-cats" id="qt-cats" role="tablist">
            <button type="button" class="lab-cat is-active" data-cat="addsub">Add &amp; subtract</button>
            <button type="button" class="lab-cat" data-cat="multiply">Multiply</button>
            <button type="button" class="lab-cat" data-cat="rotation">Rotation</button>
          </div>
          <div id="qt-drill"></div>
          <div class="lab-formula-card">
            <div class="eyebrow">QUATERNION FORMULAS</div>
            <div class="lab-formula-grid two">
              <span>q = a + bi + cj + dk</span><span>i² = j² = k² = ijk = −1</span>
              <span>i→j→k→i gives +1 (ij = k)</span><span>anti-cyclic ji = −k (order matters)</span>
              <span>q* = a − bi − cj − dk</span><span>|q| = √(a² + b² + c² + d²)</span>
              <span>q·r = (ae − v·w, a w + e v + v × w)</span><span>q⁻¹ = q* / |q|²</span>
              <span>Rotation: q = cos(θ/2) + u sin(θ/2)</span><span>v′ = q v q* (pure v)</span>
            </div>
          </div>
        </section>
        <section class="lab-stage">
          <div class="lab-stage-head">
            <div><div class="eyebrow">3D ROTATION STAGE · DRAG TO ORBIT</div><h3>q v q* in <em>real time</em></h3></div>
            <div class="stage-chips" id="qt-chips"></div>
          </div>
          <div class="lab-canvas-wrap">
            <svg id="qt-svg" viewBox="0 0 720 460" role="img" aria-label="3D quaternion rotation stage"></svg>
          </div>
          <div class="lab-controls">
            <div class="lab-control-row wrap">
              <span class="lab-control-label">axis u</span>
              <div class="seg-toggle" id="qt-axis">
                <button type="button" data-axis="x">i</button>
                <button type="button" data-axis="y">j</button>
                <button type="button" data-axis="z" class="is-active">k</button>
                <button type="button" data-axis="diag">(1,1,1)</button>
              </div>
              <span class="lab-control-label">vector v</span>
              <div class="seg-toggle" id="qt-vpreset">
                <button type="button" data-v="i" class="is-active">i</button>
                <button type="button" data-v="j">j</button>
                <button type="button" data-v="k">k</button>
                <button type="button" data-v="diag">(1,1,0)</button>
              </div>
            </div>
            <label class="lab-slider-row"><span class="lab-control-label">angle θ <b id="qt-angle-val">90°</b></span><input type="range" id="qt-angle" min="0" max="360" step="5" value="90"></label>
            <div class="qt-v-sliders">
              <label class="lab-slider-row compact"><span class="lab-control-label">vₓ <b id="qt-vx-val">1.00</b></span><input type="range" id="qt-vx" min="-1" max="1" step="0.25" value="1"></label>
              <label class="lab-slider-row compact"><span class="lab-control-label">v_y <b id="qt-vy-val">0.00</b></span><input type="range" id="qt-vy" min="-1" max="1" step="0.25" value="0"></label>
              <label class="lab-slider-row compact"><span class="lab-control-label">v_z <b id="qt-vz-val">0.00</b></span><input type="range" id="qt-vz" min="-1" max="1" step="0.25" value="0"></label>
            </div>
            <div class="qt-live" id="qt-live"></div>
          </div>

          <div class="qt-algebra-card">
            <div class="qt-alg-head">
              <div><div class="eyebrow">HAMILTON ALGEBRA · LIVE</div><h3>Two quaternions, every operation</h3></div>
              <span class="qt-alg-note">edit the eight coefficients — all rows update instantly</span>
            </div>
            <div class="qt-inputs">
              <div class="qt-input-row" style="--qc:#FF6B4A"><span class="qt-input-name">q</span>${['1', 'i', 'j', 'k'].map((s, i) => `<label class="qt-in-wrap"><span>${s}</span><input class="qt-input" data-q="q" data-idx="${i}" type="number" step="1" min="-9" max="9" value="${qa[i]}" aria-label="q coefficient of ${s === '1' ? '1' : s}"></label>`).join('')}</div>
              <div class="qt-input-row" style="--qc:#3B63F6"><span class="qt-input-name">r</span>${['1', 'i', 'j', 'k'].map((s, i) => `<label class="qt-in-wrap"><span>${s}</span><input class="qt-input" data-q="r" data-idx="${i}" type="number" step="1" min="-9" max="9" value="${ra[i]}" aria-label="r coefficient of ${s === '1' ? '1' : s}"></label>`).join('')}</div>
            </div>
            <div class="qt-alg-grid" id="qt-algebra"></div>
          </div>

          <div class="qt-facts-grid">
            <article class="qt-fact">
              <div class="eyebrow">n-DIMENSIONAL COMPLEX</div>
              <h4>ℝ ⊂ ℂ ⊂ ℍ ⊂ 𝕆</h4>
              <p>ℂ = {a + bi} sits inside ℍ = {a + bi + cj + dk}: a + bi + 0j + 0k. Hamilton searched for a 3D number system and found 4D was the price of division. Next come the octonions 𝕆 (8D, non-associative). Frobenius: the only finite-dimensional real division algebras are ℝ, ℂ and ℍ.</p>
            </article>
            <article class="qt-fact">
              <div class="eyebrow">RELATION TO ROTATION</div>
              <h4>Half-angle sandwich</h4>
              <p>A unit quaternion <b>cos(θ/2) + u sin(θ/2)</b> rotates any vector by θ around unit axis u via <b>q v q*</b>. Composing rotations = multiplying quaternions, with no gimbal lock and cheap renormalisation.</p>
            </article>
            <article class="qt-fact">
              <div class="eyebrow">USE-CASES</div>
              <h4>Where ℍ earns its keep</h4>
              <p>3D graphics and game engines, robotics &amp; drones, spacecraft attitude (Apollo’s guidance computer), GPS/INS navigation, computer vision, molecular geometry, and quantum spin — where i, j, k are Pauli matrices up to a factor of i.</p>
            </article>
            <article class="qt-fact">
              <div class="eyebrow">BEAUTIFUL FACTS</div>
              <h4>S³ double-covers SO(3)</h4>
              <p><b>q and −q</b> give the same rotation. A 720° loop returns to +1 while 360° reaches −1 — the belt trick / spin-½. The unit quaternions form the 3-sphere S³, and the Hopf map S³ → S² has circle fibres.</p>
            </article>
          </div>
        </section>
      </div>
    </div>`;

  const svg = root.querySelector('#qt-svg');
  const drillEl = root.querySelector('#qt-drill');
  const drill = new DrillRunner(drillEl, {
    mode: 'lab:quaternion', accent: lab.color,
    onVisual: (task, info) => {
      if (info.stage === 'new' && task.visual) {
        if (task.visual.axis) rot.axis = [...task.visual.axis];
        if (task.visual.angle !== undefined) rot.angle = task.visual.angle;
        if (task.visual.v) rot.v = [...task.visual.v];
        syncControls();
        renderStage();
      }
    },
  });

  // -------------------------------------------------------------------------
  // Rotation stage
  // -------------------------------------------------------------------------
  const W = 720, H = 460, CX = 360, CY = 232, SCALE = 132;
  function unitAxis() {
    const n = Math.hypot(rot.axis[0], rot.axis[1], rot.axis[2]) || 1;
    return [rot.axis[0] / n, rot.axis[1] / n, rot.axis[2] / n];
  }
  function rotQuat() {
    const u = unitAxis();
    const half = (rot.angle * Math.PI / 180) / 2;
    const s = Math.sin(half);
    return [Math.cos(half), u[0] * s, u[1] * s, u[2] * s];
  }
  function project(p) {
    const cy = Math.cos(rot.yaw), sy = Math.sin(rot.yaw);
    const cp = Math.cos(rot.pitch), sp = Math.sin(rot.pitch);
    const x1 = p[0] * cy - p[1] * sy;
    const y1 = p[0] * sy + p[1] * cy;
    const z1 = p[2];
    const up = z1 * cp - y1 * sp;
    return [CX + x1 * SCALE, CY - up * SCALE, y1 * cp + z1 * sp];
  }
  function line3(a, b, color, width = 1.6, dash = '') {
    const pa = project(a), pb = project(b);
    return `<line x1="${pa[0].toFixed(1)}" y1="${pa[1].toFixed(1)}" x2="${pb[0].toFixed(1)}" y2="${pb[1].toFixed(1)}" stroke="${color}" stroke-width="${width}" stroke-linecap="round" ${dash ? `stroke-dasharray="${dash}"` : ''}/>`;
  }
  function arrow3(from, to, color, width = 3.4) {
    const pa = project(from), pb = project(to);
    const dx = pb[0] - pa[0], dy = pb[1] - pa[1], len = Math.hypot(dx, dy);
    if (len < 0.5) return `<circle cx="${pb[0].toFixed(1)}" cy="${pb[1].toFixed(1)}" r="${width + 2}" fill="${color}"/>`;
    const ux = dx / len, uy = dy / len;
    const hx = pb[0] - ux * 12, hy = pb[1] - uy * 12;
    const px = -uy * 5.5, py = ux * 5.5;
    return `<line x1="${pa[0].toFixed(1)}" y1="${pa[1].toFixed(1)}" x2="${hx.toFixed(1)}" y2="${hy.toFixed(1)}" stroke="${color}" stroke-width="${width}" stroke-linecap="round"/>` +
      `<path d="M ${pb[0].toFixed(1)} ${pb[1].toFixed(1)} L ${(hx + px).toFixed(1)} ${(hy + py).toFixed(1)} L ${(hx - px).toFixed(1)} ${(hy - py).toFixed(1)} Z" fill="${color}"/>`;
  }
  function circle3(plane, color, width = 1.2, opacity = 0.4) {
    const pts = [];
    for (let i = 0; i <= 72; i++) {
      const a = (i / 72) * Math.PI * 2;
      const c = Math.cos(a), s = Math.sin(a);
      const p = plane === 'xy' ? [c, s, 0] : plane === 'xz' ? [c, 0, s] : [0, c, s];
      const q = project(p);
      pts.push(`${i === 0 ? 'M' : 'L'} ${q[0].toFixed(1)} ${q[1].toFixed(1)}`);
    }
    return `<path d="${pts.join(' ')}" fill="none" stroke="${color}" stroke-width="${width}" opacity="${opacity}"/>`;
  }

  function renderStage() {
    const u = unitAxis();
    const q = rotQuat();
    const v = rot.v;
    const vp = qrot(q, v);
    const angle = rot.angle;

    let g = '';
    // backdrop sphere disc
    g += `<circle cx="${CX}" cy="${CY}" r="${SCALE}" fill="rgba(182,90,31,.045)" stroke="var(--line-strong)" stroke-width="1.4"/>`;
    g += circle3('xy', 'var(--line-strong)', 1.1, 0.55);
    g += circle3('xz', 'var(--line-strong)', 1.1, 0.4);
    g += circle3('yz', 'var(--line-strong)', 1.1, 0.4);
    g += circle3('xy', 'var(--line-strong)', 1.1, 0.0);

    // axes
    const axCols = ['#D9532B', '#0E9E7B', '#B8860B'];
    [[1, 0, 0, 'i'], [0, 1, 0, 'j'], [0, 0, 1, 'k']].forEach(([x, y, z, name], idx) => {
      g += line3([-1.35 * x, -1.35 * y, -1.35 * z], [1.35 * x, 1.35 * y, 1.35 * z], axCols[idx], 1.3, '4 5');
      const tip = project([1.42 * x, 1.42 * y, 1.42 * z]);
      g += `<text x="${tip[0].toFixed(1)}" y="${tip[1].toFixed(1)}" text-anchor="middle" class="lab-svg-small" style="fill:${axCols[idx]};font-weight:800">${name}</text>`;
    });

    // rotation axis
    g += line3([-1.25 * u[0], -1.25 * u[1], -1.25 * u[2]], [1.25 * u[0], 1.25 * u[1], 1.25 * u[2]], '#B65A1F', 2.4, '8 6');

    // arc traced by v
    if (angle > 0.5) {
      const steps = Math.max(8, Math.round(Math.abs(angle) / 5));
      const arcPts = [];
      for (let i = 0; i <= steps; i++) {
        const t = i / steps;
        const pt = qrot(rotQuatFor(angle * t), v);
        const pp = project(pt);
        arcPts.push(`${i === 0 ? 'M' : 'L'} ${pp[0].toFixed(1)} ${pp[1].toFixed(1)}`);
      }
      g += `<path d="${arcPts.join(' ')}" fill="none" stroke="#3B63F6" stroke-width="2" stroke-dasharray="4 5" opacity=".65"/>`;
    }
    // original v and rotated v'
    g += arrow3([0, 0, 0], v, '#FF6B4A', 3.6);
    g += arrow3([0, 0, 0], vp, '#3B63F6', 3.8);
    const pv = project(v), pvp = project(vp);
    g += `<circle cx="${pv[0].toFixed(1)}" cy="${pv[1].toFixed(1)}" r="5" fill="#FF6B4A" stroke="var(--panel)" stroke-width="2"/>`;
    g += `<circle cx="${pvp[0].toFixed(1)}" cy="${pvp[1].toFixed(1)}" r="5.6" fill="#3B63F6" stroke="var(--panel)" stroke-width="2"/>`;
    g += `<text x="${clamp(pv[0] + 10, 40, W - 90).toFixed(1)}" y="${clamp(pv[1] - 10, 24, H - 20).toFixed(1)}" class="lab-svg-label" style="fill:#FF6B4A">v = ${fmtVec3(v)}</text>`;
    g += `<text x="${clamp(pvp[0] + 10, 40, W - 96).toFixed(1)}" y="${clamp(pvp[1] - 10, 24, H - 20).toFixed(1)}" class="lab-svg-label" style="fill:#3B63F6">q v q* = ${fmtVec3(vp)}</text>`;

    // legend / notes
    g += `<text x="24" y="32" class="lab-svg-title">Rotate by ${fmt(angle, 0)}° about u = ${fmtVec3(u)}</text>`;
    g += `<text x="24" y="${H - 22}" class="lab-svg-small muted">Drag anywhere on the stage to orbit the camera. q = cos(θ/2) + u sin(θ/2) = ${quatText(q)}</text>`;
    svg.innerHTML = g;

    // chips + live formula
    root.querySelector('#qt-chips').innerHTML = `<span class="chip amber">θ = ${fmt(angle, 0)}°</span><span class="chip blue">|q| = ${fmt(qnorm(q), 3)}</span><span class="chip coral">v′ = ${fmtVec3(vp)}</span>`;
    root.querySelector('#qt-live').innerHTML = `<div class="cx-live-box"><span class="mini-label">SANDWICH PRODUCT</span><div class="cx-live-formula">q = cos ${fmt(angle / 2, 1)}° + (${fmt(u[0], 2)}i + ${fmt(u[1], 2)}j + ${fmt(u[2], 2)}k)·sin ${fmt(angle / 2, 1)}° &nbsp;=&nbsp; ${quatText(q)}<br>q v q* : ${fmtVec3(v)} → ${fmtVec3(vp)}</div></div>`;
  }
  function rotQuatFor(angleDeg) {
    const u = unitAxis();
    const half = (angleDeg * Math.PI / 180) / 2;
    const s = Math.sin(half);
    return [Math.cos(half), u[0] * s, u[1] * s, u[2] * s];
  }

  // -------------------------------------------------------------------------
  // Algebra table
  // -------------------------------------------------------------------------
  function renderAlgebra() {
    const sum = qa.map((x, i) => x + ra[i]);
    const diff = qa.map((x, i) => x - ra[i]);
    const prod = qmul(qa, ra);
    const cq = qconj(qa), cr = qconj(ra);
    const el = root.querySelector('#qt-algebra');
    if (!el) return;
    const row = (label, value, cls = '') => `<div class="qt-alg-row ${cls}"><span class="qt-alg-k">${label}</span><span class="qt-alg-v">${value}</span></div>`;
    el.innerHTML =
      row('q', quatText(qa)) +
      row('r', quatText(ra)) +
      row('q + r', quatText(sum)) +
      row('q − r', quatText(diff)) +
      row('q · r', quatText(prod), 'key') +
      row('r · q', quatText(qmul(ra, qa)), 'muted') +
      row('q*', quatText(cq)) +
      row('|q| , |r|', `${fmt(qnorm(qa), 2)} , ${fmt(qnorm(ra), 2)}`) +
      row('q · q*', quatText(qmul(qa, cq)), 'muted');
    void cr;
  }

  function syncControls() {
    root.querySelectorAll('#qt-cats .lab-cat').forEach((b) => b.classList.toggle('is-active', b.dataset.cat === category));
    const u = unitAxis();
    const axisKey = Math.abs(u[0]) > 0.9 && Math.abs(u[1]) < 0.01 ? 'x' : Math.abs(u[1]) > 0.9 && Math.abs(u[0]) < 0.01 ? 'y' : Math.abs(u[2]) > 0.9 && Math.abs(u[0]) < 0.01 ? 'z' : 'diag';
    root.querySelectorAll('#qt-axis button').forEach((b) => b.classList.toggle('is-active', b.dataset.axis === axisKey));
    root.querySelector('#qt-angle').value = rot.angle;
    root.querySelector('#qt-angle-val').textContent = `${fmt(rot.angle, 0)}°`;
    ['x', 'y', 'z'].forEach((ax, i) => {
      root.querySelector(`#qt-v${ax}`).value = rot.v[i];
      root.querySelector(`#qt-v${ax}-val`).textContent = fmt(rot.v[i], 2);
    });
    const vKey = (Math.abs(rot.v[0] - 1) < 1e-6 && Math.abs(rot.v[1]) < 1e-6 && Math.abs(rot.v[2]) < 1e-6) ? 'i'
      : (Math.abs(rot.v[1] - 1) < 1e-6 && Math.abs(rot.v[0]) < 1e-6 && Math.abs(rot.v[2]) < 1e-6) ? 'j'
        : (Math.abs(rot.v[2] - 1) < 1e-6 && Math.abs(rot.v[0]) < 1e-6 && Math.abs(rot.v[1]) < 1e-6) ? 'k'
          : (Math.abs(rot.v[0] - 1) < 1e-6 && Math.abs(rot.v[1] - 1) < 1e-6 && Math.abs(rot.v[2]) < 1e-6) ? 'diag' : '';
    root.querySelectorAll('#qt-vpreset button').forEach((b) => b.classList.toggle('is-active', b.dataset.v === vKey));
  }

  // ---- camera orbit ----
  svg.addEventListener('pointerdown', (e) => {
    camDrag = { x: e.clientX, y: e.clientY, yaw: rot.yaw, pitch: rot.pitch };
    try { svg.setPointerCapture(e.pointerId); } catch { /* ignore */ }
    e.preventDefault();
  });
  svg.addEventListener('pointermove', (e) => {
    if (!camDrag) return;
    const dx = e.clientX - camDrag.x, dy = e.clientY - camDrag.y;
    rot.yaw = camDrag.yaw - dx * 0.008;
    rot.pitch = clamp(camDrag.pitch + dy * 0.008, -1.25, 1.3);
    renderStage();
  });
  const endCam = () => { camDrag = null; };
  svg.addEventListener('pointerup', endCam);
  svg.addEventListener('pointercancel', endCam);
  svg.addEventListener('lostpointercapture', endCam);

  // ---- controls ----
  root.querySelectorAll('#qt-cats .lab-cat').forEach((btn) => btn.addEventListener('click', () => {
    category = btn.dataset.cat;
    root.querySelectorAll('#qt-cats .lab-cat').forEach((b) => b.classList.toggle('is-active', b === btn));
    drill.setTasks(TASKS[category]);
  }));
  root.querySelector('#qt-axis').addEventListener('click', (e) => {
    const b = e.target.closest('[data-axis]');
    if (!b) return;
    const map = { x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1], diag: [0.5773502692, 0.5773502692, 0.5773502692] };
    rot.axis = [...map[b.dataset.axis]];
    syncControls();
    renderStage();
  });
  root.querySelector('#qt-vpreset').addEventListener('click', (e) => {
    const b = e.target.closest('[data-v]');
    if (!b) return;
    const map = { i: [1, 0, 0], j: [0, 1, 0], k: [0, 0, 1], diag: [1, 1, 0] };
    rot.v = [...map[b.dataset.v]];
    syncControls();
    renderStage();
  });
  root.querySelector('#qt-angle').addEventListener('input', (e) => {
    rot.angle = Number(e.target.value);
    root.querySelector('#qt-angle-val').textContent = `${fmt(rot.angle, 0)}°`;
    renderStage();
  });
  ['x', 'y', 'z'].forEach((ax, i) => {
    root.querySelector(`#qt-v${ax}`).addEventListener('input', (e) => {
      rot.v[i] = Number(e.target.value);
      syncControls();
      renderStage();
    });
  });
  root.querySelectorAll('.qt-input').forEach((inp) => {
    inp.addEventListener('input', () => {
      const arr = inp.dataset.q === 'q' ? qa : ra;
      const idx = Number(inp.dataset.idx);
      let v = Math.round(Number(inp.value));
      if (!Number.isFinite(v)) v = 0;
      v = clamp(v, -99, 99);
      arr[idx] = v;
      renderAlgebra();
    });
  });

  root.querySelector('#lab-back').addEventListener('click', () => ctx.navigate('labs'));
  const onKey = (e) => {
    if (destroyed) return;
    if (e.key === 'Escape' && !document.querySelector('.modal-overlay')) ctx.navigate('labs');
  };
  window.addEventListener('keydown', onKey);

  // fix button sync on the selected state before first paint
  root.querySelectorAll('#qt-cats .lab-cat').forEach((b) => b.classList.toggle('is-active', b.dataset.cat === category));
  drill.setTasks(TASKS[category]);
  syncControls();
  renderStage();
  renderAlgebra();

  return () => {
    destroyed = true;
    window.removeEventListener('keydown', onKey);
    drill.destroy();
  };
}
