/* Procedural calculus generators, part A: limits, derivatives & basic applications. */
import {
  randInt, pick, shuffle, fracStr, fracTex, fmtNum, polyTex, numericTask, choiceTask,
  addMistake, addOptionMistake,
} from './core.js';

const linTex = (m, b) => {
  const mt = m === 1 ? 'x' : m === -1 ? '-x' : `${m}x`;
  if (!b) return mt;
  return `${mt}${b > 0 ? ` + ${b}` : ` - ${-b}`}`;
};

const meta = (topic, skill, difficulty = 'core', level = 1, tags = []) => ({ topic, skill, difficulty, level, tags });

// ---------------------------------------------------------------------------
// Limits
// ---------------------------------------------------------------------------
export const limitFactor = {
  id: 'limit-factor', ...meta('calc-limits', 'Factoring 0/0 limits', 'core', 1, ['limits', 'calculus']),
  make(rng) {
    const a = randInt(rng, 1, 7);
    const c = randInt(rng, 1, 4);
    const ans = 2 * c * a;
    const task = numericTask({
      generator: 'limit-factor', ...meta('calc-limits', 'Factoring 0/0 limits', 'core', 1, ['limits', 'calculus']),
      prompt: `Evaluate $\\lim_{x\\to ${a}}\\frac{${c === 1 ? '' : c}x^2 - ${c * a * a}}{x - ${a}}$.`,
      answer: ans, display: String(ans),
      hints: [
        'Direct substitution gives $0/0$ — an indeterminate form.',
        `Factor the numerator: $${c === 1 ? '' : c}x^2-${c * a * a}=${c === 1 ? '' : c}(x-${a})(x+${a})$.`,
        `Cancel $x-${a}$ (valid for $x\\ne${a}$) and evaluate the remaining linear factor at $x=${a}$.`,
      ],
      solution: `Factor the numerator: $${c === 1 ? '' : c}x^2-${c * a * a}=${c === 1 ? '' : c}(x-${a})(x+${a})$. For $x\\ne${a}$, the fraction equals $${c === 1 ? '' : c}(x+${a})$. Letting $x\\to${a}$ gives $${c === 1 ? '' : c}(2\\cdot${a})=${ans}$.`,
      insight: 'A removable 0/0 usually hides a common factor; cancel it before substituting.',
    });
    addMistake(task, c * a, 'Forgot the factor 2', `Expanding $(x-${a})(x+${a})$ gives $x+${a}$ after cancelling, which at $x=${a}$ is $${2 * a}$, then multiply by ${c}. You may have dropped a factor of 2 somewhere.`, `After cancelling, evaluate $${c === 1 ? '' : c}(x+${a})$ at $x=${a}$.`);
    addMistake(task, 2 * a, 'Dropped coefficient c', `The original numerator had a factor ${c}; it survives the cancellation.`, `Multiply your result by ${c}.`);
    addMistake(task, 0, 'Stopped at 0/0', '0/0 is indeterminate, not the limit. Factor and cancel first.', 'Try factoring the numerator.');
    return task;
  },
};

export const limitConjugate = {
  id: 'limit-conjugate', ...meta('calc-limits', 'Conjugate limits', 'core', 1, ['limits', 'radicals', 'calculus']),
  make(rng) {
    const n = randInt(rng, 2, 8);
    const a = n * n;
    const ans = 1 / (2 * n);
    const task = numericTask({
      generator: 'limit-conjugate', ...meta('calc-limits', 'Conjugate limits', 'core', 1, ['limits', 'radicals', 'calculus']),
      prompt: `Evaluate $\\lim_{x\\to0}\\frac{\\sqrt{x+${a}}-${n}}{x}$.`,
      answer: ans, display: fracStr(1, 2 * n), tolerance: 1e-6,
      hints: [
        'Substituting $x=0$ gives $0/0$.',
        `Multiply numerator and denominator by the conjugate $\\sqrt{x+${a}}+${n}$.`,
        `The numerator becomes $(x+${a})-${a}=x$; cancel $x$ and substitute $x=0$.`,
      ],
      solution: `Multiply by $\\frac{\\sqrt{x+${a}}+${n}}{\\sqrt{x+${a}}+${n}}$. The numerator becomes $(x+${a})-${n}^2=x$, so the expression is $\\frac{1}{\\sqrt{x+${a}}+${n}}$ for $x\\ne0$. Letting $x\\to0$ gives $\\frac{1}{${n}+${n}}=\\frac{1}{${2 * n}}$.`,
      insight: 'Conjugates turn a difference of square roots into a factorable expression.',
    });
    addMistake(task, 1 / n, 'Lost the factor 2', `The denominator after multiplying by the conjugate is $\\sqrt{${a}}+${n}=2\\cdot${n}$, not ${n}.`, 'Evaluate $\\sqrt{x+a}+n$ at x=0.');
    addMistake(task, 0, 'Stopped at 0/0', 'Multiply by the conjugate to resolve the indeterminate form.', 'Rationalise the numerator.');
    addMistake(task, 1 / a, 'Used a instead of √a', `Here $a=${a}=${n}^2$, so $\\sqrt a=${n}$, not ${a}.`, `Note $\\sqrt{${a}}=${n}$.`);
    return task;
  },
};

