/**
 * NumberLineCanvas — drag the endpoints of a number line (markers 0…4)
 * so every marker lands on its amber target. Covers reposition, stretch,
 * reflection and shear.
 */
import { Stage, clamp, drawCartesianGrid } from './stage.js';
import { canvasColors } from '../theme.js';

const MONO = '"JetBrains Mono", "SFMono-Regular", Consolas, monospace';
const SANS = 'Manrope, system-ui, sans-serif';
const BLUE = '#3B63F6';
const GREEN = '#0E9E7B';
const SNAP = 0.25;
const STEPS = 4;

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
  const r = Math.round(v * 100) / 100;
  return String(Object.is(r, -0) ? 0 : r);
}

const lerpPt = (a, b, t) => ({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t });

export class NumberLineCanvas extends Stage {
  constructor(canvas, opts = {}) {
    super(canvas, { ...opts, scale: 76 });
    this.home = { xMin: -5.2, xMax: 7.2, yMin: -3.1, yMax: 3.1 };
    this.start = { x: 0, y: 0 };
    this.end = { x: 4, y: 0 };
    this.initial = { start: { ...this.start }, end: { ...this.end } };
    this.target = { a: { x: 2, y: 0 }, b: { x: 6, y: 0 } };
    this.dragHandle = null;
    this.hoverHandle = null;
    this.solved = false;
    this.locked = false;
    this._pad = 18;
    this._userMoved = false;
    this.onPanStart = () => { this.hoverHandle = null; };
    this.setCursor('grab');
    this.requestRender();
  }

  initView() {
    this.fitBounds({ xMin: -5.2, xMax: 7.2, yMin: -3.1, yMax: 3.1 }, 20);
  }

  onResize() {
    if (!this._userMoved) this.fitBounds(this.home, this._pad);
    this.requestRender();
  }

  zoomAt(factor, px, py) { this._userMoved = true; super.zoomAt(factor, px, py); }
  resetView() { this._userMoved = false; this.fitBounds(this.home, this._pad); }

  setRound(round) {
    this.initial = { start: { ...round.start }, end: { ...round.end } };
    this.start = { ...round.start };
    this.end = { ...round.end };
    this.target = { a: { ...round.target.a }, b: { ...round.target.b } };
    this.solved = false;
    this.locked = false;
    this.dragHandle = null;
    this.hoverHandle = null;
    this._userMoved = false;
    this.fitBounds(this.home, this._pad);
    this.requestRender();
  }

  resetActive() {
    if (this.locked) return;
    this.start = { ...this.initial.start };
    this.end = { ...this.initial.end };
    this.solved = false;
    this.requestRender();
    this.onChange?.();
  }

  getMarkers() {
    return Array.from({ length: STEPS + 1 }, (_, i) => lerpPt(this.start, this.end, i / STEPS));
  }

  getTargetMarkers() {
    return Array.from({ length: STEPS + 1 }, (_, i) => lerpPt(this.target.a, this.target.b, i / STEPS));
  }

  alignment() {
    const cur = this.getMarkers(), tar = this.getTargetMarkers();
    let count = 0;
    for (let i = 0; i <= STEPS; i++) {
      if (Math.hypot(cur[i].x - tar[i].x, cur[i].y - tar[i].y) <= 0.22) count++;
    }
    return count;
  }

  isSolved() {
    return this.alignment() === STEPS + 1;
  }

  _handleScreen(which) {
    const p = which === 'a' ? this.start : this.end;
    return this.toScreen(p.x, p.y);
  }

  _findHandle(pt) {
    let best = null, bestD = 24;
    for (const which of ['a', 'b']) {
      const s = this._handleScreen(which);
      const d = Math.hypot(s.x - pt.x, s.y - pt.y);
      if (d < bestD) { bestD = d; best = which; }
    }
    return best;
  }

  handleHover(pt, e, panning) {
    if (panning) { if (this.hoverHandle) { this.hoverHandle = null; this.requestRender(); } return; }
    const h = this._findHandle(pt);
    if (h !== this.hoverHandle) { this.hoverHandle = h; this.requestRender(); }
    this.setCursor(h ? 'grab' : 'grab');
  }

  handleLeave() {
    if (this.hoverHandle) { this.hoverHandle = null; this.requestRender(); }
  }

  handleDown(pt) {
    if (this.locked) return false;
    const h = this._findHandle(pt);
    if (!h) return false;
    this.dragHandle = h;
    this.hoverHandle = h;
    this.setCursor('grabbing');
    this._userMoved = true;
    this.requestRender();
    return true;
  }

  handleMove(pt) {
    if (!this.dragHandle || this.locked) return;
    const wp = this.toWorld(pt.x, pt.y);
    const snap = (v) => Math.round(v / SNAP) * SNAP;
    let x = snap(wp.x), y = snap(wp.y);
    const tgt = this.dragHandle === 'a' ? this.target.a : this.target.b;
    if (Math.hypot(x - tgt.x, y - tgt.y) <= 0.38) { x = tgt.x; y = tgt.y; }
    if (this.dragHandle === 'a') this.start = { x, y }; else this.end = { x, y };
    this.requestRender();
    this.onChange?.();
  }

