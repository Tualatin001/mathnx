/* Calculus animated explanations (7 interactive canvases).
 * Each entry exports { id, title, topic, lesson, blurb, prompt, mount(root) }.
 */
import {
  clamp, lerp, easeInOut, TAU, getPalette, withAlpha, createPainter, makePlot, createLoop, fmt, escapeHTML,
} from './core.js';

function shell(html) {
  return `<div class="nx-stage">${html.stage}</div>${html.controls}<div class="nx-readout">${html.readout}</div><div class="nx-caption">${html.caption}</div>`;
}

// ---------------------------------------------------------------------------
// 1. Secant -> tangent
// ---------------------------------------------------------------------------
const secantToTangent = {
  id: 'secant-to-tangent',
  title: 'Secant → tangent: the derivative is a limit',
  topic: 'Derivatives · limits',
  lesson: 'calc-derivatives',
  blurb: 'Drag the secant point Q toward P. The slope Δy/Δx settles onto the tangent slope f′(a) — that limit is the derivative.',
  prompt: 'Predict first: for f(x) = x² at a = 1, what number should the secant slope approach as h → 0?',
  mount(root) {
    const curves = {
      square: { label: 'x²', f: (x) => x * x, df: (x) => 2 * x, bounds: { xmin: -2.2, xmax: 2.2, ymin: -1.6, ymax: 5.2 }, aMin: -1.4, aMax: 1.2, hMax: 1.2, ticksX: [-2, -1, 0, 1, 2], ticksY: [0, 2, 4] },
      cubic: { label: 'x³', f: (x) => x * x * x, df: (x) => 3 * x * x, bounds: { xmin: -1.8, xmax: 1.8, ymin: -3.4, ymax: 3.4 }, aMin: -1.0, aMax: 0.6, hMax: 0.8, ticksX: [-1, 0, 1], ticksY: [-2, 0, 2] },
      sin: { label: 'sin x', f: (x) => Math.sin(x), df: (x) => Math.cos(x), bounds: { xmin: -2.8, xmax: 2.8, ymin: -1.7, ymax: 1.7 }, aMin: -1.7, aMax: 1.1, hMax: 1.3, ticksX: [-2, -1, 0, 1, 2], ticksY: [-1, 0, 1] },
    };
    let key = 'square';
    let a = 1;
    let h = 0.8;
    let phase = 0;

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Play</button>
        <div class="nx-seg" role="group" aria-label="Choose curve">
          <button data-curve="square" class="is-active">x²</button>
          <button data-curve="cubic">x³</button>
          <button data-curve="sin">sin x</button>
        </div>
        <label class="nx-range">a <input type="range" class="nx-a" min="-1.4" max="1.2" step="0.05" value="1"><output class="nx-a-out">1.00</output></label>
        <label class="nx-range">h <input type="range" class="nx-h" min="0.04" max="1.2" step="0.01" value="0.8"><output class="nx-h-out">0.80</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="A secant line through P and Q on a curve approaches the tangent at P"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const aRange = root.querySelector('.nx-a');
    const hRange = root.querySelector('.nx-h');
    const aOut = root.querySelector('.nx-a-out');
    const hOut = root.querySelector('.nx-h-out');
    const curveBtns = [...root.querySelectorAll('[data-curve]')];

    const painter = createPainter(canvas, (ctx, w, hgt) => {
      const c = curves[key];
      const pal = getPalette(root);
      const pad = { l: 42, r: 18, t: 18, b: 30 };
      const map = makePlot(w, hgt, pad, c.bounds);
      map.grid(ctx, pal, { stepX: 0.5, stepY: 0.5, alpha: 0.5 });
      map.axes(ctx, pal, { tickX: c.ticksX, tickY: c.ticksY });
      map.curve(ctx, c.f, { color: pal.accent, width: 2.8 });

      const x0 = a;
      const y0 = c.f(x0);
      const x1 = a + h;
      const y1 = c.f(x1);
      const slopeSec = (y1 - y0) / h;
      const slopeTan = c.df(x0);
      const sxmin = c.bounds.xmin + 0.1;
      const sxmax = c.bounds.xmax - 0.1;

      map.clip(ctx, () => {
        // secant extended across the viewport
        map.line(ctx, sxmin, y0 + slopeSec * (sxmin - x0), sxmax, y0 + slopeSec * (sxmax - x0), pal.coral, 2.1, [7, 5]);
        // tangent at P
        map.line(ctx, sxmin, y0 + slopeTan * (sxmin - x0), sxmax, y0 + slopeTan * (sxmax - x0), pal.emerald, 2.6);
        // rise / run triangle
        map.line(ctx, x0, y0, x1, y0, pal.muted, 1.3, [3, 4]);
        map.line(ctx, x1, y0, x1, y1, pal.muted, 1.3, [3, 4]);
      });

      // labels
      map.label(ctx, lerp(x0, x1, 0.5), y0, 'Δx = h', pal.muted, { align: 'center', offsetY: y1 >= y0 ? 13 : -13, font: '600 11px JetBrains Mono, monospace' });
      map.label(ctx, x1, lerp(y0, y1, 0.5), 'Δy', pal.muted, { align: 'right', offsetX: -6, font: '600 11px JetBrains Mono, monospace' });

      map.dot(ctx, x0, y0, { radius: 6, fill: pal.emerald, stroke: pal.panel, strokeWidth: 2.4 });
      map.label(ctx, x0, y0, 'P', pal.emerald, { offsetX: -16, offsetY: -10, align: 'center', bg: pal.panel });
      map.dot(ctx, x1, y1, { radius: 5.5, fill: pal.coral, stroke: pal.panel, strokeWidth: 2.4 });
      map.label(ctx, x1, y1, 'Q', pal.coral, { offsetX: 15, offsetY: -10, align: 'center', bg: pal.panel });

      // legend top-left
      ctx.save();
      ctx.font = '600 11px Manrope, sans-serif';
      ctx.fillStyle = pal.emerald;
      ctx.fillText('tangent slope = f′(a)', map.p.l + 10, map.p.t + 14);
      ctx.fillStyle = pal.coral;
      ctx.fillText('secant slope = Δy/Δx', map.p.l + 10, map.p.t + 30);
      ctx.restore();
    });

    function refresh() {
      const c = curves[key];
      const x0 = a;
      const y0 = c.f(x0);
      const x1 = a + h;
      const y1 = c.f(x1);
      const slopeSec = (y1 - y0) / h;
      const slopeTan = c.df(x0);
      aRange.min = String(c.aMin);
      aRange.max = String(c.aMax);
      hRange.max = String(c.hMax);
      a = clamp(a, c.aMin, c.aMax);
      h = clamp(h, 0.04, c.hMax);
      aRange.value = String(a);
      hRange.value = String(h);
      aOut.textContent = fmt(a, 2);
      hOut.textContent = fmt(h, 2);
      const close = h < 0.09;
      readout.innerHTML = `
        <span class="nx-pill">P = (${fmt(x0, 2)}, ${fmt(y0, 2)})</span>
        <span class="nx-pill is-coral">secant = ${fmt(slopeSec, 3)}</span>
        <span class="nx-pill is-emerald">f′(${fmt(x0, 2)}) = ${fmt(slopeTan, 3)}</span>
        <span class="nx-pill ${close ? 'is-emerald' : ''}">gap = ${fmt(Math.abs(slopeSec - slopeTan), 4)}</span>`;
      caption.innerHTML = close
        ? `<b>The secant has become the tangent.</b> With h = ${fmt(h, 2)}, Δy/Δx = ${fmt(slopeSec, 4)} is within ${fmt(Math.abs(slopeSec - slopeTan), 4)} of f′(${fmt(x0, 2)}) = ${fmt(slopeTan, 4)}.`
        : `Q sits h = ${fmt(h, 2)} to the right of P. The dashed secant rises ${fmt(y1 - y0, 2)} while running ${fmt(h, 2)} — the slope is ${fmt(slopeSec, 3)}. Watch it slide toward the green tangent (${fmt(slopeTan, 3)}).`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        phase = (phase + dt / 5.2) % 1;
        const c = curves[key];
        // decay h exponentially then reset gently
        h = 0.04 + (c.hMax - 0.04) * Math.pow(1 - phase, 2.2);
        refresh();
      },
    });

    aRange.addEventListener('input', () => { a = Number(aRange.value); loop.setPlaying(false); refresh(); });
    hRange.addEventListener('input', () => { h = Number(hRange.value); loop.setPlaying(false); refresh(); });
    curveBtns.forEach((btn) => btn.addEventListener('click', () => {
      key = btn.dataset.curve;
      curveBtns.forEach((b) => b.classList.toggle('is-active', b === btn));
      const c = curves[key];
      a = clamp(key === 'sin' ? 0.6 : key === 'cubic' ? 0.4 : 1, c.aMin, c.aMax);
      h = Math.min(0.8, c.hMax);
      phase = 0;
      loop.setPlaying(false);
      refresh();
    }));

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 2. Riemann sums
// ---------------------------------------------------------------------------
const riemannSums = {
  id: 'riemann-sums',
  title: 'Riemann sums: rectangles becoming area',
  topic: 'Integration · accumulation',
  lesson: 'calc-integrals',
  blurb: 'One rectangle, then two, then forty. The staircase hugs the curve and its total settles onto the exact integral.',
  prompt: 'Before sliding: f(x) = 0.4x² + 0.8 is increasing on [0, 3]. Will left rectangles overestimate or underestimate the area?',
  mount(root) {
    const f = (x) => 0.4 * x * x + 0.8;
    const exact = 6.0;
    let n = 4;
    let mode = 'left';
    let phase = 0;

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Play</button>
        <label class="nx-range">rectangles <input type="range" class="nx-n" min="1" max="40" step="1" value="4"><output class="nx-n-out">4</output></label>
        <div class="nx-seg" role="group" aria-label="Rectangle sample point">
          <button data-mode="left" class="is-active">Left</button>
          <button data-mode="right">Right</button>
          <button data-mode="mid">Midpoint</button>
        </div>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="Rectangles under a parabola approximate the area as the number of rectangles grows"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const nRange = root.querySelector('.nx-n');
    const nOut = root.querySelector('.nx-n-out');
    const modeBtns = [...root.querySelectorAll('[data-mode]')];

    function rectangleSum(count, how) {
      const dx = 3 / count;
      let total = 0;
      for (let i = 0; i < count; i++) {
        const xL = i * dx;
        const xR = xL + dx;
        const xm = how === 'left' ? xL : how === 'right' ? xR : (xL + xR) / 2;
        total += f(xm) * dx;
      }
      return total;
    }

    const painter = createPainter(canvas, (ctx, w, h) => {
      const pal = getPalette(root);
      const map = makePlot(w, h, { l: 42, r: 20, t: 22, b: 32 }, { xmin: -0.06, xmax: 3.1, ymin: -0.2, ymax: 5.4 });
      map.grid(ctx, pal, { stepX: 0.5, stepY: 1, alpha: 0.55 });
      map.axes(ctx, pal, { tickX: [0, 1, 2, 3], tickY: [0, 2, 4] });
      const dx = 3 / n;
      const rects = [];
      for (let i = 0; i < n; i++) {
        const xL = i * dx;
        const xR = xL + dx;
        const xm = mode === 'left' ? xL : mode === 'right' ? xR : (xL + xR) / 2;
        const height = f(xm);
        rects.push({ xL, xR, height, xm });
      }
      // rectangles
      rects.forEach((r, i) => {
        const px = map.X(r.xL);
        const pw = map.X(r.xR) - map.X(r.xL);
        const py = map.Y(r.height);
        const hh = map.Y(0) - py;
        ctx.save();
        ctx.fillStyle = withAlpha(i % 2 ? pal.violet : pal.accent, n > 24 ? 0.16 : 0.24);
        ctx.fillRect(px, py, pw, hh);
        if (n <= 30) {
          ctx.strokeStyle = withAlpha(i % 2 ? pal.violet : pal.accent, 0.72);
          ctx.lineWidth = 1;
          ctx.strokeRect(px + 0.5, py + 0.5, Math.max(0, pw - 1), hh);
        }
        ctx.restore();
        if (n <= 12 && pw > 16) {
          map.label(ctx, r.xm, r.height, fmt(r.height, 2), pal.ink2, { align: 'center', offsetY: -9, font: '600 10px JetBrains Mono, monospace' });
        }
      });
      map.clip(ctx, () => {
        if (n <= 24) {
          ctx.save();
          ctx.strokeStyle = withAlpha(pal.amber, 0.9);
          ctx.fillStyle = withAlpha(pal.amber, 0.5);
          ctx.lineWidth = 1.2;
          for (const r of rects) {
            const cx = map.X(r.xm), cy = map.Y(r.height);
            ctx.beginPath();
            ctx.arc(cx, cy, 2.3, 0, TAU);
            ctx.fill();
          }
          ctx.restore();
        }
      });
      map.curve(ctx, f, { color: pal.coral, width: 3 });
      map.label(ctx, 1.5, 5.18, `f(x) = 0.4x² + 0.8`, pal.coral, { align: 'center', font: '700 12px Manrope, sans-serif', bg: withAlpha(pal.panel, 0.86) });
    });

    function refresh() {
      n = clamp(Math.round(n), 1, 40);
      nRange.value = String(n);
      nOut.textContent = String(n);
      const approx = rectangleSum(n, mode);
      const err = approx - exact;
      const rel = Math.abs(err) / exact * 100;
      readout.innerHTML = `
        <span class="nx-pill">n = ${n}</span>
        <span class="nx-pill is-accent">sum = ${fmt(approx, 4)}</span>
        <span class="nx-pill is-emerald">exact = ${fmt(exact, 4)}</span>
        <span class="nx-pill ${Math.abs(err) < 0.05 ? 'is-emerald' : 'is-coral'}">error = ${err >= 0 ? '+' : ''}${fmt(err, 4)} (${fmt(rel, 2)}%)</span>`;
      const dir = err >= 0 ? 'overestimates' : 'underestimates';
      const hint = mode === 'left' ? 'Left endpoints on an increasing function give an upper bound.' : mode === 'right' ? 'Right endpoints on an increasing function give a lower bound.' : 'Midpoints balance the two errors and converge faster.';
      caption.innerHTML = n === 1
        ? `<b>Start with one rectangle.</b> It sees only one height; area is a limit of ever-finer sums, not a single guess.`
        : `<b>${n} rectangles ${dir} the area by ${fmt(Math.abs(err), 4)}.</b> ${hint} As n → ∞ with step Δx = 3/n → 0, the sum approaches ∫₀³ f(x) dx = 6.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        phase = (phase + dt / 9) % 1;
        n = 1 + Math.round((40 - 1) * (phase < 0.9 ? phase / 0.9 : 1));
        if (phase >= 0.9) n = 40;
        nRange.value = String(n);
        refresh();
      },
      labelPlay: '▶ Add rectangles',
    });

    nRange.addEventListener('input', () => { n = Number(nRange.value); loop.setPlaying(false); refresh(); });
    modeBtns.forEach((btn) => btn.addEventListener('click', () => {
      mode = btn.dataset.mode;
      modeBtns.forEach((b) => b.classList.toggle('is-active', b === btn));
      refresh();
    }));

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 3. FTC sweep
// ---------------------------------------------------------------------------
const ftcSweep = {
  id: 'ftc-sweep',
  title: 'The Fundamental Theorem: area grows at rate f(x)',
  topic: 'Integration · derivatives',
  lesson: 'calc-ftc',
  blurb: 'Sweep the boundary x. The top panel accumulates area under f; the bottom panel plots that area A(x). The tangent slope below is exactly the height f(x) above.',
  prompt: 'Predict: when f(x) is large, how steep is the growing area curve A(x)? Watch the two panels while x sweeps.',
  mount(root) {
    const f = (t) => 1 + 0.6 * Math.sin(2 * t);
    const A = (x) => x + 0.3 * (1 - Math.cos(2 * x));
    let x = 2.2;
    let dir = 1;

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Sweep x</button>
        <label class="nx-range">x <input type="range" class="nx-x" min="0" max="6" step="0.02" value="2.2"><output class="nx-x-out">2.20</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="Top graph shows area under f(t) up to x; bottom graph shows accumulated area A(x) with tangent slope f(x)"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const xRange = root.querySelector('.nx-x');
    const xOut = root.querySelector('.nx-x-out');

    const painter = createPainter(canvas, (ctx, w, hgt) => {
      const pal = getPalette(root);
      const padL = 44, padR = 18, gap = 26;
      const topH = Math.round((hgt - 20 - gap) * 0.52);
      const botH = hgt - 20 - gap - topH;
      const top = makePlot(w, topH + 14, { l: padL, r: padR, t: 14, b: 22 }, { xmin: 0, xmax: 6, ymin: 0, ymax: 2.0 });
      const bot = makePlot(w, botH + 12, { l: padL, r: padR, t: 8, b: 26 }, { xmin: 0, xmax: 6, ymin: 0, ymax: 7.2 });
      const off = topH + 14 + gap - 8;

      // top panel
      top.grid(ctx, pal, { stepX: 1, stepY: 0.5, alpha: 0.5 });
      top.axes(ctx, pal, { tickX: [], tickY: [0, 1, 2] });
      // shaded accumulation
      ctx.save();
      ctx.beginPath();
      ctx.moveTo(top.X(0), top.Y(0));
      for (let i = 0; i <= 120; i++) {
        const t = (x * i) / 120;
        ctx.lineTo(top.X(t), top.Y(f(t)));
      }
      ctx.lineTo(top.X(x), top.Y(0));
      ctx.closePath();
      ctx.fillStyle = withAlpha(pal.accent, 0.2);
      ctx.fill();
      ctx.restore();
      top.curve(ctx, f, { color: pal.coral, width: 2.8 });
      top.line(ctx, x, 0, x, f(x), pal.accent, 1.5, [4, 4]);
      top.dot(ctx, x, f(x), { radius: 5.5, fill: pal.coral, stroke: pal.panel, strokeWidth: 2.2 });
      ctx.save();
      ctx.font = '700 11px Manrope, sans-serif';
      ctx.fillStyle = pal.coral;
      ctx.fillText('height f(x) = rate of area growth', top.p.l + 8, top.p.t + 12);
      ctx.fillStyle = pal.accent;
      ctx.fillText(`shaded area = A(${fmt(x, 2)})`, top.p.l + 8, top.p.t + 28);
      ctx.restore();

      // bottom panel (translated)
      ctx.save();
      ctx.translate(0, off);
      bot.grid(ctx, pal, { stepX: 1, stepY: 2, alpha: 0.5 });
      bot.axes(ctx, pal, { tickX: [0, 1, 2, 3, 4, 5, 6], tickY: [0, 2, 4, 6] });
      bot.curve(ctx, A, { color: withAlpha(pal.accent, 0.35), width: 2.2, dash: [5, 5] });
      bot.curve(ctx, A, { color: pal.emerald, width: 3, to: x });
      // tangent at x with slope f(x) in data units
      const dx = 0.62;
      const t0 = Math.max(0, x - dx);
      const t1 = Math.min(6, x + dx);
      bot.line(ctx, t0, A(x) + f(x) * (t0 - x), t1, A(x) + f(x) * (t1 - x), pal.amber, 2.2);
      bot.line(ctx, x, 0, x, A(x), pal.emerald, 1.4, [4, 4]);
      bot.dot(ctx, x, A(x), { radius: 5.5, fill: pal.emerald, stroke: pal.panel, strokeWidth: 2.2 });
      ctx.save();
      ctx.font = '700 11px Manrope, sans-serif';
      ctx.fillStyle = pal.emerald;
      ctx.fillText('A(x) = ∫₀ˣ f(t) dt', bot.p.l + 8, bot.p.t + 12);
      ctx.fillStyle = pal.amber;
      ctx.fillText('tangent slope = A′(x)', bot.p.l + 8, bot.p.t + 28);
      ctx.restore();
      ctx.restore();
    });

    function refresh() {
      x = clamp(x, 0, 6);
      xRange.value = String(x);
      xOut.textContent = fmt(x, 2);
      const fx = f(x);
      const Ax = A(x);
      readout.innerHTML = `
        <span class="nx-pill">x = ${fmt(x, 2)}</span>
        <span class="nx-pill is-coral">f(x) = ${fmt(fx, 3)}</span>
        <span class="nx-pill is-emerald">A(x) = ${fmt(Ax, 3)}</span>
        <span class="nx-pill is-amber">A′(x) = ${fmt(fx, 3)}</span>`;
      caption.innerHTML = `<b>d/dx ∫₀ˣ f(t) dt = f(x).</b> The green area curve climbs fastest exactly where the coral f-curve is highest; at x = ${fmt(x, 2)}, A′(x) = f(x) = ${fmt(fx, 3)}. Differentiation and accumulation undo each other.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        x += dir * dt * 1.15;
        if (x >= 6) { x = 6; dir = -1; }
        if (x <= 0) { x = 0; dir = 1; }
        refresh();
      },
    });

    xRange.addEventListener('input', () => { x = Number(xRange.value); loop.setPlaying(false); refresh(); });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 4. Chain reaction
