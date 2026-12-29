/**
 * Procedural linear-algebra families used by the Auto Quiz “Linear Algebra”
 * topic alongside the two adapted aux generators (det 2×2 & eigen trace sum).
 */
import {
  numericQuestion, frac, fracNum, approx,
} from './core.js';

const TOPIC = 'linearalgebra';

function clean(list, answer) {
  const out = [];
  for (const m of list) {
    if (!m || !Number.isFinite(m.value) || !m.reason) continue;
    if (approx(m.value, answer, 1e-7)) continue;
    if (out.some((x) => approx(x.value, m.value, 1e-7))) continue;
    out.push(m);
  }
  return out;
}

const P = (n) => (n < 0 ? `(${n})` : `${n}`);
const fracTex = (f) => (f.d === 1 ? String(f.n).replace('-', '−') : `${f.n < 0 ? '−' : ''}\\frac{${Math.abs(f.n)}}{${f.d}}`);
const fracDisplay = (f) => (f.d === 1 ? String(f.n).replace('-', '−') : `$${fracTex(f)}$`);
const texFrac = fracTex;

function mat2Tex(a, b, c, d) {
  return `\\begin{pmatrix}${a}&${b}\\\\${c}&${d}\\end{pmatrix}`;
}

// ---------------------------------------------------------------------------
// 3×3 determinant
// ---------------------------------------------------------------------------
function laDet3(rng, level) {
  let a, b, c, d, e, f, g, h, i;
  do {
    const lim = level >= 3 ? 5 : 3;
    a = rng.nonzero(-lim, lim); b = rng.nonzero(-lim, lim); c = rng.nonzero(-lim, lim);
    d = rng.nonzero(-lim, lim); e = rng.nonzero(-lim, lim); f = rng.nonzero(-lim, lim);
    g = rng.nonzero(-lim, lim); h = rng.nonzero(-lim, lim); i = rng.nonzero(-lim, lim);
  } while (
    Math.abs(a * (e * i - f * h) + b * (d * i - f * g) + c * (d * h - e * g)) < 2 ||
    (a === 0 && d === 0 && g === 0)
  );
  const minor1 = e * i - f * h;
  const minor2 = d * i - f * g;
  const minor3 = d * h - e * g;
  const answer = a * minor1 - b * minor2 + c * minor3;
  const wrongSign = a * minor1 + b * minor2 + c * minor3;
  const forgotCofactor = a * minor1 + b * minor2 - c * minor3;
  const mat = `\\begin{pmatrix}${a}&${b}&${c}\\\\${d}&${e}&${f}\\\\${g}&${h}&${i}\\end{pmatrix}`;
  return numericQuestion({
    topic: TOPIC, subtopic: 'la-det-3x3', title: 'Determinant of a 3×3 matrix', difficulty: level,
    prompt: `Compute $\\det ${mat}$.`,
    answer, answerDisplay: String(answer),
    hints: [
      'Expand along the first row: $\\det A = a(ei-fh) - b(di-fg) + c(dh-eg)$.',
      `The three 2×2 minors are $ei-fh=${minor1}$, $di-fg=${minor2}$, and $dh-eg=${minor3}$.`,
      `Substitute the first row $(${a}, ${b}, ${c})$ with alternating signs $+,-,+$.`,
    ],
    solution: `Expanding along the first row: $\\det A = ${P(a)}((${P(e)}\\cdot ${P(i)}) - (${P(f)}\\cdot ${P(h)})) - ${P(b)}((${P(d)}\\cdot ${P(i)}) - (${P(f)}\\cdot ${P(g)})) + ${P(c)}((${P(d)}\\cdot ${P(h)}) - (${P(e)}\\cdot ${P(g)})) = ${P(a)}(${minor1}) - ${P(b)}(${minor2}) + ${P(c)}(${minor3}) = ${answer}$.`,
    explain: 'Cofactor expansion along the first row with signs +, −, +.',
    mistakes: clean([
      { value: wrongSign, tag: 'all-plus cofactor signs', reason: 'The cofactor signs alternate +, −, + along the first row; the middle term is subtracted.' },
      { value: forgotCofactor, tag: 'sign error on the third term', reason: 'The third term $c(dh-eg)$ has a + sign in the first-row expansion.' },
      { value: a * minor1, tag: 'kept only the first term', reason: 'A 3×3 determinant has three cofactor terms along the first row, not just the first.' },
    ], answer),
    concept: { label: '3×3 determinant', formula: 'det A = a(ei−fh) − b(di−fg) + c(dh−eg)' },
  });
}