export const limitSinc = {
  id: 'limit-sinc', ...meta('calc-limits', 'Special trig limit', 'core', 1, ['limits', 'trigonometry', 'calculus']),
  make(rng) {
    let k = randInt(rng, 1, 6), m = randInt(rng, 1, 5);
    while (k === m) k = randInt(rng, 1, 7);
    const ans = k / m;
    const task = numericTask({
      generator: 'limit-sinc', ...meta('calc-limits', 'Special trig limit', 'core', 1, ['limits', 'trigonometry', 'calculus']),
      prompt: `Evaluate $\\lim_{x\\to0}\\frac{\\sin(${k === 1 ? '' : k}x)}{${m === 1 ? '' : m}x}$.`,
      answer: ans, display: fracStr(k, m), tolerance: 1e-6,
      hints: [
        'Use the special limit $\\lim_{u\\to0}\\frac{\\sin u}{u}=1$ (radians).',
        `Rewrite with $u=${k === 1 ? '' : k}x$: $\\frac{\\sin(${k === 1 ? '' : k}x)}{${m === 1 ? '' : m}x}=\\frac{${k}}{${m}}\\cdot\\frac{\\sin(${k === 1 ? '' : k}x)}{${k === 1 ? '' : k}x}$.`,
        'Let $x\\to0$ (so $u\\to0$) and simplify the constant factor.',
      ],
      solution: `Write $\\frac{\\sin(${k === 1 ? '' : k}x)}{${m === 1 ? '' : m}x}=\\frac{${k}}{${m}}\\cdot\\frac{\\sin(${k === 1 ? '' : k}x)}{${k === 1 ? '' : k}x}$. As $x\\to0$, the fraction $\\frac{\\sin(${k === 1 ? '' : k}x)}{${k === 1 ? '' : k}x}\\to1$, so the limit is $\\frac{${k}}{${m}}=${fracStr(k, m)}$.`,
      insight: 'The factor k comes from the chain rule; sin(0)=0 alone would miss the leading linear term.',
    });
    addMistake(task, k * m, 'Multiplied instead of divided', `The coefficient is $\\frac{${k}}{${m}}$, not $${k}\\cdot${m}$.`, 'Write sin(kx)/(kx) and keep the ratio k/m outside.');
    addMistake(task, m / k, 'Inverted the ratio', `The numerator has ${k === 1 ? '' : k}x and the denominator ${m === 1 ? '' : m}x; the ratio is ${k}/${m}.`, 'Compare coefficients of x in sin(kx) and the denominator.');
    addMistake(task, 0, 'Assumed sin(→0) makes the limit 0', 'Both numerator and denominator vanish; the ratio has a finite nonzero limit.', 'Use sin u/u → 1.');
    return task;
  },
};

export const limitExpInf = {
  id: 'limit-exp-inf', ...meta('calc-limits', 'Exponential limits · e', 'core', 2, ['limits', 'exponential', 'calculus']),
  make(rng) {
    const a = randInt(rng, 1, 5), b = randInt(rng, 1, 4);
    const ans = a * b;
    const task = numericTask({
      generator: 'limit-exp-inf', ...meta('calc-limits', 'Exponential limits · e', 'core', 2, ['limits', 'exponential', 'calculus']),
      prompt: `If $L=\\lim_{x\\to\\infty}\\left(1+\\frac{${a}}{x}\\right)^{${b === 1 ? '' : b}x}$, what is $\\ln L$?`,
      answer: ans, display: String(ans),
      hints: [
        `Write the exponent ${b === 1 ? '' : b}x as $\\frac{${a * b}}{${a}}x$ and use $(1+u)^{1/u}\\to e$ with $u=${a}/x$.`,
        `$\\left(1+\\frac{${a}}{x}\\right)^{${b === 1 ? '' : b}x}=\\left[\\left(1+\\frac{${a}}{x}\\right)^{x/${a}}\\right]^{${a}\\cdot${b}}$.`,
        'The bracket tends to e, so L = e^(ab) and ln L = ab.',
      ],
      solution: `Let $u=${a}/x\\to0$. Then $\\left(1+\\frac{${a}}{x}\\right)^{${b === 1 ? '' : b}x}=\\left[(1+u)^{1/u}\\right]^{${a}\\cdot${b}}\\to e^{${a}\\cdot${b}}=e^{${ans}}$. Hence $\\ln L=${ans}$.`,
      insight: 'The exponent multiplier b and the base numerator a multiply in the limit: L = e^(ab).',
    });
    addMistake(task, a + b, 'Added instead of multiplying', `The exponent becomes ab, not a+b: the base parameter a sits in the exponent after rewriting with u=a/x.`, `Compute ${a}·${b}.`);
    addMistake(task, a, 'Forgot factor b', `The outer exponent contributes a factor ${b} as well as the base coefficient ${a}.`, 'Both a and b appear in the exponent of e.');
    addMistake(task, 0, 'Took ln L = 0 (assumed L=1)', 'The base is 1+a/x > 1 raised to a growing power, so the limit is e^(ab), not 1.', 'Use the standard (1+u)^(1/u) → e limit.');
    return task;
  },
};

export const limitLhopital = {
  id: 'limit-lhopital', ...meta('calc-limits', "L'Hôpital / Taylor limit", 'challenge', 3, ['limits', 'lhopital', 'taylor', 'calculus']),
  make(rng) {
    const a = randInt(rng, 1, 6);
    const ans = a * a / 2;
    const task = numericTask({
      generator: 'limit-lhopital', ...meta('calc-limits', "L'Hôpital / Taylor limit", 'challenge', 3, ['limits', 'lhopital', 'taylor', 'calculus']),
      prompt: `Evaluate $\\lim_{x\\to0}\\frac{e^{${a === 1 ? '' : a}x}-1-${a === 1 ? '' : a}x}{x^2}$.`,
      answer: ans, display: fracStr(a * a, 2), tolerance: 1e-6,
      hints: [
        `Substituting x=0 gives 0/0. Apply L'Hôpital once: numerator derivative ${a === 1 ? '' : a}e^{${a === 1 ? '' : a}x}-${a === 1 ? '' : a}, denominator 2x.`,
        'It is still 0/0; apply L\'Hôpital a second time.',
        'Or expand: $e^{ax}=1+ax+\\frac{(ax)^2}{2}+\\cdots$.',
      ],
      solution: `Using the Maclaurin expansion, $e^{${a === 1 ? '' : a}x}=1+${a === 1 ? '' : a}x+\\frac{(${a === 1 ? '' : a}x)^2}{2}+O(x^3)$. Subtracting $1+${a === 1 ? '' : a}x$ leaves $\\frac{${a * a === 1 ? 'x^2' : `${a * a}x^2`}}{2}+O(x^3)$; dividing by $x^2$ and letting $x\\to0$ gives $\\frac{${a * a}}{2}=${fracStr(a * a, 2)}$. Twice applying L'Hôpital's rule gives the same value.`,
      insight: 'The first nonzero term of the Taylor series shows the limit immediately; two derivatives of L\'Hôpital reveal the same coefficient.',
    });
    addMistake(task, 0, 'Stopped after one L\'Hôpital step', `After one step you get $\\frac{${a}e^{${a}x}-${a}}{2x}$, still 0/0. Apply L'Hôpital again or expand to x².`, 'Differentiate once more.');
    addMistake(task, a, 'Forgot to differentiate the linear term?', `The linear terms cancel; the first surviving term is the quadratic one with coefficient ${a * a}/2.`, 'Expand to x².');
    addMistake(task, a * a, 'Forgot the factor 1/2', 'The coefficient of x² in e^(ax) is a²/2, not a².', 'Remember (ax)^2/2.');
    return task;
  },
};