// ---------------------------------------------------------------------------
const chainReaction = {
  id: 'chain-reaction',
  title: 'Chain rule: rates multiply through a composition',
  topic: 'Derivatives · composition',
  lesson: 'calc-rules',
  blurb: 'x feeds g(x) = x², then u feeds f(u) = sin u. The input rate gets stretched by g′ and again by f′ — final sensitivity is their product.',
  prompt: 'Predict: at x = 1, g′(1) = 2 and f′(1) ≈ 0.540. What should d/dx sin(x²) equal at x = 1?',
  mount(root) {
    const g = (x) => x * x;
    const dg = (x) => 2 * x;
    const f = (u) => Math.sin(u);
    const df = (u) => Math.cos(u);
    let x = 1;
    let dir = 1;

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Play</button>
        <label class="nx-range">x <input type="range" class="nx-x" min="0.35" max="1.8" step="0.01" value="1"><output class="nx-x-out">1.00</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="Two linked graphs show the chain rule multiplying the rate of u = x squared by the rate of sin u"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const xRange = root.querySelector('.nx-x');
    const xOut = root.querySelector('.nx-x-out');

    const painter = createPainter(canvas, (ctx, w, hgt) => {
      const pal = getPalette(root);
      const half = (w - 14) / 2;
      const left = makePlot(half, hgt, { l: 40, r: 14, t: 28, b: 30 }, { xmin: 0, xmax: 1.9, ymin: 0, ymax: 3.5 });
      const right = makePlot(half, hgt, { l: 44, r: 14, t: 28, b: 30 }, { xmin: 0, xmax: 3.4, ymin: -1.25, ymax: 1.25 });

      left.grid(ctx, pal, { stepX: 0.5, stepY: 1, alpha: 0.5 });
      left.axes(ctx, pal, { tickX: [0, 1], tickY: [0, 1, 2, 3] });
      left.curve(ctx, g, { color: pal.violet, width: 2.8 });
      const u = g(x);
      left.line(ctx, 0, u, x, u, pal.muted, 1.2, [3, 4]);
      left.line(ctx, x, 0, x, u, pal.muted, 1.2, [3, 4]);
      left.line(ctx, Math.max(0, x - 0.45), g(x) + dg(x) * (Math.max(0, x - 0.45) - x), Math.min(1.9, x + 0.45), g(x) + dg(x) * (Math.min(1.9, x + 0.45) - x), pal.amber, 2);
      left.dot(ctx, x, u, { radius: 5.5, fill: pal.violet, stroke: pal.panel, strokeWidth: 2.2 });
      left.label(ctx, x, u, `x = ${fmt(x, 2)}`, pal.violet, { offsetX: 10, offsetY: -12, bg: pal.panel });
      ctx.save();
      ctx.font = '700 12px Manrope, sans-serif';
      ctx.fillStyle = pal.violet;
      ctx.fillText('Stage 1 · u = x²', 12, 16);
      ctx.fillStyle = pal.muted;
      ctx.font = '600 11px JetBrains Mono, monospace';
      ctx.fillText(`du/dx = ${fmt(dg(x), 3)}`, 12, hgt - 10);
      ctx.restore();

      ctx.save();
      ctx.translate(half + 14, 0);
      right.grid(ctx, pal, { stepX: 0.5, stepY: 0.5, alpha: 0.5 });
      right.axes(ctx, pal, { tickX: [0, 1, 2, 3], tickY: [-1, 0, 1] });
      right.curve(ctx, f, { color: pal.accent, width: 2.8 });
      const y = f(u);
      right.line(ctx, 0, y, u, y, pal.muted, 1.2, [3, 4]);
      right.line(ctx, u, 0, u, y, pal.muted, 1.2, [3, 4]);
      const u0 = Math.max(0, u - 0.55), u1 = Math.min(3.4, u + 0.55);
      right.line(ctx, u0, f(u) + df(u) * (u0 - u), u1, f(u) + df(u) * (u1 - u), pal.amber, 2);
      right.dot(ctx, u, y, { radius: 5.5, fill: pal.accent, stroke: pal.panel, strokeWidth: 2.2 });
      right.label(ctx, u, y, `u = ${fmt(u, 2)}`, pal.accent, { offsetX: 10, offsetY: -12, bg: pal.panel });
      ctx.font = '700 12px Manrope, sans-serif';
      ctx.fillStyle = pal.accent;
      ctx.fillText('Stage 2 · y = sin u', 10, 16);
      ctx.fillStyle = pal.muted;
      ctx.font = '600 11px JetBrains Mono, monospace';
      ctx.fillText(`dy/du = ${fmt(df(u), 3)}`, 10, hgt - 10);
      ctx.restore();

      ctx.save();
      ctx.strokeStyle = pal.lineStrong;
      ctx.lineWidth = 1;
      ctx.setLineDash([4, 5]);
      ctx.beginPath();
      ctx.moveTo(half + 7, 8);
      ctx.lineTo(half + 7, hgt - 8);
      ctx.stroke();
      ctx.restore();
    });

    function refresh() {
      x = clamp(x, 0.35, 1.8);
      xRange.value = String(x);
      xOut.textContent = fmt(x, 2);
      const u = g(x);
      const y = f(u);
      const r1 = dg(x);
      const r2 = df(u);
      const total = r1 * r2;
      readout.innerHTML = `
        <span class="nx-pill is-accent">y = sin(x²) = ${fmt(y, 3)}</span>
        <span class="nx-pill">du/dx = ${fmt(r1, 3)}</span>
        <span class="nx-pill">dy/du = ${fmt(r2, 3)}</span>
        <span class="nx-pill is-amber">dy/dx = ${fmt(r1, 3)} × ${fmt(r2, 3)} = ${fmt(total, 3)}</span>`;
      caption.innerHTML = `<b>Chain rule: dy/dx = (dy/du)(du/dx).</b> A tiny nudge in x changes u by ${fmt(r1, 2)} times as much; that nudge then changes y by ${fmt(r2, 2)} times as much. Multiply the sensitivities: ${fmt(r1, 3)} × ${fmt(r2, 3)} = ${fmt(total, 3)}. Check: d/dx sin(x²) = cos(x²)·2x.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        x += dir * dt * 0.42;
        if (x >= 1.75) { x = 1.75; dir = -1; }
        if (x <= 0.4) { x = 0.4; dir = 1; }
        refresh();
      },
    });

    xRange.addEventListener('input', () => { x = Number(xRange.value); loop.setPlaying(false); refresh(); });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 5. Taylor sine
// ---------------------------------------------------------------------------
const taylorSine = {
  id: 'taylor-sine',
  title: 'Taylor polynomials: building sin x one term at a time',
  topic: 'Series · approximation',
  lesson: 'calc-series',
  blurb: 'Each odd term bends the polynomial closer to the sine wave around 0. Slide the term count and watch the faithful window widen.',
  prompt: 'Predict: the first term is x, the next is −x³/6. For x = 1, does adding −x³/6 make the estimate too high or too low?',
  mount(root) {
    let terms = 3;
    let phase = 0;
    const MAX_TERMS = 6;

    function factorial(n) { let r = 1; for (let i = 2; i <= n; i++) r *= i; return r; }
    function taylor(x, k) {
      let sum = 0;
      for (let j = 0; j < k; j++) {
        const power = 2 * j + 1;
        sum += ((j % 2 ? -1 : 1) * Math.pow(x, power)) / factorial(power);
      }
      return sum;
    }
    function polyText(k) {
      const names = ['x', '−x³/6', '+x⁵/120', '−x⁷/5040', '+x⁹/362880', '−x¹¹/39916800'];
      return names.slice(0, k).join(' ');
    }

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Play</button>
        <label class="nx-range">terms <input type="range" class="nx-k" min="1" max="6" step="1" value="3"><output class="nx-k-out">3</output></label>
        <button class="nx-btn nx-reset">Reset zoom</button>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="Taylor polynomials of increasing degree approximate the sine curve"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const kRange = root.querySelector('.nx-k');
    const kOut = root.querySelector('.nx-k-out');
    const resetBtn = root.querySelector('.nx-reset');

    let bounds = { xmin: -6.5, xmax: 6.5, ymin: -3, ymax: 3 };
    const painter = createPainter(canvas, (ctx, w, h) => {
      const pal = getPalette(root);
      const map = makePlot(w, h, { l: 38, r: 18, t: 20, b: 30 }, bounds);
      map.grid(ctx, pal, { stepX: 1, stepY: 1, alpha: 0.45 });
      map.axes(ctx, pal, { tickX: [-6, -3, 0, 3, 6], tickY: [-2, 0, 2] });
      map.clip(ctx, () => {
        map.curve(ctx, Math.sin, { color: pal.ink2, width: 2.4, dash: [6, 5] });
        map.curve(ctx, (x) => taylor(x, terms), { color: pal.accent, width: 3 });
      });
      // truth dots at multiples of pi? Mark +-pi, +-2pi lightly
      for (const k of [-2, -1, 1, 2]) {
        const px = map.X(k * Math.PI);
        map.line(ctx, k * Math.PI, bounds.ymin, k * Math.PI, bounds.ymax, withAlpha(pal.lineStrong, 0.65), 1, [2, 4]);
      }
      map.label(ctx, 0, 0, 'sin x (true)', pal.ink2, { align: 'center', offsetY: 16, font: '700 11px Manrope, sans-serif', bg: withAlpha(pal.panel, 0.86) });
      // legend
      ctx.save();
      ctx.font = '700 11px Manrope, sans-serif';
      ctx.fillStyle = pal.ink2; ctx.fillText('--- true sin x', 46, 18);
      ctx.fillStyle = pal.accent; ctx.fillText(`— degree ${2 * terms - 1} Taylor`, 160, 18);
      ctx.restore();
    });

    function refresh() {
      terms = clamp(Math.round(terms), 1, MAX_TERMS);
      kRange.value = String(terms);
      kOut.textContent = String(terms);
      const deg = 2 * terms - 1;
      const at1 = taylor(1, terms);
      const err1 = at1 - Math.sin(1);
      const at0 = taylor(0.01, terms);
      readout.innerHTML = `
        <span class="nx-pill is-accent">P${deg}(x) = ${polyText(terms)}</span>
        <span class="nx-pill is-emerald">P${deg}(1) = ${fmt(at1, 6)}</span>
        <span class="nx-pill ${Math.abs(err1) < 0.01 ? 'is-emerald' : 'is-coral'}">sin 1 − P = ${err1 >= 0 ? '−' : '+'}${fmt(Math.abs(err1), 6)}</span>`;
      caption.innerHTML = terms === 1
        ? `<b>Start with the tangent line P₁(x) = x.</b> It touches sin x at 0 and immediately drifts away from the curve.`
        : `<b>${terms} terms match sin x's value, slope, curvature and higher derivatives at 0.</b> Near 0 the approximation is excellent (P(0.01) = ${fmt(at0, 8)}); further out you need more terms. Each new term is the next odd term of the Maclaurin series.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        phase = (phase + dt / 6.5) % 1;
        terms = 1 + Math.min(MAX_TERMS - 1, Math.floor(phase * MAX_TERMS));
        refresh();
      },
      labelPlay: '▶ Add terms',
    });

    kRange.addEventListener('input', () => { terms = Number(kRange.value); loop.setPlaying(false); refresh(); });
    resetBtn.addEventListener('click', () => {
      // A subtly wider window lets high-degree polynomials be seen near 0 without blowing up.
      bounds = terms >= 5 ? { xmin: -4.5, xmax: 4.5, ymin: -2.2, ymax: 2.2 } : { xmin: -6.5, xmax: 6.5, ymin: -3, ymax: 3 };
      painter.requestRender();
    });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 6. Derivative walk
