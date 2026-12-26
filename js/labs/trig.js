/**
 * Trig Lab — interactive unit circle + wave plotter, with Identity, Equation
 * and Application drills sharing the instant-hint DrillRunner.
 */
import { icon } from '../icons.js';
import { labHeader, fmt, labBackButton, clamp } from './shared.js';
import { DrillRunner } from './drill.js';

const DEG = Math.PI / 180;

const TRIG_TASKS = {
  identity: [
    { category: 'IDENTITY', prompt: '<p>Simplify <span class="tex">tan θ · cos θ</span> (where both are defined).</p>', type: 'choice', options: ['<span class="tex">sin θ</span>', '<span class="tex">cos θ</span>', '<span class="tex">1</span>', '<span class="tex">cot θ</span>'], correct: 0, hint: 'Write tan θ = sin θ / cos θ, then cancel the cos θ factor.', solution: 'tan θ · cos θ = (sin θ / cos θ) · cos θ = sin θ.', explain: 'Tangent is sine over cosine, so the cosines cancel.' },
    { category: 'IDENTITY', prompt: '<p>Simplify <span class="tex">(1 − cos²θ) / sin θ</span> for <span class="tex">sin θ ≠ 0</span>.</p>', type: 'choice', options: ['<span class="tex">cos θ</span>', '<span class="tex">sin θ</span>', '<span class="tex">tan θ</span>', '<span class="tex">csc θ</span>'], correct: 1, hint: 'Use the Pythagorean identity sin²θ + cos²θ = 1.', solution: '1 − cos²θ = sin²θ, so (1 − cos²θ)/sin θ = sin²θ/sin θ = sin θ.', explain: 'Pythagoras turns 1 − cos²θ into sin²θ.' },
    { category: 'IDENTITY', prompt: '<p>What is the value of <span class="tex">sin²θ + cos²θ</span> for every angle θ?</p>', type: 'numeric', fields: [{ label: 'value' }], answer: [1], display: '1', hint: 'It is the Pythagorean identity on the unit circle.', solution: 'On the unit circle, the point is (cos θ, sin θ), so cos²θ + sin²θ = 1² = 1.', explain: 'The unit circle has radius 1.' },
    { category: 'IDENTITY', prompt: '<p>Simplify <span class="tex">sec²θ − tan²θ</span>.</p>', type: 'choice', options: ['<span class="tex">0</span>', '<span class="tex">1</span>', '<span class="tex">sin²θ</span>', '<span class="tex">cos²θ</span>'], correct: 1, hint: 'Write sec θ = 1/cos θ and tan θ = sin θ/cos θ on a common denominator.', solution: 'sec²θ − tan²θ = 1/cos²θ − sin²θ/cos²θ = (1 − sin²θ)/cos²θ = cos²θ/cos²θ = 1.', explain: 'It is the Pythagorean identity divided by cos²θ.' },
    { category: 'IDENTITY', prompt: '<p>If <span class="tex">sin θ = 3/5</span> and θ is in quadrant I, what is <span class="tex">cos θ</span>?</p>', type: 'choice', options: ['<span class="tex">3/4</span>', '<span class="tex">4/5</span>', '<span class="tex">−4/5</span>', '<span class="tex">5/4</span>'], correct: 1, hint: 'cos²θ = 1 − sin²θ = 1 − 9/25 = 16/25. In quadrant I, cosine is positive.', solution: 'cos²θ = 1 − (3/5)² = 16/25, so cos θ = ±4/5. Quadrant I makes cos θ = 4/5.', explain: 'A 3–4–5 reference triangle in quadrant I.' },
    { category: 'IDENTITY', prompt: '<p>Simplify <span class="tex">cos(2θ) + 2 sin²θ</span>.</p>', type: 'choice', options: ['<span class="tex">1</span>', '<span class="tex">cos²θ</span>', '<span class="tex">2 cos²θ</span>', '<span class="tex">sin(2θ)</span>'], correct: 0, hint: 'Use the double-angle identity cos(2θ) = 1 − 2 sin²θ.', solution: 'cos(2θ) + 2 sin²θ = (1 − 2 sin²θ) + 2 sin²θ = 1.', explain: 'The double-angle form cancels the 2 sin²θ term.' },
    { category: 'IDENTITY', prompt: '<p>Evaluate <span class="tex">sin 30°</span>. Enter a decimal or fraction.</p>', type: 'numeric', fields: [{ label: 'sin 30°' }], answer: [0.5], display: '1/2', hint: 'In a 30–60–90 triangle, the side opposite 30° is half the hypotenuse.', solution: 'sin 30° = opposite/hypotenuse = 1/2 = 0.5.', explain: 'Half of an equilateral triangle gives the 1 : √3 : 2 sides.' },
  ],
  equation: [
    { category: 'EQUATION', prompt: '<p>How many solutions does <span class="tex">sin θ = 1/2</span> have for <span class="tex">0° ≤ θ &lt; 360°</span>?</p>', type: 'numeric', fields: [{ label: 'number of solutions' }], answer: [2], display: '2', visual: { family: 'sin', amp: 1, freq: 1, phase: 0 }, hint: 'Sine is positive in quadrants I and II. The reference angle is 30°.', solution: 'sin θ = 1/2 at θ = 30° and θ = 150°. That is 2 solutions in [0°, 360°).', explain: 'Two angles share the same positive sine value.' },
    { category: 'EQUATION', prompt: '<p>What is the smallest positive solution of <span class="tex">tan θ = 1</span>, in degrees?</p>', type: 'numeric', fields: [{ label: 'degrees' }], answer: [45], display: '45°', hint: 'tan θ = sin θ / cos θ. It equals 1 when sine and cosine are equal.', solution: 'tan 45° = 1 because sin 45° = cos 45° = √2/2.', explain: '45° is the first diagonal on the unit circle.' },
    { category: 'EQUATION', prompt: '<p>How many solutions does <span class="tex">cos θ = 0</span> have for <span class="tex">0° ≤ θ &lt; 360°</span>?</p>', type: 'numeric', fields: [{ label: 'number of solutions' }], answer: [2], display: '2', visual: { family: 'cos', amp: 1, freq: 1, phase: 0 }, hint: 'Cosine is the x-coordinate. It is zero on the y-axis — twice around the circle.', solution: 'cos θ = 0 at θ = 90° and θ = 270° → 2 solutions.', explain: 'The y-axis meets the unit circle twice.' },
    { category: 'EQUATION', prompt: '<p>What is the smallest positive solution of <span class="tex">2 sin θ = 1</span>, in degrees?</p>', type: 'numeric', fields: [{ label: 'degrees' }], answer: [30], display: '30°', hint: 'First isolate sin θ, then use the reference angle.', solution: '2 sin θ = 1 → sin θ = 1/2 → θ = 30° is the smallest positive solution.', explain: 'Isolate the trig function before solving.' },
    { category: 'EQUATION', prompt: '<p>How many solutions does <span class="tex">sin θ = −1/2</span> have for <span class="tex">0° ≤ θ &lt; 360°</span>?</p>', type: 'numeric', fields: [{ label: 'number of solutions' }], answer: [2], display: '2', visual: { family: 'sin', amp: 1, freq: 1, phase: 0 }, hint: 'Sine is negative in quadrants III and IV. Reference angle 30° → 180° + 30° and 360° − 30°.', solution: 'sin θ = −1/2 at θ = 210° and θ = 330° → 2 solutions.', explain: 'Reflect the 30° reference angle into QIII and QIV.' },
    { category: 'EQUATION', prompt: '<p>How many solutions does <span class="tex">sin θ = 0</span> have for <span class="tex">0° ≤ θ &lt; 360°</span>?</p>', type: 'numeric', fields: [{ label: 'number of solutions' }], answer: [2], display: '2', visual: { family: 'sin', amp: 1, freq: 1, phase: 0 }, hint: 'Where does the unit circle cross the x-axis? Do not count 360° — it is excluded.', solution: 'sin θ = 0 at θ = 0° and θ = 180° inside [0°, 360°); 360° is not included. → 2 solutions.', explain: 'Half-open intervals matter.' },
    { category: 'EQUATION', prompt: '<p>What is the smallest positive solution of <span class="tex">cos θ = 1/2</span>, in degrees?</p>', type: 'numeric', fields: [{ label: 'degrees' }], answer: [60], display: '60°', hint: 'cos 60° = 1/2; cosine is also positive in quadrant IV at 300°.', solution: 'cos θ = 1/2 first occurs at θ = 60° (then 300°). Smallest positive: 60°.', explain: 'Cosine reads the x-coordinate; 60° is one unit right from the top half of the circle.' },
    { category: 'EQUATION', prompt: '<p>How many solutions does <span class="tex">2 cos²θ − 1 = 0</span> have in <span class="tex">[0°, 360°)</span>?</p>', type: 'numeric', fields: [{ label: 'number of solutions' }], answer: [4], display: '4', visual: { family: 'cos', amp: 1, freq: 2, phase: 0 }, hint: '2 cos²θ − 1 = cos(2θ). So solve cos(2θ) = 0 — the wave completes two full cycles.', solution: '2 cos²θ − 1 = cos(2θ) = 0 → 2θ = 90°, 270°, 450°, 630° → θ = 45°, 135°, 225°, 315°: 4 solutions.', explain: 'A double-angle identity turns it into a faster wave with four zeros.' },
  ],
  application: [
    { category: 'APPLICATION', prompt: '<p>A right triangle has opposite side <span class="tex">3</span> and hypotenuse <span class="tex">5</span>. What is <span class="tex">sin θ</span>?</p>', type: 'numeric', fields: [{ label: 'sin θ' }], answer: [0.6], display: '3/5', hint: 'SOH: sine = opposite / hypotenuse.', solution: 'sin θ = opposite/hypotenuse = 3/5 = 0.6.', explain: 'The remaining side is 4, making a 3–4–5 triangle.' },
    { category: 'APPLICATION', prompt: '<p>For the wave <span class="tex">y = 5 sin(2x)</span>, what is the amplitude?</p>', type: 'numeric', fields: [{ label: 'amplitude' }], answer: [5], display: '5', visual: { family: 'sin', amp: 2, freq: 2, phase: 0 }, hint: 'For y = A sin(Bx), the amplitude is |A|.', solution: 'Compare y = A sin(Bx): A = 5, so amplitude = 5.', explain: 'Frequency B changes the period; A changes the height.' },
    { category: 'APPLICATION', prompt: '<p>For <span class="tex">y = 4 sin(3x)</span> with x measured in degrees, what is the period in degrees?</p>', type: 'numeric', fields: [{ label: 'period (degrees)' }], answer: [120], display: '120°', visual: { family: 'sin', amp: 2, freq: 3, phase: 0 }, hint: 'Period = 360° / B for x in degrees.', solution: 'B = 3, so period = 360°/3 = 120°.', explain: 'Tripling the frequency divides the period by 3.' },
    { category: 'APPLICATION', prompt: '<p>A Ferris wheel has radius <span class="tex">12 m</span> and its centre is <span class="tex">15 m</span> above the ground. What is the maximum height of a rider above the ground, in metres?</p>', type: 'numeric', fields: [{ label: 'metres' }], answer: [27], display: '27', hint: 'Maximum height = centre height + radius (when sin = 1).', solution: 'h_max = 15 + 12 = 27 m. A model is h(t) = 15 + 12 sin(ωt).', explain: 'Circular motion oscillates between centre ± radius.' },
    { category: 'APPLICATION', prompt: '<p>A right triangle has legs <span class="tex">5</span> and <span class="tex">12</span>. What is the sine of the angle opposite the side of length 12? Enter a fraction.</p>', type: 'numeric', fields: [{ label: 'sin θ' }], answer: [12 / 13], display: '12/13', hint: 'The hypotenuse is √(5² + 12²) = 13.', solution: 'Hypotenuse = 13, opposite = 12 → sin θ = 12/13.', explain: 'A 5–12–13 Pythagorean triple.' },
    { category: 'APPLICATION', prompt: '<p>A 10 m ladder leans against a wall making a <span class="tex">60°</span> angle with the ground. How high up the wall does it reach?</p>', type: 'choice', options: ['<span class="tex">5 m</span>', '<span class="tex">5√3 m</span>', '<span class="tex">10√3 m</span>', '<span class="tex">10/√3 m</span>'], correct: 1, hint: 'Height = hypotenuse × sin 60° = 10 · (√3/2).', solution: 'h = 10 sin 60° = 10·(√3/2) = 5√3 m ≈ 8.66 m.', explain: 'SOH: opposite = hypotenuse × sine of the angle.' },
    { category: 'APPLICATION', prompt: '<p>A sound wave has amplitude <span class="tex">2</span> and period <span class="tex">0.5 s</span>. Which model has the form <span class="tex">y = A sin(Bt)</span> with t in seconds?</p>', type: 'choice', options: ['<span class="tex">y = 2 sin(4πt)</span>', '<span class="tex">y = 2 sin(πt/2)</span>', '<span class="tex">y = 0.5 sin(2πt)</span>', '<span class="tex">y = 4 sin(4πt)</span>'], correct: 0, hint: 'For t in seconds, B = 2π / period. Period 0.5 gives B = 4π.', solution: 'A = 2 and B = 2π/T = 2π/0.5 = 4π, so y = 2 sin(4πt).', explain: 'Radians per second = 2π / period.' },
    { category: 'APPLICATION', prompt: '<p>A 20 m tree casts a 20 m shadow on level ground. What is the sun’s elevation angle above the horizon, in degrees?</p>', type: 'numeric', fields: [{ label: 'degrees' }], answer: [45], display: '45°', hint: 'The tree and shadow are equal legs — tan(elevation) = height / shadow = 1.', solution: 'tan θ = 20/20 = 1 → θ = 45°.', explain: 'Equal legs mean a 45–45–90 triangle.' },
  ],
};

