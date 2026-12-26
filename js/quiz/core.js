/**
 * Procedural quiz core: seeded RNG, exact-ish helpers, question builders and
 * mistake diagnosis. Everything is zero-dependency and client-side.
 */

export function hashSeed(input) {
  if (typeof input === 'number' && Number.isFinite(input)) return (input >>> 0) || 0x9e3779b9;
  const s = String(input ?? 'lattice');
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return (h >>> 0) || 0x9e3779b9;
}

/** Deterministic mulberry32 RNG with convenience helpers. */
export function createRng(seed) {
  let a = hashSeed(seed);
  const rng = {
    next() {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    },
    int(lo, hi) { return lo + Math.floor(rng.next() * (hi - lo + 1)); },
    pick(arr) { return arr[Math.floor(rng.next() * arr.length)]; },
    chance(p) { return rng.next() < p; },
    shuffle(arr) {
      const out = [...arr];
      for (let i = out.length - 1; i > 0; i--) {
        const j = Math.floor(rng.next() * (i + 1));
        [out[i], out[j]] = [out[j], out[i]];
      }
      return out;
    },
    sample(arr, k) { return rng.shuffle(arr).slice(0, Math.min(k, arr.length)); },
    sign() { return rng.chance(0.5) ? 1 : -1; },
    nonzero(lo, hi) { let v = 0; while (v === 0) v = rng.int(lo, hi); return v; },
    fork(tag) { return createRng((hashSeed(tag) ^ Math.floor(rng.next() * 0xffffffff)) >>> 0); },
  };
  return rng;
}

export function gcd(a, b) {
  a = Math.abs(Math.round(a)); b = Math.abs(Math.round(b));
  while (b) [a, b] = [b, a % b];
  return a;
}
export function lcm(a, b) { return Math.abs(a * b) / (gcd(a, b) || 1); }

export function primeFactors(n) {
  const out = [];
  let x = Math.abs(Math.round(n));
  for (let p = 2; p * p <= x; p++) {
    while (x % p === 0) { out.push(p); x /= p; }
  }
  if (x > 1) out.push(x);
  return out;
}
export function factorMap(n) {
  const m = new Map();
  for (const p of primeFactors(n)) m.set(p, (m.get(p) || 0) + 1);
  return m;
}
export function factorString(n) {
  return [...factorMap(n).entries()].map(([p, e]) => (e === 1 ? `${p}` : `${p}${sup(e)}`)).join(' · ');
}
export function divisors(n) {
  const out = [];
  for (let d = 1; d * d <= n; d++) {
    if (n % d === 0) { out.push(d); if (d * d !== n) out.push(n / d); }
  }
  return out.sort((a, b) => a - b);
}
export function divisorCount(n) {
  let c = 1;
  for (const e of factorMap(n).values()) c *= e + 1;
  return c;
}
export function totient(n) {
  let result = n;
  for (const p of new Set(primeFactors(n))) result = (result / p) * (p - 1);
  return Math.round(result);
}
export function modPow(base, exp, mod) {
  let b = ((base % mod) + mod) % mod;
  let e = exp;
  let r = 1;
  while (e > 0) {
    if (e & 1) r = (r * b) % mod;
    b = (b * b) % mod;
    e = Math.floor(e / 2);
  }
  return r;
}

export function frac(n, d = 1) {
  if (d === 0) throw new Error('zero denominator');
  let nn = Math.round(n), dd = Math.round(d);
  if (dd < 0) { nn = -nn; dd = -dd; }
  const g = gcd(nn, dd) || 1;
  return { n: nn / g, d: dd / g };
}
export function fracAdd(a, b) { return frac(a.n * b.d + b.n * a.d, a.d * b.d); }
export function fracSub(a, b) { return frac(a.n * b.d - b.n * a.d, a.d * b.d); }
export function fracMul(a, b) { return frac(a.n * b.n, a.d * b.d); }
export function fracDiv(a, b) { return frac(a.n * b.d, a.d * b.n); }
export function fracNum(a) { return a.n / a.d; }
export function fracStr(a) { return a.d === 1 ? String(a.n) : `${a.n}/${a.d}`; }
export function fracHTML(a) { return a.d === 1 ? String(a.n) : `<span class="qfrac"><span>${a.n}</span><span>${a.d}</span></span>`; }

const SUP = { 0: '⁰', 1: '¹', 2: '²', 3: '³', 4: '⁴', 5: '⁵', 6: '⁶', 7: '⁷', 8: '⁸', 9: '⁹', '-': '⁻', '+': '⁺' };
const SUB = { 0: '₀', 1: '₁', 2: '₂', 3: '₃', 4: '₄', 5: '₅', 6: '₆', 7: '₇', 8: '₈', 9: '₉', '-': '₋', '+': '₊' };
export function sup(n) { return String(n).split('').map((c) => SUP[c] || c).join(''); }
export function sub(n) { return String(n).split('').map((c) => SUB[c] || c).join(''); }
export function um(n) { return n < 0 ? `−${Math.abs(n)}` : String(n); }
export function signed(n, first = false) {
  if (first) return um(n);
  return n < 0 ? ` − ${Math.abs(n)}` : ` + ${n}`;
}
/** Polynomial like 3x² − 2x + 5 from coefficients highest→lowest; omit zero terms. */
export function polyHTML(coeffs, varName = 'x', { leadingSign = false } = {}) {
  const deg = coeffs.length - 1;
  let out = '';
  coeffs.forEach((c, i) => {
    if (c === 0) return;
    const power = deg - i;
    const abs = Math.abs(c);
    const v = power === 0 ? '' : power === 1 ? varName : `${varName}${sup(power)}`;
    const body = power === 0 ? String(abs) : v && abs === 1 ? v : `${abs}${v}`;
    if (!out) out = (c < 0 ? '−' : (leadingSign && false ? '−' : '')) + body;
    else out += c < 0 ? ` − ${body}` : ` + ${body}`;
  });
  return out || '0';
}
/** Linear factor like (x − 3) from root r. */
export function factorHTML(r, varName = 'x') {
  if (r === 0) return varName;
  return r > 0 ? `(${varName} − ${r})` : `(${varName} + ${Math.abs(r)})`;
}
/** Pretty number: integer or simple fraction. */
export function fmtNum(v, digits = 3) {
  if (Number.isInteger(v)) return um(v);
  const rounded = Number(v.toFixed(digits));
  return um(rounded);
}
export function fmtFracOrNum(f) {
  if (f.d === 1) return um(f.n);
  return `${f.n < 0 ? '−' : ''}${fracStr({ n: Math.abs(f.n), d: f.d })}`;
}
export function approx(a, b, tol = 1e-6) {
  if (!Number.isFinite(a) || !Number.isFinite(b)) return false;
  return Math.abs(a - b) <= tol * Math.max(1, Math.abs(a), Math.abs(b));
}

