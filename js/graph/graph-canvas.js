/**
 * GraphCanvas — draws an entire MathWorld: functions, implicit curves, polar
 * and parametric curves, shaded regions, polygons, circles, vectors and
 * draggable points. Built on the shared Stage camera + grid helpers.
 */
import { Stage, clamp, drawCartesianGrid } from './stage.js';
import { canvasColors } from '../theme.js';

const CYRILLIC_FONT_MONO = '"JetBrains Mono", "SFMono-Regular", Consolas, monospace';
const SANS = 'Manrope, system-ui, sans-serif';

function hexToRgba(hex, alpha) {
  if (!hex || hex[0] !== '#') return hex;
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

function clipInfiniteLine(a, b, bounds, mode = 'line') {
  const dx = b.x - a.x, dy = b.y - a.y;
  if (Math.abs(dx) < 1e-12 && Math.abs(dy) < 1e-12) return null;
  let t0 = -Infinity, t1 = Infinity;
  const clip = (p, q) => {
    // p * t + q >= 0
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
  if (mode === 'ray') t0 = Math.max(t0, 0);
  if (mode === 'segment') { t0 = Math.max(t0, 0); t1 = Math.min(t1, 1); }
  if (t0 > t1) return null;
  return [{ x: a.x + dx * t0, y: a.y + dy * t0 }, { x: a.x + dx * t1, y: a.y + dy * t1 }];
}

export class GraphCanvas extends Stage {
  constructor(canvas, opts = {}) {
    super(canvas, { ...opts, scale: opts.scale || 58 });
    this.world = null;
    this.showGrid = true;
    this.showLabels = opts.labels !== false && !opts.compact;
    this.compact = Boolean(opts.compact);
    this.playing = false;
    this._playRaf = null;
    this._lastTs = 0;
    this._unsub = null;
    this._hover = null;
    this._dragPoint = null;
    this._userInteracted = false;
    this._homeBounds = opts.initialBounds ? { ...opts.initialBounds } : null;
    this._pad = opts.fitPadding ?? (this.compact ? 8 : 26);
    this._regionCanvas = null;
    if (this.opts.interactive !== false) this.setCursor('grab');
    this.requestRender();
  }

  initView() {
    if (this.opts.initialBounds) this.fitBounds(this.opts.initialBounds, this.opts.fitPadding ?? (this.opts.compact ? 10 : 26));
  }

  onResize() {
    if (this._homeBounds && !this._userInteracted) {
      this.fitBounds(this._homeBounds, this._pad);
    }
    this.requestRender();
  }

  onPanStart() { this._userInteracted = true; this.setHover(null); }
  zoomAt(factor, px, py) { this._userInteracted = true; super.zoomAt(factor, px, py); }

  setHomeView(bounds, pad = this._pad, refit = true) {
    this._homeBounds = { ...bounds };
    this._pad = pad;
    this._userInteracted = false;
    if (refit) this.fitBounds(bounds, pad);
  }

  resetView() {
    if (this._homeBounds) {
      this._userInteracted = false;
      this.fitBounds(this._homeBounds, this._pad);
    } else {
      this.view.cx = 0; this.view.cy = 0; this.view.scale = 58;
      this.requestRender();
    }
  }

  setWorld(world) {
    if (this._unsub) this._unsub();
    this.world = world;
    this._hover = null;
    this._unsub = world ? world.subscribe((evt) => {
      if (evt.type !== 'tick') this.requestRender();
      if (this.playing && world && !world.hasAnimated()) this.pause();
    }) : null;
    if (this.playing && (!world || !world.hasAnimated())) this.pause();
    this.requestRender();
  }

  setShowGrid(v) { this.showGrid = Boolean(v); this.requestRender(); }
  setShowLabels(v) { this.showLabels = Boolean(v); this.requestRender(); }

  play() {
    if (this.playing || !this.world || !this.world.hasAnimated()) return;
    this.playing = true;
    this._lastTs = 0;
    this.onPlayState?.(true);
    const step = (ts) => {
      if (!this.playing || this.destroyed) return;
      if (!this.world || !this.world.hasAnimated()) { this.pause(); return; }
      const dt = this._lastTs ? (ts - this._lastTs) / 1000 : 0.016;
      this._lastTs = ts;
      this.world.tick(dt);
      this.requestRender();
      this._playRaf = requestAnimationFrame(step);
    };
    this._playRaf = requestAnimationFrame(step);
  }

  pause() {
    if (!this.playing) return;
    this.playing = false;
    if (this._playRaf) cancelAnimationFrame(this._playRaf);
    this._playRaf = null;
    this.onPlayState?.(false);
  }

  togglePlay() { if (this.playing) this.pause(); else this.play(); }

  destroy() {
    this.pause();
    if (this._unsub) this._unsub();
    super.destroy();
  }

  // -------------------------------------------------------------------------
  // Pointer interaction
  // -------------------------------------------------------------------------
  setHover(h) {
    const prev = this._hover;
    const same = prev && h && prev.type === h.type && prev.itemId === h.itemId && prev.x === h.x && prev.y === h.y;
    this._hover = h;
    if (same) return;
    if (h && h.type === 'point') this.setCursor(this._canDrag() ? 'grab' : 'default');
    else this.setCursor(this.opts.interactive === false ? 'default' : 'grab');
    this.requestRender();
  }

  _findPointAt(pt) {
    if (!this.world) return null;
    let best = null, bestD = 13;
    for (let i = this.world.renderables.length - 1; i >= 0; i--) {
      const r = this.world.renderables[i];
      if (r.kind !== 'geometry' || r.hidden || r.object?.type !== 'point') continue;
      const p = this.toScreen(r.object.x, r.object.y);
      const d = Math.hypot(p.x - pt.x, p.y - pt.y);
      if (d < bestD) { bestD = d; best = r; }
    }
    return best;
  }

  _canDrag() {
    return Boolean(this._dragPoint || (this._hover && this._hover.draggable));
  }

  _findExplicitAt(pt) {
    if (!this.world || !this.world.renderables) return null;
    const w = this.world;
    let best = null, bestD = 11;
    const wp = this.toWorld(pt.x, pt.y);
    for (const r of w.renderables) {
      if (r.hidden || r.kind !== 'explicit') continue;
      const y = r.fn([wp.x]);
      if (!Number.isFinite(y)) continue;
      const sy = this.toScreen(wp.x, y).y;
      if (sy < -20 || sy > this.height + 20) continue;
      const d = Math.abs(sy - pt.y);
      if (d < bestD) { bestD = d; best = { itemId: r.itemId, x: wp.x, y, color: r.color }; }
    }
    return best;
  }

  handleHover(pt, e, panning) {
    const wp = this.toWorld(pt.x, pt.y);
    this.onCursor?.(wp, panning);
    if (panning) { this.setHover(null); return; }
    const point = this._findPointAt(pt);
    if (point) {
      const info = this.world.getInfo(point.itemId);
      this.setHover({ type: 'point', itemId: point.itemId, renderable: point, draggable: Boolean(info?.draggable) });
      this.setCursor(info?.draggable ? 'grab' : 'default');
      return;
    }
    const curve = this._findExplicitAt(pt);
    if (curve) {
      this.setHover({ type: 'curve', ...curve });
      this.setCursor('grab');
      return;
    }
    this.setHover(null);
  }

  handleLeave() {
    this.setHover(null);
    this.onCursor?.(null);
  }

  handleDown(pt) {
    if (this.opts.interactive === false) return false;
    const point = this._findPointAt(pt);
    if (point) {
      const info = this.world.getInfo(point.itemId);
      if (info?.draggable) {
        this._dragPoint = point;
        this.setCursor('grabbing');
        this._userInteracted = true;
        this.setHover({ type: 'point', itemId: point.itemId, renderable: point, draggable: true });
        this.requestRender();
        return true;
      }
    }
    return false;
  }

  handleMove(pt) {
    if (!this._dragPoint || !this.world) return;
    const wp = this.toWorld(pt.x, pt.y);
    this.world.updatePointLiteral(this._dragPoint.itemId, wp.x, wp.y);
    this._dragPoint = this.world.getRenderable(this._dragPoint.itemId) || this._dragPoint;
    this._hover = { type: 'point', itemId: this._dragPoint.itemId, renderable: this._dragPoint, draggable: true };
    const obj = this._dragPoint.object;
    this.onCursor?.({ x: obj.x, y: obj.y }, false);
    this.requestRender();
  }

  handleUp() {
    if (this._dragPoint) {
      this._dragPoint = null;
      this.setCursor('grab');
      this.setHover(null);
      this.onPointDragEnd?.();
      this.requestRender();
    }
  }

  // -------------------------------------------------------------------------
  // Drawing
  // -------------------------------------------------------------------------
  draw(ctx) {
    const colors = canvasColors();
    const w = this.width, h = this.height;
    ctx.fillStyle = colors.bg;
    ctx.fillRect(0, 0, w, h);
    if (!this.world) return;

    drawCartesianGrid(ctx, this, colors, {
      grid: this.showGrid,
      labels: this.opts.axisLabels !== false && !this.compact,
      targetPx: this.compact ? 52 : 86,
    });

    this._placedLabels = [];
    const rs = this.world.renderables || [];
    const vis = rs.filter((r) => !r.hidden);
    const regions = vis.filter((r) => r.kind === 'region');
    const implicits = vis.filter((r) => r.kind === 'implicit');
    const curves = vis.filter((r) => ['explicit', 'explicitY', 'param', 'polar'].includes(r.kind));
    const geoFills = vis.filter((r) => r.kind === 'geometry' && ['polygon', 'circle'].includes(r.object?.type));
    const geoStrokes = vis.filter((r) => r.kind === 'geometry' && !['polygon', 'circle', 'point'].includes(r.object?.type));
    const points = vis.filter((r) => r.kind === 'geometry' && r.object?.type === 'point');

    // 1. shaded regions
    for (const r of regions) this._drawRegion(ctx, r, colors);
    // 2. implicit curves
    const heavy = regions.length + implicits.length;
    for (const r of implicits) this._drawImplicit(ctx, r, colors, heavy > 2 ? 6.5 : heavy > 1 ? 5.5 : 4.5);
    // 3. filled shapes (polygons & circles)
    for (const r of geoFills) this._drawFilledShape(ctx, r, colors);
    // 4. explicit / param / polar curves
    for (const r of curves) this._drawCurve(ctx, r, colors);
    // 5. lines, rays, segments, vectors
    for (const r of geoStrokes) this._drawLinearShape(ctx, r, colors);
    // 6. points
    for (const r of points) this._drawPoint(ctx, r, colors);
    // 7. hover overlay
    this._drawHover(ctx, colors);
  }

  _drawRegion(ctx, r, colors) {
    const w = this.width, h = this.height;
    const cell = this.compact ? 9 : 5;
    const cols = Math.ceil(w / cell), rows = Math.ceil(h / cell);
    if (!this._regionCanvas) this._regionCanvas = document.createElement('canvas');
    const oc = this._regionCanvas;
    if (oc.width !== cols || oc.height !== rows) { oc.width = cols; oc.height = rows; }
    const octx = oc.getContext('2d');
    const img = octx.createImageData(cols, rows);
    const data = img.data;
    const b = this.bounds;
    const [cr, cg, cb] = hexToRgb(r.color);
    const alpha = 44;
    const scale = this.view.scale;
    for (let j = 0; j < rows; j++) {
      const wy = this.view.cy - (this.height / 2 - (j + 0.5) * cell) / scale;
      void b;
      for (let i = 0; i < cols; i++) {
        const wx = this.view.cx + ((i + 0.5) * cell - this.width / 2) / scale;
        const v = r.fn([wx, wy]);
        if (!Number.isFinite(v)) continue;
        const inside = r.op === '<' || r.op === '<=' ? v <= 0 : v >= 0;
        if (inside) {
          const idx = (j * cols + i) * 4;
          data[idx] = cr; data[idx + 1] = cg; data[idx + 2] = cb; data[idx + 3] = alpha;
        }
      }
    }
    octx.putImageData(img, 0, 0);
    ctx.save();
    ctx.imageSmoothingEnabled = true;
    ctx.drawImage(oc, 0, 0, cols, rows, 0, 0, cols * cell, rows * cell);
    ctx.restore();
    // boundary
    this._marchingSquares(ctx, r.fn, r.color, colors, this.compact ? 7 : 5, 2.2, r.dash || (r.op === '<' || r.op === '>' ? [5, 5] : null));
  }

  _marchingSquares(ctx, fn, color, colors, cell, lineWidth, dash) {
    const w = this.width, h = this.height;
    const cols = Math.floor(w / cell) + 2;
    const rows = Math.floor(h / cell) + 2;
    const vals = new Float64Array(cols * rows);
    const valid = new Uint8Array(cols * rows);
    const scale = this.view.scale;
    for (let j = 0; j < rows; j++) {
      const wy = this.view.cy - ((j * cell) - this.height / 2) / scale;
      const row = j * cols;
      for (let i = 0; i < cols; i++) {
        const wx = this.view.cx + ((i * cell) - this.width / 2) / scale;
        const v = fn([wx, wy]);
        if (Number.isFinite(v)) { vals[row + i] = v; valid[row + i] = 1; }
      }
    }
    ctx.save();
    ctx.beginPath();
    const pts = [];
    const edgePoint = (ax, ay, av, bx, by, bv) => {
      let t = av / (av - bv);
      if (!Number.isFinite(t)) t = 0.5;
      t = clamp(t, 0, 1);
      return [ax + (bx - ax) * t, ay + (by - ay) * t];
    };
    for (let j = 0; j < rows - 1; j++) {
      for (let i = 0; i < cols - 1; i++) {
        const k = j * cols + i;
        if (!(valid[k] && valid[k + 1] && valid[k + cols] && valid[k + cols + 1])) continue;
        const va = vals[k], vb = vals[k + 1], vc = vals[k + cols + 1], vd = vals[k + cols];
        const pa = va >= 0, pb = vb >= 0, pc = vc >= 0, pd = vd >= 0;
        if (pa === pb && pa === pc && pa === pd) continue;
        const x0 = i * cell, y0 = j * cell, x1 = x0 + cell, y1 = y0 + cell;
        pts.length = 0;
        if (pa !== pb) pts.push(edgePoint(x0, y0, va, x1, y0, vb));
        if (pb !== pc) pts.push(edgePoint(x1, y0, vb, x1, y1, vc));
        if (pd !== pc) pts.push(edgePoint(x0, y1, vd, x1, y1, vc));
        if (pa !== pd) pts.push(edgePoint(x0, y0, va, x0, y1, vd));
        if (pts.length === 2) {
          ctx.moveTo(pts[0][0], pts[0][1]);
          ctx.lineTo(pts[1][0], pts[1][1]);
        } else if (pts.length === 4) {
          ctx.moveTo(pts[0][0], pts[0][1]); ctx.lineTo(pts[1][0], pts[1][1]);
          ctx.moveTo(pts[2][0], pts[2][1]); ctx.lineTo(pts[3][0], pts[3][1]);
        }
      }
    }
    ctx.strokeStyle = color;
    ctx.lineWidth = lineWidth;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    if (dash) ctx.setLineDash(dash);
    ctx.stroke();
    ctx.restore();
    void colors;
  }

  _drawImplicit(ctx, r, colors, cell) {
    this._marchingSquares(ctx, r.fn, r.color, colors, cell, r.lineWidth || 2.6, r.dash);
  }

  _drawCurve(ctx, r, colors) {
    ctx.save();
    ctx.strokeStyle = r.color;
    ctx.lineWidth = r.lineWidth || 2.6;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    if (r.dash) ctx.setLineDash(r.dash);
    ctx.beginPath();

    if (r.kind === 'explicit') {
      this._pathExplicit(ctx, r);
      ctx.stroke();
      ctx.restore();
      if (this.showLabels) this._labelParametric(ctx, r, colors, 0.18);
    } else if (r.kind === 'explicitY') {
      this._pathExplicitY(ctx, r);
      ctx.stroke();
      ctx.restore();
    } else if (r.kind === 'param') {
      const anchor = this._pathParam(ctx, r);
      ctx.stroke();
      ctx.restore();
      if (this.showLabels && r.name && anchor) this._drawCurveLabel(ctx, r.name, anchor.x, anchor.y, r.color, colors);
    } else if (r.kind === 'polar') {
      this._pathPolar(ctx, r);
      ctx.stroke();
      ctx.restore();
    }
  }

  _pathExplicit(ctx, r) {
    const w = this.width, h = this.height;
    const b = this.bounds;
    const yRange = b.yMax - b.yMin;
    const scale = this.view.scale;
    let started = false, prevY = 0, prevSy = 0;
    for (let px = -2; px <= w + 2; px += 1.25) {
      const x = this.view.cx + (px - w / 2) / scale;
      const y = r.fn([x]);
      if (!Number.isFinite(y)) { started = false; continue; }
      const sy = h / 2 - (y - this.view.cy) * scale;
      if (!started) { ctx.moveTo(px, sy); started = true; }
      else {
        // detect asymptote jumps
        if (Math.abs(sy - prevSy) > h * 1.9 && Math.abs(y - prevY) > yRange * 1.8) {
          ctx.moveTo(px, sy);
        } else {
          ctx.lineTo(px, sy);
        }
      }
      prevY = y; prevSy = sy;
    }
  }

  _pathExplicitY(ctx, r) {
    const h = this.height;
    const b = this.bounds;
    const xRange = b.xMax - b.xMin;
    const scale = this.view.scale;
    let started = false, prevX = 0, prevSx = 0;
    for (let py = -2; py <= h + 2; py += 1.25) {
      const y = this.view.cy - (py - h / 2) / scale;
      const x = r.fn([y]);
      if (!Number.isFinite(x)) { started = false; continue; }
      const sx = this.width / 2 + (x - this.view.cx) * scale;
      if (!started) { ctx.moveTo(sx, py); started = true; }
      else {
        if (Math.abs(sx - prevSx) > this.width * 1.9 && Math.abs(x - prevX) > xRange * 1.8) ctx.moveTo(sx, py);
        else ctx.lineTo(sx, py);
      }
      prevX = x; prevSx = sx;
    }
  }

  _pathParam(ctx, r) {
    const n = this.compact ? 520 : 1500;
    const scale = this.view.scale;
    let started = false;
    let anchor = null;
    let anchorT = r.t0 + (r.t1 - r.t0) * 0.16;
    let bestAnchorDist = -Infinity;
    for (let i = 0; i <= n; i++) {
      const t = r.t0 + ((r.t1 - r.t0) * i) / n;
      const x = r.fx([t]), y = r.fy([t]);
      if (!Number.isFinite(x) || !Number.isFinite(y)) { started = false; continue; }
      const px = this.width / 2 + (x - this.view.cx) * scale;
      const py = this.height / 2 - (y - this.view.cy) * scale;
      if (!started) { ctx.moveTo(px, py); started = true; } else ctx.lineTo(px, py);
      // pick a point comfortably inside the viewport, preferring early in the curve
      if (px > 70 && px < this.width - 130 && py > 50 && py < this.height - 60) {
        const pref = Math.abs(t / (r.t1 || 1) - (anchorT / (r.t1 || 1)));
        const d = -pref + 0.15;
        if (d > bestAnchorDist) { bestAnchorDist = d; anchor = { x: px, y: py }; }
      }
    }
    return anchor;
  }

  _pathPolar(ctx, r) {
    const n = this.compact ? 600 : 1900;
    const scale = this.view.scale;
    const TAU = Math.PI * 2;
    let started = false;
    for (let i = 0; i <= n; i++) {
      const th = (TAU * i) / n;
      const rr = r.fn([th]);
      if (!Number.isFinite(rr)) { started = false; continue; }
      const x = rr * Math.cos(th), y = rr * Math.sin(th);
      const px = this.width / 2 + (x - this.view.cx) * scale;
      const py = this.height / 2 - (y - this.view.cy) * scale;
      if (!started) { ctx.moveTo(px, py); started = true; } else ctx.lineTo(px, py);
    }
  }

  _labelParametric(ctx, r, colors, frac) {
    if (!r.name) return;
    // label explicit functions near their right edge if visible
    const b = this.bounds;
    for (let k = 0; k < 18; k++) {
      const frac = 0.025 + k * 0.022;
      const x = b.xMax - (b.xMax - b.xMin) * frac;
      const y = r.fn([x]);
      if (!Number.isFinite(y)) continue;
      const p = this.toScreen(x, y);
      if (p.x > 70 && p.x < this.width - 50 && p.y > 34 && p.y < this.height - 34) {
        this._drawCurveLabel(ctx, r.name, p.x - 8, p.y - 16, r.color, colors, 'right');
        return;
      }
    }
  }

  _drawCurveLabel(ctx, text, px, py, color, colors, align = 'left') {
    ctx.save();
    ctx.font = `700 12.5px ${SANS}`;
    const padX = 7, padY = 4;
    const tw = ctx.measureText(text).width;
    let x = align === 'right' ? px - tw - padX * 2 : px;
    let y = py - 14;
    x = clamp(x, 6, this.width - tw - padX * 2 - 6);
    y = clamp(y, 6, this.height - 26);
    roundRect(ctx, x, y, tw + padX * 2, 20 + padY, 7);
    ctx.fillStyle = colors.labelBg;
    ctx.globalAlpha = 0.92;
    ctx.fill();
    ctx.globalAlpha = 1;
    ctx.strokeStyle = colors.labelBorder;
    ctx.lineWidth = 1;
    ctx.stroke();
    // little colored tick
    ctx.fillStyle = color;
    ctx.beginPath();
    ctx.arc(x + 7, y + 12, 3, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = color;
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.fillText(text, x + 14, y + 12.5);
    ctx.restore();
    if (this._placedLabels) this._placedLabels.push({ x, y, w: tw + padX * 2, h: 20 + padY });
  }

  _drawFilledShape(ctx, r, colors) {
    const o = r.object;
    const lw = r.lineWidth || 2.4;
    ctx.save();
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';
    if (o.type === 'polygon') {
      ctx.beginPath();
      o.points.forEach((p, i) => {
        const s = this.toScreen(p.x, p.y);
        if (i === 0) ctx.moveTo(s.x, s.y); else ctx.lineTo(s.x, s.y);
      });
      ctx.closePath();
      ctx.fillStyle = hexToRgba(r.color, 0.13);
      ctx.fill();
      ctx.strokeStyle = r.color;
      ctx.lineWidth = lw;
      if (r.dash) ctx.setLineDash(r.dash);
      ctx.stroke();
      ctx.setLineDash([]);
      // subtle vertex beads
      ctx.fillStyle = colors.bg;
      ctx.strokeStyle = r.color;
      ctx.lineWidth = 1.8;
      for (const p of o.points) {
        const s = this.toScreen(p.x, p.y);
        if (s.x < -8 || s.x > this.width + 8 || s.y < -8 || s.y > this.height + 8) continue;
        ctx.beginPath(); ctx.arc(s.x, s.y, 2.6, 0, Math.PI * 2); ctx.fill(); ctx.stroke();
      }
    } else if (o.type === 'circle') {
      const c = this.toScreen(o.c.x, o.c.y);
      const rad = o.r * this.view.scale;
      ctx.beginPath();
      ctx.arc(c.x, c.y, rad, 0, Math.PI * 2);
      ctx.fillStyle = hexToRgba(r.color, 0.11);
      ctx.fill();
      ctx.strokeStyle = r.color;
      ctx.lineWidth = lw;
      if (r.dash) ctx.setLineDash(r.dash);
      ctx.stroke();
    }
    ctx.restore();
  }

  _drawLinearShape(ctx, r, colors) {
    const o = r.object;
    ctx.save();
    ctx.strokeStyle = r.color;
    ctx.fillStyle = r.color;
    ctx.lineWidth = r.lineWidth || 2.4;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    if (r.dash) ctx.setLineDash(r.dash);

    if (o.type === 'segment') {
      const a = this.toScreen(o.a.x, o.a.y), b = this.toScreen(o.b.x, o.b.y);
      ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke();
    } else if (o.type === 'line' || o.type === 'ray') {
      const clipped = clipInfiniteLine(o.a, o.b, this.bounds, o.type);
      if (clipped) {
        const a = this.toScreen(clipped[0].x, clipped[0].y), b = this.toScreen(clipped[1].x, clipped[1].y);
        ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke();
      }
    } else if (o.type === 'vector') {
      const a = this.toScreen(o.a.x, o.a.y), b = this.toScreen(o.b.x, o.b.y);
      const dx = b.x - a.x, dy = b.y - a.y;
      const len = Math.hypot(dx, dy);
      if (len > 0.5) {
        const ux = dx / len, uy = dy / len;
        const head = Math.min(15, Math.max(8, len * 0.35));
        const bx = b.x - ux * head, by = b.y - uy * head;
        ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(bx, by); ctx.stroke();
        ctx.setLineDash([]);
        const wing = head * 0.48;
        ctx.beginPath();
        ctx.moveTo(b.x, b.y);
        ctx.lineTo(bx - uy * wing, by + ux * wing);
        ctx.lineTo(bx + uy * wing, by - ux * wing);
        ctx.closePath();
        ctx.fill();
      }
    }
    ctx.restore();
  }

  _drawPoint(ctx, r, colors) {
    const p = this.toScreen(r.object.x, r.object.y);
    const w = this.width, h = this.height;
    if (p.x < -30 || p.x > w + 30 || p.y < -30 || p.y > h + 30) return;
    const radius = r.pointRadius || 5.5;
    const hovered = this._hover && this._hover.type === 'point' && this._hover.itemId === r.itemId;
    const active = this._dragPoint && this._dragPoint.itemId === r.itemId;
    ctx.save();
    if (hovered || active) {
      ctx.beginPath();
      ctx.arc(p.x, p.y, radius + 7, 0, Math.PI * 2);
      ctx.fillStyle = hexToRgba(r.color, 0.18);
      ctx.fill();
    }
    ctx.shadowColor = 'rgba(15, 23, 28, 0.24)';
    ctx.shadowBlur = 7;
    ctx.shadowOffsetY = 2;
    ctx.beginPath();
    ctx.arc(p.x, p.y, radius, 0, Math.PI * 2);
    ctx.fillStyle = r.color;
    ctx.fill();
    ctx.shadowColor = 'transparent';
    ctx.shadowBlur = 0;
    ctx.shadowOffsetY = 0;
    ctx.strokeStyle = colors.handle;
    ctx.lineWidth = 2.2;
    ctx.stroke();
    // tiny highlight
    ctx.beginPath();
    ctx.arc(p.x - radius * 0.28, p.y - radius * 0.32, Math.max(1.2, radius * 0.22), 0, Math.PI * 2);
    ctx.fillStyle = 'rgba(255,255,255,0.55)';
    ctx.fill();
    ctx.restore();

    if (this.showLabels) {
      const info = this.world.getInfo(r.itemId);
      const coords = `(${fmtLabel(r.object.x)}, ${fmtLabel(r.object.y)})`;
      const text = r.name ? `${r.name} ${coords}` : coords;
      this._drawPointLabel(ctx, text, p.x, p.y, radius, colors, r.color);
      void info;
    }
  }

  _drawPointLabel(ctx, text, px, py, radius, colors, accent) {
    ctx.save();
    ctx.font = `600 11.5px ${CYRILLIC_FONT_MONO}`;
    const tw = ctx.measureText(text).width;
    const bw = tw + 18, bh = 22;
    const placed = this._placedLabels || [];
    const candidates = [
      [px + radius + 8, py - radius - bh - 2],
      [px - radius - 8 - bw, py - radius - bh - 2],
      [px + radius + 8, py + radius + 6],
      [px - radius - 8 - bw, py + radius + 6],
      [px - bw / 2, py - radius - bh - 9],
      [px - bw / 2, py + radius + 9],
      [px + radius + 13, py - bh / 2],
      [px - radius - 13 - bw, py - bh / 2],
    ];
    let x = candidates[0][0], y = candidates[0][1];
    let bestOverlap = Infinity;
    for (const [candX, candY] of candidates) {
      const cx = clamp(candX, 6, Math.max(6, this.width - bw - 6));
      const cy = clamp(candY, 6, Math.max(6, this.height - bh - 6));
      let overlap = 0;
      for (const r of placed) {
        const ox = Math.min(cx + bw, r.x + r.w) - Math.max(cx, r.x) + 5;
        const oy = Math.min(cy + bh, r.y + r.h) - Math.max(cy, r.y) + 5;
        if (ox > 0 && oy > 0) overlap += ox * oy;
      }
      // Also discourage covering nearby points (gentle)
      if (overlap < bestOverlap) { bestOverlap = overlap; x = cx; y = cy; }
      if (overlap === 0) break;
    }
    placed.push({ x, y, w: bw, h: bh });
    roundRect(ctx, x, y, bw, bh, 7);
    ctx.fillStyle = colors.labelBg;
    ctx.globalAlpha = 0.96;
    ctx.fill();
    ctx.globalAlpha = 1;
    ctx.strokeStyle = colors.labelBorder;
    ctx.lineWidth = 1;
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(x + 9, y + bh / 2, 3, 0, Math.PI * 2);
    ctx.fillStyle = accent;
    ctx.fill();
    ctx.fillStyle = colors.labelText;
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.fillText(text, x + 16, y + bh / 2 + 0.5);
    ctx.restore();
  }

  _drawHover(ctx, colors) {
    const h = this._hover;
    if (!h) return;
    if (h.type === 'point') return; // highlighted in _drawPoint
    if (h.type === 'curve') {
      const p = this.toScreen(h.x, h.y);
      ctx.save();
      ctx.beginPath(); ctx.arc(p.x, p.y, 8, 0, Math.PI * 2);
      ctx.fillStyle = hexToRgba(h.color, 0.2); ctx.fill();
      ctx.beginPath(); ctx.arc(p.x, p.y, 4.5, 0, Math.PI * 2);
      ctx.fillStyle = h.color; ctx.fill();
      ctx.strokeStyle = colors.handle; ctx.lineWidth = 2; ctx.stroke();
      const text = `(${fmtLabel(h.x)}, ${fmtLabel(h.y)})`;
      ctx.font = `600 11.5px ${CYRILLIC_FONT_MONO}`;
      const tw = ctx.measureText(text).width;
      const bw = tw + 16, bh = 23;
      let x = p.x + 14, y = p.y - bh - 12;
      if (x + bw > this.width - 6) x = p.x - bw - 14;
      if (y < 6) y = p.y + 14;
      roundRect(ctx, x, y, bw, bh, 7);
      ctx.fillStyle = colors.labelBg; ctx.fill();
      ctx.strokeStyle = colors.labelBorder; ctx.lineWidth = 1; ctx.stroke();
      ctx.fillStyle = colors.labelText; ctx.textAlign = 'left'; ctx.textBaseline = 'middle';
      ctx.fillText(text, x + 8, y + bh / 2 + 0.5);
      ctx.restore();
    }
  }
}

function hexToRgb(hex) {
  let h = (hex || '#3B63F6').slice(1);
  if (h.length === 3) h = h.split('').map((c) => c + c).join('');
  const n = parseInt(h, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function fmtLabel(v) {
  if (!Number.isFinite(v)) return '?';
  let s = (Math.round(v * 100) / 100).toFixed(2).replace(/\.?0+$/, '');
  if (s === '-0') s = '0';
  return s;
}
