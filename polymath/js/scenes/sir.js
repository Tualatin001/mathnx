/** SIR epidemic model with R₀/vaccination sliders, capacity line and herd-immunity threshold. */
import { attachCanvas, slider, readoutRow, statusPill, btn, cleanupBag, C, withAlpha, line, dot, label, roundRect } from './util.js';
import { fmt } from '../ui.js';

const GAMMA = 1 / 10;
const DAYS = 160;

function simulate(r0, v) {
  const beta = Math.max(0, r0 * GAMMA * (1 - v));
  const dt = 0.15;
  const steps = Math.round(DAYS / dt);
  let S = 1 - 0.002, I = 0.002, R = 0;
  const pts = [{ day: 0, S, I, R }];
  let peak = I, peakDay = 0, prevS = S;
  for (let i = 1; i <= steps; i++) {
    const dS = -beta * S * I;
    const dI = beta * S * I - GAMMA * I;
    const dR = GAMMA * I;
    S = Math.max(0, S + dS * dt);
    I = Math.max(0, I + dI * dt);
    R = Math.max(0, R + dR * dt);
    if (I > peak) { peak = I; peakDay = i * dt; }
    if (i % Math.round(1 / dt) === 0) pts.push({ day: Math.round(i * dt), S, I, R });
  }
  return { pts, peak, peakDay, finalSize: 1 - S, Re: r0 * (1 - v) };
}

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || '#4ADE9C';
  const mode = cfg.mode || 'explore';
  const bag = cleanupBag();
  let solved = false;
  const solve = () => { if (solved) return; solved = true; status.set('● Goal reached — keep exploring or continue', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);
  const cvs = attachCanvas(root, { aspect: 1.65, label: 'SIR epidemic curves' });
  bag.add(() => cvs.destroy());

  let r0 = cfg.r0 ?? 3.0;
  let vacc = mode === 'threshold' ? 0 : 0;
  const controls = document.createElement('div');
  controls.className = 'sim-controls';
  const r0S = slider({ label: 'R₀ (transmission)', min: mode === 'threshold' ? 4 : 1.2, max: mode === 'threshold' ? 4 : 4.5, step: 0.1, value: r0, display: (v) => v.toFixed(1), accent, onInput: (v) => { r0 = v; update(); } });
  const vS = slider({ label: 'vaccinated', min: 0, max: mode === 'threshold' ? 100 : 80, step: 1, value: vacc, display: (v) => `${v}%`, accent, onInput: (v) => { vacc = v / 100; update(); } });
  if (mode === 'threshold') { r0S.setDisabled(true); }
  controls.append(r0S.el, vS.el);
  root.append(cvs.wrap, controls);

  const ro = readoutRow([
    { key: 'peak', label: 'peak infectious', value: '—' },
    { key: 'final', label: 'ever infected', value: '—' },
    { key: 're', label: 'R_eff', value: '—' },
    { key: 'herd', label: 'herd threshold', value: '—' },
  ]);
  const status = statusPill(mode === 'flatten' ? 'Goal: keep peak infectious below the dashed capacity line (8%)' : mode === 'threshold' ? 'Goal: reduce R_eff below 1.00' : 'Adjust R₀ and vaccination to compare outbreaks', '');
  root.append(ro.el, status.el);

  function update() {
    const sim = simulate(r0, vacc);
    const capacity = cfg.capacity ?? 0.08;
    const ctx = cvs.ctx, w = cvs.w, h = cvs.h;
    const pad = { l: 44, r: 18, t: 26, b: 34 };
    const x0 = pad.l, y0 = pad.t, plotW = w - pad.l - pad.r, plotH = h - pad.t - pad.b;
    const X = (day) => x0 + (day / DAYS) * plotW;
    const Y = (v) => y0 + (1 - v) * plotH;
    ctx.clearRect(0, 0, w, h); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, h);
    // grid + axes
    for (let i = 0; i <= 4; i++) {
      const gy = y0 + plotH * i / 4;
      line(ctx, x0, gy, x0 + plotW, gy, C.grid, 1);
      label(ctx, `${Math.round((1 - i / 4) * 100)}%`, x0 - 8, gy, { align: 'right', color: C.muted, size: 9 });
    }
    for (let i = 0; i <= 4; i++) {
      const gx = x0 + plotW * i / 4;
      line(ctx, gx, y0, gx, y0 + plotH, C.grid, 1);
      label(ctx, `${Math.round(DAYS * i / 4)}d`, gx, y0 + plotH + 16, { align: 'center', color: C.muted, size: 9 });
    }
    // capacity line
    if (mode === 'flatten') {
      line(ctx, x0, Y(capacity), x0 + plotW, Y(capacity), withAlpha(C.warm, .8), 1.6, [6, 4]);
      label(ctx, `hospital capacity ${Math.round(capacity * 100)}%`, x0 + 8, Y(capacity) - 9, { color: C.warm, size: 10 });
    }
    // fill infectious area
    ctx.beginPath();
    ctx.moveTo(X(0), Y(0));
    sim.pts.forEach((p) => ctx.lineTo(X(p.day), Y(p.I)));
    ctx.lineTo(X(DAYS), Y(0)); ctx.closePath();
    ctx.fillStyle = withAlpha(accent, .12); ctx.fill();
    // curves
    const drawCurve = (key, color) => {
      ctx.beginPath();
      sim.pts.forEach((p, i) => { const px = X(p.day), py = Y(p[key]); i ? ctx.lineTo(px, py) : ctx.moveTo(px, py); });
      ctx.strokeStyle = color; ctx.lineWidth = key === 'I' ? 2.8 : 2; ctx.stroke();
    };
    drawCurve('S', C.blue);
    drawCurve('R', C.green);
    drawCurve('I', accent);
    // peak marker
    const peakP = sim.pts.reduce((a, b) => (b.I > a.I ? b : a), sim.pts[0]);
    dot(ctx, X(peakP.day), Y(peakP.I), 4.5, accent, C.bg, 1.5);
    if (peakP.I > 0.035) label(ctx, `peak ${fmt(peakP.I * 100, 1)}% on day ${Math.round(peakP.day)}`, X(peakP.day) + 8, Y(peakP.I) - 10, { color: C.ink2, size: 10 });
    // legend
    const legend = [['Susceptible', C.blue], ['Infectious', accent], ['Recovered', C.green]];
    roundRect(ctx, x0 + 4, y0 + 3, 322, 22, 7);
    ctx.fillStyle = 'rgba(10, 17, 20, .82)'; ctx.fill();
    legend.forEach(([name, color], i) => {
      const lx = x0 + 14 + i * 104, ly = y0 + 14;
      line(ctx, lx, ly, lx + 16, ly, color, 2.4);
      label(ctx, name, lx + 21, ly, { color: C.ink2, size: 10 });
    });

    ro.set('peak', `${fmt(sim.peak * 100, 1)}%`);
    ro.set('final', `${fmt(sim.finalSize * 100, 1)}%`);
    ro.set('re', fmt(sim.Re, 2));
    ro.set('herd', r0 > 1 ? `${fmt((1 - 1 / r0) * 100, 0)}%` : '—');
    ro.setClass('peak', 'is-warn', mode === 'flatten' && sim.peak > capacity);
    ro.setClass('re', 'is-ok', sim.Re < 1);

    if (mode === 'flatten') {
      if (sim.peak <= capacity) {
        status.set(`● Peak ${fmt(sim.peak * 100, 1)}% is below capacity ${fmt(capacity * 100, 0)}%`, 'is-ok');
        solve();
      } else {
        status.set(`Peak ${fmt(sim.peak * 100, 1)}% exceeds capacity — lower R₀ or raise vaccination`, 'is-warn');
      }
    } else if (mode === 'threshold') {
      if (sim.Re < 0.999) {
        status.set(`● R_eff = ${fmt(sim.Re, 2)} < 1 — herd immunity crossed`, 'is-ok');
        solve();
      } else {
        status.set(`R_eff = ${fmt(sim.Re, 2)} — need above ${fmt((1 - 1 / r0) * 100, 0)}% coverage`, '');
      }
    }
  }
  cvs.draw(update);
  return { destroy() { bag.run(); } };
}
