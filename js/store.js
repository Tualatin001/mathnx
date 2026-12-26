/**
 * Local progress store (XP, streaks, daily goal).
 */
const KEY = 'lattice.progress.v2';

function dayKey(d = new Date()) {
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${y}-${m}-${day}`;
}

function yesterdayKey() {
  const d = new Date();
  d.setDate(d.getDate() - 1);
  return dayKey(d);
}

function fresh() {
  return {
    xp: 0,
    solved: 0,
    attempts: 0,
    bestStreak: 0,
    dayStreak: 0,
    lastDay: null,
    sessions: 0,
    daily: { date: dayKey(), xp: 0, goal: 60, answered: 0 },
    modes: {},
    seenWelcome: false,
  };
}

let state = fresh();
const listeners = new Set();

function load() {
  try {
    const raw = localStorage.getItem(KEY);
    if (raw) {
      const parsed = JSON.parse(raw);
      state = { ...fresh(), ...parsed, daily: { ...fresh().daily, ...(parsed.daily || {}) }, modes: parsed.modes || {} };
    }
  } catch { /* ignore */ }
  ensureToday();
}

function ensureToday() {
  const today = dayKey();
  if (!state.daily || state.daily.date !== today) {
    state.daily = { date: today, xp: 0, goal: state.daily?.goal || 60, answered: 0 };
  }
}

function save() {
  try { localStorage.setItem(KEY, JSON.stringify(state)); } catch { /* ignore */ }
}

function emit() { for (const fn of listeners) fn(state); }

export function getState() {
  ensureToday();
  return state;
}

export function subscribeStore(fn) {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

function touchDay() {
  ensureToday();
  const today = dayKey();
  if (state.lastDay === today) return;
  if (state.lastDay === yesterdayKey()) state.dayStreak = (state.dayStreak || 0) + 1;
  else state.dayStreak = 1;
  state.lastDay = today;
}

/**
 * Record a single answer.
 * @param {{mode:string, correct:boolean, xp?:number}} result
 */
export function recordAnswer({ mode, correct, xp = 0 }) {
  ensureToday();
  state.attempts += 1;
  const m = state.modes[mode] || { solved: 0, attempts: 0, best: 0 };
  m.attempts += 1;
  if (correct) {
    m.solved += 1;
    state.solved += 1;
    const gained = Math.max(0, Math.round(xp));
    state.xp += gained;
    state.daily.xp += gained;
    state.daily.answered += 1;
    touchDay();
  }
  state.modes[mode] = m;
  save();
  emit();
  return state;
}

export function recordBest(mode, streak) {
  const m = state.modes[mode] || { solved: 0, attempts: 0, best: 0 };
  if (streak > (m.best || 0)) { m.best = streak; state.modes[mode] = m; }
  if (streak > (state.bestStreak || 0)) state.bestStreak = streak;
  save();
}

export function recordSession() {
  state.sessions += 1;
  save();
  emit();
}

/**
 * Add the results of a finished marathon blitz. XP flows into the header,
 * daily goal and day streak; per-mode solved counts feed progress displays.
 */
export function recordBlitzResult({ mode, xp = 0, solved = 0 }) {
  ensureToday();
  const gained = Math.max(0, Math.round(xp));
  state.xp += gained;
  state.daily.xp += gained;
  state.sessions += 1;
  const key = `marathon:${mode}`;
  const m = state.modes[key] || { solved: 0, attempts: 0, best: 0 };
  m.solved += Math.max(0, solved);
  m.attempts += 1;
  state.modes[key] = m;
  if (solved > 0 || gained > 0) touchDay();
  save();
  emit();
  return state;
}

/** Add the results of a checked exam paper (XP + per-exam best correct). */
export function recordExamResult({ examId, xp = 0, correct = 0, attempts = 1 }) {
  ensureToday();
  const gained = Math.max(0, Math.round(xp));
  state.xp += gained;
  state.daily.xp += gained;
  const key = `exam:${examId}`;
  const m = state.modes[key] || { solved: 0, attempts: 0, best: 0 };
  m.solved = Math.max(m.solved, Math.max(0, correct));
  m.attempts += Math.max(1, attempts);
  state.modes[key] = m;
  if (correct > 0 || gained > 0) touchDay();
  save();
  emit();
  return state;
}

export function resetProgress() {
  state = fresh();
  save();
  emit();
}

export function dayProgress() {
  const s = getState();
  return { xp: s.daily.xp, goal: s.daily.goal, pct: Math.min(1, s.daily.xp / s.daily.goal) };
}

load();
