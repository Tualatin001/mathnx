/**
 * MatrixCanvas — a linear-transformation stage: original grid, transformed
 * grid, unit square, live basis vectors and an optional target ghost.
 */
import { Stage, clamp, drawCartesianGrid } from './stage.js';
import { canvasColors } from '../theme.js';

const MONO = '"JetBrains Mono", "SFMono-Regular", Consolas, monospace';
const SANS = 'Manrope, system-ui, sans-serif';
const I_MAT = [[1, 0], [0, 1]];
const COL_I = '#FF6B4A';
const COL_J = '#0E9E7B';

function matMulVec(m, x, y) {
  return { x: m[0][0] * x + m[0][1] * y, y: m[1][0] * x + m[1][1] * y };
}

function blend(m, t) {
  return [
    [1 + (m[0][0] - 1) * t, m[0][1] * t],
    [m[1][0] * t, 1 + (m[1][1] - 1) * t],
  ];
}

function hexToRgba(hex, alpha) {
  let h = hex.slice(1);
  if (h.length === 3) h = h.split('').map((c) => c + c).join('');
  const n = parseInt(h, 16);
  return `rgba(${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}, ${alpha})`;
}

function roundRect(ctx, x, y, w, h, r) {
  const rr = Math.min(r, w / 2, h / 2);
  ctx.beginPath();
  ctx.moveTo(x + rr, y);
  ctx.arcTo(x + w, y, x + w, y + h, rr);
  ctx.arcTo(x + w, y + h, x, y + h, rr);
  ctx.arcTo(x, y + h, x, y, rr);
  ctx.arcTo(x, y, x + w, y, rr);
  ctx.closePath();
}

function clipLine(a, dx, dy, bounds) {
  let t0 = -Infinity, t1 = Infinity;
  const clip = (p, q) => {
    if (Math.abs(p) < 1e-14) return q >= 0;
    const r = -q / p;
    if (p > 0) { if (r > t0) t0 = r; }
    else { if (r < t1) t1 = r; }
    return t0 <= t1;
  };
  if (!clip(dx, a.x - bounds.xMin)) return null;
  if (!clip(-dx, bounds.xMax - a.x)) return null;
  if (!clip(dy, a.y - bounds.yMin)) return null;
  if (!clip(-dy, bounds.yMax - a.y)) return null;
  if (!Number.isFinite(t0) || !Number.isFinite(t1) || t0 > t1) return null;
  return [{ x: a.x + dx * t0, y: a.y + dy * t0 }, { x: a.x + dx * t1, y: a.y + dy * t1 }];
}

function drawArrow(ctx, stage, vx, vy, color, opts = {}) {
  const o = stage.toScreen(0, 0);
  const tip = stage.toScreen(vx, vy);
  const dx = tip.x - o.x, dy = tip.y - o.y;
  const len = Math.hypot(dx, dy);
  if (len < 1.5) return;
  const ux = dx / len, uy = dy / len;
  const head = Math.min(opts.head || 13, Math.max(7, len * 0.28));
  const bx = tip.x - ux * head, by = tip.y - uy * head;
  ctx.save();
  ctx.strokeStyle = color;
  ctx.fillStyle = color;
  ctx.lineWidth = opts.width || 3;
  ctx.lineCap = 'round';
  if (opts.dashed) ctx.setLineDash(opts.dashed);
  ctx.beginPath();
  ctx.moveTo(o.x, o.y);
  ctx.lineTo(bx, by);
  ctx.stroke();
  ctx.setLineDash([]);
  const wing = head * 0.46;
  ctx.beginPath();
  ctx.moveTo(tip.x, tip.y);
  ctx.lineTo(bx - uy * wing, by + ux * wing);
  ctx.lineTo(bx + uy * wing, by - ux * wing);
  ctx.closePath();
  ctx.fill();
  ctx.restore();
}

function drawBasisTag(ctx, stage, vx, vy, text, color, theme, opts = {}) {
  const tip = stage.toScreen(vx, vy);
  const o = stage.toScreen(0, 0);
  if (!Number.isFinite(tip.x) || !Number.isFinite(tip.y)) return;
  if (tip.x < 14 || tip.x > stage.width - 14 || tip.y < 14 || tip.y > stage.height - 14) return;
  const dx = tip.x - o.x, dy = tip.y - o.y;
  const len = Math.hypot(dx, dy) || 1;
  const ox = (dx / len) * 14, oy = (dy / len) * 14;
  ctx.save();
  ctx.font = `700 12px ${opts.mono ? MONO : SANS}`;
  const tw = ctx.measureText(text).width;
  const bw = tw + 16, bh = 22;
  let x = tip.x + ox + (dx >= 0 ? 4 : -bw - 4);
  let y = tip.y + oy + (dy >= 0 ? -2 : -bh + 2);
  x = clamp(x, 6, stage.width - bw - 6);
  y = clamp(y, 6, stage.height - bh - 6);
  roundRect(ctx, x, y, bw, bh, 7);
  ctx.fillStyle = theme.labelBg;
  ctx.globalAlpha = 0.96;
  ctx.fill();
  ctx.globalAlpha = 1;
  ctx.strokeStyle = theme.labelBorder;
  ctx.lineWidth = 1;
  ctx.stroke();
  ctx.fillStyle = color;
  ctx.textAlign = 'left';
  ctx.textBaseline = 'middle';
  ctx.fillText(text, x + 8, y + bh / 2 + 0.5);
  ctx.restore();
}

