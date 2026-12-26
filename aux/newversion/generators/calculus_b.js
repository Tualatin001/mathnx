/* Procedural calculus generators, part B: integrals, series, differential equations. */
import {
  randInt, pick, shuffle, fracStr, fmtNum, polyTex, numericTask, choiceTask,
  addMistake, addOptionMistake,
} from './core.js';

const meta = (topic, skill, difficulty = 'core', level = 1, tags = []) => ({ topic, skill, difficulty, level, tags });
function factorial(n) { let r = 1; for (let i = 2; i <= n; i++) r *= i; return r; }

export const integralPoly = {
  id: 'integral-poly', ...meta('calc-integrals', 'Definite integrals of polynomials', 'core', 1, ['integrals', 'polynomials', 'calculus']),
  make(rng) {
    const a = randInt(rng, 1, 4), c = randInt(rng, 1, 5);
    const b = pick(rng, [3, 6]);
    const ans = (a * b ** 3) / 3 + c * b;
    const task = numericTask({
      generator: 'integral-poly', ...meta('calc-integrals', 'Definite integrals of polynomials', 'core', 1, ['integrals', 'polynomials', 'calculus']),
      prompt: `Evaluate $\\int_0^{${b}} (${a === 1 ? '' : a}x^2 + ${c})\\,dx$.`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        'Find an antiderivative term by term: $\\int x^2\\,dx=x^3/3$ and $\\int c\\,dx=cx$.',
        `Here $F(x)=\\frac{${a}}{3}x^3+${c === 1 ? '' : c}x$.`,
        `Evaluate $F(${b})-F(0)$.`,
      ],
      solution: `An antiderivative is $F(x)=\\frac{${a}}{3}x^3+${c === 1 ? '' : c}x$. Therefore $\\int_0^{${b}}(${a === 1 ? '' : a}x^2+${c})\\,dx=F(${b})-F(0)=\\frac{${a}\\cdot${b}^3}{3}+${c}\\cdot${b}=${a * b ** 3 / 3}+${c * b}=${ans}$.`,
      insight: 'Polynomials integrate term by term; the power rises by one and divides by the new power.',
    });
    addMistake(task, a * b ** 3 + c * b, 'Forgot to divide by 3', `The integral of ${a === 1 ? '' : a}x^2 is $\\frac{${a}}{3}x^3$, not $${a}x^3$.`, 'Use the reverse power rule: divide by the new exponent 3.');
    addMistake(task, (a * b ** 3) / 3, 'Forgot the constant term integral', `You integrated the x² term but missed $\\int_0^{${b}}${c}\\,dx=${c * b}$.`, 'Integrate every term, including the constant.');
    addMistake(task, 2 * a * b + c, 'Differentiated instead of integrating', `You evaluated the derivative at x=${b}; the question asks for a definite integral.`, 'Find an antiderivative first.');
    return task;
  },
};

