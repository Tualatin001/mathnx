/* Shared helpers for the MathNX animated-explanation prototypes.
 * Zero dependencies. Every animation is a mount(root) -> cleanup function.
 */

export const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));
export const lerp = (a, b, t) => a + (b - a) * t;
export const easeInOut = (t) => (t < 0.5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2);
export const TAU = Math.PI * 2;

const FALLBACK = {
  ink: '#1A2521', ink2: '#46554F', muted: '#7A8681',
  line: '#E6E0D4', lineStrong: '#D1C9B8',
  panel: '#FFFDF9', panel2: '#F7F4EE', paper: '#FCFBF7', paper2: '#F3EFE6',
  accent: '#3B63F6', coral: '#FF6B4A', amber: '#E29212',
  emerald: '#0E9E7B', violet: '#855CF8', rose: '#E44C8C', teal: '#0D9FBD',
};

/** Read the app's CSS custom properties (paper/midnight theme) with safe fallbacks. */
export function getPalette(el) {
  const cs = getComputedStyle(el || document.documentElement);
  const read = (name, fallback) => {
    const v = cs.getPropertyValue(name).trim();
    return v || fallback;
  };
  return {
    ink: read('--ink', FALLBACK.ink),
    ink2: read('--ink-2', FALLBACK.ink2),
    muted: read('--muted', FALLBACK.muted),
    line: read('--line', FALLBACK.line),
    lineStrong: read('--line-strong', FALLBACK.lineStrong),
    panel: read('--panel', FALLBACK.panel),
    panel2: read('--panel-2', FALLBACK.panel2),
    paper: read('--paper', FALLBACK.paper),
    paper2: read('--paper-2', FALLBACK.paper2),
    accent: read('--accent', FALLBACK.accent),
    coral: read('--coral', FALLBACK.coral),
    amber: read('--amber', FALLBACK.amber),
    emerald: read('--emerald', FALLBACK.emerald),
    violet: read('--violet', FALLBACK.violet),
    rose: read('--rose', FALLBACK.rose),
    teal: read('--teal', FALLBACK.teal),
  };
}

export function withAlpha(hex, alpha) {
  const h = String(hex).trim();
  if (/^#[0-9a-fA-F]{6}$/.test(h)) {
    const r = parseInt(h.slice(1, 3), 16);
    const g = parseInt(h.slice(3, 5), 16);
    const b = parseInt(h.slice(5, 7), 16);
    return `rgba(${r}, ${g}, ${b}, ${alpha})`;
  }
  return h;
}

/** Responsive, DPR-aware canvas painter. Redraws on resize and theme changes. */
export function createPainter(canvas, draw) {
  let ctx = null;
  let width = 0;
  let height = 0;
  let raf = 0;
  let destroyed = false;

  function renderNow() {
    if (destroyed) return;
    raf = 0;
    const rect = canvas.getBoundingClientRect();
    if (rect.width < 4 || rect.height < 4) return;
    const dpr = Math.min(window.devicePixelRatio || 1, 2.5);
    width = rect.width;
    height = rect.height;
    const pw = Math.round(width * dpr);
    const ph = Math.round(height * dpr);
    if (canvas.width !== pw || canvas.height !== ph) {
      canvas.width = pw;
      canvas.height = ph;
    }
    ctx = canvas.getContext('2d');
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, width, height);
    draw(ctx, width, height);
  }

  function requestRender() {
    if (!raf) raf = requestAnimationFrame(renderNow);
  }

  const ro = typeof ResizeObserver !== 'undefined' ? new ResizeObserver(requestRender) : null;
  if (ro) ro.observe(canvas);
  const onResize = () => requestRender();
  window.addEventListener('resize', onResize);
  const mo = typeof MutationObserver !== 'undefined'
    ? new MutationObserver(requestRender)
    : null;
  if (mo) mo.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'class', 'style'] });

  requestRender();

  return {
    render: renderNow,
    requestRender,
    destroy() {
      destroyed = true;
      if (raf) cancelAnimationFrame(raf);
      if (ro) ro.disconnect();
      if (mo) mo.disconnect();
      window.removeEventListener('resize', onResize);
    },
  };
}

