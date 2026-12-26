/**
 * Stage — shared canvas plumbing: DPR-aware sizing, an equal-aspect pan/zoom
 * camera, pointer handling and crisp cartesian grids.
 */
import { canvasColors } from '../theme.js';

export function clamp(v, lo, hi) { return Math.max(lo, Math.min(hi, v)); }

export function niceStep(raw) {
  if (!(raw > 0)) return 1;
  const exp = Math.floor(Math.log10(raw));
  const frac = raw / 10 ** exp;
  let nice;
  if (frac <= 1) nice = 1;
  else if (frac <= 2) nice = 2;
  else if (frac <= 5) nice = 5;
  else nice = 10;
  return nice * 10 ** exp;
}

function decimalsFor(step) {
  if (step >= 10) return 0;
  if (step >= 1) return 0;
  return Math.min(4, Math.max(0, -Math.floor(Math.log10(step) + 1e-9)));
}

export function formatTick(value, step) {
  const d = decimalsFor(step);
  if (Math.abs(value) < step * 1e-6) return '0';
  let s = value.toFixed(d);
  if (Math.abs(value) >= 10000) s = value.toExponential(0).replace('e+', 'e');
  return s.replace('-', '−');
}

export class Stage {
  constructor(canvas, opts = {}) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d');
    this.opts = opts;
    this.view = { cx: opts.cx ?? 0, cy: opts.cy ?? 0, scale: opts.scale ?? 60 };
    this.width = 0;
    this.height = 0;
    this.dpr = 1;
    this._raf = null;
    this._pan = null;
    this._customDrag = false;
    this.destroyed = false;
    this._onTheme = () => this.requestRender();
    window.addEventListener('themechange', this._onTheme);

    this._pd = (e) => this._pointerDown(e);
    this._pm = (e) => this._pointerMove(e);
    this._pu = (e) => this._pointerUp(e);
    this._pl = (e) => this._pointerLeave(e);
    this._wh = (e) => this._wheel(e);
    canvas.addEventListener('pointerdown', this._pd);
    canvas.addEventListener('pointermove', this._pm);
    canvas.addEventListener('pointerup', this._pu);
    canvas.addEventListener('pointercancel', this._pu);
    canvas.addEventListener('pointerleave', this._pl);
    canvas.addEventListener('wheel', this._wh, { passive: false });

