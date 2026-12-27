/** Calculus scene: secant → tangent, tangent-slope challenge, Riemann accumulation. */
import { attachCanvas, slider, readoutRow, statusPill, cleanupBag, C, withAlpha, axis, line, dot, label } from './util.js';
import { fmt } from '../ui.js';

const f = (x) => (x * x) / 4;
const df = (x) => x / 2;
const areaF = (x) => 0.25 * x * x + 1;
const areaExact = (28 / 3);

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || C.gold;
  const mode = cfg.mode || 'secant';
  const bag = cleanupBag();
  let solved = false;
  const solve = () => {
    if (solved) return;
    solved = true;
    status?.set('● Goal reached — keep exploring or continue', 'is-ok');
    opts.onSolve?.();
  };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);

  const c = attachCanvas(root, { aspect: 1.6, label: 'Calculus curve graph' });
  bag.add(() => c.destroy());
  const controls = document.createElement('div');
  controls.className = 'sim-controls';
  const status = statusPill(mode === 'secant' ? 'Drag the sliders to inspect the secant' : mode === 'riemann' ? 'Increase n to shrink the error' : 'Match the target tangent slope', '');
  const readouts = readoutRow();

  let a = cfg.start ?? 1.4;
  let h = 1.3;
  let n = cfg.startN ?? 4;
  let xpt = cfg.start ?? 1.0;

  if (mode === 'secant') {
    readouts.el.remove();
    const aS = slider({ label: 'point a', min: 0.4, max: 4.2, step: 0.05, value: a, display: (v) => v.toFixed(2), accent, onInput: (v) => { a = v; draw(); } });
    const hS = slider({ label: 'gap h', min: 0.08, max: 2, step: 0.02, value: h, display: (v) => v.toFixed(2), accent, onInput: (v) => { h = v; draw(); } });
    controls.append(aS.el, hS.el);
    root.append(c.wrap, controls);
    const ro = readoutRow([
      { key: 'secant', label: 'secant slope', value: '—' },
      { key: 'tangent', label: 'tangent f′(a)', value: '—' },
      { key: 'gap', label: 'gap h', value: '—' },
    ]);
    root.append(ro.el, status.el);
    const draw = () => {
      const w = c.w, hh = c.h;
      const pad = { l: 42, r: 18, t: 22, b: 30 };
      const ctx = c.ctx;
      ctx.clearRect(0, 0, w, hh);
      ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, hh);
      const ax = axis(ctx, w, hh, pad, 0, 5, 0, 6.6, { xTicks: 5, yTicks: 4, xFmt: (v) => fmt(v, 0), yFmt: (v) => fmt(v, 0), accent });
      const { X, Y } = ax;
      // area under curve subtle
      ctx.beginPath();
      ctx.moveTo(X(0), Y(0));
      for (let i = 0; i <= 120; i++) { const x = 5 * i / 120; ctx.lineTo(X(x), Y(f(x))); }
      ctx.lineTo(X(5), Y(0)); ctx.closePath();
      ctx.fillStyle = withAlpha(accent, 0.06); ctx.fill();
      // curve
      ctx.beginPath();
      for (let i = 0; i <= 160; i++) { const x = 5 * i / 160; const px = X(x), py = Y(f(x)); i ? ctx.lineTo(px, py) : ctx.moveTo(px, py); }
      ctx.strokeStyle = accent; ctx.lineWidth = 2.6; ctx.stroke();
      const x0 = Math.min(a, 4.5);
      const x1 = Math.min(5, x0 + h);
      const mSec = (f(x1) - f(x0)) / Math.max(1e-9, x1 - x0);
      const mTan = df(x0);
      // tangent faint
      const span = 1.8;
      line(ctx, X(Math.max(0, x0 - span)), Y(f(x0) - mTan * Math.min(span, x0)), X(Math.min(5, x0 + span)), Y(f(x0) + mTan * Math.min(span, 5 - x0)), withAlpha(accent, 0.35), 1.2, [3, 5]);
      // secant
      const ext = 0.8;
      line(ctx, X(Math.max(0, x0 - ext)), Y(f(x0) - mSec * Math.min(ext, x0)), X(Math.min(5, x1 + ext)), Y(f(x0) + mSec * Math.min(ext + (x1 - x0), 5 - x0)), '#F5F0E6', 2, [7, 5]);
      // points
      dot(ctx, X(x0), Y(f(x0)), 5, accent, C.bg, 2);
      dot(ctx, X(x1), Y(f(x1)), 5, '#F5F0E6', C.bg, 2);
      label(ctx, 'P', X(x0) - 14, Y(f(x0)) - 12, { color: accent });
      label(ctx, 'Q', X(x1) + 8, Y(f(x1)) - 12, { color: C.ink });
      label(ctx, 'y = x² / 4', w - pad.r, pad.t + 4, { color: withAlpha(accent, .85), align: 'right', size: 11 });
      ro.set('secant', mSec.toFixed(3));
      ro.set('tangent', mTan.toFixed(3));
      ro.set('gap', x1 - x0 <= 0.09 ? '→ 0' : (x1 - x0).toFixed(2));
    };
    c.draw(draw);
    return { destroy() { bag.run(); } };
  }

  if (mode === 'tangent') {
    const target = cfg.targetSlope ?? 2;
    const tol = cfg.tol ?? 0.08;
    const xS = slider({ label: 'point a', min: 0.4, max: 4.4, step: 0.02, value: xpt, display: (v) => v.toFixed(2), accent, onInput: (v) => { xpt = v; update(); } });
    controls.append(xS.el);
    root.append(c.wrap, controls);
    const ro = readoutRow([
      { key: 'slope', label: 'tangent slope f′(a)', value: '—' },
      { key: 'target', label: 'target slope', value: target.toFixed(2) },
      { key: 'error', label: 'difference', value: '—' },
    ]);
    root.append(ro.el, status.el);
    const update = () => {
      const ctx = c.ctx, w = c.w, hh = c.h;
      const pad = { l: 42, r: 18, t: 22, b: 30 };
      ctx.clearRect(0, 0, w, hh); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, hh);
      const ax = axis(ctx, w, hh, pad, 0, 5, 0, 6.6, { xTicks: 5, yTicks: 4, xFmt: (v) => fmt(v, 0), yFmt: (v) => fmt(v, 0), accent });
      const { X, Y } = ax;
      // target slope guide line through point? draw small slope indicator at right
      ctx.beginPath();
      for (let i = 0; i <= 160; i++) { const x = 5 * i / 160; const px = X(x), py = Y(f(x)); i ? ctx.lineTo(px, py) : ctx.moveTo(px, py); }
      ctx.strokeStyle = accent; ctx.lineWidth = 2.6; ctx.stroke();
      const m = df(xpt);
      const ext = Math.min(1.8, xpt, 5 - xpt);
      line(ctx, X(xpt - ext), Y(f(xpt) - m * ext), X(xpt + ext), Y(f(xpt) + m * ext), m > 0 ? C.ink : withAlpha(accent, .35), 2.2);
      dot(ctx, X(xpt), Y(f(xpt)), 6.5, accent, C.bg, 2.4);
      label(ctx, `a = ${xpt.toFixed(2)}`, X(xpt) + 10, Y(f(xpt)) - 14, { color: C.ink });
      // slope gauge
      const gx = pad.l + 12, gy = pad.t + 16, gw = 160;
      line(ctx, gx, gy + 14, gx + gw, gy + 14, C.gridStrong, 4);
      const frac = Math.max(0, Math.min(1, (m + 1) / 5));
      line(ctx, gx, gy + 14, gx + gw * frac, gy + 14, accent, 4);
      const tpos = Math.max(0, Math.min(1, (target + 1) / 5));
      dot(ctx, gx + gw * tpos, gy + 14, 4.5, '#F5F0E6');
      label(ctx, 'slope', gx, gy, { color: C.muted, size: 10 });
      ro.set('slope', m.toFixed(3));
      ro.set('error', Math.abs(m - target).toFixed(3));
      if (Math.abs(m - target) <= tol) {
        status.set('● Tangent slope matched', 'is-ok');
        solve();
      } else {
        const dir = m < target ? 'raise a' : 'lower a';
        status.set(`Target ${target.toFixed(2)} — ${dir} to match`, '');
      }
    };
    c.draw(update);
    return { destroy() { bag.run(); } };
  }

  // riemann
  const tol = cfg.tolerance ?? 0.025;
  const nS = slider({ label: 'slices n', min: 1, max: 160, step: 1, value: n, display: (v) => String(v), accent, onInput: (v) => { n = v; update(); } });
  controls.append(nS.el);
  root.append(c.wrap, controls);
  const ro = readoutRow([
    { key: 'approx', label: 'rectangle sum', value: '—' },
    { key: 'exact', label: 'exact integral', value: areaExact.toFixed(3) },
    { key: 'err', label: 'error', value: '—' },
  ]);
  root.append(ro.el, status.el);
  const update = () => {
    const ctx = c.ctx, w = c.w, hh = c.h;
    const pad = { l: 42, r: 18, t: 22, b: 30 };
    ctx.clearRect(0, 0, w, hh); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, hh);
    const ax = axis(ctx, w, hh, pad, 0, 4.4, 0, 5.5, { xTicks: 4, yTicks: 4, xFmt: (v) => fmt(v, 0), yFmt: (v) => fmt(v, 0), accent });
    const { X, Y } = ax;
    const dx = 4 / n;
    let sum = 0;
    for (let i = 0; i < n; i++) {
      const x0 = i * dx;
      const yv = areaF(x0);
      sum += yv * dx;
      const px = X(x0), pw = Math.max(1, (dx / 4.4) * (w - pad.l - pad.r));
      const py = Y(yv);
      ctx.fillStyle = withAlpha(accent, 0.16 + 0.12 * ((i % 2) ? 1 : 0));
      ctx.fillRect(px, py, pw, Y(0) - py);
      ctx.strokeStyle = withAlpha(accent, 0.55); ctx.lineWidth = 1;
      ctx.strokeRect(px, py, pw, Y(0) - py);
    }
    ctx.beginPath();
    for (let i = 0; i <= 160; i++) { const x = 4 * i / 160; const px = X(x), py = Y(areaF(x)); i ? ctx.lineTo(px, py) : ctx.moveTo(px, py); }
    ctx.strokeStyle = C.ink; ctx.lineWidth = 2.4; ctx.stroke();
    label(ctx, 'f(x) = 0.25x² + 1', X(0.15), Y(areaF(0.5)) - 32, { color: C.ink2, size: 11 });
    const relErr = Math.abs(sum - areaExact) / areaExact;
    ro.set('approx', sum.toFixed(3));
    ro.set('err', (relErr * 100).toFixed(2) + '%');
    if (relErr <= tol) {
      status.set('● Accumulation converged', 'is-ok');
      solve();
    } else {
      status.set(`Left sum underestimates — error ${(relErr * 100).toFixed(1)}% · need ≤ ${(tol * 100).toFixed(1)}%`, '');
    }
  };
  c.draw(update);
  return { destroy() { bag.run(); } };
}
