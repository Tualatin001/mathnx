/**
 * Procedural Calculus practice course: 7 units, 40+ generator families,
 * question-specific hints and mistake diagnosis. TeX fields are rendered by
 * the shared TeX-subset renderer in the runner/views.
 */
import {
  frac, fracAdd, fracSub, fracMul, fracDiv, fracNum, fracStr, approx,
  um, sup, fmtNum, numericQuestion, choiceQuestion,
} from './core.js';
import { CALC_UNIT_LESSON_ENHANCEMENTS } from './calc_lessons.js';

// ---------------------------------------------------------------------------
// Local math / TeX helpers
// ---------------------------------------------------------------------------
const texNumWrap = (n) => (n < 0 ? `(${n})` : `${n}`);
const texFrac = (f) => (f.d === 1 ? `${f.n}` : (f.n < 0 ? `-\\frac{${-f.n}}{${f.d}}` : `\\frac{${f.n}}{${f.d}}`));
const ansFrac = (f) => (f.d === 1 ? String(f.n) : `$${texFrac(f)}$`);
const lin = (r, v = 'x') => (r === 0 ? v : r > 0 ? `${v} - ${r}` : `${v} + ${-r}`);
const linP = (r, v = 'x') => (r === 0 ? v : r > 0 ? `(${v} - ${r})` : `(${v} + ${-r})`);
const texSigned = (n) => (n < 0 ? ` - ${Math.abs(n)}` : ` + ${n}`);
const kx = (k, v = 'x') => (k === 1 ? v : k === -1 ? `-${v}` : `${k}${v}`);

function texPoly(coeffs, v = 'x') {
  const deg = coeffs.length - 1;
  let out = '';
  coeffs.forEach((c, i) => {
    c = Math.round(c);
    if (c === 0) return;
    const p = deg - i;
    const abs = Math.abs(c);
    const body = p === 0 ? `${abs}` : p === 1 ? (abs === 1 ? v : `${abs}${v}`) : (abs === 1 ? `${v}^{${p}}` : `${abs}${v}^{${p}}`);
    if (!out) out = (c < 0 ? '-' : '') + body;
    else out += c < 0 ? ` - ${body}` : ` + ${body}`;
  });
  return out || '0';
}

function cleanMistakes(list, answer) {
  const out = [];
  for (const m of list) {
    if (!m || !Number.isFinite(m.value)) continue;
    if (approx(m.value, answer, 1e-7)) continue;
    if (out.some((x) => approx(x.value, m.value, 1e-7))) continue;
    out.push(m);
  }
  return out;
}

// ===========================================================================
// Course metadata + lessons
// ===========================================================================
export const CALC_UNITS = [
  {
    id: 'limits', n: 1, title: 'Limits & Continuity', icon: 'target', color: '#3B63F6',
    blurb: 'Replace “plug it in” with structure: cancel indeterminacies, tame infinity and use standard limits.',
    lesson: {
      intro: 'A limit describes where a function is heading, not necessarily where it is defined. The whole game is to rewrite the expression so the behaviour at the point becomes visible.',
      bigIdeas: [
        'If direct substitution gives a finite number, that is the limit. If it gives 0/0, factor, conjugate or use a known limit.',
        'For x → ±∞, divide by the highest power of x, or compare the degrees of numerator and denominator.',
        'Continuity at a means the limit exists and equals the function value f(a).',
      ],
      formulas: [
        '$\\lim_{x \\to 0} \\frac{\\sin(kx)}{x} = k$',
        '$\\lim_{x \\to 0} \\frac{1 - \\cos(kx)}{x^2} = \\frac{k^2}{2}$',
        '$\\lim_{x \\to 0} \\frac{e^{kx} - 1}{x} = k$  and  $\\lim_{x \\to 0} \\frac{\\ln(1+kx)}{x} = k$',
        'For polynomials of the same degree, $\\lim_{x \\to \\infty} \\frac{a x^n + \\dots}{b x^n + \\dots} = \\frac{a}{b}$',
      ],
      example: {
        title: 'Factor an indeterminate form',
        steps: [
          '$\\lim_{x \\to 3} \\frac{x^2 - 5x + 6}{x - 3}$ gives $\\frac{0}{0}$.',
          'Factor the numerator: $x^2 - 5x + 6 = (x - 3)(x - 2)$.',
          'Cancel $x - 3$ (valid because $x \\ne 3$ inside the limit) and substitute: $3 - 2 = 1$.',
        ],
      },
      pitfalls: [
        'Writing “= 0/0” as an answer. 0/0 is indeterminate, not a value.',
        'Forgetting that $x \\to a$ means $x \\ne a$, so cancelling $x - a$ is legal.',
        'In $\\lim_{x\\to 0} \\frac{\\sin(kx)}{x}$, the inner derivative k is the answer — not 1.',
      ],
    },
  },
  {
    id: 'derivatives', n: 2, title: 'Derivatives & Rules', icon: 'function', color: '#7A54E8',
    blurb: 'Power, product, quotient, chain, exponentials, logs, trig and implicit differentiation — everywhere at once.',
    lesson: {
      intro: 'A derivative measures instantaneous rate of change. Most problems are a matter of recognizing the structure (product? quotient? composition?) and applying one rule carefully.',
      bigIdeas: [
        'Every differentiation rule reduces a complicated function to simpler pieces — name the outermost structure first.',
        'The chain rule multiplies by the derivative of the inside: $(f(g(x)))\' = f\'(g(x))g\'(x)$.',
        'For implicit curves, differentiate both sides in x and treat y as y(x); then solve for dy/dx.',
      ],
      formulas: [
        '$\\frac{d}{dx}(x^n) = n x^{n-1}$ &nbsp;·&nbsp; $(uv)\' = u\'v + uv\'$ &nbsp;·&nbsp; $\\left(\\frac{u}{v}\\right)\' = \\frac{u\'v - uv\'}{v^2}$',
        '$\\frac{d}{dx} e^{kx} = k e^{kx}$ &nbsp;·&nbsp; $\\frac{d}{dx}\\ln(kx+b) = \\frac{k}{kx+b}$',
        '$\\frac{d}{dx}\\sin(kx) = k\\cos(kx)$ &nbsp;·&nbsp; $\\frac{d}{dx}\\cos(kx) = -k\\sin(kx)$',
        'Circle $x^2+y^2=R^2$: &nbsp; $\\frac{dy}{dx} = -\\frac{x}{y}$',
      ],
      example: {
        title: 'Quotient rule with a specific point',
        steps: [
          'For $f(x) = \\frac{2x+1}{x-3}$, write $u=2x+1$, $v=x-3$.',
          '$u\'v - uv\' = 2(x-3) - (2x+1)(1) = 2x - 6 - 2x - 1 = -7$.',
          'So $f\'(x) = \\frac{-7}{(x-3)^2}$; at $x=4$ this is $-7$.',
        ],
      },
      pitfalls: [
        '$(uv)\' \\ne u\'v\'$ and $\\left(\\frac{u}{v}\\right)\' \\ne \\frac{u\'}{v\'}$.',
        'Forgetting the inner derivative in a chain-rule problem.',
        'In implicit problems, forgetting that the derivative of $y^2$ is $2y\\,y\'$.',
      ],
    },
  },
  {
    id: 'applications', n: 3, title: 'Applications of Derivatives', icon: 'orbit', color: '#E29212',
    blurb: 'Tangent and normal lines, extrema, optimization, related rates and motion — derivatives put to work.',
    lesson: {
      intro: 'Applications problems are translation problems: turn the words into a function or a rate equation, then differentiate.',
      bigIdeas: [
        'The derivative at a point is the slope of the tangent line; the normal line is perpendicular to it.',
        'Optimization: write the quantity as a function of one variable on its domain, solve f\'(x) = 0 and justify the extremum.',
        'Related rates: differentiate a relationship with respect to time t, then substitute the instantaneous values.',
      ],
      formulas: [
        'Tangent slope $m = f\'(x_0)$ &nbsp;·&nbsp; normal slope $= -\\frac{1}{m}$',
        'Position → velocity → acceleration: $v(t)=s\'(t)$, $a(t)=s\'\'(t)$',
        'Circle area: $\\frac{dA}{dt} = 2\\pi r \\frac{dr}{dt}$ &nbsp;·&nbsp; square area: $\\frac{dA}{dt} = 2s\\frac{ds}{dt}$',
        'MVT: there is c with $f\'(c) = \\frac{f(b)-f(a)}{b-a}$',
      ],
      example: {
        title: 'Maximum product with fixed sum',
        steps: [
          'Two positive numbers have sum $S$. Let one be $x$; the other is $S-x$.',
          'Maximize $P(x) = x(S-x) = Sx - x^2$.',
          '$P\'(x) = S - 2x = 0$ gives $x = S/2$, so both numbers are equal and $P_{\\max} = S^2/4$.',
        ],
      },
      pitfalls: [
        'Using the function value instead of the derivative for a slope.',
        'Forgetting the negative sign in the normal slope.',
        'In related rates, substituting the numbers before differentiating.',
      ],
    },
  },
  {
    id: 'integrals', n: 4, title: 'Integrals', icon: 'shapes', color: '#0E9E7B',
    blurb: 'Antiderivatives, the Fundamental Theorem, u-substitution and area — adding up infinitely many small pieces.',
    lesson: {
      intro: 'A definite integral measures signed accumulation. The Fundamental Theorem turns the problem into finding an antiderivative and evaluating it at the two endpoints.',
      bigIdeas: [
        'Always check whether a substitution simplifies the integrand: if you see an inside function and its derivative, use u-substitution.',
        'Change the limits when you substitute, or substitute back before evaluating.',
        'Area between curves = $\\int (\\text{top} - \\text{bottom})\\,dx$ between consecutive intersections.',
      ],
      formulas: [
        '$\\int_a^b f(x)\\,dx = F(b) - F(a)$ where $F\' = f$',
        '$\\int (x^n)\\,dx = \\frac{x^{n+1}}{n+1} + C$ for $n \\ne -1$',
        'u-substitution: $du = g\'(x)\\,dx$ &nbsp;·&nbsp; $\\int_a^b f(g(x))g\'(x)\\,dx = \\int_{g(a)}^{g(b)} f(u)\\,du$',
        'Average value on $[a,b]$: $\\frac{1}{b-a}\\int_a^b f(x)\\,dx$',
      ],
      example: {
        title: 'Definite integral of a polynomial',
        steps: [
          '$\\int_1^2 (3x^2 + 2x)\\,dx$: an antiderivative is $x^3 + x^2$.',
          'Evaluate at the upper limit: $2^3 + 2^2 = 12$.',
          'Evaluate at the lower limit: $1 + 1 = 2$. Subtract: $12 - 2 = 10$.',
        ],
      },
      pitfalls: [
        'Forgetting to subtract F(a) when evaluating a definite integral.',
        'Dropping the 1/2 from $du$ in a u-substitution like $u = x^2 + c$.',
        'Forgetting that $\\int x^{-1}\\,dx = \\ln|x|$, not a power of x.',
      ],
    },
  },
  {
    id: 'techniques', n: 5, title: 'Techniques & Applications of Integration', icon: 'layers', color: '#D9532B',
    blurb: 'Integration by parts, trig integrals, partial fractions, volumes of revolution, improper integrals and arc length.',
    lesson: {
      intro: 'When a basic substitution does not work, recognize the pattern: a product of unlike types suggests integration by parts, a rational function suggests partial fractions, a squared curve in a volume suggests the disk method.',
      bigIdeas: [
        'Integration by parts: $\\int u\\,dv = uv - \\int v\\,du$. Choose u to differentiate (LIATE helps) and dv to integrate.',
        'For rational functions with distinct linear factors, cover-up gives the partial-fraction constants instantly.',
        'Disk method: rotating $y=f(x)$ about the x-axis gives $V = \\pi\\int_a^b f(x)^2\\,dx$.',
      ],
      formulas: [
        '$\\int \\ln x\\,dx = x\\ln x - x + C$ &nbsp;·&nbsp; $\\int x e^x\\,dx = (x-1)e^x + C$',
        '$\\sin x\\cos x = \\frac{1}{2}\\sin 2x$ &nbsp;·&nbsp; $\\sin^2 x = \\frac{1-\\cos 2x}{2}$',
        'Improper integral: $\\int_1^\\infty \\frac{dx}{x^p} = \\frac{1}{p-1}$ for $p>1$',
        'Arc length: $L = \\int_a^b \\sqrt{1 + (f\'(x))^2}\\,dx$',
      ],
      example: {
        title: 'Integration by parts that evaluates cleanly',
        steps: [
          'For $\\int_0^1 k x e^x\\,dx$, choose $u=x$, $dv=e^x dx$, so $du=dx$, $v=e^x$.',
          'Then $\\int x e^x dx = x e^x - \\int e^x dx = (x-1)e^x$.',
          'Evaluate: $(1-1)e - (0-1)e^0 = 0 - (-1) = 1$. Multiply by k: the answer is k.',
        ],
      },
      pitfalls: [
        'Choosing u and dv the wrong way round in integration by parts.',
        'Forgetting the factor from the derivative of the inside in trig integrals.',
        'Forgetting that $\\sin^2 x$ averaged over a full half-period is 1/2, not 1.',
      ],
    },
  },
  {
    id: 'series', n: 6, title: 'Sequences & Series', icon: 'spark', color: '#0D9FBD',
    blurb: 'Geometric and telescoping sums, convergence tests, radius of convergence and Maclaurin coefficients.',
    lesson: {
      intro: 'A series is a limit of partial sums. For a few special families (geometric, telescoping, p-series, known power series) we can compute the sum or coefficients exactly.',
      bigIdeas: [
        'Geometric series converge only when $|r|<1$, and then $\\sum_{n=0}^\\infty ar^n = \\frac{a}{1-r}$.',
        'Telescoping series collapse after partial fractions; only the first surviving term and the tail limit remain.',
        'A power series $\\sum c_n x^n$ has radius of convergence R: it converges for $|x|<R$ and diverges for $|x|>R$.',
      ],
      formulas: [
        '$\\sum_{n=0}^{m} ar^n = \\frac{a(r^{m+1}-1)}{r-1}$ &nbsp;·&nbsp; $\\sum_{n=0}^{\\infty} ar^n = \\frac{a}{1-r}$ for $|r|<1$',
        '$e^{kx} = \\sum_{n=0}^{\\infty} \\frac{k^n}{n!}x^n$ &nbsp;·&nbsp; $\\sin(kx) = kx - \\frac{k^3x^3}{3!} + \\cdots$',
        '$\\cos(kx) = 1 - \\frac{k^2x^2}{2!} + \\frac{k^4x^4}{4!} - \\cdots$',
        'p-series $\\sum \\frac{1}{n^p}$ converges iff $p>1$',
      ],
      example: {
        title: 'Telescoping sum',
        steps: [
          '$\\sum_{n=1}^\\infty \\frac{1}{n(n+1)}$: partial fractions give $\\frac{1}{n} - \\frac{1}{n+1}$.',
          'The partial sum up to N is $1 - \\frac{1}{N+1}$.',
          'As $N\\to\\infty$, the tail vanishes, so the sum is 1.',
        ],
      },
      pitfalls: [
        'Using the geometric sum formula for |r| ≥ 1.',
        'Mixing up the radius R with its reciprocal when the series is Σ(kx)^n vs Σ(x/c)^n.',
        'Dropping the factorial or the alternating sign in a Maclaurin coefficient.',
      ],
    },
  },
  {
    id: 'odes', n: 7, title: 'Differential Equations & Parametric/Polar', icon: 'orbit', color: '#C0266D',
    blurb: 'Separable equations, exponential growth, parametric derivatives and polar area — calculus in motion.',
    lesson: {
      intro: 'Differential equations describe how a quantity changes; separable ones can be solved by integrating both sides. Parametric and polar curves extend differentiation and integration beyond y = f(x).',
      bigIdeas: [
        'Separable equation $dy/dx = g(x)h(y)$: separate the variables, integrate both sides, then use the initial condition.',
        'Exponential growth/decay: $dy/dt = ky$ gives $y(t) = y(0)e^{kt}$; doubling time T satisfies $e^{kT}=2$.',
        'For parametric curves, $\\frac{dy}{dx} = \\frac{dy/dt}{dx/dt}$ and polar area is $\\frac{1}{2}\\int r(\\theta)^2\\,d\\theta$.',
      ],
      formulas: [
        '$\\frac{dy}{dx} = g(x)h(y) \\Rightarrow \\int \\frac{dy}{h(y)} = \\int g(x)\\,dx$',
        '$y(t) = y_0 e^{kt}$; doubling time $T = \\frac{\\ln 2}{k}$',
        'Parametric: $\\frac{dy}{dx} = \\frac{dy/dt}{dx/dt}$',
        'Polar area: $A = \\frac{1}{2}\\int_\\alpha^\\beta r(\\theta)^2\\,d\\theta$',
      ],
      example: {
        title: 'Separable initial-value problem',
        steps: [
          'Solve $\\frac{dy}{dx} = 4x$ with $y(1) = 3$.',
          'Integrate: $y = 2x^2 + C$. Use $y(1)=3$: $3 = 2 + C$, so $C=1$.',
          'Thus $y(2) = 2(4) + 1 = 9$.',
        ],
      },
      pitfalls: [
        'Forgetting the constant of integration before applying the initial condition.',
        'In parametric derivatives, dividing dx/dt by dy/dt instead of the other way round.',
        'In polar area, forgetting the 1/2 or the correct angular interval.',
      ],
    },
  },
];

// Deep-dive lesson enhancements from the aux/newversion course pack.
for (const unit of CALC_UNITS) {
  const extra = CALC_UNIT_LESSON_ENHANCEMENTS[unit.id];
  if (extra) unit.lesson = { ...unit.lesson, ...extra };
}

export const CALC_FINAL = {
  id: 'final', title: 'Calculus Comprehensive Final', blurb: 'A timed mixed paper drawing from all seven units. 16 procedural questions; 70%+ marks the course complete.',
  minutes: 40,
};

// ===========================================================================
// Unit 1 — Limits & Continuity
// ===========================================================================
function limFactor(rng, level) {
  const s = rng.nonzero(level >= 3 ? -5 : -4, level >= 3 ? 5 : 4);
  let r = rng.nonzero(-6, 6);
  while (r === s) r = rng.nonzero(-6, 6);
  const a = level >= 2 ? rng.int(2, 3) : 1;
  const b = -a * (r + s), c = a * r * s;
  const num = texPoly([a, b, c]);
  const answer = a * (s - r);
  return numericQuestion({
    subtopic: 'lim-factor', title: 'Cancel an indeterminate factor', difficulty: level,
    prompt: `Evaluate $\\lim_{x \\to ${s}} \\frac{${num}}{${lin(s)}}$.`,
    answer, answerDisplay: String(answer),
    hints: [
      `Substituting $x=${s}$ gives $0/0$ — an indeterminate form, not the limit. Factor the numerator: since $x=${s}$ is a root, one factor is $${lin(s)}$.`,
      `Write the numerator as $${a === 1 ? '' : a}${linP(s)}${linP(r)}$, cancel the common factor $${lin(s)}$, then substitute $x=${s}$ into what remains.`,
    ],
    solution: `Factor: $${num} = ${a === 1 ? '' : a}${linP(s)}${linP(r)}$. For $x \\ne ${s}$ we cancel $${lin(s)}$ and get $${a === 1 ? '' : a}${linP(r)}$, whose value at $x=${s}$ is $${a === 1 ? '' : a}(${s} - (${r})) = ${answer}$.`,
    explain: `The numerator factors as ${a === 1 ? '' : a}${linP(s)}${linP(r)}; cancel ${lin(s)} and substitute x = ${s}.`,
    mistakes: cleanMistakes([
      { value: 0, tag: '0/0 accepted', reason: '$0/0$ is indeterminate. Factor and cancel the common factor before substituting.' },
      { value: a * (r - s), tag: 'sign slip', reason: `After cancelling, the remaining factor is $x - (${r})$. At $x = ${s}$ that is $${s} - (${r}) = ${s - r}$, not its negative.` },
      { value: a * (r + s), tag: 'added roots', reason: `Check the sign: the second factor is $x - (${r})$, so at $x=${s}$ the value is $${s} - (${r}) = ${s - r}$.` },
    ], answer),
    concept: { label: 'Factoring out 0/0', formula: '$\\frac{x^2-(r+s)x+rs}{x-s} = x-r$' },
  });
}