export function mountTrigLab(root, ctx, lab) {
  let destroyed = false;
  let raf = null;
  let category = 'identity';
  const state = { family: 'sin', theta: 50, amp: 1, freq: 1, phase: 0, orbiting: false };

  root.innerHTML = `
    <div class="view lab-view trig-lab" style="--lc:${lab.color}">
      ${labHeader(lab)}
      <div class="lab-layout">
        <section class="lab-panel">
          <div class="lab-cats" id="trig-cats" role="tablist">
            <button type="button" class="lab-cat is-active" data-cat="identity">Identities</button>
            <button type="button" class="lab-cat" data-cat="equation">Equations</button>
            <button type="button" class="lab-cat" data-cat="application">Applications</button>
          </div>
          <div id="trig-drill"></div>
          <div class="lab-formula-card">
            <div class="eyebrow">IDENTITY SHEET</div>
            <div class="lab-formula-grid">
              <span>sin²θ + cos²θ = 1</span><span>tan θ = sin θ / cos θ</span>
              <span>sin(α ± β) = sin α cos β ± cos α sin β</span><span>cos(α ± β) = cos α cos β ∓ sin α sin β</span>
              <span>sin 2θ = 2 sin θ cos θ</span><span>cos 2θ = cos²θ − sin²θ = 1 − 2sin²θ</span>
              <span>sec²θ − tan²θ = 1</span><span>1 + tan²θ = sec²θ</span>
            </div>
          </div>
        </section>
        <section class="lab-stage">
          <div class="lab-stage-head">
            <div><div class="eyebrow">UNIT CIRCLE + WAVE</div><h3>One angle, two views</h3></div>
            <div class="stage-chips" id="trig-readout"></div>
          </div>
          <div class="lab-canvas-wrap"><svg id="trig-svg" viewBox="0 0 760 470" role="img" aria-label="Unit circle and sine wave"></svg></div>
          <div class="lab-controls trig-controls">
            <div class="lab-control-row">
              <span class="lab-control-label">function</span>
              <div class="seg-toggle" id="trig-family">
                <button type="button" data-family="sin" class="is-active">sin</button>
                <button type="button" data-family="cos">cos</button>
              </div>
              <button type="button" class="btn btn-ghost btn-sm" id="trig-orbit">${icon('play', 13)} <span>Auto-orbit θ</span></button>
            </div>
            <label class="lab-slider-row"><span class="lab-control-label">θ <b id="val-theta">50°</b></span><input type="range" id="r-theta" min="0" max="360" step="1" value="50"></label>
            <label class="lab-slider-row"><span class="lab-control-label">amplitude A <b id="val-amp">1.0</b></span><input type="range" id="r-amp" min="0.4" max="2" step="0.1" value="1"></label>
            <div class="trig-slider-pair">
              <label class="lab-slider-row"><span class="lab-control-label">frequency B <b id="val-freq">1.0</b></span><input type="range" id="r-freq" min="0.5" max="3" step="0.25" value="1"></label>
              <label class="lab-slider-row"><span class="lab-control-label">phase shift φ <b id="val-phase">0°</b></span><input type="range" id="r-phase" min="-180" max="180" step="15" value="0"></label>
            </div>
          </div>
          <div class="lab-facts-row">
            <div class="lab-fact"><span class="fact-k">Amplitude</span><strong id="fact-amp">1</strong><small>|A| — half the wave’s height</small></div>
            <div class="lab-fact"><span class="fact-k">Period</span><strong id="fact-period">360°</strong><small>360° / B — one full cycle</small></div>
            <div class="lab-fact"><span class="fact-k">Phase shift</span><strong id="fact-shift">0°</strong><small>wave starts at θ = φ</small></div>
            <div class="lab-fact"><span class="fact-k">Euler’s formula</span><strong>e<sup>iθ</sup> = cos θ + i sin θ</strong><small>the bridge to Complex Lab</small></div>
          </div>
        </section>
      </div>
    </div>`;

  const drillEl = root.querySelector('#trig-drill');
  const svg = root.querySelector('#trig-svg');
  const drill = new DrillRunner(drillEl, {
    mode: 'lab:trig', accent: lab.color,
    onVisual: (task) => {
      if (task.visual) {
        state.family = task.visual.family || state.family;
        state.amp = task.visual.amp || state.amp;
        state.freq = task.visual.freq || state.freq;
        state.phase = task.visual.phase || 0;
        syncControls();
      }
      renderVisual();
    },
  });

  function syncControls() {
    root.querySelector('#r-theta').value = state.theta;
    root.querySelector('#r-amp').value = state.amp;
    root.querySelector('#r-freq').value = state.freq;
    root.querySelector('#r-phase').value = state.phase;
    root.querySelectorAll('#trig-family button').forEach((b) => b.classList.toggle('is-active', b.dataset.family === state.family));
    root.querySelector('#val-theta').textContent = `${Math.round(state.theta)}°`;
    root.querySelector('#val-amp').textContent = state.amp.toFixed(1);
    root.querySelector('#val-freq').textContent = state.freq.toFixed(2).replace(/0$/, '');
    root.querySelector('#val-phase').textContent = `${Math.round(state.phase)}°`;
  }

  function trigFn(deg) {
    const arg = state.freq * (deg - state.phase) * DEG;
    return state.amp * (state.family === 'sin' ? Math.sin(arg) : Math.cos(arg));
  }
  function rawTrig(deg) {
    const arg = deg * DEG;
    return state.family === 'sin' ? Math.sin(arg) : Math.cos(arg);
  }

  function renderVisual() {
    const W = 760, H = 470;
    const cx = 176, cy = 232, R = 112;
    const px = 392, pw = 328, midY = 232, unitY = 54; // px per wave unit
    const th = state.theta;
    const rad = th * DEG;
    const c = Math.cos(rad), s = Math.sin(rad);
    const ux = cx + c * R, uy = cy - s * R;
    const familyColor = '#3B63F6';
    const sinColor = '#FF6B4A', cosColor = '#0E9E7B';
    const X = (deg) => px + (deg / 360) * pw;
    const Y = (val) => midY - val * unitY;
    let g = '';

    // ---- Unit circle panel ----
    g += `<rect x="24" y="28" width="300" height="408" rx="20" class="lab-svg-panel"/>`;
    g += `<text x="46" y="58" class="lab-svg-title">Unit circle</text>`;
    g += `<line x1="${cx - R - 26}" y1="${cy}" x2="${cx + R + 28}" y2="${cy}" class="lab-svg-axis"/>`;
    g += `<line x1="${cx}" y1="${cy - R - 24}" x2="${cx}" y2="${cy + R + 26}" class="lab-svg-axis"/>`;
    g += `<circle cx="${cx}" cy="${cy}" r="${R}" fill="none" stroke="var(--line-strong)" stroke-width="2"/>`;
    // angle arc
    const arcR = 34;
    const ex = cx + Math.cos(rad) * arcR, ey = cy - Math.sin(rad) * arcR;
    g += `<path d="M ${cx + arcR} ${cy} A ${arcR} ${arcR} 0 ${th > 180 ? 1 : 0} 0 ${ex} ${ey}" fill="none" stroke="${familyColor}" stroke-width="2.4" stroke-linecap="round"/>`;
    g += `<text x="${cx + 46}" y="${cy - 12}" class="lab-svg-small" style="fill:${familyColor}">θ = ${Math.round(th)}°</text>`;
    // radius
    g += `<line x1="${cx}" y1="${cy}" x2="${ux}" y2="${uy}" stroke="var(--ink)" stroke-width="2.3" stroke-linecap="round"/>`;
    // cos leg (horizontal) & sin leg (vertical)
    g += `<line x1="${cx}" y1="${cy}" x2="${ux}" y2="${cy}" stroke="${cosColor}" stroke-width="4" stroke-linecap="round" opacity=".88"/>`;
    g += `<line x1="${ux}" y1="${cy}" x2="${ux}" y2="${uy}" stroke="${sinColor}" stroke-width="4" stroke-linecap="round" opacity=".92"/>`;
    g += `<circle cx="${ux}" cy="${cy}" r="4.5" fill="${cosColor}"/><circle cx="${ux}" cy="${uy}" r="5.5" fill="${familyColor}" stroke="var(--panel)" stroke-width="2.5"/>`;
    g += `<text x="${ux}" y="${cy + 22}" class="lab-svg-small" text-anchor="middle" style="fill:${cosColor}">cos θ = ${fmt(c, 2)}</text>`;
    g += `<text x="${ux + 12}" y="${(cy + uy) / 2 + 4}" class="lab-svg-small" style="fill:${sinColor}">sin θ = ${fmt(s, 2)}</text>`;
    // axis labels
    g += `<text x="${cx + R + 12}" y="${cy + 16}" class="lab-svg-tick">1</text><text x="${cx - 14}" y="${cy - R - 10}" class="lab-svg-tick">i</text><text x="${cx + R + 14}" y="${cy + 14}" class="lab-svg-tick"> </text>`;
    g += `<text x="${cx - R - 34}" y="${cy + 16}" class="lab-svg-tick">−1</text><text x="${cx - 6}" y="${cy + R + 34}" class="lab-svg-tick">−i</text>`;
    g += `<text x="46" y="420" class="lab-svg-small muted">(cos θ, sin θ) = (${fmt(c, 2)}, ${fmt(s, 2)})</text>`;

    // ---- Wave panel ----
    g += `<rect x="${px - 24}" y="28" width="${pw + 48}" height="408" rx="20" class="lab-svg-panel"/>`;
    g += `<text x="${px}" y="58" class="lab-svg-title">${state.family === 'sin' ? 'Sine' : 'Cosine'} wave</text>`;
    // grid
    for (let d = 0; d <= 360; d += 90) {
      g += `<line x1="${X(d)}" y1="${midY - 2.1 * unitY}" x2="${X(d)}" y2="${midY + 2.1 * unitY}" class="lab-svg-grid"/>`;
      g += `<text x="${X(d)}" y="${midY + 2.1 * unitY + 20}" text-anchor="middle" class="lab-svg-tick">${d}°</text>`;
    }
    for (const v of [-2, -1, 1, 2]) {
      g += `<line x1="${px}" y1="${Y(v)}" x2="${px + pw}" y2="${Y(v)}" class="lab-svg-grid"/>`;
      g += `<text x="${px - 12}" y="${Y(v) + 4}" text-anchor="end" class="lab-svg-tick">${v}</text>`;
    }
    g += `<line x1="${px}" y1="${midY}" x2="${px + pw + 12}" y2="${midY}" class="lab-svg-axis"/>`;
    g += `<line x1="${px}" y1="${midY - 2.15 * unitY}" x2="${px}" y2="${midY + 2.15 * unitY}" class="lab-svg-axis"/>`;
    // wave path
    let path = '';
    for (let d = 0; d <= 360; d += 1.5) {
      const y = trigFn(d);
      path += `${d === 0 ? 'M' : 'L'} ${X(d).toFixed(1)} ${Y(clamp(y, -2.4, 2.4)).toFixed(1)} `;
    }
    g += `<path d="${path}" fill="none" stroke="${familyColor}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>`;
    // current marker
    const yCur = trigFn(th);
    const wx = X(th), wy = Y(clamp(yCur, -2.4, 2.4));
    g += `<line x1="${wx}" y1="${midY}" x2="${wx}" y2="${wy}" stroke="${sinColor}" stroke-width="2" stroke-dasharray="4 4"/>`;
    g += `<line x1="${px}" y1="${wy}" x2="${wx}" y2="${wy}" stroke="${cosColor}" stroke-width="1.8" stroke-dasharray="4 4" opacity=".75"/>`;
    g += `<circle cx="${wx}" cy="${wy}" r="7" fill="${familyColor}" stroke="var(--panel)" stroke-width="3"/>`;
    g += `<text x="${clamp(wx + 10, px, px + pw - 74)}" y="${clamp(wy - 14, midY - 2.2 * unitY, midY + 2.2 * unitY)}" class="lab-svg-small" style="fill:${familyColor}">(${Math.round(th)}°, ${fmt(yCur, 2)})</text>`;
    g += `<text x="${px}" y="420" class="lab-svg-small muted">y = ${fmt(state.amp, 1)} ${state.family}(${fmt(state.freq, 2)}(θ − ${Math.round(state.phase)}°))</text>`;

    svg.innerHTML = g;
    // readouts + facts
    const sine = Math.sin(rad), cosv = Math.cos(rad), tanv = Math.abs(cosv) < 1e-9 ? null : sine / cosv;
    root.querySelector('#trig-readout').innerHTML = `
      <span class="chip blue">sin θ = ${fmt(sine, 3)}</span>
      <span class="chip green">cos θ = ${fmt(cosv, 3)}</span>
      <span class="chip coral">y = ${fmt(yCur, 3)}</span>`;
    root.querySelector('#fact-amp').textContent = fmt(state.amp, 2);
    root.querySelector('#fact-period').textContent = `${fmt(360 / state.freq, 1)}°`;
    root.querySelector('#fact-shift').textContent = `${Math.round(state.phase)}°`;
    void tanv; void rawTrig;
  }

  root.querySelectorAll('#trig-cats .lab-cat').forEach((btn) => btn.addEventListener('click', () => {
    category = btn.dataset.cat;
    root.querySelectorAll('#trig-cats .lab-cat').forEach((b) => b.classList.toggle('is-active', b === btn));
    drill.setTasks(TRIG_TASKS[category]);
  }));
  root.querySelector('#trig-family').addEventListener('click', (e) => {
    const b = e.target.closest('[data-family]');
    if (!b) return;
    state.family = b.dataset.family;
    syncControls(); renderVisual();
  });
  const bindSlider = (id, key, transform = Number) => {
    root.querySelector(id).addEventListener('input', (e) => {
      state[key] = transform(e.target.value);
      syncControls(); renderVisual();
    });
  };
  bindSlider('#r-theta', 'theta');
  bindSlider('#r-amp', 'amp');
  bindSlider('#r-freq', 'freq');
  bindSlider('#r-phase', 'phase');
  const orbitBtn = root.querySelector('#trig-orbit');
  function stopOrbit() {
    state.orbiting = false;
    if (raf) cancelAnimationFrame(raf);
    raf = null;
    orbitBtn.innerHTML = `${icon('play', 13)} <span>Auto-orbit θ</span>`;
  }
  orbitBtn.addEventListener('click', () => {
    if (state.orbiting) { stopOrbit(); return; }
    state.orbiting = true;
    orbitBtn.innerHTML = `${icon('pause', 13)} <span>Pause orbit</span>`;
    let last = 0;
    const step = (ts) => {
      if (!state.orbiting || destroyed) return;
      if (!last) last = ts;
      const dt = Math.min(0.05, (ts - last) / 1000);
      last = ts;
      state.theta = (state.theta + dt * 42) % 360;
      syncControls(); renderVisual();
      raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
  });

  root.querySelector('#lab-back').addEventListener('click', () => ctx.navigate('labs'));
  const onKey = (e) => {
    if (destroyed) return;
    if (e.key === 'Escape' && !document.querySelector('.modal-overlay')) ctx.navigate('labs');
  };
  window.addEventListener('keydown', onKey);

  drill.setTasks(TRIG_TASKS[category]);
  syncControls();
  renderVisual();

  return () => {
    destroyed = true;
    stopOrbit();
    window.removeEventListener('keydown', onKey);
    drill.destroy();
  };
}