// ---------------------------------------------------------------------------
const derivativeWalk = {
  id: 'derivative-walk',
  title: 'Sign of f′ paints the shape of f',
  topic: 'Derivatives · curve analysis',
  lesson: 'calc-curve-analysis',
  blurb: 'Walk x along f(x) = x³ − 3x. Where the tangent slopes up, f′ is positive; where it slopes down, f′ is negative. Extrema appear exactly where f′ = 0.',
  prompt: 'Predict: f(x) = x³ − 3x has turning points at x = −1 and x = 1. Which one is a maximum? Read the sign of f′ on each side.',
  mount(root) {
    const f = (x) => x * x * x - 3 * x;
    const df = (x) => 3 * x * x - 3;
    let x = 0.4;
    let dir = 1;

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Walk x</button>
        <label class="nx-range">x <input type="range" class="nx-x" min="-2.1" max="2.1" step="0.01" value="0.4"><output class="nx-x-out">0.40</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="Moving tangent on a cubic curve above, with its derivative graph and sign regions below"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const xRange = root.querySelector('.nx-x');
    const xOut = root.querySelector('.nx-x-out');

    const painter = createPainter(canvas, (ctx, w, hgt) => {
      const pal = getPalette(root);
      const padL = 42, padR = 16, gap = 20;
      const topH = Math.round((hgt - 16 - gap) * 0.58);
      const botH = hgt - 16 - gap - topH;
      const top = makePlot(w, topH + 8, { l: padL, r: padR, t: 10, b: 20 }, { xmin: -2.1, xmax: 2.1, ymin: -3.4, ymax: 3.4 });
      const bot = makePlot(w, botH + 8, { l: padL, r: padR, t: 8, b: 20 }, { xmin: -2.1, xmax: 2.1, ymin: -4, ymax: 10.5 });
      const off = topH + 8 + gap - 6;

      top.grid(ctx, pal, { stepX: 1, stepY: 1, alpha: 0.45 });
      top.axes(ctx, pal, { tickX: [], tickY: [-2, 0, 2] });
      top.curve(ctx, f, { color: pal.ink2, width: 2.6 });
      const slope = df(x);
      const col = Math.abs(slope) < 0.05 ? pal.amber : slope > 0 ? pal.emerald : pal.coral;
      const xa = Math.max(-2.1, x - 0.65), xb = Math.min(2.1, x + 0.65);
      top.line(ctx, xa, f(x) + slope * (xa - x), xb, f(x) + slope * (xb - x), col, 2.8);
      top.line(ctx, x, -3.4, x, 3.4, withAlpha(col, 0.35), 1.2, [3, 4]);
      top.dot(ctx, x, f(x), { radius: 6, fill: col, stroke: pal.panel, strokeWidth: 2.4 });
      // mark extrema
      top.dot(ctx, -1, f(-1), { radius: 4, fill: pal.amber, stroke: pal.panel, strokeWidth: 2 });
      top.dot(ctx, 1, f(1), { radius: 4, fill: pal.amber, stroke: pal.panel, strokeWidth: 2 });
      top.label(ctx, -1, f(-1), 'local max', pal.amber, { align: 'center', offsetX: -8, offsetY: -14, bg: pal.panel, font: '600 10px Manrope, sans-serif' });
      top.label(ctx, 1, f(1), 'local min', pal.amber, { align: 'center', offsetX: 18, offsetY: 17, bg: pal.panel, font: '600 10px Manrope, sans-serif' });
      ctx.save();
      ctx.font = '700 11px Manrope, sans-serif';
      ctx.fillStyle = col;
      ctx.textAlign = 'right';
      ctx.fillText(`slope f′(${fmt(x, 2)}) = ${fmt(slope, 2)}`, top.p.l + top.pw - 8, top.p.t + 12);
      ctx.restore();

      ctx.save();
      ctx.translate(0, off);
      // sign strips
      ctx.save();
      ctx.fillStyle = withAlpha(pal.emerald, 0.1);
      ctx.fillRect(bot.X(-2.1), bot.p.t, bot.X(-1) - bot.X(-2.1), bot.p.h);
      ctx.fillRect(bot.X(1), bot.p.t, bot.X(2.1) - bot.X(1), bot.p.h);
      ctx.fillStyle = withAlpha(pal.coral, 0.1);
      ctx.fillRect(bot.X(-1), bot.p.t, bot.X(1) - bot.X(-1), bot.p.h);
      ctx.restore();
      bot.grid(ctx, pal, { stepX: 1, stepY: 2, alpha: 0.45 });
      bot.axes(ctx, pal, { tickX: [-2, -1, 0, 1, 2], tickY: [-2, 0, 4, 8] });
      bot.curve(ctx, df, { color: pal.violet, width: 2.6 });
      bot.line(ctx, x, -4, x, 10.5, withAlpha(col, 0.35), 1.2, [3, 4]);
      bot.dot(ctx, x, slope, { radius: 5.5, fill: col, stroke: pal.panel, strokeWidth: 2.2 });
      bot.dot(ctx, -1, 0, { radius: 4, fill: pal.amber, stroke: pal.panel, strokeWidth: 2 });
      bot.dot(ctx, 1, 0, { radius: 4, fill: pal.amber, stroke: pal.panel, strokeWidth: 2 });
      ctx.font = '700 11px Manrope, sans-serif';
      ctx.fillStyle = pal.violet;
      ctx.fillText('derivative f′(x) = 3x² − 3', bot.p.l + 8, bot.p.t + 12);
      ctx.restore();
    });

    function refresh() {
      x = clamp(x, -2.1, 2.1);
      xRange.value = String(x);
      xOut.textContent = fmt(x, 2);
      const slope = df(x);
      const colCls = Math.abs(slope) < 0.05 ? 'is-amber' : slope > 0 ? 'is-emerald' : 'is-coral';
      const signText = Math.abs(slope) < 0.05 ? '0 — turning point' : slope > 0 ? 'positive → f rises' : 'negative → f falls';
      readout.innerHTML = `
        <span class="nx-pill">x = ${fmt(x, 2)}</span>
        <span class="nx-pill is-accent">f(x) = ${fmt(f(x), 3)}</span>
        <span class="nx-pill ${colCls}">f′(x) = ${fmt(slope, 3)}</span>
        <span class="nx-pill">${signText}</span>`;
      caption.innerHTML = Math.abs(x + 1) < 0.08
        ? `<b>f′(−1) = 0 and changes + → −:</b> the tangent is flat and f turns from rising to falling — a local maximum.`
        : Math.abs(x - 1) < 0.08
          ? `<b>f′(1) = 0 and changes − → +:</b> flat tangent, then f turns upward — a local minimum.`
          : slope > 0
            ? `<b>f′ > 0 here, so the graph is increasing.</b> The tangent leans upward and the violet derivative curve above sits above the axis.`
            : `<b>f′ < 0 here, so the graph is decreasing.</b> The tangent leans downward and the violet derivative curve dips below the axis.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        x += dir * dt * 0.55;
        if (x >= 2.05) { x = 2.05; dir = -1; }
        if (x <= -2.05) { x = -2.05; dir = 1; }
        refresh();
      },
    });
    xRange.addEventListener('input', () => { x = Number(xRange.value); loop.setPlaying(false); refresh(); });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 7. Related rates ripple
// ---------------------------------------------------------------------------
const relatedRatesRipple = {
  id: 'related-rates-ripple',
  title: 'Related rates: how fast does area grow?',
  topic: 'Applications · related rates',
  lesson: 'calc-applications',
  blurb: 'A ripple expands at dr/dt. The thin new ring has area roughly 2πr · dr, so the area growth rate is dA/dt = 2πr · dr/dt — larger when the ripple is larger.',
  prompt: 'Predict: as the ripple grows, dr/dt stays constant. Does dA/dt stay constant, grow, or shrink? Press play and check the ring.',
  mount(root) {
    let r = 1.6;
    let drdt = 1.2;
    let phase = 0;

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Expand</button>
        <label class="nx-range">r <input type="range" class="nx-r" min="0.4" max="4" step="0.02" value="1.6"><output class="nx-r-out">1.60</output></label>
        <label class="nx-range">dr/dt <input type="range" class="nx-dr" min="0.3" max="3" step="0.1" value="1.2"><output class="nx-dr-out">1.20</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="A growing ripple with a thin annulus showing area growth"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const rRange = root.querySelector('.nx-r');
    const drRange = root.querySelector('.nx-dr');
    const rOut = root.querySelector('.nx-r-out');
    const drOut = root.querySelector('.nx-dr-out');

    const painter = createPainter(canvas, (ctx, w, h) => {
      const pal = getPalette(root);
      const cx = w * 0.32;
      const cy = h * 0.52;
      const maxR = Math.min(w * 0.24, h * 0.4);
      const scale = maxR / 4;
      // soft background rings
      for (let i = 1; i <= 5; i++) {
        const rr = r - i * 0.48;
        if (rr <= 0.05) continue;
        ctx.save();
        ctx.strokeStyle = withAlpha(pal.accent, 0.2 - i * 0.025);
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        ctx.arc(cx, cy, rr * scale, 0, TAU);
        ctx.stroke();
        ctx.restore();
      }
      // filled disc
      ctx.save();
      const g = ctx.createRadialGradient(cx, cy, 0, cx, cy, Math.max(1, r * scale));
      g.addColorStop(0, withAlpha(pal.accent, 0.2));
      g.addColorStop(1, withAlpha(pal.accent, 0.05));
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.arc(cx, cy, r * scale, 0, TAU);
      ctx.fill();
      ctx.restore();
      // highlighted thin annulus (exaggerated thickness)
      ctx.save();
      ctx.fillStyle = withAlpha(pal.amber, 0.55);
      ctx.beginPath();
      ctx.arc(cx, cy, (r + 0.22) * scale, 0, TAU);
      ctx.arc(cx, cy, r * scale, 0, TAU, true);
      ctx.fill();
      ctx.restore();
      // main circle
      ctx.save();
      ctx.strokeStyle = pal.accent;
      ctx.lineWidth = 2.8;
      ctx.beginPath();
      ctx.arc(cx, cy, r * scale, 0, TAU);
      ctx.stroke();
      ctx.restore();
      // radius line
      ctx.save();
      ctx.strokeStyle = pal.accent;
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(cx, cy);
      ctx.lineTo(cx + r * scale, cy);
      ctx.stroke();
      ctx.fillStyle = pal.accent;
      ctx.beginPath();
      ctx.arc(cx, cy, 4, 0, TAU);
      ctx.fill();
      ctx.beginPath();
      ctx.arc(cx + r * scale, cy, 4, 0, TAU);
      ctx.fill();
      ctx.font = '700 12px JetBrains Mono, monospace';
      ctx.fillStyle = pal.ink;
      ctx.textAlign = 'center';
      ctx.fillText(`r = ${fmt(r, 2)}`, cx + (r * scale) / 2, cy - 10);
      ctx.restore();
      // right-hand live equations
      const rx = w * 0.63;
      const avail = Math.max(90, w - rx - 14);

      // annotation for the thin annulus, kept inside the ring column
      ctx.save();
      ctx.strokeStyle = pal.amber;
      ctx.lineWidth = 1.4;
      const ang = -Math.PI / 2 - 0.45;
      const ax = cx + Math.cos(ang) * (r + 0.11) * scale;
      const ay = cy + Math.sin(ang) * (r + 0.11) * scale;
      const lx = Math.min(rx - Math.min(132, avail), cx + 14);
      const ly = Math.max(24, cy - r * scale - 14);
      ctx.beginPath();
      ctx.moveTo(ax, ay);
      ctx.lineTo(lx + 12, ly + 4);
      ctx.stroke();
      ctx.font = '700 10.5px Manrope, sans-serif';
      ctx.fillStyle = pal.amber;
      ctx.textAlign = 'left';
      ctx.fillText('new ring ≈ 2πr·Δr', lx + 14, ly);
      ctx.restore();

      ctx.save();
      ctx.textAlign = 'left';
      ctx.font = '700 12px Manrope, sans-serif';
      ctx.fillStyle = pal.ink2;
      ctx.fillText('Area A = πr²', rx, 42);
      ctx.font = '700 13px JetBrains Mono, monospace';
      ctx.fillStyle = pal.accent;
      ctx.fillText(`A = ${fmt(Math.PI * r * r, 2)}`, rx, 64);
      ctx.font = '700 12px Manrope, sans-serif';
      ctx.fillStyle = pal.ink2;
      ctx.fillText('Growth rate', rx, 94);
      ctx.font = '700 12.5px JetBrains Mono, monospace';
      ctx.fillStyle = pal.amber;
      ctx.fillText('dA/dt = 2πr · dr/dt', rx, 115);
      ctx.fillStyle = pal.ink;
      ctx.fillText(`= ${fmt(2 * r * drdt, 3)} π`, rx, 136);
      // bar comparing radius vs rate
      const barW = Math.max(80, Math.min(180, avail));
      const barMax = 2 * 4 * 3;
      ctx.fillStyle = pal.panel2;
      ctx.fillRect(rx, 160, barW, 10);
      ctx.fillStyle = pal.amber;
      ctx.fillRect(rx, 160, (2 * r * drdt / barMax) * barW, 10);
      ctx.font = '600 10.5px Manrope, sans-serif';
      ctx.fillStyle = pal.muted;
      ctx.fillText('faster area growth as r grows', rx, 188);
      ctx.fillText('even when dr/dt is fixed', rx, 203);
      ctx.restore();
    });

    function refresh() {
      r = clamp(r, 0.4, 4);
      drdt = clamp(drdt, 0.3, 3);
      rRange.value = String(r);
      drRange.value = String(drdt);
      rOut.textContent = fmt(r, 2);
      drOut.textContent = fmt(drdt, 2);
      const area = Math.PI * r * r;
      const dA = 2 * Math.PI * r * drdt;
      readout.innerHTML = `
        <span class="nx-pill is-accent">A = ${fmt(area, 2)}</span>
        <span class="nx-pill is-amber">dA/dt = ${fmt(dA, 2)} = ${fmt(2 * r * drdt, 3)}π</span>
        <span class="nx-pill">dr/dt = ${fmt(drdt, 2)}</span>`;
      caption.innerHTML = `<b>Differentiate the relation A = πr² with respect to time:</b> dA/dt = 2πr · dr/dt. At r = ${fmt(r, 2)} and dr/dt = ${fmt(drdt, 2)}, the area grows at ${fmt(dA, 2)} square units per second. Even with constant dr/dt, the growing circumference means faster area growth.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        phase += dt;
        r += drdt * dt * 0.55;
        if (r > 4) r = 0.4;
        refresh();
      },
    });

    rRange.addEventListener('input', () => { r = Number(rRange.value); loop.setPlaying(false); refresh(); });
    drRange.addEventListener('input', () => { drdt = Number(drRange.value); loop.setPlaying(false); refresh(); });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 8. Limit approach (two-sided squeeze to a hole)