// ---------------------------------------------------------------------------
// Entry of a 2×2 inverse
// ---------------------------------------------------------------------------
function laInverseEntry(rng, level) {
  let a, b, c, d, det;
  const lim = level >= 3 ? 4 : 3;
  // Prefer nonzero matrices where the requested entry reduces to an integer.
  for (let attempt = 0; attempt < 80; attempt++) {
    a = rng.nonzero(-lim, lim); b = rng.nonzero(-lim, lim);
    c = rng.nonzero(-lim, lim); d = rng.nonzero(-lim, lim);
    det = a * d - b * c;
    if (det === 0) continue;
    if (attempt < 60 && ![d, a, -b, -c].some((num) => num % det === 0)) continue;
    break;
  }
  if (!det) {
    a = 1; b = 1; c = 1; d = 2; det = 1;
  }
  const cells = [
    { key: '(1,1)', num: d, label: 'top-left' },
    { key: '(2,2)', num: a, label: 'bottom-right' },
    { key: '(1,2)', num: -b, label: 'top-right' },
    { key: '(2,1)', num: -c, label: 'bottom-left' },
  ];
  const integerCells = cells.filter((x) => x.num % det === 0);
  const cell = integerCells.length && rng.chance(0.85) ? rng.pick(integerCells) : rng.pick(cells);
  const f = frac(cell.num, det);
  const answer = fracNum(f);
  const noDiv = fracNum(frac(cell.num, 1));
  const signFlip = fracNum(frac(-cell.num, det));
  const otherDiag = fracNum(frac(cell.key === '(1,1)' || cell.key === '(2,2)' ? (cell.num === d ? a : d) : -cell.num, det));
  return numericQuestion({
    topic: TOPIC, subtopic: 'la-inverse-entry', title: 'Entry of a matrix inverse', difficulty: level,
    prompt: `For $A = ${mat2Tex(a, b, c, d)}$, find the ${cell.label} entry (row/column ${cell.key}) of $A^{-1}$.`,
    answer, answerDisplay: fracDisplay(f),
    hints: [
      'For $A=\\begin{pmatrix}a&b\\\\c&d\\end{pmatrix}$ with determinant $\\Delta=ad-bc$: $A^{-1}=\\frac1\\Delta\\begin{pmatrix}d&-b\\\\-c&a\\end{pmatrix}$.',
      `Here $\\Delta = (${a})(${d})-(${b})(${c}) = ${det}$.`,
      `The raw entry at ${cell.key} before dividing is $${cell.num}$.`,
    ],
    solution: `$\\Delta = ad-bc = (${a})(${d})-(${b})(${c}) = ${det}$. The adjugate is $\\begin{pmatrix}${d}&${-b}\\\\${-c}&${a}\\end{pmatrix}$, so the ${cell.label} entry of $A^{-1}$ is $\\frac{${cell.num}}{${det}} = ${texFrac(f)}$.`,
    explain: 'Swap the diagonal entries, negate the off-diagonal entries, then divide by det A.',
    mistakes: clean([
      { value: noDiv, tag: 'forgot to divide by det A', reason: `You used the adjugate entry $${cell.num}$ without dividing by $\\det A = ${det}$.` },
      { value: signFlip, tag: 'sign slip in the adjugate', reason: `The inverse formula is $\\frac1\\Delta\\begin{pmatrix}d&-b\\\\-c&a\\end{pmatrix}$; the ${cell.label} entry works out to $${cell.num}/${det}$.` },
      { value: otherDiag, tag: 'used the wrong diagonal entry', reason: `For $\\Delta=${det}$, the adjugate entry at ${cell.key} is $${cell.num}$; check the swap/negation pattern.` },
    ], answer),
    concept: { label: '2×2 inverse', formula: 'A⁻¹ = (1/det A) · [[d, −b], [−c, a]]' },
  });
}