function limInfinity(rng, level) {
  const d = rng.int(2, 5), a = rng.nonzero(-6, 6);
  const lead = frac(a, d);
  const zeroCase = level >= 3 && rng.chance(0.38);
  if (zeroCase) {
    const b = rng.int(-5, 5), e = rng.int(-5, 5), f = rng.int(-5, 5);
    const num = texPoly([a, b]), den = texPoly([d, e, f]);
    return numericQuestion({
      subtopic: 'lim-infinity', title: 'Limit at infinity with different degrees', difficulty: level,
      prompt: `Evaluate $\\lim_{x \\to \\infty} \\frac{${num}}{${den}}$.`,
      answer: 0, answerDisplay: '0',
      hints: [
        'The numerator has degree 1 and the denominator has degree 2. Divide every term by the highest power in the denominator, $x^2$.',
        'A bounded numerator over a denominator growing like $x^2$ tends to 0.',
      ],
      solution: `Divide top and bottom by $x^2$: the numerator becomes $\\frac{${a}}{x} + \\frac{${b}}{x^2} \\to 0$, while the denominator becomes $${d} + \\frac{${e}}{x} + \\frac{${f}}{x^2} \\to ${d}$. Hence the limit is $\\frac{0}{${d}} = 0$.`,
      explain: 'Denominator degree > numerator degree ⇒ limit 0.',
      mistakes: cleanMistakes([
        { value: fracNum(frac(a, d)), tag: 'degree ignored', reason: `You took the ratio of leading coefficients, but the degrees are different. The numerator grows like $x$ while the denominator grows like $x^2$, so the ratio tends to 0.` },
        { value: 1, tag: 'assumed equal growth', reason: 'The denominator is degree 2 and the numerator is degree 1 — they do not grow at the same rate.' },
      ], 0),
      concept: { label: 'Degrees at infinity', formula: 'deg num < deg den ⇒ limit 0' },
    });
  }
  const b = rng.int(-5, 5), c = rng.int(-4, 4), e = rng.int(-5, 5), f = rng.int(-4, 4);
  const num = texPoly([a, b, c]), den = texPoly([d, e, f]);
  const ans = fracNum(lead);
  return numericQuestion({
    subtopic: 'lim-infinity', title: 'Limit at infinity', difficulty: level,
    prompt: `Evaluate $\\lim_{x \\to \\infty} \\frac{${num}}{${den}}$.`,
    answer: ans, answerDisplay: ansFrac(lead),
    hints: [
      'Both numerator and denominator are degree 2. Divide every term by $x^2$.',
      `The lower-order terms vanish as $x \\to \\infty$, leaving only the ratio of leading coefficients: $\\frac{${a}}{${d}}$.`,
    ],
    solution: `Divide numerator and denominator by $x^2$: $\\frac{${a} + ${b}/x + ${c}/x^2}{${d} + ${e}/x + ${f}/x^2} \\to \\frac{${a}}{${d}} = ${texFrac(lead)}$.`,
    explain: `Equal degrees: take the ratio of leading coefficients ${a}/${d}.`,
    mistakes: cleanMistakes([
      { value: 0, tag: 'saw infinity', reason: 'Both parts grow without bound, but at the same rate. Divide by $x^2$; the ratio of leading coefficients is the finite limit.' },
      { value: fracNum(frac(d, a)), tag: 'flipped ratio', reason: `Divide leading coefficient by leading coefficient in the right order: numerator over denominator, $${a}/${d}$.` },
      { value: fracNum(frac(a, d)) + 1, tag: 'kept lower terms', reason: 'Terms like $1/x$ vanish as $x \\to \\infty$; only the leading coefficients survive.' },
    ], ans),
    concept: { label: 'Rational limits at infinity', formula: 'same degree ⇒ ratio of leading coefficients' },
  });
}

function limTrigSpecial(rng, level) {
  const k = rng.nonzero(1, 6);
  let m = rng.nonzero(1, 5);
  while (m === k) m = rng.nonzero(1, 5);
  const forms = ['sin-over-x', 'tan-over-x'];
  if (level >= 2) forms.push('one-minus-cos');
  if (level >= 3) forms.push('sin-over-sin');
  const form = rng.pick(forms);
  if (form === 'sin-over-x') {
    return numericQuestion({
      subtopic: 'lim-trig', title: 'Standard sine limit', difficulty: level,
      prompt: `Evaluate $\\lim_{x \\to 0} \\frac{\\sin(${kx(k)})}{x}$.`,
      answer: k, answerDisplay: String(k),
      hints: ['Write the expression as a multiple of the standard limit $\\frac{\\sin u}{u}$ with $u = ' + k + 'x$.', `$\\frac{\\sin(${kx(k)})}{x} = ${k} \\cdot \\frac{\\sin(${kx(k)})}{${kx(k)}}$; now let $x \\to 0$.`],
      solution: `$\\frac{\\sin(${kx(k)})}{x} = ${k}\\cdot\\frac{\\sin(${kx(k)})}{${kx(k)}} \\to ${k}\\cdot 1 = ${k}$.`,
      explain: 'The inner coefficient k comes out as the multiplier.',
      mistakes: cleanMistakes([
        { value: 0, tag: 'treated as sin x / x?', reason: 'The argument is $' + k + 'x$, not $x$. Both numerator and denominator go to 0; the inner derivative leaves a factor of ' + k + '.' },
        { value: fracNum(frac(1, k)), tag: 'divided by k', reason: `Multiply by $\\frac{${k}}{${k}}$ so the sine’s argument matches its denominator: $\\frac{\\sin(${kx(k)})}{${kx(k)}} \\to 1$, leaving a factor of ${k}, not 1/${k}.` },
        { value: 1, tag: 'used sin u/u = 1 blindly', reason: `The standard limit gives 1 only when the denominator matches the argument exactly. Here the argument is $${kx(k)}$, so the extra factor is ${k}.` },
      ], k),
      concept: { label: 'Standard sine limit', formula: '$\\lim_{u \\to 0} \\frac{\\sin(ku)}{u} = k$' },
    });
  }
  if (form === 'tan-over-x') {
    return numericQuestion({
      subtopic: 'lim-trig', title: 'Tangent limit', difficulty: level,
      prompt: `Evaluate $\\lim_{x \\to 0} \\frac{\\tan(${kx(k)})}{x}$.`,
      answer: k, answerDisplay: String(k),
      hints: ['Write $\\tan u = \\frac{\\sin u}{\\cos u}$ and use $\\lim_{u\\to0}\\frac{\\sin u}{u} = 1$.', `Near 0, $\\cos(${kx(k)})\\to 1$, so the limit matches that of $\\frac{\\sin(${kx(k)})}{x}$.`],
      solution: `$\\frac{\\tan(${kx(k)})}{x} = \\frac{\\sin(${kx(k)})}{${kx(k)}}\\cdot ${k}\\cdot \\frac{1}{\\cos(${kx(k)})} \\to 1\\cdot ${k}\\cdot 1 = ${k}$.`,
      explain: 'tan(kx)/x behaves like sin(kx)/x near 0.',
      mistakes: cleanMistakes([
        { value: 1, tag: 'cos ignored?', reason: 'The inner coefficient k matters: tan(kx) ≈ kx for small x, so tan(kx)/x → k.' },
        { value: fracNum(frac(1, k)), tag: 'reciprocal slip', reason: 'tan(kx) ≈ kx (not x/k); dividing by x leaves k.' },
        { value: 0, tag: '0/0', reason: '0/0 is indeterminate; use tan u ≈ u near 0.' },
      ], k),
      concept: { label: 'Small-angle tangent', formula: 'tan(kx) ~ kx as x → 0' },
    });
  }
  if (form === 'sin-over-sin') {
    const f = frac(k, m);
    return numericQuestion({
      subtopic: 'lim-trig', title: 'Ratio of sines', difficulty: level,
      prompt: `Evaluate $\\lim_{x \\to 0} \\frac{\\sin(${kx(k)})}{\\sin(${kx(m)})}$.`,
      answer: fracNum(f), answerDisplay: ansFrac(f),
      hints: ['Multiply numerator and denominator by the matching factors $x/x$ to expose $\\frac{\\sin(ax)}{ax}$ in both.', `$\\frac{\\sin(${kx(k)})}{\\sin(${kx(m)})} = \\frac{\\sin(${kx(k)})/(${kx(k)})}{\\sin(${kx(m)})/(${kx(m)})} \\cdot \\frac{${k}}{${m}}$.`],
      solution: `Rewrite as $\\frac{\\sin(${kx(k)})/(${kx(k)})}{\\sin(${kx(m)})/(${kx(m)})}\\cdot\\frac{${k}}{${m}} \\to 1\\cdot\\frac{${k}}{${m}} = \\frac{${k}}{${m}}$.`,
      explain: `Both sines are ~ kx and ~ mx, so the ratio is ${k}/${m}.`,
      mistakes: cleanMistakes([
        { value: fracNum(frac(m, k)), tag: 'flipped ratio', reason: `Numerator coefficient over denominator coefficient gives $${k}/${m}$, not the reciprocal.` },
        { value: 1, tag: 'assumed same argument', reason: `The arguments differ: sin(${kx(k)}) ≈ ${kx(k)} and sin(${kx(m)}) ≈ ${kx(m)}, so the ratio is ${k}/${m}.` },
        { value: k * m, tag: 'multiplied', reason: 'Multiply the numerator by $m/m$ and the denominator by $k/k$ — equivalently divide the two small-angle coefficients.' },
      ], fracNum(f)),
      concept: { label: 'Sines ratio', formula: 'sin(kx)/sin(mx) → k/m' },
    });
  }
  const f = frac(k * k, 2);
  return numericQuestion({
    subtopic: 'lim-trig', title: 'One minus cosine limit', difficulty: level,
    prompt: `Evaluate $\\lim_{x \\to 0} \\frac{1 - \\cos(${kx(k)})}{x^2}$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: ['Multiply top and bottom by $1 + \\cos(' + k + 'x)$ to create $\\sin^2(' + k + 'x)$ on top.', `Use $1 - \\cos u \\sim \\frac{u^2}{2}$ with $u = ${kx(k)}$.`],
    solution: `$1 - \\cos(${kx(k)}) \\sim \\frac{(${kx(k)})^2}{2} = \\frac{${k * k}}{2}x^2$, so dividing by $x^2$ gives $\\frac{${k * k}}{2}$.`,
    explain: `1 − cos(kx) ≈ (kx)²/2; divide by x².`,
    mistakes: cleanMistakes([
      { value: k * k, tag: 'forgot 1/2', reason: `The Taylor expansion is $1 - \\cos u = \\frac{u^2}{2} - \\cdots$; missing the 1/2 doubles the answer.` },
      { value: fracNum(frac(k, 2)), tag: 'did not square k', reason: `Here $u = ${kx(k)}$, so $u^2 = ${k * k}x^2$; the numerator behaves like $${k * k}/2 \\cdot x^2$.` },
      { value: 0, tag: 'said 0/0', reason: 'The numerator vanishes like $x^2$, exactly the same order as the denominator, giving a nonzero finite limit.' },
    ], fracNum(f)),
    concept: { label: 'Cosine expansion', formula: '1 − cos(kx) ≈ (kx)²/2' },
  });
}

function limExpLog(rng, level) {
  const k = rng.nonzero(1, 6);
  let m = rng.nonzero(1, 5);
  while (m === k) m = rng.nonzero(1, 5);
  const forms = ['exp', 'log'];
  if (level >= 3) forms.push('exp-ratio');
  const form = rng.pick(forms);
  if (form === 'exp') {
    return numericQuestion({
      subtopic: 'lim-exp-log', title: 'Exponential limit', difficulty: level,
      prompt: `Evaluate $\\lim_{x \\to 0} \\frac{e^{${kx(k)}} - 1}{x}$.`,
      answer: k, answerDisplay: String(k),
      hints: ['Compare with the standard limit $\\lim_{u\\to 0}\\frac{e^u-1}{u}=1$.', `Let $u=${kx(k)}$; then $x=u/${k}$ and the expression becomes $${k}\\frac{e^u-1}{u}$.`],
      solution: `Near 0, $e^{${kx(k)}} - 1 \\sim ${kx(k)}$, so the quotient tends to $${k}$.`,
      explain: 'e^(kx) − 1 ≈ kx near 0.',
      mistakes: cleanMistakes([
        { value: 1, tag: 'used e^u − 1 ~ u with u = x', reason: `The exponent is $${kx(k)}$, not $x$. Since $e^{${kx(k)}} - 1 \\sim ${kx(k)}$, the limit is ${k}.` },
        { value: fracNum(frac(1, k)), tag: 'reciprocal slip', reason: `$e^{${kx(k)}} \\approx 1 + ${kx(k)}$; dividing by $x$ leaves ${k}.` },
        { value: 0, tag: '0/0', reason: '0/0 is indeterminate; use the linear approximation of $e^u$.' },
      ], k),
      concept: { label: 'Linearisation of exp', formula: 'e^(kx) − 1 ~ kx' },
    });
  }
  if (form === 'log') {
    return numericQuestion({
      subtopic: 'lim-exp-log', title: 'Logarithmic limit', difficulty: level,
      prompt: `Evaluate $\\lim_{x \\to 0} \\frac{\\ln(1 + ${kx(k)})}{x}$.`,
      answer: k, answerDisplay: String(k),
      hints: ['Use $\\ln(1+u) \\sim u$ as $u \\to 0$.', `Here $u = ${kx(k)}$, so $\\ln(1+${kx(k)}) \\sim ${kx(k)}$.`],
      solution: `Since $\\ln(1+${kx(k)}) = ${kx(k)} + O(x^2)$, dividing by $x$ gives a limit of $${k}$.`,
      explain: 'ln(1 + kx) ≈ kx as x → 0.',
      mistakes: cleanMistakes([
        { value: 1, tag: 'used ln(1+u) ~ u with u = x', reason: `The argument is $1+${kx(k)}$; $\\ln(1+${kx(k)}) \\sim ${kx(k)}$, so the limit is ${k}.` },
        { value: fracNum(frac(1, k)), tag: 'reciprocal slip', reason: `Replace $\\ln(1+${kx(k)})$ by its linear term $${kx(k)}$; divided by $x$ this is ${k}.` },
        { value: 0, tag: '0/0', reason: '0/0 is indeterminate — keep the linear term.' },
      ], k),
      concept: { label: 'Linearisation of log', formula: 'ln(1 + kx) ~ kx' },
    });
  }
  const f = frac(k, m);
  return numericQuestion({
    subtopic: 'lim-exp-log', title: 'Ratio of exponentials', difficulty: level,
    prompt: `Evaluate $\\lim_{x \\to 0} \\frac{e^{${kx(k)}} - 1}{e^{${kx(m)}} - 1}$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: ['Divide numerator and denominator by x and use $\\frac{e^{ax}-1}{x}\\to a$.', `Numerator behaves like $${kx(k)}$, denominator like $${kx(m)}$.`],
    solution: `$\\frac{e^{${kx(k)}}-1}{e^{${kx(m)}}-1} = \\frac{(e^{${kx(k)}}-1)/x}{(e^{${kx(m)}}-1)/x} \\to \\frac{${k}}{${m}}$.`,
    explain: 'Ratio of linear terms kx / mx.',
    mistakes: cleanMistakes([
      { value: fracNum(frac(m, k)), tag: 'flipped ratio', reason: `Numerator linear term is $${kx(k)}$, denominator is $${kx(m)}$; the ratio is $${k}/${m}$.` },
      { value: 1, tag: 'assumed equal exponents', reason: `The scales differ: $${kx(k)}$ versus $${kx(m)}$.` },
      { value: k * m, tag: 'multiplied', reason: 'Divide the two linear coefficients rather than multiplying them.' },
    ], fracNum(f)),
    concept: { label: 'Exponential ratio', formula: '(e^(kx)−1)/(e^(mx)−1) → k/m' },
  });
}

function limSqrt(rng, level) {
  const useInf = level >= 2 && rng.chance(0.45);
  if (useInf) {
    const k = rng.nonzero(1, 8);
    const f = frac(k, 2);
    return numericQuestion({
      subtopic: 'lim-sqrt', title: 'Rationalise at infinity', difficulty: level,
      prompt: `Evaluate $\\lim_{x \\to \\infty} \\left(\\sqrt{x^2 + ${kx(k)}} - x\\right)$.`,
      answer: fracNum(f), answerDisplay: ansFrac(f),
      hints: ['Multiply and divide by the conjugate $\\sqrt{x^2+' + k + 'x} + x$.', 'The numerator becomes $(x^2+' + k + 'x) - x^2 = ' + k + 'x$; the denominator behaves like $2x$ for large x.'],
      solution: `$\\sqrt{x^2+${kx(k)}}-x = \\frac{${kx(k)}}{\\sqrt{x^2+${kx(k)}}+x} = \\frac{${k}}{\\sqrt{1+${k}/x}+1} \\to \\frac{${k}}{2}$.`,
      explain: `Multiplying by the conjugate leaves kx/(2x) = ${k}/2.`,
      mistakes: cleanMistakes([
        { value: k, tag: 'forgot denominator 2x', reason: 'After rationalising, the numerator is ' + k + 'x but the denominator is about 2x, so the limit is ' + k + '/2.' },
        { value: 0, tag: '∞ − ∞ treated as 0', reason: '∞ − ∞ is indeterminate. Rationalising shows the difference behaves like ' + (k / 2) + 'x/x.' },
        { value: fracNum(frac(2, k)), tag: 'flipped', reason: 'Divide the numerator coefficient by 2, not 2 by k.' },
      ], fracNum(f)),
      concept: { label: 'Conjugate at infinity', formula: '√(x²+kx) − x → k/2' },
    });
  }
  const s = rng.int(1, 3);
  const k = rng.nonzero(1, 6);
  const f = frac(k, 2 * s);
  return numericQuestion({
    subtopic: 'lim-sqrt', title: 'Rationalise a radical', difficulty: level,
    prompt: `Evaluate $\\lim_{x \\to 0} \\frac{\\sqrt{${s * s} + ${kx(k)}} - ${s}}{x}$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: ['Multiply numerator and denominator by the conjugate $\\sqrt{' + (s * s) + ' + ' + k + 'x} + ' + s + '$.', `The numerator becomes $(${s * s}+${kx(k)}) - ${s * s} = ${kx(k)}$; the denominator still has a conjugate that tends to $${2 * s}$.`],
    solution: `$\\frac{\\sqrt{${s * s}+${kx(k)}}-${s}}{x}\\cdot\\frac{\\sqrt{${s * s}+${kx(k)}}+${s}}{\\sqrt{${s * s}+${kx(k)}}+${s}} = \\frac{${kx(k)}}{x(\\sqrt{${s * s}+${kx(k)}}+${s})} \\to \\frac{${k}}{${2 * s}}$.`,
    explain: `Conjugate leaves ${k}/(2·${s}).`,
    mistakes: cleanMistakes([
      { value: fracNum(frac(k, s)), tag: 'forgot factor 2', reason: `After rationalising, the denominator is $\\sqrt{${s * s}}+${s} = ${2 * s}$, not ${s}.` },
      { value: 0, tag: '0/0', reason: '0/0 is indeterminate; rationalise before substituting.' },
      { value: -fracNum(f), tag: 'sign flip', reason: 'The conjugate has a plus sign on the bottom; the numerator becomes positive ' + k + 'x.' },
    ], fracNum(f)),
    concept: { label: 'Rationalising', formula: '(√(a+kx)−√a)/x → k/(2√a)' },
  });
}

function limPiecewise(rng, level) {
  const a = rng.nonzero(level >= 3 ? -4 : -3, level >= 3 ? 4 : 3);
  const cubic = level >= 3;
  const k = cubic ? 3 * a * a : 2 * a;
  const poly = cubic ? `x^3${texSigned(-(a * a * a))}` : `x^2 - ${a * a}`;
  return numericQuestion({
    subtopic: 'lim-piecewise', title: 'Make a piecewise function continuous', difficulty: level,
    prompt: `The function $f(x) = \\begin{cases} \\dfrac{${poly}}{${lin(a)}} & x \\ne ${a} \\\\ k & x = ${a} \\end{cases}$ is continuous at $x=${a}$. Find $k$.`,
    answer: k, answerDisplay: String(k),
    hints: [
      `For continuity at $x=${a}$, we need $k = \\lim_{x \\to ${a}} f(x)$. The quotient is $0/0$ at $x=${a}$.`,
      cubic ? `Factor $x^3 - (${a})^3 = (x - (${a}))(x^2 + ${a}x + ${a * a})$; after cancelling, substitute $x=${a}$.` : `Factor $x^2 - (${a})^2 = (x - (${a}))(x + (${a}))$; cancel $${lin(a)}$ and substitute $x=${a}$.`,
    ],
    solution: cubic
      ? `$x^3 - (${a})^3 = ${linP(a)}(x^2 + ${a}x + ${a * a})$; the limit is $${a * a} + ${a * a} + ${a * a} = ${k}$.`
      : `$x^2 - (${a})^2 = ${linP(a)}${linP(-a)}$; after cancelling, the limit is $${a} + (${a}) = ${k}$.`,
    explain: cubic ? 'Cancel and evaluate x² + ax + a² at x = a → 3a².' : 'Cancel and evaluate x + a at x = a → 2a.',
    mistakes: cleanMistakes([
      { value: 0, tag: 'set k = 0', reason: `Plugging $x=${a}$ directly gives 0/0. Continuity requires the cancelled limit, which is ${k}.` },
      { value: cubic ? a * a : a, tag: 'missed a factor', reason: cubic ? `After factoring $x^3-a^3$, three terms survive: $a^2+a^2+a^2=3a^2=${k}$.` : `After cancelling $x-a$, both $x$ and $a$ remain: $a+a=2a=${k}$.` },
      { value: -k, tag: 'sign error', reason: `Be careful with the sign of $a=${a}$; work out the limit directly.` },
    ], k),
    concept: { label: 'Continuity condition', formula: 'lim(x→a) f(x) = f(a)' },
  });
}

// ===========================================================================
// Unit 2 — Derivatives
// ===========================================================================
function derivPower(rng, level) {
  const n = level === 1 ? rng.int(2, 3) : rng.int(2, 5);
  const a = rng.nonzero(1, 5);
  const x0 = rng.nonzero(-3, 3);
  const answer = a * n * Math.pow(x0, n - 1);
  return numericQuestion({
    subtopic: 'deriv-power', title: 'Power rule at a point', difficulty: level,
    prompt: `If $f(x) = ${a}x^{${n}}$, find $f'(${x0})$.`,
    answer, answerDisplay: String(answer),
    hints: [`Power rule: bring the exponent down and subtract 1: $\\frac{d}{dx}x^{${n}} = ${n}x^{${n - 1}}$.`, `So $f'(x) = ${a * n}x^{${n - 1}}$; now substitute $x=${x0}$.`],
    solution: `$f'(x) = ${a} \\cdot ${n}x^{${n - 1}} = ${a * n}x^{${n - 1}}$. At $x=${x0}$: $${a * n}(${x0})^{${n - 1}} = ${answer}$.`,
    explain: 'Apply the power rule term by term, then substitute.',
    mistakes: cleanMistakes([
      { value: a * n * Math.pow(x0, n), tag: 'forgot to decrement exponent', reason: `The derivative of $x^{${n}}$ is $${n}x^{${n - 1}}$, not $${n}x^{${n}}$.` },
      { value: a * Math.pow(x0, n - 1), tag: 'forgot exponent factor', reason: `Multiplying by the old exponent ${n} is part of the power rule: $(x^{${n}})' = ${n}x^{${n - 1}}$.` },
      { value: -answer, tag: 'sign slip', reason: `Check the sign of $x_0=${x0}$ raised to the power ${n - 1}.` },
    ], answer),
    concept: { label: 'Power rule', formula: '(axⁿ)′ = a·n·xⁿ⁻¹' },
  });
}