export const integralUsub = {
  id: 'integral-usub', ...meta('calc-techniques', 'u-substitution (definite)', 'challenge', 2, ['integrals', 'substitution', 'calculus']),
  make(rng) {
    const b = randInt(rng, 1, 3), c = randInt(rng, 1, 4), n = randInt(rng, 1, 2);
    const upper = b * b + c;
    const numerator = upper ** (n + 1) - c ** (n + 1);
    const denom = n + 1;
    const ans = numerator / denom;
    const task = numericTask({
      generator: 'integral-usub', ...meta('calc-techniques', 'u-substitution (definite)', 'challenge', 2, ['integrals', 'substitution', 'calculus']),
      prompt: `Evaluate $\\int_0^{${b}} 2x(x^2+${c})^{${n}}\\,dx$.`,
      answer: ans, display: fracStr(numerator, denom), tolerance: 1e-6,
      hints: [
        `Let $u=x^2+${c}$; then $du=2x\\,dx$ — exactly the factor outside.`,
        `Change the bounds: $x=0\\Rightarrow u=${c}$ and $x=${b}\\Rightarrow u=${upper}$.`,
        `Compute $\\int_{${c}}^{${upper}} u^{${n}}\\,du=\\left[\\frac{u^{${n + 1}}}{${n + 1}}\\right]_{${c}}^{${upper}}$.`,
      ],
      solution: `Let $u=x^2+${c}$, so $du=2x\\,dx$. The bounds become $u=${c}$ (at x=0) and $u=${upper}$ (at x=${b}). Thus the integral is $\\int_{${c}}^{${upper}}u^{${n}}\\,du=\\frac{u^{${n + 1}}}{${n + 1}}\\Big|_{${c}}^{${upper}}=\\frac{${upper}^{${n + 1}}-${c}^{${n + 1}}}{${n + 1}}=${fracStr(numerator, denom)}$.`,
      insight: 'A substitution works when the derivative of the inside is already present up to a constant factor.',
    });
    addMistake(task, numerator, 'Forgot to divide by n+1', `The antiderivative is $u^{${n + 1}}/(${n + 1})$, so divide the numerator by ${n + 1}.`, `Divide by ${n + 1}.`);
    addMistake(task, upper ** (n + 1) / denom, 'Forgot the lower bound', `You evaluated the $u$-antiderivative only at the upper bound u=${upper}. Subtract the value at u=${c}: $${c}^{${n + 1}}/${n + 1}$.`, 'Use F(b)−F(a) in u.');
    addMistake(task, 2 * b * upper ** n, 'Differentiated instead / plugged in', `You computed the integrand times 2 at x=${b}, not the accumulated integral.`, 'Integrate after substituting u=x²+c.');
    return task;
  },
};

export const areaBetween = {
  id: 'area-between', ...meta('calc-integration-apps', 'Area between curves', 'core', 2, ['integrals', 'area', 'calculus']),
  make(rng) {
    const k = randInt(rng, 2, 7);
    const ans = k ** 3 / 6;
    const task = numericTask({
      generator: 'area-between', ...meta('calc-integration-apps', 'Area between curves', 'core', 2, ['integrals', 'area', 'calculus']),
      prompt: `Find the area of the bounded region between $y=${k}x$ and $y=x^2$.`,
      answer: ans, display: fracStr(k ** 3, 6), tolerance: 1e-6,
      hints: [
        `Intersections: set $x^2=${k}x\\Rightarrow x=0$ or $x=${k}$.`,
        `For $0<x<${k}$, the line $${k}x$ lies above $x^2$ (check x=1).`,
        `Integrate top minus bottom: $\\int_0^{${k}}(${k}x-x^2)\\,dx$.`,
      ],
      solution: `The curves meet at $x=0$ and $x=${k}$. On $(0,${k})$, ${k}x>x^2$, so the area is $\\int_0^{${k}}(${k}x-x^2)\\,dx=\\left[\\frac{${k}x^2}{2}-\\frac{x^3}{3}\\right]_0^{${k}}=\\frac{${k ** 3}}{2}-\\frac{${k ** 3}}{3}=${fracStr(k ** 3, 6)}$.`,
      insight: 'The region is a parabolic segment; its area is one-sixth of the cube of the intersection width.',
    });
    addMistake(task, k ** 3 / 2, 'Gave the triangle area under the line', `The area under ${k}x alone is ${k ** 3}/2; you must subtract the area under x² (${k ** 3}/3).`, 'Subtract the parabola integral.');
    addMistake(task, k ** 3 / 3, 'Gave the area under the parabola', `The area under x² alone is ${k ** 3}/3; the region is the difference of the two areas.`, 'Top minus bottom.');
    addMistake(task, k ** 2 / 2, 'Used endpoints/product instead of integrating', `Area is an integral, not a triangle formula; evaluate top minus bottom from 0 to ${k}.`, 'Integrate kx − x².');
    return task;
  },
};

