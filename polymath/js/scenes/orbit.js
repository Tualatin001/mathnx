/** Kepler's Clockwork: real NASA planet data orrery + log-log law chart + balance challenge. */
import { attachCanvas, slider, readoutRow, statusPill, toggleBtns, cleanupBag, C, withAlpha, line, dot, label } from './util.js';
import { fmt } from '../ui.js';
import { loadData } from '../data.js';

const COLORS = ['#C9B8A8', '#F2C14E', '#5CC8F5', '#FF7A59', '#F4A261', '#E9C46A', '#7DD3FC', '#6D9BFF'];

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || C.blue;
  const mode = cfg.mode || 'explore';
  const bag = cleanupBag();
  let destroyed = false;
  let solved = false;
  const solve = () => { if (solved) return; solved = true; status?.set('● Orbit balanced — keep exploring or continue', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);
  const loading = document.createElement('div');
  loading.className = 'sim-loading';
  loading.textContent = 'Loading NASA planetary data…';
  root.appendChild(loading);

  let planets = [];
  let selected = 2; // Earth
  let period = 4;
  let cvs = null;
  let ro = null;
  let status = null;
  let selector = null;
  let periodSlider = null;

  const mapR = (au) => 18 + 148 * Math.log10(1 + au) / Math.log10(31);

  function drawExplore() {
    if (!cvs) return;
    const ctx = cvs.ctx, w = cvs.w, h = cvs.h;
    ctx.clearRect(0, 0, w, h); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, h);
    const orreryW = w * 0.57;
    const cx = orreryW * 0.5, cy = h * 0.5;
    const maxR = Math.min(orreryW * 0.43, h * 0.43);
    const R = (au) => 14 + (maxR - 14) * (Math.log10(1 + au) / Math.log10(31));
    // starfield subtle
    for (let i = 0; i < 28; i++) {
      const x = (i * 197.3) % orreryW, y = (i * 91.7) % h;
      dot(ctx, x, y, 0.9, 'rgba(220,235,230,.14)');
    }
    // sun
    const grd = ctx.createRadialGradient(cx, cy, 2, cx, cy, 26);
    grd.addColorStop(0, 'rgba(255,210,120,.95)'); grd.addColorStop(.5, 'rgba(255,170,70,.35)'); grd.addColorStop(1, 'rgba(255,170,70,0)');
    ctx.fillStyle = grd; ctx.beginPath(); ctx.arc(cx, cy, 26, 0, Math.PI * 2); ctx.fill();
    dot(ctx, cx, cy, 8, '#FFD47A');
    label(ctx, 'Sun', cx, cy + 17, { align: 'center', color: withAlpha(C.gold, .8), size: 10 });
    const angles = [0.4, 2.3, 4.2, 5.4, 0.9, 3.3, 5.0, 1.8];
    planets.forEach((p, i) => {
      const r = R(p.au);
      ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI * 2);
      ctx.strokeStyle = i === selected ? withAlpha(accent, .55) : 'rgba(205,228,221,.12)';
      ctx.lineWidth = i === selected ? 1.6 : 1; ctx.stroke();
      const ang = angles[i % angles.length];
      const px = cx + Math.cos(ang) * r, py = cy - Math.sin(ang) * r;
      dot(ctx, px, py, selected === i ? 6 : 4.2, COLORS[i % COLORS.length], C.bg, 1.6);
      if (selected === i) {
        dot(ctx, px, py, 12, 'transparent', withAlpha(COLORS[i % COLORS.length], .55), 1.5);
      }
      label(ctx, p.name.slice(0, 2).toUpperCase(), px + 8, py - 7, { color: selected === i ? C.ink : C.muted, size: 9 });
    });
    label(ctx, 'SOLAR SYSTEM · NASA DATA', 16, 22, { color: C.muted, size: 10 });
    label(ctx, 'radial scale compressed (log)', 16, 37, { color: withAlpha(C.muted, .7), size: 9 });

    // chart
    const cxl = orreryW + 18;
    const cw = w - cxl - 14;
    const pad = { l: 40, r: 12, t: 36, b: 36 };
    const plotW = cw - pad.l - pad.r, plotH = h - pad.t - pad.b;
    const x0 = cxl + pad.l, y0 = pad.t;
    ctx.save();
    ctx.strokeStyle = C.grid; ctx.lineWidth = 1;
    for (let i = 0; i <= 3; i++) {
      const py = y0 + plotH * i / 3;
      line(ctx, x0, py, x0 + plotW, py, C.grid, 1);
      const logT = 3.2 - i * 1.2; // 0.01 to 1000 days? in years: 10^-2..10^2? use 0.1..1000? let's use years 0.1..1000? periods 0.24..164 y -> log10 -0.62..2.2
    }
    // axes in log10 period years (-1..3) and log10 au (-0.5..1.6)
    const xmin = -0.5, xmax = 1.65, ymin = -1, ymax = 3;
    const X = (au) => x0 + ((Math.log10(au) - xmin) / (xmax - xmin)) * plotW;
    const Y = (py) => y0 + (1 - (Math.log10(py) - ymin) / (ymax - ymin)) * plotH;
    ctx.strokeStyle = C.grid;
    for (let i = 0; i <= 4; i++) {
      const gy = y0 + plotH * i / 4;
      line(ctx, x0, gy, x0 + plotW, gy, C.grid, 1);
      const val = Math.pow(10, ymin + (ymax - ymin) * (1 - i / 4));
      label(ctx, val >= 1 ? `${fmt(val, val < 10 ? 1 : 0)}y` : `${fmt(val * 365, 0)}d`, x0 - 6, gy, { align: 'right', color: C.muted, size: 9 });
    }
    for (let i = 0; i <= 4; i++) {
      const gx = x0 + plotW * i / 4;
      line(ctx, gx, y0, gx, y0 + plotH, C.grid, 1);
      const val = Math.pow(10, xmin + (xmax - xmin) * i / 4);
      label(ctx, `${fmt(val, val < 10 ? 1 : 0)} AU`, gx, y0 + plotH + 18, { align: 'center', color: C.muted, size: 9 });
    }
    // Kepler relation T = a^1.5 line
    const kp = [];
    for (let i = 0; i <= 40; i++) {
      const au = Math.pow(10, xmin + (xmax - xmin) * i / 40);
      kp.push([X(au), Y(Math.pow(au, 1.5))]);
    }
    ctx.beginPath(); kp.forEach(([x, y], i) => i ? ctx.lineTo(x, y) : ctx.moveTo(x, y));
    ctx.strokeStyle = withAlpha(accent, .45); ctx.lineWidth = 1.4; ctx.setLineDash([4, 4]); ctx.stroke(); ctx.setLineDash([]);
    planets.forEach((p, i) => {
      const px = X(p.au), py = Y(p.period_y);
      const on = i === selected;
      if (on) dot(ctx, px, py, 11, withAlpha(COLORS[i % COLORS.length], .18));
      dot(ctx, px, py, on ? 5.5 : 3.8, COLORS[i % COLORS.length], C.bg, 1.4);
      label(ctx, p.name.slice(0, 2), px + 7, py - 8, { color: on ? C.ink : C.muted, size: 9 });
    });
    label(ctx, 'T² = a³  (dashed)', x0 + 4, y0 - 14, { color: withAlpha(accent, .8), size: 10 });
    label(ctx, 'period vs distance · log–log', x0 + plotW, y0 - 14, { align: 'right', color: C.muted, size: 9 });
    ctx.restore();

    if (ro) {
      const p = planets[selected];
      ro.set('name', p.name);
      ro.set('dist', `${fmt(p.au, 2)} AU`);
      ro.set('period', p.period_y < 1 ? `${fmt(p.period_d, 1)} d` : `${fmt(p.period_y, 1)} yr`);
      ro.set('speed', `${fmt(p.velocity_kms, 1)} km/s`);
      ro.set('mass', `${fmt(p.mass_1e24, p.mass_1e24 > 100 ? 0 : 2)} ×10²⁴ kg`);
    }
  }

  function drawKepler() {
    if (!cvs) return;
    const ctx = cvs.ctx, w = cvs.w, h = cvs.h;
    ctx.clearRect(0, 0, w, h); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, h);
    const a = cfg.distance ?? 4;
    const a3 = a * a * a;
    const T2 = period * period;
    const cx = w * 0.35, cy = h * 0.5;
    const R = Math.min(w * 0.27, h * 0.38);
    // orbit
    ctx.beginPath(); ctx.arc(cx, cy, R, 0, Math.PI * 2);
    ctx.strokeStyle = withAlpha(accent, .55); ctx.lineWidth = 2; ctx.stroke();
    const grd = ctx.createRadialGradient(cx, cy, 2, cx, cy, 28);
    grd.addColorStop(0, 'rgba(255,210,120,.95)'); grd.addColorStop(1, 'rgba(255,170,70,0)');
    ctx.fillStyle = grd; ctx.beginPath(); ctx.arc(cx, cy, 28, 0, Math.PI * 2); ctx.fill();
    dot(ctx, cx, cy, 8, '#FFD47A');
    label(ctx, 'Sun', cx, cy + 17, { align: 'center', color: withAlpha(C.gold, .8), size: 10 });
    // object position; angle proportional to 1/period? animate subtly
    const ang = -0.6; // fixed position for clarity
    const ox = cx + Math.cos(ang) * R, oy = cy - Math.sin(ang) * R;
    dot(ctx, ox, oy, 8, accent, C.bg, 2);
    label(ctx, `a = ${a} AU`, cx + R * 0.72, cy - 8, { color: C.ink2, size: 10 });
    line(ctx, cx, cy, ox, oy, withAlpha(C.ink2, .35), 1.2, [3, 4]);
    label(ctx, `assumed T = ${fmt(period, 1)} yr`, 16, 24, { color: C.ink, size: 11 });
    // balance bars on right
    const bx = w * 0.6, by = h * 0.28, bw = Math.min(w * 0.33, 260);
    const maxV = Math.max(a3, T2, 80);
    label(ctx, 'KEPLER BALANCE', bx, by - 22, { color: C.muted, size: 10 });
    label(ctx, `a³ = ${fmt(a3, 1)}`, bx, by - 4, { color: C.ink2, size: 11 });
    ctx.fillStyle = 'rgba(205,228,221,.1)'; ctx.fillRect(bx, by + 6, bw, 12);
    ctx.fillStyle = withAlpha(accent, .85); ctx.fillRect(bx, by + 6, bw * Math.min(1, a3 / maxV), 12);
    label(ctx, `T² = ${fmt(T2, 1)}`, bx, by + 40, { color: C.ink2, size: 11 });
    ctx.fillStyle = 'rgba(205,228,221,.1)'; ctx.fillRect(bx, by + 50, bw, 12);
    ctx.fillStyle = Math.abs(T2 - a3) < 0.5 ? withAlpha(C.green, .95) : withAlpha(C.warm, .85); ctx.fillRect(bx, by + 50, bw * Math.min(1, T2 / maxV), 12);
    const diff = Math.abs(T2 - a3);
    label(ctx, diff < 0.5 ? 'Balanced ✓' : `difference ${fmt(diff, 1)}`, bx, by + 86, { color: diff < 0.5 ? C.green : C.ink2, size: 11 });
    if (ro) {
      ro.set('t2', fmt(T2, 2));
      ro.set('a3', fmt(a3, 2));
      ro.set('period', `${fmt(period, 1)} yr`);
    }
    const tol = cfg.tol ?? 0.25;
    if (Math.abs(period - (cfg.targetPeriod ?? 8)) <= tol) {
      status.set('● Balanced: T² = a³ for a = 4 AU', 'is-ok');
      solve();
    } else {
      status.set(`Make T² equal a³ = ${fmt(a3, 1)} — adjust the period`, '');
    }
  }

  function selectPlanet(idx) {
    selected = idx;
    selector?.setActive(String(idx));
    drawExplore();
  }

  const init = async () => {
    try {
      const data = await loadData('planets');
      if (destroyed) return;
      planets = data.planets;
    } catch (e) {
      loading.textContent = 'Could not load planetary data.';
      return;
    }
    loading.remove();
    cvs = attachCanvas(root, { aspect: 1.62, label: mode === 'kepler' ? 'Orbit balance simulation' : 'Solar system orrery and Kepler chart' });
    bag.add(() => cvs.destroy());
    const controls = document.createElement('div');
    controls.className = 'sim-controls';
    root.append(cvs.wrap, controls);

    if (mode === 'kepler') {
      const a = cfg.distance ?? 4;
      periodSlider = slider({ label: 'assumed orbital period T', min: 2, max: 24, step: 0.1, value: period, display: (v) => `${v.toFixed(1)} yr`, accent, onInput: (v) => { period = v; drawKepler(); } });
      controls.appendChild(periodSlider.el);
      ro = readoutRow([
        { key: 't2', label: 'T²', value: '—' },
        { key: 'a3', label: `a³ (a=${a})`, value: fmt(a * a * a, 1) },
        { key: 'period', label: 'period', value: '—' },
      ]);
      status = statusPill('Make T² = a³', '');
      root.append(ro.el, status.el);
      cvs.draw(drawKepler);
      return;
    }

    // explore / find mode
    selector = toggleBtns(planets.map((p, i) => ({ id: String(i), label: p.name })), {
      active: String(selected),
      onPick: (id) => {
        const idx = Number(id);
        if (mode === 'find') {
          const target = cfg.target;
          if (planets[idx]?.name === target) {
            selected = idx;
            status.set(`● Correct — ${planets[idx].name}`, 'is-ok');
            solve();
            drawExplore();
          } else {
            status.set(`Not ${planets[idx]?.name}. Look at distance and period clues.`, 'is-warn');
          }
        } else {
          selectPlanet(idx);
        }
      },
    });
    const selWrap = document.createElement('div');
    selWrap.className = 'sim-selector';
    selWrap.appendChild(selector.el);
    controls.appendChild(selWrap);
    root.append(cvs.wrap, controls);
    ro = readoutRow([
      { key: 'name', label: 'planet', value: '—' },
      { key: 'dist', label: 'distance', value: '—' },
      { key: 'period', label: 'orbital period', value: '—' },
      { key: 'speed', label: 'orbital speed', value: '—' },
      { key: 'mass', label: 'mass', value: '—' },
    ]);
    status = statusPill(mode === 'find' ? (cfg.prompt || 'Click the planet that matches the clue') : 'Click a planet in the orrery or selector to inspect it', '');
    root.append(ro.el, status.el);
    // canvas click -> select planet
    cvs.canvas.addEventListener('click', (ev) => {
      if (mode === 'find') return;
      const rect = cvs.canvas.getBoundingClientRect();
      const mx = ev.clientX - rect.left, my = ev.clientY - rect.top;
      const w = cvs.w, h = cvs.h;
      const orreryW = w * 0.57, cx = orreryW * 0.5, cy = h * 0.5;
      const maxR = Math.min(orreryW * 0.43, h * 0.43);
      const R = (au) => 14 + (maxR - 14) * (Math.log10(1 + au) / Math.log10(31));
      const angles = [0.4, 2.3, 4.2, 5.4, 0.9, 3.3, 5.0, 1.8];
      let best = -1, bestD = 26;
      planets.forEach((p, i) => {
        const r = R(p.au), ang = angles[i % angles.length];
        const px = cx + Math.cos(ang) * r, py = cy - Math.sin(ang) * r;
        const d = Math.hypot(mx - px, my - py);
        if (d < bestD) { bestD = d; best = i; }
      });
      if (best >= 0) selectPlanet(best);
    });
    cvs.draw(drawExplore);
    if (mode === 'explore') drawExplore();
    else drawExplore();
  };
  init();
  return { destroy() { destroyed = true; bag.run(); } };
}