/** Build a world -> canvas coordinate mapper inside a padded plot box. */
export function makePlot(w, h, pad, bounds) {
  const { xmin, xmax, ymin, ymax } = bounds;
  const p = typeof pad === 'number' ? { l: pad, r: pad, t: pad, b: pad } : { l: 44, r: 18, t: 18, b: 34, ...pad };
  const pw = Math.max(10, w - p.l - p.r);
  const ph = Math.max(10, h - p.t - p.b);
  const X = (x) => p.l + ((x - xmin) / (xmax - xmin)) * pw;
  const Y = (y) => p.t + (1 - (y - ymin) / (ymax - ymin)) * ph;
  const invX = (px) => xmin + ((px - p.l) / pw) * (xmax - xmin);
  const invY = (py) => ymin + (1 - (py - p.t) / ph) * (ymax - ymin);

  function clip(ctx, fn) {
    ctx.save();
    ctx.beginPath();
    ctx.rect(p.l, p.t, pw, ph);
    ctx.clip();
    fn();
    ctx.restore();
  }

  function grid(ctx, colors, { stepX = 1, stepY = 1, alpha = 0.55 } = {}) {
    ctx.save();
    ctx.lineWidth = 1;
    ctx.strokeStyle = withAlpha(colors.line, alpha);
    ctx.beginPath();
    const gx0 = Math.ceil(xmin / stepX) * stepX;
    for (let x = gx0; x <= xmax + 1e-9; x += stepX) {
      const px = Math.round(X(x)) + 0.5;
      ctx.moveTo(px, p.t);
      ctx.lineTo(px, p.t + ph);
    }
    const gy0 = Math.ceil(ymin / stepY) * stepY;
    for (let y = gy0; y <= ymax + 1e-9; y += stepY) {
      const py = Math.round(Y(y)) + 0.5;
      ctx.moveTo(p.l, py);
      ctx.lineTo(p.l + pw, py);
    }
    ctx.stroke();
    ctx.restore();
  }

  function axes(ctx, colors, { tickX = null, tickY = null, labels = true } = {}) {
    ctx.save();
    ctx.strokeStyle = colors.ink2;
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    if (ymin < 0 && ymax > 0) {
      ctx.moveTo(p.l, Y(0));
      ctx.lineTo(p.l + pw, Y(0));
    } else {
      ctx.moveTo(p.l, p.t + ph);
      ctx.lineTo(p.l + pw, p.t + ph);
    }
    if (xmin < 0 && xmax > 0) {
      ctx.moveTo(X(0), p.t);
      ctx.lineTo(X(0), p.t + ph);
    } else {
      ctx.moveTo(p.l, p.t);
      ctx.lineTo(p.l, p.t + ph);
    }
    ctx.stroke();
    if (labels) {
      ctx.fillStyle = colors.muted;
      ctx.font = '600 11px Manrope, system-ui, sans-serif';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'top';
      if (tickX) {
        for (const x of tickX) {
          if (x < xmin || x > xmax) continue;
          ctx.fillText(String(x), X(x), p.t + ph + 8);
        }
      }
      if (tickY) {
        ctx.textAlign = 'right';
        ctx.textBaseline = 'middle';
        for (const y of tickY) {
          if (y < ymin || y > ymax) continue;
          ctx.fillText(String(y), p.l - 7, Y(y));
        }
      }
    }
    ctx.restore();
  }

  function curve(ctx, fn, colorsOrStyle = {}, extraOpts = {}) {
    const style = typeof colorsOrStyle === 'string' ? { color: colorsOrStyle } : colorsOrStyle;
    const opts = { ...style, ...extraOpts };
    const { color = '#3B63F6', width = 2.6, dash = null, from = xmin, to = xmax, samples = 320, clipToBox = true } = opts;
    ctx.save();
    if (clipToBox) {
      ctx.beginPath();
      ctx.rect(p.l - 1, p.t - 1, pw + 2, ph + 2);
      ctx.clip();
    }
    ctx.strokeStyle = color;
    ctx.lineWidth = width;
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';
    if (dash) ctx.setLineDash(dash);
    ctx.beginPath();
    let started = false;
    for (let i = 0; i <= samples; i++) {
      const x = from + ((to - from) * i) / samples;
      let y;
      try { y = fn(x); } catch { y = NaN; }
      if (!Number.isFinite(y)) { started = false; continue; }
      const px = X(x);
      const py = Y(y);
      if (!started) { ctx.moveTo(px, py); started = true; }
      else ctx.lineTo(px, py);
    }
    ctx.stroke();
    ctx.restore();
  }

  function dot(ctx, x, y, opts = {}) {
    const { radius = 5, fill = '#3B63F6', stroke = null, strokeWidth = 2 } = opts;
    ctx.save();
    ctx.beginPath();
    ctx.arc(X(x), Y(y), radius, 0, TAU);
    ctx.fillStyle = fill;
    ctx.fill();
    if (stroke) {
      ctx.lineWidth = strokeWidth;
      ctx.strokeStyle = stroke;
      ctx.stroke();
    }
    ctx.restore();
  }

  function line(ctx, x0, y0, x1, y1, color, width = 2, dash = null) {
    ctx.save();
    ctx.strokeStyle = color;
    ctx.lineWidth = width;
    ctx.lineCap = 'round';
    if (dash) ctx.setLineDash(dash);
    ctx.beginPath();
    ctx.moveTo(X(x0), Y(y0));
    ctx.lineTo(X(x1), Y(y1));
    ctx.stroke();
    ctx.restore();
  }

  function label(ctx, x, y, text, color, { align = 'left', baseline = 'middle', font = '600 12px Manrope, system-ui, sans-serif', offsetX = 0, offsetY = 0, bg = null } = {}) {
    ctx.save();
    ctx.font = font;
    ctx.textAlign = align;
    ctx.textBaseline = baseline;
    const px = X(x) + offsetX;
    const py = Y(y) + offsetY;
    if (bg) {
      const m = ctx.measureText(text);
      const bw = m.width + 10;
      const bh = 20;
      const bx = align === 'center' ? px - bw / 2 : align === 'right' ? px - bw : px;
      ctx.fillStyle = bg;
      ctx.beginPath();
      ctx.roundRect ? ctx.roundRect(bx, py - bh / 2, bw, bh, 6) : ctx.rect(bx, py - bh / 2, bw, bh);
      ctx.fill();
    }
    ctx.fillStyle = color;
    ctx.fillText(text, px, py);
    ctx.restore();
  }

  return { X, Y, invX, invY, p, pw, ph, clip, grid, axes, curve, dot, line, label };
}