function derivPoly(rng, level) {
  const deg = level === 1 ? 2 : 3;
  const coeffs = [];
  for (let i = 0; i <= deg; i++) {
    if (i === 0) { let a = 0; while (a === 0) a = rng.int(-3, 3); coeffs.push(a); }
    else coeffs.push(rng.int(-4, 4));
  }
  const x0 = rng.nonzero(-2, 3);
  const dcoeffs = coeffs.slice(0, -1).map((c, i) => c * (deg - i));
  const answer = dcoeffs.reduce((s, c, i) => s + c * Math.pow(x0, deg - 1 - i), 0);
  const fVal = coeffs.reduce((s, c, i) => s + c * Math.pow(x0, deg - i), 0);
  const constant = coeffs[coeffs.length - 1];
  return numericQuestion({
    subtopic: 'deriv-poly', title: 'Polynomial derivative at a point', difficulty: level,
    prompt: `If $f(x) = ${texPoly(coeffs)}$, find $f'(${x0})$.`,
    answer, answerDisplay: String(answer),
    hints: ['Differentiate term by term using the power rule; the constant term disappears.', `$f'(x) = ${texPoly(dcoeffs)}$; substitute $x=${x0}$.`],
    solution: `$f'(x) = ${texPoly(dcoeffs)}$. Evaluating at $x=${x0}$ gives $${answer}$.`,
    explain: 'Differentiate term by term, then substitute x = ' + x0 + '.',
    mistakes: cleanMistakes([
      { value: fVal, tag: 'computed f(x₀)', reason: `That is $f(${x0})$, the function value. The derivative is $f'(x) = ${texPoly(dcoeffs)}$, then evaluate at $${x0}$.` },
      { value: answer + constant, tag: 'constant term survived', reason: 'The derivative of a constant is 0 — it disappears before substituting.' },
      { value: -answer, tag: 'sign error', reason: `Recheck the signs when substituting $x=${x0}$ into $${texPoly(dcoeffs)}$.` },
    ], answer),
    concept: { label: 'Term-by-term differentiation', formula: '(xⁿ)′ = n xⁿ⁻¹' },
  });
}

function derivProduct(rng, level) {
  const a = rng.nonzero(1, 4), b = rng.int(-4, 4), c = rng.nonzero(1, 3), d = rng.int(-4, 4), e = rng.int(-4, 4);
  const x0 = rng.nonzero(-2, 2);
  const u = a * x0 + b, du = a;
  const v = c * x0 * x0 + d * x0 + e, dv = 2 * c * x0 + d;
  const answer = du * v + u * dv;
  return numericQuestion({
    subtopic: 'deriv-product', title: 'Product rule at a point', difficulty: level,
    prompt: `If $f(x) = (${a === 1 ? '' : a}x ${b < 0 ? `- ${-b}` : `+ ${b}`})(${texPoly([c, d, e])})$, find $f'(${x0})$.`,
    answer, answerDisplay: String(answer),
    hints: ['Name the factors: $u(x) = ' + texPoly([a, b]) + '$ and $v(x) = ' + texPoly([c, d, e]) + '$. The product rule is $u\'v + uv\'$.', `At $x=${x0}$: $u=${u}$, $u'=${du}$, $v=${v}$, $v'=${dv}$.`],
    solution: `$u=${u}$, $u'=${du}$, $v=${v}$, $v'=${dv}$. Product rule: $u'v+uv' = (${du})(${v}) + (${u})(${dv}) = ${answer}$.`,
    explain: 'u′v + uv′, evaluated at the point.',
    mistakes: cleanMistakes([
      { value: du * dv, tag: 'multiplied derivatives', reason: `You used $u'v'$. The product rule is $u'v + uv'$: both cross terms matter.` },
      { value: du * v, tag: 'missing uv′', reason: `Keeping only $u'v$ drops the second term $uv' = (${u})(${dv})$.` },
      { value: u * dv, tag: 'missing u′v', reason: `Keeping only $uv'$ drops the first term $u'v = (${du})(${v})$.` },
      { value: du * v + u * dv + 1, tag: 'arithmetic slip', reason: 'Re-add the two product-rule terms carefully.' },
    ], answer),
    concept: { label: 'Product rule', formula: '(uv)′ = u′v + uv′' },
  });
}

function derivQuotient(rng, level) {
  if (level >= 3) {
    let a, b, x0, d, bottom;
    do {
      a = rng.nonzero(1, 3); b = rng.int(-5, 5);
      x0 = rng.nonzero(-2, 2); d = rng.nonzero(1, 5);
      bottom = x0 + d;
    } while (bottom === 0);
    const top = a * x0 * x0 + b, dtop = 2 * a * x0, dbot = 1;
    const num = dtop * bottom - top * dbot;
    const den = bottom * bottom;
    const f = frac(num, den);
    return numericQuestion({
      subtopic: 'deriv-quotient', title: 'Quotient rule with quadratic numerator', difficulty: level,
      prompt: `If $f(x) = \\frac{${texPoly([a, 0, b])}}{${lin(-d)}}$, find $f'(${x0})$.`,
      answer: fracNum(f), answerDisplay: ansFrac(f),
      hints: ['Quotient rule: $\\left(\\frac{u}{v}\\right)\' = \\frac{u\'v - uv\'}{v^2}$.', `Here $u(x)=${texPoly([a, 0, b])}$, $v(x)=${lin(-d)}$; at $x=${x0}$, $u=${top}$, $u'=${dtop}$, $v=${bottom}$.`],
      solution: `$u'v - uv' = (${dtop})(${bottom}) - (${top})(1) = ${num}$, and $v^2 = ${den}$. So $f'(${x0}) = ${texFrac(f)}$.`,
      explain: '(u′v − uv′)/v².',
      mistakes: cleanMistakes([
        { value: fracNum(frac(num, bottom)), tag: 'denominator not squared', reason: `The quotient rule divides by $v^2 = (${bottom})^2 = ${den}$, not by $v=${bottom}$.` },
        { value: fracNum(frac(dtop * bottom + top, den)), tag: 'plus instead of minus', reason: 'The quotient rule numerator is u′v − uv′, not u′v + uv′.' },
        { value: fracNum(frac(top - dtop * bottom, den)), tag: 'reversed order', reason: 'Keep the order u′v − uv′: derivative of the top times bottom minus top times derivative of the bottom.' },
      ], fracNum(f)),
      concept: { label: 'Quotient rule', formula: '(u/v)′ = (u′v − uv′)/v²' },
    });
  }
  let c, d, x0, bottom;
  do {
    c = rng.nonzero(1, 3); d = rng.nonzero(1, 5);
    x0 = rng.nonzero(-2, 2); bottom = c * x0 + d;
  } while (bottom === 0);
  const a = rng.nonzero(1, 4), b = rng.int(-4, 4);
  const num = a * d - b * c;
  const f = frac(num, bottom * bottom);
  return numericQuestion({
    subtopic: 'deriv-quotient', title: 'Quotient rule at a point', difficulty: level,
    prompt: `If $f(x) = \\frac{${texPoly([a, b])}}{${texPoly([c, d])}}$, find $f'(${x0})$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: ['Use $\\left(\\frac{u}{v}\\right)\' = \\frac{u\'v - uv\'}{v^2}$ with $u = ax+b$, $v = cx+d$.', `$u'v - uv' = a(cx+d) - c(ax+b) = ad - bc = ${num}$; at $x=${x0}$, $v = ${bottom}$.`],
    solution: `$f'(x) = \\frac{${num}}{(${c}x${texSigned(d)})^2}$. At $x=${x0}$ the denominator is $(${c}(${x0})${texSigned(d)})^2 = ${bottom * bottom}$, so $f'(${x0}) = ${texFrac(f)}$.`,
    explain: `(ad − bc) / (cx + d)² at x = ${x0}.`,
    mistakes: cleanMistakes([
      { value: fracNum(frac(num, bottom)), tag: 'forgot to square denominator', reason: `$v^2 = (${bottom})^2 = ${bottom * bottom}$, not ${bottom}.` },
      { value: fracNum(frac(a * d + b * c, bottom * bottom)), tag: 'sign error in ad − bc', reason: `$u'v - uv' = a(cx+d) - c(ax+b) = ad - bc$, not ad + bc.` },
      { value: fracNum(frac(-num, bottom * bottom)), tag: 'reversed numerator', reason: 'Use u′v − uv′ (top derivative first), not the negative.' },
    ], fracNum(f)),
    concept: { label: 'Quotient rule', formula: '(u/v)′ = (u′v − uv′)/v²' },
  });
}

function derivChainPower(rng, level) {
  if (level >= 3) {
    const a = rng.nonzero(1, 3), b = rng.nonzero(1, 5), n = rng.int(2, 3);
    const x0 = rng.nonzero(1, 2);
    const inner = a * x0 * x0 + b;
    const answer = n * (2 * a * x0) * Math.pow(inner, n - 1);
    return numericQuestion({
      subtopic: 'deriv-chain', title: 'Chain rule with a quadratic inside', difficulty: level,
      prompt: `If $f(x) = (${a}x^2 + ${b})^{${n}}$, find $f'(${x0})$.`,
      answer, answerDisplay: String(answer),
      hints: ['Chain rule: outer derivative times inner derivative. The outer function is $u^{' + n + '}$ and $u = ' + a + 'x^2 + ' + b + '$.', `$f'(x) = ${n}(${a}x^2 + ${b})^{${n - 1}} \\cdot ${2 * a}x$; at $x=${x0}$, the inside is ${inner}.`],
      solution: `$f'(x) = ${n}(${a}x^2 + ${b})^{${n - 1}}\\cdot ${2 * a}x$. At $x=${x0}$: $${n}(${inner})^{${n - 1}}\\cdot ${2 * a * x0} = ${answer}$.`,
      explain: 'Outer power rule × derivative of the inside (2ax).',
      mistakes: cleanMistakes([
        { value: n * Math.pow(inner, n - 1), tag: 'forgot inner derivative', reason: `You differentiated $u^{${n}}$ but forgot $u' = ${2 * a}x$; at $x=${x0}$ that factor is ${2 * a * x0}.` },
        { value: n * (2 * a * x0) * Math.pow(inner, n), tag: 'forgot to decrement power', reason: `The power drops from ${n} to ${n - 1}.` },
      ], answer),
      concept: { label: 'Chain rule', formula: '(uⁿ)′ = n uⁿ⁻¹ · u′' },
    });
  }
  const a = rng.nonzero(1, 4), b = rng.int(-4, 4), n = rng.int(2, 4);
  const x0 = rng.nonzero(-2, 2);
  const inner = a * x0 + b;
  const answer = n * a * Math.pow(inner, n - 1);
  return numericQuestion({
    subtopic: 'deriv-chain', title: 'Chain rule with a linear inside', difficulty: level,
    prompt: `If $f(x) = (${texPoly([a, b])})^{${n}}$, find $f'(${x0})$.`,
    answer, answerDisplay: String(answer),
    hints: ['Let $u = ' + texPoly([a, b]) + '$. Then $f = u^{' + n + '}$, so $f\' = ' + n + 'u^{' + (n - 1) + '} \\cdot u\'$.', `At $x=${x0}$, $u = ${inner}$ and $u' = ${a}$.`],
    solution: `$f'(x) = ${n}(${texPoly([a, b])})^{${n - 1}}\\cdot ${a}$. At $x=${x0}$: $${n}\\cdot ${a}\\cdot (${inner})^{${n - 1}} = ${answer}$.`,
    explain: `n(ax+b)^(n−1) · a at x = ${x0}.`,
    mistakes: cleanMistakes([
      { value: n * Math.pow(inner, n - 1), tag: 'forgot inner derivative', reason: `You forgot to multiply by the derivative of the inside, $${a}$.` },
      { value: a * n * Math.pow(inner, n), tag: 'forgot to decrement exponent', reason: `The exponent should drop from ${n} to ${n - 1}.` },
      { value: -answer, tag: 'sign slip', reason: `Check the sign of the inside $${texPoly([a, b])}$ at $x=${x0}$.` },
    ], answer),
    concept: { label: 'Chain rule', formula: '(ax+b)ⁿ′ = n(ax+b)ⁿ⁻¹·a' },
  });
}

function derivExpLog(rng, level) {
  const forms = ['exp', 'log'];
  if (level >= 3) forms.push('log-quad');
  const form = rng.pick(forms);
  if (form === 'exp') {
    const a = rng.nonzero(1, 5), k = rng.nonzero(1, 5);
    const answer = a * k;
    return numericQuestion({
      subtopic: 'deriv-exp-log', title: 'Derivative of an exponential', difficulty: level,
      prompt: `If $f(x) = ${a}e^{${kx(k)}}$, find $f'(0)$.`,
      answer, answerDisplay: String(answer),
      hints: ['The derivative of $e^{kx}$ is $k e^{kx}$ — the chain rule brings the exponent coefficient down.', `So $f'(x) = ${a} \\cdot ${k}e^{${kx(k)}}$; evaluate at $x=0$ using $e^0=1$.`],
      solution: `$f'(x) = ${a * k}e^{${kx(k)}}$, so $f'(0) = ${a * k}\\cdot 1 = ${answer}$.`,
      explain: 'Chain rule: derivative of e^(kx) is k e^(kx).',
      mistakes: cleanMistakes([
        { value: a, tag: 'forgot exponent coefficient', reason: `$\\frac{d}{dx}e^{${kx(k)}} = ${k}e^{${kx(k)}}$, not $e^{${kx(k)}}$.` },
        { value: a * k * k, tag: 'extra k', reason: `At $x=0$, $e^{${k}\\cdot 0} = 1$, so only one factor ${k} survives.` },
        { value: 0, tag: 'e^0 mistaken', reason: '$e^0 = 1$, not 0.' },
      ], answer),
      concept: { label: 'Exponential rule', formula: '(e^(kx))′ = k e^(kx)' },
    });
  }
  if (form === 'log') {
    const a = rng.nonzero(1, 4), b = rng.int(1, 6);
    let x0 = rng.nonzero(-2, 3);
    if (a * x0 + b <= 0) x0 = 0;
    const inner = a * x0 + b;
    const f = frac(a, inner);
    return numericQuestion({
      subtopic: 'deriv-exp-log', title: 'Derivative of a logarithm', difficulty: level,
      prompt: `If $f(x) = \\ln(${texPoly([a, b])})$, find $f'(${x0})$.`,
      answer: fracNum(f), answerDisplay: ansFrac(f),
      hints: ['Chain rule for logarithms: $\\frac{d}{dx}\\ln(u) = \\frac{u\'}{u}$.', `Here $u = ${texPoly([a, b])}$ and $u' = ${a}$. At $x=${x0}$, $u = ${inner}$.`],
      solution: `$f'(x) = \\frac{${a}}{${texPoly([a, b])}}$. At $x=${x0}$: $\\frac{${a}}{${inner}} = ${texFrac(f)}$.`,
      explain: `u′/u = ${a}/${inner}.`,
      mistakes: cleanMistakes([
        { value: fracNum(frac(1, inner)), tag: 'forgot chain-rule numerator', reason: `The derivative of $\\ln(u)$ is $u'/u$, and $u'=${a}$, so the numerator is ${a}, not 1.` },
        { value: fracNum(frac(a, x0 + b)), tag: 'denominator not ax+b', reason: `The denominator must be the whole inside $${texPoly([a, b])}$, which at $x=${x0}$ is ${inner}.` },
        { value: -fracNum(f), tag: 'sign slip', reason: 'Check the sign of both numerator and inside.' },
      ], fracNum(f)),
      concept: { label: 'Log derivative', formula: '(ln u)′ = u′/u' },
    });
  }
  const a = rng.nonzero(1, 3), b = rng.nonzero(1, 6);
  const x0 = rng.nonzero(1, 2);
  const inner = a * x0 * x0 + b;
  const f = frac(2 * a * x0, inner);
  return numericQuestion({
    subtopic: 'deriv-exp-log', title: 'Logarithm of a quadratic', difficulty: level,
    prompt: `If $f(x) = \\ln(${texPoly([a, 0, b])})$, find $f'(${x0})$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: ['$\\frac{d}{dx}\\ln(u) = \\frac{u\'}{u}$ with $u = ' + texPoly([a, 0, b]) + '$.', `At $x=${x0}$: $u = ${inner}$ and $u' = ${2 * a}x = ${2 * a * x0}$.`],
    solution: `$f'(x) = \\frac{${2 * a}x}{${texPoly([a, 0, b])}}$. At $x=${x0}$: $\\frac{${2 * a * x0}}{${inner}} = ${texFrac(f)}$.`,
    explain: 'u′/u with u = ax² + b.',
    mistakes: cleanMistakes([
      { value: fracNum(frac(1, inner)), tag: 'forgot u′', reason: `The numerator must be $u' = ${2 * a}x = ${2 * a * x0}$ at $x=${x0}$.` },
      { value: fracNum(frac(2 * a, inner)), tag: 'forgot x in chain', reason: `The derivative of $${a}x^2+${b}$ is $${2 * a}x$, which equals ${2 * a * x0} at $x=${x0}$.` },
      { value: -fracNum(f), tag: 'sign slip', reason: 'Both u and u′ are positive here.' },
    ], fracNum(f)),
    concept: { label: 'Log derivative', formula: '(ln u)′ = u′/u' },
  });
}