export const riemannEstimate = {
  id: 'riemann-estimate', ...meta('calc-integrals', 'Right-endpoint Riemann sums', 'core', 2, ['integrals', 'riemann', 'calculus']),
  make(rng) {
    const b = randInt(rng, 1, 4), n = randInt(rng, 2, 5);
    const num = b ** 3 * (n + 1) * (2 * n + 1);
    const den = 6 * n * n;
    const ans = num / den;
    const exact = b ** 3 / 3;
    const leftNum = b ** 3 * (n - 1) * (2 * n - 1);
    const task = numericTask({
      generator: 'riemann-estimate', ...meta('calc-integrals', 'Right-endpoint Riemann sums', 'core', 2, ['integrals', 'riemann', 'calculus']),
      prompt: `Use $n=${n}$ right-endpoint rectangles to estimate $\\int_0^{${b}} x^2\\,dx$.`,
      answer: ans, display: fracStr(num, den), tolerance: 1e-6,
      hints: [
        `Step size $\\Delta x=${b}/${n}$; sample points $x_i=i\\cdot${b}/${n}$ for i=1..${n}.`,
        `Sum $=\\sum_{i=1}^{${n}} (i\\cdot${b}/${n})^2\\cdot${b}/${n}=\\frac{${b ** 3}}{${n ** 3}}\\sum_{i=1}^{${n}} i^2$.`,
        `Use $\\sum_{i=1}^{${n}} i^2=\\frac{${n}(${n}+1)(${2 * n}+1)}{6}$.`,
      ],
      solution: `With $\\Delta x=${b}/${n}$ and right endpoints $x_i=i\\Delta x$, the sum is $\\sum_{i=1}^{${n}}(i\\Delta x)^2\\Delta x=\\Delta x^3\\sum i^2=\\frac{${b ** 3}}{${n ** 3}}\\cdot\\frac{${n}\\cdot${n + 1}\\cdot${2 * n + 1}}{6}=${fracStr(num, den)}$. (Exact value: $${fracStr(b ** 3, 3)}$.)`,
      insight: 'Right endpoints overestimate an increasing integrand; the error shrinks like 1/n as rectangles multiply.',
    });
    addMistake(task, exact, 'Gave the exact integral', `The question asks for the ${n}-rectangle right-endpoint estimate, not the exact integral ${fmtNum(exact, 4)}. Use the finite sum.`, 'Compute the Riemann sum for n rectangles.');
    addMistake(task, leftNum / den, 'Used left endpoints', `Left endpoints use i=0..n−1, giving $\\sum i^2$ up to n−1; you subtracted a whole extra term. Use i=1..${n} for right endpoints.`, 'Check sample points: right endpoints are Δx, 2Δx, …, nΔx.');
    addMistake(task, b * b * b / n, 'Used one rectangle only', `You divided the exact integral by n instead of summing the ${n} rectangle areas.`, 'Write the full sum.');
    return task;
  },
};