// ---------------------------------------------------------------------------
// Derivatives
// ---------------------------------------------------------------------------
export const derivPoly = {
  id: 'deriv-poly', ...meta('calc-derivatives', 'Polynomial derivatives at a point', 'core', 1, ['derivatives', 'polynomials', 'calculus']),
  make(rng) {
    const c3 = randInt(rng, 1, 4);
    const c2 = randInt(rng, -4, 4);
    const c1 = randInt(rng, -5, 5);
    const c0 = randInt(rng, -5, 5);
    const x = randInt(rng, -3, 3);
    const f = (t) => c3 * t ** 3 + c2 * t ** 2 + c1 * t + c0;
    const df = (t) => 3 * c3 * t ** 2 + 2 * c2 * t + c1;
    const ans = df(x);
    const task = numericTask({
      generator: 'deriv-poly', ...meta('calc-derivatives', 'Polynomial derivatives at a point', 'core', 1, ['derivatives', 'polynomials', 'calculus']),
      prompt: `If $f(x)=${polyTex([c3, c2, c1, c0])}$, find $f'(${x})$.`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        'Differentiate term by term with the power rule.',
        `The derivative is $f'(x)=${polyTex([3 * c3, 2 * c2, c1])}$.`,
        `Substitute $x=${x}$ and simplify.`,
      ],
      solution: `By the power rule, $f'(x)=${polyTex([3 * c3, 2 * c2, c1])}$. Evaluating at $x=${x}$ gives $f'(${x})=${ans}$.`,
      insight: 'The constant term disappears under differentiation; every power drops by one and gains its old exponent as a factor.',
    });
    addMistake(task, f(x), 'Answered f(x) instead of f′(x)', `You evaluated the original function at ${x}: f(${x})=${f(x)}. The question asks for the derivative.`, 'Differentiate first, then substitute.');
    addMistake(task, 3 * c3 * x * x + c2 * x + c1, 'Forgot the factor 2 on x² term', 'The derivative of $c_2x^2$ is $2c_2x$, not $c_2x$.', 'Differentiate x² to get 2x.');
    addMistake(task, 3 * c3 * x * x + 2 * c2 * x + c1 + c0, 'Added the constant back', 'The derivative of a constant is 0.', 'Drop the constant term when differentiating.');
    addMistake(task, 3 * c3 * x * x + 2 * c2 * x, 'Forgot the linear term derivative c₁', `The derivative of ${c1}x is ${c1}.`, 'Differentiate every term, including the linear one.');
    return task;
  },
};

export const derivProduct = {
  id: 'deriv-product', ...meta('calc-rules', 'Product rule', 'core', 1, ['derivatives', 'product-rule', 'calculus']),
  make(rng) {
    const a = randInt(rng, 1, 4), b = randInt(rng, -5, 5);
    const c = randInt(rng, 1, 3), d = randInt(rng, -4, 4), e = randInt(rng, -4, 4);
    const x = randInt(rng, -2, 2);
    const u = (t) => a * t + b;
    const v = (t) => c * t * t + d * t + e;
    const du = a;
    const dv = (t) => 2 * c * t + d;
    const ans = du * v(x) + u(x) * dv(x);
    const task = numericTask({
      generator: 'deriv-product', ...meta('calc-rules', 'Product rule', 'core', 1, ['derivatives', 'product-rule', 'calculus']),
      prompt: `If $f(x)=(${linTex(a, b)})(${polyTex([c, d, e])})$, find $f'(${x})$.`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        'Use the product rule: $(uv)\'=u\'v+uv\'$.',
        `Here $u=${linTex(a, b)}$ so $u'=${a}$, and $v=${polyTex([c, d, e])}$ so $v'=${polyTex([2 * c, d])}$.`,
        `Evaluate $u'v+uv'$ at $x=${x}$.`,
      ],
      solution: `With $u(x)=${linTex(a, b)}$ and $v(x)=${polyTex([c, d, e])}$, $u'=${a}$ and $v'(x)=${polyTex([2 * c, d])}$. Then $f'(x)=u'v+uv'$, so at $x=${x}$: $f'(${x})=${a}\\cdot(${v(x)})+(${u(x)})\\cdot(${dv(x)})=${ans}$.`,
      insight: 'The product rule has two terms; omitting either one loses part of the change.',
    });
    addMistake(task, du * dv(x), 'Used f′g′', `You multiplied the derivatives ${a} and ${dv(x)}. The product rule is $u'v+uv'$, not $u'v'$.`, 'Write both terms $u\'v$ and $uv\'$ separately.');
    addMistake(task, du * v(x), 'Dropped the second product-rule term', `You kept only $u'v=${du * v(x)}$; add $uv'=${u(x) * dv(x)}$.`, 'Both factors remain in their own term.');
    addMistake(task, u(x) * dv(x), 'Dropped the first product-rule term', `You kept only $uv'=${u(x) * dv(x)}$; add $u'v=${du * v(x)}$.`, 'Use $(uv)\'=u\'v+uv\'$ with both terms.');
    return task;
  },
};

