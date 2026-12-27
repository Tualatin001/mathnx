/**
 * Versioned localStorage snapshots for in-progress practice sessions.
 * Snapshots are deliberately small JSON documents (generated questions are
 * deterministic from their seed and are rebuilt on restore).
 */
const PREFIX = 'lattice.session.v1.';

function storage() {
  try {
    if (typeof localStorage === 'undefined') return null;
    return localStorage;
  } catch {
    return null;
  }
}

export function loadSession(key) {
  const ls = storage();
  if (!ls || !key) return null;
  try {
    const raw = ls.getItem(PREFIX + key);
    if (!raw) return null;
    const parsed = JSON.parse(raw);
    if (!parsed || typeof parsed !== 'object' || parsed.v !== 1) return null;
    return parsed;
  } catch {
    return null;
  }
}

export function saveSession(key, data) {
  const ls = storage();
  if (!ls || !key) return false;
  try {
    ls.setItem(PREFIX + key, JSON.stringify({ v: 1, ...data, savedAt: Date.now() }));
    return true;
  } catch {
    return false;
  }
}

export function clearSession(key) {
  const ls = storage();
  if (!ls || !key) return;
  try { ls.removeItem(PREFIX + key); } catch { /* ignore */ }
}

export function sessionPrefix() { return PREFIX; }