export class MatrixCanvas extends Stage {
  constructor(canvas, opts = {}) {
    super(canvas, { ...opts, scale: 95 });
    this.matrix = opts.matrix ? opts.matrix.map((r) => [...r]) : [[1, 0], [0, 1]];
    this.target = opts.target ? opts.target.map((r) => [...r]) : null;
    this.morphT = opts.morphT ?? 1;
    this.showTarget = Boolean(opts.target);
    this.showActiveLabels = opts.showActiveLabels !== false;
    this.showTargetLabels = opts.showTargetLabels !== false;
    this.solved = false;
    this._home = { xMin: -2.9, xMax: 3.7, yMin: -2.5, yMax: 3.3 };
    this._pad = 10;
    this._userMoved = false;
    this.onPanStart = () => { this._userMoved = true; };
    this.setCursor('grab');
    this.requestRender();
  }

  initView() {
    this.fitBounds({ xMin: -2.9, xMax: 3.7, yMin: -2.5, yMax: 3.3 }, 12);
  }

  onResize() {
    if (!this._userMoved) this.fitBounds(this._home, this._pad);
    this.requestRender();
  }

  zoomAt(factor, px, py) { this._userMoved = true; super.zoomAt(factor, px, py); }

  resetView() { this._userMoved = false; this.fitBounds(this._home, this._pad); }

  setMatrix(m) { this.matrix = m.map((r) => [...r]); this.requestRender(); }

  setTarget(m) {
    this.target = m ? m.map((r) => [...r]) : null;
    this.showTarget = Boolean(m);
    this.requestRender();
  }

  setMorph(t) { this.morphT = clamp(t, 0, 1); this.requestRender(); }

  setSolved(v) { this.solved = Boolean(v); this.requestRender(); }

  _activeMatrix() {
    if (this.morphT >= 0.9999) return this.matrix;
    return blend(this.matrix, this.morphT);
  }