export const averageValue = {
  id: 'average-value', ...meta('calc-ftc', 'Average value of a polynomial', 'core', 1, ['integrals', 'average', 'calculus']),
  make(rng) {
    const a = randInt(rng, 1, 4), b = randInt(rng, 0, 5), cEnd = pick(rng, [3, 6]);
    const ans = (a * cEnd * cEnd) / 3 + b;
    const task = numericTask({
      generator: 'average-value', ...meta('calc-ftc', 'Average value of a polynomial', 'core', 1, ['integrals', 'average', 'calculus']),
      prompt: `Find the average value of $f(x)=${a === 1 ? '' : a}x^2${b ? ` + ${b}` : ''}$ on $[0,${cEnd}]$.`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        `Average value $=\\frac{1}{${cEnd}-0}\\int_0^{${cEnd}} f(x)\\,dx$.`,
        `Antiderivative: ${a === 1 ? '\\frac{x^3}{3}' : `\\frac{${a}}{3}x^3`}${b ? (b === 1 ? '+x' : `+${b}x`) : ''}$.`,
        `Integral $=${a * cEnd ** 3 / 3 + b * cEnd}$; divide by ${cEnd}.`,
      ],
      solution: `The average value is $\\frac{1}{${cEnd}}\\int_0^{${cEnd}}(${a === 1 ? '' : a}x^2${b ? `+${b}` : ''})\\,dx=\\frac{1}{${cEnd}}\\left[${a === 1 ? '\\frac{x^3}{3}' : `\\frac{${a}}{3}x^3`}${b ? (b === 1 ? '+x' : `+${b}x`) : ''}\\right]_0^{${cEnd}}=\\frac{1}{${cEnd}}\\left(${a * cEnd ** 3 / 3 + b * cEnd}\\right)=${ans}$.`,
      insight: 'Average value is the integral divided by interval length — the height of a rectangle with equal area.',
    });
    addMistake(task, a * cEnd ** 3 / 3 + b * cEnd, 'Gave the integral, not the average', `You computed $\\int_0^{${cEnd}}f\\,dx=${a * cEnd ** 3 / 3 + b * cEnd}$ but forgot to divide by the interval length ${cEnd}.`, 'Divide the integral by the interval length.');
    addMistake(task, a * cEnd * cEnd + b, 'Gave the endpoint value', `$f(${cEnd})=${a * cEnd * cEnd + b}$ is a single value, not the average.`, 'Use the average-value formula.');
    addMistake(task, (a * cEnd * cEnd) / 3, 'Forgot the constant term', `The average of the constant ${b} over the interval is ${b}; add it back.`, 'Integrate every term before dividing.');
    return task;
  },
};

export const volumeRevolution = {
  id: 'volume-revolution', ...meta('calc-integration-apps', 'Volume by disks', 'core', 2, ['integrals', 'volume', 'calculus']),
  make(rng) {
    const k = randInt(rng, 1, 4), b = pick(rng, [2, 4, 6]);
    const K = k * b * b / 2;
    const task = numericTask({
      generator: 'volume-revolution', ...meta('calc-integration-apps', 'Volume by disks', 'core', 2, ['integrals', 'volume', 'calculus']),
      prompt: `The region under $y=\\sqrt{${k === 1 ? '' : k}x}$ on $[0,${b}]$ is rotated about the x-axis. Its volume is $K\\pi$. Find $K$.`,
      answer: K, display: String(K), tolerance: 1e-6,
      hints: [
        'A disk at position x has radius $R(x)=\\sqrt{kx}$ and area $\\pi R(x)^2=\\pi kx$.',
        `Volume $=\\pi\\int_0^{${b}}(${k === 1 ? '' : k}x)\\,dx$.`,
        `Integrate: $\\pi\\cdot${k === 1 ? '' : k}\\left[\\frac{x^2}{2}\\right]_0^{${b}}=${K}\\pi$, so K=${K}.`,
      ],
      solution: `Each vertical slice is a disk of radius $\\sqrt{${k === 1 ? '' : k}x}$, so its area is $\\pi(${k === 1 ? '' : k}x)$. Thus $V=\\pi\\int_0^{${b}}${k === 1 ? '' : k}x\\,dx=\\pi\\cdot${k}\\cdot\\frac{${b}^2}{2}=${K}\\pi$, hence $K=${K}$.`,
      insight: 'Rotation turns $y=f(x)$ into disks of radius f(x): $V=\\pi\\int f(x)^2dx$.',
    });
    addMistake(task, k * b * b, 'Forgot the factor 1/2', `$\\int_0^{${b}}x\\,dx=${b * b}/2$, not ${b * b}.`, 'Integrate x to x²/2.');
    addMistake(task, k * b, 'Integrated as if radius not squared', `The disk area is $\\pi R^2=\\pi\\cdot${k}x$; you seem to have integrated $\\sqrt{x}$ without squaring.`, 'Square the radius first.');
    addMistake(task, k * b ** 3 / 3, 'Used x² instead of x', `Squaring $\\sqrt{${k}x}$ gives ${k}x, not ${k}x^2$.`, 'Compute $(\\sqrt{kx})^2$.');
    return task;
  },
};

