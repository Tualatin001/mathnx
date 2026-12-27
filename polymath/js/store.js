/** Local progress: XP, streaks, lesson positions, daily spark, collected big ideas. */
const KEY = 'polymath.save.v1';

function dayStr(d = new Date()) {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}
function yesterdayStr() {
  const d = new Date();
  d.setDate(d.getDate() - 1);
  return dayStr(d);
}

function fresh() {
  return {
    v: 1,
    xp: 0,
    streak: 0,
    bestStreak: 0,
    lastDay: null,
    lessons: {},
    sparks: {},
    lastLesson: null,
  };
}

let state = fresh();
const listeners = new Set();

function load() {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return;
    const parsed = JSON.parse(raw);
    if (parsed && typeof parsed === 'object') {
      state = { ...fresh(), ...parsed, lessons: parsed.lessons || {}, sparks: parsed.sparks || {} };
    }
  } catch { /* ignore corrupt storage */ }
}
function save() {
  try { localStorage.setItem(KEY, JSON.stringify(state)); } catch { /* ignore */ }
}
function emit() { for (const fn of listeners) fn(state); }
load();

export function getState() { return state; }
export function subscribe(fn) { listeners.add(fn); return () => listeners.delete(fn); }

export function currentStreak() {
  if (!state.lastDay) return 0;
  if (state.lastDay === dayStr() || state.lastDay === yesterdayStr()) return state.streak || 0;
  return 0;
}

function touchDay() {
  const today = dayStr();
  if (state.lastDay === today) return;
  if (state.lastDay === yesterdayStr()) state.streak = (state.streak || 0) + 1;
  else state.streak = 1;
  state.lastDay = today;
  state.bestStreak = Math.max(state.bestStreak || 0, state.streak);
}

export function addXp(amount, { touch = false, silent = false } = {}) {
  const n = Math.max(0, Math.round(amount));
  state.xp += n;
  if (touch) touchDay();
  save();
  if (!silent) emit();
  return n;
}

export function todayKey() { return dayStr(); }

/** Ensure a lesson record exists with a step boolean array. */
export function ensureLesson(id, totalSteps) {
  let rec = state.lessons[id];
  if (!rec) {
    rec = { completed: false, step: 0, steps: Array(totalSteps).fill(false), xp: 0, startedAt: Date.now(), completedAt: null };
    state.lessons[id] = rec;
    state.lastLesson = id;
    save();
    emit();
  } else if (rec.steps.length !== totalSteps) {
    const next = Array(totalSteps).fill(false);
    rec.steps.forEach((v, i) => { if (i < totalSteps) next[i] = v; });
    rec.steps = next;
    save();
  }
  return rec;
}

export function lessonRecord(id) {
  return state.lessons[id] || null;
}

export function setResumeStep(id, step) {
  const rec = state.lessons[id];
  if (!rec || rec.completed) return;
  if (rec.step !== step) {
    rec.step = step;
    save();
  }
}

export function markStep(id, stepIndex, xp = 0) {
  const rec = state.lessons[id];
  if (!rec) return 0;
  if (rec.steps[stepIndex]) {
    // Replay of an already-earned step: no duplicate XP.
    if (!rec.completed) setResumeStep(id, Math.min(rec.steps.length - 1, stepIndex + 1));
    return 0;
  }
  rec.steps[stepIndex] = true;
  rec.step = Math.min(rec.steps.length - 1, stepIndex + 1);
  rec.xp = (rec.xp || 0) + xp;
  state.lastLesson = id;
  addXp(xp, { touch: true, silent: true });
  save();
  emit();
  return xp;
}

export function completeLesson(id, bonus = 25) {
  const rec = state.lessons[id];
  if (!rec) return 0;
  state.lastLesson = id;
  if (rec.completed) { save(); emit(); return 0; }
  rec.completed = true;
  rec.completedAt = Date.now();
  rec.xp = (rec.xp || 0) + bonus;
  addXp(bonus, { touch: true, silent: true });
  save();
  emit();
  return bonus;
}

export function lessonProgress(id, totalSteps) {
  const rec = state.lessons[id];
  if (!rec) return 0;
  if (rec.completed) return 1;
  return Math.min(1, rec.steps.filter(Boolean).length / Math.max(1, totalSteps));
}

export function worldProgress(lessons) {
  if (!lessons.length) return 0;
  return lessons.reduce((sum, l) => sum + lessonProgress(l.id, l.steps.length), 0) / lessons.length;
}

export function completedLessonIds() {
  return Object.entries(state.lessons).filter(([, r]) => r.completed).map(([id]) => id);
}

export function resumeLessonId(allLessonIds) {
  const active = Object.entries(state.lessons)
    .filter(([, r]) => !r.completed && r.steps.some(Boolean))
    .sort((a, b) => (b[1].startedAt || 0) - (a[1].startedAt || 0));
  if (active.length) return active[0][0];
  if (state.lastLesson && allLessonIds.includes(state.lastLesson) && !state.lessons[state.lastLesson]?.completed) {
    return state.lastLesson;
  }
  return allLessonIds.find((id) => !state.lessons[id]?.completed) || allLessonIds[0];
}

export function totalStepsDone() {
  return Object.values(state.lessons).reduce((n, r) => n + (r.steps ? r.steps.filter(Boolean).length : 0), 0);
}

// ── Daily spark ───────────────────────────────────────────────────────────
export function sparkRecord(date) {
  return state.sparks[date] || null;
}
export function recordSpark(date, xp = 15) {
  if (state.sparks[date]?.done) return 0;
  state.sparks[date] = { done: true, at: Date.now() };
  addXp(xp, { touch: true, silent: true });
  save();
  emit();
  return xp;
}

export function sparkStreakCount() {
  return Object.values(state.sparks).filter((s) => s.done).length;
}

export function resetAll() {
  state = fresh();
  save();
  emit();
}

export function exportState() { return JSON.parse(JSON.stringify(state)); }