export const derivQuotient = {
  id: 'deriv-quotient', ...meta('calc-rules', 'Quotient rule', 'core', 2, ['derivatives', 'quotient-rule', 'calculus']),
  make(rng) {
    let a = randInt(rng, 1, 5), b = randInt(rng, -4, 4), c = randInt(rng, 1, 4), d = randInt(rng, -4, 4), x = randInt(rng, -2, 2);
    while (c * x + d === 0) x = randInt(rng, -2, 2);
    const num = a * d - b * c;
    const denom = (c * x + d) ** 2;
    const ans = num / denom;
    const task = numericTask({
      generator: 'deriv-quotient', ...meta('calc-rules', 'Quotient rule', 'core', 2, ['derivatives', 'quotient-rule', 'calculus']),
      prompt: `If $f(x)=\\frac{${linTex(a, b)}}{${linTex(c, d)}}$, find $f'(${x})$.`,
      answer: ans, display: fracStr(num, denom), tolerance: 1e-6,
      hints: [
        'Use the quotient rule: $\\left(\\frac uv\\right)\'=\\frac{u\'v-uv\'}{v^2}$.',
        `Here $u'=${a}$, $v'=${c}$, so the numerator is $${a}(${linTex(c, d)})-${c}(${linTex(a, b)})=${num}$.`,
        `Evaluate the denominator $(${linTex(c, d)})^2$ at $x=${x}$ and divide.`,
      ],
      solution: `With $u=${linTex(a, b)}$ and $v=${linTex(c, d)}$, $u'=${a}$, $v'=${c}$, the numerator is $u'v-uv'=${a}(${linTex(c, d)})-${c}(${linTex(a, b)})=${num}$ (constant!). Therefore $f'(x)=\\frac{${num}}{(${linTex(c, d)})^2}$ and $f'(${x})=\\frac{${num}}{${denom}}=${fracStr(num, denom)}$.`,
      insight: 'For a Möbius function (linear over linear), the derivative numerator is the constant ad−bc.',
    });
    addMistake(task, -num / denom, 'Reversed numerator order', `You used $v'u-u'v$? The quotient rule numerator is $u'v-uv'=${num}$, not its negative.`, 'Write u\'v − u v\' in that order.');
    addMistake(task, num / (c * x + d), 'Forgot to square the denominator', 'The quotient rule denominator is $(cx+d)^2$.', 'Square the denominator.');
    addMistake(task, a / c, 'Derivative of ratio of slopes', `The derivative of a quotient is not $a/c$; apply the quotient rule.`, 'Use (u\'v−uv\')/v².');
    return task;
  },
};

export const derivChain = {
  id: 'deriv-chain', ...meta('calc-rules', 'Chain rule (power of a quadratic)', 'core', 2, ['derivatives', 'chain-rule', 'calculus']),
  make(rng) {
    const n = randInt(rng, 2, 4);
    const a = randInt(rng, 1, 3), b = randInt(rng, -3, 3), c = randInt(rng, 0, 4);
    let x = randInt(rng, -2, 2);
    let inner = a * x * x + b * x + c;
    while (inner === 0) { x = randInt(rng, -2, 2); inner = a * x * x + b * x + c; }
    const dinner = 2 * a * x + b;
    const ans = n * inner ** (n - 1) * dinner;
    const task = numericTask({
      generator: 'deriv-chain', ...meta('calc-rules', 'Chain rule (power of a quadratic)', 'core', 2, ['derivatives', 'chain-rule', 'calculus']),
      prompt: `If $f(x)=(${polyTex([a, b, c])})^{${n}}$, find $f'(${x})$.`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        `Let $u=${polyTex([a, b, c])}$, so $f=u^{${n}}$. Use $f'=${n}u^{${n}-1}\\cdot u'$.`,
        `Here $u'=${polyTex([2 * a, b])}$, which at $x=${x}$ is ${dinner}.`,
        `The inner value is $u=${inner}$; compute $${n}\\cdot${inner < 0 ? `(${inner})` : inner}^{${n - 1}}\\cdot${dinner < 0 ? `(${dinner})` : dinner}$.`,
      ],
      solution: `Let $u=${polyTex([a, b, c])}$. Then $f=u^{${n}}$, so $f'=${n}u^{${n - 1}}u'$. At $x=${x}$, $u=${inner}$ and $u'=${dinner}$. Hence $f'(${x})=${n}\\cdot${inner < 0 ? `(${inner})` : inner}^{${n - 1}}\\cdot${dinner < 0 ? `(${dinner})` : dinner}=${ans}$.`,
      insight: 'The outer power decrement and the inner derivative must both appear.',
    });
    addMistake(task, n * inner ** (n - 1), 'Forgot the inner derivative', `You computed the outer derivative ${n}u^{${n}-1}, but the chain rule also multiplies by u'=${dinner}.`, 'Differentiate the inside and multiply.');
    addMistake(task, dinner, 'Only differentiated the inside', `You kept u'=${dinner} but forgot the outer power rule ${n}u^{${n - 1}}.`, 'Use the full chain rule.');
    addMistake(task, n * inner ** n * dinner, 'Forgot to decrease the exponent', `The power rule changes $u^{${n}}$ to ${n}u^{${n - 1}}, not ${n}u^{${n}}.`, 'Decrease the exponent by 1.');
    return task;
  },
};

