/** Shared UI helpers: escaping, rich text (TeX via reused tex.js), icons, modal, toast. */
import { renderMathText, renderInlineMathText, renderMath } from './tex.js';

export const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

export const $ = (sel, root = document) => root.querySelector(sel);
export const $$ = (sel, root = document) => [...root.querySelectorAll(sel)];

export function renderRich(text) {
  return renderMathText(text || '');
}
export function renderInline(text) {
  return renderInlineMathText(text || '');
}
export function renderFormula(tex) {
  if (!tex) return '';
  return `<span class="tex-display-inline">${renderMath(tex)}</span>`;
}

export function el(html) {
  const tpl = document.createElement('template');
  tpl.innerHTML = html.trim();
  return tpl.content.firstElementChild;
}

export const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
export const lerp = (a, b, t) => a + (b - a) * t;
export const fmt = (v, digits = 2) => {
  if (!Number.isFinite(v)) return '—';
  const r = Number(v.toFixed(digits));
  return String(Object.is(r, -0) ? 0 : r);
};
export const range = (lo, hi, step = 1) => {
  const out = [];
  for (let v = lo; v <= hi + 1e-9; v += step) out.push(Number(v.toFixed(6)));
  return out;
};

const P = {
  arrow: '<path d="M5 12h14M13 6l6 6-6 6"/>',
  arrowLeft: '<path d="M19 12H5M11 6l-6 6 6 6"/>',
  spark: '<path d="M12 2l2.2 6.4L21 10l-5.4 4 1.9 6.6L12 17l-5.5 3.6L8.4 14 3 10l6.8-1.6z"/>',
  check: '<path d="M4 12.5l5 5L20 6.5"/>',
  close: '<path d="M6 6l12 12M18 6L6 18"/>',
  play: '<path d="M8 5l11 7-11 7z" fill="currentColor" stroke="none"/>',
  pause: '<path d="M8 5v14M16 5v14"/>',
  reset: '<path d="M4 4v6h6M20 20v-6h-6"/><path d="M5.5 15a8 8 0 0 0 13.9 1M18.5 9A8 8 0 0 0 4.6 8"/>',
  bulb: '<path d="M9 18h6M10 21h4M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.2 1 2.1h5c0-.9.4-1.6 1-2.1A6 6 0 0 0 12 3z"/>',
  flame: '<path d="M12 3c1 3.5 5 5.5 5 10a5 5 0 0 1-10 0c0-2 .8-3.4 1.7-4.6C9.5 9.5 10.4 11 11 11c.6 0 .8-1 .3-2.4C10.7 6.8 11 4.8 12 3z"/>',
  bolt: '<path d="M13 2L4 14h7l-1 8 9-12h-7z"/>',
  book: '<path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v16H6.5A2.5 2.5 0 0 0 4 21.5z"/><path d="M4 5.5v16"/>',
  map: '<path d="M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2z"/><path d="M9 4v14M15 6v14"/>',
  atlas: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/>',
  sound: '<path d="M4 9v6h4l5 4V5L8 9z"/><path d="M16.5 8.5a5 5 0 0 1 0 7M19 6a8.5 8.5 0 0 1 0 12"/>',
  pauseSound: '<path d="M4 9v6h4l5 4V5L8 9z"/><path d="M17 9l4 6M21 9l-4 6"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7.5v.5"/>',
  external: '<path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/>',
  chevron: '<path d="M9 6l6 6-6 6"/>',
  lock: '<rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>',
  clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
  target: '<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="4"/><circle cx="12" cy="12" r="1" fill="currentColor"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/>',
  menu: '<path d="M4 7h16M4 12h16M4 17h16"/>',
  wave: '<path d="M2 12c2.5-6 5-6 7.5 0s5 6 7.5 0 3-6 5 0"/>',
  atom: '<circle cx="12" cy="12" r="2"/><ellipse cx="12" cy="12" rx="9" ry="4" transform="rotate(35 12 12)"/><ellipse cx="12" cy="12" rx="9" ry="4" transform="rotate(-35 12 12)"/>',
  flask: '<path d="M9 3h6M10 3v6l-5.5 9.5A2 2 0 0 0 6.2 21h11.6a2 2 0 0 0 1.7-2.5L14 9V3"/><path d="M7.5 15h9"/>',
  dna: '<path d="M8 3c0 5 8 5 8 10s-8 3-8 8M16 3c0 5-8 5-8 10s8 3 8 8M8.5 7h7M8.5 17h7"/>',
  code: '<path d="M8 7l-5 5 5 5M16 7l5 5-5 5M14 4l-4 16"/>',
  chart: '<path d="M4 20V4M4 20h16"/><path d="M7 15l4-4 3 2 5-7"/>',
  signal: '<path d="M3 12h3l2-6 4 12 3-9 2 3h4"/>',
  sparkCurve: '<path d="M3 18c4 0 4-12 9-12s5 9 9 9"/>',
  loop: '<path d="M4 12a8 8 0 0 1 14-5l2 2M20 12a8 8 0 0 1-14 5l-2-2"/><path d="M20 4v5h-5M4 20v-5h5"/>',
  copy: '<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/>',
  refresh: '<path d="M20 11a8 8 0 0 0-14-4L4 9M4 4v5h5M4 13a8 8 0 0 0 14 4l2-2M20 20v-5h-5"/>',
};