  draw(ctx) {
    const colors = canvasColors();
    const w = this.width, h = this.height;
    ctx.fillStyle = colors.bg;
    ctx.fillRect(0, 0, w, h);
    drawCartesianGrid(ctx, this, colors, { grid: true, labels: true, targetPx: 92 });

    const M = this._activeMatrix();
    const [a, b] = [M[0][0], M[0][1]];
    const [c, d] = [M[1][0], M[1][1]];
    const bounds = this.bounds;

    // ---- transformed grid (image of integer vertical & horizontal lines) ----
    ctx.save();
    ctx.strokeStyle = 'rgba(74, 108, 250, 0.26)';
    ctx.lineWidth = 1.15;
    const K = 14;
    ctx.beginPath();
    // image of x = k: base point M*(k, 0), direction = image of the y-step = (b, d)
    // image of y = k: base point M*(0, k), direction = image of the x-step = (a, c)
    for (let k = -K; k <= K; k++) {
      const p = matMulVec(M, k, 0);
      const seg = clipLine(p, b, d, bounds);
      if (seg) { const s0 = this.toScreen(seg[0].x, seg[0].y), s1 = this.toScreen(seg[1].x, seg[1].y); ctx.moveTo(s0.x, s0.y); ctx.lineTo(s1.x, s1.y); }
      const q = matMulVec(M, 0, k);
      const seg2 = clipLine(q, a, c, bounds);
      if (seg2) { const s0 = this.toScreen(seg2[0].x, seg2[0].y), s1 = this.toScreen(seg2[1].x, seg2[1].y); ctx.moveTo(s0.x, s0.y); ctx.lineTo(s1.x, s1.y); }
    }
    ctx.stroke();
    ctx.restore();

    // image axes (transformed x & y axes) slightly stronger
    ctx.save();
    ctx.strokeStyle = 'rgba(74, 108, 250, 0.38)';
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    const ax1 = clipLine({ x: 0, y: 0 }, a, c, bounds);
    if (ax1) { const s0 = this.toScreen(ax1[0].x, ax1[0].y), s1 = this.toScreen(ax1[1].x, ax1[1].y); ctx.moveTo(s0.x, s0.y); ctx.lineTo(s1.x, s1.y); }
    const ax2 = clipLine({ x: 0, y: 0 }, b, d, bounds);
    if (ax2) { const s0 = this.toScreen(ax2[0].x, ax2[0].y), s1 = this.toScreen(ax2[1].x, ax2[1].y); ctx.moveTo(s0.x, s0.y); ctx.lineTo(s1.x, s1.y); }
    ctx.stroke();
    ctx.restore();

    // ---- target ghost ----
    if (this.target && this.showTarget && !this.solved) {
      const T = this.target;
      const p0 = matMulVec(T, 0, 0), p1 = matMulVec(T, 1, 0), p2 = matMulVec(T, 1, 1), p3 = matMulVec(T, 0, 1);
      ctx.save();
      ctx.beginPath();
      [p0, p1, p2, p3].forEach((p, i) => { const s = this.toScreen(p.x, p.y); if (i === 0) ctx.moveTo(s.x, s.y); else ctx.lineTo(s.x, s.y); });
      ctx.closePath();
      ctx.fillStyle = colors.targetSoft;
      ctx.fill();
      ctx.strokeStyle = colors.target;
      ctx.lineWidth = 2.8;
      ctx.setLineDash([8, 6]);
      ctx.stroke();
      ctx.setLineDash([]);
      ctx.restore();
      drawArrow(ctx, this, T[0][0], T[1][0], colors.target, { width: 2.4, head: 12, dashed: [5, 5] });
      drawArrow(ctx, this, T[0][1], T[1][1], colors.target, { width: 2.4, head: 12, dashed: [2, 5] });
    }

    // ---- active unit square ----
    const q0 = matMulVec(M, 0, 0), q1 = matMulVec(M, 1, 0), q2 = matMulVec(M, 1, 1), q3 = matMulVec(M, 0, 1);
    ctx.save();
    ctx.beginPath();
    [q0, q1, q2, q3].forEach((p, i) => { const s = this.toScreen(p.x, p.y); if (i === 0) ctx.moveTo(s.x, s.y); else ctx.lineTo(s.x, s.y); });
    ctx.closePath();
    const activeStroke = this.solved ? '#0E9E7B' : '#3B63F6';
    ctx.fillStyle = this.solved ? 'rgba(14, 158, 123, 0.17)' : 'rgba(59, 99, 246, 0.16)';
    ctx.fill();
    ctx.strokeStyle = activeStroke;
    ctx.lineWidth = 2.8;
    ctx.lineJoin = 'round';
    ctx.stroke();
    ctx.restore();

    // original unit square ghost + tiny ticks
    ctx.save();
    ctx.strokeStyle = colors.ghost;
    ctx.lineWidth = 1.5;
    ctx.setLineDash([4, 5]);
    ctx.beginPath();
    [[0, 0], [1, 0], [1, 1], [0, 1]].forEach(([x, y], i) => {
      const s = this.toScreen(x, y);
      if (i === 0) ctx.moveTo(s.x, s.y); else ctx.lineTo(s.x, s.y);
    });
    ctx.closePath();
    ctx.stroke();
    ctx.restore();

    // ---- active basis arrows ----
    drawArrow(ctx, this, a, c, COL_I, { width: 3.2, head: 13 });
    drawArrow(ctx, this, b, d, COL_J, { width: 3.2, head: 13 });
    // origin dot
    const o = this.toScreen(0, 0);
    ctx.save();
    ctx.beginPath(); ctx.arc(o.x, o.y, 4, 0, Math.PI * 2);
    ctx.fillStyle = colors.axis; ctx.fill();
    ctx.restore();

    // ---- labels ----
    if (this.target && this.showTarget && this.showTargetLabels && !this.solved) {
      if (this.showActiveLabels) {
        drawBasisTag(ctx, this, this.target[0][0], this.target[1][0], 'target î′', colors.target, colors);
        drawBasisTag(ctx, this, this.target[0][1], this.target[1][1], 'target ĵ′', colors.target, colors);
      } else {
        drawBasisTag(ctx, this, this.target[0][0], this.target[1][0], 'î′', colors.target, colors, { mono: true });
        // place second tag slightly differently so overlapping labels don't collide completely
        drawBasisTag(ctx, this, this.target[0][1], this.target[1][1], 'ĵ′', colors.target, colors, { mono: true });
      }
    }
    if (this.showActiveLabels) {
      const su = this._homeUnits();
      drawBasisTag(ctx, this, a, c, `î′ (${fmt(a)}${su}, ${fmt(c)})`, COL_I, colors, { mono: true });
      drawBasisTag(ctx, this, b, d, `ĵ′ (${fmt(b)}, ${fmt(d)})`, COL_J, colors, { mono: true });
    }
    if (this.target && this.showTarget && this.showActiveLabels) {
      // active labels already displayed with coordinates
    }
    void w; void h;
  }

  _homeUnits() { return ''; }
}

function fmt(v) {
  if (!Number.isFinite(v)) return '?';
  const r = Math.round(v * 100) / 100;
  return String(Object.is(r, -0) ? 0 : r);
}