export const derivImplicit = {
  id: 'deriv-implicit', ...meta('calc-rules', 'Implicit differentiation (circle)', 'core', 2, ['derivatives', 'implicit', 'calculus']),
  make(rng) {
    let x = 0, y = 0;
    while (x === 0 || y === 0) { x = randInt(rng, -5, 5); y = randInt(rng, -5, 5); }
    const r2 = x * x + y * y;
    const ans = -x / y;
    const task = numericTask({
      generator: 'deriv-implicit', ...meta('calc-rules', 'Implicit differentiation (circle)', 'core', 2, ['derivatives', 'implicit', 'calculus']),
      prompt: `For the curve $x^2+y^2=${r2}$, find $\\frac{dy}{dx}$ at the point $(${x}, ${y})$.`,
      answer: ans, display: fracStr(-x, y), tolerance: 1e-6,
      hints: [
        'Differentiate both sides with respect to x, treating y as a function of x.',
        `You get $2x+2y\\,y'=0$.`,
        `Solve for $y'=-x/y$ and substitute $(x,y)=(${x},${y})$.`,
      ],
      solution: `Differentiating $x^2+y^2=${r2}$ in x gives $2x+2y\\frac{dy}{dx}=0$, so $\\frac{dy}{dx}=-\\frac{x}{y}$. At $(${x},${y})$ this is $-\\frac{${x}}{${y}}=${fracStr(-x, y)}$.`,
      insight: 'The tangent to a circle is perpendicular to its radius: slope = −x/y.',
    });
    addMistake(task, x / y, 'Sign error', 'Differentiating gives 2x + 2y y′ = 0, so y′ = −x/y. The negative sign comes from moving 2x to the other side.', 'Solve 2x+2y y′=0 carefully.');
    addMistake(task, -y / x, 'Inverted the ratio', `You used −y/x; solve 2x+2y y'=0 for y' to see it is −x/y.`, 'Isolate y\'.');
    addMistake(task, -x * y, 'Multiplied instead of divided', 'The derivative is −x/y, a ratio, not a product.', 'Solve for y\' after isolating 2y y′=−2x.');
    return task;
  },
};

export const derivLog = {
  id: 'deriv-log', ...meta('calc-rules', 'Logarithm + chain rule', 'core', 2, ['derivatives', 'logarithm', 'chain-rule', 'calculus']),
  make(rng) {
    const a = randInt(rng, 1, 3), b = randInt(rng, 1, 5), x = randInt(rng, 1, 3);
    const u = a * x * x + b;
    const ans = (2 * a * x) / u;
    const task = numericTask({
      generator: 'deriv-log', ...meta('calc-rules', 'Logarithm + chain rule', 'core', 2, ['derivatives', 'logarithm', 'chain-rule', 'calculus']),
      prompt: `If $f(x)=\\ln(${a === 1 ? '' : a}x^2+${b})$, find $f'(${x})$.`,
      answer: ans, display: fracStr(2 * a * x, u), tolerance: 1e-6,
      hints: [
        'For $\\ln(u(x))$, the derivative is $u\'(x)/u(x)$.',
        `Here $u=${a === 1 ? '' : a}x^2+${b}$ and $u'=${2 * a}x$.`,
        `Evaluate $\\frac{${2 * a === 1 ? '' : 2 * a}x}{${a === 1 ? '' : a}x^2+${b}}$ at $x=${x}$.`,
      ],
      solution: `With $u=${a === 1 ? '' : a}x^2+${b}$, $u'=${2 * a}x$. Thus $f'(x)=\\frac{u'}{u}=\\frac{${2 * a}x}{${a === 1 ? '' : a}x^2+${b}}$. At $x=${x}$: $f'(${x})=\\frac{${2 * a * x}}{${u}}=${fracStr(2 * a * x, u)}$.`,
      insight: 'ln(u) adds a chain-layer: the derivative of the inside divides the result.',
    });
    addMistake(task, 1 / u, 'Forgot the chain numerator u′', `You wrote only 1/u; for $\\ln(ax^2+b)$ multiply by u'=${2 * a}x.`, 'Use u′/u.');
    addMistake(task, 1 / x, 'Treated it as ln x', `The argument is ${a}x^2+${b}, not x.`, 'Apply the chain rule with u = ax²+b.');
    addMistake(task, (2 * a) / u, 'Forgot the factor x', `The derivative of ${a}x²+${b} is ${2 * a}x, not ${2 * a}.`, 'Differentiate ax² to get 2ax.');
    return task;
  },
};

export const derivFtc = {
  id: 'deriv-ftc', ...meta('calc-ftc', 'FTC with a variable upper limit', 'challenge', 2, ['ftc', 'chain-rule', 'calculus']),
  make(rng) {
    const c = randInt(rng, 1, 4), p = pick(rng, [2, 3]), x = pick(rng, [1, 2]);
    const ans = (x ** (2 * p) + c) * p * x ** (p - 1);
    const task = numericTask({
      generator: 'deriv-ftc', ...meta('calc-ftc', 'FTC with a variable upper limit', 'challenge', 2, ['ftc', 'chain-rule', 'calculus']),
      prompt: `If $A(x)=\\int_0^{x^{${p}}}(t^2+${c})\\,dt$, find $A'(${x})$.`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        'FTC Part 1 with upper limit $g(x)$: $\\frac{d}{dx}\\int_0^{g(x)}f(t)\\,dt=f(g(x))g\'(x)$.',
        `Here $f(t)=t^2+${c}$ and $g(x)=x^{${p}}$, so $g'(x)=${p}x^{${p - 1}}$.`,
        `Evaluate $f(x^{${p}})\\,g'(x)$ at $x=${x}$: $f(${x}^{${p}})=${x ** (2 * p) + c}$, $g'(${x})=${p * x ** (p - 1)}$.`,
      ],
      solution: `By FTC and the chain rule, $A'(x)=(x^{${2 * p}}+${c})\\cdot${p}x^{${p - 1}}$. At $x=${x}$: $((${x})^{${2 * p}}+${c})\\cdot${p * x ** (p - 1)}=${x ** (2 * p) + c}\\cdot${p * x ** (p - 1)}=${ans}$.`,
      insight: 'The upper limit is a function of x; the chain factor is what makes FTC work with variable limits.',
    });
    addMistake(task, x ** (2 * p) + c, 'Forgot the chain factor g′(x)', `You evaluated the integrand at the upper limit but forgot to multiply by g'(${x})=${p * x ** (p - 1)}.`, 'Apply f(g(x))·g′(x).');
    addMistake(task, p * x ** (p - 1), 'Forgot the integrand factor', `You kept only g'(${x}); multiply by f(g(x))=t^2+${c} at t=${x}^{${p}}.`, 'The derivative is integrand × limit derivative.');
    addMistake(task, x * x + c, 'Used f(x) instead of f(g(x))', `The integrand is evaluated at the upper limit $x^{${p}}$, not at x. At x=${x}, the upper limit is ${x ** p}.`, 'Substitute t = x^p into t²+c.');
    return task;
  },
};