// ---------------------------------------------------------------------------
const limitApproach = {
  id: 'limit-approach',
  title: 'Limits: sneaking up on a hole',
  topic: 'Limits · continuity',
  lesson: 'calc-limits',
  blurb: 'f(x) = (x² − 1)/(x − 1) is undefined at x = 1 — yet from both sides its values home in on the same number. Shrink the window ε and watch the two arrows close in.',
  prompt: 'Predict: plugging x = 1 gives 0/0. What number do the values approach from the left and from the right?',
  mount(root) {
    let eps = 1.0;
    let phase = 0;
    const f = (x) => (x * x - 1) / (x - 1);

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Shrink ε</button>
        <label class="nx-range">ε <input type="range" class="nx-e" min="0.02" max="1.4" step="0.01" value="1"><output class="nx-e-out">1.00</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="A line with a hole at x equals 1, approached symmetrically from both sides"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const eRange = root.querySelector('.nx-e');
    const eOut = root.querySelector('.nx-e-out');

    const painter = createPainter(canvas, (ctx, w, h) => {
      const pal = getPalette(root);
      const map = makePlot(w, h, { l: 44, r: 20, t: 20, b: 30 }, { xmin: -0.6, xmax: 2.6, ymin: -0.4, ymax: 3.8 });
      map.grid(ctx, pal, { stepX: 0.5, stepY: 0.5, alpha: 0.5 });
      map.axes(ctx, pal, { tickX: [0, 1, 2], tickY: [1, 2, 3] });
      // line y = x + 1 with a hole at x = 1
      map.curve(ctx, (x) => x + 1, { color: pal.accent, width: 2.8, from: -0.55, to: 0.985 });
      map.curve(ctx, (x) => x + 1, { color: pal.accent, width: 2.8, from: 1.015, to: 2.55 });
      // hole
      const hx = map.X(1), hy = map.Y(2);
      ctx.save();
      ctx.fillStyle = pal.panel;
      ctx.strokeStyle = pal.accent;
      ctx.lineWidth = 2.4;
      ctx.beginPath();
      ctx.arc(hx, hy, 6, 0, TAU);
      ctx.fill();
      ctx.stroke();
      ctx.restore();
      map.label(ctx, 1, 2, 'hole at x = 1', pal.accent, { align: 'center', offsetY: -20, bg: pal.panel });

      // epsilon window
      const xl = 1 - eps, xr = 1 + eps;
      const yl = xl + 1, yr = xr + 1;
      ctx.save();
      ctx.fillStyle = withAlpha(pal.amber, 0.1);
      ctx.fillRect(map.X(xl), map.Y(2 + eps + 0.15), map.X(xr) - map.X(xl), map.Y(2 - eps - 0.15) - map.Y(2 + eps + 0.15));
      ctx.strokeStyle = withAlpha(pal.amber, 0.65);
      ctx.setLineDash([4, 4]);
      ctx.lineWidth = 1.2;
      ctx.beginPath();
      ctx.moveTo(map.X(xl), map.Y(0));
      ctx.lineTo(map.X(xl), map.Y(yl));
      ctx.moveTo(map.X(xr), map.Y(0));
      ctx.lineTo(map.X(xr), map.Y(yr));
      ctx.stroke();
      ctx.restore();
      map.dot(ctx, xl, yl, { radius: 5.5, fill: pal.coral, stroke: pal.panel, strokeWidth: 2.2 });
      map.dot(ctx, xr, yr, { radius: 5.5, fill: pal.emerald, stroke: pal.panel, strokeWidth: 2.2 });
      map.label(ctx, xl, yl, `f(1−ε) = ${fmt(yl, 2)}`, pal.coral, { align: 'center', offsetY: 17, bg: pal.panel });
      map.label(ctx, xr, yr, `f(1+ε) = ${fmt(yr, 2)}`, pal.emerald, { align: 'center', offsetY: -17, bg: pal.panel });
      // arrows sliding along the line toward the hole
      const arrowToHole = (x, y, color) => {
        ctx.save();
        const x0 = map.X(x), y0 = map.Y(y);
        const dx = hx - x0, dy = hy - y0;
        const len = Math.hypot(dx, dy) || 1;
        const ux = dx / len, uy = dy / len;
        const ex = hx - ux * 12, ey = hy - uy * 12;
        ctx.strokeStyle = color;
        ctx.fillStyle = color;
        ctx.lineWidth = 2.2;
        ctx.lineCap = 'round';
        ctx.beginPath();
        ctx.moveTo(x0 + ux * 10, y0 + uy * 10);
        ctx.lineTo(ex, ey);
        ctx.stroke();
        if (len > 26) {
          ctx.beginPath();
          ctx.moveTo(ex + ux * 2, ey + uy * 2);
          ctx.lineTo(ex - ux * 9 - uy * 5, ey - uy * 9 + ux * 5);
          ctx.lineTo(ex - ux * 9 + uy * 5, ey - uy * 9 - ux * 5);
          ctx.closePath();
          ctx.fill();
        }
        ctx.restore();
      };
      arrowToHole(xl, yl, pal.coral);
      arrowToHole(xr, yr, pal.emerald);
    });

    function refresh() {
      eps = clamp(eps, 0.02, 1.4);
      eRange.value = String(eps);
      eOut.textContent = fmt(eps, 2);
      const yl = 2 - eps, yr = 2 + eps;
      readout.innerHTML = `
        <span class="nx-pill is-coral">f(1 − ε) = ${fmt(yl, 3)}</span>
        <span class="nx-pill is-emerald">f(1 + ε) = ${fmt(yr, 3)}</span>
        <span class="nx-pill is-accent">both → 2</span>
        <span class="nx-pill">gap = ${fmt(yr - yl, 3)}</span>`;
      const close = eps < 0.08;
      caption.innerHTML = close
        ? `<b>The hole is invisible to the limit.</b> At ε = ${fmt(eps, 2)}, the values are ${fmt(yl, 3)} and ${fmt(yr, 3)} — both within ${fmt(eps, 3)} of 2. We write lim<sub>x→1</sub> f(x) = 2 even though f(1) is undefined.`
        : `<b>A limit asks where f(x) is heading, not what f(1) equals.</b> The left arrow sits at (${fmt(1 - eps, 2)}, ${fmt(yl, 2)}) and the right arrow at (${fmt(1 + eps, 2)}, ${fmt(yr, 2)}). Cancel the common factor: (x² − 1)/(x − 1) = x + 1 for x ≠ 1.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        phase = (phase + dt / 4.2) % 1;
        eps = 0.02 + 1.35 * Math.pow(1 - phase, 2);
        refresh();
      },
    });
    eRange.addEventListener('input', () => { eps = Number(eRange.value); loop.setPlaying(false); refresh(); });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

// ---------------------------------------------------------------------------
// 9. Slope field (logistic differential equation)
// ---------------------------------------------------------------------------
const slopeField = {
  id: 'slope-field',
  title: 'Differential equations: slope fields show the flow',
  topic: 'Differential equations · modelling',
  lesson: 'calc-diffeq',
  blurb: 'At every point (t, y) the equation y′ = y(1 − y) sets a tiny slope. Follow the slopes and a solution curve appears; varying the start y₀ shows every solution bending toward the stable equilibrium y = 1.',
  prompt: 'Predict: start a little above y = 1, say y₀ = 1.15. Does the solution curve rise toward infinity or fall back toward 1?',
  mount(root) {
    const f = (t, y) => y * (1 - y);
    const T_MAX = 5, Y_MAX = 1.35;
    let y0 = 0.25;
    let t = 2.2;
    let phase = 0;
    let direction = 1;

    function solution(tv, start) {
      if (Math.abs(start - 1) < 1e-6) return 1;
      if (start <= 0) return 0;
      const c = (1 - start) / start; // y = 1 / (1 + c e^{-t}) with y(0)=start
      return 1 / (1 + c * Math.exp(-tv));
    }

    root.innerHTML = `
      <div class="nx-controls">
        <button class="nx-btn is-primary nx-play" aria-pressed="false">▶ Trace solution</button>
        <label class="nx-range">t <input type="range" class="nx-t" min="0" max="5" step="0.02" value="2.2"><output class="nx-t-out">2.20</output></label>
        <label class="nx-range">y₀ <input type="range" class="nx-y" min="0.08" max="1.25" step="0.01" value="0.25"><output class="nx-y-out">0.25</output></label>
      </div>
      <div class="nx-stage"><canvas class="nx-canvas" role="img" aria-label="Slope field for y prime equals y times 1 minus y with solution curves"></canvas></div>
      <div class="nx-readout"></div>
      <div class="nx-caption"></div>`;

    const canvas = root.querySelector('.nx-canvas');
    const readout = root.querySelector('.nx-readout');
    const caption = root.querySelector('.nx-caption');
    const playBtn = root.querySelector('.nx-play');
    const tRange = root.querySelector('.nx-t');
    const yRange = root.querySelector('.nx-y');
    const tOut = root.querySelector('.nx-t-out');
    const yOut = root.querySelector('.nx-y-out');

    const painter = createPainter(canvas, (ctx, w, h) => {
      const pal = getPalette(root);
      const map = makePlot(w, h, { l: 44, r: 18, t: 18, b: 30 }, { xmin: 0, xmax: T_MAX, ymin: 0, ymax: Y_MAX });
      map.grid(ctx, pal, { stepX: 1, stepY: 0.25, alpha: 0.45 });
      map.axes(ctx, pal, { tickX: [0, 1, 2, 3, 4, 5], tickY: [0, 0.5, 1] });
      // slope field
      const cols = 15, rows = 8;
      ctx.save();
      ctx.lineCap = 'round';
      for (let i = 0; i <= cols; i++) {
        for (let j = 0; j <= rows; j++) {
          const tv = (T_MAX * i) / cols;
          const yv = (Y_MAX * j) / rows;
          const sl = f(tv, yv) * 1.15; // scale slope visually
          const len = 0.13;
          const dx = (len / Math.hypot(1, sl)) * T_MAX;
          const dy = ((len * sl) / Math.hypot(1, sl)) * Y_MAX;
          ctx.strokeStyle = withAlpha(pal.muted, 0.45);
          ctx.lineWidth = 1.25;
          ctx.beginPath();
          ctx.moveTo(map.X(clamp(tv - dx, 0, T_MAX)), map.Y(clamp(yv - dy, 0, Y_MAX)));
          ctx.lineTo(map.X(clamp(tv + dx, 0, T_MAX)), map.Y(clamp(yv + dy, 0, Y_MAX)));
          ctx.stroke();
        }
      }
      ctx.restore();
      // equilibrium lines
      map.curve(ctx, () => 0, { color: withAlpha(pal.muted, 0.55), width: 1.4, dash: [5, 5] });
      map.curve(ctx, () => 1, { color: withAlpha(pal.emerald, 0.8), width: 1.8, dash: [6, 5] });
      map.label(ctx, 4.2, 1, 'stable equilibrium y = 1', pal.emerald, { align: 'center', offsetY: -11, bg: pal.panel });
      // ghost sample solutions
      for (const s of [0.12, 0.5, 0.8, 1.08, 1.25]) {
        if (Math.abs(s - y0) < 0.04) continue;
        map.curve(ctx, (tv) => solution(tv, s), { color: withAlpha(pal.violet, 0.24), width: 1.7 });
      }
      // active solution full path light + traced part strong
      map.curve(ctx, (tv) => solution(tv, y0), { color: withAlpha(pal.accent, 0.25), width: 2 });
      map.curve(ctx, (tv) => solution(tv, y0), { color: pal.accent, width: 2.9, from: 0, to: t });
      const yt = solution(t, y0);
      map.dot(ctx, t, yt, { radius: 6, fill: pal.accent, stroke: pal.panel, strokeWidth: 2.4 });
      map.label(ctx, t, yt, `y = ${fmt(yt, 3)}`, pal.accent, { offsetX: 10, offsetY: -13, bg: pal.panel });
      // start dot
      map.dot(ctx, 0, y0, { radius: 5, fill: pal.coral, stroke: pal.panel, strokeWidth: 2.2 });
      map.label(ctx, 0, y0, 'y₀', pal.coral, { offsetX: 8, offsetY: -14, bg: pal.panel });
      ctx.save();
      ctx.font = '700 11px Manrope, sans-serif';
      ctx.fillStyle = pal.ink2;
      ctx.fillText('y′ = y(1 − y)   ·   slope field', map.p.l + 8, map.p.t + 12);
      ctx.restore();
    });

    function refresh() {
      t = clamp(t, 0, T_MAX);
      y0 = clamp(y0, 0.08, 1.25);
      tRange.value = String(t);
      yRange.value = String(y0);
      tOut.textContent = fmt(t, 2);
      yOut.textContent = fmt(y0, 2);
      const yt = solution(t, y0);
      const slope = f(t, yt);
      readout.innerHTML = `
        <span class="nx-pill is-coral">y₀ = ${fmt(y0, 2)}</span>
        <span class="nx-pill is-accent">y(${fmt(t, 2)}) = ${fmt(yt, 3)}</span>
        <span class="nx-pill">y′ = ${fmt(slope, 3)}</span>
        <span class="nx-pill is-emerald">t → ∞: y → 1</span>`;
      caption.innerHTML = `<b>An equilibrium solution sits where y′ = 0: here y = 0 and y = 1.</b> Around y = 1, y′ > 0 below and y′ < 0 above, so nearby solutions are pulled toward 1 (stable). At t = ${fmt(t, 2)}, y = ${fmt(yt, 3)} and the slope is y′ = ${fmt(slope, 3)}. The logistic equation models populations, epidemics and saturation — divide by y(1−y) to separate variables.`;
      painter.requestRender();
    }

    const loop = createLoop(playBtn, {
      onTick(dt) {
        phase += dt;
        if (phase > 0.02) {
          t += direction * dt * 0.85;
          if (t >= T_MAX) { t = T_MAX; direction = -1; }
          if (t <= 0) { t = 0; direction = 1; }
          refresh();
        }
      },
    });
    tRange.addEventListener('input', () => { t = Number(tRange.value); loop.setPlaying(false); refresh(); });
    yRange.addEventListener('input', () => { y0 = Number(yRange.value); loop.setPlaying(false); refresh(); });

    refresh();
    return () => { loop.destroy(); painter.destroy(); };
  },
};

export const CALCULUS_ANIMATIONS = [
  limitApproach,
  secantToTangent,
  riemannSums,
  ftcSweep,
  chainReaction,
  taylorSine,
  derivativeWalk,
  relatedRatesRipple,
  slopeField,
];
