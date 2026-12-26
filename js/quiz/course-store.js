/**
 * Local Calculus-course progress: per-unit practice mastery, unit-test bests,
 * final-exam results and timestamped history. Persisted separately from the
 * main XP store (which receives every solved question via recordAnswer).
 */
const KEY = 'lattice.course.v1';

function fresh() {
  return {
    units: {},
    final: { bestPct: 0, passed: false, attempts: 0, last: null },
    deepLessons: {},
    history: [],
  };
}

function storage() {
  try {
    if (typeof localStorage !== 'undefined') return localStorage;
  } catch { /* ignore */ }
  return null;
}

let state = null;

function load() {
  const freshState = fresh();
  const ls = storage();
  if (!ls) return freshState;
  try {
    const raw = ls.getItem(KEY);
    if (!raw) return freshState;
    const parsed = JSON.parse(raw);
    return {
      ...freshState,
      ...parsed,
      units: parsed.units || {},
      final: { ...freshState.final, ...(parsed.final || {}) },
      deepLessons: parsed.deepLessons || {},
      history: Array.isArray(parsed.history) ? parsed.history : [],
    };
  } catch {
    return freshState;
  }
}

function ensure() {
  if (!state) state = load();
  return state;
}

function save() {
  const ls = storage();
  if (!ls) return;
  try { ls.setItem(KEY, JSON.stringify(ensure())); } catch { /* ignore */ }
}

function ensureUnit(unitId) {
  const s = ensure();
  if (!s.units[unitId]) {
    s.units[unitId] = {
      solved: 0,
      firstTry: 0,
      attempts: 0,
      subtopics: {},
      bestTestPct: 0,
      testPassed: false,
      testAttempts: 0,
      lastTest: null,
      lastPractice: null,
    };
  }
  return s.units[unitId];
}

function ensureSub(u, subtopic) {
  if (!u.subtopics[subtopic]) {
    u.subtopics[subtopic] = { seen: 0, firstTry: 0, misses: 0 };
  }
  return u.subtopics[subtopic];
}

export function getCourseState() {
  return ensure();
}

export function getUnitStats(unitId) {
  const s = ensure();
  return s.units[unitId] || {
    solved: 0, firstTry: 0, attempts: 0, subtopics: {},
    bestTestPct: 0, testPassed: false, testAttempts: 0, lastTest: null, lastPractice: null,
  };
}

export function recordPractice(unitId, question, { firstTry = false, attempts = 0 } = {}) {
  const s = ensure();
  const u = ensureUnit(unitId);
  u.solved += 1;
  if (firstTry) u.firstTry += 1;
  u.attempts += Math.max(0, attempts);
  const sub = ensureSub(u, question.subtopic || question.generatorId || 'general');
  sub.seen += 1;
  if (firstTry) sub.firstTry += 1;
  if (attempts > 0) sub.misses += attempts;
  u.lastPractice = new Date().toISOString();
  save();
  return u;
}

export function recordUnitTest(unitId, result) {
  const s = ensure();
  const u = ensureUnit(unitId);
  const pct = Math.round((result.firstTryCount / Math.max(1, result.total)) * 100);
  u.testAttempts += 1;
  u.lastTest = {
    date: new Date().toISOString(),
    pct,
    firstTryCount: result.firstTryCount,
    total: result.total,
    passed: pct >= 70,
    timeSecs: result.timeSecs,
  };
  if (pct > u.bestTestPct) u.bestTestPct = pct;
  if (pct >= 70) u.testPassed = true;
  for (const r of result.results || []) {
    if (!r.question) continue;
    const sub = ensureSub(u, r.question.subtopic || r.question.generatorId || 'general');
    sub.seen += 1;
    if (r.firstTry) sub.firstTry += 1;
    if (r.attempts > 0) sub.misses += r.attempts;
  }
  s.history.unshift({ kind: 'unit-test', unitId, pct, passed: pct >= 70, at: new Date().toISOString() });
  s.history = s.history.slice(0, 60);
  save();
  return { pct, passed: pct >= 70, stats: u };
}

