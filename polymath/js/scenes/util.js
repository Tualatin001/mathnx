/** Shared DOM/canvas helpers for interactive scenes. */
import { esc, fmt, icon } from '../ui.js';

export const C = {
  bg: '#0C1418',
  bg2: '#111C21',
  grid: 'rgba(205, 228, 221, 0.07)',
  gridStrong: 'rgba(205, 228, 221, 0.14)',
  line: 'rgba(205, 228, 221, 0.22)',
  ink: '#F4EFE4',
  ink2: '#B7C5C0',
  muted: '#7E918B',
  warm: '#FF8A65',
  green: '#4ADE9C',
  blue: '#5CC8F5',
  violet: '#A78BFA',
  gold: '#F2C14E',
  rose: '#F472B6',
};

export function withAlpha(hex, alpha) {
  const m = /^#?([0-9a-f]{6})$/i.exec(String(hex || '').trim());
  if (!m) return `rgba(242,193,78,${alpha})`;
  const n = parseInt(m[1], 16);
  return `rgba(${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}, ${alpha})`;
}

export function slider({ label, min, max, step, value, display = (v) => fmt(v), onInput, accent = C.gold, aria }) {
  const id = `s-${Math.random().toString(36).slice(2, 8)}`;
  const labelHTML = typeof label === 'string' ? esc(label) : label;
  const root = document.createElement('label');
  root.className = 'sim-slider';
  root.setAttribute('for', id);
  root.style.setProperty('--accent', accent);
  const out = document.createElement('output');
  const input = document.createElement('input');
  input.type = 'range';
  input.id = id;
  input.min = String(min); input.max = String(max); input.step = String(step); input.value = String(value);
  input.setAttribute('aria-label', aria || (typeof label === 'string' ? label : 'slider'));
  out.textContent = display(Number(value));
  root.innerHTML = `<span class="sim-slider-label">${labelHTML}</span>`;
  root.appendChild(input);
  root.appendChild(out);
  const api = {
    el: root,
    input,
    get value() { return Number(input.value); },
    set value(v) { input.value = String(v); out.textContent = display(Number(v)); },
    setDisplay(fn) { out.textContent = fn(Number(input.value)); },
    setDisabled(d) { input.disabled = d; root.classList.toggle('is-disabled', d); },
  };
  input.addEventListener('input', () => {
    const v = Number(input.value);
    out.textContent = display(v);
    onInput?.(v, api);
  });
  return api;
}

export function toggleBtns(items, { active, onPick, className = '' }) {
  const root = document.createElement('div');
  root.className = `sim-tabs ${className}`.trim();
  root.setAttribute('role', 'group');
  const btns = new Map();
  for (const item of items) {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'sim-tab' + (item.id === active ? ' is-active' : '');
    b.textContent = item.label;
    if (item.title) b.title = item.title;
    b.addEventListener('click', () => {
      for (const [id, el] of btns) el.classList.toggle('is-active', id === item.id);
      onPick?.(item.id);
    });
    btns.set(item.id, b);
    root.appendChild(b);
  }
  return { el: root, btns, setActive(id) { for (const [k, el] of btns) el.classList.toggle('is-active', k === id); } };
}

export function btn(label, { kind = 'ghost', onClick, iconName, disabled = false, aria } = {}) {
  const b = document.createElement('button');
  b.type = 'button';
  b.className = `sim-btn sim-btn-${kind}`;
  b.innerHTML = `${iconName ? icon(iconName, 15) : ''}<span>${esc(label)}</span>`;
  b.disabled = disabled;
  if (aria) b.setAttribute('aria-label', aria);
  if (onClick) b.addEventListener('click', onClick);
  return b;
}

export function readoutRow(items = []) {
  const root = document.createElement('div');
  root.className = 'sim-readouts';
  const map = new Map();
  for (const it of items) {
    const cell = document.createElement('div');
    cell.className = 'sim-readout' + (it.wide ? ' is-wide' : '');
    cell.innerHTML = `<span class="sim-readout-label">${it.label}</span><strong class="sim-readout-value">${it.value ?? '—'}</strong>`;
    root.appendChild(cell);
    map.set(it.key || it.label, cell.querySelector('strong'));
  }
  return { el: root, set(key, value) { const el = map.get(key); if (el) el.textContent = value; }, setClass(key, cls, on) { const el = map.get(key); if (el) el.parentElement.classList.toggle(cls, on); } };
}

export function statusPill(text = '', kind = '') {
  const el = document.createElement('div');
  el.className = `sim-status ${kind}`.trim();
  el.setAttribute('role', 'status');
  el.setAttribute('aria-live', 'polite');
  el.innerHTML = text;
  return {
    el,
    set(html, k = '') { el.className = `sim-status ${k}`.trim(); el.innerHTML = html; },
  };
}