function derivTrig(rng, level) {
  const forms = ['sin+lin', 'tan'];
  if (level >= 2) forms.push('cos+sin');
  const form = rng.pick(forms);
  if (form === 'sin+lin') {
    const a = rng.nonzero(1, 4), k = rng.nonzero(1, 5), b = rng.int(-4, 4);
    const answer = a * k + b;
    return numericQuestion({
      subtopic: 'deriv-trig', title: 'Trig derivative at zero', difficulty: level,
      prompt: `If $f(x) = ${a}\\sin(${kx(k)})${b === 0 ? '' : `${texSigned(b)}x`}$, find $f'(0)$.`,
      answer, answerDisplay: String(answer),
      hints: ['$\\frac{d}{dx}\\sin(kx) = k\\cos(kx)$; the derivative of $bx$ is just $b$.', `At $x=0$, $\\cos 0 = 1$, so the trig term contributes $${a * k}$ and the linear term contributes $${b}$.`],
      solution: `$f'(x) = ${a * k}\\cos(${kx(k)})${b === 0 ? '' : texSigned(b)}$, so $f'(0) = ${a * k}(1)${b === 0 ? '' : texSigned(b)} = ${answer}$.`,
      explain: 'Chain rule for sin(kx) plus the linear derivative.',
      mistakes: cleanMistakes([
        { value: a + b, tag: 'forgot k', reason: `$\\sin(${kx(k)})$ differentiates to $${k}\\cos(${kx(k)})$, contributing $${a * k}$ at 0.` },
        { value: a * k, tag: 'forgot linear term', reason: `The derivative of $${b}x$ is $${b}$; don’t drop it.` },
        { value: -a * k + b, tag: 'sign error', reason: `The derivative of sine is +cosine; $\\cos 0=1$, so the trig term is +${a * k}.` },
      ], answer),
      concept: { label: 'Trig derivatives', formula: '(sin kx)′ = k cos(kx)' },
    });
  }
  if (form === 'tan') {
    const a = rng.nonzero(1, 4), k = rng.nonzero(1, 4);
    const answer = a * k;
    return numericQuestion({
      subtopic: 'deriv-trig', title: 'Derivative of tangent', difficulty: level,
      prompt: `If $f(x) = ${a}\\tan(${kx(k)})$, find $f'(0)$.`,
      answer, answerDisplay: String(answer),
      hints: ['$\\frac{d}{dx}\\tan(kx) = k\\sec^2(kx)$.', 'At $x=0$, $\\sec^2 0 = 1$, so the derivative is the coefficient of the inner argument times a.'],
      solution: `$f'(x) = ${a * k}\\sec^2(${kx(k)})$, so $f'(0) = ${a * k}\\cdot 1 = ${answer}$.`,
      explain: 'd/dx tan(kx) = k sec²(kx); sec²0 = 1.',
      mistakes: cleanMistakes([
        { value: a, tag: 'forgot k', reason: `The chain rule multiplies by the inner derivative ${k}, giving ${a * k}.` },
        { value: 0, tag: 'tan 0 = 0 confusion', reason: 'The derivative of tan at 0 is sec²0 = 1, not tan 0 = 0.' },
        { value: fracNum(frac(a, k)), tag: 'divided by k', reason: 'Chain rule multiplies by k, it does not divide by it.' },
      ], answer),
      concept: { label: 'Tangent derivative', formula: '(tan kx)′ = k sec²(kx)' },
    });
  }
  const a = rng.nonzero(1, 4), k = rng.nonzero(1, 4), b = rng.nonzero(1, 4), m = rng.nonzero(1, 4);
  const answer = a * k;
  return numericQuestion({
    subtopic: 'deriv-trig', title: 'Mixed trig derivative at zero', difficulty: level,
    prompt: `If $f(x) = ${a}\\sin(${kx(k)}) + ${b}\\cos(${kx(m)})$, find $f'(0)$.`,
    answer, answerDisplay: String(answer),
    hints: ['Differentiate each term with the chain rule: $(\\sin kx)\' = k\\cos(kx)$ and $(\\cos mx)\' = -m\\sin(mx)$.', `At $x=0$, the cosine term in the derivative of the sine survives ($\\cos 0=1$); the sine term from the cosine part vanishes ($\\sin 0=0$).`],
    solution: `$f'(x) = ${a * k}\\cos(${kx(k)}) - ${b * m}\\sin(${kx(m)})$. At $x=0$: $${a * k}(1) - ${b * m}(0) = ${answer}$.`,
    explain: 'Only the sin(kx) term contributes at x = 0: its derivative is a·k·cos 0 = a·k, while the derivative of cos(mx) vanishes.',
    mistakes: cleanMistakes([
      { value: b * m, tag: 'used the cosine coefficient', reason: `The $\\cos(${kx(m)})$ term differentiates to $-${b * m}\\sin(${kx(m)})$, whose value at $x=0$ is 0. The surviving term comes from $\\sin(${kx(k)})$: $${a * k}\\cos 0 = ${a * k}$.` },
      { value: a * k - b * m, tag: 'kept the vanishing term', reason: `At $x=0$, $\\sin 0 = 0$ kills the $-${b * m}\\sin(${kx(m)})$ term; only the sine term contributes $${a * k}$.` },
      { value: 0, tag: 'assumed all trig vanishes', reason: 'The derivative of sin(kx) is k cos(kx), and cos 0 = 1.' },
    ], answer),
    concept: { label: 'Trig derivatives', formula: '(sin kx)′ = k cos kx, (cos mx)′ = −m sin mx' },
  });
}

function derivImplicit(rng, level) {
  if (level >= 3 && rng.chance(0.5)) {
    let x0 = rng.nonzero(-2, 2), y0 = rng.nonzero(-2, 2);
    while (x0 + 2 * y0 === 0) y0 = rng.nonzero(-2, 2);
    const C = x0 * x0 + x0 * y0 + y0 * y0;
    const num = -(2 * x0 + y0), den = x0 + 2 * y0;
    const f = frac(num, den);
    return numericQuestion({
      subtopic: 'deriv-implicit', title: 'Implicit curve x² + xy + y²', difficulty: level,
      prompt: `For the curve $x^2 + xy + y^2 = ${C}$, find $\\frac{dy}{dx}$ at the point $(${x0}, ${y0})$.`,
      answer: fracNum(f), answerDisplay: ansFrac(f),
      hints: ['Differentiate both sides in x, treating y as a function of x: $2x + y + x y\' + 2y y\' = 0$.', `At $(${x0}, ${y0})$, group y′ terms: $(x+2y)y' = -(2x+y)$.`],
      solution: `Differentiating: $2x + y + x y' + 2y y' = 0$. So $y' = -\\frac{2x+y}{x+2y}$. At $(${x0},${y0})$: $y' = -\\frac{${2 * x0}+(${y0})}{${x0}+2(${y0})} = ${texFrac(f)}$.`,
      explain: 'Differentiate implicitly, group y′ and substitute the point.',
      mistakes: cleanMistakes([
        { value: fracNum(frac(2 * x0 + y0, x0 + 2 * y0)), tag: 'missing minus sign', reason: 'Moving the non-y′ terms to the other side introduces a minus sign: y′ = −(2x+y)/(x+2y).' },
        (2 * x0 + y0 !== 0
          ? { value: fracNum(frac(-(x0 + 2 * y0), 2 * x0 + y0)), tag: 'flipped derivative', reason: 'The coefficient of y′ is x + 2y, so divide by x + 2y, not by 2x + y.' }
          : { value: fracNum(frac(2 * x0 + y0, x0 + 2 * y0)) + 1, tag: 'sign slip', reason: `Check the signs when substituting $(${x0}, ${y0})$ into $y' = -\\\\frac{2x+y}{x+2y}$.` }),
        (x0 + y0 !== 0
          ? { value: fracNum(frac(-2 * x0 - y0, x0 + y0)), tag: 'missed 2y from y²', reason: 'The derivative of $y^2$ is $2y\\,y\'$, so the y′ coefficient includes 2y.' }
          : { value: fracNum(frac(-(2 * x0 + y0), x0 + 2 * y0)) + 1, tag: 'sign slip', reason: `Check the signs when substituting $(${x0}, ${y0})$ into $y' = -\\frac{2x+y}{x+2y}$.` }),
      ], fracNum(f)),
      concept: { label: 'Implicit differentiation', formula: 'd/dx(y²) = 2y·y′' },
    });
  }
  const triples = [[3, 4, 5], [4, 3, 5], [6, 8, 10], [8, 6, 10], [5, 12, 13], [12, 5, 13]];
  let [x0, y0, R] = rng.pick(triples);
  if (rng.chance(0.5)) x0 = -x0;
  if (rng.chance(0.5)) y0 = -y0;
  const f = frac(-x0, y0);
  return numericQuestion({
    subtopic: 'deriv-implicit', title: 'Implicit slope on a circle', difficulty: level,
    prompt: `For the circle $x^2 + y^2 = ${R * R}$, find $\\frac{dy}{dx}$ at the point $(${x0}, ${y0})$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: ['Differentiate both sides in x: $2x + 2y\\,y\' = 0$.', 'Solve for y′: $y\' = -x/y$, then substitute the given point.'],
    solution: `$2x + 2yy' = 0 \\Rightarrow y' = -\\frac{x}{y}$. At $(${x0},${y0})$: $y' = -\\frac{${x0}}{${y0}} = ${texFrac(f)}$.`,
    explain: 'Implicit differentiation of x²+y²=R² gives y′ = −x/y.',
    mistakes: cleanMistakes([
      { value: fracNum(frac(x0, y0)), tag: 'missing minus sign', reason: 'From $2x + 2yy\' = 0$ we get $y\' = -x/y$: the minus sign is essential.' },
      { value: fracNum(frac(-y0, x0)), tag: 'flipped coordinates', reason: 'The slope is $-(\\text{horizontal})/(\\text{vertical}) = -x/y$, not $-y/x$.' },
      { value: fracNum(frac(-y0, -x0)), tag: 'sign slip', reason: `Check the signs carefully: $x=${x0}$, $y=${y0}$, so $-x/y = ${texFrac(f)}$.` },
    ], fracNum(f)),
    concept: { label: 'Circle slope', formula: 'x²+y²=R² ⇒ dy/dx = −x/y' },
  });
}

function derivSecond(rng, level) {
  const deg = level === 1 ? 2 : 3;
  const coeffs = [];
  for (let i = 0; i <= deg; i++) {
    if (i === 0) { let a = 0; while (a === 0) a = rng.int(-3, 3); coeffs.push(a); }
    else coeffs.push(rng.int(-4, 4));
  }
  const x0 = rng.nonzero(-2, 2);
  const first = coeffs.slice(0, -1).map((c, i) => c * (deg - i));
  const d2 = first.slice(0, -1).map((c, i) => c * (deg - 1 - i));
  const evalPoly = (arr, x) => arr.reduce((s, c, i) => s + c * Math.pow(x, arr.length - 1 - i), 0);
  const answer = evalPoly(d2, x0);
  const firstVal = evalPoly(first, x0);
  const fVal = evalPoly(coeffs, x0);
  const noDecrement = evalPoly(coeffs.slice(0, -1).map((c, i) => c * (deg - i) * Math.pow(x0, deg - i)), 1);
  return numericQuestion({
    subtopic: 'deriv-second', title: 'Second derivative at a point', difficulty: level,
    prompt: `If $f(x) = ${texPoly(coeffs)}$, find $f''(${x0})$.`,
    answer, answerDisplay: String(answer),
    hints: ['Differentiate once, then differentiate the result again.', `First derivative: $f'(x) = ${texPoly(first)}$. Differentiate that to get $f''(x) = ${texPoly(d2)}$.`],
    solution: `$f'(x) = ${texPoly(first)}$, then $f''(x) = ${texPoly(d2)}$. At $x=${x0}$: $${answer}$.`,
    explain: 'Differentiate twice and substitute x = ' + x0 + '.',
    mistakes: cleanMistakes([
      { value: firstVal, tag: 'used the first derivative', reason: `You computed $f'(${x0})=${firstVal}$. Differentiate once more to get $f''(x)=${texPoly(d2)}$.` },
      { value: fVal, tag: 'used the function value', reason: `That is $f(${x0})$, not a derivative. First find $f'(x)=${texPoly(first)}$, then differentiate again.` },
      { value: noDecrement, tag: 'did not decrement the power', reason: `When differentiating $x^{${deg}}$ you get $${deg}x^{${deg - 1}}$, not $${deg}x^{${deg}}$. Apply the power rule carefully both times.` },
    ], answer),
    concept: { label: 'Higher derivatives', formula: '(xⁿ)″ = n(n−1)xⁿ⁻²' },
  });
}

// ===========================================================================
// Unit 3 — Applications of Derivatives
// ===========================================================================
function appTangentSlope(rng, level) {
  const cubic = level >= 3 && rng.chance(0.5);
  const a = rng.nonzero(1, 3), b = rng.int(-4, 4), c = rng.int(-4, 4);
  const x0 = rng.nonzero(-2, 3);
  let f, fp, m, fVal;
  if (cubic) {
    const d = rng.int(-4, 4);
    const coeffs = [a, b, c, d];
    f = texPoly(coeffs);
    fp = texPoly([3 * a, 2 * b, c]);
    m = 3 * a * x0 * x0 + 2 * b * x0 + c;
    fVal = a * x0 ** 3 + b * x0 * x0 + c * x0 + d;
  } else {
    const coeffs = [a, b, c];
    f = texPoly(coeffs);
    fp = texPoly([2 * a, b]);
    m = 2 * a * x0 + b;
    fVal = a * x0 * x0 + b * x0 + c;
  }
  return numericQuestion({
    subtopic: 'app-tangent', title: 'Slope of a tangent line', difficulty: level,
    prompt: `What is the slope of the tangent line to $y = ${f}$ at $x = ${x0}$?`,
    answer: m, answerDisplay: String(m),
    hints: ['The tangent slope at a point is the derivative evaluated there.', `$f'(x) = ${fp}$; substitute $x=${x0}$.`],
    solution: `$f'(x) = ${fp}$, so the tangent slope at $x=${x0}$ is $${m}$.`,
    explain: 'Tangent slope = f′(x₀).',
    mistakes: cleanMistakes([
      { value: fVal, tag: 'used function value', reason: `That is $f(${x0})$, the y-coordinate. The slope of the tangent is $f'(${x0}) = ${m}$.` },
      cubic
        ? { value: 3 * a * x0 * x0 + 2 * b * x0, tag: 'dropped the constant term', reason: `Differentiating $${texPoly([a, b, c, 0])}$ gives $${fp}$; the constant term's derivative is the coefficient ${c}.` }
        : { value: 2 * a * x0, tag: 'dropped b', reason: `Differentiating $${f}$ gives $${fp}$; don't drop the derivative of the linear term.` },
      { value: -m, tag: 'sign slip', reason: `Check the signs when substituting $x=${x0}$ into $f'(x)=${fp}$.` },
    ], m),
    concept: { label: 'Tangent slope', formula: 'm = f′(x₀)' },
  });
}

function appNormalSlope(rng, level) {
  let x0 = rng.nonzero(-2, 2);
  let a = rng.nonzero(1, 3), b = rng.int(-4, 4), c = rng.int(-4, 4);
  // ensure tangent slope m != 0
  let m = 2 * a * x0 + b;
  if (m === 0) { x0 = x0 >= 0 ? x0 + 1 : x0 - 1; m = 2 * a * x0 + b; }
  const f = texPoly([a, b, c]);
  const fNorm = frac(-1, m);
  return numericQuestion({
    subtopic: 'app-normal', title: 'Slope of a normal line', difficulty: level,
    prompt: `For $y = ${f}$ at $x = ${x0}$, what is the slope of the line normal (perpendicular) to the curve?`,
    answer: fracNum(fNorm), answerDisplay: ansFrac(fNorm),
    hints: ['First find the tangent slope $m = f\'(' + x0 + ')$.', 'Perpendicular slopes satisfy $m_1 m_2 = -1$; the normal slope is $-1/m$.'],
    solution: `$f'(x) = ${texPoly([2 * a, b])}$, so the tangent slope at $x=${x0}$ is $m=${m}$. The normal slope is $-\\frac{1}{${m}} = ${texFrac(fNorm)}$.`,
    explain: 'Normal slope = −1/(tangent slope).',
    mistakes: cleanMistakes([
      { value: m, tag: 'used tangent slope', reason: 'That is the tangent slope; the normal line is perpendicular to the tangent, so its slope is −1/m.' },
      { value: fracNum(frac(1, m)), tag: 'missing minus sign', reason: 'Perpendicular slopes multiply to −1, so the normal slope is −1/m.' },
      { value: -m, tag: 'used negative, not reciprocal', reason: 'Perpendicular means negative reciprocal: −1/m, not −m.' },
    ], fracNum(fNorm)),
    concept: { label: 'Normal line', formula: 'm_normal = −1 / f′(x₀)' },
  });
}

function appExtrema(rng, level) {
  const c = rng.int(1, 4), d = rng.int(-5, 5);
  const askMax = rng.chance(0.5);
  const coeffs = [1, 0, -3 * c * c, d];
  const answer = askMax ? d + 2 * c ** 3 : d - 2 * c ** 3;
  const other = askMax ? d - 2 * c ** 3 : d + 2 * c ** 3;
  return numericQuestion({
    subtopic: 'app-extrema', title: askMax ? 'Local maximum of a cubic' : 'Local minimum of a cubic', difficulty: level,
    prompt: `Let $f(x) = ${texPoly(coeffs)}$. Find the value of its local ${askMax ? 'maximum' : 'minimum'}.`,
    answer, answerDisplay: String(answer),
    hints: ['Find $f\'(x) = 3x^2 - ' + 3 * c * c + ' = 3(x-' + c + ')(x+' + c + ')$; the critical points are $x = \\pm ' + c + '$.', `Use the second derivative $f''(x) = 6x$: positive means a minimum, negative means a maximum. ${askMax ? `The local maximum is at $x=-${c}$.` : `The local minimum is at $x=+${c}$.`}`],
    solution: `$f'(x) = 3(x-${c})(x+${c})$; critical points are $x=\\pm ${c}$. $f''(x)=6x$, so $x=${askMax ? `-${c}` : `+${c}`}$ is the local ${askMax ? 'maximum' : 'minimum'}. Value: $f(${askMax ? `-${c}` : c}) = ${answer}$.`,
    explain: `Critical points ±${c}; second derivative picks the ${askMax ? 'maximum' : 'minimum'}.`,
    mistakes: cleanMistakes([
      { value: other, tag: 'other extremum', reason: `That is the local ${askMax ? 'minimum' : 'maximum'} value. The second derivative $6x$ is ${askMax ? 'negative at −' + c : 'positive at +' + c}, so the ${askMax ? 'maximum' : 'minimum'} is at x=${askMax ? '-' + c : c}.` },
      { value: askMax ? d + c ** 3 : d - c ** 3, tag: 'sign error in x³', reason: `At $x=${askMax ? `-${c}` : c}$, $x^3 = ${askMax ? `-${c ** 3}` : c ** 3}$ and $-3${c}^2 x = ${askMax ? `+${3 * c ** 3}` : '-' + 3 * c ** 3}$; combining gives $${answer}$.` },
      { value: d, tag: 'used x = 0', reason: 'x = 0 is not a critical point here: f′(0) = −3c² ≠ 0.' },
    ], answer),
    concept: { label: 'Extrema of a cubic', formula: 'f′(x)=0; f″>0 ⇒ min, f″<0 ⇒ max' },
  });
}

function appOptimization(rng, level) {
  const variants = ['sum-product', 'rectangle'];
  if (level >= 2) variants.push('river-fence');
  const v = rng.pick(variants);
  if (v === 'sum-product') {
    const S = rng.int(4, 15) * 2;
    const answer = (S / 2) ** 2;
    return numericQuestion({
      subtopic: 'app-optimization', title: 'Maximum product', difficulty: level,
      prompt: `Two positive numbers have sum $${S}$. What is the maximum possible value of their product?`,
      answer, answerDisplay: String(answer),
      hints: ['Let one number be x; the other is ' + S + '−x. Maximize P(x) = x(' + S + '−x).', 'P′(x) = ' + S + ' − 2x; set it to 0 to get x = ' + S / 2 + '.'],
      solution: `$P(x)=x(${S}-x)=${S}x-x^2$. $P'(x)=${S}-2x=0 \\Rightarrow x=${S / 2}$. Both numbers are ${S / 2}; the maximum product is $${S / 2}^2=${answer}$.`,
      explain: 'For fixed sum, product is maximized when the numbers are equal.',
      mistakes: cleanMistakes([
        { value: S * S / 2, tag: 'forgot 1/4', reason: `$P(x)=x(${S}-x)$ has vertex at $x=${S}/2$, giving $(${S}/2)^2=${answer}$, not $${S}^2/2$.` },
        { value: S - 1, tag: 'used 1 and S−1', reason: 'Product increases until the two numbers are equal; S−1 comes from choosing one number equal to 1.' },
        { value: S, tag: 'used the sum', reason: 'The question asks for the maximum product, not the sum.' },
      ], answer),
      concept: { label: 'Equal-parts principle', formula: 'sum S ⇒ max product (S/2)²' },
    });
  }
  if (v === 'rectangle') {
    const P = rng.int(3, 11) * 4;
    const answer = (P / 4) ** 2;
    return numericQuestion({
      subtopic: 'app-optimization', title: 'Largest rectangle for a perimeter', difficulty: level,
      prompt: `A rectangle has perimeter $${P}$ metres. What is its maximum possible area, in square metres?`,
      answer, answerDisplay: String(answer),
      hints: ['If sides are x and y, then 2(x+y) = ' + P + ', so y = ' + P / 2 + ' − x. Maximize A(x) = x(' + P / 2 + '−x).', 'A′(x) = ' + P / 2 + ' − 2x = 0 ⇒ x = ' + P / 4 + '; the optimal rectangle is a square.'],
      solution: `$x+y=${P / 2}$, so $A=x(${P / 2}-x)$. $A'=${P / 2}-2x=0 \\Rightarrow x=${P / 4}=y$. Area $=${P / 4}^2=${answer}$ m².`,
      explain: 'Among rectangles with fixed perimeter, the square has maximum area.',
      mistakes: cleanMistakes([
        { value: P * P / 8, tag: 'forgot 1/16', reason: `Sides are $P/4$ each, so area is $(P/4)^2=${answer}$, not $P^2/8$.` },
        { value: P / 4, tag: 'gave the side length', reason: 'You found the side of the square; the question asks for its area, so square it.' },
        { value: P * P / 4, tag: 'used perimeter as side', reason: 'Perimeter is 4s, so each side is P/4, not P/2.' },
      ], answer),
      concept: { label: 'Fixed perimeter', formula: 'perimeter P ⇒ max rectangle area (P/4)²' },
    });
  }
  const L = rng.int(3, 10) * 4;
  const answer = L * L / 8;
  return numericQuestion({
    subtopic: 'app-optimization', title: 'Fence against a river', difficulty: level,
    prompt: `A rectangular garden uses a straight river as one side and $${L}$ metres of fencing for the other three sides. What is the maximum possible area, in square metres?`,
    answer, answerDisplay: String(answer),
    hints: ['Let the sides perpendicular to the river be x each; then the side parallel to the river is ' + L + '−2x.', 'Area A(x) = x(' + L + '−2x) = ' + L + 'x − 2x²; set A′(x) = ' + L + '−4x = 0.'],
    solution: `$A(x)=x(${L}-2x)$. $A'(x)=${L}-4x=0 \\Rightarrow x=${L / 4}$; the parallel side is $${L / 2}$. Maximum area $=${L / 4}\\cdot ${L / 2}=${answer}$ m².`,
    explain: 'One side is free, so the fence is split x, x, and the remaining L−2x parallel side.',
    mistakes: cleanMistakes([
      { value: L * L / 16, tag: 'all four sides fenced', reason: `Only three sides need fencing: $2x + y = ${L}$, so $A = x(${L}-2x)$, not $x(${L}/2 - x)$. The maximum area is $${L}^2/8 = ${answer}$.` },
      { value: L * L / 4, tag: 'used square with side L/2', reason: `The river side is free, so the optimal perpendicular side is $x=${L}/4$, giving area $${answer}$.` },
      { value: L / 4, tag: 'gave side length', reason: 'That is the optimal perpendicular side; the question asks for the area.' },
    ], answer),
    concept: { label: 'Fence with one open side', formula: 'A = x(L−2x), max at x = L/4, A = L²/8' },
  });
}