export const seriesGeometric = {
  id: 'series-geometric', ...meta('calc-series', 'Infinite geometric series', 'core', 1, ['series', 'geometric', 'calculus']),
  make(rng) {
    const [p, q] = pick(rng, [[1, 2], [1, 3], [2, 3], [1, 4], [3, 4]]);
    const mult = randInt(rng, 2, 5);
    const a = mult * (q - p);
    const ans = mult * q;
    const task = numericTask({
      generator: 'series-geometric', ...meta('calc-series', 'Infinite geometric series', 'core', 1, ['series', 'geometric', 'calculus']),
      prompt: `Evaluate $\\sum_{n=0}^{\\infty} ${a}\\left(\\frac{${p}}{${q}}\\right)^n$.`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        'A geometric series $\\sum_{n=0}^\\infty ar^n$ sums to $a/(1-r)$ when $|r|<1$.',
        `Here $a=${a}$ and $r=${p}/${q}$; check $|r|<1$.`,
        `Compute $\\frac{${a}}{1-${p}/${q}}=\\frac{${a}\\cdot${q}}{${q}-${p}}$.`,
      ],
      solution: `The first term is $a=${a}$ and the ratio is $r=${p}/${q}$, with $|r|<1$. Therefore the sum is $\\frac{a}{1-r}=\\frac{${a}}{1-${p}/${q}}=\\frac{${a}\\cdot${q}}{${q - p}}=${ans}$.`,
      insight: 'Geometric series converge exactly when |r|<1; the sum is first term divided by 1−r.',
    });
    addMistake(task, a * q / (q + p), 'Used 1+r in the denominator', `The formula is $a/(1-r)$, not $a/(1+r)$. Here $1-r=1-${p}/${q}=${q - p}/${q}$.`, 'Subtract r from 1.');
    addMistake(task, mult * p, 'Started at n = 1', `The series starts at n=0, so the first term is ${a}, not ${a}·${p}/${q}. Using n=1 gives ar/(1−r)=${mult * p}.`, 'Check the first term: n=0 gives a.');
    addMistake(task, a, 'Used only the first term', `You gave only the n=0 term ${a}; the infinite tail adds more.`, 'Apply a/(1−r).');
    return task;
  },
};

export const seriesTaylorCoeff = {
  id: 'series-taylor-coeff', ...meta('calc-series', 'Taylor coefficients of e^{kx}', 'challenge', 2, ['series', 'taylor', 'calculus']),
  make(rng) {
    const k = randInt(rng, 1, 3), n = randInt(rng, 2, 5);
    const num = k ** n, den = factorial(n);
    const ans = num / den;
    const task = numericTask({
      generator: 'series-taylor-coeff', ...meta('calc-series', 'Taylor coefficients of e^{kx}', 'challenge', 2, ['series', 'taylor', 'calculus']),
      prompt: `Find the coefficient of $x^{${n}}$ in the Maclaurin series of $e^{${k === 1 ? '' : k}x}$.`,
      answer: ans, display: fracStr(num, den), tolerance: 1e-6,
      hints: [
        `$e^u=\\sum_{m=0}^{\\infty}\\frac{u^m}{m!}$; substitute $u=${k === 1 ? '' : k}x$.`,
        `The $x^{${n}}$ term is $\\frac{(${k === 1 ? '' : k}x)^{${n}}}{${n}!}$.`,
        `Coefficient $=\\frac{${k}^{${n}}}{${n}!}=\\frac{${num}}{${den}}$.`,
      ],
      solution: `Since $e^{${k === 1 ? '' : k}x}=\\sum_{m=0}^\\infty\\frac{(${k === 1 ? '' : k}x)^m}{m!}$, the $x^{${n}}$ coefficient is $\\frac{${k}^{${n}}}{${n}!}=\\frac{${num}}{${den}}=${fracStr(num, den)}$.`,
      insight: 'Replacing x by kx multiplies the degree-n coefficient by kⁿ.',
    });
    addMistake(task, k ** n / n, 'Forgot factorial in denominator', `The denominator is ${n}!, not ${n}.`, 'Recall e^u = Σ u^m/m!.');
    addMistake(task, k ** (n - 1) / den, 'Used k^(n−1)', `The numerator is k^${n}=${num}, not k^${n - 1}=${k ** (n - 1)}.`, 'Substitute u=kx and raise to the nth power.');
    addMistake(task, 1 / den, 'Ignored k^n', `There is also the factor ${k}^{${n}} from (${k === 1 ? '' : k}x)^${n}.`, `Multiply 1/${den} by ${k}^{${n}}.`);
    return task;
  },
};