  handleUp() {
    if (!this.dragHandle) return;
    this.dragHandle = null;
    this.setCursor('grab');
    this.requestRender();
    this.onCommit?.();
  }

  draw(ctx) {
    const colors = canvasColors();
    const w = this.width, h = this.height;
    ctx.fillStyle = colors.bg;
    ctx.fillRect(0, 0, w, h);
    drawCartesianGrid(ctx, this, colors, { grid: true, labels: true, targetPx: 82 });

    const activeColor = this.solved ? GREEN : BLUE;

    // ---- original line ghost ----
    const origA = this.toScreen(this.initial.start.x, this.initial.start.y);
    const origB = this.toScreen(this.initial.end.x, this.initial.end.y);
    ctx.save();
    ctx.strokeStyle = colors.ghost;
    ctx.globalAlpha = 0.55;
    ctx.lineWidth = 2;
    ctx.setLineDash([3, 6]);
    ctx.beginPath(); ctx.moveTo(origA.x, origA.y); ctx.lineTo(origB.x, origB.y); ctx.stroke();
    ctx.restore();

    // ---- target line ----
    const ta = this.toScreen(this.target.a.x, this.target.a.y);
    const tb = this.toScreen(this.target.b.x, this.target.b.y);
    ctx.save();
    ctx.strokeStyle = colors.target;
    ctx.lineWidth = 4;
    ctx.lineCap = 'round';
    ctx.setLineDash([10, 9]);
    ctx.beginPath(); ctx.moveTo(ta.x, ta.y); ctx.lineTo(tb.x, tb.y); ctx.stroke();
    ctx.setLineDash([]);
    ctx.restore();

    const tMarkers = this.getTargetMarkers();
    for (let i = 0; i <= STEPS; i++) {
      const p = this.toScreen(tMarkers[i].x, tMarkers[i].y);
      ctx.save();
      ctx.beginPath(); ctx.arc(p.x, p.y, 9.5, 0, Math.PI * 2);
      ctx.fillStyle = colors.targetSoft;
      ctx.fill();
      ctx.strokeStyle = colors.target;
      ctx.lineWidth = 2.6;
      ctx.stroke();
      // target marker number beneath
      ctx.font = `700 11px ${SANS}`;
      ctx.fillStyle = colors.target;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      const mid = { x: (ta.x + tb.x) / 2, y: (ta.y + tb.y) / 2 };
      const dx = tb.x - ta.x, dy = tb.y - ta.y;
      const len = Math.hypot(dx, dy) || 1;
      let nx = -dy / len, ny = dx / len;
      if (ny < 0) { nx = -nx; ny = -ny; } // labels below the target line
      ctx.fillText(String(i), p.x + nx * 22, p.y + ny * 22 + 0.5);
      ctx.restore();
    }

    // target tag (hidden once matched, so the celebration stays clean)
    if (!this.solved) this._tag(ctx, colors, (ta.x + tb.x) / 2, (ta.y + tb.y) / 2, ta, tb, 'target', colors.target, colors, false);

    // ---- active line ----
    const a = this.toScreen(this.start.x, this.start.y);
    const b = this.toScreen(this.end.x, this.end.y);
    ctx.save();
    ctx.strokeStyle = activeColor;
    ctx.lineWidth = 4.5;
    ctx.lineCap = 'round';
    ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke();
    ctx.restore();

    // active tick marks & markers
    const markers = this.getMarkers();
    const dx = b.x - a.x, dy = b.y - a.y;
    const len = Math.hypot(dx, dy) || 1;
    const px = -dy / len, py = dx / len; // unit normal
    for (let i = 0; i <= STEPS; i++) {
      const p = this.toScreen(markers[i].x, markers[i].y);
      const isHandle = i === 0 || i === STEPS;
      ctx.save();
      // perpendicular tick
      ctx.strokeStyle = activeColor;
      ctx.lineWidth = isHandle ? 3 : 2.2;
      ctx.lineCap = 'round';
      const tickLen = isHandle ? 14 : 8;
      ctx.beginPath(); ctx.moveTo(p.x - px * tickLen, p.y - py * tickLen); ctx.lineTo(p.x + px * tickLen, p.y + py * tickLen); ctx.stroke();
      // marker
      ctx.shadowColor = 'rgba(15,23,28,0.2)';
      ctx.shadowBlur = 6;
      ctx.shadowOffsetY = 2;
      ctx.beginPath(); ctx.arc(p.x, p.y, isHandle ? 11 : 7.5, 0, Math.PI * 2);
      ctx.fillStyle = activeColor;
      ctx.fill();
      ctx.shadowColor = 'transparent';
      ctx.shadowBlur = 0;
      ctx.shadowOffsetY = 0;
      ctx.strokeStyle = colors.handle;
      ctx.lineWidth = 2.4;
      ctx.stroke();
      // number inside marker
      ctx.fillStyle = '#FFFFFF';
      ctx.font = `800 ${isHandle ? 11.5 : 10}px ${SANS}`;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText(String(i), p.x, p.y + 0.5);
      ctx.restore();
    }

    // active tag (above the line)
    this._tag(ctx, colors, (a.x + b.x) / 2, (a.y + b.y) / 2, a, b, this.solved ? 'matched' : 'your line', activeColor, colors, true);

    // handles outside halo
    for (const which of ['a', 'b']) {
      const p = which === 'a' ? a : b;
      const active = this.dragHandle === which || this.hoverHandle === which;
      ctx.save();
      ctx.beginPath(); ctx.arc(p.x, p.y, active ? 19 : 17, 0, Math.PI * 2);
      ctx.fillStyle = active ? (this.solved ? 'rgba(14,158,123,0.20)' : 'rgba(59,99,246,0.20)') : (this.solved ? 'rgba(14,158,123,0.12)' : 'rgba(59,99,246,0.10)');
      ctx.fill();
      ctx.strokeStyle = activeColor;
      ctx.lineWidth = active ? 2.6 : 2;
      ctx.stroke();
      ctx.restore();
      // handle coordinate pill
      const val = which === 'a' ? this.start : this.end;
      this._pill(ctx, colors, p.x, p.y + 36, `T(${which === 'a' ? 0 : STEPS}) = (${fmt(val.x)}, ${fmt(val.y)})`, activeColor);
    }

    // success sparkle badge
    if (this.solved) {
      const mx = (a.x + b.x) / 2, my = (a.y + b.y) / 2;
      ctx.save();
      ctx.beginPath(); ctx.arc(mx, my, 22, 0, Math.PI * 2);
      ctx.fillStyle = GREEN; ctx.fill();
      ctx.strokeStyle = colors.bg; ctx.lineWidth = 3.5; ctx.stroke();
      ctx.strokeStyle = '#fff'; ctx.lineWidth = 3; ctx.lineCap = 'round'; ctx.lineJoin = 'round';
      ctx.beginPath(); ctx.moveTo(mx - 8, my); ctx.lineTo(mx - 2, my + 6); ctx.lineTo(mx + 9, my - 6); ctx.stroke();
      ctx.restore();
    }
    void w; void h;
  }

