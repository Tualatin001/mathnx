/** Bayes / natural frequencies: 1,000 people grid with prevalence, sensitivity & false-positive controls. */
import { attachCanvas, slider, readoutRow, statusPill, btn, cleanupBag, C, withAlpha, dot, label } from './util.js';
import { fmt } from '../ui.js';

const COLS = 50, ROWS = 20, N = 1000;
const ORDER = (() => {
  const arr = Array.from({ length: N }, (_, i) => i);
  let s = 1234567;
  const rand = () => { s = (s * 1664525 + 1013904223) >>> 0; return s / 4294967296; };
  for (let i = N - 1; i > 0; i--) { const j = Math.floor(rand() * (i + 1)); [arr[i], arr[j]] = [arr[j], arr[i]]; }
  return arr;
})();

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || '#F472B6';
  const mode = cfg.mode || 'explore';
  const bag = cleanupBag();
  let solved = false;
  let prev = cfg.prevalence ?? 0.01;
  let sens = cfg.sensitivity ?? 0.95;
  let fpr = cfg.fpr ?? 0.05;
  const targetPpv = cfg.targetPpv ?? 0.75;
  const solve = () => { if (solved) return; solved = true; status.set('● Positive results are now trustworthy — continue when ready', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);
  const cvs = attachCanvas(root, { aspect: 1.55, label: 'One thousand people grid showing true and false test positives' });
  bag.add(() => cvs.destroy());

  const controls = document.createElement('div');
  controls.className = 'sim-controls';
  const prevS = slider({ label: 'prevalence', min: 0.1, max: 20, step: 0.1, value: prev * 100, display: (v) => `${fmt(v, 1)}%`, accent, onInput: (v) => { prev = v / 100; update(); } });
  const sensS = slider({ label: 'sensitivity', min: 50, max: 100, step: 1, value: sens * 100, display: (v) => `${fmt(v, 0)}%`, accent, onInput: (v) => { sens = v / 100; update(); } });
  const fprS = slider({ label: 'false-positive rate', min: 0, max: 20, step: 0.5, value: fpr * 100, display: (v) => `${fmt(v, 1)}%`, accent, onInput: (v) => { fpr = v / 100; update(); } });
  controls.append(prevS.el, sensS.el, fprS.el);
  root.append(cvs.wrap, controls);

  const ro = readoutRow([
    { key: 'ppv', label: 'P(condition | positive)', value: '—' },
    { key: 'tp', label: 'true positives', value: '—' },
    { key: 'fp', label: 'false positives', value: '—' },
    { key: 'prev', label: 'prevalence', value: '—' },
  ]);
  const status = statusPill(mode === 'target' ? 'Each dot is one person · tune until PPV reaches 75%' : 'Each dot is one person', '');
  root.append(ro.el, status.el);
  if (mode === 'target') {
    const resetWrap = document.createElement('div');
    resetWrap.className = 'sim-actions sim-reset-row';
    resetWrap.appendChild(btn('Reset to rare-disease defaults', { iconName: 'reset', onClick: () => {
      prev = 0.01; sens = 0.95; fpr = 0.05;
      prevS.value = 1; sensS.value = 95; fprS.value = 5;
      update();
    } }));
    root.appendChild(resetWrap);
  }

  function counts() {
    const sick = N * prev;
    const healthy = N * (1 - prev);
    const tp = sick * sens, fn = sick * (1 - sens);
    const fp = healthy * fpr, tn = healthy * (1 - fpr);
    const ppv = (tp + fp) > 0 ? tp / (tp + fp) : 0;
    return { tp, fn, fp, tn, ppv };
  }

  function update() {
    const c = counts();
    const ctx = cvs.ctx, w = cvs.w, h = cvs.h;
    ctx.clearRect(0, 0, w, h); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, h);
    const padX = Math.max(20, w * 0.05);
    const top = 38;
    const gridW = w - padX * 2;
    const cell = Math.min(gridW / COLS, (h - top - 46) / ROWS);
    const ox = (w - cell * COLS) / 2;
    const oy = top + ((h - top - 46) - cell * ROWS) / 2;
    // categories sequence by count
    const cats = [
      { n: Math.round(c.tp), color: accent, kind: 'tp' },
      { n: Math.round(c.fn), color: withAlpha(accent, .28), kind: 'fn' },
      { n: Math.round(c.fp), color: '#FF8A65', kind: 'fp' },
      { n: Math.round(c.tn), color: 'rgba(205,228,221,.115)', kind: 'tn' },
    ];
    let total = cats.reduce((s, x) => s + x.n, 0);
    // adjust rounding to N
    while (total < N) { cats[3].n++; total++; }
    while (total > N) { const i = cats.findIndex((x) => x.n > 0 && x.kind === 'tn'); if (i >= 0) { cats[i].n--; total--; } else break; }
    const kindForCell = new Array(N);
    let cellIdx = 0;
    for (const cat of cats) {
      for (let k = 0; k < cat.n && cellIdx < N; k++) kindForCell[ORDER[cellIdx++]] = cat.kind;
    }
    const styles = {
      tp: { fill: accent, stroke: '#0A0F12', lw: .8, r: 0.45 },
      fn: { fill: withAlpha(accent, .32), stroke: accent, lw: .8, r: 0.42 },
      fp: { fill: '#FF8A65', stroke: '#0A0F12', lw: .8, r: 0.45 },
      tn: { fill: 'rgba(205,228,221,.12)', stroke: 'none', lw: 0, r: 0.3 },
    };
    for (let i = 0; i < N; i++) {
      const col = i % COLS, row = Math.floor(i / COLS);
      const x = ox + col * cell + cell / 2;
      const y = oy + row * cell + cell / 2;
      const st = styles[kindForCell[i] || 'tn'];
      ctx.beginPath();
      ctx.arc(x, y, cell * st.r, 0, Math.PI * 2);
      ctx.fillStyle = st.fill; ctx.fill();
      if (st.stroke !== 'none') { ctx.strokeStyle = st.stroke; ctx.lineWidth = st.lw; ctx.stroke(); }
    }
    // header
    label(ctx, '1,000 PEOPLE', ox, 20, { color: C.muted, size: 10 });
    label(ctx, `disease ${fmt(prev * 100, 1)}% · test +`, w - padX, 20, { align: 'right', color: C.ink2, size: 10 });
    // legend bottom
    const ly = h - 20;
    const items = [
      ['true +', accent, c.tp],
      ['false −', withAlpha(accent, .32), c.fn],
      ['false +', '#FF8A65', c.fp],
      ['true −', 'rgba(205,228,221,.35)', c.tn],
    ];
    let lx = ox;
    for (const [name, color, num] of items) {
      dot(ctx, lx + 5, ly, 4, color);
      label(ctx, `${name} ${Math.round(num)}`, lx + 15, ly, { color: C.ink2, size: 10 });
      lx += 118;
    }
    // big PPV
    label(ctx, `P(condition | +) = ${fmt(c.ppv * 100, 1)}%`, ox, h - 44, { color: c.ppv >= targetPpv && mode === 'target' ? C.green : C.ink, size: 13, weight: 700, font: 'JetBrains Mono, monospace' });

    ro.set('ppv', `${fmt(c.ppv * 100, 1)}%`);
    ro.set('tp', String(Math.round(c.tp)));
    ro.set('fp', String(Math.round(c.fp)));
    ro.set('prev', `${fmt(prev * 100, 1)}%`);
    ro.setClass('ppv', 'is-ok', c.ppv >= targetPpv);
    if (mode === 'target') {
      if (c.ppv >= targetPpv) {
        status.set(`● PPV ${fmt(c.ppv * 100, 1)}% ≥ 75% — positive results are now more likely true than false`, 'is-ok');
        solve();
      } else {
        status.set(`PPV ${fmt(c.ppv * 100, 1)}% — false positives outnumber true positives. Lower FPR and/or raise prevalence.`, '');
      }
    }
  }
  cvs.draw(update);
  return { destroy() { bag.run(); } };
}