export function icon(name, size = 18, stroke = 1.8) {
  const d = P[name] || P.spark;
  return `<svg class="ico" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="${stroke}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`;
}

export const GLYPHS = {
  math: '∫', physics: '◎', chemistry: '⚗', biology: '❋', cs: '⌘', data: '◔', engineering: '∿',
};

export function logoMark(size = 30) {
  return `<svg width="${size}" height="${size}" viewBox="0 0 32 32" fill="none" aria-hidden="true">
    <circle cx="16" cy="16" r="14" stroke="currentColor" stroke-width="1.2" opacity=".35"/>
    <ellipse cx="16" cy="16" rx="13" ry="5.2" stroke="currentColor" stroke-width="1.4" transform="rotate(35 16 16)"/>
    <ellipse cx="16" cy="16" rx="13" ry="5.2" stroke="currentColor" stroke-width="1.4" transform="rotate(-35 16 16)"/>
    <circle cx="16" cy="16" r="2.6" fill="currentColor"/>
    <circle cx="27" cy="10" r="1.8" fill="currentColor"/>
  </svg>`;
}

export function toast(message, kind = 'info') {
  let root = $('#toast-root');
  if (!root) {
    root = document.createElement('div');
    root.id = 'toast-root';
    root.setAttribute('aria-live', 'polite');
    document.body.appendChild(root);
  }
  const t = el(`<div class="toast toast-${kind}">${icon(kind === 'success' ? 'check' : 'spark', 15)}<span>${esc(message)}</span></div>`);
  root.appendChild(t);
  requestAnimationFrame(() => t.classList.add('is-in'));
  setTimeout(() => {
    t.classList.remove('is-in');
    setTimeout(() => t.remove(), 260);
  }, 2600);
}

let modalCleanup = null;
export function openModal({ eyebrow = '', title = '', html = '', wide = false, onMount } = {}) {
  closeModal();
  const root = $('#modal-root');
  const overlay = el(`<div class="pm-overlay">
    <div class="pm-modal ${wide ? 'is-wide' : ''}" role="dialog" aria-modal="true" aria-label="${esc(title)}">
      <header class="pm-modal-head">
        <div><div class="eyebrow">${esc(eyebrow)}</div><h2>${esc(title)}</h2></div>
        <button class="icon-btn" data-close aria-label="Close">${icon('close', 18)}</button>
      </header>
      <div class="pm-modal-body">${html}</div>
    </div>
  </div>`);
  root.appendChild(overlay);
  const previous = document.activeElement;
  const modal = overlay.querySelector('.pm-modal');
  const onKey = (e) => {
    if (e.key === 'Escape') { e.stopPropagation(); closeModal(); }
    if (e.key === 'Tab') {
      const f = [...modal.querySelectorAll('button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])')].filter((n) => !n.disabled && n.offsetParent !== null);
      if (!f.length) return;
      const first = f[0], last = f[f.length - 1];
      if (e.shiftKey && document.activeElement === first) { e.preventDefault(); last.focus(); }
      else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
    }
  };
  overlay.addEventListener('pointerdown', (e) => { if (e.target === overlay) closeModal(); });
  overlay.querySelector('[data-close]').addEventListener('click', closeModal);
  document.addEventListener('keydown', onKey, true);
  document.body.classList.add('modal-open');
  const cleanup = onMount?.(modal, overlay) || null;
  modalCleanup = () => {
    document.removeEventListener('keydown', onKey, true);
    overlay.remove();
    document.body.classList.remove('modal-open');
    if (typeof cleanup === 'function') cleanup();
    if (previous && previous.focus) { try { previous.focus({ preventScroll: true }); } catch { /* ignore */ } }
  };
  const focusable = overlay.querySelector('[autofocus], button, [href], input, select, textarea');
  if (focusable) setTimeout(() => focusable.focus({ preventScroll: true }), 30);
  return overlay;
}
export function closeModal() {
  if (modalCleanup) { const fn = modalCleanup; modalCleanup = null; fn(); }
}