  _tag(ctx, colors, mx, my, a, b, text, color, theme, above) {
    const dx = b.x - a.x, dy = b.y - a.y;
    const len = Math.hypot(dx, dy) || 1;
    let nx = -dy / len, ny = dx / len;
    if ((above && ny > 0) || (!above && ny < 0)) { nx = -nx; ny = -ny; }
    ctx.save();
    ctx.font = `700 11.5px ${SANS}`;
    const tw = ctx.measureText(text).width;
    const bw = tw + 18, bh = 22;
    const cx = clamp(mx + nx * 28, 8 + bw / 2, this.width - 8 - bw / 2);
    const cy = clamp(my + ny * 28, 8 + bh / 2, this.height - 8 - bh / 2);
    roundRect(ctx, cx - bw / 2, cy - bh / 2, bw, bh, 7);
    ctx.fillStyle = theme.labelBg;
    ctx.globalAlpha = 0.95; ctx.fill(); ctx.globalAlpha = 1;
    ctx.strokeStyle = theme.labelBorder; ctx.lineWidth = 1; ctx.stroke();
    ctx.beginPath(); ctx.arc(cx - bw / 2 + 9, cy, 3, 0, Math.PI * 2); ctx.fillStyle = color; ctx.fill();
    ctx.fillStyle = color; ctx.textAlign = 'left'; ctx.textBaseline = 'middle';
    ctx.fillText(text, cx - bw / 2 + 16, cy + 0.5);
    ctx.restore();
  }

  _pill(ctx, colors, cx, cy, text, color) {
    ctx.save();
    ctx.font = `600 11px ${MONO}`;
    const tw = ctx.measureText(text).width;
    const bw = tw + 16, bh = 22;
    const x = clamp(cx - bw / 2, 6, this.width - bw - 6);
    const y = clamp(cy - bh / 2, 6, this.height - bh - 6);
    roundRect(ctx, x, y, bw, bh, 7);
    ctx.fillStyle = colors.labelBg; ctx.globalAlpha = 0.95; ctx.fill(); ctx.globalAlpha = 1;
    ctx.strokeStyle = colors.labelBorder; ctx.lineWidth = 1; ctx.stroke();
    ctx.fillStyle = color; ctx.textAlign = 'left'; ctx.textBaseline = 'middle';
    ctx.fillText(text, x + 8, y + bh / 2 + 0.5);
    ctx.restore();
  }
}
