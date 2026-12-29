/**
 * Shared answer-entry helpers:
 *  - QWERTY field hotkeys assigned in visual layout order (Q/W/E/R/T/...,
 *    plus the digit row 1/2/3/... as aliases), avoiding H so H can always hint.
 *  - Smart auto-check: only fail once the initial symbols actually rule out
 *    the correct answer; a prefix of the answer (or an unfinished token such
 *    as "-" / "1/" / "0.") keeps waiting.
 *  - Empty fields are treated as 0 when checking/grading.
 */
import { parseNumericAnswer, questionAnswerCorrect } from './core.js';

/** Up to 16 answer fields (4×4 matrices); intentionally excludes H (hint). */
export const FIELD_KEYS = 'QWERTYUIOPASDFGZ';
export const FIELD_DIGIT_KEYS = '1234567890';

export function fieldKeyFor(index) {
  return FIELD_KEYS[index] || '?';
}

export function fieldKeyLabel(index) {
  const key = fieldKeyFor(index);
  if (index < FIELD_DIGIT_KEYS.length) return `${key}/${FIELD_DIGIT_KEYS[index]}`;
  return key;
}

/** Map a pressed key to its field index, or -1. Supports QWERTY row and digits. */
export function fieldIndexForKey(key) {
  if (!key || key.length !== 1) return -1;
  const upper = key.toUpperCase();
  const letterIdx = FIELD_KEYS.indexOf(upper);
  if (letterIdx >= 0) return letterIdx;
  const digitIdx = FIELD_DIGIT_KEYS.indexOf(key);
  return digitIdx;
}

export function normalizeNumericText(raw) {
  return String(raw ?? '').trim().replace(/[−–—]/g, '-').replace(/\s+/g, '');
}

/** Turn a display string (possibly fenced / LaTeX fraction / unicode minus) into plain numeric candidates. */
export function displayCandidates(display) {
  const out = [];
  if (display == null) return out;
  let s = String(display).trim();
  if (!s) return out;
  s = s.replace(/\\(?:d|t)?frac\s*\{([^{}]+)\}\s*\{([^{}]+)\}/g, '($1)/($2)');
  s = s.replace(/\\(?:left|right)/g, '');
  s = s.replace(/\\(?:,|;|!|quad|qquad)/g, '');
  s = s.replace(/\\text\s*\{([^{}]*)\}/g, '$1');
  s = s.replace(/\$/g, '').replace(/\\\(|\\\)/g, '');
  s = s.replace(/[−–—]/g, '-').replace(/\s+/g, '');
  s = s.replace(/^=+/, '');
  s = s.replace(/\(([^()]+)\)/g, '$1');
  if (/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:\/[+-]?(?:\d+(?:\.\d*)?|\.\d+))?$/.test(s)) out.push(s);
  return out;
}

/** All accepted string forms for a numeric answer (used for prefix checks). */
export function answerCandidates(value, display = null) {
  const set = new Set();
  const add = (s) => {
    const t = normalizeNumericText(s).replace(/^=+/, '');
    if (!t) return;
    set.add(t);
    if (t.startsWith('+')) set.add(t.slice(1));
  };
  for (const s of displayCandidates(display)) add(s);
  if (typeof value === 'number' && Number.isFinite(value)) {
    add(String(value));
    // Friendly fraction forms for simple terminating/non-terminating values are
    // covered by the display string (e.g. 3/4); plain decimal covers the rest.
  }
  return [...set];
}

/**
 * Classify raw text against candidate answer strings:
 *   'empty' | 'exact' | 'prefix' (could still become a candidate) | 'wrong'.
 */
export function answerPrefixState(raw, candidates) {
  const t = normalizeNumericText(raw);
  if (!t) return 'empty';
  const forms = new Set(candidates);
  for (const c of candidates) {
    if (!c.startsWith('-') && !c.startsWith('+')) forms.add(`+${c}`);
  }
  if (forms.has(t)) return 'exact';
  if ([...forms].some((c) => c.length > t.length && c.startsWith(t))) return 'prefix';
  if (t.startsWith('+') && candidates.includes(t.slice(1))) return 'exact';
  if (/[+\-./]$/.test(t)) return 'prefix';
  return 'wrong';
}

/**
 * Smart auto-check state for a single numeric input:
 *   'empty'   — nothing to check yet
 *   'pending' — current text is still a plausible prefix of the correct answer
 *   'ready'   — either numerically correct or initial symbols already rule out the answer
 */
export function autoCheckState(question, raw) {
  const t = normalizeNumericText(raw);
  if (!t) return 'empty';
  const parsed = parseNumericAnswer(t);
  if (parsed != null && questionAnswerCorrect(question, { parsed })) return 'ready';
  const cands = answerCandidates(question.answer, question.answerDisplay);
  const state = answerPrefixState(t, cands);
  if (parsed == null || state === 'prefix') return 'pending';
  return 'ready';
}

/** For multi-field numeric tasks with known expected values. */
export function multiAutoState(rawValues, expectedValues) {
  const raws = rawValues.map(normalizeNumericText);
  const hasAny = raws.some(Boolean);
  if (!hasAny) return { state: 'empty', values: raws.map(() => '0') };
  let allDone = true;
  for (let i = 0; i < expectedValues.length; i++) {
    const exp = Number(expectedValues[i]);
    const r = raws[i] || '';
    if (!r) {
      // Empty fields mean 0: complete only when the expected value is 0.
      if (!(Number.isFinite(exp) && exp === 0)) {
        allDone = false;
        continue;
      }
      continue;
    }
    const parsed = parseNumericAnswer(r);
    if (parsed != null && Number.isFinite(exp) && Math.abs(parsed - exp) <= 1e-6) continue;
    const state = answerPrefixState(r, [String(exp)]);
    if (parsed == null || state === 'prefix') {
      allDone = false;
      continue;
    }
    // Parsed valid number that is not equal to the expected value: if every
    // other field is complete this is a genuine miss, otherwise keep waiting
    // for the other cells first.
  }
  if (!allDone) return { state: 'pending', values: raws.map((v) => v || '0') };
  return { state: 'ready', values: raws.map((v) => v || '0') };
}

/** Expected integer values encoded by a blitz task's answer_prefixes, if present. */
export function expectedFromPrefixes(prefixes) {
  if (!Array.isArray(prefixes) || !prefixes.length) return null;
  const out = [];
  for (const list of prefixes) {
    if (!Array.isArray(list) || !list.length) return null;
    const last = normalizeNumericText(list[list.length - 1]);
    const n = parseNumericAnswer(last);
    if (n == null || !Number.isFinite(n)) return null;
    out.push(n);
  }
  return out;
}
