/**
 * Calm focus shell for active study sessions.
 * Adds `body.focus-mode` (hides global chrome) while at least one
 * session runner is mounted; reference-counted so nested/overlapping
 * mounts never clear it early.
 */
let depth = 0;

export function enterFocus() {
  if (typeof document === 'undefined') return;
  depth += 1;
  document.body.classList.add('focus-mode');
}

export function leaveFocus() {
  if (typeof document === 'undefined') return;
  depth = Math.max(0, depth - 1);
  if (depth === 0) document.body.classList.remove('focus-mode');
}

export function resetFocus() {
  depth = 0;
  if (typeof document !== 'undefined') document.body.classList.remove('focus-mode');
}
