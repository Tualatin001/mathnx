/** Shared UI utilities: escaping, toasts, modals and colour popovers. */
import { icon } from './icons.js';

export function esc(s) {
  return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

let toastTimer = null;
export function toast(message, kind = 'info') {
  const root = document.getElementById('toast-root');
  if (!root) return;
  let el = root.querySelector('.toast');
  if (!el) {
    el = document.createElement('div');
    el.className = 'toast';
    root.appendChild(el);
  }
  el.className = `toast toast-${kind}`;
  el.innerHTML = `${icon(kind === 'success' ? 'circleCheck' : kind === 'error' ? 'info' : 'spark', 16)}<span>${esc(message)}</span>`;
  requestAnimationFrame(() => el.classList.add('show'));
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    el.classList.remove('show');
    setTimeout(() => { if (!el.classList.contains('show')) el.remove(); }, 260);
  }, 2600);
}

let modalCleanup = null;
export function openModal(html, { className = '', onMount, labelledBy } = {}) {
  closeModal();
  const root = document.getElementById('modal-root');
  const overlay = document.createElement('div');
  overlay.className = 'modal-overlay';
  overlay.innerHTML = `<div class="modal-card ${className}" role="dialog" aria-modal="true" ${labelledBy ? `aria-labelledby="${labelledBy}"` : ''}>${html}</div>`;
  root.appendChild(overlay);
  const onKey = (e) => { if (e.key === 'Escape') { e.stopPropagation(); closeModal(); } };
  const onDown = (e) => { if (e.target === overlay) closeModal(); };
  overlay.addEventListener('pointerdown', onDown);
  document.addEventListener('keydown', onKey, true);
  document.body.classList.add('modal-open');
  const cleanup = onMount?.(overlay.querySelector('.modal-card'), overlay) || null;
  modalCleanup = () => {
    document.removeEventListener('keydown', onKey, true);
    overlay.removeEventListener('pointerdown', onDown);
    if (typeof cleanup === 'function') cleanup();
    overlay.remove();
    document.body.classList.remove('modal-open');
  };
  // focus first focusable
  const focusable = overlay.querySelector('[autofocus], button, [href], input, select, textarea');
  if (focusable) setTimeout(() => { try { focusable.focus({ preventScroll: true }); } catch { /* ignore */ } }, 30);
  return overlay;
}

export function closeModal() {
  if (modalCleanup) {
    const fn = modalCleanup;
    modalCleanup = null;
    fn();
  }
}

export function isModalOpen() {
  return Boolean(document.querySelector('.modal-overlay'));
}

/** Colour swatch popover shared by expression rows. */
let colorPop = null;
export function openColorPopover(anchor, colors, current, onPick) {
  closeColorPopover();
  const pop = document.createElement('div');
  pop.className = 'color-popover';
  pop.innerHTML = colors.map((c) => `<button type="button" class="color-dot ${c.toLowerCase() === String(current).toLowerCase() ? 'active' : ''}" data-color="${c}" style="--dot:${c}" aria-label="Use colour ${c}"></button>`).join('');
  document.body.appendChild(pop);
  const rect = anchor.getBoundingClientRect();
  const pw = 148;
  let left = rect.left - 8;
  let top = rect.bottom + 8;
  if (left + pw > window.innerWidth - 12) left = window.innerWidth - pw - 12;
  if (top + 90 > window.innerHeight - 12) top = rect.top - 90;
  pop.style.left = `${Math.max(8, left)}px`;
  pop.style.top = `${Math.max(8, top)}px`;
  const close = (e) => {
    if (pop.contains(e.target)) return;
    closeColorPopover();
  };
  pop.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-color]');
    if (!btn) return;
    onPick(btn.dataset.color);
    closeColorPopover();
  });
  const t = setTimeout(() => document.addEventListener('pointerdown', close, true), 0);
  colorPop = { el: pop, close: () => { clearTimeout(t); document.removeEventListener('pointerdown', close, true); pop.remove(); colorPop = null; } };
}
export function closeColorPopover() { if (colorPop) colorPop.close(); }

export function escapeHTML(s) { return esc(s); }
