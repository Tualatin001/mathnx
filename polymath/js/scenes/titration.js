/** Acid–base titration: live pH curve + indicator-coloured beaker. */
import { attachCanvas, slider, readoutRow, statusPill, btn, cleanupBag, C, withAlpha, axis, line, dot, label } from './util.js';
import { fmt } from '../ui.js';

const Ca = 0.1, V0 = 25, Veq = 25;

function phAt(V, pKa) {
  if (V <= 0.02) return 0.5 * (pKa - Math.log10(Ca));
  if (V < Veq - 0.05) {
    const nA = Ca * (V0 - V);
    const nB = Ca * V;
    return pKa + Math.log10(Math.max(1e-9, nB) / Math.max(1e-9, nA));
  }
  if (Math.abs(V - Veq) <= 0.05) return 7 + 0.5 * pKa + 0.5 * Math.log10(0.05);
  const excess = Ca * (V - Veq); // mmol
  if (excess <= 0) return 7 + 0.5 * pKa + 0.5 * Math.log10(0.05);
  const cOH = excess / (V0 + V); // mol/L approx (mmol/mL = mol/L)
  return Math.max(7, Math.min(12.6, 14 + Math.log10(Math.max(1e-9, cOH))));
}

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || '#FF6B4A';
  const pKa = cfg.pKa ?? 4.76;
  const mode = cfg.mode || 'explore';
  const targetVol = cfg.targetVolume ?? 25;
  const tol = cfg.tol ?? 0.6;
  const bag = cleanupBag();
  let solved = false;
  let V = 0;
  let anim = null;
  let raf = 0;
  const solve = () => { if (solved) return; solved = true; status.set('● Equivalence point reached', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);

  const cvs = attachCanvas(root, { aspect: 1.65, label: 'Titration curve and indicator beaker' });
  bag.add(() => { cancelAnimationFrame(raf); cvs.destroy(); });

  const controls = document.createElement('div');
  controls.className = 'sim-controls';
  const vS = slider({ label: 'base added', min: 0, max: 40, step: 0.1, value: V, display: (v) => `${v.toFixed(1)} mL`, accent, onInput: (v) => { stopAuto(); V = v; update(); } });
  controls.appendChild(vS.el);
  const actions = document.createElement('div');
  actions.className = 'sim-actions';
  const autoBtn = btn('Auto-titrate', { kind: 'primary', iconName: 'play', onClick: () => toggleAuto() });
  const resetBtn = btn('Reset', { iconName: 'reset', onClick: () => { stopAuto(); V = 0; vS.value = 0; update(); } });
  actions.append(autoBtn, resetBtn);
  controls.appendChild(actions);
  root.append(cvs.wrap, controls);

  const ro = readoutRow([
    { key: 'ph', label: 'pH', value: '—' },
    { key: 'vol', label: 'base added', value: '0.0 mL' },
    { key: 'region', label: 'region', value: '—' },
  ]);
  const status = statusPill(mode === 'target' ? 'Find the steepest jump: hit the equivalence volume' : 'Move the slider or press Auto-titrate', '');
  root.append(ro.el, status.el);

  function stopAuto() {
    if (anim) { cancelAnimationFrame(raf); anim = null; autoBtn.innerHTML = '<span>Auto-titrate</span>'; }
  }
  function toggleAuto() {
    if (anim) { stopAuto(); return; }
    if (V >= 40) V = 0;
    anim = { start: performance.now(), from: V };
    autoBtn.innerHTML = '<span>Pause</span>';
    const tick = (now) => {
      if (!anim) return;
      const u = Math.min(1, (now - anim.start) / 2800);
      V = Math.min(40, anim.from + (40 - anim.from) * u);
      vS.value = V;
      update();
      if (u < 1) raf = requestAnimationFrame(tick);
      else { anim = null; autoBtn.innerHTML = '<span>Auto-titrate</span>'; }
    };
    raf = requestAnimationFrame(tick);
  }

  function indicatorColor(ph) {
    // phenolphthalein: colourless below ~8.2, pink to magenta above
    if (ph < 8.0) return { fill: 'rgba(120, 190, 220, .14)', stroke: 'rgba(160,210,230,.35)' };
    const t = Math.max(0, Math.min(1, (ph - 8.0) / 2.2));
    const r = Math.round(120 + (255 - 120) * t);
    const g = Math.round(190 - 120 * t);
    const b = Math.round(220 - 70 * t);
    return { fill: `rgba(${r}, ${g}, ${b}, ${0.2 + 0.32 * t})`, stroke: `rgba(${r}, ${g}, ${b}, .7)` };
  }

  function update() {
    const ctx = cvs.ctx, w = cvs.w, h = cvs.h;
    ctx.clearRect(0, 0, w, h); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, h);
    const ph = phAt(V, pKa);
    const beakerW = Math.min(170, w * 0.24);
    const bx = 18, by = 34, bh = h - 62;
    // beaker liquid
    const liqTop = by + bh * 0.22;
    const col = indicatorColor(ph);
    const ctx2 = ctx;
    ctx2.save();
    ctx2.beginPath();
    ctx2.moveTo(bx + 8, liqTop);
    ctx2.lineTo(bx + 8, by + bh - 10);
    ctx2.quadraticCurveTo(bx + 8, by + bh, bx + 20, by + bh);
    ctx2.lineTo(bx + beakerW - 20, by + bh);
    ctx2.quadraticCurveTo(bx + beakerW - 8, by + bh, bx + beakerW - 8, by + bh - 10);
    ctx2.lineTo(bx + beakerW - 8, liqTop);
    ctx2.closePath();
    ctx2.fillStyle = col.fill; ctx2.fill();
    // liquid surface shimmer
    ctx2.beginPath();
    for (let i = 0; i <= 30; i++) {
      const x = bx + 8 + (beakerW - 16) * i / 30;
      const y = liqTop + Math.sin(i * 0.5 + V * 0.2) * 1.6;
      i ? ctx2.lineTo(x, y) : ctx2.moveTo(x, y);
    }
    ctx2.strokeStyle = col.stroke; ctx2.lineWidth = 1.5; ctx2.stroke();
    ctx2.restore();
    // beaker glass outline
    ctx2.save();
    ctx2.strokeStyle = 'rgba(205,228,221,.38)'; ctx2.lineWidth = 2;
    ctx2.beginPath();
    ctx2.moveTo(bx, by);
    ctx2.lineTo(bx, by + bh - 8);
    ctx2.quadraticCurveTo(bx, by + bh, bx + 12, by + bh);
    ctx2.lineTo(bx + beakerW - 12, by + bh);
    ctx2.quadraticCurveTo(bx + beakerW, by + bh, bx + beakerW, by + bh - 8);
    ctx2.lineTo(bx + beakerW, by);
    ctx2.stroke();
    // graduation marks
    for (let i = 1; i <= 4; i++) {
      const gy = by + bh - 12 - (bh - 24) * i / 5;
      line(ctx2, bx + 2, gy, bx + 16, gy, 'rgba(205,228,221,.24)', 1);
    }
    ctx2.restore();
    label(ctx, 'pH', bx + beakerW / 2, by - 12, { align: 'center', color: C.muted, size: 10 });
    label(ctx, fmt(ph, 2), bx + beakerW / 2, by + 6, { align: 'center', color: C.ink, size: 18, weight: 700, font: 'Fraunces, serif' });
    label(ctx, V === 0 ? 'weak acid' : V < 24.4 ? 'buffer' : V <= 25.6 ? 'equivalence jump' : 'excess base', bx + beakerW / 2, by + bh - 16, { align: 'center', color: col.stroke, size: 10 });

    // titration curve
    const pad = { l: 42, r: 18, t: 24, b: 34 };
    const x0 = bx + beakerW + 26;
    const plotW = w - x0 - pad.r, plotH = h - pad.t - pad.b;
    const X = (v) => x0 + (v / 40) * plotW;
    const Y = (p) => pad.t + (1 - (p / 14)) * plotH;
    ctx.save();
    for (let i = 0; i <= 4; i++) {
      const gy = pad.t + (plotH * i) / 4;
      line(ctx, x0, gy, x0 + plotW, gy, C.grid, 1);
      label(ctx, String(14 - i * 3.5).replace('.5', '.5'), x0 - 8, gy, { align: 'right', color: C.muted, size: 9 });
      const gx = x0 + (plotW * i) / 4;
      line(ctx, gx, pad.t, gx, pad.t + plotH, C.grid, 1);
      label(ctx, String(i * 10), gx, pad.t + plotH + 16, { align: 'center', color: C.muted, size: 9 });
    }
    label(ctx, 'pH', x0 - 8, pad.t - 12, { align: 'right', color: C.muted, size: 9 });
    label(ctx, 'base added (mL)', x0 + plotW, pad.t + plotH + 30, { align: 'right', color: C.muted, size: 9 });
    // curve
    ctx.beginPath();
    for (let i = 0; i <= 240; i++) {
      const v = 40 * i / 240;
      const py = Y(phAt(v, pKa));
      i ? ctx.lineTo(X(v), py) : ctx.moveTo(X(v), py);
    }
    ctx.strokeStyle = accent; ctx.lineWidth = 2.6; ctx.stroke();
    if (mode === 'explore' || solved) {
      const ex = X(25);
      line(ctx, ex, pad.t, ex, pad.t + plotH, withAlpha(C.ink2, .35), 1.3, [4, 5]);
      label(ctx, 'equivalence 25 mL', ex + 6, pad.t + 10, { color: withAlpha(C.ink2, .75), size: 9 });
    }
    const px = X(V), py = Y(ph);
    line(ctx, px, pad.t, px, pad.t + plotH, withAlpha(accent, .28), 1);
    dot(ctx, px, py, 6, accent, C.bg, 2);
    ctx.restore();

    ro.set('ph', fmt(ph, 2));
    ro.set('vol', `${V.toFixed(1)} mL`);
    ro.set('region', V < 24.4 ? (V < 0.3 ? 'weak acid' : 'buffer') : V <= 25.6 ? 'equivalence jump' : 'excess base');
    if (mode === 'target') {
      if (Math.abs(V - targetVol) <= tol) {
        status.set(`● Equivalence point at ${V.toFixed(1)} mL — pH ${fmt(ph, 2)}`, 'is-ok');
        solve();
      } else {
        status.set(`Aim for the steepest climb (${targetVol.toFixed(1)} mL)`, '');
      }
    }
  }
  cvs.draw(update);
  return { destroy() { bag.run(); } };
}