function appRelatedRates(rng, level) {
  const variants = ['circle', 'square'];
  if (level >= 3) variants.push('cube');
  const v = rng.pick(variants);
  if (v === 'circle') {
    const r = rng.int(2, 9), rate = rng.int(1, 5);
    const answer = 2 * r * rate;
    return numericQuestion({
      subtopic: 'app-related-rates', title: 'Expanding circle', difficulty: level,
      prompt: `The radius of a circle is $${r}$ m and is increasing at $${rate}$ m/s. The area is increasing at $k\\pi$ m²/s. Find $k$.`,
      answer, answerDisplay: String(answer),
      hints: ['$A = \\pi r^2$; differentiate with respect to time: $\\frac{dA}{dt} = 2\\pi r \\frac{dr}{dt}$.', `Substitute $r=${r}$ and $\\frac{dr}{dt}=${rate}$; the coefficient of π is what remains.`],
      solution: `$\\frac{dA}{dt} = 2\\pi(${r})(${rate}) = ${answer}\\pi$ m²/s, so $k=${answer}$.`,
      explain: 'Differentiate A = πr² in t: 2πr·dr/dt.',
      mistakes: cleanMistakes([
        { value: r * rate, tag: 'forgot factor 2', reason: 'Differentiating $\\pi r^2$ gives $2\\pi r\\,r\'$, so the coefficient is 2·' + r + '·' + rate + '=' + answer + '.' },
        { value: 2 * rate, tag: 'forgot radius', reason: 'The formula still contains r = ' + r + ': k = 2·r·dr/dt.' },
        { value: 2 * r, tag: 'forgot dr/dt', reason: 'Multiply by the rate dr/dt = ' + rate + ' as well.' },
      ], answer),
      concept: { label: 'Related rates: circle', formula: 'dA/dt = 2πr·dr/dt' },
    });
  }
  if (v === 'square') {
    const s = rng.int(2, 9), rate = rng.int(1, 5);
    const answer = 2 * s * rate;
    return numericQuestion({
      subtopic: 'app-related-rates', title: 'Expanding square', difficulty: level,
      prompt: `A square has side $${s}$ cm, increasing at $${rate}$ cm/s. At what rate is its area increasing, in cm²/s?`,
      answer, answerDisplay: String(answer),
      hints: ['$A=s^2$, so $\\frac{dA}{dt} = 2s\\frac{ds}{dt}$.', `Substitute $s=${s}$ and $\\frac{ds}{dt}=${rate}$.`],
      solution: `$\\frac{dA}{dt} = 2(${s})(${rate}) = ${answer}$ cm²/s.`,
      explain: 'dA/dt = 2s·ds/dt.',
      mistakes: cleanMistakes([
        { value: s * rate, tag: 'forgot factor 2', reason: 'The derivative of s² is 2s, so dA/dt = 2·s·ds/dt.' },
        { value: 2 * rate, tag: 'forgot side length', reason: 'Keep s = ' + s + ' in the formula.' },
        { value: s * s * rate, tag: 'used s²·ds/dt', reason: 'You multiplied by s² instead of differentiating: d(s²)/ds = 2s.' },
      ], answer),
      concept: { label: 'Related rates: square', formula: 'dA/dt = 2s·ds/dt' },
    });
  }
  const s = rng.int(2, 6), rate = rng.int(1, 3);
  const answer = 3 * s * s * rate;
  return numericQuestion({
    subtopic: 'app-related-rates', title: 'Expanding cube', difficulty: level,
    prompt: `A cube has edge length $${s}$ cm, increasing at $${rate}$ cm/s. At what rate is its volume increasing, in cm³/s?`,
    answer, answerDisplay: String(answer),
    hints: ['$V=s^3$, so $\\frac{dV}{dt} = 3s^2\\frac{ds}{dt}$.', `Substitute $s=${s}$ and $\\frac{ds}{dt}=${rate}$.`],
    solution: `$\\frac{dV}{dt} = 3(${s})^2(${rate}) = ${answer}$ cm³/s.`,
    explain: 'dV/dt = 3s²·ds/dt.',
    mistakes: cleanMistakes([
      { value: 3 * s * rate, tag: 'forgot to square s', reason: 'The derivative of s³ is 3s², so square the side length: 3·' + s + '²·' + rate + '=' + answer + '.' },
      { value: s * s * s * rate, tag: 'multiplied by s³', reason: 'Differentiate s³ to get 3s², not s³.' },
      { value: 3 * s * s, tag: 'forgot ds/dt', reason: 'Multiply by ds/dt = ' + rate + ' cm/s.' },
    ], answer),
    concept: { label: 'Related rates: cube', formula: 'dV/dt = 3s²·ds/dt' },
  });
}

function appKinematics(rng, level) {
  const a = rng.nonzero(1, 2), b = rng.int(-3, 3), c = rng.int(-4, 4), d = rng.int(-3, 3);
  const t0 = rng.int(1, 3);
  const askAcc = level >= 2 && rng.chance(0.5);
  const vel = 3 * a * t0 * t0 + 2 * b * t0 + c;
  const acc = 6 * a * t0 + 2 * b;
  const answer = askAcc ? acc : vel;
  return numericQuestion({
    subtopic: 'app-kinematics', title: askAcc ? 'Acceleration from position' : 'Velocity from position', difficulty: level,
    prompt: `A particle moves along a line with position $s(t) = ${texPoly([a, b, c, d], 't')}$ (metres, t in seconds). Find its ${askAcc ? 'acceleration' : 'velocity'} at $t=${t0}$.`,
    answer, answerDisplay: String(answer),
    hints: [askAcc ? 'Acceleration is the derivative of velocity, so differentiate s(t) twice: a(t) = s″(t).' : 'Velocity is the derivative of position: v(t) = s′(t).', `s′(t) = ${texPoly([3 * a, 2 * b, c], 't')}${askAcc ? `; now differentiate again: s″(t) = ${texPoly([6 * a, 2 * b], 't')}.` : '.'}`],
    solution: askAcc ? `$s'(t)=${texPoly([3 * a, 2 * b, c], 't')}$ and $s''(t)=${texPoly([6 * a, 2 * b], 't')}$. At $t=${t0}$: $${answer}$ m/s².` : `$s'(t)=${texPoly([3 * a, 2 * b, c], 't')}$. At $t=${t0}$: $${answer}$ m/s.`,
    explain: askAcc ? 'Acceleration = s″(t).' : 'Velocity = s′(t).',
    mistakes: cleanMistakes([
      askAcc
        ? { value: vel, tag: 'used velocity', reason: `You computed $s'(${t0})=${vel}$. Acceleration is the second derivative $s''(t)=${texPoly([6 * a, 2 * b], 't')}$.` }
        : { value: a * t0 ** 3 + b * t0 * t0 + c * t0 + d, tag: 'used position', reason: `That is $s(${t0})$. Velocity is the derivative $s'(t)=${texPoly([3 * a, 2 * b, c], 't')}$.` },
      askAcc
        ? { value: 6 * a * t0, tag: 'dropped 2b', reason: `The derivative of $${2 * b}t$ is $${2 * b}$, which contributes to acceleration.` }
        : { value: 3 * a * t0 * t0 + 2 * b * t0, tag: 'dropped c', reason: `The derivative of $${c}t$ is $${c}$; do not drop it.` },
      { value: -answer, tag: 'sign slip', reason: 'Recheck the signs when substituting t = ' + t0 + '.' },
    ], answer),
    concept: { label: 'Motion', formula: 'v(t)=s′(t), a(t)=s″(t)' },
  });
}

function appMVT(rng, level) {
  let a = rng.int(-2, 3);
  let b = a + 2 * rng.int(1, 3);
  const c = (a + b) / 2;
  const avgSlope = a + b;
  return numericQuestion({
    subtopic: 'app-mvt', title: 'Mean Value Theorem point', difficulty: level,
    prompt: `For $f(x) = x^2$ on the interval $[${a}, ${b}]$, find the value $c$ guaranteed by the Mean Value Theorem with $f'(c) = \\frac{f(${b}) - f(${a})}{${b} - ${a}}$.`,
    answer: c, answerDisplay: String(c),
    hints: [`The average rate of change is $\\frac{${b}^2 - (${a})^2}{${b} - (${a})} = ${avgSlope}$.`, `Set $f'(c) = 2c$ equal to ${avgSlope} and solve for c.`],
    solution: `$\\frac{f(${b})-f(${a})}{${b}-(${a})} = \\frac{${b * b}-${a * a}}{${b - a}} = ${avgSlope}$. Set $f'(c)=2c=${avgSlope}$: $c=${c}$, which lies in $[${a},${b}]$.`,
    explain: 'Average slope on [a,b] for x² is a+b; 2c = a+b ⇒ c=(a+b)/2.',
    mistakes: cleanMistakes([
      { value: avgSlope, tag: 'forgot to divide by 2', reason: `You found the average slope a+b = ${avgSlope}, but f′(c)=2c, so c = (a+b)/2 = ${c}.` },
      { value: b - a, tag: 'used interval length', reason: 'The interval length is not the average slope. Compute (b²−a²)/(b−a) = a+b first.' },
      { value: (b - a) / 2, tag: 'midpoint offset', reason: `The c-value is measured from 0: c=(a+b)/2=${c}, not half the interval length.` },
    ], c),
    concept: { label: 'Mean Value Theorem', formula: 'f′(c) = (f(b)−f(a))/(b−a)' },
  });
}

// ===========================================================================
// Unit 4 — Integrals
// ===========================================================================
function polyAntideriv(coeffs) {
  // coeffs highest→lowest, returns fractions array [F_lead ... F_const=0]
  const deg = coeffs.length - 1;
  const out = [];
  coeffs.forEach((c, i) => {
    const p = deg - i;
    out.push(frac(c, p + 1));
  });
  out.push(frac(0, 1));
  return out;
}
function evalFracPoly(fcoeffs, x) {
  const deg = fcoeffs.length - 1;
  let sum = frac(0, 1);
  fcoeffs.forEach((c, i) => {
    const p = deg - i;
    sum = fracAdd(sum, fracMul(c, frac(Math.pow(x, p), 1)));
  });
  return sum;
}
function texFracPoly(fcoeffs) {
  return fcoeffs.map((f, i) => ({ c: fracNum(f), p: fcoeffs.length - 1 - i }));
}

function intPoly(rng, level) {
  const a = rng.int(1, 2);
  const b = a + rng.int(1, level >= 3 ? 3 : 2);
  const c2 = rng.nonzero(1, level >= 3 ? 4 : 3), c1 = rng.int(-3, 3), c0 = rng.int(-4, 4);
  const coeffs = [c2, c1, c0];
  const F = polyAntideriv(coeffs);
  const Fb = evalFracPoly(F, b), Fa = evalFracPoly(F, a);
  const answerF = fracSub(Fb, Fa);
  const answer = fracNum(answerF);
  const rawWrong = fracSub(
    frac(c2 * b ** 3 + c1 * b * b + c0 * b, 1),
    frac(c2 * a ** 3 + c1 * a * a + c0 * a, 1),
  );
  const sumWrong = fracAdd(Fb, Fa);
  const integrand = texPoly(coeffs);
  return numericQuestion({
    subtopic: 'int-poly', title: 'Definite integral of a polynomial', difficulty: level,
    prompt: `Evaluate $\\int_{${a}}^{${b}} (${integrand})\\,dx$.`,
    answer, answerDisplay: ansFrac(answerF),
    hints: ['Find an antiderivative term by term using $\\int x^n dx = \\frac{x^{n+1}}{n+1}$, then use $F(b)-F(a)$.', `An antiderivative is $F(x)=${fracNum(F[0]) === 1 ? '' : fracStr(F[0]) === '1' ? '' : texFrac(F[0]) + '\\,'}${F[0].d === 1 ? '' : ''}x^3 + ${texFrac(F[1])}x^2 + ${texFrac(F[2])}x$. Evaluate at ${b} and ${a}.`],
    solution: `An antiderivative is $F(x) = ${['x^3', 'x^2', 'x'].map((t, i) => (F[i].d === 1 && F[i].n === 1 ? t : `${texFrac(F[i])}${t}`)).join(' + ')}$. Then $F(${b}) = ${texFrac(Fb)}$ and $F(${a}) = ${texFrac(Fa)}$, so the integral is $F(${b}) - F(${a}) = ${texFrac(answerF)}$.`,
    explain: 'Integrate term by term, evaluate at b and a, and subtract.',
    mistakes: cleanMistakes([
      { value: fracNum(Fb), tag: 'forgot F(a)', reason: `You evaluated the antiderivative only at the upper limit. A definite integral is $F(${b}) - F(${a}) = ${texFrac(answerF)}$.` },
      { value: fracNum(sumWrong), tag: 'added F(a) instead of subtracting', reason: `The Fundamental Theorem says $F(${b}) - F(${a})$, not $F(${b}) + F(${a})$.` },
      { value: fracNum(rawWrong), tag: 'did not divide by new exponent', reason: 'To integrate $x^n$, divide by $n+1$ after raising the power. Multiplying by the old exponent gives the wrong antiderivative.' },
    ], answer),
    concept: { label: 'Fundamental Theorem of Calculus', formula: '∫ₐᵇ f = F(b) − F(a)' },
  });
}

function intUSub(rng, level) {
  const b = rng.int(1, 3), c = rng.int(1, 4), n = level >= 3 ? 2 : 1, k = rng.int(1, 4);
  const x2 = b * b + c;
  const Fb = frac(k * (x2 ** (n + 1) - c ** (n + 1)), 2 * (n + 1));
  const answer = fracNum(Fb);
  const noHalf = frac(k * (x2 ** (n + 1) - c ** (n + 1)), n + 1);
  const noPlusOne = frac(k * (x2 ** n - c ** n), 2 * n);
  const upperOnly = frac(k * x2 ** (n + 1), 2 * (n + 1));
  return numericQuestion({
    subtopic: 'int-u-sub', title: 'u-substitution with a power', difficulty: level,
    prompt: `Evaluate $\\int_0^{${b}} ${k === 1 ? '' : k}x\\,(x^2 + ${c})^{${n}}\\,dx$.`,
    answer, answerDisplay: ansFrac(Fb),
    hints: [`Let $u = x^2 + ${c}$. Then $du = 2x\\,dx$, so $${k === 1 ? '' : k}x\\,dx = ${k === 1 ? '' : k}\\frac{du}{2}$.`, `The limits become $u=${c}$ (at x=0) and $u=${x2}$ (at x=${b}). Integrate $\\frac{${k === 1 ? 1 : k}}{2}u^{${n}}$ from ${c} to ${x2}.`],
    solution: `Let $u=x^2+${c}$, $du=2x\\,dx$. Then $\\int_0^{${b}} ${k === 1 ? '' : k}x(x^2+${c})^{${n}}dx = \\frac{${k === 1 ? 1 : k}}{2}\\int_{${c}}^{${x2}} u^{${n}}\\,du = \\frac{${k === 1 ? 1 : k}}{${2 * (n + 1)}}[u^{${n + 1}}]_{${c}}^{${x2}} = ${texFrac(Fb)}$.`,
    explain: 'u = x² + c, du = 2x dx; remember the 1/2 and the lower limit u = c.',
    mistakes: cleanMistakes([
      { value: fracNum(noHalf), tag: 'forgot du = 2x dx', reason: `Because $du = 2x\\,dx$, the x dx factor contributes an extra 1/2. Without it you get ${fracStr(noHalf)} instead of ${fracStr(Fb)}.` },
      { value: fracNum(noPlusOne), tag: 'wrong power after integrating', reason: `Integrating $u^{${n}}$ raises the power to ${n + 1} and divides by ${n + 1}.` },
      { value: fracNum(upperOnly), tag: 'forgot lower limit', reason: `The limits in u are $${c}$ to $${x2}$; subtract the value at $u=${c}$.` },
    ], answer),
    concept: { label: 'u-substitution', formula: 'u = x² + c, du = 2x dx' },
  });
}