export function recordFinalExam(result) {
  const s = ensure();
  const pct = Math.round((result.firstTryCount / Math.max(1, result.total)) * 100);
  s.final.attempts += 1;
  s.final.bestPct = Math.max(s.final.bestPct || 0, pct);
  if (pct >= 70) s.final.passed = true;
  s.final.last = {
    date: new Date().toISOString(),
    pct,
    firstTryCount: result.firstTryCount,
    total: result.total,
    timeSecs: result.timeSecs,
  };
  s.history.unshift({ kind: 'final', pct, passed: pct >= 70, at: new Date().toISOString() });
  s.history = s.history.slice(0, 60);
  save();
  return { pct, passed: pct >= 70 };
}

export function resetCourseProgress() {
  state = fresh();
  save();
  const ls = storage();
  if (ls) {
    try { ls.removeItem(KEY); } catch { /* ignore */ }
  }
}

/**
 * Per-unit mastery summary for hub cards.
 */
export function unitMastery(unitId, generatorCount = 1) {
  const u = getUnitStats(unitId);
  const tested = Boolean(u.testPassed);
  const practicePct = Math.min(100, Math.round(((u.firstTry || 0) / Math.max(6, generatorCount)) * 100));
  const pct = tested ? 100 : Math.min(95, Math.round(practicePct * 0.75 + (u.bestTestPct || 0) * 0.25));
  const weak = Object.entries(u.subtopics || {})
    .filter(([, st]) => st.misses > 0 && st.firstTry / Math.max(1, st.seen) < 0.7)
    .sort((a, b) => (a[1].firstTry / Math.max(1, a[1].seen)) - (b[1].firstTry / Math.max(1, b[1].seen)))
    .map(([id]) => id);
  return {
    pct, tested, practiced: (u.solved || 0) > 0 || (u.testAttempts || 0) > 0,
    solved: u.solved || 0, firstTry: u.firstTry || 0,
    bestTestPct: u.bestTestPct || 0, testPassed: tested,
    testAttempts: u.testAttempts || 0, weak,
    lastTest: u.lastTest, lastPractice: u.lastPractice,
  };
}

export function courseCompletion(unitIds, deepIds = []) {
  const s = ensure();
  const unitsPassed = unitIds.filter((id) => Boolean(s.units[id]?.testPassed)).length;
  const deep = deepLessonProgress(deepIds);
  return {
    unitsPassed,
    totalUnits: unitIds.length,
    finalPassed: Boolean(s.final?.passed),
    complete: unitsPassed === unitIds.length && Boolean(s.final?.passed),
    finalBestPct: s.final?.bestPct || 0,
    deepDone: deep.done,
    deepTotal: deep.total,
  };
}

/** Deep-dive lesson progress (the 18-lesson library). */
export function getDeepLessonState(id) {
  const s = ensure();
  return s.deepLessons?.[id] || { completed: false, lastOpened: null };
}

export function openDeepLesson(id) {
  const s = ensure();
  if (!s.deepLessons) s.deepLessons = {};
  const e = s.deepLessons[id] || { completed: false, lastOpened: null };
  e.lastOpened = new Date().toISOString();
  s.deepLessons[id] = e;
  save();
  return e;
}

export function setDeepLessonComplete(id, completed = true) {
  const s = ensure();
  if (!s.deepLessons) s.deepLessons = {};
  const e = s.deepLessons[id] || { completed: false, lastOpened: null };
  e.completed = Boolean(completed);
  e.completedAt = completed ? new Date().toISOString() : null;
  s.deepLessons[id] = e;
  save();
  return e;
}

export function toggleDeepLessonComplete(id) {
  return setDeepLessonComplete(id, !getDeepLessonState(id).completed);
}

export function deepLessonProgress(ids = []) {
  const s = ensure();
  const doneIds = ids.filter((id) => Boolean(s.deepLessons?.[id]?.completed));
  return {
    done: doneIds.length,
    total: ids.length,
    pct: ids.length ? Math.round((doneIds.length / ids.length) * 100) : 0,
    doneIds,
  };
}