export const seriesConvergence = {
  id: 'series-convergence', ...meta('calc-series', 'Convergence of p-series', 'core', 2, ['series', 'convergence', 'calculus']),
  make(rng) {
    const p = pick(rng, [0.5, 1, 1.5, 2, 3, 4]);
    const converges = p > 1;
    const pLabel = p === 0.5 ? '1/2' : String(p);
    const raw = [
      { text: 'Converges absolutely', correct: converges, feedback: `The p-series $\\sum 1/n^p$ converges exactly when $p>1$. Here p=${pLabel}, so ${converges ? 'it converges.' : 'it diverges.'}` },
      { text: 'Converges conditionally', correct: false, feedback: `All terms $1/n^p$ are positive, so conditional convergence (which only happens for some alternating/signed series) cannot occur here.` },
      { text: 'Diverges', correct: !converges, feedback: `The p-series test: $\\sum 1/n^p$ diverges for $p\\le1$ and converges for $p>1$. Here p=${pLabel}, so ${converges ? 'it converges.' : 'it diverges.'}` },
      { text: 'Converges only at x = 0', correct: false, feedback: 'This is a numerical series (no x), not a power series; it either converges to a number or diverges.' },
    ];
    const opts = shuffle(rng, raw);
    const correctIndex = opts.findIndex((o) => o.correct);
    const task = choiceTask({
      generator: 'series-convergence', ...meta('calc-series', 'Convergence of p-series', 'core', 2, ['series', 'convergence', 'calculus']),
      prompt: `Does the series $\\sum_{n=1}^{\\infty}\\frac{1}{n^{${pLabel}}}$ converge or diverge?`,
      options: opts.map((o) => o.text), correctIndex,
      optionFeedback: opts.map((o) => o.feedback),
      hints: [
        'This is a p-series $\\sum 1/n^p$.',
        'The p-series converges iff p > 1 (diverges for p ≤ 1).',
        `Here p = ${pLabel}.`,
      ],
      solution: `By the p-series test, $\\sum_{n=1}^\\infty n^{-p}$ converges iff $p>1$. Here $p=${pLabel}$, so the series ${converges ? 'converges' : 'diverges'}.`,
      insight: 'p > 1 is the exact convergence threshold for p-series; the harmonic case p=1 diverges.',
    });
    opts.forEach((o, i) => { if (!o.correct) addOptionMistake(task, i, o.text === 'Converges conditionally' ? 'Positive terms cannot converge conditionally' : 'Wrong convergence verdict', o.feedback, `Compare p=${pLabel} with 1.`); });
    return task;
  },
};

