/** PI feedback control: heated room simulation with temperature + heater power graph. */
import { attachCanvas, slider, readoutRow, statusPill, btn, cleanupBag, C, withAlpha, line, dot, label } from './util.js';
import { fmt } from '../ui.js';

const DT = 0.25, TOTAL = 90, C_ROOM = 2.0, LOSS = 2.5, AMBIENT = 15;

function simulate(kp, ki, setpoint) {
  let T = AMBIENT, integ = 0;
  const pts = [];
  let peak = T;
  for (let i = 0; i <= Math.round(TOTAL / DT); i++) {
    const t = i * DT;
    const e = setpoint - T;
    const u = Math.max(0, Math.min(100, kp * e + ki * integ));
    pts.push({ t, T, u });
    if (T > peak) peak = T;
    integ = Math.max(-50, Math.min(50, integ + e * DT));
    T += ((u - LOSS * (T - AMBIENT)) / C_ROOM) * DT;
  }
  return { pts, peak };
}

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || '#FB923C';
  const mode = cfg.mode || 'explore';
  const setpoint = cfg.setpoint ?? 25;
  const bag = cleanupBag();
  let solved = false;
  let kp = mode === 'tune' ? 2 : 4;
  let ki = 0;
  const solve = () => { if (solved) return; solved = true; status.set('● Controller tuned — keep exploring or continue', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);
  const cvs = attachCanvas(root, { aspect: 1.65, label: 'Room temperature and heater power over time under PI control' });
  bag.add(() => cvs.destroy());

  const controls = document.createElement('div');
  controls.className = 'sim-controls';
  const kpS = slider({ label: 'proportional gain kp', min: 0, max: 12, step: 0.5, value: kp, display: (v) => v.toFixed(1), accent, onInput: (v) => { kp = v; update(); } });
  const kiS = slider({ label: 'integral gain ki', min: 0, max: 4, step: 0.1, value: ki, display: (v) => v.toFixed(1), accent, onInput: (v) => { ki = v; update(); } });
  controls.append(kpS.el, kiS.el);
  if (mode === 'tune') {
    const actions = document.createElement('div');
    actions.className = 'sim-actions';
    actions.appendChild(btn('Reset gains', { iconName: 'reset', onClick: () => { kp = 2; ki = 0; kpS.value = kp; kiS.value = ki; update(); } }));
    controls.appendChild(actions);
  }
  root.append(cvs.wrap, controls);

  const ro = readoutRow([
    { key: 'temp', label: 'final temperature', value: '—' },
    { key: 'error', label: 'final error', value: '—' },
    { key: 'peak', label: 'peak temperature', value: '—' },
    { key: 'settle', label: 'settling time', value: '—' },
  ]);
  const status = statusPill(mode === 'tune' ? 'Goal: settle within 0.4°C by 45 s · peak ≤ 26.2°C' : 'Adjust gains and watch the room respond', '');
  root.append(ro.el, status.el);

  function update() {
    const sim = simulate(kp, ki, setpoint);
    const ctx = cvs.ctx, w = cvs.w, h = cvs.h;
    const pad = { l: 48, r: 22, t: 26, b: 54 };
    const x0 = pad.l, y0 = pad.t, plotW = w - pad.l - pad.r, plotH = h - pad.t - pad.b;
    const X = (t) => x0 + (t / TOTAL) * plotW;
    const ymin = 12, ymax = 30;
    const Y = (T) => y0 + (1 - (T - ymin) / (ymax - ymin)) * plotH;
    ctx.clearRect(0, 0, w, h); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, h);
    // grid + axes
    for (let i = 0; i <= 4; i++) {
      const temp = ymin + (ymax - ymin) * i / 4;
      const gy = Y(temp);
      line(ctx, x0, gy, x0 + plotW, gy, C.grid, 1);
      label(ctx, `${fmt(temp, 0)}°`, x0 - 8, gy, { align: 'right', color: C.muted, size: 9 });
      const gx = x0 + plotW * i / 4;
      line(ctx, gx, y0, gx, y0 + plotH, C.grid, 1);
      label(ctx, `${Math.round(TOTAL * i / 4)}s`, gx, y0 + plotH + 16, { align: 'center', color: C.muted, size: 9 });
    }
    label(ctx, 'temperature °C', x0, y0 - 12, { align: 'left', color: C.muted, size: 9 });
    // target band
    const tol = cfg.tolerance ?? 0.4;
    ctx.fillStyle = withAlpha(C.green, .10);
    ctx.fillRect(x0, Y(setpoint + tol), plotW, Math.max(1, Y(setpoint - tol) - Y(setpoint + tol)));
    line(ctx, x0, Y(setpoint), x0 + plotW, Y(setpoint), withAlpha(C.ink2, .55), 1.4, [5, 4]);
    label(ctx, `target ${setpoint}°C`, x0 + 8, Y(setpoint) - 8, { color: C.ink2, size: 10 });
    // deadline / peak limit
    if (mode === 'tune') {
      const deadline = cfg.targetTime ?? 45;
      line(ctx, X(deadline), y0, X(deadline), y0 + plotH, withAlpha(C.warm, .55), 1.2, [3, 4]);
      label(ctx, `${deadline}s deadline`, X(deadline) + 5, y0 + 12, { color: C.warm, size: 9 });
      const maxPeak = cfg.maxPeak ?? 26.2;
      line(ctx, x0, Y(maxPeak), x0 + plotW, Y(maxPeak), withAlpha(C.warm, .5), 1.1, [4, 4]);
      label(ctx, `max ${maxPeak}°C`, x0 + plotW - 4, Y(maxPeak) - 8, { align: 'right', color: C.warm, size: 9 });
    }
    // heater power history in its own strip below the time axis (0-100%)
    const stripY = y0 + plotH + 26, stripH = 12;
    ctx.fillStyle = 'rgba(205,228,221,.07)';
    ctx.fillRect(x0, stripY, plotW, stripH);
    const bw = plotW / sim.pts.length;
    sim.pts.forEach((p, i) => {
      const hU = Math.max(0.5, (p.u / 100) * stripH);
      ctx.fillStyle = withAlpha(C.gold, .72);
      ctx.fillRect(x0 + i * bw, stripY + stripH - hU, Math.max(1, bw + 0.4), hU);
    });
    label(ctx, 'heater', x0 - 8, stripY + stripH / 2, { align: 'right', color: C.gold, size: 9 });
    label(ctx, 'power 0–100%', x0 + plotW, stripY + stripH + 11, { align: 'right', color: C.muted, size: 8 });
    // temperature
    ctx.beginPath();
    sim.pts.forEach((p, i) => { const px = X(p.t), py = Y(p.T); i ? ctx.lineTo(px, py) : ctx.moveTo(px, py); });
    ctx.strokeStyle = accent; ctx.lineWidth = 2.7; ctx.stroke();
    const last = sim.pts[sim.pts.length - 1];
    dot(ctx, X(TOTAL), Y(last.T), 5, accent, C.bg, 1.5);
    // heater glow small indicator
    const glow = Math.min(1, sim.pts[Math.floor(sim.pts.length * 0.2)].u / 100);
    ctx.save();
    ctx.fillStyle = withAlpha(C.warm, .2 + .5 * glow);
    ctx.beginPath(); ctx.arc(w - 28, y0 + 18, 8 + glow * 2, 0, Math.PI * 2); ctx.fill();
    ctx.restore();
    label(ctx, 'heater', w - 28, y0 + 36, { align: 'center', color: C.muted, size: 9 });

    // metrics
    const finalErr = Math.abs(last.T - setpoint);
    let settle = null;
    for (let i = 0; i < sim.pts.length; i++) {
      if (sim.pts.slice(i).every((p) => Math.abs(p.T - setpoint) <= tol)) { settle = sim.pts[i].t; break; }
    }
    ro.set('temp', `${fmt(last.T, 2)}°C`);
    ro.set('error', `${fmt(finalErr, 2)}°C`);
    ro.set('peak', `${fmt(sim.peak, 2)}°C`);
    ro.set('settle', settle == null ? '—' : `${fmt(settle, 1)} s`);
    ro.setClass('error', 'is-ok', finalErr <= tol);
    ro.setClass('settle', 'is-ok', settle != null && settle <= (cfg.targetTime ?? 45));

    if (mode === 'tune') {
      const deadline = cfg.targetTime ?? 45;
      const maxPeak = cfg.maxPeak ?? 26.2;
      const ok = finalErr <= tol && settle != null && settle <= deadline && sim.peak <= maxPeak;
      if (ok) {
        status.set(`● Settled in ${fmt(settle, 1)} s · peak ${fmt(sim.peak, 2)}°C — tuned`, 'is-ok');
        solve();
      } else if (sim.peak > maxPeak) {
        status.set(`Overshoot: peak ${fmt(sim.peak, 2)}°C exceeds ${maxPeak}°C — ease the gains`, 'is-warn');
      } else if (ki === 0) {
        status.set(`Proportional-only leaves ${fmt(finalErr, 2)}°C error — add integral gain ki`, '');
      } else if (settle == null || settle > deadline) {
        status.set('Still settling — increase speed gently or tune ki', '');
      } else {
        status.set(`Peak ${fmt(sim.peak, 2)}°C · settle ${settle == null ? '—' : fmt(settle, 1) + 's'} — keep tuning`, '');
      }
    }
  }
  cvs.draw(update);
  return { destroy() { bag.run(); } };
}