function intTrig(rng, level) {
  const forms = ['sin-half', 'sin-pi', 'sin-cos'];
  const form = rng.pick(forms);
  const k = rng.int(1, 6);
  if (form === 'sin-half') {
    return numericQuestion({
      subtopic: 'int-trig', title: 'Integral of sine', difficulty: level,
      prompt: `Evaluate $\\int_0^{\\pi/2} ${k}\\sin x\\,dx$.`,
      answer: k, answerDisplay: String(k),
      hints: ['An antiderivative of $\\sin x$ is $-\\cos x$.', `Evaluate $-${k}\\cos x$ from 0 to π/2: $\\cos(\\pi/2)=0$ and $\\cos 0=1$.`],
      solution: `$\\int_0^{\\pi/2} ${k}\\sin x\\,dx = [-${k}\\cos x]_0^{\\pi/2} = -${k}(0) - (-${k}(1)) = ${k}$.`,
      explain: '∫₀^{π/2} sin x dx = 1; scale by k.',
      mistakes: cleanMistakes([
        { value: 2 * k, tag: 'used interval [0,π]', reason: 'Over [0, π/2], cos goes from 1 to 0, giving 1 × k. Factor 2 would come from [0, π].' },
        { value: -k, tag: 'sign error', reason: '$-\\cos(\\pi/2) - (-\\cos 0) = 0 + 1 = 1$, so the result is positive.' },
        { value: 0, tag: 'cos 0 mistaken', reason: 'cos 0 = 1, not 0.' },
      ], k),
      concept: { label: 'Sine integral', formula: '∫₀^(π/2) sin x dx = 1' },
    });
  }
  if (form === 'sin-pi') {
    const ans = 2 * k;
    return numericQuestion({
      subtopic: 'int-trig', title: 'Integral of sine over a full half-wave', difficulty: level,
      prompt: `Evaluate $\\int_0^{\\pi} ${k}\\sin x\\,dx$.`,
      answer: ans, answerDisplay: String(ans),
      hints: ['Antiderivative: $-\\cos x$.', 'At π, cos π = −1; at 0, cos 0 = 1. The difference is −(−1) − (−1) = 2, times k.'],
      solution: `$[-${k}\\cos x]_0^{\\pi} = -${k}(-1) - (-${k}(1)) = ${k} + ${k} = ${ans}$.`,
      explain: 'The area under one arch of sin x is 2; scale by k.',
      mistakes: cleanMistakes([
        { value: k, tag: 'forgot factor 2', reason: 'On [0, π], both halves of the arch contribute: cos π = −1 and cos 0 = 1 give a difference of 2, not 1.' },
        { value: -ans, tag: 'sign error', reason: 'sin x is positive on (0, π), so the integral must be positive.' },
        { value: 0, tag: 'assumed cancellation', reason: 'sin x does not change sign on (0, π); nothing cancels.' },
      ], ans),
      concept: { label: 'Sine arch', formula: '∫₀^π sin x dx = 2' },
    });
  }
  const f = frac(k, 2);
  return numericQuestion({
    subtopic: 'int-trig', title: 'Integral of sin x cos x', difficulty: level,
    prompt: `Evaluate $\\int_0^{\\pi/2} ${k}\\sin x\\cos x\\,dx$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: ['Use $\\sin x\\cos x = \\frac{1}{2}\\sin(2x)$, or substitute $u=\\sin x$ with $du=\\cos x\\,dx$.', `With $u=\\sin x$, the integral is $${k === 1 ? '' : k}\\int_0^1 u\\,du = ${k === 1 ? '' : k}\\cdot\\frac{1}{2}$.`],
    solution: `Let $u=\\sin x$, $du=\\cos x\\,dx$. Then $\\int_0^{\\pi/2} ${k}\\sin x\\cos x\\,dx = ${k === 1 ? '' : k}\\int_0^1 u\\,du = ${k === 1 ? '' : k}\\cdot\\frac12 = ${texFrac(f)}$.`,
    explain: 'Substitute u = sin x; the integral becomes k∫₀¹ u du = k/2.',
    mistakes: cleanMistakes([
      { value: k, tag: 'missing 1/2', reason: '∫₀¹ u du = 1/2, so the answer is k/2, not k.' },
      { value: 0, tag: 'thought it cancels', reason: 'sin x and cos x are both positive on (0, π/2), so the integral is positive.' },
      { value: fracNum(frac(k, 4)), tag: 'extra 1/2', reason: 'The substitution u = sin x has du = cos x dx with no extra constant; ∫₀¹ u du = 1/2, giving k/2.' },
    ], fracNum(f)),
    concept: { label: 'Sine-cosine integral', formula: '∫₀^(π/2) sin x cos x dx = 1/2' },
  });
}

function intExpLog(rng, level) {
  if (level >= 2 && rng.chance(0.5)) {
    const k = rng.int(1, 5) * 2; // even so k/2 integer
    const f = frac(k, 2);
    return numericQuestion({
      subtopic: 'int-log-exp', title: 'Exponential with a linear exponent', difficulty: level,
      prompt: `If $\\int_0^1 ${k}e^{2x}\\,dx = c(e^2 - 1)$, find $c$.`,
      answer: fracNum(f), answerDisplay: ansFrac(f),
      hints: ['Substitute $u=2x$, $du=2\\,dx$, so $dx=du/2$.', `The integral becomes $\\frac{${k}}{2}\\int_0^2 e^u\\,du = \\frac{${k}}{2}(e^2 - 1)$.`],
      solution: `Let $u=2x$: $\\int_0^1 ${k}e^{2x}dx = \\frac{${k}}{2}\\int_0^2 e^u du = \\frac{${k}}{2}(e^2-1)$, so $c=${texFrac(f)}$.`,
      explain: 'u = 2x gives a factor 1/2; ∫ e^u du = e^u.',
      mistakes: cleanMistakes([
        { value: k, tag: 'forgot du factor', reason: `$du=2\\,dx$ gives a factor $1/2$, so $c=${k}/2$.` },
        { value: 2 * k, tag: 'multiplied instead of dividing', reason: 'dx = du/2, so divide by 2, not multiply.' },
        { value: fracNum(frac(k, 4)), tag: 'double-counted 1/2', reason: `Substituting $u=2x$ contributes one factor 1/2; ∫₀² e^u du = e²−1. So c=${k}/2.` },
      ], fracNum(f)),
      concept: { label: 'Exponential integral', formula: '∫ e^(2x) dx = ½ e^(2x)' },
    });
  }
  const m = rng.int(1, 5), k = rng.int(1, 6);
  const answer = k * m;
  return numericQuestion({
    subtopic: 'int-log-exp', title: 'Integral giving a logarithm', difficulty: level,
    prompt: `Evaluate $\\int_1^{e^{${m}}} \\frac{${k}}{x}\\,dx$.`,
    answer, answerDisplay: String(answer),
    hints: ['An antiderivative of $1/x$ is $\\ln x$.', `Evaluate $${k}\\ln x$ from 1 to $e^{${m}}$; use $\\ln(e^{${m}})=${m}$ and $\\ln 1=0$.`],
    solution: `$\\int_1^{e^{${m}}} \\frac{${k}}{x}dx = [${k}\\ln x]_1^{e^{${m}}} = ${k}\\cdot ${m} - 0 = ${answer}$.`,
    explain: '∫(1/x) dx = ln x; ln(e^m) = m.',
    mistakes: cleanMistakes([
      { value: k, tag: 'ignored exponent m', reason: `The upper limit is $e^{${m}}$, so $\\ln x$ evaluates to ln(e^${m}) = ${m}, not 1. Multiply by k.` },
      { value: fracNum(frac(k, m)), tag: 'divided by m', reason: 'ln(e^m) = m is a multiplier, not a divisor.' },
      { value: k + m, tag: 'added instead of multiplying', reason: `$${k}\\ln(e^{${m}}) = ${k}\\cdot ${m}$, not ${k}+${m}.` },
    ], answer),
    concept: { label: 'Reciprocal integral', formula: '∫ₐᵇ dx/x = ln(b/a)' },
  });
}

function intAreaBetween(rng, level) {
  const k = rng.int(2, level >= 3 ? 8 : 6);
  const f = frac(k ** 3, 6);
  const answer = fracNum(f);
  return numericQuestion({
    subtopic: 'int-area', title: 'Area between a line and a parabola', difficulty: level,
    prompt: `Find the area of the region enclosed by $y = x^2$ and $y = ${kx(k)}$.`,
    answer, answerDisplay: ansFrac(f),
    hints: ['Find the intersections: set $x^2=' + k + 'x$.', `The curves meet at $x=0$ and $x=${k}$; between them the line $y=${kx(k)}$ lies above $y=x^2$. Integrate $(${kx(k)} - x^2)$ from 0 to ${k}.`],
    solution: `Intersections: $x^2=${kx(k)} \\Rightarrow x=0, ${k}$. Area $=\\int_0^{${k}} (${kx(k)} - x^2)\\,dx = \\left[\\frac{${kx(k)}^2}{2} - \\frac{x^3}{3}\\right]_0^{${k}} = \\frac{${k ** 3}}{2} - \\frac{${k ** 3}}{3} = \\frac{${k ** 3}}{6} = ${texFrac(f)}$.`,
    explain: `Area = ∫₀ᵏ (kx − x²) dx = k³/6 for k = ${k}.`,
    mistakes: cleanMistakes([
      { value: -answer, tag: 'wrong order of subtraction', reason: 'The line is above the parabola on (0, k); integrate (line − parabola), which is positive.' },
      { value: k ** 3 / 2, tag: 'dropped x² term', reason: `You integrated only the line. You must subtract the parabola: k³/2 − k³/3 = k³/6.` },
      { value: k ** 3 / 3, tag: 'wrong linear term', reason: 'The integral of kx is kx²/2, not kx²; at x = k this gives k³/2, and k³/2 − k³/3 = k³/6.' },
    ], answer),
    concept: { label: 'Area between curves', formula: '∫₀ᵏ (kx − x²) dx = k³/6' },
  });
}

function intAverage(rng, level) {
  const B = rng.int(2, 5), a = rng.nonzero(1, 3), b = rng.int(0, 4);
  const f = fracAdd(frac(a * B * B, 3), frac(b, 1));
  const endpointAvg = frac(a * B * B + 2 * b, 2);
  const noDiv = fracAdd(frac(a * B ** 3, 3), frac(b * B, 1));
  return numericQuestion({
    subtopic: 'int-average', title: 'Average value of a function', difficulty: level,
    prompt: `Find the average value of $f(x) = ${a}x^2 + ${b}$ on the interval $[0, ${B}]$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: ['Average value on [a,b] is $\\frac{1}{b-a}\\int_a^b f(x)\\,dx$.', `Here it is $\\frac{1}{${B}}\\int_0^{${B}} (${a}x^2 + ${b})\\,dx$.`],
    solution: `$\\frac{1}{${B}}\\int_0^{${B}} (${a}x^2 + ${b})dx = \\frac{1}{${B}}\\left[\\frac{${a}x^3}{3} + ${b}x\\right]_0^{${B}} = \\frac{${a * B * B + b}}{${B}} = ${texFrac(f)}$.`,
    explain: 'Integrate and divide by the interval length B.',
    mistakes: cleanMistakes([
      { value: fracNum(endpointAvg), tag: 'used average of endpoints', reason: 'Averaging f(a) and f(b) works for linear functions, not x². Integrate over the interval and divide by its length.' },
      { value: fracNum(noDiv), tag: 'forgot to divide by interval length', reason: `You computed the integral; the average value divides by $${B}-0=${B}$.` },
      { value: fracNum(frac(a * B * B, 3)), tag: 'dropped constant b', reason: `The constant term ${b} averages to ${b}; it must stay.` },
    ], fracNum(f)),
    concept: { label: 'Average value', formula: 'avg = 1/(b−a) ∫ₐᵇ f' },
  });
}

function intFTC(rng, level) {
  const a = rng.int(1, 3), k = rng.nonzero(1, 4), c = rng.int(-4, 4);
  const x0 = rng.nonzero(1, 2);
  if (level >= 3) {
    const inner = x0 * x0;
    const fInner = inner ** 3 + k * inner + c;
    const answer = fInner * 2 * x0;
    return numericQuestion({
      subtopic: 'int-ftc', title: 'FTC with a variable upper limit', difficulty: level,
      prompt: `If $F(x) = \\int_{${a}}^{x^2} (t^3 + ${k}t${c === 0 ? '' : texSigned(c)})\\,dt$, find $F'(${x0})$.`,
      answer, answerDisplay: String(answer),
      hints: ['FTC part 1: $\\frac{d}{dx}\\int_a^{g(x)} f(t)dt = f(g(x))\\,g\'(x)$.', `Here $g(x)=x^2$, so $F'(x) = ((x^2)^3 + ${kx(k)}^2${c === 0 ? '' : texSigned(c)})\\cdot 2x$. At $x=${x0}$, $x^2=${inner}$.`],
      solution: `$F'(x) = ((x^2)^3 + ${kx(k)}^2${c === 0 ? '' : texSigned(c)})\\cdot 2x$. At $x=${x0}$: $(${inner}^3 + ${k}(${inner})${c === 0 ? '' : texSigned(c)})\\cdot ${2 * x0} = ${fInner}\\cdot ${2 * x0} = ${answer}$.`,
      explain: 'FTC plus the chain rule for the upper limit x².',
      mistakes: cleanMistakes([
        { value: fInner, tag: 'forgot chain rule', reason: `You evaluated $f(x^2)$ but forgot to multiply by the derivative of $x^2$, which is $2x=${2 * x0}$.` },
        { value: x0 ** 3 + k * x0 + c, tag: 'used x instead of x²', reason: `The upper limit is $x^2$, so the integrand is evaluated at $t=x^2=${inner}$, not $t=${x0}$.` },
        { value: 3 * inner ** 2 + k, tag: 'differentiated integrand', reason: 'Differentiate the integral with respect to its upper limit (FTC); do not differentiate the integrand in t.' },
      ], answer),
      concept: { label: 'FTC + chain rule', formula: 'd/dx ∫ₐ^{g(x)} f(t)dt = f(g(x))g′(x)' },
    });
  }
  const answer = x0 ** 3 + k * x0 + c;
  return numericQuestion({
    subtopic: 'int-ftc', title: 'Fundamental Theorem, part 1', difficulty: level,
    prompt: `If $F(x) = \\int_{${a}}^{x} (t^3 + ${k}t${c === 0 ? '' : texSigned(c)})\\,dt$, find $F'(${x0})$.`,
    answer, answerDisplay: String(answer),
    hints: ['FTC part 1: the derivative of $\\int_a^x f(t)dt$ is $f(x)$.', `So $F'(x) = x^3 + ${kx(k)}${c === 0 ? '' : texSigned(c)}$; substitute $x=${x0}$.`],
    solution: `By the Fundamental Theorem, $F'(x) = x^3 + ${kx(k)}${c === 0 ? '' : texSigned(c)}$. At $x=${x0}$: $${x0}^3 + ${k}(${x0})${c === 0 ? '' : texSigned(c)} = ${answer}$.`,
    explain: 'FTC part 1 undoes the integral: F′(x) = f(x).',
    mistakes: cleanMistakes([
      { value: a ** 3 + k * a + c, tag: 'used lower limit a', reason: 'The lower limit is a constant; differentiating with respect to the upper limit x gives f(x), not f(a).' },
      { value: 3 * x0 * x0 + k, tag: 'differentiated integrand', reason: 'You differentiated f(x). FTC says F′(x) = f(x) itself.' },
      { value: 0, tag: 'assumed integral differentiates to 0', reason: 'F(x) is an accumulation function, not a constant; its derivative is the integrand.' },
    ], answer),
    concept: { label: 'FTC part 1', formula: 'd/dx ∫ₐˣ f(t)dt = f(x)' },
  });
}

// ===========================================================================
// Unit 5 — Techniques & Applications
// ===========================================================================
function intByParts(rng, level) {
  const k = rng.int(1, 7);
  const form = rng.chance(0.5) ? 'xe' : 'ln';
  if (form === 'xe') {
    return numericQuestion({
      subtopic: 'int-by-parts', title: 'Integration by parts: x eˣ', difficulty: level,
      prompt: `Evaluate $\\int_0^1 ${kx(k)} e^x\\,dx$.`,
      answer: k, answerDisplay: String(k),
      hints: ['Let $u=x$, $dv=e^x dx$. Then $du=dx$, $v=e^x$ and $\\int x e^x dx = (x-1)e^x$.', `Evaluate $${k}(x-1)e^x$ from 0 to 1: at x=1 it is 0; at x=0 it is $-${k}$.`],
      solution: `$\\int x e^x dx = (x-1)e^x$. So $\\int_0^1 x e^x dx = (0\\cdot e) - (-1\\cdot 1) = 1$; multiply by ${k}: ${k}.`,
      explain: 'Integration by parts gives (x−1)eˣ; boundary values give 1.',
      mistakes: cleanMistakes([
        { value: k * (Math.E - 1), tag: 'ignored boundary at 0', reason: `At the lower limit $x=0$, $(x-1)e^x = -1$, and subtracting it adds 1. That's why the integral is ${k}, not ${k}(e-1).` },
        { value: Math.round(k * Math.E), tag: 'multiplied by e', reason: `$(x-1)e^x$ vanishes at x=1; all contribution comes from x=0, giving ${k}, not k·e.` },
        { value: 0, tag: 'thought it vanishes', reason: 'The lower limit contributes $-(-1)=1$, so the integral is not 0.' },
      ], k),
      concept: { label: 'Parts: x eˣ', formula: '∫ x eˣ dx = (x−1)eˣ' },
    });
  }
  return numericQuestion({
    subtopic: 'int-by-parts', title: 'Integration by parts: ln x', difficulty: level,
    prompt: `Evaluate $\\int_1^e ${k}\\ln x\\,dx$.`,
    answer: k, answerDisplay: String(k),
    hints: ['Use parts with $u=\\ln x$, $dv=dx$: $\\int \\ln x dx = x\\ln x - x$.', `Evaluate $${k}(x\\ln x - x)$ from 1 to e: at $x=e$ it is $0$; at $x=1$ it is $-1$, so subtracting gives $1$.`],
    solution: `$\\int \\ln x\\,dx = x\\ln x - x$. From 1 to e: $(e\\cdot 1 - e) - (1\\cdot 0 - 1) = 0 - (-1) = 1$; multiply by ${k}: ${k}.`,
    explain: '∫₁ᵉ ln x dx = 1; scale by k.',
    mistakes: cleanMistakes([
      { value: Math.round(k * Math.E), tag: 'forgot the −x term', reason: 'The antiderivative of ln x is x ln x − x. The −x part is exactly what makes the boundary difference 1.' },
      { value: k * (Math.E - 1), tag: 'used x ln x only', reason: 'Integrating ln x gives x ln x − x, not x ln x; the −x term changes the value to k.' },
      { value: 0, tag: 'e − e = 0 only', reason: 'At x=1, x ln x − x = −1; subtracting it gives +1.' },
    ], k),
    concept: { label: 'Parts: ln x', formula: '∫ ln x dx = x ln x − x' },
  });
}