export const diffeqGrowth = {
  id: 'diffeq-growth', ...meta('calc-diffeq', 'Exponential growth IVP', 'core', 2, ['differential-equations', 'exponential', 'calculus']),
  make(rng) {
    const k = randInt(rng, 1, 3), y0 = randInt(rng, 1, 5), t = randInt(rng, 1, 2);
    const ans = y0 * Math.exp(k * t);
    const task = numericTask({
      generator: 'diffeq-growth', ...meta('calc-diffeq', 'Exponential growth IVP', 'core', 2, ['differential-equations', 'exponential', 'calculus']),
      prompt: `Solve the initial value problem $y'=${k === 1 ? '' : k}y$ with $y(0)=${y0}$. Find $y(${t})$. Give a decimal to at least 2 decimal places.`,
      answer: ans, display: `${y0}e^{${k * t}} ≈ ${fmtNum(ans, 3)}`, tolerance: 0.02,
      hints: [
        'Separate: $dy/y = k\\,dt$.',
        'Integrate: $\\ln|y|=kt+C$, so $y=Ae^{kt}$.',
        `Use $y(0)=${y0}$ to get $A=${y0}$, then evaluate at $t=${t}$.`,
      ],
      solution: `Separating gives $\\frac{dy}{y}=${k}\\,dt$, so $\\ln|y|=${k === 1 ? '' : k}t+C$ and $y=Ae^{${k}t}$. From $y(0)=${y0}$ we get $A=${y0}$. Therefore $y(${t})=${y0}e^{${k * t}}\\approx${fmtNum(ans, 4)}$.`,
      insight: 'The solution of y′=ky with y(0)=y0 is y(t)=y0 e^{kt}; exponential growth compounds continuously.',
    });
    addMistake(task, y0 * (1 + k * t), 'Used linear growth', `Exponential growth is $${y0}e^{${k * t}}$, not linear $${y0}(1+${k * t})$.`, 'Solve by separating variables to get an exponential.');
    if (t !== 1) addMistake(task, y0 * Math.exp(k), 'Forgot the time t', `You evaluated at t=1 instead of t=${t}.`, `Substitute t=${t} in e^{${k}t}.`);
    addMistake(task, y0 + k * t, 'Added instead of multiplying exponent', `The solution multiplies by $e^{${k * t}}$, not adds ${k * t}.`, 'Solve the differential equation first.');
    return task;
  },
};

export const diffeqSeparable = {
  id: 'diffeq-separable', ...meta('calc-diffeq', 'Separable shifted exponential', 'challenge', 2, ['differential-equations', 'separation', 'calculus']),
  make(rng) {
    const k = randInt(rng, 1, 2), c = randInt(rng, 1, 3);
    let y0 = randInt(rng, 1, 6);
    while (y0 === c) y0 = randInt(rng, 1, 7);
    const ans = c + (y0 - c) * Math.exp(k);
    const task = numericTask({
      generator: 'diffeq-separable', ...meta('calc-diffeq', 'Separable shifted exponential', 'challenge', 2, ['differential-equations', 'separation', 'calculus']),
      prompt: `Solve $\\frac{dy}{dt}=${k === 1 ? '' : k}(y-${c})$ with $y(0)=${y0}$. Find $y(1)$ to at least 2 decimal places.`,
      answer: ans, display: `${c}${y0 - c >= 0 ? '+' : '-'}${Math.abs(y0 - c)}e^${k} ≈ ${fmtNum(ans, 3)}`, tolerance: 0.03,
      hints: [
        `Let $u=y-${c}$; then $du/dt=${k}u$ — pure exponential growth.`,
        `So $u(t)=u(0)e^{${k}t}=(${y0}-${c})e^{${k}t}$.`,
        `Add ${c} back: $y(t)=${c}+(${y0}-${c})e^{${k}t}$; evaluate at t=1.`,
      ],
      solution: `Set $u=y-${c}$. Then $u'=${k === 1 ? '' : k}u$, so $u=(${y0}-${c})e^{${k}t}$ and $y(t)=${c}+(${y0}-${c})e^{${k}t}$. At $t=1$: $y(1)=${c}+(${y0}-${c})e^{${k}}\\approx${fmtNum(ans, 4)}$.`,
      insight: 'Shifting by the equilibrium turns any linear equation y′=k(y−c) into plain exponential growth.',
    });
    addMistake(task, y0 + k * (y0 - c), 'Linearised the exponential', `The exponential is $e^{${k}}$, not the linear approximation $1+${k}$.`, 'Solve d(y−c)/(y−c) = k dt.');
    addMistake(task, y0 * Math.exp(k), 'Ignored the equilibrium shift c', `You solved y′=ky instead of y′=${k}(y−${c}); subtract ${c}, solve, then add it back.`, 'Shift u = y − c.');
    addMistake(task, c, 'Gave the equilibrium', `${c} is the constant equilibrium solution; the initial value ${y0}≠${c} means the solution moves.`, 'Use the initial condition to find the constant.');
    return task;
  },
};

