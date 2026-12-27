/** Least-squares regression on real NOAA Mauna Loa CO₂ annual means (1959–2025). */
import { attachCanvas, slider, readoutRow, statusPill, btn, cleanupBag, C, withAlpha, line, dot, label } from './util.js';
import { fmt } from '../ui.js';
import { loadData } from '../data.js';

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || '#F472B6';
  const mode = cfg.mode || 'explore';
  const bag = cleanupBag();
  let destroyed = false;
  let solved = false;
  const solve = () => { if (solved) return; solved = true; status?.set('● RMSE under threshold — keep exploring or continue', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);
  const loading = document.createElement('div');
  loading.className = 'sim-loading';
  loading.textContent = 'Loading NOAA Mauna Loa CO₂ observations…';
  root.appendChild(loading);

  let data = [];
  let slope = 1.0, intercept = 300;
  let best = null;
  let cvs = null, ro = null, status = null, sSlope = null, sInt = null;

  function stats(slope, intercept) {
    let sse = 0, mean = 0;
    for (const d of data) mean += d.ppm;
    mean /= data.length;
    let sst = 0;
    for (const d of data) {
      const x = d.year - 1959;
      const pred = intercept + slope * x;
      sse += (d.ppm - pred) ** 2;
      sst += (d.ppm - mean) ** 2;
    }
    const rmse = Math.sqrt(sse / data.length);
    const r2 = sst > 0 ? 1 - sse / sst : 0;
    return { rmse, r2, sse };
  }

  function computeBest() {
    const n = data.length;
    let mx = 0, my = 0;
    for (const d of data) { mx += d.year - 1959; my += d.ppm; }
    mx /= n; my /= n;
    let num = 0, den = 0;
    for (const d of data) { const x = d.year - 1959; num += (x - mx) * (d.ppm - my); den += (x - mx) ** 2; }
    const m = num / den, b = my - m * mx;
    best = { slope: m, intercept: b };
    return best;
  }

  function draw() {
    if (!cvs) return;
    const ctx = cvs.ctx, w = cvs.w, h = cvs.h;
    const pad = { l: 48, r: 66, t: 26, b: 38 };
    const x0 = pad.l, y0 = pad.t, plotW = w - pad.l - pad.r, plotH = h - pad.t - pad.b;
    const xmin = 1959, xmax = 2025, ymin = 300, ymax = 440;
    const X = (yr) => x0 + ((yr - xmin) / (xmax - xmin)) * plotW;
    const Y = (ppm) => y0 + (1 - (ppm - ymin) / (ymax - ymin)) * plotH;
    ctx.clearRect(0, 0, w, h); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, h);
    // grid
    for (let i = 0; i <= 4; i++) {
      const ppm = ymin + (ymax - ymin) * i / 4;
      const gy = Y(ppm);
      line(ctx, x0, gy, x0 + plotW, gy, C.grid, 1);
      label(ctx, `${ppm}`, x0 - 8, gy, { align: 'right', color: C.muted, size: 9 });
      const yr = xmin + (xmax - xmin) * i / 4;
      const gx = X(yr);
      line(ctx, gx, y0, gx, y0 + plotH, C.grid, 1);
      label(ctx, String(Math.round(yr)), gx, y0 + plotH + 16, { align: 'center', color: C.muted, size: 9 });
    }
    label(ctx, 'CO₂ (ppm)', x0, y0 - 12, { align: 'left', color: C.muted, size: 9 });
    label(ctx, 'year', x0 + plotW, y0 + plotH + 30, { align: 'right', color: C.muted, size: 9 });
    // residuals
    for (const d of data) {
      const pred = intercept + slope * (d.year - 1959);
      line(ctx, X(d.year), Y(d.ppm), X(d.year), Y(pred), withAlpha(C.warm, .32), 1.3);
    }
    // points
    for (const d of data) dot(ctx, X(d.year), Y(d.ppm), 3.4, withAlpha(accent, .9), C.bg, 1);
    // fitted line
    const y1 = intercept, y2 = intercept + slope * 66;
    line(ctx, X(1959), Y(y1), X(2025), Y(y2), '#F5F0E6', 2.3);
    // endpoint dots
    dot(ctx, X(1959), Y(y1), 4.5, '#F5F0E6', C.bg, 1.5);
    dot(ctx, X(2025), Y(y2), 4.5, '#F5F0E6', C.bg, 1.5);
    // source tag
    label(ctx, 'NOAA GML · Mauna Loa annual mean', x0 + 8, y0 + 13, { color: C.muted, size: 9 });
    label(ctx, 'observed', x0 + plotW + 10, y0 + 8, { color: withAlpha(accent, .95), size: 10 });
    dot(ctx, x0 + plotW + 3, y0 + 8, 3.5, accent);
    label(ctx, 'model', x0 + plotW + 10, y0 + 26, { color: C.ink, size: 10 });
    line(ctx, x0 + plotW - 2, y0 + 26, x0 + plotW + 8, y0 + 26, '#F5F0E6', 2.2);

    const st = stats(slope, intercept);
    ro.set('slope', `${fmt(slope, 2)} ppm/yr`);
    ro.set('intercept', `${fmt(intercept, 1)} ppm`);
    ro.set('rmse', `${fmt(st.rmse, 2)} ppm`);
    ro.set('r2', fmt(st.r2, 3));
    const target = cfg.tolerance ?? 5.2;
    if (mode === 'fit') {
      if (st.rmse <= target) {
        status.set(`● RMSE ${fmt(st.rmse, 2)} ppm — found the trend (best possible ${fmt(best?.rmse ?? 0, 2)})`, 'is-ok');
        solve();
      } else {
        status.set(`Goal: RMSE ≤ ${target.toFixed(1)} ppm — currently ${fmt(st.rmse, 2)} ppm`, '');
      }
    }
  }
  function clampY(y, lo, hi) { return Math.max(lo, Math.min(hi, y)); }

  const init = async () => {
    try {
      const j = await loadData('co2');
      if (destroyed) return;
      data = j.observations || [];
    } catch (e) {
      loading.textContent = 'Could not load NOAA CO₂ data.';
      return;
    }
    loading.remove();
    computeBest();
    cvs = attachCanvas(root, { aspect: 1.65, label: 'Scatter plot of annual CO₂ observations with a tunable line of best fit' });
    bag.add(() => cvs.destroy());
    const controls = document.createElement('div');
    controls.className = 'sim-controls';
    sSlope = slider({ label: 'slope', min: 0.3, max: 3, step: 0.05, value: slope, display: (v) => `${v.toFixed(2)} ppm/yr`, accent, onInput: (v) => { slope = v; draw(); } });
    sInt = slider({ label: 'line at 1959', min: 240, max: 420, step: 1, value: intercept, display: (v) => `${v.toFixed(0)} ppm`, accent, onInput: (v) => { intercept = v; draw(); } });
    controls.append(sSlope.el, sInt.el);
    if (mode === 'explore') {
      const actions = document.createElement('div');
      actions.className = 'sim-actions';
      actions.append(
        btn('Fit least squares', { kind: 'primary', iconName: 'spark', onClick: () => {
          slope = Math.round(best.slope * 100) / 100;
          intercept = Math.round(best.intercept);
          sSlope.value = slope; sInt.value = intercept;
          draw();
        } }),
        btn('Random line', { iconName: 'reset', onClick: () => {
          slope = 0.8; intercept = 340; sSlope.value = slope; sInt.value = intercept; draw();
        } }),
      );
      controls.appendChild(actions);
    }
    root.append(cvs.wrap, controls);
    ro = readoutRow([
      { key: 'slope', label: 'slope', value: '—' },
      { key: 'intercept', label: 'predicted 1959', value: '—' },
      { key: 'rmse', label: 'RMSE', value: '—' },
      { key: 'r2', label: 'R²', value: '—' },
    ]);
    status = statusPill(mode === 'fit' ? 'Goal: tune slope & 1959 intercept until RMSE ≤ 5.2 ppm' : 'Move the line or press Fit least squares', '');
    root.append(ro.el, status.el);
    cvs.draw(draw);
    if (mode === 'fit') status.set('Goal: tune slope & 1959 intercept until RMSE ≤ 5.2 ppm', '');
    else status.set('Move the line or press Fit least squares', '');
  };
  init();
  return { destroy() { destroyed = true; bag.run(); } };
}