/** Simple play/pause RAF loop with per-frame delta time (seconds). */
export function createLoop(button, { onTick, labelPlay = '▶ Play', labelPause = '❚❚ Pause', autoStart = false } = {}) {
  let raf = 0;
  let last = 0;
  let playing = false;
  let destroyed = false;
  const reduced = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

  function tick(ts) {
    if (!playing || destroyed) return;
    const dt = Math.min(0.05, last ? (ts - last) / 1000 : 0.016);
    last = ts;
    if (onTick(dt, ts) === false) {
      setPlaying(false);
      return;
    }
    raf = requestAnimationFrame(tick);
  }

  function setPlaying(next) {
    if (destroyed) return;
    playing = Boolean(next);
    if (button) button.textContent = playing ? labelPause : labelPlay;
    if (button) button.setAttribute('aria-pressed', String(playing));
    if (playing) {
      last = 0;
      raf = requestAnimationFrame(tick);
    } else if (raf) {
      cancelAnimationFrame(raf);
      raf = 0;
    }
  }

  function toggle() { setPlaying(!playing); }
  const onClick = () => toggle();
  if (button) button.addEventListener('click', onClick);
  if (autoStart && !reduced) setPlaying(true);

  return {
    toggle,
    setPlaying,
    get playing() { return playing; },
    destroy() {
      destroyed = true;
      playing = false;
      if (raf) cancelAnimationFrame(raf);
      if (button) button.removeEventListener('click', onClick);
    },
  };
}

export function fmt(value, digits = 3) {
  if (!Number.isFinite(value)) return '—';
  const rounded = Number(value.toFixed(digits));
  return String(Object.is(rounded, -0) ? 0 : rounded);
}

export function escapeHTML(s) {
  return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

/** Parse simple inline math delimiters like $x^2$ into readable HTML (fallback for standalone). */
export function formatMathText(text) {
  return escapeHTML(text)
    .replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
    .replace(/\$(.+?)\$/g, '<span class="nx-math">$1</span>');
}