    this._ro = new ResizeObserver(() => this.resize());
    this._ro.observe(canvas.parentElement || canvas);
    this.resize(true);
  }

  get host() { return this.canvas.parentElement || this.canvas; }

  resize(first = false) {
    if (this.destroyed) return;
    const rect = this.host.getBoundingClientRect();
    const w = Math.max(1, Math.round(rect.width));
    const h = Math.max(1, Math.round(rect.height));
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const changed = w !== this.width || h !== this.height || dpr !== this.dpr;
    if (!changed) return;
    this.width = w; this.height = h; this.dpr = dpr;
    this.canvas.width = Math.round(w * dpr);
    this.canvas.height = Math.round(h * dpr);
    this.canvas.style.width = `${w}px`;
    this.canvas.style.height = `${h}px`;
    if (first) this.initView?.();
    else this.onResize?.();
    this.requestRender();
  }

  get bounds() {
    const s = this.view.scale;
    return {
      xMin: this.view.cx - this.width / (2 * s),
      xMax: this.view.cx + this.width / (2 * s),
      yMin: this.view.cy - this.height / (2 * s),
      yMax: this.view.cy + this.height / (2 * s),
    };
  }

  toScreen(x, y) {
    const s = this.view.scale;
    return { x: this.width / 2 + (x - this.view.cx) * s, y: this.height / 2 - (y - this.view.cy) * s };
  }

  toWorld(px, py) {
    const s = this.view.scale;
    return { x: this.view.cx + (px - this.width / 2) / s, y: this.view.cy - (py - this.height / 2) / s };
  }

  localPoint(e) {
    const rect = this.canvas.getBoundingClientRect();
    return { x: e.clientX - rect.left, y: e.clientY - rect.top };
  }

  fitBounds({ xMin, xMax, yMin, yMax }, pad = 0) {
    if (![xMin, xMax, yMin, yMax].every(Number.isFinite)) return;
    const w = Math.max(1, this.width - pad * 2);
    const h = Math.max(1, this.height - pad * 2);
    const scale = Math.min(w / Math.max(1e-6, xMax - xMin), h / Math.max(1e-6, yMax - yMin));
    this.view.scale = clamp(scale, 2, 5000);
    this.view.cx = (xMin + xMax) / 2;
    this.view.cy = (yMin + yMax) / 2;
    this.onViewChange?.();
    this.requestRender();
  }

  zoomAt(factor, px, py) {
    const before = this.toWorld(px, py);
    this.view.scale = clamp(this.view.scale * factor, 3, 8000);
    const after = this.toWorld(px, py);
    this.view.cx += before.x - after.x;
    this.view.cy += before.y - after.y;
    this.onViewChange?.();
    this.requestRender();
  }

  zoomBy(factor) {
    this.zoomAt(factor, this.width / 2, this.height / 2);
  }

  requestRender() {
    if (this._raf || this.destroyed) return;
    this._raf = requestAnimationFrame((ts) => {
      this._raf = null;
      if (this.destroyed) return;
      this.render(ts);
    });
  }

  render(ts) {
    if (this.destroyed || this.width < 2 || this.height < 2) return;
    const ctx = this.ctx;
    ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    ctx.clearRect(0, 0, this.width, this.height);
    this.draw(ctx, ts ?? performance.now());
  }

  draw() {}

  _pointerDown(e) {
    if (e.button !== 0 && e.pointerType === 'mouse') return;
    const pt = this.localPoint(e);
    if (this.handleDown?.(pt, e)) {
      this._customDrag = true;
      try { this.canvas.setPointerCapture(e.pointerId); } catch { /* ignore */ }
      return;
    }
    if (this.opts.pan !== false) {
      this.onPanStart?.();
      this._pan = {
        px: pt.x, py: pt.y, cx: this.view.cx, cy: this.view.cy, moved: false,
      };
      try { this.canvas.setPointerCapture(e.pointerId); } catch { /* ignore */ }
      this.setCursor('grabbing');
    }
  }

  _pointerMove(e) {
    const pt = this.localPoint(e);
    if (this._customDrag) {
      this.handleMove?.(pt, e);
      return;
    }
    if (this._pan) {
      const dx = pt.x - this._pan.px;
      const dy = pt.y - this._pan.py;
      if (Math.abs(dx) + Math.abs(dy) > 2) this._pan.moved = true;
      this.view.cx = this._pan.cx - dx / this.view.scale;
      this.view.cy = this._pan.cy + dy / this.view.scale;
      this.onViewChange?.();
      this.requestRender();
      this.handleHover?.(pt, e, true);
      return;
    }
    this.handleHover?.(pt, e, false);
  }

  _pointerUp(e) {
    const pt = this.localPoint(e);
    if (this._customDrag) {
      this._customDrag = false;
      this.handleUp?.(pt, e);
      return;
    }
    if (this._pan) {
      const wasClick = !this._pan.moved;
      this._pan = null;
      this.setCursor('grab');
      if (wasClick) this.handleClick?.(pt, e);
    }
  }

  _pointerLeave(e) {
    if (!this._customDrag && !this._pan) this.handleLeave?.(e);
  }

  _wheel(e) {
    if (this.opts.zoom === false) return;
    e.preventDefault();
    const pt = this.localPoint(e);
    const delta = e.deltaMode === 1 ? e.deltaY * 18 : e.deltaY;
    const factor = Math.exp(-clamp(delta, -240, 240) * 0.0016);
    this.zoomAt(factor, pt.x, pt.y);
  }

  setCursor(c) {
    if (this.canvas.style.cursor !== c) this.canvas.style.cursor = c;
  }

  destroy() {
    this.destroyed = true;
    if (this._raf) cancelAnimationFrame(this._raf);
    this._ro.disconnect();
    window.removeEventListener('themechange', this._onTheme);
    this.canvas.removeEventListener('pointerdown', this._pd);
    this.canvas.removeEventListener('pointermove', this._pm);
    this.canvas.removeEventListener('pointerup', this._pu);
    this.canvas.removeEventListener('pointercancel', this._pu);
    this.canvas.removeEventListener('pointerleave', this._pl);
    this.canvas.removeEventListener('wheel', this._wh);
    this.onDestroy?.();
  }
}

/**
 * Draw a crisp graph-paper grid, axes and tick labels.
 */