function intTrigPower(rng, level) {
  const k = rng.int(1, 8);
  if (level >= 3 && rng.chance(0.5)) {
    const f = frac(k, 2);
    return numericQuestion({
      subtopic: 'int-trig-power', title: 'Half-angle integral', difficulty: level,
      prompt: `If $\\int_0^{\\pi} ${k}\\sin^2 x\\,dx = c\\pi$, find $c$.`,
      answer: fracNum(f), answerDisplay: ansFrac(f),
      hints: ['Use the half-angle identity $\\sin^2 x = \\frac{1-\\cos 2x}{2}$.', `$\\int_0^{\\pi} \\frac{1-\\cos 2x}{2}dx = \\frac{\\pi}{2} - 0 = \\frac{\\pi}{2}$; multiply by ${k}.`],
      solution: `$\\int_0^{\\pi} ${k}\\sin^2 x\\,dx = ${k}\\int_0^{\\pi} \\frac{1-\\cos 2x}{2}dx = ${k}\\left[\\frac{x}{2} - \\frac{\\sin 2x}{4}\\right]_0^{\\pi} = ${k}\\cdot\\frac{\\pi}{2} = ${texFrac(f)}\\pi$, so $c=${texFrac(f)}$.`,
      explain: 'sin²x averages to 1/2 over a period; ∫₀^π sin²x dx = π/2.',
      mistakes: cleanMistakes([
        { value: k, tag: 'forgot half-angle 1/2', reason: '$\\sin^2 x = (1-\\cos 2x)/2$; the 1/2 is essential, giving $c=k/2$.' },
        { value: fracNum(frac(k, 4)), tag: 'extra 1/2 from 2x?', reason: 'The cos 2x term integrates to zero over [0, π]; only the constant 1/2 times interval length π survives, so $c=k/2$.' },
        { value: 0, tag: 'thought it cancels', reason: 'sin² x ≥ 0 and is not zero on (0, π), so the integral is positive.' },
      ], fracNum(f)),
      concept: { label: 'Half-angle', formula: 'sin²x = (1−cos 2x)/2' },
    });
  }
  const f = frac(k, 2);
  return numericQuestion({
    subtopic: 'int-trig-power', title: 'Trig product integral', difficulty: level,
    prompt: `Evaluate $\\int_0^{\\pi/2} ${k}\\sin x\\cos x\\,dx$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: ['Use $\\sin x\\cos x = \\frac{1}{2}\\sin 2x$, or substitute $u = \\sin x$ with $du = \\cos x\\,dx$.', `With $u=\\sin x$, the limits become $0$ to $1$ and the integral is $${k}\\int_0^1 u\\,du = \\frac{${k}}{2}$.`],
    solution: `Let $u=\\sin x$: $\\int_0^{\\pi/2} ${k}\\sin x\\cos x\\,dx = ${k}\\int_0^1 u\\,du = \\frac{${k}}{2}$.`,
    explain: 'u = sin x gives k∫₀¹ u du = k/2.',
    mistakes: cleanMistakes([
      { value: k, tag: 'missing 1/2', reason: '∫₀¹ u du = 1/2, so the answer is k/2.' },
      { value: fracNum(frac(k, 4)), tag: 'extra 1/2', reason: 'After u = sin x, the integral is simply k∫₀¹ u du = k/2.' },
      { value: 0, tag: 'thought it cancels', reason: 'Both factors are positive on (0, π/2), so no cancellation.' },
    ], fracNum(f)),
    concept: { label: 'Double-angle', formula: 'sin x cos x = ½ sin 2x' },
  });
}

function intPartialFractions(rng, level) {
  const p = rng.int(1, 3);
  const q = p + rng.int(1, 4);
  const k = rng.int(1, 5);
  const fA = frac(k, q - p);
  return numericQuestion({
    subtopic: 'int-partial', title: 'Partial-fraction constant', difficulty: level,
    prompt: `Find the constant $A$ in $\\frac{${k}}{(x+${p})(x+${q})} = \\frac{A}{x+${p}} + \\frac{B}{x+${q}}$.`,
    answer: fracNum(fA), answerDisplay: ansFrac(fA),
    hints: ['Multiply both sides by the denominator: $' + k + ' = A(x+' + q + ') + B(x+' + p + ')$.', `Cover-up: set $x=-${p}$ to kill B. Then $A(${q}-${p}) = ${k}$.`],
    solution: `Multiply by $(x+${p})(x+${q})$: $${k} = A(x+${q}) + B(x+${p})$. Setting $x=-${p}$ gives $A(${q}-${p}) = ${k}$, so $A = \\frac{${k}}{${q - p}} = ${texFrac(fA)}$.`,
    explain: `Cover up (x+${p}) and evaluate at x = −${p}: A = ${k}/(${q}−${p}) = ${texFrac(fA)}.`,
    mistakes: cleanMistakes([
      { value: fracNum(frac(k, p - q)), tag: 'sign error in q − p', reason: `At $x=-${p}$, the factor $x+${q}$ equals $${q} - ${p} = ${q - p}$, not ${p - q}.` },
      { value: fracNum(frac(k, p + q)), tag: 'added instead of subtracted', reason: `At $x=-${p}$, $x+${q} = ${q} - ${p}$, not ${q}+${p}.` },
      { value: fracNum(frac(k * (q - p), 1)), tag: 'multiplied instead of dividing', reason: `The equation is $A(${q - p}) = ${k}$, so divide by ${q - p}, giving ${texFrac(fA)}.` },
    ], fracNum(fA)),
    concept: { label: 'Cover-up method', formula: `A = k/(q−p)` },
  });
}

function intVolumeDisk(rng, level) {
  const k = rng.int(1, 4), b = rng.int(1, level >= 3 ? 5 : 4);
  const fV = frac(k * k * b * b, 2);
  const answer = fracNum(fV);
  return numericQuestion({
    subtopic: 'int-volume', title: 'Volume of a solid of revolution', difficulty: level,
    prompt: `The region under $y = ${k}\\sqrt{x}$ from $x=0$ to $x=${b}$ is rotated about the x-axis. Its volume is $c\\pi$. Find $c$.`,
    answer, answerDisplay: ansFrac(fV),
    hints: ['Disk method: $V = \\pi\\int_a^b y^2\\,dx$.', `Here $y^2 = ${k * k}x$, so $V/\\pi = \\int_0^{${b}} ${k * k}x\\,dx$.`],
    solution: `$V = \\pi\\int_0^{${b}} (${k}\\sqrt{x})^2dx = \\pi\\int_0^{${b}} ${k * k}x\\,dx = \\pi\\cdot ${k * k}\\cdot\\frac{${b}^2}{2} = ${texFrac(fV)}\\pi$, so $c=${texFrac(fV)}$.`,
    explain: 'V = π∫ y² dx = π∫ k²x dx = π k²b²/2.',
    mistakes: cleanMistakes([
      { value: k * k * b * b, tag: 'forgot 1/2 from integrating x', reason: `∫₀ᵇ x dx = b²/2, so $c = k²b²/2 = ${texFrac(fV)}$, not $k²b²$.` },
      { value: fracNum(frac(k * b * b, 2)), tag: 'forgot to square k', reason: `In the disk method you square $y=${k}\\sqrt{x}$: $y^2 = ${k * k}x$, not ${kx(k)}$.` },
      { value: fracNum(frac(k * k * b, 2)), tag: 'integrated x as x²/2 wrong limit', reason: `∫₀ᵇ k²x dx = k²b²/2; the b must be squared.` },
    ], answer),
    concept: { label: 'Disk method', formula: 'V = π∫ₐᵇ f(x)² dx' },
  });
}

function intImproper(rng, level) {
  const p = rng.int(2, level >= 3 ? 4 : 3), k = rng.int(1, 7);
  const f = frac(k, p - 1);
  const answer = fracNum(f);
  return numericQuestion({
    subtopic: 'int-improper', title: 'Improper integral of a power', difficulty: level,
    prompt: `Evaluate $\\int_1^{\\infty} \\frac{${k}}{x^{${p}}}\\,dx$.`,
    answer, answerDisplay: ansFrac(f),
    hints: [`For $${p} \\ne 1$, an antiderivative of $x^{-${p}}$ is $\\frac{x^{1-${p}}}{1-${p}}$.`, `Evaluate $\\lim_{R\\to\\infty} \\left[\\frac{${kx(k)}^{1-${p}}}{1-${p}}\\right]_1^R$: the upper limit vanishes because $1-${p}<0$.`],
    solution: `$\\int_1^{\\infty} ${kx(k)}^{-${p}}dx = \\lim_{R\\to\\infty}\\left[\\frac{${k}}{1-${p}}x^{1-${p}}\\right]_1^R = 0 - \\frac{${k}}{1-${p}} = \\frac{${k}}{${p - 1}} = ${texFrac(f)}$.`,
    explain: `∫₁^∞ k/x^p dx = k/(p−1) for p > 1.`,
    mistakes: cleanMistakes([
      { value: fracNum(frac(k, p)), tag: 'divided by p instead of p−1', reason: `The antiderivative is $\\frac{k}{1-${p}}x^{1-${p}}$; evaluating at 1 gives $-\\frac{${k}}{1-${p}} = \\frac{${k}}{${p - 1}}$, not k/p.` },
      { value: fracNum(frac(k, p + 1)), tag: 'sign/exponent slip', reason: `For $p=${p}>1$, the value is $k/(p-1)=${k}/${p - 1}$.` },
      { value: k * (p - 1), tag: 'multiplied instead of dividing', reason: `The integral equals $k/(p-1)=${texFrac(f)}$; you multiplied by p−1.` },
    ], answer),
    concept: { label: 'Improper power integral', formula: '∫₁^∞ dx/xᵖ = 1/(p−1), p>1' },
  });
}

function intArcLength(rng, level) {
  const b = rng.pick(level >= 3 ? [3, 8] : [3]);
  const f = frac(2 * ((b + 1) * Math.sqrt(b + 1) - 1), 3);
  const answer = fracNum(f);
  const noRoot = frac(2 * (b + 1) - 2, 3);
  return numericQuestion({
    subtopic: 'int-arc', title: 'Arc length of a power curve', difficulty: level,
    prompt: `Find the arc length of $y = \\frac{2}{3}x^{3/2}$ from $x = 0$ to $x = ${b}$.`,
    answer, answerDisplay: ansFrac(f),
    hints: ['Arc length: $L = \\int_a^b \\sqrt{1+(y\')^2}\\,dx$.', `$y' = x^{1/2}$, so $1+(y')^2 = 1+x$ and $L = \\int_0^{${b}} \\sqrt{1+x}\\,dx$.`],
    solution: `$y'=\\sqrt{x}$, so $L=\\int_0^{${b}} \\sqrt{1+x}\\,dx = \\left[\\frac{2}{3}(1+x)^{3/2}\\right]_0^{${b}} = \\frac{2}{3}((${b + 1})^{3/2}-1) = ${texFrac(f)}$.`,
    explain: `y′ = √x; integrate √(1+x) from 0 to ${b}.`,
    mistakes: cleanMistakes([
      { value: fracNum(noRoot), tag: 'dropped square root', reason: `$\\sqrt{1+(y')^2} = \\sqrt{1+x}$, not $1+x$; integrating without the root gives ${fracStr(noRoot)} instead of ${fracStr(f)}.` },
      { value: fracNum(frac(2 * (b + 1) * Math.sqrt(b + 1), 3)), tag: 'forgot lower limit', reason: `At x=0, $\\frac{2}{3}(1+x)^{3/2}=\\frac{2}{3}$, so subtract $\\frac{2}{3}$ from the upper value.` },
      { value: fracNum(frac(2 * b * Math.sqrt(b), 3)), tag: 'forgot +1 under root?', reason: `The integrand is $\\sqrt{1+x}$, not $\\sqrt{x}$; the +1 comes from the 1 in the arc-length formula.` },
    ], answer),
    concept: { label: 'Arc length', formula: 'L = ∫ₐᵇ √(1+(y′)²) dx' },
  });
}

// ===========================================================================
// Unit 6 — Series
// ===========================================================================
function seriesGeomFinite(rng, level) {
  const r = level >= 3 && rng.chance(0.4) ? 3 : 2;
  const terms = rng.int(4, level >= 3 ? 6 : 5);
  const a = rng.int(1, 4);
  const answer = a * (r ** terms - 1) / (r - 1);
  return numericQuestion({
    subtopic: 'series-geom-finite', title: 'Finite geometric sum', difficulty: level,
    prompt: `Evaluate $\\sum_{n=0}^{${terms - 1}} ${a}\\cdot ${r}^{\\,n}$.`,
    answer, answerDisplay: String(answer),
    hints: [`Finite geometric sum: $\\sum_{n=0}^{N-1} a r^n = a\\frac{r^N-1}{r-1}$.`, `Here $a=${a}$, $r=${r}$, $N=${terms}$: compute $${a}\\frac{${r}^{${terms}}-1}{${r}-1}$.`],
    solution: `The sum has ${terms} terms with first term ${a} and ratio ${r}. $S = ${a}\\frac{${r}^{${terms}}-1}{${r}-1} = ${a}\\cdot\\frac{${r ** terms}-1}{${r - 1}} = ${answer}$.`,
    explain: `Use a(r^N − 1)/(r − 1) with N = ${terms}.`,
    mistakes: cleanMistakes([
      { value: a * (r ** terms - 1), tag: 'forgot to divide by r−1', reason: `The geometric formula includes a factor $\\frac{1}{r-1} = \\frac{1}{${r - 1}}$; dividing gives ${answer}.` },
      { value: a * r ** terms, tag: 'counted one extra term', reason: `The sum runs from n=0 to n=${terms - 1} (that is ${terms} terms), so the highest power is $${r}^{${terms - 1}}$, not $${r}^{${terms}}$.` },
      { value: a * (r ** (terms - 1) - 1) / (r - 1), tag: 'off-by-one in N', reason: 'There are N terms for n=0,...,N−1; with the last exponent ' + (terms - 1) + ', N = ' + terms + '.' },
    ], answer),
    concept: { label: 'Finite geometric series', formula: 'Σ_{n=0}^{N−1} arⁿ = a(r^N−1)/(r−1)' },
  });
}

function seriesGeomInfinite(rng, level) {
  const ratios = [[1, 2], [1, 3], [2, 3], [1, 4], [3, 4], [2, 5]];
  const [p, q] = rng.pick(ratios);
  const a = rng.int(1, 6);
  const f = frac(a * q, q - p);
  const answer = fracNum(f);
  return numericQuestion({
    subtopic: 'series-geom-infinite', title: 'Infinite geometric series', difficulty: level,
    prompt: `Evaluate $\\sum_{n=0}^{\\infty} ${a}\\left(\\frac{${p}}{${q}}\\right)^n$.`,
    answer, answerDisplay: ansFrac(f),
    hints: ['Geometric series with ratio r converges when |r|<1 and then sums to a/(1−r).', `Here r = ${p}/${q}, so 1−r = ${q - p}/${q} and the sum is ${a}/(${q - p}/${q}) = ${a * q}/${q - p}.`],
    solution: `Since $|${p}/${q}|<1$, $S=\\frac{${a}}{1-${p}/${q}} = \\frac{${a}}{${q - p}/${q}} = ${texFrac(f)}$.`,
    explain: 'Sum = first term / (1 − ratio).',
    mistakes: cleanMistakes([
      { value: fracNum(frac(a * q, q + p)), tag: 'used 1 + r', reason: `The denominator is $1 - r = 1 - ${p}/${q} = ${q - p}/${q}$, not $1+r$.` },
      { value: fracNum(frac(a * q, p)), tag: 'divided by r instead of 1−r', reason: `The sum is $a/(1-r)=${a*q}/${q-p}$, not $a/r=${a*q}/${p}$.` },
      { value: fracNum(frac(a * (q - p), q)), tag: 'multiplied by 1−r', reason: 'You multiplied by 1−r instead of dividing by it.' },
    ], answer),
    concept: { label: 'Infinite geometric series', formula: 'Σ arⁿ = a/(1−r) for |r|<1' },
  });
}

function seriesTelescoping(rng, level) {
  const gap = level >= 3 ? 2 : 1;
  const a = level >= 3 ? rng.int(0, 2) : rng.int(0, 4);
  const k = rng.int(1, 5);
  const f = gap === 1
    ? frac(k, a + 1)
    : frac(k * (2 * a + 3), 2 * (a + 1) * (a + 2));
  const answer = fracNum(f);
  const den = gap === 1 ? `(n+${a})(n+${a + 1})` : `(n+${a})(n+${a + 2})`;
  return numericQuestion({
    subtopic: 'series-telescoping', title: 'Telescoping series', difficulty: level,
    prompt: `Evaluate $\\sum_{n=1}^{\\infty} \\frac{${k}}{${den}}$.`,
    answer, answerDisplay: ansFrac(f),
    hints: gap === 1
      ? [`Partial fractions: $\\frac{1}{(n+${a})(n+${a + 1})} = \\frac{1}{n+${a}} - \\frac{1}{n+${a + 1}}$ (check the gap of 1).`, 'Write the first few terms: everything cancels except the first term; the tail tends to 0.']
      : [`Partial fractions with a gap of 2: $\\frac{1}{(n+${a})(n+${a + 2})} = \\frac{1}{2}\\left(\\frac{1}{n+${a}} - \\frac{1}{n+${a + 2}}\\right)$.`, 'After cancellation, two initial terms survive from each of the two shifted sequences; multiply by k.'],
    solution: gap === 1
      ? `$\\frac{1}{(n+${a})(n+${a + 1})} = \\frac{1}{n+${a}} - \\frac{1}{n+${a + 1}}$. The partial sum telescopes to $\\frac{1}{${a + 1}} - \\frac{1}{N+${a + 1}} \\to \\frac{1}{${a + 1}}$; multiply by ${k}: ${texFrac(f)}$.`
      : `$\\frac{1}{(n+${a})(n+${a + 2})}=\\frac12\\left(\\frac{1}{n+${a}}-\\frac{1}{n+${a+2}}\\right)$. Summing: $\\frac12\\left(\\frac{1}{${a + 1}}+\\frac{1}{${a + 2}}\\right) = \\frac{${2 * a + 3}}{2(${a + 1})(${a + 2})}$; times ${k} gives ${texFrac(f)}$.`,
    explain: gap === 1 ? `Telescopes to k/(a+1) with a=${a}.` : 'Gap-2 telescopes leaving two terms.',
    mistakes: cleanMistakes([
      { value: fracNum(frac(k, a + 2)), tag: 'off by one', reason: gap === 1 ? `For n=1 the first term is $1/(1+${a}) = 1/${a + 1}$, not $1/${a + 2}$.` : `The two surviving terms are $1/${a + 1}$ and $1/${a + 2}$, not just one of them.` },
      { value: fracNum(frac(1, a + 1)), tag: 'dropped numerator k', reason: `The numerator ${k} multiplies the whole sum.` },
      ...(gap === 2 ? [{ value: fracNum(frac(k * (2 * a + 3), (a + 1) * (a + 2))), tag: 'forgot 1/2 from partial fractions', reason: 'With a gap of 2, the partial-fraction decomposition carries a factor 1/2.' }] : []),
    ], answer),
    concept: { label: 'Telescoping', formula: 'Σ 1/((n+a)(n+a+1)) = 1/(a+1)' },
  });
}

function seriesTaylor(rng, level) {
  const forms = ['exp'];
  if (level >= 2) forms.push('sin', 'cos');
  if (level >= 3) forms.push('log');
  const form = rng.pick(forms);
  if (form === 'exp') {
    const n = rng.int(2, 5), k = rng.int(1, 3);
    const fact = [1, 1, 2, 6, 24, 120][n];
    const f = frac(k ** n, fact);
    return numericQuestion({
      subtopic: 'series-taylor', title: 'Maclaurin coefficient of an exponential', difficulty: level,
      prompt: `Find the coefficient of $x^{${n}}$ in the Maclaurin series of $e^{${kx(k)}}$.`,
      answer: fracNum(f), answerDisplay: ansFrac(f),
      hints: [`$e^u = \\sum_{m=0}^{\\infty} \\frac{u^m}{m!}$; substitute $u=${kx(k)}$.`, `The $x^{${n}}$ term is $\\frac{(${kx(k)})^{${n}}}{${n}!} = \\frac{${k ** n}}{${fact}}x^{${n}}$.`],
      solution: `$e^{${kx(k)}} = \\sum \\frac{(${kx(k)})^m}{m!}$, so the coefficient of $x^{${n}}$ is $\\frac{${k}^{${n}}}{${n}!} = \\frac{${k ** n}}{${fact}} = ${texFrac(f)}$.`,
      explain: `Coefficient = kⁿ/n! = ${k}^${n}/${n}!.`,
      mistakes: cleanMistakes([
        { value: k ** n, tag: 'forgot n! denominator', reason: `The exponential series divides $u^n$ by $n! = ${fact}$; the coefficient is ${k}^${n}/${fact}.` },
        { value: fracNum(frac(k ** n, [1, 1, 2, 6, 24, 120][n - 1])), tag: 'wrong factorial', reason: `For $x^{${n}}$ the denominator is $${n}! = ${fact}$, not $(${n - 1})!$.` },
        { value: fracNum(frac(k ** (n - 1), fact)), tag: 'wrong power of k', reason: `Substituting $u=${kx(k)}$ raises k to the same power as x: k^${n}.` },
      ], fracNum(f)),
      concept: { label: 'Maclaurin: exponential', formula: 'e^(kx) = Σ kⁿxⁿ/n!' },
    });
  }
  if (form === 'sin') {
    const k = rng.int(1, 4);
    const f = frac(-(k ** 3), 6);
    return numericQuestion({
      subtopic: 'series-taylor', title: 'Maclaurin coefficient of sine', difficulty: level,
      prompt: `Find the coefficient of $x^3$ in the Maclaurin series of $\\sin(${kx(k)})$.`,
      answer: fracNum(f), answerDisplay: ansFrac(f),
      hints: [`$\\sin u = u - \\frac{u^3}{3!} + \\cdots$; substitute $u=${kx(k)}$.`, `The $x^3$ term is $-\\frac{(${kx(k)})^3}{6} = -\\frac{${k ** 3}}{6}x^3$.`],
      solution: `$\\sin(${kx(k)}) = ${kx(k)} - \\frac{(${kx(k)})^3}{3!} + \\cdots = ${kx(k)} - \\frac{${k ** 3}}{6}x^3 + \\cdots$, so the coefficient is ${texFrac(f)}.`,
      explain: `Coefficient of x³ in sin(kx) = −k³/6.`,
      mistakes: cleanMistakes([
        { value: fracNum(frac(k ** 3, 6)), tag: 'missing minus sign', reason: 'The cubic term of sine is negative: sin u = u − u³/6 + ⋯.' },
        { value: fracNum(frac(-(k ** 3), 3)), tag: 'wrong factorial', reason: '3! = 6, not 3.' },
        { value: fracNum(frac(-(k ** 2), 6)), tag: 'did not cube k', reason: `Substitute u = ${kx(k)}: u³ = ${k ** 3}x³.` },
      ], fracNum(f)),
      concept: { label: 'Maclaurin: sine', formula: 'sin(kx) = kx − k³x³/3! + ⋯' },
    });
  }
  if (form === 'cos') {
    const k = rng.int(1, 4);
    const f = frac(k ** 4, 24);
    return numericQuestion({
      subtopic: 'series-taylor', title: 'Maclaurin coefficient of cosine', difficulty: level,
      prompt: `Find the coefficient of $x^4$ in the Maclaurin series of $\\cos(${kx(k)})$.`,
      answer: fracNum(f), answerDisplay: ansFrac(f),
      hints: [`$\\cos u = 1 - \\frac{u^2}{2!} + \\frac{u^4}{4!} - \\cdots$; substitute $u=${kx(k)}$.`, `The $x^4$ term is $\\frac{(${kx(k)})^4}{24}$.`],
      solution: `$\\cos(${kx(k)}) = 1 - \\frac{${k ** 2}}{2}x^2 + \\frac{${k ** 4}}{24}x^4 - \\cdots$, so the coefficient is ${texFrac(f)}.`,
      explain: 'Coefficient of x⁴ in cos(kx) = k⁴/24.',
      mistakes: cleanMistakes([
        { value: -fracNum(f), tag: 'wrong sign', reason: 'The x⁴ term of cosine is positive (+u⁴/4!).' },
        { value: fracNum(frac(k ** 4, 12)), tag: 'wrong factorial', reason: '4! = 24, not 12.' },
        { value: fracNum(frac(k ** 2, 24)), tag: 'did not raise k to 4', reason: `(${kx(k)})^4 = ${k ** 4}x^4.` },
      ], fracNum(f)),
      concept: { label: 'Maclaurin: cosine', formula: 'cos(kx) = 1 − k²x²/2! + k⁴x⁴/4! − ⋯' },
    });
  }
  const k = rng.int(1, 4);
  const f = frac(-(k * k), 2);
  return numericQuestion({
    subtopic: 'series-taylor', title: 'Maclaurin coefficient of a logarithm', difficulty: level,
    prompt: `Find the coefficient of $x^2$ in the Maclaurin series of $\\ln(1 + ${kx(k)})$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: [`$\\ln(1+u) = u - \\frac{u^2}{2} + \\frac{u^3}{3} - \\cdots$, with $u=${kx(k)}$.`, `The $x^2$ term is $-\\frac{(${kx(k)})^2}{2}$.`],
    solution: `$\\ln(1+${kx(k)}) = ${kx(k)} - \\frac{(${kx(k)})^2}{2} + \\cdots$, so the coefficient of $x^2$ is $-\\frac{${k * k}}{2} = ${texFrac(f)}$.`,
    explain: 'Coefficient of x² in ln(1+kx) = −k²/2.',
    mistakes: cleanMistakes([
      { value: fracNum(frac(k * k, 2)), tag: 'missing minus sign', reason: 'ln(1+u) = u − u²/2 + ⋯; the quadratic term is negative.' },
      { value: -k * k, tag: 'forgot /2', reason: 'The series divides u² by 2, giving −k²/2.' },
      { value: fracNum(frac(-k, 2)), tag: 'did not square k', reason: `u = ${kx(k)}, so u² = ${k * k}x².` },
    ], fracNum(f)),
    concept: { label: 'Maclaurin: logarithm', formula: 'ln(1+u) = u − u²/2 + u³/3 − ⋯' },
  });
}

function seriesRadius(rng, level) {
  const form = rng.chance(0.5) ? 'x-over-c' : 'kx';
  if (form === 'x-over-c') {
    const c = rng.int(2, 7);
    return numericQuestion({
      subtopic: 'series-radius', title: 'Radius of convergence', difficulty: level,
      prompt: `Find the radius of convergence $R$ of $\\sum_{n=0}^{\\infty} \\left(\\frac{x}{${c}}\\right)^n$.`,
      answer: c, answerDisplay: String(c),
      hints: ['This is geometric in $x/' + c + '$; it converges when $\\left|x/' + c + '\\right|<1$.', `Multiply by c: $|x| < ${c}$, so the radius is the right-hand endpoint.`],
      solution: `The ratio is $|x|/${c}<1 \\iff |x|<${c}$, so $R=${c}$.`,
      explain: `Geometric with ratio x/${c} ⇒ |x| < ${c}.`,
      mistakes: cleanMistakes([
        { value: fracNum(frac(1, c)), tag: 'inverted radius', reason: `The ratio is $x/${c}$, not $${c}x$: the series converges for $|x|<${c}$, so $R=${c}$, not 1/${c}.` },
        { value: c * c, tag: 'squared c', reason: `Solve $|x/${c}|<1$: multiply by ${c} to get $|x|<${c}$, so $R=${c}$.` },
        { value: 0, tag: 'only converges at 0', reason: 'A geometric series with ratio x/c also converges for small nonzero x.' },
      ], c),
      concept: { label: 'Radius for Σ(x/c)ⁿ', formula: 'R = c' },
    });
  }
  const k = rng.int(2, 6);
  const f = frac(1, k);
  return numericQuestion({
    subtopic: 'series-radius', title: 'Radius of convergence', difficulty: level,
    prompt: `Find the radius of convergence $R$ of $\\sum_{n=0}^{\\infty} (${kx(k)})^n$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: ['This is geometric with ratio $' + k + 'x$; it converges when $|' + k + 'x|<1$.', `Divide by ${k}: $|x| < 1/${k}$, so $R = 1/${k}$.`],
    solution: `$|${kx(k)}|<1 \\iff |x|<\\frac{1}{${k}}$, so $R=${texFrac(f)}$.`,
    explain: `Geometric with ratio ${kx(k)} ⇒ R = 1/${k}.`,
    mistakes: cleanMistakes([
      { value: k, tag: 'inverted radius', reason: `The growth factor is ${k} per power of x, so it converges only for $|x|<1/${k}$.` },
      { value: fracNum(frac(1, k * k)), tag: 'squared k', reason: `Solve $|${kx(k)}|<1$: divide by ${k} once to get $|x|<1/${k}$.` },
      { value: 0, tag: 'only at x = 0', reason: 'The geometric series converges for all sufficiently small |x|, not only 0.' },
    ], fracNum(f)),
    concept: { label: 'Radius for Σ(kx)ⁿ', formula: 'R = 1/k' },
  });
}

