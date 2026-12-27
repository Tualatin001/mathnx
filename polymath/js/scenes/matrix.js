/** Linear map scene: drag a 2×2 matrix and watch the plane stretch, shear and rotate. */
import { attachCanvas, slider, readoutRow, statusPill, btn, cleanupBag, C, withAlpha, line, dot, label } from './util.js';
import { fmt } from '../ui.js';

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || C.gold;
  const mode = cfg.mode || 'explore';
  const bag = cleanupBag();
  let solved = false;
  const solve = () => { if (solved) return; solved = true; status.set('● Goal reached — keep exploring or continue', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);

  let a = 1.2, b = 0.4, c = 0.2, d = 1.4;
  if (mode === 'determinant') { a = 1; b = 1; c = 0.2; d = 2; }
  if (mode === 'matrix') { a = 1; b = 0; c = 0; d = 1; }

  const cvs = attachCanvas(root, { aspect: 1.5, label: 'Transformed coordinate grid' });
  bag.add(() => cvs.destroy());
  const controls = document.createElement('div');
  controls.className = 'sim-controls sim-controls-grid';
  const mk = (key, val) => slider({ label: key, min: -4, max: 4, step: 0.1, value: val, display: (v) => v.toFixed(1), accent, onInput: (v) => { state[key] = v; update(); } });
  const state = { a, b, c, d };
  const sA = mk('a', state.a), sB = mk('b', state.b), sC = mk('c', state.c), sD = mk('d', state.d);
  controls.append(sA.el, sB.el, sC.el, sD.el);
  root.append(cvs.wrap, controls);

  if (mode === 'explore') {
    const presets = document.createElement('div');
    presets.className = 'sim-actions';
    const apply = (na, nb, nc, nd, labelText) => {
      const vals = [na, nb, nc, nd];
      const sliders = [sA, sB, sC, sD];
      vals.forEach((v, i) => { state[['a', 'b', 'c', 'd'][i]] = v; sliders[i].value = v; });
      update();
    };
    presets.append(
      btn('Stretch', { onClick: () => apply(2, 0, 0, 0.5, 'Stretch') }),
      btn('Shear', { onClick: () => apply(1, 1, 0, 1, 'Shear') }),
      btn('Rotate 90°', { onClick: () => apply(0, -1, 1, 0, 'Rotate') }),
      btn('Reflect y=x', { onClick: () => apply(0, 1, 1, 0, 'Reflect') }),
      btn('Reset', { iconName: 'reset', onClick: () => apply(1.2, 0.4, 0.2, 1.4, 'Reset') }),
    );
    root.append(presets);
  }
  const ro = readoutRow([
    { key: 'det', label: 'det(A)', value: '—' },
    { key: 'trace', label: 'trace', value: '—' },
    { key: 'area', label: 'area scale', value: '—' },
    { key: 'kind', label: 'geometry', value: '—' },
  ]);
  const status = statusPill(mode === 'determinant' ? 'Goal: det(A) = +6.00' : mode === 'matrix' ? 'Goal: 90° counterclockwise rotation' : 'Presets and sliders — discover the geometry', '');
  root.append(ro.el, status.el);

  function update() {
    const { a, b, c, d } = state;
    const det = a * d - b * c;
    const trace = a + d;
    const ctx = cvs.ctx, w = cvs.w, h = cvs.h;
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, h);
    const cx = w * 0.5, cy = h * 0.5;
    const span = Math.min(w, h) * 0.36;
    const sc = span / 2.2; // 2.2 units
    const P = (x, y) => [cx + x * sc, cy - y * sc];
    // original grid subtle
    ctx.save();
    for (let i = -3; i <= 3; i++) {
      const [x1, y1] = P(i, -3), [x2, y2] = P(i, 3);
      line(ctx, x1, y1, x2, y2, 'rgba(205,228,221,.055)', 1);
      const [x3, y3] = P(-3, i), [x4, y4] = P(3, i);
      line(ctx, x3, y3, x4, y4, 'rgba(205,228,221,.055)', 1);
    }
    // transformed grid lines: image of x=const and y=const
    for (let i = -3; i <= 3; i++) {
      const p1 = P(a * i + b * -3, c * i + d * -3);
      const p2 = P(a * i + b * 3, c * i + d * 3);
      line(ctx, p1[0], p1[1], p2[0], p2[1], withAlpha(accent, .22), 1.1);
      const q1 = P(a * -3 + b * i, c * -3 + d * i);
      const q2 = P(a * 3 + b * i, c * 3 + d * i);
      line(ctx, q1[0], q1[1], q2[0], q2[1], withAlpha(accent, .22), 1.1);
    }
    // original unit square ghost
    const ghost = [P(0, 0), P(1, 0), P(1, 1), P(0, 1)];
    ctx.beginPath(); ghost.forEach(([x, y], i) => i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)); ctx.closePath();
    ctx.strokeStyle = 'rgba(244,239,228,.26)'; ctx.setLineDash([4, 4]); ctx.lineWidth = 1.3; ctx.stroke(); ctx.setLineDash([]);
    // transformed unit square
    const sq = [P(0, 0), P(a, c), P(a + b, c + d), P(b, d)];
    ctx.beginPath(); sq.forEach(([x, y], i) => i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)); ctx.closePath();
    ctx.fillStyle = withAlpha(accent, .2); ctx.fill();
    ctx.strokeStyle = accent; ctx.lineWidth = 2.2; ctx.stroke();
    // axes fixed
    line(ctx, ...P(-3, 0), ...P(3, 0), C.line, 1.2);
    line(ctx, ...P(0, -3), ...P(0, 3), C.line, 1.2);
    // basis vectors
    const origin = P(0, 0);
    const e1 = P(a, c), e2 = P(b, d);
    line(ctx, origin[0], origin[1], e1[0], e1[1], C.ink, 3.1);
    line(ctx, origin[0], origin[1], e2[0], e2[1], '#FFB088', 3.1);
    dot(ctx, e1[0], e1[1], 5, C.ink, C.bg, 1.5);
    dot(ctx, e2[0], e2[1], 5, '#FFB088', C.bg, 1.5);
    label(ctx, 'e₁', e1[0] + 8, e1[1] - 9, { color: C.ink });
    label(ctx, 'e₂', e2[0] + 8, e2[1] - 9, { color: '#FFB088' });
    label(ctx, `A = [[${fmt(a, 1)}, ${fmt(b, 1)}], [${fmt(c, 1)}, ${fmt(d, 1)}]]`, w - 16, 22, { align: 'right', color: C.ink2, size: 11 });
    ro.set('det', fmt(det, 2));
    ro.set('trace', fmt(trace, 2));
    ro.set('area', fmt(Math.abs(det), 2));
    let kind = 'area preserved';
    if (Math.abs(det) < 0.05) kind = 'collapses to line';
    else if (det < 0) kind = 'flips orientation';
    else if (Math.abs(trace) < 0.08 && Math.abs(det - 1) < 0.1) kind = 'rotation / reflection';
    else if (Math.abs(a - d) < 0.08 && Math.abs(b + c) < 0.12 && det > 0) kind = 'rotation-like';
    else if (det > 1) kind = 'stretches area';
    else if (det < 1) kind = 'shrinks area';
    ro.set('kind', kind);
    if (mode === 'determinant') {
      if (Math.abs(det - cfg.target) <= (cfg.tol ?? 0.2) && det > 0) {
        status.set('● Area scale matched: det = +6', 'is-ok');
        solve();
      } else {
        status.set(`Goal: det(A) = +${fmt(cfg.target, 2)} — currently ${fmt(det, 2)}`, '');
      }
    } else if (mode === 'matrix') {
      const t = cfg.target || [0, -1, 1, 0];
      const tol = cfg.tol ?? 0.12;
      const err = Math.max(Math.abs(a - t[0]), Math.abs(b - t[1]), Math.abs(c - t[2]), Math.abs(d - t[3]));
      if (err <= tol) {
        status.set('● Exact quarter-turn rotation', 'is-ok');
        solve();
      } else {
        status.set('Goal: first column (0, 1), second column (−1, 0)', '');
      }
    }
  }
  cvs.draw(update);
  return { destroy() { bag.run(); } };
}
