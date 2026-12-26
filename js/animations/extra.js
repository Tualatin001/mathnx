/* Cross-topic animated explanations: complex plane, modular arithmetic,
 * Euler's formula for graphs, a visual proof of Pythagoras, and solids of revolution.
 */
import {
  clamp, lerp, easeInOut, TAU, getPalette, withAlpha, createPainter, makePlot, createLoop, fmt,
} from './core.js';

function gcd(a, b) { a = Math.abs(a); b = Math.abs(b); while (b) [a, b] = [b, a % b]; return a; }

// ---------------------------------------------------------------------------
// 8. Solid of revolution
// ---------------------------------------------------------------------------
const solidRevolution = {
  id: 'solid-revolution',
  title: 'Slice, stack, integrate: solids of revolution',
  topic: 'Applications of integration · volume',
  lesson: 'calc-integration-apps',
  blurb: 'Rotate y = √x on [0, 4] around the x-axis. Each thin slice becomes a disk of radius √x and area πx; stacking disks turns a sum into π∫₀⁴ x dx = 8π.',
  prompt: 'Predict: one fat disk (n = 1) uses radius √4 = 2 along the whole interval. Does it overshoot or undershoot the true volume 8π?',
  mount(root) {
    let n = 8;
    let phase = 0;

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Add disks</button>
        <label class="nx-range">disks <input type="range" class="nx-n" min="1" max="40" step="1" value="8"><output class="nx-n-out">8</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="A curve rotated around the x-axis, approximated by a stack of circular disks"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const nRange = root.querySelector('.nx-n');
    const nOut = root.querySelector('.nx-n-out');

    const painter = createPainter(canvas, (ctx, w, h) => {
      const pal = getPalette(root);
      const left = 58, right = 26, topPad = 34, botPad = 40;
      const x0 = left, x1 = w - right;
      const axisY = (h + topPad - botPad) / 2 + 6;
      const sx = (x) => x0 + (x / 4) * (x1 - x0);
      const maxRadiusScreen = Math.min(axisY - topPad - 6, h - axisY - botPad - 6);
      const sy = (r) => (r / 2.15) * maxRadiusScreen;
      const dx = 4 / n;
      const depthX = Math.min(16, Math.max(3, ((x1 - x0) / n) * 0.34));

      // ambient background glow
      ctx.save();
      const grad = ctx.createLinearGradient(0, axisY - maxRadiusScreen, 0, axisY + maxRadiusScreen);
      grad.addColorStop(0, withAlpha(pal.accent, 0));
      grad.addColorStop(0.5, withAlpha(pal.accent, 0.06));
      grad.addColorStop(1, withAlpha(pal.accent, 0));
      ctx.fillStyle = grad;
      ctx.fillRect(x0, topPad, x1 - x0, h - topPad - botPad);
      ctx.restore();

      // x-axis
      ctx.save();
      ctx.strokeStyle = pal.ink2;
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      ctx.moveTo(x0 - 8, axisY);
      ctx.lineTo(x1 + 14, axisY);
      ctx.stroke();
      ctx.fillStyle = pal.ink2;
      ctx.beginPath();
      ctx.moveTo(x1 + 15, axisY);
      ctx.lineTo(x1 + 6, axisY - 5);
      ctx.lineTo(x1 + 6, axisY + 5);
      ctx.closePath();
      ctx.fill();
      ctx.font = '700 12px JetBrains Mono, monospace';
      ctx.textAlign = 'center';
      ctx.fillStyle = pal.muted;
      for (let t = 0; t <= 4; t++) {
        const px = sx(t);
        ctx.strokeStyle = withAlpha(pal.lineStrong, 0.9);
        ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.moveTo(px, axisY - 4);
        ctx.lineTo(px, axisY + 4);
        ctx.stroke();
        ctx.fillText(String(t), px, axisY + 22);
      }
      ctx.textAlign = 'right';
      ctx.fillText('x', x1 + 4, axisY - 12);
      ctx.restore();

      // back-to-front disks (from x = 0 to x = 4, far end first)
      for (let i = 0; i < n; i++) {
        const xL = i * dx;
        const xR = xL + dx;
        const cx = sx((xL + xR) / 2);
        const rad = Math.sqrt(xR);
        const ry = sy(rad);
        const rx = Math.max(1.6, Math.min(depthX, ((sx(xR) - sx(xL)) / 2) * 0.9 + 1.2));
        const colorA = i % 2 === 0 ? pal.accent : pal.violet;
        ctx.save();
        // shallow cylinder body
        const edgeL = sx(xL), edgeR = sx(xR);
        ctx.fillStyle = withAlpha(colorA, n > 26 ? 0.12 : 0.16);
        ctx.beginPath();
        ctx.ellipse(edgeL, axisY, rx, ry, 0, Math.PI / 2, -Math.PI / 2);
        ctx.lineTo(edgeR, axisY - ry);
        ctx.ellipse(edgeR, axisY, rx, ry, 0, -Math.PI / 2, Math.PI / 2);
        ctx.closePath();
        ctx.fill();
        ctx.strokeStyle = withAlpha(colorA, n > 26 ? 0.35 : 0.6);
        ctx.lineWidth = n > 26 ? 0.8 : 1.2;
        ctx.stroke();
        // front face disk
        ctx.beginPath();
        ctx.ellipse(edgeR, axisY, rx, ry, 0, 0, TAU);
        ctx.fillStyle = withAlpha(colorA, n > 26 ? 0.18 : 0.26);
        ctx.fill();
        ctx.strokeStyle = withAlpha(colorA, 0.72);
        ctx.lineWidth = n > 26 ? 0.8 : 1.3;
        ctx.stroke();
        ctx.restore();
        if (n === 1) {
          ctx.save();
          ctx.strokeStyle = pal.accent;
          ctx.lineWidth = 1.6;
          ctx.setLineDash([4, 4]);
          ctx.beginPath();
          ctx.moveTo(cx, axisY);
          ctx.lineTo(edgeR, axisY - ry);
          ctx.stroke();
          ctx.restore();
        }
      }

      // silhouette curves y = +-sqrt(x)
      ctx.save();
      ctx.strokeStyle = pal.ink;
      ctx.lineWidth = 2.2;
      ctx.beginPath();
      for (let i = 0; i <= 120; i++) {
        const x = (4 * i) / 120;
        const yy = Math.sqrt(x) / 2.15 * maxRadiusScreen;
        if (i === 0) ctx.moveTo(sx(x), axisY - yy);
        else ctx.lineTo(sx(x), axisY - yy);
      }
      ctx.stroke();
      ctx.beginPath();
      for (let i = 0; i <= 120; i++) {
        const x = (4 * i) / 120;
        const yy = Math.sqrt(x) / 2.15 * maxRadiusScreen;
        if (i === 0) ctx.moveTo(sx(x), axisY + yy);
        else ctx.lineTo(sx(x), axisY + yy);
      }
      ctx.stroke();
      ctx.restore();

      // labels
      ctx.save();
      ctx.font = '700 12px Manrope, sans-serif';
      ctx.fillStyle = pal.ink2;
      ctx.fillText('y = √x  rotated about the x-axis', x0, 20);
      ctx.textAlign = 'center';
      ctx.font = '700 11px JetBrains Mono, monospace';
      ctx.fillStyle = pal.accent;
      ctx.fillText(`n = ${n} disk${n === 1 ? '' : 's'}`, (x0 + x1) / 2, h - 8);
      ctx.restore();
    });

    function refresh() {
      n = clamp(Math.round(n), 1, 40);
      nRange.value = String(n);
      nOut.textContent = String(n);
      const exact = 8 * Math.PI;
      const approx = 8 * Math.PI * (n + 1) / n; // right endpoint sum for f(x)^2 = x on [0,4]
      const err = approx - exact;
      readout.innerHTML = `
        <span class="nx-pill">n = ${n}</span>
        <span class="nx-pill is-accent">sum = ${fmt(approx, 3)} ≈ ${fmt(approx / Math.PI, 3)}π</span>
        <span class="nx-pill is-emerald">exact = 8π ≈ ${fmt(exact, 3)}</span>
        <span class="nx-pill ${err < 0.1 ? 'is-emerald' : 'is-coral'}">error = ${fmt(err, 3)}</span>`;
      caption.innerHTML = `<b>Each disk has radius f(xᵢ) = √xᵢ, so its area is π(f(xᵢ))² = πxᵢ.</b> Summing πxᵢ Δx over n slices gives ${fmt(approx / Math.PI, 3)}π; as n → ∞ the slice thickness → 0 and the Riemann sum becomes V = π∫₀⁴ x dx = 8π ≈ ${fmt(exact, 2)}. Right endpoints overshoot because √x increases.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        phase = (phase + dt / 9) % 1;
        n = 1 + Math.round(39 * Math.min(1, phase / 0.9));
        refresh();
      },
    });
    nRange.addEventListener('input', () => { n = Number(nRange.value); loop.setPlaying(false); refresh(); });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 9. Euler / phasor
// ---------------------------------------------------------------------------
const phasorEuler = {
  id: 'phasor-euler',
  title: "Euler's formula: rotation is a wave in disguise",
  topic: 'Complex numbers · trigonometry',
  lesson: 'complex-euler',
  blurb: 'A point e^(iθ) circles the unit circle at constant speed. Its shadow on the real axis traces cos θ; on the imaginary axis it traces sin θ.',
  prompt: 'Predict: as θ passes π/2, which projection reaches its first peak, and what is e^(iπ/2)?',
  mount(root) {
    let theta = 0.9;
    let dir = 1;

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Rotate</button>
        <label class="nx-range">θ <input type="range" class="nx-t" min="0" max="6.2831853" step="0.01" value="0.9"><output class="nx-t-out">0.90</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="A point rotating on the unit circle projects onto cosine and sine waves"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const tRange = root.querySelector('.nx-t');
    const tOut = root.querySelector('.nx-t-out');

    const painter = createPainter(canvas, (ctx, w, h) => {
      const pal = getPalette(root);
      const R = Math.min(w * 0.16, h * 0.32);
      const cx = 42 + R + 8;
      const cy = h * 0.5;
      // unit circle & axes
      ctx.save();
      ctx.strokeStyle = pal.lineStrong;
      ctx.lineWidth = 1.4;
      ctx.beginPath();
      ctx.arc(cx, cy, R, 0, TAU);
      ctx.stroke();
      ctx.strokeStyle = pal.muted;
      ctx.lineWidth = 1.2;
      ctx.beginPath();
      ctx.moveTo(cx - R - 18, cy); ctx.lineTo(cx + R + 18, cy);
      ctx.moveTo(cx, cy - R - 16); ctx.lineTo(cx, cy + R + 16);
      ctx.stroke();
      ctx.fillStyle = pal.muted;
      ctx.font = '600 11px JetBrains Mono, monospace';
      ctx.textAlign = 'center';
      ctx.fillText('1', cx + R, cy + 16);
      ctx.fillText('−1', cx - R, cy + 16);
      ctx.fillText('i', cx + 12, cy - R + 2);
      ctx.fillText('−i', cx + 14, cy + R);
      ctx.textAlign = 'left';
      ctx.fillText('Re', cx + R + 20, cy + 4);
      ctx.restore();

      const px = cx + R * Math.cos(theta);
      const py = cy - R * Math.sin(theta);
      // angle arc
      ctx.save();
      ctx.strokeStyle = withAlpha(pal.ink2, 0.6);
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      ctx.arc(cx, cy, R * 0.24, 0, -theta, true);
      ctx.stroke();
      ctx.restore();
      // projections
      ctx.save();
      ctx.setLineDash([4, 4]);
      ctx.lineWidth = 1.5;
      ctx.strokeStyle = pal.accent;
      ctx.beginPath();
      ctx.moveTo(px, py); ctx.lineTo(px, cy);
      ctx.stroke();
      ctx.strokeStyle = pal.coral;
      ctx.beginPath();
      ctx.moveTo(px, py); ctx.lineTo(cx, py);
      ctx.stroke();
      ctx.restore();
      // subtle cos/sin axis blobs on circle axis
      ctx.save();
      ctx.fillStyle = pal.accent;
      ctx.beginPath(); ctx.arc(px, cy, 4, 0, TAU); ctx.fill();
      ctx.fillStyle = pal.coral;
      ctx.beginPath(); ctx.arc(cx, py, 4, 0, TAU); ctx.fill();
      ctx.restore();
      // radius vector
      ctx.save();
      ctx.strokeStyle = pal.ink;
      ctx.lineWidth = 2.4;
      ctx.beginPath();
      ctx.moveTo(cx, cy);
      ctx.lineTo(px, py);
      ctx.stroke();
      ctx.fillStyle = pal.ink;
      ctx.beginPath(); ctx.arc(cx, cy, 3.5, 0, TAU); ctx.fill();
      ctx.beginPath(); ctx.arc(px, py, 5.5, 0, TAU); ctx.fill();
      ctx.restore();
      ctx.save();
      ctx.font = '700 12px JetBrains Mono, monospace';
      ctx.fillStyle = pal.ink;
      ctx.textAlign = 'center';
      ctx.fillText('e^(iθ)', px + (Math.cos(theta) >= 0 ? -24 : 24), py + (Math.sin(theta) >= 0 ? -16 : 20));
      ctx.restore();

      // right panel: rolling waves vs theta
      const gx0 = cx + R + 46;
      const gx1 = w - 16;
      const gw = Math.max(60, gx1 - gx0);
      const waveH = Math.min(h * 0.62, 2 * R + 26);
      const wy0 = cy;
      const amp = Math.min(waveH / 2.6, R * 0.9);
      const X = (t) => gx0 + (t / TAU) * gw;
      const Y = (v) => wy0 - v * amp;
      // panel frame
      ctx.save();
      ctx.fillStyle = pal.panel2;
      ctx.strokeStyle = pal.line;
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.roundRect ? ctx.roundRect(gx0 - 8, wy0 - amp - 22, gw + 16, 2 * amp + 44, 12) : ctx.rect(gx0 - 8, wy0 - amp - 22, gw + 16, 2 * amp + 44);
      ctx.fill();
      ctx.stroke();
      // zero line and theta ticks
      ctx.strokeStyle = pal.lineStrong;
      ctx.beginPath();
      ctx.moveTo(gx0, wy0); ctx.lineTo(gx1, wy0);
      ctx.stroke();
      ctx.fillStyle = pal.muted;
      ctx.font = '600 10px JetBrains Mono, monospace';
      ctx.textAlign = 'center';
      for (const [t, lbl] of [[0, '0'], [Math.PI / 2, 'π/2'], [Math.PI, 'π'], [3 * Math.PI / 2, '3π/2'], [TAU, '2π']]) {
        ctx.beginPath();
        ctx.moveTo(X(t), wy0 - 4); ctx.lineTo(X(t), wy0 + 4);
        ctx.stroke();
        ctx.fillText(lbl, X(t), wy0 + amp + 32);
      }
      // curves
      ctx.lineWidth = 2;
      ctx.strokeStyle = pal.accent;
      ctx.beginPath();
      for (let i = 0; i <= 240; i++) {
        const t = (TAU * i) / 240;
        const x = X(t), y = Y(Math.cos(t));
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      }
      ctx.stroke();
      ctx.strokeStyle = pal.coral;
      ctx.beginPath();
      for (let i = 0; i <= 240; i++) {
        const t = (TAU * i) / 240;
        const x = X(t), y = Y(Math.sin(t));
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      }
      ctx.stroke();
      // playhead
      const hx = X(theta);
      ctx.strokeStyle = pal.ink2;
      ctx.lineWidth = 1.4;
      ctx.setLineDash([3, 4]);
      ctx.beginPath();
      ctx.moveTo(hx, wy0 - amp - 12);
      ctx.lineTo(hx, wy0 + amp + 12);
      ctx.stroke();
      ctx.setLineDash([]);
      // moving dots on waves
      const cY = Y(Math.cos(theta));
      const sY = Y(Math.sin(theta));
      ctx.fillStyle = pal.accent;
      ctx.beginPath(); ctx.arc(hx, cY, 5, 0, TAU); ctx.fill();
      ctx.fillStyle = pal.coral;
      ctx.beginPath(); ctx.arc(hx, sY, 5, 0, TAU); ctx.fill();
      // connector from circle point to cos wave at current theta for visual link
      ctx.strokeStyle = withAlpha(pal.accent, 0.35);
      ctx.lineWidth = 1.2;
      ctx.beginPath();
      ctx.moveTo(px, cy);
      ctx.lineTo(hx, cY);
      ctx.stroke();
      ctx.strokeStyle = withAlpha(pal.coral, 0.25);
      ctx.beginPath();
      ctx.moveTo(cx, py);
      ctx.lineTo(hx, sY);
      ctx.stroke();
      // labels
      ctx.font = '700 11px Manrope, sans-serif';
      ctx.textAlign = 'left';
      ctx.fillStyle = pal.accent;
      ctx.fillText('cos θ', gx0, wy0 - amp - 8);
      ctx.fillStyle = pal.coral;
      ctx.fillText('sin θ', gx0 + 58, wy0 - amp - 8);
      ctx.restore();
    });

    function refresh() {
      theta = ((theta % TAU) + TAU) % TAU;
      tRange.value = String(theta);
      tOut.textContent = fmt(theta, 2);
      const c = Math.cos(theta), s = Math.sin(theta);
      readout.innerHTML = `
        <span class="nx-pill is-accent">cos θ = ${fmt(c, 3)}</span>
        <span class="nx-pill is-coral">sin θ = ${fmt(s, 3)}</span>
        <span class="nx-pill">e^(iθ) = ${fmt(c, 2)} ${s >= 0 ? '+' : '−'} ${fmt(Math.abs(s), 2)}i</span>
        <span class="nx-pill is-amber">θ = ${fmt(theta / Math.PI, 2)}π (${fmt(theta * 180 / Math.PI, 0)}°)</span>`;
      caption.innerHTML = `<b>Euler's formula: e^(iθ) = cos θ + i sin θ.</b> θ = ${fmt(theta * 180 / Math.PI, 0)}° puts the point at (${fmt(c, 2)}, ${fmt(s, 2)}) on the unit circle. The blue and coral heights are the two shadows of one rotation — which is why e^(iπ) = −1, e^(iπ/2) = i, and e^(iθ) wraps waves into rotations.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        theta += dir * dt * 1.15;
        if (theta >= TAU) theta -= TAU;
        refresh();
      },
    });
    tRange.addEventListener('input', () => { theta = Number(tRange.value); loop.setPlaying(false); refresh(); });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 10. Modular clock