function seriesConvChoice(rng, level) {
  const pGood = rng.int(2, 5);
  const rNum = rng.int(1, 3), rDen = rNum + rng.int(1, 3);
  const kind = level >= 3 ? rng.pick(['p', 'geom', 'ratio']) : 'p';
  let correct, wrong1, wrong2, wrong3;
  if (kind === 'p') {
    correct = { text: `$\\sum_{n=1}^{\\infty} \\frac{1}{n^{${pGood}}}$`, reason: `This is a p-series with p = ${pGood} > 1, so it converges.` };
    wrong1 = { text: '$\\sum_{n=1}^{\\infty} \\frac{1}{n}$', reason: 'The harmonic series (p = 1) diverges, even though its terms go to 0.' };
    wrong2 = { text: '$\\sum_{n=1}^{\\infty} \\frac{1}{\\sqrt{n}}$', reason: 'This is a p-series with p = 1/2 ≤ 1, so it diverges.' };
    wrong3 = { text: '$\\sum_{n=1}^{\\infty} \\frac{1}{n^{1/3}}$', reason: 'Here p = 1/3 ≤ 1, so the p-series diverges.' };
  } else if (kind === 'geom') {
    correct = { text: `$\\sum_{n=0}^{\\infty} \\left(\\frac{${rNum}}{${rDen}}\\right)^n$`, reason: `Geometric with |r| = ${rNum}/${rDen} < 1, so it converges.` };
    wrong1 = { text: `$\\sum_{n=0}^{\\infty} \\left(\\frac{${rDen}}{${rNum}}\\right)^n$`, reason: `Geometric with ratio ${rDen}/${rNum} > 1, so the terms grow and the series diverges.` };
    wrong2 = { text: '$\\sum_{n=1}^{\\infty} \\frac{1}{n}$', reason: 'The harmonic series diverges.' };
    wrong3 = { text: '$\\sum_{n=1}^{\\infty} \\frac{n}{n+1}$', reason: 'The terms tend to 1, not 0, so the series diverges by the nth-term test.' };
  } else {
    correct = { text: `$\\sum_{n=1}^{\\infty} \\frac{${rNum}^n}{n!}$`, reason: 'Factorial growth beats exponential growth; the ratio test gives limit 0 < 1, so it converges (it is part of e^' + rNum + ').' };
    wrong1 = { text: `$\\sum_{n=1}^{\\infty} \\frac{n!}{${rNum}^n}$`, reason: 'Factorials grow faster than exponentials, so the terms do not tend to 0; the series diverges.' };
    wrong2 = { text: '$\\sum_{n=1}^{\\infty} \\frac{1}{n}$', reason: 'The harmonic series (p = 1) diverges.' };
    wrong3 = { text: `$\\sum_{n=1}^{\\infty} \\left(1+\\frac{1}{n}\\right)^n$`, reason: 'The terms tend to e ≠ 0, so the nth-term test fails (series diverges).' };
  }
  const q = choiceQuestion({
    subtopic: 'series-convergence', title: 'Which series converges?', difficulty: level, rng,
    prompt: 'Which of the following series converges?',
    options: [
      { text: correct.text, correct: true, reason: correct.reason },
      { text: wrong1.text, reason: wrong1.reason },
      { text: wrong2.text, reason: wrong2.reason },
      { text: wrong3.text, reason: wrong3.reason },
    ],
    hints: ['Check p-series ($\\sum 1/n^p$ converges iff p>1), geometric series (|r|<1), and the nth-term test.', 'Remember: if the terms do not tend to 0, the series diverges immediately.'],
    solution: `${correct.reason} The others diverge: ${wrong1.reason} ${wrong2.reason}`,
    explain: correct.reason,
    concept: { label: 'Convergence tests', formula: 'p-series: p > 1; geometric: |r| < 1' },
  });
  return q;
}

// ===========================================================================
// Unit 7 — Differential Equations & Parametric/Polar
// ===========================================================================
function odeSeparable(rng, level) {
  const m = level >= 3 ? 2 : 1;
  const k = m === 1 ? rng.int(2, 8) : rng.int(1, 3) * 3;
  const a = rng.int(1, 2), b = a + rng.int(1, 2), y0 = rng.int(-4, 6);
  const Fb = frac(k * b ** (m + 1), m + 1);
  const Fa = frac(k * a ** (m + 1), m + 1);
  const ansF = fracAdd(frac(y0, 1), fracSub(Fb, Fa));
  const answer = fracNum(ansF);
  const forgotC = fracNum(fracSub(Fb, Fa));
  return numericQuestion({
    subtopic: 'ode-separable', title: 'Separable initial-value problem', difficulty: level,
    prompt: `Solve $\\frac{dy}{dx} = ${k === 1 ? '' : k}x^{${m}}$ with $y(${a}) = ${y0}$. Find $y(${b})$.`,
    answer, answerDisplay: ansFrac(ansF),
    hints: ['Integrate both sides with respect to x: $y = \\frac{' + k + '}{' + (m + 1) + '}x^{' + (m + 1) + '} + C$.', `Use $y(${a})=${y0}$ to find C, then substitute $x=${b}$.`],
    solution: `Integrating: $y = \\frac{${k}}{${m + 1}}x^{${m + 1}} + C$. At $x=${a}$: $${y0} = ${texFrac(Fa)} + C$, so $C = ${texFrac(fracSub(frac(y0, 1), Fa))}$. Then $y(${b}) = ${texFrac(Fb)} + ${texFrac(fracSub(frac(y0, 1), Fa))} = ${texFrac(ansF)}$.`,
    explain: 'Integrate, apply the initial condition for C, then evaluate.',
    mistakes: cleanMistakes([
      { value: forgotC, tag: 'ignored initial condition', reason: `You computed only the definite integral from ${a} to ${b}. The solution is $y(${a}) + \\int_${a}^${b} ${kx(k)}^{${m}}dx = ${equalExpr(y0, Fb, Fa)}$.` },
      { value: fracNum(fracSub(frac(y0, 1), fracSub(Fb, Fa))), tag: 'subtracted the integral', reason: `Since $dy/dx = +${kx(k)}^{${m}}$, $y(b) = y(a) + \\int_a^b ${kx(k)}^{${m}}dx$, so add the integral, not subtract.` },
      { value: y0, tag: 'assumed constant solution', reason: `The derivative is ${kx(k)}^{${m}}, not 0, so y changes with x.` },
    ], answer),
    concept: { label: 'Separable ODE', formula: 'y(b) = y(a) + ∫ₐᵇ g(x) dx' },
  });
}
function equalExpr(y0, Fb, Fa) {
  const d = fracSub(Fb, Fa);
  return `${y0} + ${texFrac(d)}`;
}

function odeGrowth(rng, level) {
  const P0 = rng.int(2, 12) * 50;
  const T = rng.int(2, 6), steps = rng.int(2, level >= 3 ? 5 : 4);
  const answer = P0 * 2 ** steps;
  const hours = T * steps;
  return numericQuestion({
    subtopic: 'ode-growth', title: 'Exponential doubling', difficulty: level,
    prompt: `A population doubles every $${T}$ hours. It starts with $${P0}$ individuals. Assuming unlimited growth, what is the population after $${hours}$ hours?`,
    answer, answerDisplay: String(answer),
    hints: ['Model: $P(t) = P_0\\,2^{t/T}$.', `Here $t/T = ${hours}/${T} = ${steps}$, so $P(${hours}) = ${P0}\\cdot 2^{${steps}}$.`],
    solution: `$P(${hours}) = ${P0}\\cdot 2^{${hours}/${T}} = ${P0}\\cdot 2^{${steps}} = ${answer}$.`,
    explain: `Doubling ${steps} times multiplies by 2^${steps}.`,
    mistakes: cleanMistakes([
      { value: P0 * (1 + steps), tag: 'linear growth', reason: `Exponential growth multiplies by 2 each doubling period, not adds ${P0}. $2^{${steps}}=${2 ** steps}$.` },
      { value: P0 * 2 ** T, tag: 'used T instead of t/T', reason: `The exponent is the number of doubling periods $t/T = ${hours}/${T} = ${steps}$, not T.` },
      { value: P0 * steps, tag: 'forgot doubling factor', reason: `Each period multiplies by 2, giving a factor $2^{${steps}}=${2 ** steps}$.` },
    ], answer),
    concept: { label: 'Doubling model', formula: 'P(t) = P₀ · 2^(t/T)' },
  });
}

function odeParamDerivative(rng, level) {
  const a = rng.nonzero(1, 3), b = rng.int(-3, 3), c = rng.nonzero(1, 3);
  let t0 = rng.int(1, 2);
  const dx = 2 * a * t0 + b;
  if (dx === 0) return odeParamDerivative(rng, level);
  const dy = 3 * c * t0 * t0;
  const f = frac(dy, dx);
  return numericQuestion({
    subtopic: 'ode-parametric', title: 'Derivative of a parametric curve', difficulty: level,
    prompt: `A curve is given parametrically by $x(t) = ${texPoly([a, b], 't')}$ and $y(t) = ${c}t^3$. Find $\\frac{dy}{dx}$ at $t = ${t0}$.`,
    answer: fracNum(f), answerDisplay: ansFrac(f),
    hints: ['Use the parametric derivative formula $\\frac{dy}{dx} = \\frac{dy/dt}{dx/dt}$.', `$x'(t) = ${2 * a}t${texSigned(b)}$ and $y'(t) = ${3 * c}t^2$. At $t=${t0}$: $x'=${dx}$, $y'=${dy}$.`],
    solution: `$\\frac{dy}{dx} = \\frac{3\\cdot ${c}t^2}{${2 * a}t${texSigned(b)}}$. At $t=${t0}$: $\\frac{${dy}}{${dx}} = ${texFrac(f)}$.`,
    explain: '(dy/dt)/(dx/dt), evaluated at t = ' + t0 + '.',
    mistakes: cleanMistakes([
      { value: dy, tag: 'used dy/dt', reason: `That is $dy/dt = ${dy}$. For a parametric curve, divide by $dx/dt = ${dx}$.` },
      { value: dx, tag: 'used dx/dt', reason: `That is $dx/dt = ${dx}$; the slope is $dy/dx = (dy/dt)/(dx/dt)$.` },
      { value: fracNum(frac(dx, dy)), tag: 'flipped ratio', reason: 'The formula is (dy/dt)/(dx/dt), derivative of y over derivative of x.' },
    ], fracNum(f)),
    concept: { label: 'Parametric slope', formula: 'dy/dx = (dy/dt)/(dx/dt)' },
  });
}

function odePolarArea(rng, level) {
  const a = rng.int(1, 5) * 2;
  const f = frac(a * a, 4);
  const answer = fracNum(f);
  return numericQuestion({
    subtopic: 'ode-polar', title: 'Area of a polar circle', difficulty: level,
    prompt: `The curve $r = ${a}\\cos\\theta$ (for $-\\pi/2 \\le \\theta \\le \\pi/2$) is a circle. Its area is $c\\pi$. Find $c$.`,
    answer, answerDisplay: ansFrac(f),
    hints: ['Polar area: $A = \\frac{1}{2}\\int_\\alpha^\\beta r(\\theta)^2\\,d\\theta$.', `$A = \\frac{1}{2}\\int_{-\\pi/2}^{\\pi/2} ${a * a}\\cos^2\\theta\\,d\\theta$; over an interval of length π, the average of $\\cos^2\\theta$ is $\\frac12$.`],
    solution: `$A = \\frac12\\int_{-\\pi/2}^{\\pi/2} ${a * a}\\cos^2\\theta\\,d\\theta = \\frac{${a * a}}{2}\\cdot\\frac{\\pi}{2} = \\frac{${a * a}}{4}\\pi$, so $c=${texFrac(f)}$.`,
    explain: `r = a cos θ traces a circle of radius a/2; area = π(a/2)².`,
    mistakes: cleanMistakes([
      { value: a * a, tag: 'radius a instead of a/2', reason: `$r=${a}\\cos\\theta$ traces a circle of diameter ${a} (radius ${a / 2}), so its area is $\\pi(${a / 2})^2 = ${texFrac(f)}\\pi$.` },
      { value: fracNum(frac(a * a, 2)), tag: 'forgot second 1/2 from average of cos²', reason: `$\\int_{-\\pi/2}^{\\pi/2}\\cos^2\\theta\\,d\\theta = \\pi/2$, not π; with the outer $1/2$ this gives $a^2/4$.` },
      { value: fracNum(frac(a * a, 8)), tag: 'extra factor 1/2', reason: `The integral gives $\\int_{-\\pi/2}^{\\pi/2}\\cos^2\\theta\\,d\\theta=\\pi/2$; with the outer $1/2$ and $r^2=${a * a}\\cos^2\\theta$ the area is $\\pi a^2/4 = ${texFrac(f)}\\pi$.` },
    ], answer),
    concept: { label: 'Polar area', formula: 'A = ½ ∫ r² dθ; r = a cos θ ⇒ A = πa²/4' },
  });
}

function odeStabilityChoice(rng, level) {
  const r1 = rng.int(-3, 1), r2 = r1 + rng.int(2, 4);
  const k = rng.int(1, 3);
  return choiceQuestion({
    subtopic: 'ode-stability', title: 'Stable equilibrium', difficulty: level, rng,
    prompt: `For the autonomous differential equation $\\frac{dy}{dt} = ${k === 1 ? '' : k}(${lin(r1)})(${r2} - y)$, which equilibrium solution is stable?`,
    options: [
      { text: `$y = ${r2}$`, correct: true, reason: `For y slightly below ${r2} (and above ${r1}), (${lin(r1)})>0 and (${r2}−y)>0, so y′>0 and solutions move up toward ${r2}; for y slightly above ${r2}, y′<0 and they move down toward ${r2}. Hence y=${r2} is stable.` },
      { text: `$y = ${r1}$`, reason: `Near y=${r1}, if y is below ${r1}, (${lin(r1)})<0 while (${r2}−y)>0, so y′<0 and solutions move away from ${r1}. It is unstable.` },
      { text: `$y = ${(r1 + r2) / 2}$`, reason: 'The midpoint is not an equilibrium: the right-hand side is positive there, so y′ > 0 ≠ 0.' },
      { text: 'There is no stable equilibrium', reason: `One of the two equilibria is stable: sign analysis shows solutions are attracted to y=${r2}.` },
    ],
    hints: ['Equilibria are the zeros of the right-hand side.', `Check the sign of y′ just below and just above each equilibrium. Near y=${r2}, y′ points toward ${r2}.`],
    solution: `The equilibria are $y=${r1}$ and $y=${r2}$. For $y$ just below ${r2}$ (but above ${r1}$), the product $(${lin(r1)})(${r2}-y)$ is positive, so $y$ increases toward ${r2}$; just above ${r2}$, it is negative, so $y$ decreases toward ${r2}$. Thus $y=${r2}$ is stable.`,
    explain: `For dy/dt = (y−r₁)(r₂−y) with r₁<r₂, r₂ is the stable equilibrium.`,
    concept: { label: 'Stability', formula: 'Equilibrium y*: stable if f′(y*) < 0' },
  });
}

// ===========================================================================
// Registry
// ===========================================================================
export const CALC_GENERATORS = {
  limits: [
    { id: 'lim-factor', gen: limFactor }, { id: 'lim-infinity', gen: limInfinity },
    { id: 'lim-trig', gen: limTrigSpecial }, { id: 'lim-exp-log', gen: limExpLog },
    { id: 'lim-sqrt', gen: limSqrt }, { id: 'lim-piecewise', gen: limPiecewise },
  ],
  derivatives: [
    { id: 'deriv-power', gen: derivPower }, { id: 'deriv-poly', gen: derivPoly },
    { id: 'deriv-product', gen: derivProduct }, { id: 'deriv-quotient', gen: derivQuotient },
    { id: 'deriv-chain', gen: derivChainPower }, { id: 'deriv-exp-log', gen: derivExpLog },
    { id: 'deriv-trig', gen: derivTrig }, { id: 'deriv-implicit', gen: derivImplicit },
    { id: 'deriv-second', gen: derivSecond },
  ],
  applications: [
    { id: 'app-tangent', gen: appTangentSlope }, { id: 'app-normal', gen: appNormalSlope },
    { id: 'app-extrema', gen: appExtrema }, { id: 'app-optimization', gen: appOptimization },
    { id: 'app-related-rates', gen: appRelatedRates }, { id: 'app-kinematics', gen: appKinematics },
    { id: 'app-mvt', gen: appMVT },
  ],
  integrals: [
    { id: 'int-poly', gen: intPoly }, { id: 'int-u-sub', gen: intUSub },
    { id: 'int-trig', gen: intTrig }, { id: 'int-log-exp', gen: intExpLog },
    { id: 'int-area', gen: intAreaBetween }, { id: 'int-average', gen: intAverage },
    { id: 'int-ftc', gen: intFTC },
  ],
  techniques: [
    { id: 'int-by-parts', gen: intByParts }, { id: 'int-trig-power', gen: intTrigPower },
    { id: 'int-partial', gen: intPartialFractions }, { id: 'int-volume', gen: intVolumeDisk },
    { id: 'int-improper', gen: intImproper }, { id: 'int-arc', gen: intArcLength },
  ],
  series: [
    { id: 'series-geom-finite', gen: seriesGeomFinite }, { id: 'series-geom-infinite', gen: seriesGeomInfinite },
    { id: 'series-telescoping', gen: seriesTelescoping }, { id: 'series-taylor', gen: seriesTaylor },
    { id: 'series-radius', gen: seriesRadius }, { id: 'series-convergence', gen: seriesConvChoice },
  ],
  odes: [
    { id: 'ode-separable', gen: odeSeparable }, { id: 'ode-growth', gen: odeGrowth },
    { id: 'ode-parametric', gen: odeParamDerivative }, { id: 'ode-polar', gen: odePolarArea },
    { id: 'ode-stability', gen: odeStabilityChoice },
  ],
};

export function calcUnit(id) {
  return CALC_UNITS.find((u) => u.id === id) || null;
}