export function drawCartesianGrid(ctx, stage, colors, opts = {}) {
  const { grid = true, labels = true, targetPx = 86, axisLabels = true } = opts;
  const b = stage.bounds;
  const w = stage.width, h = stage.height;
  if (!grid && !axisLabels) return;

  const majorX = niceStep(targetPx / stage.view.scale);
  const majorY = majorX; // equal aspect keeps square grid cells
  if (grid) {
    const minorX = majorX / (Math.abs(Math.round(majorX / 10 ** Math.floor(Math.log10(majorX))) - 2) < 0.01 ? 4 : 5);
    ctx.lineWidth = 1;
    // minor lines
    ctx.strokeStyle = colors.gridMinor;
    ctx.beginPath();
    const startMinorX = Math.floor(b.xMin / minorX) * minorX;
    for (let x = startMinorX; x <= b.xMax + minorX * 0.5; x += minorX) {
      const p = stage.toScreen(x, 0).x;
      const px = Math.round(p) + 0.5;
      ctx.moveTo(px, 0); ctx.lineTo(px, h);
    }
    const startMinorY = Math.floor(b.yMin / minorX) * minorX;
    for (let y = startMinorY; y <= b.yMax + minorX * 0.5; y += minorX) {
      const p = stage.toScreen(0, y).y;
      const py = Math.round(p) + 0.5;
      ctx.moveTo(0, py); ctx.lineTo(w, py);
    }
    ctx.stroke();
    // major lines
    ctx.strokeStyle = colors.gridMajor;
    ctx.beginPath();
    const startMajorX = Math.floor(b.xMin / majorX) * majorX;
    for (let x = startMajorX; x <= b.xMax + majorX * 0.5; x += majorX) {
      const p = stage.toScreen(x, 0).x;
      const px = Math.round(p) + 0.5;
      ctx.moveTo(px, 0); ctx.lineTo(px, h);
    }
    const startMajorY = Math.floor(b.yMin / majorY) * majorY;
    for (let y = startMajorY; y <= b.yMax + majorY * 0.5; y += majorY) {
      const p = stage.toScreen(0, y).y;
      const py = Math.round(p) + 0.5;
      ctx.moveTo(0, py); ctx.lineTo(w, py);
    }
    ctx.stroke();
  }

  // Axes
  const origin = stage.toScreen(0, 0);
  const axisY = clamp(origin.y, 0, h);
  const axisX = clamp(origin.x, 0, w);
  const showAxisX = origin.y >= 0 && origin.y <= h;
  const showAxisY = origin.x >= 0 && origin.x <= w;

  ctx.strokeStyle = colors.axis;
  ctx.lineWidth = 1.4;
  ctx.beginPath();
  if (showAxisX) { ctx.moveTo(0, Math.round(origin.y) + 0.5); ctx.lineTo(w, Math.round(origin.y) + 0.5); }
  if (showAxisY) { ctx.moveTo(Math.round(origin.x) + 0.5, 0); ctx.lineTo(Math.round(origin.x) + 0.5, h); }
  ctx.stroke();

  if (!labels) return;

  // tick labels
  ctx.font = '500 11px Manrope, sans-serif';
  ctx.fillStyle = colors.axisText;
  const labelY = showAxisX ? origin.y : (origin.y > h ? h - 14 : 18);
  const labelX = showAxisY ? origin.x : (origin.x > w ? w - 14 : 18);

  ctx.textAlign = 'center';
  ctx.textBaseline = 'top';
  const sx = Math.floor(b.xMin / majorX) * majorX;
  for (let x = sx; x <= b.xMax + majorX * 0.5; x += majorX) {
    if (Math.abs(x) < majorX * 1e-6) continue;
    const px = stage.toScreen(x, 0).x;
    if (px < 20 || px > w - 20) continue;
    const ty = showAxisX ? origin.y + 7 : (origin.y > h ? h - 19 : 7);
    // small tick on axis
    if (showAxisX) {
      ctx.strokeStyle = colors.axis;
      ctx.beginPath(); ctx.moveTo(px, origin.y - 3); ctx.lineTo(px, origin.y + 3); ctx.stroke();
    }
    ctx.fillText(formatTick(x, majorX), px, ty);
  }

  ctx.textAlign = 'right';
  ctx.textBaseline = 'middle';
  const sy = Math.floor(b.yMin / majorY) * majorY;
  for (let y = sy; y <= b.yMax + majorY * 0.5; y += majorY) {
    if (Math.abs(y) < majorY * 1e-6) continue;
    const py = stage.toScreen(0, y).y;
    if (py < 14 || py > h - 22) continue;
    const tx = showAxisY ? origin.x - 8 : (origin.x > w ? w - 12 : 8);
    if (showAxisY) {
      ctx.strokeStyle = colors.axis;
      ctx.beginPath(); ctx.moveTo(origin.x - 3, py); ctx.lineTo(origin.x + 3, py); ctx.stroke();
    }
    ctx.fillText(formatTick(y, majorY), tx, py);
  }
  if (showAxisX && showAxisY) {
    ctx.textAlign = 'right'; ctx.textBaseline = 'top';
    ctx.fillText('0', origin.x - 6, origin.y + 6);
  }
  void axisY; void axisX; void labelY; void labelX; void targetPx; void axisLabels;
}