// ---------------------------------------------------------------------------
const modularClock = {
  id: 'modular-clock',
  title: 'Modular multiplication: orbits on a clock',
  topic: 'Number theory · modular arithmetic',
  lesson: 'nt-modular',
  blurb: 'On a clock with N hours, multiplying by k permutes the residues into cycles. When gcd(k, N) = 1 the map is a permutation; when not, some orbits collapse.',
  prompt: 'Predict for N = 7 and k = 3: starting at 1 and repeatedly multiplying by 3, which residues do you visit before returning to 1?',
  mount(root) {
    let N = 7;
    let k = 3;
    let phase = 0;
    const CYCLE_COLORS = ['#3B63F6', '#FF6B4A', '#0E9E7B', '#855CF8', '#E29212', '#E44C8C', '#0D9FBD', '#64748B', '#B45309', '#4338CA', '#BE123C', '#15803D'];

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Walk orbits</button>
        <label class="nx-range">N <input type="range" class="nx-n" min="5" max="12" step="1" value="7"><output class="nx-n-out">7</output></label>
        <label class="nx-range">k <input type="range" class="nx-k" min="1" max="6" step="1" value="3"><output class="nx-k-out">3</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="A clock of residues with arrows showing multiplication by k and its cycles"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const nRange = root.querySelector('.nx-n');
    const kRange = root.querySelector('.nx-k');
    const nOut = root.querySelector('.nx-n-out');
    const kOut = root.querySelector('.nx-k-out');

    function cyclesOf(n, mult) {
      const seen = new Array(n).fill(false);
      const cycles = [];
      for (let i = 0; i < n; i++) {
        if (seen[i]) continue;
        const cyc = [];
        let cur = i;
        while (!seen[cur]) {
          seen[cur] = true;
          cyc.push(cur);
          cur = (cur * mult) % n;
        }
        cycles.push(cyc);
      }
      return cycles;
    }

    const painter = createPainter(canvas, (ctx, w, h) => {
      const pal = getPalette(root);
      const cx = w * 0.31;
      const cy = h * 0.5;
      const R = Math.min(w * 0.235, h * 0.37);
      const cycles = cyclesOf(N, k);
      const pos = (r) => {
        const a = -Math.PI / 2 + (TAU * r) / N;
        return [cx + R * Math.cos(a), cy + R * Math.sin(a)];
      };
      // clock ring
      ctx.save();
      ctx.strokeStyle = pal.lineStrong;
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.arc(cx, cy, R, 0, TAU);
      ctx.stroke();
      // tick dots
      for (let i = 0; i < N; i++) {
        const [x, y] = pos(i);
        ctx.fillStyle = pal.panel;
        ctx.strokeStyle = pal.lineStrong;
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        ctx.arc(x, y, 14, 0, TAU);
        ctx.fill();
        ctx.stroke();
        ctx.fillStyle = pal.ink;
        ctx.font = '700 12px JetBrains Mono, monospace';
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText(String(i), x, y + 0.5);
      }
      ctx.restore();

      // draw cycle arcs/chords
      cycles.forEach((cyc, ci) => {
        const col = CYCLE_COLORS[ci % CYCLE_COLORS.length];
        const len = cyc.length;
        if (len === 1) {
          const [x, y] = pos(cyc[0]);
          ctx.save();
          ctx.strokeStyle = col;
          ctx.lineWidth = 2.4;
          ctx.beginPath();
          ctx.arc(x, y, 19 + 3 * Math.sin(phase * TAU * 1.2 + ci), 0, TAU);
          ctx.stroke();
          ctx.restore();
          return;
        }
        for (let j = 0; j < len; j++) {
          const from = cyc[j], to = cyc[(j + 1) % len];
          const [x0, y0] = pos(from);
          const [x1, y1] = pos(to);
          // curve control point pulled slightly toward center or away for directed loop
          const mx = (x0 + x1) / 2, my = (y0 + y1) / 2;
          const pull = len === 2 ? 0.18 : 0.34;
          const qx = lerp(mx, cx, pull);
          const qy = lerp(my, cy, pull);
          ctx.save();
          ctx.strokeStyle = withAlpha(col, 0.72);
          ctx.lineWidth = 2.2;
          ctx.beginPath();
          ctx.moveTo(x0, y0);
          ctx.quadraticCurveTo(qx, qy, x1, y1);
          ctx.stroke();
          // arrowhead near the end
          const t = 0.82;
          const ax = (1 - t) * (1 - t) * x0 + 2 * (1 - t) * t * qx + t * t * x1;
          const ay = (1 - t) * (1 - t) * y0 + 2 * (1 - t) * t * qy + t * t * y1;
          const bx = 2 * (1 - t) * (qx - x0) + 2 * t * (x1 - qx);
          const by = 2 * (1 - t) * (qy - y0) + 2 * t * (y1 - qy);
          const ang = Math.atan2(by, bx);
          ctx.fillStyle = col;
          ctx.beginPath();
          ctx.moveTo(ax + 6 * Math.cos(ang), ay + 6 * Math.sin(ang));
          ctx.lineTo(ax + 6 * Math.cos(ang + 2.5), ay + 6 * Math.sin(ang + 2.5));
          ctx.lineTo(ax + 6 * Math.cos(ang - 2.5), ay + 6 * Math.sin(ang - 2.5));
          ctx.closePath();
          ctx.fill();
          ctx.restore();
        }
        // moving bead along each cycle
        const fpos = (phase * len) % len;
        const idx = Math.floor(fpos);
        const frac = fpos - idx;
        const [ax, ay] = pos(cyc[idx % len]);
        const [bx, by] = pos(cyc[(idx + 1) % len]);
        const mx = (ax + bx) / 2, my = (ay + by) / 2;
        const pull = len === 2 ? 0.18 : 0.34;
        const qx = lerp(mx, cx, pull), qy = lerp(my, cy, pull);
        const bx2 = (1 - frac) * (1 - frac) * ax + 2 * (1 - frac) * frac * qx + frac * frac * bx;
        const by2 = (1 - frac) * (1 - frac) * ay + 2 * (1 - frac) * frac * qy + frac * frac * by;
        ctx.save();
        ctx.shadowColor = col;
        ctx.shadowBlur = 12;
        ctx.fillStyle = col;
        ctx.beginPath();
        ctx.arc(bx2, by2, 5.4, 0, TAU);
        ctx.fill();
        ctx.restore();
      });

      // right panel: list cycles
      const tx = w * 0.6;
      const avail = Math.max(80, w - tx - 12);
      ctx.save();
      ctx.fillStyle = pal.ink2;
      ctx.font = '700 11px Manrope, sans-serif';
      ctx.textAlign = 'left';
      ctx.fillText('Multiplication by k mod N', tx, 34);
      ctx.fillStyle = pal.ink;
      ctx.font = '700 20px JetBrains Mono, monospace';
      ctx.fillText(`${k}·n  mod ${N}`, tx, 60);
      ctx.font = '600 10.5px Manrope, sans-serif';
      ctx.fillStyle = pal.muted;
      ctx.fillText(`${cycles.length} cycle${cycles.length === 1 ? '' : 's'} · ${gcd(k, N) === 1 ? 'bijection' : `not injective (gcd ${gcd(k, N)})`}`, tx, 79);
      const maxRows = Math.min(cycles.length, 7);
      for (let i = 0; i < maxRows; i++) {
        const cyc = cycles[i];
        const col = CYCLE_COLORS[i % CYCLE_COLORS.length];
        const y = 108 + i * 24;
        ctx.fillStyle = col;
        ctx.beginPath();
        ctx.arc(tx + 5, y - 4, 4, 0, TAU);
        ctx.fill();
        let text = cyc.length === 1 ? `(${cyc[0]}) fixed` : cyc.join('→') + `→${cyc[0]}`;
        ctx.font = '600 10.5px JetBrains Mono, monospace';
        let truncated = false;
        while (text.length > 4 && ctx.measureText(text).width > avail - 16) { text = text.slice(0, -2); truncated = true; }
        if (truncated) text += '…';
        ctx.fillStyle = pal.ink;
        ctx.fillText(text, tx + 16, y);
      }
      if (cycles.length > 7) {
        ctx.fillStyle = pal.muted;
        ctx.font = '600 10.5px Manrope, sans-serif';
        ctx.fillText(`+ ${cycles.length - 7} more cycles`, tx + 16, 108 + 7 * 24);
      }
      ctx.restore();
    });

    function refresh() {
      N = clamp(Math.round(N), 5, 12);
      k = clamp(Math.round(k), 1, N - 1);
      nRange.value = String(N);
      nOut.textContent = String(N);
      kRange.max = String(N - 1);
      kRange.value = String(k);
      kOut.textContent = String(k);
      const cycles = cyclesOf(N, k);
      const fixed = cycles.filter((c) => c.length === 1).length;
      readout.innerHTML = `
        <span class="nx-pill">N = ${N}, k = ${k}</span>
        <span class="nx-pill is-accent">${cycles.length} orbit${cycles.length === 1 ? '' : 's'}</span>
        <span class="nx-pill">${fixed} fixed point${fixed === 1 ? '' : 's'}</span>
        <span class="nx-pill ${gcd(k, N) === 1 ? 'is-emerald' : 'is-coral'}">gcd(k, N) = ${gcd(k, N)}</span>`;
      const nonFixed = cycles.filter((c) => c.length > 1);
      const longest = nonFixed.reduce((m, c) => Math.max(m, c.length), 1);
      caption.innerHTML = gcd(k, N) === 1
        ? `<b>k = ${k} is coprime to N = ${N}, so multiplication by ${k} is a permutation of the clock.</b> Starting anywhere and multiplying repeatedly walks an orbit, returning to the start after at most ${longest} steps. Fermat's little theorem says for prime N the nonzero residues form one orbit under some k; here the orbit lengths tell the story.`
        : `<b>gcd(${k}, ${N}) = ${gcd(k, N)} > 1, so multiplication by ${k} is not invertible mod ${N}.</b> Distinct starting residues can merge (for instance 0 is always fixed), and the cycles have different lengths — that's the failure of unique division modulo a non-coprime multiplier.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        phase += dt * 0.24;
        painter.requestRender();
      },
    });
    nRange.addEventListener('input', () => { N = Number(nRange.value); k = Math.min(k, N - 1); phase = 0; loop.setPlaying(false); refresh(); });
    kRange.addEventListener('input', () => { k = Number(kRange.value); phase = 0; loop.setPlaying(false); refresh(); });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 11. Euler characteristic (K4 graph)
// ---------------------------------------------------------------------------
const eulerCharacteristic = {
  id: 'euler-characteristic',
  title: 'Why V − E + F = 2: each edge closes one face',
  topic: 'Graph theory · planar graphs',
  lesson: 'graphs-euler',
  blurb: 'Start with a spanning tree: 4 vertices, 3 edges, 1 face. Add the remaining edges one by one. Every new edge adds exactly one new face, so V − E + F never changes.',
  prompt: 'Predict: before pressing play there are V = 4, E = 3, F = 1. After all three remaining edges are added, E jumps to 6 — what must F be to keep V − E + F = 2?',
  mount(root) {
    let step = 0;
    let phase = 0;
    const STEPS = 3;

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Add edges</button>
        <label class="nx-range">step <input type="range" class="nx-step" min="0" max="3" step="1" value="0"><output class="nx-step-out">0</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="Building a planar K4 graph edge by edge while tracking vertices, edges and faces"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const stepRange = root.querySelector('.nx-step');
    const stepOut = root.querySelector('.nx-step-out');

    const painter = createPainter(canvas, (ctx, w, h) => {
      const pal = getPalette(root);
      const cx = w * 0.52;
      const top = h * 0.14;
      const bottom = h * 0.89;
      const half = Math.min(w * 0.23, (bottom - top) * 0.52);
      const pts = {
        A: [cx, top],
        B: [cx - half, bottom],
        C: [cx + half, bottom],
        D: [cx, bottom - (bottom - top) * 0.38],
      };
      const fillPoly = (names, color, alpha) => {
        ctx.save();
        ctx.beginPath();
        names.forEach((n, i) => { const [x, y] = pts[n]; if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y); });
        ctx.closePath();
        ctx.fillStyle = withAlpha(color, alpha);
        ctx.fill();
        ctx.restore();
      };
      // faces appear as edges are added
      if (step >= 1 && step < 3) fillPoly(['A', 'B', 'C'], pal.accent, 0.12);
      if (step >= 2) fillPoly(['A', 'B', 'D'], pal.violet, 0.22);
      if (step >= 3) {
        fillPoly(['B', 'C', 'D'], pal.emerald, 0.24);
        fillPoly(['A', 'C', 'D'], pal.amber, 0.2);
      }

      const treeEdges = [['A', 'B'], ['A', 'C'], ['A', 'D']];
      const extraEdges = [['B', 'C'], ['B', 'D'], ['C', 'D']];
      const drawEdge = (a, b, color, width, dash = null, glow = false) => {
        const [x0, y0] = pts[a], [x1, y1] = pts[b];
        ctx.save();
        if (glow) { ctx.shadowColor = color; ctx.shadowBlur = 14; }
        ctx.strokeStyle = color;
        ctx.lineWidth = width;
        ctx.lineCap = 'round';
        if (dash) ctx.setLineDash(dash);
        ctx.beginPath();
        ctx.moveTo(x0, y0);
        ctx.lineTo(x1, y1);
        ctx.stroke();
        ctx.restore();
      };
      treeEdges.forEach(([a, b]) => drawEdge(a, b, pal.ink2, 2.4, null, false));
      extraEdges.forEach(([a, b], i) => {
        if (i < step) {
          const isLatest = i === step - 1;
          drawEdge(a, b, isLatest ? pal.coral : pal.ink, isLatest ? 4.2 : 2.6, null, isLatest);
        } else if (i === step) {
          // preview ghost of next edge
          drawEdge(a, b, withAlpha(pal.muted, 0.35), 1.4, [4, 6]);
        }
      });

      // vertex dots + labels
      for (const [name, [x, y]] of Object.entries(pts)) {
        ctx.save();
        ctx.fillStyle = pal.ink;
        ctx.strokeStyle = pal.panel;
        ctx.lineWidth = 2.5;
        ctx.beginPath();
        ctx.arc(x, y, 7, 0, TAU);
        ctx.fill();
        ctx.stroke();
        ctx.fillStyle = pal.ink;
        ctx.font = '700 12px Manrope, sans-serif';
        ctx.textAlign = 'center';
        const offY = name === 'A' ? -14 : name === 'B' || name === 'C' ? 20 : 4;
        const offX = name === 'B' ? -14 : name === 'C' ? 14 : name === 'D' ? 14 : 0;
        ctx.fillText(name, x + offX, y + offY);
        ctx.restore();
      }

      // step annotation
      ctx.save();
      ctx.font = '700 11px Manrope, sans-serif';
      ctx.textAlign = 'left';
      ctx.fillStyle = pal.muted;
      if (step === 0) ctx.fillText('spanning tree: no cycle yet, F = 1', 14, 20);
      else {
        const labels = ['', 'add BC → cycle ABC → +1 face', 'add BD → cycle ABD → +1 face', 'add CD → cycle BCD (and ACD) → +1 face'];
        ctx.fillStyle = pal.accent;
        ctx.fillText(labels[step], 14, 20);
      }
      ctx.restore();
    });

    function refresh() {
      step = clamp(Math.round(step), 0, STEPS);
      stepRange.value = String(step);
      stepOut.textContent = String(step);
      const V = 4, E = 3 + step, F = 1 + step;
      readout.innerHTML = `
        <span class="nx-pill">V = ${V}</span>
        <span class="nx-pill">E = ${E}</span>
        <span class="nx-pill is-emerald">F = ${F}</span>
        <span class="nx-pill is-accent">V − E + F = ${V} − ${E} + ${F} = ${V - E + F}</span>`;
      caption.innerHTML = step === 0
        ? `<b>A connected tree has V = 4, E = 3 and F = 1 (only the outer face).</b> Now add the missing edges one at a time; each one closes a new loop and splits a face in two.`
        : `<b>Adding edge ${step} increases E by 1 and F by 1 simultaneously.</b> So V − E + F = 4 − ${E} + ${F} = 2 stays constant. In general each independent cycle adds one face: F = E − V + 2, hence V − E + F = 2 for every connected planar graph.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        phase += dt;
        if (phase > 1.15) {
          phase = 0;
          step = step >= STEPS ? 0 : step + 1;
          refresh();
        }
      },
    });
    stepRange.addEventListener('input', () => { step = Number(stepRange.value); loop.setPlaying(false); refresh(); });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 12. Pythagoras rearrangement