export const derivChoiceRules = {
  id: 'deriv-choice-rules', ...meta('calc-rules', 'Identifying derivative rules', 'core', 2, ['derivatives', 'rules', 'calculus']),
  make(rng) {
    const templates = [];
    {
      const a = randInt(rng, 1, 5);
      templates.push({
        skill: 'Product rule',
        prompt: `Which expression is the derivative of $f(x)=(x^2+${a})\\sin x$?`,
        correct: `2x\\sin x + (x^2+${a})\\cos x`,
        wrong: [
          { text: `2x\\cos x`, label: 'Used f′·g′', feedback: `You multiplied the derivatives (2x)(cos x). The product rule is u'v+uv', with two terms.`, hint: 'Write u\'v + u v\' separately.' },
          { text: `2x\\sin x + (x^2+${a})\\sin x`, label: 'Derivative of sin is cos, not sin', feedback: `The derivative of $\\sin x$ is $\\cos x$, not $\\sin x$.`, hint: 'Recall (sin x)′ = cos x.' },
          { text: `(x^2+${a})\\cos x`, label: 'Dropped the u′v term', feedback: `You kept only $uv'$; the first term $u'v=2x\\sin x$ is missing.`, hint: 'Use both terms of the product rule.' },
        ],
        hints: ['Use the product rule: $(uv)\'=u\'v+uv\'$.', `With $u=x^2+${a}$ and $v=\\sin x$, find $u'=2x$ and $v'=\\cos x$.`],
        solution: `With $u=x^2+${a}$ and $v=\\sin x$, $u'=2x$ and $v'=\\cos x$. The product rule gives $2x\\sin x+(x^2+${a})\\cos x$.`,
        insight: 'Product rule: differentiate one factor at a time, keeping the other.',
      });
    }
    {
      const a = randInt(rng, 2, 6);
      templates.push({
        skill: 'Quotient rule',
        prompt: `Which expression is the derivative of $f(x)=\\frac{x}{x+${a}}$?`,
        correct: `\\frac{${a}}{(x+${a})^2}`,
        wrong: [
          { text: `\\frac{1}{(x+${a})^2}`, label: 'Numerator slip', feedback: `The quotient-rule numerator is $1\\cdot(x+${a})-x\\cdot1=${a}$, not 1.`, hint: 'Compute u′v − uv′.' },
          { text: `\\frac{${a}}{x+${a}}`, label: 'Forgot to square denominator', feedback: `The quotient rule denominator is $(x+${a})^2$, not $x+${a}$.`, hint: 'Denominator is v².' },
          { text: `-\\frac{${a}}{(x+${a})^2}`, label: 'Sign reversed', feedback: `You used $uv'-u'v$; the rule is $u'v-uv'$, which is positive here.`, hint: 'Order the numerator u′v − uv′.' },
        ],
        hints: ['Use the quotient rule: $(u/v)\'=(u\'v-uv\')/v^2$.', 'u = x, v = x+a so u′=1, v′=1.'],
        solution: `With $u=x$, $v=x+${a}$: $u'v-uv'=(x+${a})-x=${a}$, and the denominator is $(x+${a})^2$. Thus $f'(x)=\\frac{${a}}{(x+${a})^2}$.`,
        insight: 'Quotient rule numerator order matters for the sign.',
      });
    }
    {
      templates.push({
        skill: 'Chain rule · trig',
        prompt: 'Which expression is the derivative of $f(x)=\\cos(x^2)$?',
        correct: '-2x\\sin(x^2)',
        wrong: [
          { text: '-\\sin(x^2)', label: 'Forgot the inner derivative', feedback: `You differentiated the outer function cos but missed the chain factor $2x$ from the inside $x^2$.`, hint: 'Multiply by the derivative of x².' },
          { text: '2x\\sin(x^2)', label: 'Missing the minus sign', feedback: 'The derivative of cos u is −sin u, times u′ = 2x. The result is negative.', hint: '(cos u)′ = −sin u · u′.' },
          { text: '-2x\\cos(x^2)', label: 'Wrong trig derivative', feedback: 'The derivative of cos is −sin, not −cos.', hint: 'Recall cos′ = −sin, sin′ = cos.' },
        ],
        hints: ['Outer function is cos, inner is x².', 'Chain rule: −sin(x²)·2x.'],
        solution: `Let $u=x^2$; then $u'=2x$. The chain rule gives $\\frac{d}{dx}\\cos u=-\\sin u\\cdot u'=-2x\\sin(x^2)$.`,
        insight: 'The chain rule multiplies the outer derivative by the inner derivative.',
      });
    }
    {
      const a = randInt(rng, 2, 5), b = randInt(rng, 1, 5);
      templates.push({
        skill: 'Log derivative · chain rule',
        prompt: `Which expression is the derivative of $f(x)=\\ln(${a}x+${b})$?`,
        correct: `\\frac{${a}}{${a}x+${b}}`,
        wrong: [
          { text: `\\frac{1}{${a}x+${b}}`, label: 'Forgot chain factor a', feedback: `You wrote 1/u but u'=${a}; the derivative is u'/u.`, hint: 'Multiply by derivative of the inside.' },
          { text: `\\frac{${a}}{(${a}x+${b})^2}`, label: 'Used a power-rule denominator', feedback: `The derivative of ln(u) is u'/u, not u'/u².`, hint: 'ln(u)′ = u′/u.' },
          { text: `-\\frac{${a}}{${a}x+${b}}`, label: 'Sign error', feedback: 'For positive argument, ln(ax+b) is increasing, so its derivative is positive.', hint: 'Derivative of ln u is +u′/u.' },
        ],
        hints: ['ln(u) has derivative u′/u.', `Here u = ${a}x+${b}, so u′ = ${a}.`],
        solution: `With $u=${a}x+${b}$, $u'=${a}$. Therefore $f'(x)=\\frac{u'}{u}=\\frac{${a}}{${a}x+${b}}$.`,
        insight: 'The chain rule supplies the numerator u′ in the logarithm derivative.',
      });
    }
    const tpl = pick(rng, templates);
    const distractors = shuffle(rng, tpl.wrong);
    const options = shuffle(rng, [{ text: tpl.correct, correct: true }, ...distractors.map((w) => ({ ...w, correct: false }))]);
    const correctIndex = options.findIndex((o) => o.correct);
    const optionFeedback = options.map((o) => (o.correct ? tpl.insight : o.feedback));
    const task = choiceTask({
      generator: 'deriv-choice-rules', ...meta('calc-rules', tpl.skill, 'core', 2, ['derivatives', 'rules', 'calculus']),
      prompt: tpl.prompt, options: options.map((o) => `$${o.text}$`), correctIndex,
      optionFeedback,
      hints: tpl.hints, solution: tpl.solution, insight: tpl.insight,
    });
    options.forEach((o, i) => { if (!o.correct) addOptionMistake(task, i, o.label, o.feedback, o.hint); });
    return task;
  },
};