// ---------------------------------------------------------------------------
// Sum of reciprocal eigenvalues
// ---------------------------------------------------------------------------
function laReciprocalEigen(rng, level) {
  let a, b, c, d, T, D;
  const lim = level >= 3 ? 4 : 3;
  const wantZero = rng.chance(0.25);
  for (let attempt = 0; attempt < 80; attempt++) {
    a = rng.nonzero(-lim, lim);
    b = rng.nonzero(-lim, lim);
    c = rng.nonzero(-lim, lim);
    d = wantZero ? -a : rng.nonzero(-lim, lim);
    T = a + d;
    D = a * d - b * c;
    if (D === 0) continue;
    if (wantZero) break;
    if (T === 0) continue;
    // Prefer a clean integer answer (or zero) while keeping every entry nonzero.
    if (attempt < 55 && T % D !== 0) continue;
    break;
  }
  if (!D || (!wantZero && T === 0)) {
    a = 2; b = 1; c = 1; d = 1; T = 3; D = 1;
  }
  const f = frac(T, D);
  const answer = fracNum(f);
  const flipped = T === 0 ? D : fracNum(frac(D, T));
  const justT = fracNum(frac(T, 1));
  const product = fracNum(frac(D, 1));
  return numericQuestion({
    topic: TOPIC, subtopic: 'la-eigen-reciprocal', title: 'Reciprocal eigenvalue sum', difficulty: level,
    prompt: `For $A = ${mat2Tex(a, b, c, d)}$ with eigenvalues $\\lambda_1,\\lambda_2$, compute $\\dfrac{1}{\\lambda_1} + \\dfrac{1}{\\lambda_2}$.`,
    answer, answerDisplay: fracDisplay(f),
    hints: [
      'Vieta for eigenvalues: $\\lambda_1+\\lambda_2=\\operatorname{tr}A$ and $\\lambda_1\\lambda_2=\\det A$.',
      'Combine the fractions: $\\dfrac{1}{\\lambda_1}+\\dfrac{1}{\\lambda_2}=\\dfrac{\\lambda_1+\\lambda_2}{\\lambda_1\\lambda_2}$.',
      `Here the trace is $${T}$ and the determinant is $${D}$.`,
    ],
    solution: `$\\operatorname{tr}A = ${a}+(${d}) = ${T}$ and $\\det A = (${a})(${d})-(${b})(${c}) = ${D}$. Since $\\lambda_1+\\lambda_2=${T}$ and $\\lambda_1\\lambda_2=${D}$, $\\frac1{\\lambda_1}+\\frac1{\\lambda_2} = \\frac{\\lambda_1+\\lambda_2}{\\lambda_1\\lambda_2} = \\frac{${T}}{${D}} = ${texFrac(f)}$.`,
    explain: 'Use sum = trace and product = determinant: reciprocal sum = trace / determinant.',
    mistakes: clean([
      { value: flipped, tag: 'inverted the ratio', reason: `The reciprocal sum is (sum)/(product) = trace/det = ${T}/${D}, not det/trace.` },
      { value: justT, tag: 'forgot to divide by det A', reason: `That is $\\lambda_1+\\lambda_2=${T}$; the product of eigenvalues ${D} must divide it.` },
      { value: product, tag: 'gave the determinant', reason: `det A = ${D} is the product λ1λ2, not the reciprocal sum.` },
    ], answer),
    concept: { label: 'Eigenvalue Vieta', formula: 'λ₁+λ₂ = tr A; λ₁λ₂ = det A; 1/λ₁+1/λ₂ = tr A / det A' },
  });
}

// ---------------------------------------------------------------------------
// Matrix–vector product component
// ---------------------------------------------------------------------------
function laMatVec(rng, level) {
  const lim = level >= 3 ? 4 : 3;
  let a, b, c, d, x, y;
  do {
    a = rng.nonzero(-lim, lim); b = rng.nonzero(-lim, lim); c = rng.nonzero(-lim, lim); d = rng.nonzero(-lim, lim);
    x = rng.nonzero(-lim, lim); y = rng.nonzero(-lim, lim);
    // Sometimes make the queried component cancel to 0.
    if (rng.chance(0.22)) {
      if ((a * x) % b === 0) y = -(a * x) / b;
      else if ((c * x) % d === 0) y = -(c * x) / d;
    }
  } while ((x === 0 && y === 0) || (a === 0 && b === 0 && c === 0 && d === 0));
  const which = rng.chance(0.5) ? 1 : 2;
  const first = a * x + b * y;
  const second = c * x + d * y;
  const answer = which === 1 ? first : second;
  return numericQuestion({
    topic: TOPIC, subtopic: 'la-matvec', title: 'Matrix–vector product', difficulty: level,
    prompt: `Compute the ${which === 1 ? 'first' : 'second'} component of $A\\mathbf{v}$, where $A = ${mat2Tex(a, b, c, d)}$ and $\\mathbf{v} = \\begin{pmatrix}${x}\\\\${y}\\end{pmatrix}$.`,
    answer, answerDisplay: String(answer),
    hints: [
      'Multiply rows of A by the column vector: $(A\\mathbf{v})_i = (\\text{row } i)\\cdot\\mathbf{v}$.',
      `The ${which === 1 ? 'first' : 'second'} row is $(${which === 1 ? `${a}, ${b}` : `${c}, ${d}`})$.`,
      `Dot it with $(${x}, ${y})$: $${which === 1 ? `${a}(${x}) + ${b}(${y})` : `${c}(${x}) + ${d}(${y})`}$.`,
    ],
    solution: `The ${which === 1 ? 'first' : 'second'} component is $(${which === 1 ? `${a}, ${b}` : `${c}, ${d}`})\\cdot(${x}, ${y}) = ${which === 1 ? `${a}(${x}) + ${b}(${y})` : `${c}(${x}) + ${d}(${y})`} = ${answer}$.`,
    explain: 'Each output component is the dot product of a row of A with the input vector.',
    mistakes: clean([
      { value: which === 1 ? c * x + d * y : a * x + b * y, tag: 'used the other row', reason: 'The first component comes from the first row and the second from the second row; do not swap them.' },
      { value: (which === 1 ? a : c) * y + (which === 1 ? b : d) * x, tag: 'multiplied columns by the wrong components', reason: 'Dot the row with (x, y) in matching order: first entry times x plus second entry times y.' },
      { value: -(which === 1 ? first * x : second * y), tag: 'multiplied by an extra component', reason: 'A matrix–vector product already combines x and y; do not multiply by x or y again.' },
    ], answer),
    concept: { label: 'Matrix–vector product', formula: '(Av)ᵢ = (row i of A) · v' },
  });
}