// ---------------------------------------------------------------------------
const pythagorasPieces = {
  id: 'pythagoras-pieces',
  title: 'Proof without words: a² + b² = c²',
  topic: 'Geometry · visual proof',
  lesson: 'geometry-pythagoras',
  blurb: 'Four copies of the same 3–4–5 right triangle sit inside a 7×7 square. Rearranged, they leave a tilted 5×5 square instead of 3² + 4² — the empty area must be equal.',
  prompt: 'Predict: the four triangles never change size. If they leave 3² + 4² at rest, what area must they leave when rearranged around the tilted square?',
  mount(root) {
    const A = 3, B = 4, S = A + B, C = 5;
    // Each triangle ordered [right-angle, short-leg (length a), long-leg (length b)]
    const triA = [
      [[A, A], [0, A], [A, S]],
      [[0, S], [A, S], [0, A]],
      [[A, 0], [A, A], [S, 0]],
      [[S, A], [S, 0], [A, A]],
    ];
    const triB = [
      [[S, 0], [S, A], [A, 0]],     // bottom-right
      [[S, S], [B, S], [S, A]],     // top-right
      [[0, S], [0, B], [B, S]],     // top-left
      [[0, 0], [A, 0], [0, B]],     // bottom-left
    ];
    const COLORS = ['#FF6B4A', '#E29212', '#0E9E7B', '#855CF8'];

    // Build minimum-centroid-motion pairing of triangles between the two arrangements.
    function centroid(t) { return [(t[0][0] + t[1][0] + t[2][0]) / 3, (t[0][1] + t[1][1] + t[2][1]) / 3]; }
    const centroidsA = triA.map(centroid);
    const centroidsB = triB.map(centroid);
    const perms = [];
    (function permute(arr, cur = []) {
      if (!arr.length) { perms.push(cur); return; }
      arr.forEach((x, i) => permute([...arr.slice(0, i), ...arr.slice(i + 1)], [...cur, x]));
    })([0, 1, 2, 3]);
    let best = perms[0], bestCost = Infinity;
    for (const perm of perms) {
      let cost = 0;
      for (let i = 0; i < 4; i++) {
        const a = centroidsA[i], b = centroidsB[perm[i]];
        cost += (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2;
      }
      if (cost < bestCost) { bestCost = cost; best = perm; }
    }
    const pairs = triA.map((from, i) => ({ from, to: triB[best[i]], color: COLORS[i] }));

    // 2x2 linear part mapping from triangle to target
    function affineFor(from, to) {
      const [p0, p1, p2] = from;
      const [q0, q1, q2] = to;
      const a1 = p1[0] - p0[0], b1 = p1[1] - p0[1];
      const c1 = p2[0] - p0[0], d1 = p2[1] - p0[1];
      const det = a1 * d1 - b1 * c1;
      const e1 = q1[0] - q0[0], f1 = q1[1] - q0[1];
      const g1 = q2[0] - q0[0], h1 = q2[1] - q0[1];
      // M * [[a1,c1],[b1,d1]] = [[e1,g1],[f1,h1]]
      const m00 = (e1 * d1 - g1 * b1) / det;
      const m01 = (g1 * a1 - e1 * c1) / det;
      const m10 = (f1 * d1 - h1 * b1) / det;
      const m11 = (h1 * a1 - f1 * c1) / det;
      const tx = q0[0] - (m00 * p0[0] + m01 * p0[1]);
      const ty = q0[1] - (m10 * p0[0] + m11 * p0[1]);
      return { m00, m01, m10, m11, tx, ty };
    }
    const maps = pairs.map(({ from, to }) => affineFor(from, to));

    let t = 0;
    let dir = 1;

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Rearrange</button>
        <label class="nx-range">rearrange <input type="range" class="nx-t" min="0" max="1" step="0.01" value="0"><output class="nx-t-out">0%</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="Four right triangles rearranged inside a big square demonstrating a squared plus b squared equals c squared"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const tRange = root.querySelector('.nx-t');
    const tOut = root.querySelector('.nx-t-out');

    const painter = createPainter(canvas, (ctx, w, h) => {
      const pal = getPalette(root);
      const size = Math.min(w * 0.70, h - 50);
      const ox = (w - size) / 2;
      const oy = (h - size) / 2 - 2;
      const sc = size / S;
      const X = (x) => ox + x * sc;
      const Y = (y) => oy + (S - y) * sc;

      // outer square
      ctx.save();
      ctx.fillStyle = pal.panel2;
      ctx.strokeStyle = pal.ink;
      ctx.lineWidth = 2.2;
      ctx.beginPath();
      ctx.roundRect ? ctx.roundRect(ox, oy, size, size, 4) : ctx.rect(ox, oy, size, size);
      ctx.fill();
      ctx.stroke();
      ctx.restore();

      const fadeA = clamp(1 - t * 1.9, 0, 1);
      const fadeB = clamp(t * 1.9 - 0.9, 0, 1);
      // Squares in arrangement A
      if (fadeA > 0.01) {
        ctx.save();
        ctx.globalAlpha = fadeA;
        ctx.fillStyle = withAlpha(pal.accent, 0.18);
        ctx.strokeStyle = pal.accent;
        ctx.lineWidth = 1.6;
        ctx.fillRect(X(0), Y(A), A * sc, A * sc);
        ctx.strokeRect(X(0), Y(A), A * sc, A * sc);
        ctx.fillStyle = withAlpha(pal.emerald, 0.18);
        ctx.strokeStyle = pal.emerald;
        ctx.fillRect(X(A), Y(S), B * sc, B * sc);
        ctx.strokeRect(X(A), Y(S), B * sc, B * sc);
        ctx.fillStyle = pal.accent;
        ctx.font = '700 16px JetBrains Mono, monospace';
        ctx.textAlign = 'center';
        ctx.fillText('a² = 9', X(A / 2), Y(A / 2) + 5);
        ctx.fillStyle = pal.emerald;
        ctx.fillText('b² = 16', X(A + B / 2), Y(A + B / 2) + 5);
        ctx.restore();
      }
      // Tilted square c² in arrangement B
      if (fadeB > 0.01) {
        ctx.save();
        ctx.globalAlpha = fadeB;
        ctx.fillStyle = withAlpha(pal.accent, 0.18);
        ctx.strokeStyle = pal.accent;
        ctx.lineWidth = 1.8;
        ctx.beginPath();
        const sq = [[A, 0], [S, A], [B, S], [0, B]];
        sq.forEach(([x, y], i) => { if (i === 0) ctx.moveTo(X(x), Y(y)); else ctx.lineTo(X(x), Y(y)); });
        ctx.closePath();
        ctx.fill();
        ctx.stroke();
        ctx.fillStyle = pal.accent;
        ctx.font = '700 16px JetBrains Mono, monospace';
        ctx.textAlign = 'center';
        ctx.fillText('c² = 25', X(3.5), Y(3.5) + 5);
        ctx.restore();
      }

      // Triangles with interpolated affine transform
      pairs.forEach((pair, i) => {
        const m = maps[i];
        const e = easeInOut(t);
        const m00 = lerp(1, m.m00, e), m01 = lerp(0, m.m01, e);
        const m10 = lerp(0, m.m10, e), m11 = lerp(1, m.m11, e);
        const tx = lerp(0, m.tx, e), ty = lerp(0, m.ty, e);
        const pts = pair.from.map(([x, y]) => [m00 * x + m01 * y + tx, m10 * x + m11 * y + ty]);
        ctx.save();
        ctx.beginPath();
        pts.forEach(([x, y], j) => { if (j === 0) ctx.moveTo(X(x), Y(y)); else ctx.lineTo(X(x), Y(y)); });
        ctx.closePath();
        ctx.fillStyle = withAlpha(pair.color, 0.68);
        ctx.fill();
        ctx.strokeStyle = pal.panel;
        ctx.lineWidth = 1.6;
        ctx.stroke();
        // right-angle marker at first vertex
        const [p0, p1, p2] = pts;
        const u1 = [(p1[0] - p0[0]) / A, (p1[1] - p0[1]) / A];
        const u2 = [(p2[0] - p0[0]) / B, (p2[1] - p0[1]) / B];
        const mark = 0.34;
        ctx.beginPath();
        ctx.moveTo(X(p0[0] + u1[0] * mark), Y(p0[1] + u1[1] * mark));
        ctx.lineTo(X(p0[0] + u1[0] * mark + u2[0] * mark), Y(p0[1] + u1[1] * mark + u2[1] * mark));
        ctx.lineTo(X(p0[0] + u2[0] * mark), Y(p0[1] + u2[1] * mark));
        ctx.strokeStyle = pal.panel;
        ctx.lineWidth = 1.5;
        ctx.stroke();
        ctx.restore();
      });

      // outer labels a+b and a/b
      ctx.save();
      ctx.fillStyle = pal.ink2;
      ctx.font = '700 11px JetBrains Mono, monospace';
      ctx.textAlign = 'center';
      ctx.fillText(`side a + b = ${S}`, X(S / 2), oy + size + 18);
      ctx.restore();
    });

    function refresh() {
      t = clamp(t, 0, 1);
      tRange.value = String(t);
      tOut.textContent = `${Math.round(t * 100)}%`;
      const leftArea = A * A + B * B;
      const rightArea = C * C;
      readout.innerHTML = `
        <span class="nx-pill is-coral">4 triangles = 4 · ½ab = 24</span>
        <span class="nx-pill ${t < 0.5 ? 'is-accent' : ''}">a² + b² = ${leftArea}</span>
        <span class="nx-pill ${t >= 0.5 ? 'is-accent' : ''}">c² = ${rightArea}</span>
        <span class="nx-pill is-emerald">49 − 24 = ${leftArea} = ${rightArea}</span>`;
      caption.innerHTML = t < 0.04
        ? `<b>Arrangement A:</b> four congruent right triangles (legs 3 and 4) cover everything except two squares of area 3² = 9 and 4² = 16. Uncovered area = <b>25</b>.`
        : t > 0.96
          ? `<b>Arrangement B:</b> the same four triangles leave only the tilted square of side 5, area 5² = <b>25</b>. Since the triangles and the outer 7×7 square did not change, the empty areas are equal: <b>a² + b² = c²</b>.`
          : `<b>Nothing is added or removed — only rearranged.</b> Watch the four triangles glide; the uncovered area at both ends is 25, so a² + b² = c².`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        t += dir * dt * 0.34;
        if (t >= 1) { t = 1; dir = -1; }
        if (t <= 0) { t = 0; dir = 1; }
        refresh();
      },
      labelPlay: '▶ Rearrange',
    });
    tRange.addEventListener('input', () => { t = Number(tRange.value); loop.setPlaying(false); refresh(); });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

export const EXTRA_ANIMATIONS = [
  solidRevolution,
  phasorEuler,
  modularClock,
  eulerCharacteristic,
  pythagorasPieces,
];