export const tangentLine = {
  id: 'tangent-line', ...meta('calc-derivatives', 'Tangent line value & linearisation', 'core', 2, ['derivatives', 'tangent', 'calculus']),
  make(rng) {
    const a = randInt(rng, 1, 3), b = randInt(rng, -3, 3), c = randInt(rng, -4, 4);
    const x0 = randInt(rng, -2, 2);
    const delta = pick(rng, [1, -1]);
    const x1 = x0 + delta;
    const f = (t) => a * t * t + b * t + c;
    const df = (t) => 2 * a * t + b;
    const ans = f(x0) + df(x0) * (x1 - x0);
    const task = numericTask({
      generator: 'tangent-line', ...meta('calc-derivatives', 'Tangent line value & linearisation', 'core', 2, ['derivatives', 'tangent', 'calculus']),
      prompt: `For $f(x)=${polyTex([a, b, c])}$, the tangent line at $x=${x0}$ is drawn. What is its y-value at $x=${x1}$?`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        `The tangent line is $y=f(${x0})+f'(${x0})(x-(${x0}))$.`,
        `Compute $f(${x0})=${f(x0)}$ and $f'(${x0})=${df(x0)}$.`,
        `Substitute $x=${x1}$: $y=${f(x0)}+(${df(x0)})(${x1}-(${x0}))$.`,
      ],
      solution: `The tangent line at $x=${x0}$ is $y=f(${x0})+f'(${x0})(x-(${x0}))$. Here $f(${x0})=${f(x0)}$ and $f'(x)=${polyTex([2 * a, b])}$, so $f'(${x0})=${df(x0)}$. At $x=${x1}$: $y=${f(x0)}+(${df(x0)})\\cdot(${x1}-(${x0}))=${ans}$.`,
      insight: 'The tangent line is the linear approximation to f near x0; away from x0 it drifts from the curve.',
    });
    addMistake(task, f(x1), 'Answered f(x1)', `You evaluated the curve at x=${x1} (${f(x1)}); the tangent line only touches at x=${x0}.`, 'Use the tangent-line formula, not f.');
    addMistake(task, df(x0), 'Gave the slope', `${df(x0)} is the slope f'(${x0}), not the y-value of the line.`, 'Multiply the slope by the run and add f(x0).');
    addMistake(task, f(x0), 'Gave the value at the tangency point', `That is the y-value at x=${x0}; evaluate the line at x=${x1}.`, 'Move along the line by slope × run.');
    addMistake(task, df(x0) * (x1 - x0), 'Forgot f(x0)', `The line is $f(x_0)+m(x-x_0)$, not just $m(x-x_0)$.`, 'Add the y-coordinate of the tangency point.');
    return task;
  },
};

