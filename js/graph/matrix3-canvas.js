/**
 * Matrix3Canvas — orbitable 3D linear-map stage: original unit cube ghost,
 * transformed cube, transformed 3D basis vectors and a subtle ground grid.
 */
import { Stage, clamp } from './stage.js';
import { canvasColors } from '../theme.js';

const COL_X = '#FF6B4A';
const COL_Y = '#0E9E7B';
const COL_Z = '#3B63F6';
const MONO = '"JetBrains Mono", "SFMono-Regular", Consolas, monospace';
const SANS = 'Manrope, system-ui, sans-serif';
const I3 = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];

function blend3(m, t) {
  return m.map((row, r) => row.map((v, c) => (r === c ? 1 : 0) + (v - (r === c ? 1 : 0)) * t));
}
function mul3v(m, v) {
  return [
    m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
    m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
    m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
  ];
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
function fmt(v) {
  if (!Number.isFinite(v)) return '?';
  const r = Math.round(v * 100) / 100;
  return String(Object.is(r, -0) ? 0 : r);
}
const CUBE_VERTS = [
  [0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0],
  [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1],
];
const CUBE_FACES = [
  [0, 1, 2, 3], [4, 5, 6, 7],
  [0, 1, 5, 4], [2, 3, 7, 6],
  [1, 2, 6, 5], [0, 3, 7, 4],
];
const CUBE_EDGES = [
  [0, 1], [1, 2], [2, 3], [3, 0],
  [4, 5], [5, 6], [6, 7], [7, 4],
  [0, 4], [1, 5], [2, 6], [3, 7],
];

export class Matrix3Canvas extends Stage {
  constructor(canvas, opts = {}) {
    super(canvas, { ...opts, scale: 70, pan: false, zoom: false });
    this.matrix = (opts.matrix || I3).map((r) => [...r]);
    this.morphT = opts.morphT ?? 1;
    this.yaw = opts.yaw ?? -0.68;
    this.pitch = opts.pitch ?? 0.48;
    this.zoom = 1;
    this._home = { yaw: this.yaw, pitch: this.pitch, zoom: 1 };
    this._orbit = null;
    this.setCursor('grab');
    this._wheel3 = (e) => {
      e.preventDefault();
      const d = clamp(e.deltaMode === 1 ? e.deltaY * 18 : e.deltaY, -240, 240);
      this.zoom = clamp(this.zoom * Math.exp(-d * 0.0016), 0.5, 2.5);
      this.requestRender();
    };
    canvas.addEventListener('wheel', this._wheel3, { passive: false });
    this.requestRender();
  }

  initView() {}
  onResize() { this.requestRender(); }
  setMatrix(m) { this.matrix = m.map((r) => [...r]); this.requestRender(); }
  setMorph(t) { this.morphT = clamp(t, 0, 1); this.requestRender(); }
  zoomBy(f) { this.zoom = clamp(this.zoom * f, 0.5, 2.5); this.requestRender(); }
  resetView() {
    this.yaw = this._home.yaw;
    this.pitch = this._home.pitch;
    this.zoom = 1;
    this.requestRender();
  }
  handleDown(pt) {
    this._orbit = { x: pt.x, y: pt.y, yaw: this.yaw, pitch: this.pitch };
    this.setCursor('grabbing');
    return true;
  }
  handleMove(pt) {
    if (!this._orbit) return;
    const dx = pt.x - this._orbit.x;
    const dy = pt.y - this._orbit.y;
    this.yaw = this._orbit.yaw - dx * 0.008;
    this.pitch = clamp(this._orbit.pitch + dy * 0.006, -0.12, 1.25);
    this.requestRender();
  }
  handleUp() { this._orbit = null; this.setCursor('grab'); }

  destroy() {
    this.canvas.removeEventListener('wheel', this._wheel3);
    super.destroy();
  }

  _project(p) {
    const cy = Math.cos(this.yaw), sy = Math.sin(this.yaw);
    const cp = Math.cos(this.pitch), sp = Math.sin(this.pitch);
    const x1 = p[0] * cy - p[1] * sy;
    const y1 = p[0] * sy + p[1] * cy;
    const scale = Math.min(this.width, this.height) * 0.155 * this.zoom;
    const cx = this.width / 2;
    const cy0 = this.height / 2 + 6;
    return {
      x: cx + x1 * scale,
      y: cy0 - (p[2] * cp + y1 * sp) * scale,
      depth: y1 * cp - p[2] * sp,
    };
  }

  _line(ctx, a, b, color, width = 1.4, dash = null) {
    const pa = this._project(a), pb = this._project(b);
    ctx.save();
    ctx.strokeStyle = color;
    ctx.lineWidth = width;
    ctx.lineCap = 'round';
    if (dash) ctx.setLineDash(dash);
    ctx.beginPath();
    ctx.moveTo(pa.x, pa.y);
    ctx.lineTo(pb.x, pb.y);
    ctx.stroke();
    ctx.restore();
  }

  _arrow(ctx, from, to, color, width = 3.2, label = '') {
    const a = this._project(from), b = this._project(to);
    const dx = b.x - a.x, dy = b.y - a.y;
    const len = Math.hypot(dx, dy);
    if (len < 1.5) return;
    const ux = dx / len, uy = dy / len;
    const head = Math.min(14, Math.max(8, len * 0.26));
    const bx = b.x - ux * head, by = b.y - uy * head;
    const wing = head * 0.46;
    ctx.save();
    ctx.strokeStyle = color;
    ctx.fillStyle = color;
    ctx.lineWidth = width;
    ctx.lineCap = 'round';
    ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(bx, by); ctx.stroke();
    ctx.beginPath();
    ctx.moveTo(b.x, b.y);
    ctx.lineTo(bx - uy * wing, by + ux * wing);
    ctx.lineTo(bx + uy * wing, by - ux * wing);
    ctx.closePath(); ctx.fill();
    if (label) {
      ctx.font = `700 11px ${MONO}`;
      ctx.textAlign = 'left';
      ctx.textBaseline = 'middle';
      ctx.fillStyle = color;
      ctx.fillText(label, b.x + ux * 10 + 4, b.y + uy * 10);
    }
    ctx.restore();
  }

  draw(ctx) {
    const colors = canvasColors();
    const w = this.width, h = this.height;
    if (w < 2 || h < 2) return;
    ctx.fillStyle = colors.bg;
    ctx.fillRect(0, 0, w, h);

    const M = this.morphT >= 0.9999 ? this.matrix : blend3(this.matrix, this.morphT);

    // Ground grid on z = 0 for spatial context.
    ctx.save();
    ctx.strokeStyle = colors.gridMinor;
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let k = -2; k <= 3; k++) {
      const p1 = this._project([k, -2, 0]), p2 = this._project([k, 3, 0]);
      ctx.moveTo(p1.x, p1.y); ctx.lineTo(p2.x, p2.y);
      const q1 = this._project([-2, k, 0]), q2 = this._project([3, k, 0]);
      ctx.moveTo(q1.x, q1.y); ctx.lineTo(q2.x, q2.y);
    }
    ctx.stroke();
    ctx.restore();

    // Original axes + unit cube ghost.
    this._line(ctx, [0, 0, 0], [2.2, 0, 0], 'rgba(255,107,74,0.42)', 1.3, [4, 5]);
    this._line(ctx, [0, 0, 0], [0, 2.2, 0], 'rgba(14,158,123,0.42)', 1.3, [4, 5]);
    this._line(ctx, [0, 0, 0], [0, 0, 2.2], 'rgba(59,99,246,0.42)', 1.3, [4, 5]);
    for (const [a, b] of CUBE_EDGES) {
      this._line(ctx, CUBE_VERTS[a], CUBE_VERTS[b], colors.ghost || 'rgba(120,130,128,0.4)', 1.3, [4, 5]);
    }

    // Transformed cube: depth-sorted faces.
    const tv = CUBE_VERTS.map((v) => mul3v(M, v));
    const faces = CUBE_FACES.map((idx) => {
      const pts = idx.map((i) => this._project(tv[i]));
      const depth = pts.reduce((s, p) => s + p.depth, 0) / pts.length;
      return { pts, depth };
    }).sort((a, b) => b.depth - a.depth);
    const det = M[0][0] * (M[1][1] * M[2][2] - M[1][2] * M[2][1])
      - M[0][1] * (M[1][0] * M[2][2] - M[1][2] * M[2][0])
      + M[0][2] * (M[1][0] * M[2][1] - M[1][1] * M[2][0]);
    const faceFill = det < -1e-9 ? 'rgba(255,107,74,0.12)' : 'rgba(59,99,246,0.14)';
    ctx.save();
    for (const f of faces) {
      ctx.beginPath();
      f.pts.forEach((p, i) => { if (i === 0) ctx.moveTo(p.x, p.y); else ctx.lineTo(p.x, p.y); });
      ctx.closePath();
      ctx.fillStyle = faceFill;
      ctx.fill();
      ctx.strokeStyle = 'rgba(59,99,246,0.30)';
      ctx.lineWidth = 1;
      ctx.stroke();
    }
    for (const [a, b] of CUBE_EDGES) {
      const pa = this._project(tv[a]), pb = this._project(tv[b]);
      ctx.beginPath();
      ctx.strokeStyle = det < -1e-9 ? '#FF6B4A' : '#3B63F6';
      ctx.lineWidth = 2.1;
      ctx.lineCap = 'round';
      ctx.moveTo(pa.x, pa.y); ctx.lineTo(pb.x, pb.y);
      ctx.stroke();
    }
    ctx.restore();

    // Transformed 3D basis arrows.
    const o = [0, 0, 0];
    const ex = mul3v(M, [1, 0, 0]), ey = mul3v(M, [0, 1, 0]), ez = mul3v(M, [0, 0, 1]);
    this._arrow(ctx, o, ex, COL_X, 3.2, `î′ (${fmt(ex[0])}, ${fmt(ex[1])}, ${fmt(ex[2])})`);
    this._arrow(ctx, o, ey, COL_Y, 3.2, `ĵ′ (${fmt(ey[0])}, ${fmt(ey[1])}, ${fmt(ey[2])})`);
    this._arrow(ctx, o, ez, COL_Z, 3.2, `k̂′ (${fmt(ez[0])}, ${fmt(ez[1])}, ${fmt(ez[2])})`);

    // Origin dot.
    const po = this._project(o);
    ctx.save();
    ctx.beginPath(); ctx.arc(po.x, po.y, 4.2, 0, Math.PI * 2);
    ctx.fillStyle = colors.axis; ctx.fill();
    ctx.strokeStyle = colors.handle || '#fff'; ctx.lineWidth = 1.6; ctx.stroke();
    ctx.restore();

    // Corner hint.
    ctx.save();
    ctx.font = `600 11px ${SANS}`;
    ctx.fillStyle = colors.axisText || '#7C8A84';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'top';
    ctx.fillText('3D linear map · drag to orbit · scroll to zoom', 16, 16);
    ctx.restore();
  }
}