export const mvtQuadratic = {
  id: 'mvt-quadratic', ...meta('calc-curve-analysis', 'Mean Value Theorem point', 'core', 2, ['derivatives', 'mvt', 'calculus']),
  make(rng) {
    const a = randInt(rng, 1, 4), b = randInt(rng, 0, 5), cEnd = pick(rng, [2, 4, 6, 8]);
    const ans = cEnd / 2;
    const task = numericTask({
      generator: 'mvt-quadratic', ...meta('calc-curve-analysis', 'Mean Value Theorem point', 'core', 2, ['derivatives', 'mvt', 'calculus']),
      prompt: `For $f(x)=${polyTex([a, b, 0])}$ on $[0,${cEnd}]$, find the value $x=c$ guaranteed by the Mean Value Theorem with $0<c<${cEnd}$.`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        `Average slope $=\\frac{f(${cEnd})-f(0)}{${cEnd}}$.`,
        `Compute $f(${cEnd})=${a * cEnd * cEnd + b * cEnd}$; divide by ${cEnd} to get the average slope.`,
        `Set $f'(c)=${polyTex([2 * a, b])}$ equal to the average slope and solve.`,
      ],
      solution: `The average slope is $\\frac{f(${cEnd})-f(0)}{${cEnd}-0}=\\frac{${a * cEnd * cEnd + b * cEnd}}{${cEnd}}=${a * cEnd + b}$. Since $f'(x)=${polyTex([2 * a, b])}$, setting $f'(c)=${a * cEnd + b}$ gives $${2 * a}c${b ? (b > 0 ? ` + ${b}` : ` - ${-b}`) : ''}=${a * cEnd + b}$, so $c=${ans}$.`,
      insight: 'For any quadratic, the MVT point is the midpoint of the interval — the tangent slope at the midpoint equals the secant slope.',
    });
    addMistake(task, cEnd, 'Used an endpoint', 'The MVT guarantees c strictly inside (0,end), and at the endpoint the tangent slope does not generally equal the secant slope.', `Solve f'(c) = average slope; c=${ans}.`);
    addMistake(task, 0, 'Used the other endpoint', 'c must lie strictly inside the interval; the endpoint x=0 is not allowed.', `Set f'(c) equal to the average slope.`);
    addMistake(task, cEnd / 4, 'Divided by 4 instead of 2', `For ax²+bx, f'(c)=2ac+b and the average slope is a·${cEnd}+b; solving gives c=${cEnd}/2.`, 'Solve 2a c + b = a c_end + b.');
    return task;
  },
};

export const CALCULUS_B = [
  integralPoly, integralUsub, areaBetween, riemannEstimate, averageValue, volumeRevolution,
  seriesGeometric, seriesTaylorCoeff, seriesConvergence, diffeqGrowth, diffeqSeparable, mvtQuadratic,
];