/** Attach a responsive HiDPI canvas. Scene controls rendering via `draw()`. */
export function attachCanvas(host, { aspect = 1.55, label = 'Interactive simulation' } = {}) {
  const wrap = document.createElement('div');
  wrap.className = 'sim-canvas-wrap';
  wrap.style.aspectRatio = String(aspect);
  const canvas = document.createElement('canvas');
  canvas.className = 'sim-canvas';
  canvas.setAttribute('role', 'img');
  canvas.setAttribute('aria-label', label);
  wrap.appendChild(canvas);
  host.appendChild(wrap);
  const ctx = canvas.getContext('2d');
  let w = 600, h = 400, dpr = 1;
  let raf = 0;
  let drawFn = () => {};
  const resize = () => {
    const rect = wrap.getBoundingClientRect();
    if (!rect.width) return;
    dpr = Math.min(window.devicePixelRatio || 1, 2);
    w = Math.max(260, rect.width);
    h = Math.max(200, rect.height);
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    drawFn?.(ctx, w, h);
  };
  const ro = new ResizeObserver(() => resize());
  ro.observe(wrap);
  const api = {
    wrap, canvas, ctx,
    get w() { return w; },
    get h() { return h; },
    draw(fn) { drawFn = fn; resize(); },
    requestDraw(fn) { drawFn = fn; const tick = () => { resize(); }; tick(); },
    redraw() { drawFn?.(ctx, w, h); },
    destroy() { ro.disconnect(); canvas.remove(); wrap.remove(); },
  };
  // initial draw after mounted
  requestAnimationFrame(() => resize());
  return api;
}

export function cleanupBag() {
  const fns = [];
  return {
    add(fn) { if (typeof fn === 'function') fns.push(fn); },
    run() { while (fns.length) { try { fns.pop()(); } catch { /* ignore */ } } },
  };
}

export function roundRect(ctx, x, y, w, h, r) {
  const rr = Math.min(r, Math.abs(w) / 2, Math.abs(h) / 2);
  ctx.beginPath();
  ctx.moveTo(x + rr, y);
  ctx.arcTo(x + w, y, x + w, y + h, rr);
  ctx.arcTo(x + w, y + h, x, y + h, rr);
  ctx.arcTo(x, y + h, x, y, rr);
  ctx.arcTo(x, y, x + w, y, rr);
  ctx.closePath();
}

export function axis(ctx, w, h, pad, xmin, xmax, ymin, ymax, opts = {}) {
  const { xTicks = 5, yTicks = 4, xFmt = (v) => fmt(v, 1), yFmt = (v) => fmt(v, 1), xlabel, ylabel, accent = C.gold } = opts;
  const plotW = w - pad.l - pad.r, plotH = h - pad.t - pad.b;
  const X = (v) => pad.l + ((v - xmin) / (xmax - xmin)) * plotW;
  const Y = (v) => pad.t + (1 - (v - ymin) / (ymax - ymin)) * plotH;
  ctx.save();
  ctx.strokeStyle = C.grid;
  ctx.lineWidth = 1;
  ctx.font = '10px "JetBrains Mono", monospace';
  ctx.fillStyle = C.muted;
  for (let i = 0; i <= xTicks; i++) {
    const v = xmin + (xmax - xmin) * i / xTicks;
    const px = X(v);
    ctx.beginPath(); ctx.moveTo(px, pad.t); ctx.lineTo(px, h - pad.b); ctx.stroke();
    ctx.textAlign = i === 0 ? 'left' : i === xTicks ? 'right' : 'center';
    ctx.textBaseline = 'top';
    ctx.fillText(xFmt(v), px, h - pad.b + 7);
  }
  for (let i = 0; i <= yTicks; i++) {
    const v = ymin + (ymax - ymin) * i / yTicks;
    const py = Y(v);
    ctx.beginPath(); ctx.moveTo(pad.l, py); ctx.lineTo(w - pad.r, py); ctx.stroke();
    ctx.textAlign = 'right';
    ctx.textBaseline = 'middle';
    ctx.fillText(yFmt(v), pad.l - 7, py);
  }
  ctx.restore();
  return { X, Y, plotW, plotH };
}

export function dot(ctx, x, y, r, fill, stroke = null, lw = 1.5) {
  ctx.beginPath();
  ctx.arc(x, y, r, 0, Math.PI * 2);
  if (fill) { ctx.fillStyle = fill; ctx.fill(); }
  if (stroke) { ctx.strokeStyle = stroke; ctx.lineWidth = lw; ctx.stroke(); }
}

export function line(ctx, x1, y1, x2, y2, stroke = C.line, lw = 1.5, dash = null) {
  ctx.save();
  ctx.strokeStyle = stroke; ctx.lineWidth = lw;
  if (dash) ctx.setLineDash(dash);
  ctx.beginPath(); ctx.moveTo(x1, y1); ctx.lineTo(x2, y2); ctx.stroke();
  ctx.restore();
}

export function label(ctx, text, x, y, { color = C.ink2, size = 11, align = 'left', baseline = 'middle', weight = 600, font = 'JetBrains Mono, monospace' } = {}) {
  ctx.save();
  ctx.fillStyle = color; ctx.font = `${weight} ${size}px "${font}"`; ctx.textAlign = align; ctx.textBaseline = baseline;
  ctx.fillText(text, x, y);
  ctx.restore();
}

export function svgEl(html) {
  const tpl = document.createElement('template');
  tpl.innerHTML = html.trim();
  return tpl.content.firstElementChild;
}