export const motionVelocity = {
  id: 'motion-velocity', ...meta('calc-applications', 'Motion: velocity & acceleration', 'core', 2, ['derivatives', 'motion', 'calculus']),
  make(rng) {
    const a = randInt(rng, 1, 3), b = randInt(rng, -4, 4), c = randInt(rng, -4, 4);
    const t = randInt(rng, 1, 4);
    const kind = pick(rng, ['velocity', 'acceleration']);
    const s = (x) => a * x ** 3 + b * x * x + c * x;
    const v = (x) => 3 * a * x * x + 2 * b * x + c;
    const acc = (x) => 6 * a * x + 2 * b;
    const ans = kind === 'velocity' ? v(t) : acc(t);
    const other = kind === 'velocity' ? acc(t) : v(t);
    const sTex = polyTex([a, b, c, 0], 't');
    const vTex = polyTex([3 * a, 2 * b, c], 't');
    const aTex = polyTex([6 * a, 2 * b], 't');
    const task = numericTask({
      generator: 'motion-velocity', ...meta('calc-applications', 'Motion: velocity & acceleration', 'core', 2, ['derivatives', 'motion', 'calculus']),
      prompt: `A particle's position (in metres) is $s(t)=${sTex}$, with $t$ in seconds. Find its ${kind} at $t=${t}$ seconds.`,
      answer: ans, display: `${ans}`, tolerance: 1e-6,
      hints: [
        kind === 'velocity' ? '$v(t)=s\'(t)$.' : '$a(t)=v\'(t)=s\'\'(t)$.',
        kind === 'velocity' ? `Differentiate term by term: $v(t)=${vTex}$.` : `First $v(t)=${vTex}$, then differentiate again: $a(t)=${aTex}$.`,
        `Evaluate at $t=${t}$.`,
      ],
      solution: `With $s(t)=${sTex}$, the velocity is $v(t)=s'(t)=${vTex}$ and the acceleration is $a(t)=v'(t)=${aTex}$. At $t=${t}$, the ${kind} is ${ans} m/s${kind === 'acceleration' ? '²' : ''}.`,
      insight: 'Velocity is the first derivative of position; acceleration is the second derivative.',
    });
    addMistake(task, s(t), 'Gave position', `${s(t)} is s(${t}), not the ${kind}.`, 'Differentiate position first.');
    addMistake(task, other, `Gave ${kind === 'velocity' ? 'acceleration' : 'velocity'} instead`, `You computed the other derivative (${other}).`, kind === 'velocity' ? 'Velocity is s′(t).' : 'Acceleration is s″(t).');
    addMistake(task, -ans, 'Sign error', `Check the signs of the coefficients when differentiating and substituting t=${t}.`, 'Recalculate carefully term by term.');
    return task;
  },
};

export const optimizeRect = {
  id: 'optimize-rect', ...meta('calc-applications', 'Optimization: maximum rectangle area', 'core', 2, ['derivatives', 'optimization', 'calculus']),
  make(rng) {
    const P = pick(rng, [12, 16, 20, 24, 28, 32, 36, 40]);
    const side = P / 4;
    const ans = side * side;
    const task = numericTask({
      generator: 'optimize-rect', ...meta('calc-applications', 'Optimization: maximum rectangle area', 'core', 2, ['derivatives', 'optimization', 'calculus']),
      prompt: `A rectangle has perimeter $${P}$ metres. What is the maximum possible area, in square metres?`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        'Let sides be x and y with 2x+2y=P, so y=P/2−x.',
        `Area $A(x)=x(${P / 2}-x)=${P / 2}x-x^2$.`,
        `Set $A'(x)=${P / 2}-2x=0$ and verify the sides.`,
      ],
      solution: `Let the sides be x and y, with $2x+2y=${P}$, so $x+y=${P / 2}$ and $y=${P / 2}-x$. The area is $A=x(${P / 2}-x)=${P / 2}x-x^2$. Then $A'=${P / 2}-2x=0$ gives $x=${side}=y$, a square (A''=−2<0). Maximum area $=${side}^2=${ans}$.`,
      insight: 'Among rectangles with fixed perimeter, the square maximizes area.',
    });
    addMistake(task, side, 'Gave the side length', `The optimum side is ${side} m; the question asks for the area ${side}².`, 'Square the optimal side.');
    addMistake(task, P * P / 4, 'Used half-perimeter as side', `P/2=${P / 2} is the sum of two sides, not one side. Max side is P/4=${side}.`, 'Set x+y=P/2, not x=y=P/2.');
    addMistake(task, P * P, 'Squared the perimeter', `Area is measured in m², but the side is only P/4=${side} at the optimum, not P.`, 'Use A=x(P/2−x) and maximize.');
    return task;
  },
};

export const relatedCircle = {
  id: 'related-circle', ...meta('calc-applications', 'Related rates: growing circle', 'core', 2, ['derivatives', 'related-rates', 'calculus']),
  make(rng) {
    const r = randInt(rng, 2, 7), rate = randInt(rng, 1, 4);
    const ans = 2 * r * rate;
    const task = numericTask({
      generator: 'related-circle', ...meta('calc-applications', 'Related rates: growing circle', 'core', 2, ['derivatives', 'related-rates', 'calculus']),
      prompt: `A circle's radius grows at $${rate}$ cm/s. When the radius is $${r}$ cm, its area is increasing at $k\\pi$ cm²/s. Find $k$.`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        'Write the area as a function of time: $A=\\pi r^2$.',
        'Differentiate with respect to time: $dA/dt=2\\pi r\\,dr/dt$.',
        `Substitute $r=${r}$ and $dr/dt=${rate}$; the coefficient of π is $2\\cdot${r}\\cdot${rate}$.`,
      ],
      solution: `$A=\\pi r^2$, so $\\frac{dA}{dt}=2\\pi r\\frac{dr}{dt}$. At $r=${r}$ and $dr/dt=${rate}$, $\\frac{dA}{dt}=2\\pi\\cdot${r}\\cdot${rate}=${ans}\\pi$ cm²/s, hence $k=${ans}$.`,
      insight: 'Even at constant dr/dt, the area grows faster as the radius grows because the circumference factor r increases.',
    });
    addMistake(task, r * rate, 'Forgot the factor 2', 'Differentiating $\\pi r^2$ gives $2\\pi r\\,dr/dt$; the 2 is missing.', 'Use the power rule: derivative of r² is 2r.');
    addMistake(task, 2 * r, 'Forgot dr/dt', 'You multiplied by r but not by the rate at which r changes.', 'Chain rule in time: multiply by dr/dt.');
    addMistake(task, 4 * r * rate, 'Used diameter-like factor 4', 'Area is $\\pi r^2$, not $\\pi(2r)^2$; the coefficient is 2r, not 4r.', 'Differentiate πr², not π(2r)².');
    return task;
  },
};

export const CALCULUS_A = [
  limitFactor, limitConjugate, limitSinc, limitExpInf, limitLhopital,
  derivPoly, derivProduct, derivQuotient, derivChain, derivImplicit, derivLog, derivFtc,
  derivChoiceRules, tangentLine, motionVelocity, optimizeRect, relatedCircle,
];