// ---------------------------------------------------------------------------
// Solve a 2×2 linear system (one component)
// ---------------------------------------------------------------------------
function laSystem2(rng, level) {
  let a, b, c, d, x0, y0, det;
  do {
    const lim = level >= 3 ? 4 : 3;
    a = rng.nonzero(-lim, lim); b = rng.nonzero(-lim, lim);
    c = rng.nonzero(-lim, lim); d = rng.nonzero(-lim, lim);
    det = a * d - b * c;
    x0 = rng.int(-4, 4); y0 = rng.int(-4, 4);
  } while (det === 0 || (x0 === 0 && y0 === 0));
  const e = a * x0 + b * y0;
  const f = c * x0 + d * y0;
  const askX = rng.chance(0.5);
  const answer = askX ? x0 : y0;
  const wrongNumerator = askX
    ? fracNum(frac(b * f - e * d, det)) // sign-flipped Cramer numerator
    : fracNum(frac(e * c - a * f, det));
  const otherVar = askX ? y0 : x0;
  const forgotDet = askX ? e * d - b * f : a * f - e * c;
  const line1 = `${a === 1 ? '' : a === -1 ? '-' : a}x ${b < 0 ? `- ${Math.abs(b)}` : `+ ${b}`}y = ${e}`;
  const line2 = `${c === 1 ? '' : c === -1 ? '-' : c}x ${d < 0 ? `- ${Math.abs(d)}` : `+ ${d}`}y = ${f}`;
  return numericQuestion({
    topic: TOPIC, subtopic: 'la-system-2x2', title: 'Solve a 2×2 linear system', difficulty: level,
    prompt: `Solve the system $\\begin{cases}${line1}\\\\${line2}\\end{cases}$ and find $${askX ? 'x' : 'y'}$.`,
    answer, answerDisplay: String(answer),
    hints: [
      'Eliminate one variable, or use Cramer’s rule: $\\Delta = ad-bc$, $x = \\frac{ed-bf}{\\Delta}$, $y = \\frac{af-ec}{\\Delta}$.',
      `Here $\\Delta = (${a})(${d})-(${b})(${c}) = ${det}$.`,
      askX
        ? `Then $x = \\frac{(${e})(${d}) - (${b})(${f})}{${det}}$.`
        : `Then $y = \\frac{(${a})(${f}) - (${e})(${c})}{${det}}$.`,
    ],
    solution: `The determinant is $\\Delta = (${a})(${d}) - (${b})(${c}) = ${det}$. Cramer’s rule gives $x = \\frac{ed-bf}{\\Delta} = ${x0}$ and $y = \\frac{af-ec}{\\Delta} = ${y0}$. Therefore $${askX ? 'x' : 'y'} = ${answer}$.`,
    explain: 'Elimination or Cramer’s rule solves a 2×2 system with nonzero determinant uniquely.',
    mistakes: clean([
      { value: wrongNumerator, tag: 'sign error in Cramer’s numerator', reason: `Check the determinant expansion: $x = (ed-bf)/\\Delta$ and $y = (af-ec)/\\Delta$, with $\\Delta=${det}$.` },
      { value: otherVar, tag: 'gave the other variable', reason: `The system has $x=${x0}$ and $y=${y0}$; the question asks for $${askX ? 'x' : 'y'}$.` },
      { value: forgotDet, tag: 'forgot to divide by the determinant', reason: `You evaluated the Cramer numerator $${forgotDet}$ but forgot to divide by $\\Delta = ${det}$.` },
    ], answer),
    concept: { label: 'Cramer’s rule', formula: 'x = (ed−bf)/Δ, y = (af−ec)/Δ, Δ = ad−bc' },
  });
}

export const LINEAR_ALGEBRA_GENERATORS = [
  { id: 'la-det-3x3', gen: laDet3 },
  { id: 'la-inverse-entry', gen: laInverseEntry },
  { id: 'la-eigen-reciprocal', gen: laReciprocalEigen },
  { id: 'la-matvec', gen: laMatVec },
  { id: 'la-system-2x2', gen: laSystem2 },
];