/** Parse student numeric input: integers, decimals, fractions, unicode minus. */
export function parseNumericAnswer(raw) {
  if (raw == null) return null;
  let s = String(raw).trim().replace(/[−–—]/g, '-').replace(/,/g, '').replace(/\s+/g, '');
  if (!s) return null;
  if (s.startsWith('=')) s = s.slice(1);
  if (/^[+-]?\d+(\.\d+)?\/[+-]?\d+(\.\d+)?$/.test(s)) {
    const [a, b] = s.split('/');
    const num = Number(a), den = Number(b);
    if (!Number.isFinite(num) || !Number.isFinite(den) || den === 0) return null;
    return num / den;
  }
  if (/^[+-]?(\d+(\.\d*)?|\.\d+)$/.test(s)) {
    const v = Number(s);
    return Number.isFinite(v) ? v : null;
  }
  return null;
}

export function numericQuestion({
  topic = 'calculus', unit = null, subtopic = '', title = '', prompt = '', answer,
  answerDisplay = null, difficulty = 2, hints = [], solution = '', explain = '',
  mistakes = [], diagnose = null, concept = null, meta = null, tolerance = 1e-6,
}) {
  const q = {
    type: 'numeric', tolerance,
    topic, unit, subtopic, title, prompt, answer, difficulty,
    answerDisplay: answerDisplay ?? fmtNum(answer),
    hints: hints.filter(Boolean),
    solution, explain: explain || solution,
    mistakes: mistakes.filter((m) => m && Number.isFinite(m.value) && m.reason),
    concept,
    meta,
    _diagnose: diagnose,
  };
  return q;
}

export function choiceQuestion({
  topic = 'calculus', unit = null, subtopic = '', title = '', prompt = '', rng,
  options = [], difficulty = 2, hints = [], solution = '', explain = '', concept = null, meta = null,
}) {
  // options: [{ html, correct, reason }]
  const marked = options.map((o, i) => ({ ...o, _i: i, correct: Boolean(o.correct) }));
  const correctOpt = marked.find((o) => o.correct);
  if (!correctOpt) throw new Error(`choiceQuestion "${title}" has no correct option`);
  const correctReason = correctOpt.reason || 'That is the correct choice.';
  const shuffled = rng ? rng.shuffle(marked) : marked;
  const correctIndex = shuffled.findIndex((o) => o.correct);
  const choices = shuffled.map((o) => ({
    html: o.html ?? escLite(o.text ?? ''),
    source: o.source ?? o.text ?? o.html ?? '',
    reason: o.correct ? correctReason : (o.reason || 'That option does not match the condition.'),
  }));
  return {
    type: 'choice',
    topic, unit, subtopic, title, prompt, difficulty,
    options: choices,
    correctIndex,
    correctReason,
    answerDisplay: choices[correctIndex].html,
    hints: hints.filter(Boolean),
    solution, explain: explain || solution,
    concept, meta,
  };
}

export function escLite(s) {
  return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

/** Per-choice + per-value mistake diagnosis. Returns null when no specific match. */
export function diagnoseMistake(question, { raw = '', parsed = null, chosenIndex = null } = {}) {
  if (question.type === 'choice') {
    if (chosenIndex == null || chosenIndex === question.correctIndex) return null;
    const opt = question.options?.[chosenIndex];
    return opt ? { title: 'That trap has a name', reason: opt.reason, specific: true } : null;
  }
  if (QUESTION_PARSE_CHECK(parsed)) {
    for (const m of question.mistakes || []) {
      if (approx(parsed, m.value, 1e-5)) {
        return {
          title: m.tag ? `Looks like: ${m.tag}` : 'Close — specific slip spotted',
          reason: m.reason,
          hint: m.hint || null,
          specific: true,
        };
      }
    }
    if (typeof question._diagnose === 'function') {
      const reason = question._diagnose(parsed, raw);
      if (reason) return { title: 'Close — specific slip spotted', reason, specific: true };
    }
  }
  return null;
}
function QUESTION_PARSE_CHECK(parsed) { return parsed !== null && parsed !== undefined && Number.isFinite(parsed); }

export function questionAnswerCorrect(question, { parsed = null, chosenIndex = null } = {}) {
  if (question.type === 'choice') return chosenIndex === question.correctIndex;
  if (!Number.isFinite(parsed)) return false;
  if (typeof question.accept === 'function') return question.accept(parsed);
  return approx(parsed, question.answer, question.tolerance ?? 1e-6);
}

export function questionSeededId(prefix, rng) {
  return `${prefix}-${Math.floor(rng.next() * 0xffffffff).toString(36)}`;
}
