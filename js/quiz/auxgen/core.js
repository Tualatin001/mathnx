/* MathNX procedural drill core — deterministic RNG, task constructors,
 * numeric/choice grading and mistake-specific diagnosis. Zero dependencies.
 */

export function makeRng(seed = Date.now()) {
  let s = (Number(seed) >>> 0) || 0x9e3779b9;
  // Mulberry32 — tiny, fast, reproducible.
  return function next() {
    s = (s + 0x6D2B79F5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export const randInt = (rng, lo, hi) => lo + Math.floor(rng() * (hi - lo + 1));
export const pick = (rng, arr) => arr[Math.floor(rng() * arr.length)];
export function shuffle(rng, arr) {
  const a = [...arr];
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(rng() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}

export function gcd(a, b) {
  a = Math.abs(a); b = Math.abs(b);
  while (b) [a, b] = [b, a % b];
  return a || 1;
}
export function lcm(a, b) { return Math.abs(a * b) / gcd(a, b); }

export function powMod(base, exp, mod) {
  let result = 1 % mod;
  let b = ((base % mod) + mod) % mod;
  let e = exp;
  while (e > 0) {
    if (e & 1) result = (result * b) % mod;
    b = (b * b) % mod;
    e = Math.floor(e / 2);
  }
  return result;
}

/** Reduce a rational and return {n, d}. */
export function reduceFrac(n, d) {
  if (d < 0) { n = -n; d = -d; }
  const g = gcd(n, d);
  return { n: n / g, d: d / g };
}
export function fracStr(n, d) {
  const f = reduceFrac(n, d);
  if (f.d === 1) return String(f.n);
  return `${f.n}/${f.d}`;
}
export function fracTex(n, d) {
  const f = reduceFrac(n, d);
  if (f.d === 1) return String(f.n);
  return f.n < 0 ? `-\\frac{${-f.n}}{${f.d}}` : `\\frac{${f.n}}{${f.d}}`;
}
export function fmtNum(v, digits = 4) {
  if (!Number.isFinite(v)) return '—';
  const r = Number(v.toFixed(digits));
  return String(Object.is(r, -0) ? 0 : r);
}
/** Signed coefficient term for compact polynomial TeX. */
export function termTex(coef, varPart, first = false) {
  if (coef === 0) return '';
  const abs = Math.abs(coef);
  const mag = varPart ? (abs === 1 ? varPart : `${abs}${varPart}`) : String(abs);
  if (first) return (coef < 0 ? '-' : '') + mag;
  return (coef < 0 ? ' - ' : ' + ') + mag;
}
export function polyTex(coeffs, variable = 'x') {
  // coeffs from highest degree to constant
  const deg = coeffs.length - 1;
  let out = '';
  let first = true;
  coeffs.forEach((c, i) => {
    if (!c) return;
    const power = deg - i;
    const varPart = power === 0 ? '' : power === 1 ? variable : `${variable}^${power}`;
    out += termTex(c, varPart, first);
    first = false;
  });
  return out || '0';
}

export function parseNumeric(raw) {
  let t = String(raw ?? '').trim();
  if (!t) return null;
  t = t.replace(/[−–—]/g, '-').replace(/[,\s]/g, '').replace(/÷/g, '/');
  if (t.startsWith('(') && t.endsWith(')')) t = t.slice(1, -1);
  if (t.includes('/')) {
    const parts = t.split('/');
    if (parts.length !== 2) return null;
    const a = Number(parts[0]), b = Number(parts[1]);
    if (!Number.isFinite(a) || !Number.isFinite(b) || b === 0) return null;
    return a / b;
  }
  const v = Number(t);
  return Number.isFinite(v) ? v : null;
}

export function numericTask(spec) {
  const task = {
    type: 'numeric',
    fields: [{ label: spec.fieldLabel || 'answer', placeholder: spec.placeholder || '' }],
    tolerance: 1e-5,
    difficulty: 'core',
    level: 1,
    hints: [],
    mistakes: [],
    optionFeedback: [],
    ...spec,
    answer: Number(spec.answer),
    display: spec.display ?? String(spec.answer),
  };
  task.answerText = task.display;
  return task;
}

export function choiceTask(spec) {
  const task = {
    type: 'choice',
    difficulty: 'core',
    level: 1,
    hints: [],
    mistakes: [],
    ...spec,
    options: [...spec.options],
    correctIndex: spec.correctIndex,
  };
  if (task.correctIndex < 0 || task.correctIndex >= task.options.length) {
    throw new Error(`choiceTask ${spec.generator || ''}: invalid correctIndex`);
  }
  if (!task.display) task.display = task.options[task.correctIndex];
  return task;
}

/** Add a numeric mistake only if it is distinct from the answer and from other entries. */
export function addMistake(task, value, label, feedback, hint) {
  if (!Number.isFinite(value)) return;
  const eps = Math.max(1e-4, Math.abs(task.answer) * 1e-4, (task.tolerance || 0) * 1.5);
  if (Math.abs(value - task.answer) <= eps) return;
  if ((task.mistakes || []).some((m) => Math.abs((m.value ?? NaN) - value) <= eps)) return;
  task.mistakes = task.mistakes || [];
  task.mistakes.push({ value, label, feedback, hint });
}

/** Add a choice distractor explanation by option index. */
export function addOptionMistake(task, optionIndex, label, feedback, hint) {
  if (optionIndex === task.correctIndex) return;
  task.mistakes = task.mistakes || [];
  task.mistakes.push({ option: optionIndex, label, feedback, hint });
}

function parseChoiceAnswer(task, raw) {
  const t = String(raw ?? '').trim();
  if (!t) return -1;
  const up = t.toUpperCase();
  if (up.length === 1 && up >= 'A' && up <= 'Z') {
    const idx = up.charCodeAt(0) - 65;
    return idx < task.options.length ? idx : -1;
  }
  if (/^\d+$/.test(up)) {
    const n = Number(up);
    if (n >= 1 && n <= task.options.length) return n - 1;
    return -1;
  }
  const exact = task.options.findIndex((o) => o.trim().toLowerCase() === t.toLowerCase());
  return exact;
}

/**
 * Grade a generated or curated task.
 * Returns { correct, value, chosenIndex, feedback, hint, label, expected }.
 */
export function gradeTask(task, raw) {
  if (task.type === 'choice') {
    const idx = parseChoiceAnswer(task, raw);
    const correct = idx === task.correctIndex;
    const mistake = !correct && idx >= 0 ? (task.mistakes || []).find((m) => m.option === idx) : null;
    const optionFeedback = task.optionFeedback || [];
    const generic = !correct
      ? (optionFeedback[idx] || (typeof optionFeedback[task.correctIndex] === 'string' ? optionFeedback[task.correctIndex] : ''))
      : '';
    return {
      correct,
      chosenIndex: idx,
      value: null,
      expected: task.options[task.correctIndex],
      feedback: correct ? (task.insight || 'Correct.') : (mistake?.feedback || generic || 'Not quite — compare each option with the rule.'),
      hint: correct ? '' : (mistake?.hint || (task.hints && task.hints[task.hints.length - 1]) || ''),
      label: mistake?.label || '',
    };
  }
  const expected = Number(task.answer);
  const tolerance = task.tolerance ?? 1e-5;
  const value = typeof raw === 'number' ? raw : parseNumeric(raw);
  const correct = value !== null && Math.abs(value - expected) <= tolerance;
  if (correct) {
    return {
      correct: true, value, chosenIndex: null, expected: task.display ?? String(expected),
      feedback: task.insight || 'Correct.', hint: '', label: '',
    };
  }
  let mistake = null;
  if (value !== null) {
    let best = Infinity;
    for (const m of task.mistakes || []) {
      if (!Number.isFinite(m.value)) continue;
      const tol = Math.max(0.0015, Math.abs(m.value) * 0.01, tolerance * 2);
      const d = Math.abs(value - m.value);
      if (d <= tol && d < best) { best = d; mistake = m; }
    }
  }
  return {
    correct: false, value, chosenIndex: null, expected: task.display ?? String(expected),
    feedback: mistake?.feedback || 'Not quite. Re-read the setup and try the staged hint before the worked solution.',
    hint: mistake?.hint || (task.hints && task.hints[0]) || '',
    label: mistake?.label || 'not yet',
  };
}

/** Convenience: answer in canonical user-input form for numeric tasks. */
export function canonicalAnswer(task) {
  if (task.type === 'choice') return String.fromCharCode(65 + task.correctIndex);
  const v = Number(task.answer);
  if (Number.isInteger(v)) return String(v);
  // If the display looks like a fraction, return that fraction; else a precise decimal.
  const m = String(task.display || '').match(/^-?\d+\/\d+/);
  if (m) return m[0];
  return String(Number(v.toFixed(8)));
}
