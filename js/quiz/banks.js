/**
 * Procedural question banks across every practice domain.
 *
 * Every task is produced by a seeded generator from randomized parameters,
 * with question-specific hints, worked solutions and—wherever a common slip
 * has a predictable wrong value—a mistake diagnosis keyed to that value.
 * Deterministic for a given seed, fresh for every new seed.
 */
import {
  createRng, gcd, lcm, modPow, frac, fracAdd, fracSub, fracMul, fracDiv, fracNum,
  numericQuestion, choiceQuestion, approx, um,
} from './core.js';
import { CALC_GENERATORS, CALC_UNITS } from './calculus.js';
import { CURATED_BANK_DEFS } from './curated.js';
import { CURATED_GOLD_DEFS } from './curated_gold.js';
import { AUX_BANK_GENERATORS } from './aux_bank.js';
import { LINEAR_ALGEBRA_GENERATORS } from './linearalgebra.js';
import { PROBABILITY_GENERATORS } from './probability.js';

// ---------------------------------------------------------------------------
// Small local formatting / cleanup helpers
// ---------------------------------------------------------------------------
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

const texNum = (n) => (n < 0 ? `-${Math.abs(n)}` : String(n));
const texSigned = (n) => (n < 0 ? ` - ${Math.abs(n)}` : ` + ${n}`);
const fracTex = (f) => {
  if (f.d === 1) return String(f.n).replace('-', '−');
  return `${f.n < 0 ? '−' : ''}\\frac{${Math.abs(f.n)}}{${f.d}}`;
};
const fracDisplay = (f) => (f.d === 1 ? String(f.n).replace('-', '−') : `$${fracTex(f)}$`);

function nq(topic, opts) { return numericQuestion({ topic, ...opts }); }
function cq(topic, opts) { return choiceQuestion({ topic, ...opts }); }

// ===========================================================================
// NUMBER THEORY
// ===========================================================================
function ntModPow(rng, level) {
  const mod = rng.pick(level >= 3 ? [7, 9, 11, 13, 17, 19] : [5, 7, 9, 11, 13]);
  const coprimes = [];
  for (let b = 2; b < mod; b++) if (gcd(b, mod) === 1) coprimes.push(b);
  const base = rng.pick(coprimes);
  const exp = rng.int(9, level >= 3 ? 80 : 45);
  let ord = 1, x = base % mod;
  while (x !== 1 && ord <= mod + 2) { x = (x * base) % mod; ord++; }
  const powers = [];
  x = base % mod;
  for (let k = 1; k <= ord; k++) { powers.push(x); x = (x * base) % mod; }
  const rem = exp % ord;
  const answer = modPow(base, exp, mod);
  const shiftWrong = modPow(base, rem + 1, mod);
  return nq('numbertheory', {
    subtopic: 'nt-mod-pow', title: 'Power modulo m', difficulty: level,
    prompt: `What is the remainder when $${base}^{${exp}}$ is divided by $${mod}$?`,
    answer, answerDisplay: String(answer),
    hints: [
      `Reduce the base modulo $${mod}$ first. Then track the cycle of powers: $${base}^1, ${base}^2, \\ldots \\pmod{${mod}}$.`,
      `The powers of $${base}$ modulo $${mod}$ repeat with period $${ord}$ (the order of $${base}$). Since $${exp} = ${Math.floor(exp / ord)}\\cdot ${ord} + ${rem}$, the remainder matches $${base}^{${rem === 0 ? ord : rem}}$.`,
    ],
    solution: `Modulo $${mod}$, the powers of $${base}$ cycle with period $${ord}$: $${powers.join(', ')}$. Write $${exp} \\equiv ${rem} \\pmod{${ord}}$, so $${base}^{${exp}} \\equiv ${base}^{${rem === 0 ? ord : rem}} \\equiv ${answer} \\pmod{${mod}}$.`,
    explain: `Reduce the exponent modulo the cycle length ${ord}; the answer is ${answer}.`,
    mistakes: cleanMistakes([
      { value: shiftWrong, tag: 'shifted one step in the cycle', reason: `The exponent ${exp} leaves remainder ${rem} modulo the period ${ord}, so use term ${rem === 0 ? ord : rem} of the cycle, not the next one.` },
      { value: modPow(base, exp % mod, mod), tag: 'reduced exponent modulo m', reason: `The exponent reduces modulo the multiplicative order ${ord}, not modulo the modulus ${mod}.` },
      { value: modPow(base, exp - 1, mod), tag: 'off-by-one in the exponent', reason: `Use the exponent ${exp} itself when matching the cycle; subtracting 1 moves one step backward.` },
    ], answer),
    concept: { label: 'Power cycles modulo m', formula: `ord(${base}) mod ${mod} = ${ord}` },
  });
}

function ntUnitsDigit(rng, level) {
  const base = rng.pick([2, 3, 7, 8, 9]);
  const exp = rng.int(level >= 3 ? 25 : 12, level >= 3 ? 180 : 90);
  let ord = 1, x = base % 10;
  while (x !== 1 && ord <= 8) { x = (x * base) % 10; ord++; }
  const answer = modPow(base, exp, 10);
  const cycle = [];
  x = base % 10;
  for (let k = 1; k <= ord; k++) { cycle.push(x); x = (x * base) % 10; }
  const rem = exp % ord;
  return nq('numbertheory', {
    subtopic: 'nt-units-digit', title: 'Units digit of a power', difficulty: level,
    prompt: `What is the units digit of $${base}^{${exp}}$?`,
    answer, answerDisplay: String(answer),
    hints: [
      `Only the units digit matters. Compute the powers of $${base}$ modulo 10: $${cycle.join(', ')}, \\ldots$`,
      `The cycle has length $${ord}$. Reduce the exponent: $${exp} \\equiv ${rem} \\pmod{${ord}}$.`,
    ],
    solution: `Powers of $${base}$ end in the repeating cycle $${cycle.join(', ')}$ (period $${ord}$). Since $${exp} \\equiv ${rem} \\pmod{${ord}}$, $${base}^{${exp}}$ ends in the ${rem === 0 ? ord : rem}${rem === 1 ? 'st' : rem === 2 ? 'nd' : rem === 3 ? 'rd' : 'th'} cycle digit: $${answer}$.`,
    explain: `Units digits repeat with period ${ord}; ${base}^${exp} ends in ${answer}.`,
    mistakes: cleanMistakes([
      { value: modPow(base, rem + 1, 10), tag: 'shifted one step in the cycle', reason: `Exponent ${exp} leaves remainder ${rem} modulo ${ord}, so take the ${rem === 0 ? ord : rem}${rem === 1 ? 'st' : rem === 2 ? 'nd' : rem === 3 ? 'rd' : 'th'} entry of $${cycle.join(', ')}$.` },
      { value: (base * exp) % 10, tag: 'multiplied base by exponent', reason: 'You cannot multiply the base and exponent — find the repeating units-digit cycle and reduce the exponent modulo its length.' },
      { value: base % 10, tag: 'gave the units digit of the base', reason: `That is the units digit of $${base}$, not of $${base}^{${exp}}$. Apply the cycle.` },
    ], answer),
    concept: { label: 'Units digit cycle', formula: `period ${ord}: ${cycle.join(' → ')}` },
  });
}

function ntGcdLcm(rng, level) {
  const pairs = [[2, 3], [3, 4], [4, 5], [5, 6], [3, 5], [2, 5], [5, 7], [7, 8], [4, 9], [5, 8]];
  const [x, y] = rng.pick(pairs);
  const k = rng.int(level >= 3 ? 8 : 4, level >= 3 ? 28 : 16);
  const a = k * x, b = k * y;
  const g = k, l = k * x * y;
  const ask = rng.chance(0.5) ? 'gcd' : 'lcm';
  const answer = ask === 'gcd' ? g : l;
  return nq('numbertheory', {
    subtopic: ask === 'gcd' ? 'nt-gcd' : 'nt-lcm', title: ask === 'gcd' ? 'Greatest common divisor' : 'Least common multiple', difficulty: level,
    prompt: ask === 'gcd'
      ? `What is the greatest common divisor of $${a}$ and $${b}$?`
      : `What is the least common multiple of $${a}$ and $${b}$?`,
    answer, answerDisplay: String(answer),
    hints: ask === 'gcd'
      ? ['Use the Euclidean algorithm, or notice both numbers are multiples of a common factor.', `$${a} = ${k} \\cdot ${x}$ and $${b} = ${k} \\cdot ${y}$, where $${x}$ and $${y}$ are coprime.`]
      : ['Use $\\operatorname{lcm}(a,b) = \\frac{ab}{\\gcd(a,b)}$ — find the gcd first.', `$${a} = ${k}\\cdot ${x}$ and $${b} = ${k}\\cdot ${y}$ with $\\gcd(${x}, ${y}) = 1$, so the lcm is $${k}\\cdot ${x}\\cdot ${y}$.`],
    solution: `$${a} = ${k}\\cdot ${x}$ and $${b} = ${k}\\cdot ${y}$ with $\\gcd(${x}, ${y}) = 1$. Therefore $\\gcd(${a}, ${b}) = ${g}$ and $\\operatorname{lcm}(${a}, ${b}) = ${g}\\cdot ${x}\\cdot ${y} = ${l}$.`,
    explain: ask === 'gcd' ? `Shared factor: gcd(${a}, ${b}) = ${g}.` : `ab / gcd = ${a}·${b} / ${g} = ${l}.`,
    mistakes: cleanMistakes([
      ask === 'gcd'
        ? { value: l, tag: 'gave the lcm', reason: `$${l}$ is the least common multiple, not the greatest common divisor.` }
        : { value: g, tag: 'gave the gcd', reason: `$${g}$ is the greatest common divisor; the lcm is $${l}$.` },
      { value: a * b, tag: 'used the product', reason: `For lcm, multiply and divide by the gcd: $\\frac{${a}\\cdot ${b}}{${g}} = ${l}$.` },
      { value: a + b, tag: 'added the numbers', reason: 'Neither gcd nor lcm is the sum — compare prime factors or use the Euclidean algorithm.' },
    ], answer),
    concept: { label: 'gcd · lcm', formula: 'gcd(a,b) · lcm(a,b) = ab' },
  });
}

function ntDivisors(rng, level) {
  const primePool = level >= 3 ? [2, 3, 5, 7, 11] : [2, 3, 5, 7];
  const count = level >= 3 && rng.chance(0.45) ? 3 : 2;
  const primes = rng.sample(primePool, count);
  const maxExp = count === 3 ? 2 : (level >= 3 ? 4 : 3);
  const factors = primes.map((p) => [p, rng.int(1, maxExp)]);
  const n = factors.reduce((acc, [p, e]) => acc * p ** e, 1);
  const tau = factors.reduce((acc, [, e]) => acc * (e + 1), 1);
  const sigma = factors.reduce((acc, [p, e]) => acc * ((p ** (e + 1) - 1) / (p - 1)), 1);
  const askSigma = level >= 2 && rng.chance(0.5);
  const answer = askSigma ? sigma : tau;
  const factorization = factors.map(([p, e]) => (e === 1 ? `${p}` : `${p}^{${e}}`)).join(' \\cdot ');
  const tauWrong = factors.reduce((acc, [, e]) => acc * e, 1);
  const sigmaTrunc = askSigma
    ? factors.reduce((acc, [p, e]) => acc * ((p ** e - 1) / (p - 1)), 1)
    : 0;
  return nq('numbertheory', {
    subtopic: askSigma ? 'nt-sigma' : 'nt-tau', title: askSigma ? 'Sum of divisors' : 'Counting divisors', difficulty: level,
    prompt: askSigma
      ? `What is the sum of all positive divisors of $${n}$?`
      : `How many positive divisors does $${n}$ have?`,
    answer, answerDisplay: String(answer),
    hints: [
      `Prime factorize first: $${n} = ${factorization}$.`,
      askSigma
        ? `If $n = \\prod p_i^{e_i}$, then $\\sigma(n) = \\prod \\frac{p_i^{e_i+1}-1}{p_i-1}$. Here: $${factors.map(([p, e]) => `\\frac{${p}^{${e + 1}}-1}{${p}-1}`).join(' \\cdot ')}$.`
        : `If $n = \\prod p_i^{e_i}$, each divisor picks an exponent from $0$ to $e_i$, giving $\\tau(n) = \\prod (e_i + 1)$. Here: $${factors.map(([, e]) => `(${e} + 1)`).join(' \\cdot ')}$.`,
    ],
    solution: `$${n} = ${factorization}$. ${askSigma
      ? `$$\\sigma(${n}) = ${factors.map(([p, e]) => `(1 + ${p} + \\cdots + ${p}^{${e}}) = \\frac{${p}^{${e + 1}}-1}{${p}-1}`).join('$ times $')}$, so $\\sigma(${n}) = ${sigma}$.`
      : `Each divisor uses exponent $0,1,\\ldots,e_i$ on each prime, so $\\tau(${n}) = ${factors.map(([, e]) => `(${e}+1)`).join(' \\cdot ')} = ${tau}$.`}`,
    explain: askSigma ? `Sum the geometric series for each prime power, then multiply: σ(${n}) = ${sigma}.` : `Multiply (exponent + 1) for every prime: τ(${n}) = ${tau}.`,
    mistakes: cleanMistakes([
      askSigma
        ? { value: n + 1, tag: 'added only 1 and n', reason: `$${n}+1$ counts only the trivial divisors; $${n}$ has more positive divisors whose sum is $${sigma}$.` }
        : { value: tauWrong, tag: 'forgot to add 1 to exponents', reason: `Each exponent $e_i$ allows $e_i+1$ choices (0 through $e_i$), so multiply the $(e_i+1)$ factors, giving $${tau}$.` },
      askSigma
        ? { value: sigmaTrunc, tag: 'dropped the highest power', reason: `The geometric sum for $p^e$ is $1+p+\\cdots+p^e$, not up to $p^{e-1}$. Including the top power gives $${sigma}$.` }
        : { value: 2 ** factors.length, tag: 'ignored the exponents', reason: `Each prime with exponent $e_i$ contributes $e_i+1$ choices, not just 2; the count is $${tau}$.` },
      { value: n, tag: 'gave the number itself', reason: askSigma ? 'The sum of all divisors includes 1 and n and other factors — it is larger than n.' : 'The number of divisors is not n itself; list the factor choices or use the formula.' },
    ], answer),
    concept: { label: 'Divisor functions', formula: 'τ(n)=∏(eᵢ+1), σ(n)=∏(pᵢ^(eᵢ+1)−1)/(pᵢ−1)' },
  });
}

function ntTotient(rng, level) {
  const pool = level >= 3 ? [2, 3, 5, 7, 11] : [2, 3, 5, 7];
  const [p, q] = rng.sample(pool, 2);
  const a = rng.int(1, level >= 3 ? 3 : 2), b = rng.int(1, level >= 3 ? 3 : 2);
  const n = p ** a * q ** b;
  const phi = (n * (p - 1) * (q - 1)) / (p * q);
  const missP = (n * (q - 1)) / q; // forgot p factor
  const missQ = (n * (p - 1)) / p; // forgot q factor
  const noExp = (p - 1) * (q - 1);
  const fact = `${p}^{${a}} \\cdot ${q}^{${b}}`;
  return nq('numbertheory', {
    subtopic: 'nt-totient', title: 'Euler totient', difficulty: level,
    prompt: `What is Euler's totient $\\varphi(${n})$ — the number of integers $1 \\le k \\le ${n}$ with $\\gcd(k, ${n}) = 1$?`,
    answer: phi, answerDisplay: String(phi),
    hints: [
      `Factor $${n} = ${fact}$. For a prime power, $\\varphi(p^e) = p^e - p^{e-1}$.`,
      `Since $\\varphi$ is multiplicative on coprime factors, $\\varphi(${n}) = (${p}^{${a}} - ${p}^{${a - 1}})(${q}^{${b}} - ${q}^{${b - 1}})$.`,
    ],
    solution: `$${n} = ${fact}$. Using $\\varphi(p^e) = p^e(1 - \\frac1p)$: $\\varphi(${n}) = ${n} \\cdot \\frac{${p - 1}}{${p}} \\cdot \\frac{${q - 1}}{${q}} = ${phi}$.`,
    explain: `Multiply n by (1−1/p)(1−1/q) for each distinct prime factor: φ(${n}) = ${phi}.`,
    mistakes: cleanMistakes([
      { value: n - 1, tag: 'used n − 1', reason: `Only primes have $\\varphi(p)=p-1$; $${n}$ is composite, so exclude multiples of both ${p} and ${q}.` },
      { value: missP, tag: 'forgot one prime factor', reason: `You applied the factor $(1-1/${p})$ but forgot $(1-1/${q})$ (or vice versa). Both distinct prime factors matter.` },
      { value: noExp, tag: 'forgot the exponents', reason: `$(${p}-1)(${q}-1)$ is $\\varphi(${p}\\cdot ${q})$, not $\\varphi(${n})$: the prime powers $${p}^{${a}}$ and $${q}^{${b}}$ contribute extra factors.` },
    ], phi),
    concept: { label: 'Euler totient', formula: 'φ(n) = n ∏(1 − 1/p) over distinct primes p | n' },
  });
}

function ntTrailingZeros(rng, level) {
  const n = rng.int(level >= 3 ? 40 : 25, level >= 3 ? 300 : 200);
  let t = 0;
  for (let p = 5; p <= n; p *= 5) t += Math.floor(n / p);
  const terms = [];
  for (let p = 5; p <= n; p *= 5) terms.push(`\\lfloor ${n}/${p} \\rfloor = ${Math.floor(n / p)}`);
  return nq('numbertheory', {
    subtopic: 'nt-trailing-zeros', title: 'Trailing zeros of a factorial', difficulty: level,
    prompt: `How many trailing zeros does $${n}!$ have?`,
    answer: t, answerDisplay: String(t),
    hints: ['Every trailing zero is a factor of 10 = 2·5. There are more factors of 2 than 5 in n!, so count the factors of 5.', `Use Legendre's formula: $\\lfloor ${n}/5\\rfloor + \\lfloor ${n}/25\\rfloor + \\lfloor ${n}/125\\rfloor + \\cdots$`],
    solution: `Count factors of 5 in $${n}!$: $${terms.join(' + ')} = ${t}$. Each 5 pairs with a factor of 2, so there are ${t} trailing zeros.`,
    explain: `Zeros = number of 5s in ${n}! = ${t}.`,
    mistakes: cleanMistakes([
      { value: Math.floor(n / 5), tag: 'stopped at 5', reason: `Multiples of 25, 125, … contribute extra factors of 5. Add $\\lfloor ${n}/25\\rfloor + \\cdots$ as well.` },
      { value: Math.floor(n / 10), tag: 'divided by 10', reason: 'Trailing zeros come from factors of 5 paired with 2s, not from dividing n by 10. Use Legendre\'s formula for 5s.' },
      { value: Math.floor(n / 5) + Math.floor(n / 25) + 1, tag: 'extra power of 5', reason: `Only include powers of 5 up to ${n}; count each $\\lfloor ${n}/5^k\\rfloor$ once.` },
    ], t),
    concept: { label: 'Legendre for 5s', formula: 'v₅(n!) = Σ ⌊n/5ᵏ⌋' },
  });
}

function ntCRT(rng, level) {
  const pairs = [[3, 4], [3, 5], [4, 5], [3, 7], [5, 7], [4, 9], [5, 8], [7, 9]];
  const [m, n] = rng.pick(pairs);
  const a = rng.int(0, m - 1), b = rng.int(0, n - 1);
  const mn = m * n;
  let x = 0;
  for (; x < mn; x++) if (x % m === a && x % n === b) break;
  let t = 0;
  for (; t < n; t++) if ((a + m * t) % n === b) break;
  const naive = (a * n + b * m) % mn;
  return nq('numbertheory', {
    subtopic: 'nt-crt', title: 'Chinese Remainder Theorem', difficulty: level,
    prompt: `Find the smallest nonnegative integer $x$ such that $x \\equiv ${a} \\pmod{${m}}$ and $x \\equiv ${b} \\pmod{${n}}$.`,
    answer: x, answerDisplay: String(x),
    hints: [
      `Write $x = ${a} + ${m}t$. Substitute into the second congruence: $${a} + ${m}t \\equiv ${b} \\pmod{${n}}$.`,
      `Solve for $t$ modulo $${n}$ — the moduli ${m} and ${n} are coprime, so there is a unique solution modulo $${mn}$.`,
    ],
    solution: `Write $x = ${a} + ${m}t$. Then $${a} + ${m}t \\equiv ${b} \\pmod{${n}}$, which gives $t \\equiv ${t} \\pmod{${n}}$. Hence $x = ${a} + ${m}\\cdot ${t} = ${x} \\pmod{${mn}}$, and the smallest nonnegative solution is $${x}$.`,
    explain: `Combine x ≡ ${a} (mod ${m}) and x ≡ ${b} (mod ${n}): x = ${x} (mod ${mn}).`,
    mistakes: cleanMistakes([
      { value: (a + b) % mn, tag: 'added the residues', reason: 'The CRT solution is not the sum of the residues; substitute $x = a + mt$ into the second congruence.' },
      { value: (b - a + mn) % mn, tag: 'used the residue difference', reason: `$b-a$ does not generally satisfy both congruences; solve $${m}t \\equiv ${b - a} \\pmod{${n}}$ first.` },
      { value: naive, tag: 'forgot the modular inverses', reason: 'Weights n and m must be multiplied by the inverses of n mod m and m mod n, not used directly.' },
    ], x),
    concept: { label: 'Chinese Remainder Theorem', formula: 'coprime moduli ⇒ unique solution mod mn' },
  });
}

function ntLinearCongruence(rng, level) {
  const modCandidates = [8, 9, 10, 12, 14, 15, 16, 18, 20, 21, 24];
  let m;
  do { m = rng.pick(modCandidates); } while (level >= 3 && m < 12);
  const divisors = [];
  for (let g = 2; g <= Math.sqrt(m); g++) if (m % g === 0) { divisors.push(g); if (m / g !== g) divisors.push(m / g); }
  const g = rng.pick(divisors);
  const reduced = m / g;
  const kCandidates = [];
  for (let k = 1; k < reduced; k++) if (gcd(k, reduced) === 1) kCandidates.push(k);
  const a = g * rng.pick(kCandidates);
  const solvable = rng.chance(0.55);
  let b;
  if (solvable) b = g * rng.int(0, reduced - 1);
  else {
    do { b = rng.int(0, m - 1); } while (b % g === 0);
  }
  const answer = solvable ? g : 0;
  return nq('numbertheory', {
    subtopic: 'nt-linear-congruence', title: 'Linear congruence count', difficulty: level,
    prompt: `How many solutions $x$ modulo $${m}$ satisfy $${a}x \\equiv ${b} \\pmod{${m}}$?`,
    answer, answerDisplay: String(answer),
    hints: [
      `Let $g = \\gcd(${a}, ${m})$. The congruence is solvable exactly when $g$ divides $${b}$.`,
      `Here $g = ${g}$. ${solvable ? `Since $${g} \\mid ${b}$, there are exactly $g$ solutions modulo $${m}$.` : `Since $${g} \\nmid ${b}$, there are no solutions.`}`,
    ],
    solution: `$\\gcd(${a}, ${m}) = ${g}$. ${solvable ? `Because $${g} \\mid ${b}$, divide through by ${g}: the resulting congruence modulo ${reduced} has a unique solution, which lifts to ${g} solutions modulo ${m}.` : `Because $${g} \\nmid ${b}$, the left side is always a multiple of ${g} modulo ${m}, so it can never equal ${b}. Hence 0 solutions.`}`,
    explain: solvable ? `g = gcd(a,m) divides b ⇒ exactly g = ${g} solutions mod ${m}.` : `g = gcd(a,m) does not divide b ⇒ no solutions.`,
    mistakes: cleanMistakes([
      { value: solvable ? 1 : g, tag: 'ignored the gcd condition', reason: `$\\gcd(${a}, ${m}) = ${g}$. ${solvable ? `Every residue modulo ${m} has g lifts, so there are ${g} solutions, not 1.` : `Because ${g} does not divide ${b}, there are 0 solutions.`}` },
      { value: solvable ? 0 : 1, tag: 'misjudged solvability', reason: `Check whether $\\gcd(${a}, ${m}) = ${g}$ divides ${b}: ${solvable ? 'it does, so solutions exist.' : 'it does not, so there are no solutions.'}` },
      { value: solvable ? reduced : m, tag: 'counted residues modulo m/g', reason: `The reduced modulus is ${reduced}; each solution there lifts to g = ${g} solutions modulo ${m}.` },
    ], answer),
    concept: { label: 'Linear congruence', formula: 'ax ≡ b (mod m) has gcd(a,m) solutions iff gcd(a,m) | b' },
  });
}

// ===========================================================================
// TRIGONOMETRY
// ===========================================================================
function trigExactRatio(rng, level) {
  const triples = [[3, 4, 5], [5, 12, 13], [8, 15, 17], [7, 24, 25], [9, 40, 41], [20, 21, 29]];
  const [u, v, h] = rng.pick(triples);
  const scale = rng.int(1, level >= 3 ? 3 : 2);
  const sinLeg = (rng.chance(0.5) ? u : v) * scale;
  const cosLeg = sinLeg === u * scale ? v * scale : u * scale;
  const hyp = h * scale;
  const quad = rng.pick([1, 2, 3, 4]);
  const sinSign = quad <= 2 ? 1 : -1;
  const cosSign = quad === 1 || quad === 4 ? 1 : -1;
  const known = rng.chance(0.5) ? 'sin' : 'cos';
  const knownLeg = known === 'sin' ? sinLeg : cosLeg;
  const otherLeg = known === 'sin' ? cosLeg : sinLeg;
  const knownSign = known === 'sin' ? sinSign : cosSign;
  const otherSign = known === 'sin' ? cosSign : sinSign;
  const answer = otherSign * otherLeg;
  const signedFrac = (num, den, sign) => `${sign < 0 ? '-' : ''}\\frac{${num}}{${den}}`;
  const knownName = known === 'sin' ? '\\sin' : '\\cos';
  const otherName = known === 'sin' ? '\\cos' : '\\sin';
  return nq('trig', {
    subtopic: 'trig-exact-ratio', title: 'Exact trig ratio in a quadrant', difficulty: level,
    prompt: `Suppose $${knownName}\\theta = ${signedFrac(knownLeg, hyp, knownSign)}$ and $\\theta$ lies in quadrant ${['I', 'II', 'III', 'IV'][quad - 1]}. What is $${hyp}${otherName}\\theta$?`,
    answer, answerDisplay: String(answer),
    hints: [
      `Use $\\sin^2\\theta + \\cos^2\\theta = 1$ with denominator $${hyp}$: the missing leg comes from a Pythagorean triple.`,
      `The missing leg is $${otherLeg}$. In quadrant ${['I', 'II', 'III', 'IV'][quad - 1]}, $${otherName}\\theta$ is ${otherSign > 0 ? 'positive' : 'negative'}.`,
    ],
    solution: `The reference triangle has legs $${sinLeg}, ${cosLeg}$ and hypotenuse $${hyp}$ (scaled from a Pythagorean triple). In quadrant ${['I', 'II', 'III', 'IV'][quad - 1]}, $${otherName}\\theta = ${signedFrac(otherLeg, hyp, otherSign)}$, so $${hyp}${otherName}\\theta = ${otherSign * otherLeg}$.`,
    explain: `Pythagoras gives leg ${otherLeg}; the quadrant fixes the sign ${otherSign > 0 ? '+' : '−'}.`,
    mistakes: cleanMistakes([
      { value: -answer, tag: 'wrong quadrant sign', reason: `In quadrant ${['I', 'II', 'III', 'IV'][quad - 1]}, $${otherName}\\theta$ is ${otherSign > 0 ? 'positive' : 'negative'}, not the opposite sign.` },
      { value: knownSign * knownLeg * (known === 'sin' ? 1 : 1), tag: 'used the given leg', reason: `$${signedFrac(knownLeg, hyp, knownSign)}$ is the ${known} ratio; you need the other leg $${otherLeg}$ from the Pythagorean triple.` },
      { value: sinLeg + cosLeg, tag: 'added the legs', reason: 'The legs of a right triangle add linearly only for the perimeter; the missing ratio uses the other leg, not a sum.' },
    ], answer),
    concept: { label: 'Reference triangle + ASTC', formula: 'sin²θ + cos²θ = 1; quadrant determines sign' },
  });
}

function trigWaveFeatures(rng, level) {
  const A0 = rng.int(2, level >= 3 ? 8 : 6) * (rng.chance(0.5) ? 1 : -1);
  const A = Math.abs(A0);
  const B = rng.pick([2, 3, 4, 5, 6, 8, 9, 10, 12]);
  const D = rng.int(-4, 6);
  const modes = ['amplitude', 'period', 'max'];
  if (level >= 2) modes.push('min');
  const mode = rng.pick(modes);
  const answer = mode === 'amplitude' ? A : mode === 'period' ? 360 / B : mode === 'max' ? D + A : D - A;
  const prompt = `For $y = ${D}${A0 < 0 ? ' - ' : ' + '}${A}\\sin(${B}x)$ (with $x$ in degrees), ${mode === 'amplitude' ? 'what is the amplitude?' : mode === 'period' ? 'what is the period in degrees?' : mode === 'max' ? 'what is the maximum value?' : 'what is the minimum value?'}`;
  const mistakes = mode === 'amplitude'
    ? [
        { value: A0, tag: 'forgot absolute value', reason: `Amplitude is $|A| = ${A}$, always positive — the sign only reflects the wave.` },
        { value: 360 / B, tag: 'gave the period', reason: `The coefficient $B=${B}$ sets the period $360/${B}=${360 / B}°$; the amplitude is $|${A0}| = ${A}$.` },
        { value: A * 2, tag: 'doubled the amplitude', reason: 'Amplitude is half the wave height (the peak from the centre line), which is |A|.' },
      ]
    : mode === 'period'
      ? [
          { value: 180 / B, tag: 'used 180° instead of 360°', reason: `A full sine cycle is $360°$, so the period is $360°/${B} = ${360 / B}°$.` },
          { value: 360 * B, tag: 'multiplied by B', reason: `Higher frequency $B$ shortens the period: period = $360°/B$, not $360°\\cdot B$.` },
          { value: 360 / A, tag: 'used A instead of B', reason: `The amplitude is $A=${A}$; the period uses the frequency coefficient $B=${B}$.` },
        ]
      : mode === 'max'
        ? [
            { value: D - A, tag: 'gave the minimum', reason: `Since sine ranges from −1 to 1, $y$ ranges from $${D}-${A}=${D - A}$ to $${D}+${A}=${D + A}$. The maximum is ${answer}.` },
            { value: A, tag: 'forgot the vertical shift', reason: `The wave is centred at $y=${D}$; add the amplitude to get the maximum $${D}+${A}=${answer}$.` },
            { value: D + 2 * A, tag: 'doubled the amplitude', reason: 'The maximum is centre + amplitude, not centre + 2·amplitude.' },
          ]
        : [
            { value: D + A, tag: 'gave the maximum', reason: `The minimum is centre − amplitude: $${D}-${A}=${answer}$.` },
            { value: -A, tag: 'forgot the vertical shift', reason: `The wave is centred at $y=${D}$; subtract the amplitude to get $${D}-${A}=${answer}$.` },
            { value: D - 2 * A, tag: 'doubled the amplitude', reason: 'The minimum is centre − amplitude, not centre − 2·amplitude.' },
          ];
  return nq('trig', {
    subtopic: 'trig-wave-features', title: 'Wave amplitude, period & range', difficulty: level,
    prompt, answer, answerDisplay: String(answer),
    hints: [
      `Write the wave as $y = D + A\\sin(Bx)$. The amplitude is $|A|=${A}$ and the period is $360°/${B}=${360 / B}°$.`,
      `Sine oscillates between $-1$ and $1$, so $y$ ranges from $${D}-${A}=${D - A}$ to $${D}+${A}=${D + A}$.`,
    ],
    solution: `Here amplitude $= |A| = ${A}$, frequency coefficient $B=${B}$ gives period $360°/${B}=${360 / B}°$, and the vertical shift $D=${D}$ makes the range $[${D - A}, ${D + A}]$. Therefore the ${mode === 'amplitude' ? 'amplitude' : mode === 'period' ? 'period' : mode === 'max' ? 'maximum' : 'minimum'} is $${answer}$.`,
    explain: `y = ${D} + (${A0}) sin(${B}x): amplitude ${A}, period ${360 / B}°, max ${D + A}, min ${D - A}.`,
    mistakes: cleanMistakes(mistakes, answer),
    concept: { label: 'Sinusoid features', formula: 'y = D + A sin(Bx): amp |A|, period 360°/B, range D ± |A|' },
  });
}

function trigEquationCount(rng, level) {
  const k = rng.int(1, level >= 3 ? 4 : 3);
  const forms = [
    { id: 'sin-zero', expr: `\\sin(${k === 1 ? '' : k}\\theta) = 0`, count: 2 * k,
      sol: `$\\sin u = 0$ at $u = 0°, 180°, 360°, \\ldots$. With $u = ${k === 1 ? '' : k}\\theta$ in $[0°, ${360 * k}°)$, there are ${2 * k} angles $\\theta$.`,
      reason: `u = ${k === 1 ? '' : k}θ runs over ${k} full turns, so sin u = 0 occurs ${2 * k} times.`,
      wrong: [{ value: k, reason: 'That is only one zero per full turn of u — sine hits zero twice per turn, so double it.' }, { value: 2 * k - 1, reason: 'Do not drop a zero at the boundary; count both u = 0° and u = 180° in each turn.' }] },
    { id: 'cos-zero', expr: `\\cos(${k === 1 ? '' : k}\\theta) = 0`, count: 2 * k,
      sol: `$\\cos u = 0$ at $u = 90°, 270°, 450°, \\ldots$. In $[0°, ${360 * k}°)$ there are ${2 * k} such $u$, hence ${2 * k} values of $\\theta$.`,
      reason: `Each full turn of ${k === 1 ? 'θ' : `${k}θ`} has two cosine zeros, giving ${2 * k}.`,
      wrong: [{ value: k, reason: 'Each full turn has two zeros of cosine (at 90° and 270°), not one.' }, { value: 2 * k + 1, reason: 'Do not add extra zeros outside the half-open interval [0°, 360°).' }] },
    { id: 'sin-half', expr: '\\sin\\theta = \\tfrac{1}{2}', count: 2,
      sol: 'The reference angle is 30°. Sine is positive in quadrants I and II, giving θ = 30° and 150°: 2 solutions.',
      reason: 'sin θ = 1/2 has reference angle 30°, with solutions 30° and 150° in [0°, 360°).',
      wrong: [{ value: 1, reason: 'Sine is positive in two quadrants (I and II), so 30° and 150° both solve sin θ = 1/2.' }, { value: 4, reason: 'Only two quadrants make sine positive; 210° and 330° make sine −1/2.' }] },
    { id: 'cos-neg-half', expr: '\\cos\\theta = -\\tfrac{1}{2}', count: 2,
      sol: 'The reference angle is 60°. Cosine is negative in quadrants II and III, giving θ = 120° and 240°: 2 solutions.',
      reason: 'cos θ = −1/2 has reference angle 60° in quadrants II and III (120°, 240°).',
      wrong: [{ value: 1, reason: 'Cosine is negative in two quadrants (II and III), so both 120° and 240° work.' }, { value: 4, reason: 'Only two quadrants make cosine negative; the other two give +1/2.' }] },
    { id: 'tan-one', expr: '\\tan\\theta = 1', count: 2,
      sol: 'tan θ = 1 at θ = 45° and, one period later, 225°: 2 solutions in [0°, 360°).',
      reason: 'tan θ = 1 has period 180°, so 45° and 225° both lie in [0°, 360°).',
      wrong: [{ value: 1, reason: 'Tangent has period 180°, not 360°; 45° and 225° are two solutions in [0°, 360°).' }, { value: 4, reason: 'tan θ = -1 would give the other two quadrants; tan θ = 1 has only 2 solutions per full turn.' }] },
    { id: 'sin-sq-quarter', expr: '\\sin^2\\theta = \\tfrac{1}{4}', count: 4,
      sol: 'Take both square roots: sin θ = ±1/2. Each sign gives two angles (30°, 150° and 210°, 330°): 4 solutions.',
      reason: 'sin²θ = 1/4 means sin θ = 1/2 or −1/2, giving four reference angles.',
      wrong: [{ value: 2, reason: 'You only solved sin θ = 1/2; sin θ = −1/2 adds two more solutions (210°, 330°).' }, { value: 3, reason: 'Both signs ±1/2 contribute two angles each, giving 4 total.' }] },
    { id: 'cos-double', expr: '2\\cos^2\\theta - 1 = 0', count: 4,
      sol: '2cos²θ − 1 = cos(2θ) = 0. Over [0°, 360°), 2θ runs over [0°, 720°), where cos(2θ) = 0 four times, giving 45°, 135°, 225°, 315°: 4 solutions.',
      reason: 'cos(2θ) = 0 doubles the number of zeros in a full turn: 4 solutions.',
      wrong: [{ value: 2, reason: 'cos(2θ) has twice the frequency of cos θ, so it completes two cycles in [0°, 360°) and hits zero 4 times.' }, { value: 8, reason: 'In one full turn of θ, 2θ makes only two full turns, so 2·2 = 4 zeros.' }] },
  ];
  const targetId = level >= 3 && rng.chance(0.5)
    ? rng.pick(['cos-double', 'sin-sq-quarter', 'sin-zero', 'cos-zero'])
    : rng.pick(['sin-half', 'cos-neg-half', 'tan-one', 'sin-zero', 'cos-zero', 'sin-sq-quarter']);
  const chosen = forms.find((f) => f.id === targetId);
  return nq('trig', {
    subtopic: 'trig-equation-count', title: 'Counting trig equation solutions', difficulty: level,
    prompt: `How many solutions does $${chosen.expr}$ have for $0° \\le \\theta < 360°$?`,
    answer: chosen.count, answerDisplay: String(chosen.count),
    hints: ['Solve the basic equation first, then account for the frequency / sign / interval.', chosen.sol],
    solution: `${chosen.sol} Therefore there are $${chosen.count}$ solutions.`,
    explain: chosen.reason,
    mistakes: cleanMistakes(chosen.wrong.map((w) => ({ value: w.value, tag: 'typical count slip', reason: w.reason })), chosen.count),
    concept: { label: 'Trig equations', formula: 'Check frequency and signs before counting in [0°, 360°)' },
  });
}

function trigIdentityChoice(rng, level) {
  const templates = [
    {
      prompt: 'Which expression is identically equal to $\\frac{1 - \\cos 2\\theta}{2}$?',
      correct: { text: '$\\sin^2\\theta$', reason: '$\\cos 2\\theta = 1 - 2\\sin^2\\theta$, so $\\frac{1-\\cos 2\\theta}{2} = \\sin^2\\theta$.' },
      wrong: [
        { text: '$\\cos^2\\theta$', reason: 'That equals $\\frac{1+\\cos 2\\theta}{2}$ — the sign of cos 2θ is wrong.' },
        { text: '$\\tan^2\\theta$', reason: 'Tangent is sine over cosine; this expression is a square of sine.' },
        { text: '$1$', reason: 'The expression varies with θ; sin²θ ranges from 0 to 1.' },
      ],
      solution: 'Use $\\cos 2\\theta = 1 - 2\\sin^2\\theta$; rearranging gives $\\sin^2\\theta = \\frac{1 - \\cos 2\\theta}{2}$.',
    },
    {
      prompt: 'Which expression is identically equal to $2\\sin\\theta\\cos\\theta$?',
      correct: { text: '$\\sin 2\\theta$', reason: 'The double-angle identity is $\\sin 2\\theta = 2\\sin\\theta\\cos\\theta$.' },
      wrong: [
        { text: '$\\sin^2\\theta$', reason: 'Squaring sine is not the double-angle identity; 2 sinθ cosθ is sin 2θ.' },
        { text: '$\\cos 2\\theta$', reason: '$\\cos 2\\theta = \\cos^2\\theta - \\sin^2\\theta$, not twice the product.' },
        { text: '$\\tan 2\\theta$', reason: 'tan 2θ is a quotient of sine and cosine, not 2 sinθ cosθ.' },
      ],
      solution: '$\\sin(2\\theta) = \\sin(\\theta + \\theta) = \\sin\\theta\\cos\\theta + \\cos\\theta\\sin\\theta = 2\\sin\\theta\\cos\\theta$.',
    },
    {
      prompt: 'Which expression is identically equal to $\\cos^2\\theta - \\sin^2\\theta$?',
      correct: { text: '$\\cos 2\\theta$', reason: '$\\cos 2\\theta = \\cos^2\\theta - \\sin^2\\theta$ — the cosine double-angle identity.' },
      wrong: [
        { text: '$\\sin 2\\theta$', reason: 'sin 2θ is 2 sinθ cosθ; the difference of squares is cos 2θ.' },
        { text: '$1$', reason: 'cos²θ − sin²θ varies with θ; it equals 1 only when θ is a multiple of 180°.' },
        { text: '$\\cos^2\\theta$', reason: 'You dropped the −sin²θ term; the full double-angle is cos²θ − sin²θ.' },
      ],
      solution: '$\\cos(2\\theta) = \\cos^2\\theta - \\sin^2\\theta$.',
    },
    {
      prompt: 'Which expression is identically equal to $1 + \\tan^2\\theta$ (where cos θ ≠ 0)?',
      correct: { text: '$\\sec^2\\theta$', reason: 'Divide $\\sin^2\\theta + \\cos^2\\theta = 1$ by $\\cos^2\\theta$: $\\tan^2\\theta + 1 = \\sec^2\\theta$.' },
      wrong: [
        { text: '$\\csc^2\\theta$', reason: 'csc²θ = 1 + cot²θ, not 1 + tan²θ.' },
        { text: '$\\cot^2\\theta$', reason: 'cot θ is 1/tan θ; adding 1 to tan²θ gives sec²θ.' },
        { text: '$0$', reason: '1 + tan²θ is at least 1, never 0.' },
      ],
      solution: 'Divide the Pythagorean identity by $\\cos^2\\theta$: $\\tan^2\\theta + 1 = \\sec^2\\theta$.',
    },
    {
      prompt: 'Which expression is identically equal to $\\sin\\left(\\frac{\\pi}{2} - \\theta\\right)$?',
      correct: { text: '$\\cos\\theta$', reason: 'Sine and cosine are cofunctions: $\\sin(\\frac{\\pi}{2}-\\theta)=\\cos\\theta$.' },
      wrong: [
        { text: '$-\\cos\\theta$', reason: 'The cofunction identity has a plus sign: sin(90° − θ) = cos θ.' },
        { text: '$\\sin\\theta$', reason: 'sin(90° − θ) is the cosine of θ, not sine; test θ = 0°: sin 90° = 1 = cos 0°.' },
        { text: '$-\\sin\\theta$', reason: 'Plugging θ = 0° gives sin 90° = 1, while −sin 0° = 0.' },
      ],
      solution: 'Use $\\sin(A-B)=\\sin A\\cos B-\\cos A\\sin B$ with $A=90°, B=\\theta$: $1\\cdot\\cos\\theta - 0 = \\cos\\theta$.',
    },
    {
      prompt: 'Which expression is identically equal to $\\sec^2\\theta - \\tan^2\\theta$?',
      correct: { text: '$1$', reason: 'Divide $\\sin^2\\theta+\\cos^2\\theta=1$ by $\\cos^2\\theta$: $\\tan^2\\theta+1=\\sec^2\\theta$, so the difference is 1.' },
      wrong: [
        { text: '$0$', reason: 'sec²θ − tan²θ is not zero; check θ = 0°: 1 − 0 = 1.' },
        { text: '$\\cos^2\\theta$', reason: 'That is the result of a different rearrangement; sec²θ − tan²θ is the constant 1.' },
        { text: '$\\sin^2\\theta$', reason: 'Test θ = 0°: sec²0 − tan²0 = 1, not sin²0 = 0.' },
      ],
      solution: '$\\sec^2\\theta - \\tan^2\\theta = \\frac{1}{\\cos^2\\theta} - \\frac{\\sin^2\\theta}{\\cos^2\\theta} = \\frac{1-\\sin^2\\theta}{\\cos^2\\theta} = 1$.',
    },
    {
      prompt: 'Which expression is identically equal to $\\cos 2\\theta + 2\\sin^2\\theta$?',
      correct: { text: '$1$', reason: '$\\cos 2\\theta = 1 - 2\\sin^2\\theta$, and adding $2\\sin^2\\theta$ leaves 1.' },
      wrong: [
        { text: '$\\cos^2\\theta$', reason: 'Use cos 2θ = 1 − 2sin²θ; the 2sin²θ terms cancel completely.' },
        { text: '$2\\cos^2\\theta$', reason: 'Check θ = 0°: cos 0° + 0 = 1, not 2.' },
        { text: '$\\sin 2\\theta$', reason: 'This expression is identically 1, while sin 2θ varies with θ.' },
      ],
      solution: '$\\cos 2\\theta + 2\\sin^2\\theta = (1-2\\sin^2\\theta)+2\\sin^2\\theta = 1$.',
    },
  ];
  const t = rng.pick(templates);
  const options = [
    { text: t.correct.text, correct: true, reason: t.correct.reason },
    ...rng.shuffle(t.wrong).map((w) => ({ text: w.text, reason: w.reason })),
  ];
  return cq('trig', {
    subtopic: 'trig-identity', title: 'Trig identity recognition', difficulty: level, rng,
    prompt: t.prompt, options,
    hints: ['Try a special angle such as θ = 0° or 30° to eliminate wrong options, then confirm with an identity.', 'Rewrite everything with sine and cosine if you are unsure.'],
    solution: t.solution, explain: t.correct.reason,
    concept: { label: 'Core trig identities', formula: 'double-angle, Pythagorean & cofunction identities' },
  });
}

function trigLawCosines(rng, level) {
  const angle = rng.pick(level >= 3 ? [60, 90, 120] : [60, 90, 120]);
  const a = rng.int(3, level >= 3 ? 12 : 9), b = rng.int(3, level >= 3 ? 12 : 9);
  const cosC = angle === 60 ? 0.5 : angle === 90 ? 0 : -0.5;
  const answer = a * a + b * b - 2 * a * b * cosC;
  const wrongSign = a * a + b * b + 2 * a * b * cosC;
  const noAngle = a * a + b * b;
  return nq('trig', {
    subtopic: 'trig-law-cosines', title: 'Law of cosines', difficulty: level,
    prompt: `In a triangle, sides $a = ${a}$ and $b = ${b}$ meet at angle $C = ${angle}°$. Find the square of the opposite side, $c^2$.`,
    answer, answerDisplay: String(answer),
    hints: ['Law of cosines: $c^2 = a^2 + b^2 - 2ab\\cos C$.', `Here $\\cos ${angle}° = ${angle === 60 ? '\\tfrac12' : angle === 90 ? '0' : '-\\tfrac12'}$, so substitute $a=${a}$, $b=${b}$.`],
    solution: `$c^2 = ${a}^2 + ${b}^2 - 2(${a})(${b})\\cos ${angle}° = ${a * a} + ${b * b} - ${2 * a * b}(${angle === 60 ? '\\frac12' : angle === 90 ? '0' : '-\\frac12'}) = ${answer}$.`,
    explain: `c² = a² + b² − 2ab cos C = ${answer}.`,
    mistakes: cleanMistakes([
      { value: wrongSign, tag: 'wrong sign on the cosine term', reason: `The law of cosines subtracts $2ab\\cos C$. With $\\cos ${angle}° = ${angle === 60 ? '0.5' : angle === 90 ? '0' : '−0.5'}$, the sign matters.` },
      { value: noAngle, tag: 'ignored the included angle', reason: `$a^2+b^2$ is only correct for a right angle (C = 90°); here C = ${angle}°.` },
      { value: (a + b) * (a + b), tag: 'treated the sides as collinear', reason: '$(a+b)^2$ would make C = 180°; the actual angle is ${angle}°.' },
    ], answer),
    concept: { label: 'Law of cosines', formula: 'c² = a² + b² − 2ab cos C' },
  });
}

function trigSpecialValue(rng, level) {
  const which = rng.chance(0.5) ? 'sin' : 'cos';
  let degrees, value;
  if (which === 'sin') {
    degrees = rng.pick([30, 90, 150, 210, 270, 330]);
    value = 2 * Math.sin((degrees * Math.PI) / 180); // ±1 or ±2
  } else {
    degrees = rng.pick([60, 120, 180, 240, 300, 360]);
    value = 2 * Math.cos((degrees * Math.PI) / 180);
  }
  const answer = Math.round(value);
  const other = which === 'sin' ? Math.round(2 * Math.cos((degrees * Math.PI) / 180)) : Math.round(2 * Math.sin((degrees * Math.PI) / 180));
  return nq('trig', {
    subtopic: 'trig-special-value', title: 'Unit-circle special values', difficulty: level,
    prompt: `Evaluate $2\\${which}(${degrees}°)$.`,
    answer, answerDisplay: String(answer),
    hints: ['Locate the angle on the unit circle and recall the exact value of sine (y-coordinate) or cosine (x-coordinate).', `At ${degrees}°, $\\${which}(${degrees}°)$ is one of $0, \\pm\\tfrac12, \\pm 1$.`],
    solution: `On the unit circle, the angle ${degrees}° has coordinates $(\\cos ${degrees}°, \\sin ${degrees}°)$. Thus $2\\${which}(${degrees}°) = ${answer}$.`,
    explain: `2 ${which}(${degrees}°) = ${answer}.`,
    mistakes: cleanMistakes([
      { value: -answer, tag: 'wrong quadrant sign', reason: `Check the quadrant of ${degrees}°: the ${which === 'sin' ? 'y' : 'x'}-coordinate has sign ${answer > 0 ? '+' : '−'}.` },
      { value: other, tag: `computed ${which === 'sin' ? 'cos' : 'sin'} instead`, reason: `You found $2\\${which === 'sin' ? 'cos' : 'sin'}(${degrees}°) = ${other}$; the question asks for $2\\${which}(${degrees}°)$.` },
      { value: 0, tag: 'used the wrong axis', reason: `The requested trig function is not zero at ${degrees}°.` },
    ], answer),
    concept: { label: 'Unit circle', formula: 'point = (cos θ, sin θ)' },
  });
}

// ===========================================================================
// COMPLEX NUMBERS
// ===========================================================================
const cxStr = (a, b) => {
  if (b === 0) return `${a}`;
  if (a === 0) return `${b === 1 ? '' : b === -1 ? '-' : b}i`;
  return `${a}${b < 0 ? ' - ' : ' + '}${Math.abs(b)}i`;
};

function cxProductComponent(rng, level) {
  const a = rng.nonzero(-5, 5), b = rng.nonzero(-5, 5);
  let c = rng.nonzero(-5, 5), d = rng.nonzero(-5, 5);
  let which = rng.chance(0.5) ? 'real' : 'imag';
  // Sometimes choose a conjugate/swapped pair so one component cancels to 0
  // while every given coefficient stays nonzero.
  if (rng.chance(0.24)) {
    if (rng.chance(0.5)) { c = a; d = -b; which = 'imag'; }
    else { c = b; d = a; which = 'real'; }
  }
  const real = a * c - b * d, imag = a * d + b * c;
  const answer = which === 'real' ? real : imag;
  const wrong1 = which === 'real' ? a * c + b * d : a * d - b * c;
  const wrong2 = which === 'real' ? imag : real;
  return nq('complex', {
    subtopic: 'cx-product', title: 'Complex multiplication', difficulty: level,
    prompt: `Let $z = ${cxStr(a, b)}$ and $w = ${cxStr(c, d)}$. What is the ${which === 'real' ? 'real' : 'imaginary'} part of $zw$?`,
    answer, answerDisplay: String(answer),
    hints: ['Expand using FOIL and replace $i^2$ by $-1$.', `$zw = (${a} + ${b}i)(${c} + ${d}i) = ${a * c} + ${a * d}i + ${b * c}i + ${b * d}i^2$.`],
    solution: `$zw = ${a * c} + ${a * d}i + ${b * c}i + ${b * d}(-1) = (${real}) + (${imag})i$. Hence the ${which === 'real' ? 'real' : 'imaginary'} part is $${answer}$.`,
    explain: `FOIL with i² = −1 gives zw = ${real} ${imag < 0 ? '-' : '+'} ${Math.abs(imag)}i.`,
    mistakes: cleanMistakes([
      { value: wrong1, tag: 'sign slip from i² = −1 or cross term', reason: `Remember $i^2=-1$ and both cross terms: $(a+bi)(c+di) = (ac-bd) + (ad+bc)i$.` },
      { value: wrong2, tag: `gave the ${which === 'real' ? 'imaginary' : 'real'} part`, reason: `The question asks for the ${which} part; be careful which component you report.` },
      { value: a * c, tag: 'only multiplied real parts', reason: 'You ignored the i-terms; expand all four products and use i² = −1.' },
    ], answer),
    concept: { label: 'Complex product', formula: '(a+bi)(c+di) = (ac−bd) + (ad+bc)i' },
  });
}

function cxQuotientComponent(rng, level) {
  let a, b, c, d;
  const which = rng.chance(0.5) ? 'real' : 'imag';
  let den = 0, realNum = 0, imagNum = 0;
  for (let attempt = 0; attempt < 80; attempt++) {
    a = rng.nonzero(-4, 4); b = rng.nonzero(-4, 4);
    c = rng.nonzero(-4, 4); d = rng.nonzero(-4, 4);
    if (c * c === d * d) continue;
    den = c * c + d * d;
    realNum = a * c + b * d;
    imagNum = b * c - a * d;
    // Prefer cases where the requested component divides cleanly to an integer.
    if (attempt < 60 && (which === 'real' ? realNum : imagNum) % den !== 0) continue;
    break;
  }
  if (!den || c * c === d * d) { a = 3; b = 1; c = 2; d = 1; den = 5; realNum = 7; imagNum = -1; }
  const f = frac(which === 'real' ? realNum : imagNum, den);
  const answer = fracNum(f);
  const wrongNum = which === 'real' ? a * c - b * d : a * d + b * c;
  const wrongDenF = which === 'real' ? frac(realNum, c * c - d * d) : frac(imagNum, c * c - d * d);
  return nq('complex', {
    subtopic: 'cx-quotient', title: 'Complex division', difficulty: level,
    prompt: `Let $z = ${cxStr(a, b)}$ and $w = ${cxStr(c, d)}$. What is the ${which === 'real' ? 'real' : 'imaginary'} part of $\\frac{z}{w}$?`,
    answer, answerDisplay: fracDisplay(f),
    hints: ['Multiply numerator and denominator by the conjugate $w^* = c - di$ to make the denominator real.', `The denominator becomes $|w|^2 = ${c}^2 + ${d}^2 = ${den}$; expand $(${a} + ${b}i)(${c} - ${d}i)$.`],
    solution: `$\\frac{z}{w} = \\frac{(${a} + ${b}i)(${c} - ${d}i)}{${c}^2 + ${d}^2} = \\frac{${realNum} + ${imagNum}i}{${den}} = ${fracTex(frac(realNum, den))} + ${fracTex(frac(imagNum, den))}i$. The ${which === 'real' ? 'real' : 'imaginary'} part is $${fracDisplay(f)}$.`,
    explain: `Multiply by the conjugate: z/w = (${realNum} + ${imagNum}i)/${den}.`,
    mistakes: cleanMistakes([
      { value: fracNum(frac(wrongNum, den)), tag: 'wrong sign in the conjugate product', reason: `Use $w^* = ${c} - ${d}i$ in the numerator: the ${which === 'real' ? 'real part is ac + bd' : 'imaginary part is bc − ad'}.` },
      { value: fracNum(wrongDenF), tag: 'used c² − d² as the denominator', reason: `$|w|^2 = c^2 + d^2 = ${den}$, not $c^2-d^2$.` },
      { value: fracNum(frac(which === 'real' ? imagNum : realNum, den)), tag: `gave the ${which === 'real' ? 'imaginary' : 'real'} part`, reason: `Check which component the question asks for: z/w = ${fracTex(frac(realNum, den))} ${imagNum < 0 ? '-' : '+'} ${Math.abs(imagNum)}/${den} i.` },
    ], answer),
    concept: { label: 'Complex quotient', formula: '(a+bi)/(c+di) = ((a+bi)(c−di))/(c²+d²)' },
  });
}

function cxModulus(rng, level) {
  if (rng.chance(0.5)) {
    const a = rng.nonzero(-9, 9), b = rng.nonzero(-9, 9);
    const answer = a * a + b * b;
    return nq('complex', {
      subtopic: 'cx-modulus-squared', title: 'Modulus squared', difficulty: level,
      prompt: `For $z = ${cxStr(a, b)}$, find $|z|^2$.`,
      answer, answerDisplay: String(answer),
      hints: ['For $z = a + bi$, $|z|^2 = a^2 + b^2$ — no square root needed.', `Substitute $a=${a}$ and $b=${b}$.`],
      solution: `$|z|^2 = ${a}^2 + ${b}^2 = ${a * a} + ${b * b} = ${answer}$.`,
      explain: `|z|² = a² + b² = ${answer}.`,
      mistakes: cleanMistakes([
        { value: a * a - b * b, tag: 'used a² − b²', reason: 'The modulus squared uses sum of squares, $a^2+b^2$; a minus sign would come from $i^2=-1$ in a product, not the modulus.' },
        { value: (Math.abs(a) + Math.abs(b)) ** 2, tag: 'squared the sum of legs', reason: `$(|a|+|b|)^2$ includes a cross term; $|z|^2 = a^2 + b^2 = ${answer}$.` },
        { value: a + b, tag: 'used a + b', reason: 'Square each component before adding: $a^2 + b^2$.' },
      ], answer),
      concept: { label: 'Modulus', formula: '|a+bi|² = a² + b²' },
    });
  }
  const triples = [[3, 4, 5], [5, 12, 13], [8, 15, 17], [7, 24, 25]];
  const [u, v, h] = rng.pick(triples);
  const k = rng.int(1, level >= 3 ? 3 : 2);
  const swap = rng.chance(0.5);
  const a = (swap ? v : u) * k * (rng.chance(0.5) ? 1 : -1);
  const b = (swap ? u : v) * k * (rng.chance(0.5) ? 1 : -1);
  const answer = h * k;
  return nq('complex', {
    subtopic: 'cx-modulus', title: 'Modulus from a Pythagorean triple', difficulty: level,
    prompt: `Find the modulus $|z|$ for $z = ${cxStr(a, b)}$.`,
    answer, answerDisplay: String(answer),
    hints: ['$|a+bi| = \\sqrt{a^2 + b^2}$.', `Here $a^2 + b^2 = ${a * a} + ${b * b} = ${answer * answer}$, a perfect square.`],
    solution: `$|z| = \\sqrt{${a}^2 + ${b}^2} = \\sqrt{${a * a + b * b}} = ${answer}$. (The legs are a scaled Pythagorean triple.)`,
    explain: `√(${a * a}+${b * b}) = ${answer}.`,
    mistakes: cleanMistakes([
      { value: Math.abs(a) + Math.abs(b), tag: 'added the legs', reason: 'The modulus is the hypotenuse, not the sum of legs: use $\\sqrt{a^2+b^2}$.' },
      { value: a * a + b * b, tag: 'forgot the square root', reason: `You found $|z|^2 = ${a * a + b * b}$; take the square root to get $|z| = ${answer}$.` },
      { value: Math.abs(a * a - b * b), tag: 'subtracted squares', reason: 'Use the sum of squares inside the root for a modulus.' },
    ], answer),
    concept: { label: 'Modulus', formula: '|a+bi| = √(a² + b²)' },
  });
}

function cxPolarPower(rng, level) {
  const a = rng.pick([1, -1]), b = rng.pick([1, -1]);
  const n = rng.int(level >= 3 ? 6 : 3, level >= 3 ? 12 : 8);
  let re = 1, im = 0;
  for (let i = 0; i < n; i++) { const nr = re * a - im * b; im = re * b + im * a; re = nr; }
  const which = rng.chance(0.5) ? 'real' : 'imag';
  const answer = which === 'real' ? re : im;
  // conjugate slip
  let cre = 1, cim = 0;
  for (let i = 0; i < n; i++) { const nr = cre * a - cim * (-b); cim = cre * (-b) + cim * a; cre = nr; }
  const conjVal = which === 'real' ? cre : cim;
  const nextVal = (() => {
    const nr = re * a - im * b; const nim = re * b + im * a;
    return which === 'real' ? nr : nim;
  })();
  return nq('complex', {
    subtopic: 'cx-polar-power', title: 'Power of a complex number', difficulty: level,
    prompt: `Find the ${which === 'real' ? 'real' : 'imaginary'} part of $(${cxStr(a, b)})^{${n}}$.`,
    answer, answerDisplay: String(answer),
    hints: ['Write $z = a + bi$ in polar form: $|z| = \\sqrt2$ and $\\arg z = ' + (a > 0 ? (b > 0 ? '45°' : '−45°') : (b > 0 ? '135°' : '−135°')) + '$.', 'Apply De Moivre: $(r e^{i\\theta})^n = r^n e^{in\\theta}$, then convert back to rectangular form — or multiply repeatedly and track exact integers.'],
    solution: `Here $z = ${cxStr(a, b)} = \\sqrt2\\,e^{i\\theta}$ with $\\arg z = ${a > 0 ? (b > 0 ? '45°' : '-45°') : (b > 0 ? '135°' : '-135°')}$. De Moivre gives $z^{${n}} = 2^{${n}/2} e^{i ${n}\\theta}$. Expanding exactly: $(${cxStr(a, b)})^{${n}} = ${cxStr(re, im)}$, so the ${which} part is $${answer}$.`,
    explain: `Multiply repeatedly (or use De Moivre): (${cxStr(a, b)})^${n} = ${cxStr(re, im)}.`,
    mistakes: cleanMistakes([
      { value: conjVal, tag: 'used the conjugate angle', reason: `Flipping the sign of the imaginary part conjugates the angle; here $(${cxStr(a, b)})^{${n}}$ has ${which} part $${answer}$.` },
      { value: nextVal, tag: 'one extra factor of z', reason: `You computed $z^{${n + 1}}$ instead of $z^{${n}}$; apply the power exactly ${n} times.` },
      { value: which === 'real' ? im : re, tag: `gave the ${which === 'real' ? 'imaginary' : 'real'} part`, reason: `The full power is $${cxStr(re, im)}$; report the ${which} component requested.` },
    ], answer),
    concept: { label: 'De Moivre', formula: '(cos θ + i sin θ)ⁿ = cos nθ + i sin nθ' },
  });
}

function cxRootsNonReal(rng, level) {
  const n = rng.int(level >= 3 ? 6 : 5, level >= 3 ? 14 : 10);
  const even = n % 2 === 0;
  const answer = even ? n - 2 : n - 1;
  return nq('complex', {
    subtopic: 'cx-roots-unity', title: 'Non-real roots of unity', difficulty: level,
    prompt: `How many solutions of $z^{${n}} = 1$ are non-real complex numbers?`,
    answer, answerDisplay: String(answer),
    hints: [
      'The $n$th roots of unity are $n$ equally spaced points on the unit circle — the vertices of a regular $n$-gon.',
      `One root is $z=1$. The root $z=-1$ also lies on the circle only when $n$ is even: $(-1)^{${n}} = ${even ? 1 : -1}$.`,
    ],
    solution: `The equation $z^{${n}}=1$ has the ${n} roots $e^{2\\pi i k/${n}}$ for $k=0,\\ldots,${n - 1}$ on the unit circle. The real ones are $z=1$ and, since $n=${n}$ is ${even ? 'even' : 'odd'}, ${even ? 'also z = −1' : 'no z = −1'}. Thus ${n} − ${even ? 2 : 1} = ${answer} roots are non-real.`,
    explain: `${n} roots total minus ${even ? 2 : 1} real root${even ? 's' : ''} (1${even ? ' and −1' : ''}) = ${answer}.`,
    mistakes: cleanMistakes([
      { value: n, tag: 'counted all roots', reason: `The roots of unity include real roots ($z=1$${even ? ' and $z=-1$' : ''}); subtract ${even ? 2 : 1}.` },
      { value: n - 1, tag: 'forgot z = −1 is real when n is even', reason: `Since ${n} is ${even ? 'even' : 'odd'}, $-1$ is ${even ? 'also a solution' : 'not a solution'}; count carefully.` },
      { value: Math.max(1, Math.floor(n / 2)), tag: 'counted only the upper half-plane', reason: 'Every non-real root on the upper half has a conjugate partner below the real axis — count the full circle.' },
    ], answer),
    concept: { label: 'Roots of unity', formula: 'zⁿ = 1 has n roots on the unit circle; real roots are ±1 when n is even, only 1 when odd' },
  });
}

function cxArgument(rng, level) {
  const angles = [45, 90, 135, 180, 225, 270, 315];
  const angle = rng.pick(angles);
  const unit = {
    45: [1, 1], 90: [0, 1], 135: [-1, 1], 180: [-1, 0],
    225: [-1, -1], 270: [0, -1], 315: [1, -1],
  }[angle];
  const k = rng.int(1, level >= 3 ? 5 : 4);
  const a = unit[0] * k, b = unit[1] * k;
  return nq('complex', {
    subtopic: 'cx-argument', title: 'Argument of a complex number', difficulty: level,
    prompt: `Find the argument of $z = ${cxStr(a, b)}$ in degrees, with $0° \\le \\arg z < 360°$.`,
    answer: angle, answerDisplay: `${angle}°`,
    hints: ['Plot the point $(a, b)$ in the complex plane and identify its quadrant.', `The reference angle is $45°$ (or the point lies on an axis); adjust for the quadrant using $0° \\le \\arg z < 360°$.`],
    solution: `The point $(${a}, ${b})$ lies at angle ${angle}° from the positive real axis, so $\\arg z = ${angle}°$.`,
    explain: `Plotting (${a}, ${b}) gives angle ${angle}°.`,
    mistakes: cleanMistakes([
      { value: (360 - angle) % 360, tag: 'reflected across the real axis', reason: `Reflecting the point changes the sign of the imaginary part; $(${a}, ${b})$ is at ${angle}°, not ${(360 - angle) % 360}°.` },
      { value: (angle + 180) % 360, tag: 'pointed the opposite direction', reason: 'Adding 180° rotates to the opposite ray; check the quadrant of the given point.' },
      { value: angle > 180 ? angle - 360 : angle, tag: 'used the principal negative angle', reason: 'The question asks for an angle in [0°, 360°), so add 360° to negative principal arguments.' },
    ], angle),
    concept: { label: 'Argument', formula: 'arg(a+bi) = atan2(b, a) in [0°, 360°)' },
  });
}

// ===========================================================================
// QUATERNIONS
// ===========================================================================
const BASIS = ['i', 'j', 'k'];
const BASIS_VEC = { i: [1, 0, 0], j: [0, 1, 0], k: [0, 0, 1] };
function signedBasisName(v) {
  const names = ['i', 'j', 'k'];
  for (let idx = 0; idx < 3; idx++) {
    if (v[idx] !== 0) return `${v[idx] < 0 ? '-' : ''}${names[idx]}`;
  }
  return '0';
}

function quatNorm(rng, level) {
  let a, b, c, d, sum;
  do {
    const lim = level >= 3 ? 6 : 4;
    a = rng.nonzero(-lim, lim); b = rng.nonzero(-lim, lim); c = rng.nonzero(-lim, lim); d = rng.nonzero(-lim, lim);
    sum = a * a + b * b + c * c + d * d;
  } while (sum === 0);
  const qStr = `${a} ${b < 0 ? '-' : '+'} ${Math.abs(b)}i ${c < 0 ? '-' : '+'} ${Math.abs(c)}j ${d < 0 ? '-' : '+'} ${Math.abs(d)}k`;
  return nq('quaternion', {
    subtopic: 'quat-norm', title: 'Quaternion norm', difficulty: level,
    prompt: `For $q = ${qStr}$, find the norm $N(q) = |q|^2 = a^2+b^2+c^2+d^2$.`,
    answer: sum, answerDisplay: String(sum),
    hints: ['A quaternion has four components: scalar $a$ and vector $(b, c, d)$.', `Square each component and add: $${a}^2 + ${b}^2 + ${c}^2 + ${d}^2$.`],
    solution: `$N(q) = ${a}^2 + ${b}^2 + ${c}^2 + ${d}^2 = ${a * a} + ${b * b} + ${c * c} + ${d * d} = ${sum}$.`,
    explain: `Norm = sum of the four squared components = ${sum}.`,
    mistakes: cleanMistakes([
      { value: sum - d * d, tag: 'forgot the last component', reason: `All four components contribute: a²+b²+c²+d² = ${sum}.` },
      { value: a * a + b * b + c * c - d * d, tag: 'subtracted a square', reason: 'The norm uses the sum of all four squares, with no minus signs.' },
      { value: (a + b + c + d) ** 2, tag: 'squared the component sum', reason: `Norm is not $(a+b+c+d)^2$; square each component before adding.` },
    ], sum),
    concept: { label: 'Quaternion norm', formula: 'N(a+bi+cj+dk) = a²+b²+c²+d²' },
  });
}

function quatProductComponent(rng, level) {
  const lim = level >= 3 ? 3 : 2;
  let a, b, c, d, e, f, g, h;
  do {
    a = rng.nonzero(-lim, lim); b = rng.nonzero(-lim, lim); c = rng.nonzero(-lim, lim); d = rng.nonzero(-lim, lim);
    e = rng.nonzero(-lim, lim); f = rng.nonzero(-lim, lim); g = rng.nonzero(-lim, lim); h = rng.nonzero(-lim, lim);
  } while ([a, b, c, d].every((x) => x === 0) || [e, f, g, h].every((x) => x === 0));
  const comp = rng.pick(['scalar', 'i', 'j', 'k']);
  const scalar = a * e - b * f - c * g - d * h;
  const iC = a * f + b * e + c * h - d * g;
  const jC = a * g + c * e + d * f - b * h;
  const kC = a * h + d * e + b * g - c * f;
  const answer = comp === 'scalar' ? scalar : comp === 'i' ? iC : comp === 'j' ? jC : kC;
  const wrongs = comp === 'scalar'
    ? [
        { value: a * e + b * f + c * g + d * h, tag: 'positive signs on all terms', reason: 'Every vector×vector product contributes with a minus sign to the scalar part: i²=j²=k²=−1.' },
        { value: a * e - b * f + c * g - d * h, tag: 'sign error in two products', reason: 'All three of bf, cg and dh are subtracted: ae − bf − cg − dh.' },
      ]
    : comp === 'i'
      ? [
          { value: a * f + b * e - c * h + d * g, tag: 'reversed cross-term signs', reason: 'Recall jk = i and kj = −i, so the i-component has +ch − dg, not −ch + dg.' },
          { value: a * f + b * e + c * h + d * g, tag: 'ignored non-commutativity', reason: 'j·k = i but k·j = −i; the cross terms have opposite signs.' },
        ]
      : comp === 'j'
        ? [
            { value: a * g + c * e - d * f + b * h, tag: 'reversed cross-term signs', reason: 'k·i = j while i·k = −j, so the j-component has +df − bh.' },
            { value: a * g + c * e + d * f + b * h, tag: 'ignored non-commutativity', reason: 'Order matters: ki = j and ik = −j, so the last two terms are +df − bh.' },
          ]
        : [
            { value: a * h + d * e - b * g + c * f, tag: 'reversed cross-term signs', reason: 'i·j = k while j·i = −k, so the k-component has +bg − cf.' },
            { value: a * h + d * e + b * g + c * f, tag: 'ignored non-commutativity', reason: 'The cross terms i·j and j·i cancel in opposite directions: +bg − cf.' },
          ];
  const pStr = `${a}${b < 0 ? ' - ' : ' + '}${Math.abs(b)}i${c < 0 ? ' - ' : ' + '}${Math.abs(c)}j${d < 0 ? ' - ' : ' + '}${Math.abs(d)}k`;
  const qStr = `${e}${f < 0 ? ' - ' : ' + '}${Math.abs(f)}i${g < 0 ? ' - ' : ' + '}${Math.abs(g)}j${h < 0 ? ' - ' : ' + '}${Math.abs(h)}k`;
  const label = comp === 'scalar' ? 'scalar part' : `${comp}-component`;
  return nq('quaternion', {
    subtopic: 'quat-product', title: 'Hamilton product', difficulty: level,
    prompt: `Let $p = ${pStr}$ and $q = ${qStr}$. What is the ${label} of $pq$?`,
    answer, answerDisplay: String(answer),
    hints: [
      'Multiply term by term using $i^2=j^2=k^2=-1$ and $ij=k,\\ ji=-k,\\ jk=i,\\ kj=-i,\\ ki=j,\\ ik=-j$.',
      `Collect the ${label}: $${comp === 'scalar'
        ? 'ae - bf - cg - dh'
        : comp === 'i'
          ? 'af + be + ch - dg'
          : comp === 'j'
            ? 'ag + ce + df - bh'
            : 'ah + de + bg - cf'}$.`,
    ],
    solution: `Multiplying $p = ${pStr}$ and $q = ${qStr}$ with Hamilton's rules gives $pq = ${scalar} ${iC < 0 ? '-' : '+'} ${Math.abs(iC)}i ${jC < 0 ? '-' : '+'} ${Math.abs(jC)}j ${kC < 0 ? '-' : '+'} ${Math.abs(kC)}k$. The ${label} is $${answer}$.`,
    explain: `pq = ${scalar}${iC < 0 ? ' - ' : ' + '}${Math.abs(iC)}i${jC < 0 ? ' - ' : ' + '}${Math.abs(jC)}j${kC < 0 ? ' - ' : ' + '}${Math.abs(kC)}k, so the ${label} is ${answer}.`,
    mistakes: cleanMistakes(wrongs, answer),
    concept: { label: 'Hamilton product', formula: 'p q with i²=j²=k²=ijk=−1' },
  });
}

function quatPureSquare(rng, level) {
  let b, c, d, s;
  do {
    const lim = level >= 3 ? 5 : 4;
    b = rng.nonzero(-lim, lim); c = rng.nonzero(-lim, lim); d = rng.nonzero(-lim, lim);
    s = b * b + c * c + d * d;
  } while (s === 0);
  const answer = -s;
  const vStr = `${b}i${c < 0 ? ' - ' : ' + '}${Math.abs(c)}j${d < 0 ? ' - ' : ' + '}${Math.abs(d)}k`;
  return nq('quaternion', {
    subtopic: 'quat-pure-square', title: 'Square of a pure quaternion', difficulty: level,
    prompt: `Let $v = ${vStr}$ be a pure quaternion. Compute $v^2$ (it is a real number).`,
    answer, answerDisplay: String(answer),
    hints: [
      'Square the vector part: the cross terms $ij+ji$, $ik+ki$, $jk+kj$ cancel by anti-commutativity.',
      'Only the squares $i^2=j^2=k^2=-1$ survive, so $v^2 = -(b^2+c^2+d^2)$ for $v=bi+cj+dk$.',
    ],
    solution: `$v^2 = (${b}i + ${c}j + ${d}k)^2$. All cross terms cancel because $ij=-ji$ etc.; using $i^2=j^2=k^2=-1$ leaves $v^2 = -(${b}^2 + ${c}^2 + ${d}^2) = -(${b * b} + ${c * c} + ${d * d}) = ${answer}$.`,
    explain: `For a pure quaternion v, v² = −|v|² = ${answer}.`,
    mistakes: cleanMistakes([
      { value: s, tag: 'forgot the minus sign', reason: 'Each basis quaternion squares to −1, so a pure quaternion squares to a negative real number.' },
      { value: 0, tag: 'assumed everything cancels', reason: 'The cross terms cancel, but the squares i², j², k² survive and are all −1.' },
      { value: -b * b + c * c + d * d, tag: 'wrong sign on a component', reason: 'All three terms contribute with the same minus sign: −(b²+c²+d²).' },
    ], answer),
    concept: { label: 'Pure quaternion square', formula: '(bi+cj+dk)² = −(b²+c²+d²)' },
  });
}

function quatAngleFromQ(rng, level) {
  const theta = rng.pick(level >= 3 ? [60, 90, 120, 180] : [60, 90, 120]);
  const axis = rng.pick(BASIS);
  const half = theta / 2;
  return nq('quaternion', {
    subtopic: 'quat-rotation-angle', title: 'Rotation angle from a quaternion', difficulty: level,
    prompt: `A unit quaternion is written $q = \\cos\\frac{\\theta}{2} + \\mathbf{${axis}}\\sin\\frac{\\theta}{2}$. If $q = \\cos ${half}° + \\mathbf{${axis}}\\sin ${half}°$, what rotation angle $\\theta$ (in degrees) does it represent?`,
    answer: theta, answerDisplay: `${theta}°`,
    hints: ['Compare the given quaternion with $\\cos(\\theta/2) + u\\sin(\\theta/2)$.', `The half-angle is ${half}°, so $\\theta/2 = ${half}°$ and $\\theta = ${theta}°$.`],
    solution: `Matching coefficients gives $\\theta/2 = ${half}°$, hence $\\theta = 2\\cdot ${half}° = ${theta}°$.`,
    explain: `The quaternion uses θ/2 = ${half}°, so the rotation angle is twice that: ${theta}°.`,
    mistakes: cleanMistakes([
      { value: half, tag: 'forgot the factor of 2', reason: `The quaternion stores the half-angle ${half}°; the actual rotation is θ = 2·${half}° = ${theta}°.` },
      { value: 360 - theta, tag: 'used the supplementary rotation', reason: 'The rotation angle is directly twice the half-angle; do not subtract from 360°.' },
      { value: 90, tag: 'assumed a quarter turn', reason: `Use the given half-angle ${half}°: θ = 2·${half}° = ${theta}°.` },
    ], theta),
    concept: { label: 'Quaternion rotation', formula: 'q = cos(θ/2) + u sin(θ/2) rotates by θ about u' },
  });
}

function rotateBasis(axis, deg, vec) {
  const rad = (deg * Math.PI) / 180;
  const c = Math.round(Math.cos(rad)), s = Math.round(Math.sin(rad));
  const [x, y, z] = vec;
  if (axis === 'i') return [x, c * y - s * z, s * y + c * z];
  if (axis === 'j') return [c * x + s * z, y, -s * x + c * z];
  return [c * x - s * y, s * x + c * y, z];
}

function quatRotationChoice(rng, level) {
  const axis = rng.pick(BASIS);
  const deg = rng.pick([90, 180, 270]);
  const vecName = rng.pick(BASIS);
  const expSuffix = deg === 90 ? '90' : deg === 180 ? '180' : '270';
  const result = rotateBasis(axis, deg, BASIS_VEC[vecName]);
  const correct = signedBasisName(result);
  const all = ['i', '-i', 'j', '-j', 'k', '-k'].filter((x) => x !== correct);
  const negCorrect = correct.startsWith('-') ? correct.slice(1) : `-${correct}`;
  const distractors = [];
  if (all.includes(negCorrect)) distractors.push(negCorrect);
  for (const candidate of rng.shuffle(all)) {
    if (distractors.length >= 3) break;
    if (!distractors.includes(candidate) && candidate !== correct) distractors.push(candidate);
  }
  const options = [
    { text: `$\\mathbf{${correct}}$`, correct: true, reason: `Rotating ${vecName} by ${deg}° about the ${axis}-axis (right-hand rule) sends it to ${correct}.` },
    ...distractors.map((d) => ({
      text: `$\\mathbf{${d}}$`,
      reason: d === vecName
        ? `That is the starting vector ${vecName}; a ${deg}° rotation about ${axis} does not leave it fixed unless ${vecName} is parallel to ${axis}.`
        : d === negCorrect
          ? 'That has the opposite sign — check the right-hand rule orientation.'
          : `That is a different axis vector; rotate ${vecName} by ${deg}° around ${axis}.`,
    })),
  ];
  return cq('quaternion', {
    subtopic: 'quat-rotation-action', title: 'Quaternion rotation action', difficulty: level, rng,
    prompt: `The quaternion $q = \\cos ${deg / 2}° + \\mathbf{${axis}}\\sin ${deg / 2}°$ rotates 3D vectors by ${deg}° about the $\\mathbf{${axis}}$-axis (right-hand rule). Where does the basis vector $\\mathbf{${vecName}}$ go?`,
    options,
    hints: ['A rotation about an axis leaves that axis fixed and rotates the plane perpendicular to it by the right-hand rule.', `For ${deg}° about ${axis}: use the coordinate rotation matrix or curl the fingers of your right hand around ${axis}.`],
    solution: `Using the right-hand rotation matrix for ${deg}° about the ${axis}-axis, $\\mathbf{${vecName}} \\to \\mathbf{${correct}}$.`,
    explain: `${deg}° about ${axis} sends ${vecName} to ${correct}.`,
    concept: { label: 'Quaternion rotation', formula: 'q v q* rotates v by θ about axis u' },
  });
}

function quatBasisProduct(rng, level) {
  const left = rng.pick(BASIS);
  const right = rng.pick(BASIS.filter((x) => x !== left));
  // cyclic positive products: ij=k, jk=i, ki=j
  const positiveOrder = { ij: 'k', jk: 'i', ki: 'j' };
  const positive = positiveOrder[left + right] != null;
  const resultAxis = positive ? positiveOrder[left + right] : positiveOrder[right + left];
  const correct = `${positive ? '' : '-'}${resultAxis}`;
  const optionsPool = ['i', '-i', 'j', '-j', 'k', '-k'];
  const neg = positive ? `-${resultAxis}` : resultAxis;
  const others = optionsPool.filter((x) => x !== correct && x !== neg);
  const options = [
    { text: `$\\mathbf{${correct}}$`, correct: true, reason: `Hamilton's rule: ${positive ? `${left}${right} = ${resultAxis}` : `${right}${left} = ${resultAxis}, so ${left}${right} = -${resultAxis} by anti-commutativity`}.` },
    { text: `$\\mathbf{${neg}}$`, reason: 'That has the opposite sign — order matters: ji = −ij, kj = −jk, ik = −ki.' },
    ...rng.sample(others, 2).map((x) => ({
      text: `$\\mathbf{${x}}$`,
      reason: `Check the cyclic order i → j → k → i; ${left}${right} gives the third basis unit, not ${x}.`,
    })),
  ];
  return cq('quaternion', {
    subtopic: 'quat-basis-product', title: 'Basis quaternion multiplication', difficulty: level, rng,
    prompt: `Compute the quaternion product $\\mathbf{${left}}\\cdot\\mathbf{${right}}$.`,
    options,
    hints: ['Use i² = j² = k² = ijk = −1 and the cyclic rules ij = k, jk = i, ki = j.', 'Reversing the order flips the sign: ji = −k, kj = −i, ik = −j.'],
    solution: `The cyclic rule gives ${left}${right} = ${correct === resultAxis ? resultAxis : `-${resultAxis}`}; equivalently ${right}${left} = ${resultAxis}${positive ? '' : ' with the sign flipped'}.`,
    explain: `${left}${right} = ${correct} from the cyclic multiplication table.`,
    concept: { label: 'Quaternion basis', formula: 'ij=k, jk=i, ki=j; reverse order changes sign' },
  });
}

// ===========================================================================
// GEOMETRY
// ===========================================================================
function geoDistance(rng, level) {
  const triples = [[3, 4, 5], [6, 8, 10], [5, 12, 13], [8, 15, 17], [7, 24, 25], [9, 12, 15], [12, 16, 20]];
  let [dx, dy, h] = rng.pick(triples);
  const k = rng.int(1, level >= 3 ? 3 : 2);
  dx *= k; dy *= k; h *= k;
  if (rng.chance(0.5)) [dx, dy] = [dy, dx];
  if (rng.chance(0.5)) dx = -dx;
  if (rng.chance(0.5)) dy = -dy;
  const ax = rng.nonzero(-9, 9), ay = rng.nonzero(-9, 9);
  const bx = ax + dx, by = ay + dy;
  return nq('geometry', {
    subtopic: 'geo-distance', title: 'Distance between points', difficulty: level,
    prompt: `Find the distance between $A(${ax}, ${ay})$ and $B(${bx}, ${by})$.`,
    answer: h, answerDisplay: String(h),
    hints: ['Use the distance formula $\\sqrt{(x_2-x_1)^2+(y_2-y_1)^2}$.', `The coordinate differences are $\\Delta x = ${dx}$ and $\\Delta y = ${dy}$; notice they form a Pythagorean triple.`],
    solution: `$\\Delta x = ${dx}$, $\\Delta y = ${dy}$, so $AB = \\sqrt{${dx}^2 + ${dy}^2} = \\sqrt{${dx * dx + dy * dy}} = ${h}$.`,
    explain: `Pythagoras with legs ${Math.abs(dx)} and ${Math.abs(dy)} gives ${h}.`,
    mistakes: cleanMistakes([
      { value: Math.abs(dx) + Math.abs(dy), tag: 'added the legs', reason: 'Distance is the hypotenuse, not the sum of horizontal and vertical changes.' },
      { value: dx * dx + dy * dy, tag: 'forgot the square root', reason: `You computed the squared distance ${dx * dx + dy * dy}; take the square root to get ${h}.` },
      { value: Math.abs(dx), tag: 'used only one coordinate difference', reason: 'Both Δx and Δy contribute: $\\sqrt{\\Delta x^2 + \\Delta y^2}$.' },
    ], h),
    concept: { label: 'Distance formula', formula: 'AB = √((x₂−x₁)² + (y₂−y₁)²)' },
  });
}

function geoSection(rng, level) {
  const ratios = [[1, 2], [2, 1], [1, 3], [3, 1], [2, 3], [3, 2], [3, 4], [4, 3]];
  const [m, n] = rng.pick(ratios);
  let ax, ay, bx, by;
  do {
    ax = rng.int(-6, 6); ay = rng.int(-6, 6); bx = rng.int(-6, 6); by = rng.int(-6, 6);
  } while (ax === bx && ay === by);
  // P divides AB with AP:PB = m:n  =>  P = (n A + m B)/(m+n)
  const px = frac(n * ax + m * bx, m + n);
  const py = frac(n * ay + m * by, m + n);
  const which = rng.chance(0.5) ? 'x' : 'y';
  const f = which === 'x' ? px : py;
  const answer = fracNum(f);
  const swapped = frac(which === 'x' ? m * ax + n * bx : m * ay + n * by, m + n);
  const mid = frac(which === 'x' ? ax + bx : ay + by, 2);
  return nq('geometry', {
    subtopic: 'geo-section', title: 'Section formula', difficulty: level,
    prompt: `Point $P$ lies on segment $AB$ with $A(${ax}, ${ay})$, $B(${bx}, ${by})$, and $AP:PB = ${m}:${n}$. Find the ${which}-coordinate of $P$.`,
    answer, answerDisplay: fracDisplay(f),
    hints: ['The internal section formula: $P = \\frac{n A + m B}{m+n}$ when $AP:PB = m:n$ (the ratio is “crossed”).', `Here $P_{${which}} = \\frac{${n}(${which === 'x' ? ax : ay}) + ${m}(${which === 'x' ? bx : by})}{${m}+${n}}$.`],
    solution: `$P_{${which}} = \\frac{n A_{${which}} + m B_{${which}}}{m+n} = \\frac{${n}(${which === 'x' ? ax : ay}) + ${m}(${which === 'x' ? bx : by})}{${m + n}} = ${fracTex(f)}$.`,
    explain: `P = (nA + mB)/(m+n); the ${which}-coordinate is ${fracTex(f)}.`,
    mistakes: cleanMistakes([
      { value: fracNum(swapped), tag: 'swapped the ratio weights', reason: `For $AP:PB=${m}:${n}$, $P$ is closer to ${m < n ? 'A' : 'B'}; weight $A$ by ${n} and $B$ by ${m}, giving $\\frac{${n}A+${m}B}{${m + n}}$.` },
      { value: fracNum(mid), tag: 'used the midpoint', reason: `The midpoint formula only applies when $AP:PB = 1:1$; here the ratio is ${m}:${n}.` },
      { value: (which === 'x' ? ax : ay) + (which === 'x' ? bx : by), tag: 'forgot to divide by m + n', reason: `Divide the weighted sum by $m+n=${m + n}$.` },
    ], answer),
    concept: { label: 'Section formula', formula: 'AP:PB = m:n ⇒ P = (nA + mB)/(m+n)' },
  });
}

function geoCentroid(rng, level) {
  let cx, cy, ax, ay, bx, by, acx, acy, bcx, bcy, ccx, ccy;
  do {
    cx = rng.int(-4, 4); cy = rng.int(-4, 4);
    ax = rng.int(-4, 4); ay = rng.int(-4, 4);
    bx = rng.int(-4, 4); by = rng.int(-4, 4);
    acx = cx + ax; acy = cy + ay;
    bcx = cx + bx; bcy = cy + by;
    ccx = cx - ax - bx; ccy = cy - ay - by;
  } while ((bcx - acx) * (ccy - acy) - (bcy - acy) * (ccx - acx) === 0);
  const which = rng.chance(0.5) ? 'x' : 'y';
  const answer = which === 'x' ? cx : cy;
  const coord = (p) => (which === 'x' ? p : p);
  return nq('geometry', {
    subtopic: 'geo-centroid', title: 'Centroid of a triangle', difficulty: level,
    prompt: `A triangle has vertices $A(${acx}, ${acy})$, $B(${bcx}, ${bcy})$ and $C(${ccx}, ${ccy})$. Find the ${which}-coordinate of its centroid.`,
    answer, answerDisplay: String(answer),
    hints: ['The centroid is the average of the three vertices: $G = \\frac{A+B+C}{3}$.', `Add the ${which}-coordinates and divide by 3.`],
    solution: `$G_{${which}} = \\frac{${which === 'x' ? `${acx} + (${bcx}) + (${ccx})` : `${acy} + (${bcy}) + (${ccy})`}}{3} = ${answer}$.`,
    explain: `The centroid averages the three coordinates, giving ${answer}.`,
    mistakes: cleanMistakes([
      { value: (which === 'x' ? acx : acy) + (which === 'x' ? bcx : bcy) + (which === 'x' ? ccx : ccy), tag: 'forgot to divide by 3', reason: 'The centroid is the average of all three vertices; divide the sum by 3.' },
      { value: ((which === 'x' ? acx : acy) + (which === 'x' ? bcx : bcy)) / 2, tag: 'averaged only two vertices', reason: 'The centroid averages all three vertices, not just A and B — that would be the midpoint of side AB.' },
      { value: -answer, tag: 'sign slip', reason: `Re-add the three ${which}-coordinates carefully and divide by 3.` },
    ], answer),
    concept: { label: 'Centroid', formula: 'G = (A + B + C)/3' },
  });
}

function geoArea(rng, level) {
  const b = rng.int(4, level >= 3 ? 16 : 12);
  const h = rng.int(2, level >= 3 ? 12 : 9);
  const ensureEven = rng.int(1, 2);
  const base = b * 2, height = h; // always even base → integer area
  const x0 = rng.int(-6, 4), y0 = rng.int(-5, 5);
  const shift = rng.int(0, 3);
  const A = [x0, y0], B = [x0 + base, y0], C = [x0 + shift, y0 + height];
  const answer = (base * height) / 2;
  void ensureEven;
  return nq('geometry', {
    subtopic: 'geo-area', title: 'Area of a triangle', difficulty: level,
    prompt: `Find the area of the triangle with vertices $A(${A[0]}, ${A[1]})$, $B(${B[0]}, ${B[1]})$ and $C(${C[0]}, ${C[1]})$.`,
    answer, answerDisplay: String(answer),
    hints: [`$AB$ is horizontal with length $${base}$; the perpendicular height from $C$ to line $AB$ is $${height}$.`, 'Area = $\\frac12\\cdot\\text{base}\\cdot\\text{height}$ (or use the shoelace formula).'],
    solution: `$AB$ is horizontal of length $${base}$; $C$ lies $${height}$ units above it. Area $= \\tfrac12 \\cdot ${base} \\cdot ${height} = ${answer}$.`,
    explain: `½ · base ${base} · height ${height} = ${answer}.`,
    mistakes: cleanMistakes([
      { value: base * height, tag: 'forgot the factor ½', reason: `The triangle area is half the rectangle: $\\tfrac12 \\cdot ${base} \\cdot ${height} = ${answer}$.` },
      { value: base + height, tag: 'added base and height', reason: 'Area multiplies base and height, then halves.' },
      { value: Math.abs(A[0] - B[0]) + Math.abs(A[1] - C[1]) + Math.abs(B[0] - C[0]) + Math.abs(B[1] - C[1]), tag: 'computed a perimeter-like sum', reason: 'Use the base-height formula or shoelace; adding coordinate differences is not area.' },
    ], answer),
    concept: { label: 'Triangle area', formula: 'Area = ½ · base · height' },
  });
}

function geoInradius(rng, level) {
  const triples = [[3, 4, 5, 1], [6, 8, 10, 2], [5, 12, 13, 2], [8, 15, 17, 3], [7, 24, 25, 3], [9, 40, 41, 4], [12, 16, 20, 4]];
  const [a0, b0, c0, r0] = rng.pick(triples);
  const k = rng.int(1, level >= 3 ? 2 : 1);
  const a = a0 * k, b = b0 * k, c = c0 * k, r = r0 * k;
  const scaleSwap = rng.chance(0.5);
  const leg1 = scaleSwap ? a : b, leg2 = scaleSwap ? b : a;
  return nq('geometry', {
    subtopic: 'geo-inradius', title: 'Inradius of a right triangle', difficulty: level,
    prompt: `A right triangle has legs $${leg1}$ and $${leg2}$. Find the radius of its inscribed circle.`,
    answer: r, answerDisplay: String(r),
    hints: ['For a right triangle, area = ½·legs = r·s, where s is the semiperimeter and r the inradius.', `The hypotenuse is $${c}$; use $r = \\frac{a+b-c}{2}$.`],
    solution: `The hypotenuse is $\\sqrt{${a}^2+${b}^2}=${c}$ (a Pythagorean triple). Semiperimeter $s = \\frac{${a}+${b}+${c}}{2} = ${(a + b + c) / 2}$ and area $= \\tfrac12(${a})(${b}) = ${(a * b) / 2}$. Since area $= rs$, $r = \\frac{${(a * b) / 2}}{${(a + b + c) / 2}} = ${r}$. Equivalently $r=\\frac{a+b-c}{2}=${r}$.`,
    explain: `r = (a + b − c)/2 = ${r}.`,
    mistakes: cleanMistakes([
      { value: c / 2, tag: 'gave the circumradius', reason: `$${c}/2 = ${c / 2}$ is the circumradius (half the hypotenuse); the inradius is $(a+b-c)/2 = ${r}$.` },
      { value: a + b - c, tag: 'forgot to divide by 2', reason: 'For a right triangle, r = (a + b − c)/2; divide by 2.' },
      { value: (a + b + c) / 2, tag: 'gave the semiperimeter', reason: `The semiperimeter is ${(a + b + c) / 2}; divide the area by it to get the inradius ${r}.` },
    ], r),
    concept: { label: 'Right-triangle inradius', formula: 'r = (a + b − c)/2' },
  });
}

function geoConic(rng, level) {
  const kind = rng.chance(0.5) ? 'ellipse' : 'hyperbola';
  let a, b;
  do {
    a = rng.int(2, level >= 3 ? 9 : 7); b = rng.int(1, level >= 3 ? 8 : 6);
  } while (kind === 'ellipse' ? a <= b : a === b);
  const answer = kind === 'ellipse' ? a * a - b * b : a * a + b * b;
  const wrong = kind === 'ellipse' ? a * a + b * b : a * a - b * b;
  return nq('geometry', {
    subtopic: 'geo-conic', title: 'Conic focal distance', difficulty: level,
    prompt: `For the ${kind} $\\frac{x^2}{${a * a}}${kind === 'ellipse' ? '+' : '-'}\\frac{y^2}{${b * b}} = 1$, find $c^2$, where $c$ is the distance from the centre to either focus.`,
    answer, answerDisplay: String(answer),
    hints: [kind === 'ellipse' ? 'For an ellipse, $a^2 = b^2 + c^2$, so $c^2 = a^2 - b^2$.' : 'For a hyperbola, $c^2 = a^2 + b^2$ (the foci lie outside the vertices).', `Here $a^2 = ${a * a}$ and $b^2 = ${b * b}$.`],
    solution: `Here $a^2 = ${a * a}$ and $b^2 = ${b * b}$. For a${kind === 'ellipse' ? 'n ellipse' : ' hyperbola'}, $c^2 = a^2 ${kind === 'ellipse' ? '-' : '+'} b^2 = ${answer}$.`,
    explain: `c² = a² ${kind === 'ellipse' ? '−' : '+'} b² = ${answer}.`,
    mistakes: cleanMistakes([
      { value: wrong, tag: 'used the wrong conic relation', reason: `For ${kind === 'ellipse' ? 'an ellipse c² = a² − b²' : 'a hyperbola c² = a² + b²'}; the opposite sign applies to the other conic.` },
      { value: a - b, tag: 'used a − b instead of squares', reason: `The relation involves squares: $a^2=${a * a}$ and $b^2=${b * b}$.` },
      { value: a * a, tag: 'forgot the b² term', reason: `Both $a^2$ and $b^2$ enter: $c^2=a^2${kind === 'ellipse' ? '−' : '+'}b^2$.` },
    ], answer),
    concept: { label: 'Conic focal relation', formula: kind === 'ellipse' ? 'ellipse: c² = a² − b²' : 'hyperbola: c² = a² + b²' },
  });
}

function geoCircle(rng, level) {
  const h = rng.nonzero(-5, 5), k = rng.nonzero(-5, 5), r = rng.int(2, level >= 3 ? 10 : 8);
  const D = -2 * h, E = -2 * k, F = h * h + k * k - r * r;
  const which = rng.pick(['radius', 'x', 'y']);
  const answer = which === 'radius' ? r : which === 'x' ? h : k;
  return nq('geometry', {
    subtopic: 'geo-circle', title: 'Circle from general form', difficulty: level,
    prompt: `The curve $x^2${texSigned(D)}x + y^2${texSigned(E)}y${texSigned(F)} = 0$ is a circle. Find its ${which === 'radius' ? 'radius' : `${which}-coordinate of its centre`}.`,
    answer, answerDisplay: String(answer),
    hints: ['Complete the square in $x$ and $y$. The centre is $(-D/2, -E/2)$ and $r^2 = (D/2)^2 + (E/2)^2 - F$.', `Here $D=${D}$, $E=${E}$, $F=${F}$, so the centre is $(${h}, ${k})$ and $r^2 = ${r * r}$.`],
    solution: `Completing squares: $(x${texSigned(-h)})^2 + (y${texSigned(-k)})^2 = ${r * r}$. The centre is $(${h}, ${k})$ and the radius is $${r}$.`,
    explain: `Centre (${h}, ${k}), radius ${r}.`,
    mistakes: cleanMistakes([
      { value: -answer, tag: 'sign error when completing the square', reason: `The centre coordinates are $(-D/2, -E/2)$ — opposite signs from the coefficients; here the centre is $(${h}, ${k})$.` },
      { value: r * r, tag: 'gave radius² instead of radius', reason: `$r^2=${r * r}$; take the square root to get the radius ${r}.` },
      { value: h === 0 ? k + r : h + r, tag: 'added radius to a centre coordinate', reason: 'Read the centre and radius from the completed-square form directly.' },
    ], answer),
    concept: { label: 'Circle equation', formula: 'x²+y²+Dx+Ey+F = 0 ⇒ centre (−D/2, −E/2), r² = (D/2)²+(E/2)²−F' },
  });
}

function geoLineDistance(rng, level) {
  const triples = [[3, 4, 5], [6, 8, 10], [5, 12, 13], [8, 15, 17], [7, 24, 25]];
  let [A, B, h] = rng.pick(triples);
  if (rng.chance(0.5)) [A, B] = [B, A];
  const x0 = rng.int(-5, 5), y0 = rng.int(-5, 5);
  const d = rng.int(1, level >= 3 ? 6 : 4) * (rng.chance(0.5) ? 1 : -1);
  const C = -A * x0 - B * y0 + d * h;
  const answer = Math.abs(d);
  const lineStr = `${A === 1 ? '' : A}x${B < 0 ? ' - ' : ' + '}${Math.abs(B) === 1 ? '' : Math.abs(B)}y${texSigned(C)} = 0`;
  return nq('geometry', {
    subtopic: 'geo-line-distance', title: 'Distance from a point to a line', difficulty: level,
    prompt: `Find the distance from $P(${x0}, ${y0})$ to the line $${lineStr}$.`,
    answer, answerDisplay: String(answer),
    hints: ['Distance from $(x_0,y_0)$ to $Ax+By+C=0$ is $\\frac{|Ax_0+By_0+C|}{\\sqrt{A^2+B^2}}$.', `Here $A=${A}$, $B=${B}$, $C=${C}$, and $\\sqrt{A^2+B^2}=${h}$.`],
    solution: `$|A x_0 + B y_0 + C| = |${A}(${x0}) + ${B}(${y0}) + (${C})| = ${Math.abs(A * x0 + B * y0 + C)}$, and $\\sqrt{${A}^2+${B}^2} = ${h}$. Distance $= \\frac{${Math.abs(A * x0 + B * y0 + C)}}{${h}} = ${answer}$.`,
    explain: `|Ax₀+By₀+C|/√(A²+B²) = ${answer}.`,
    mistakes: cleanMistakes([
      { value: Math.abs(A * x0 + B * y0 + C) / (A * A + B * B), tag: 'did not take the square root', reason: `The denominator is $\\sqrt{A^2+B^2} = ${h}$, not $A^2+B^2 = ${A * A + B * B}$.` },
      { value: Math.abs(A * x0 + B * y0 + C), tag: 'forgot to divide by √(A²+B²)', reason: `Divide the numerator by the norm of the normal vector, $${h}$.` },
      { value: Math.abs(A * x0 + B * y0), tag: 'dropped the constant C', reason: `Include $C=${C}$ in $Ax_0+By_0+C$ before taking absolute value.` },
    ], answer),
    concept: { label: 'Point–line distance', formula: 'd = |Ax₀ + By₀ + C| / √(A² + B²)' },
  });
}

function geoParallelogramArea(rng, level) {
  let a, b, c, d;
  do {
    const lim = level >= 3 ? 6 : 4;
    a = rng.nonzero(-lim, lim); b = rng.nonzero(-lim, lim);
    c = rng.nonzero(-lim, lim); d = rng.nonzero(-lim, lim);
  } while (a * d - b * c === 0);
  const det = a * d - b * c;
  const answer = Math.abs(det);
  const dot = a * c + b * d;
  return nq('geometry', {
    subtopic: 'geo-parallelogram', title: 'Area via determinant', difficulty: level,
    prompt: `Find the area of the parallelogram spanned by vectors $\\mathbf{u} = (${a}, ${b})$ and $\\mathbf{v} = (${c}, ${d})$.`,
    answer, answerDisplay: String(answer),
    hints: ['The area is the absolute value of the 2×2 determinant $\\det\\begin{pmatrix} a & c \\\\ b & d \\end{pmatrix} = ad - bc$.', `Compute $(${a})(${d}) - (${b})(${c})$.`],
    solution: `$\\text{Area} = |ad - bc| = |(${a})(${d}) - (${b})(${c})| = |${det}| = ${answer}$.`,
    explain: `|det(u,v)| = |${det}| = ${answer}.`,
    mistakes: cleanMistakes([
      { value: dot, tag: 'computed the dot product', reason: `The dot product $ac+bd=${dot}$ gives $|u||v|\\cos\\theta$; the area uses the cross determinant $ad-bc$.` },
      { value: det, tag: 'forgot the absolute value', reason: `Area is $|ad-bc|$; the determinant is ${det}, so the area is ${answer}.` },
      { value: Math.abs(a * c - b * d), tag: 'used the wrong diagonal', reason: 'The determinant is $ad - bc$, multiplying the diagonal entries of the matrix with columns u and v.' },
    ], answer),
    concept: { label: 'Parallelogram area', formula: 'Area = |ad − bc| for u=(a,b), v=(c,d)' },
  });
}

// ===========================================================================
// GRAPHS & EULER
// ===========================================================================
function graphEulerFaces(rng, level) {
  const V = rng.int(5, level >= 3 ? 14 : 10);
  const maxE = 3 * V - 6;
  const minE = V - 1;
  const E = rng.int(minE, Math.min(maxE, minE + 9));
  const F = E - V + 2;
  return nq('graphs', {
    subtopic: 'graph-euler-faces', title: 'Euler’s formula: count faces', difficulty: level,
    prompt: `A connected planar graph has $${V}$ vertices and $${E}$ edges. How many faces does a planar drawing of it have (including the outer face)?`,
    answer: F, answerDisplay: String(F),
    hints: ['Euler’s formula for a connected planar graph: $V - E + F = 2$.', `Rearrange: $F = 2 - V + E = 2 - ${V} + ${E}$.`],
    solution: `$V - E + F = 2 \\Rightarrow F = 2 - V + E = 2 - ${V} + ${E} = ${F}$.`,
    explain: `F = E − V + 2 = ${E} − ${V} + 2 = ${F}.`,
    mistakes: cleanMistakes([
      { value: E - V + 1, tag: 'forgot the outer face', reason: `The formula $E-V+2$ counts the outer face too. Without it you would have ${E - V + 1}; here F = ${F}.` },
      { value: V - E + 2, tag: 'swapped V and E', reason: 'Euler’s formula is $V - E + F = 2$, so $F = E - V + 2$.' },
      { value: E - V, tag: 'sign slip in Euler', reason: `$V - E + F = 2$ gives $F = E - V + 2$; you dropped the +2.` },
    ], F),
    concept: { label: 'Euler’s formula', formula: 'V − E + F = 2' },
  });
}

function graphTree(rng, level) {
  const askEdges = rng.chance(0.5);
  const n = rng.int(6, level >= 3 ? 30 : 18);
  const answer = askEdges ? n - 1 : n + 1;
  return nq('graphs', {
    subtopic: 'graph-tree', title: 'Trees: vertices and edges', difficulty: level,
    prompt: askEdges
      ? `A tree has $${n}$ vertices. How many edges does it have?`
      : `A tree has $${n}$ edges. How many vertices does it have?`,
    answer, answerDisplay: String(answer),
    hints: ['A tree is connected and acyclic. Starting from one vertex, each added edge introduces exactly one new vertex.', 'Therefore every tree satisfies $E = V - 1$ (with no cycles and one component).'],
    solution: askEdges
      ? `For a tree, $E = V - 1 = ${n} - 1 = ${answer}$.`
      : `For a tree, $V = E + 1 = ${n} + 1 = ${answer}$.`,
    explain: 'A tree has exactly one fewer edge than vertices: E = V − 1.',
    mistakes: cleanMistakes([
      { value: askEdges ? n : n, tag: 'used E = V', reason: 'A connected graph with E = V has exactly one cycle, so it is not a tree. A tree needs E = V − 1.' },
      { value: askEdges ? n - 2 : n - 1, tag: 'off by one', reason: `A tree on ${askEdges ? n : n + 1} vertices has ${answer} edges — one fewer than vertices.` },
      { value: askEdges ? 2 * n : 2 * n - 2, tag: 'counted a cycle-like edge set', reason: 'A tree has no cycles; its edge count is V − 1.' },
    ], answer),
    concept: { label: 'Tree edge count', formula: 'tree with V vertices has E = V − 1' },
  });
}

function graphHandshake(rng, level) {
  let V, d;
  do {
    V = rng.int(5, level >= 3 ? 14 : 10);
    d = rng.int(2, Math.min(4, V - 1));
  } while ((V * d) % 2 !== 0);
  const answer = (V * d) / 2;
  return nq('graphs', {
    subtopic: 'graph-handshake', title: 'Handshake lemma', difficulty: level,
    prompt: `A simple ${d}-regular graph has $${V}$ vertices. How many edges does it have?`,
    answer, answerDisplay: String(answer),
    hints: ['Each edge contributes 2 to the sum of all vertex degrees (one at each endpoint).', `Every vertex has degree ${d}, so the degree sum is $${V} \\cdot ${d} = ${V * d}$; divide by 2.`],
    solution: `Sum of degrees $= ${V}\\cdot ${d} = ${V * d}$. By the handshake lemma, $2E = ${V * d}$, so $E = ${answer}$.`,
    explain: `E = (V · d)/2 = (${V}·${d})/2 = ${answer}.`,
    mistakes: cleanMistakes([
      { value: V * d, tag: 'forgot to divide by 2', reason: 'The degree sum counts every edge twice, so $E = Vd/2$.' },
      { value: V * d - 1, tag: 'off-by-one degree sum', reason: `Each vertex contributes ${d}, giving degree sum ${V * d}; half is ${answer}.` },
      { value: V + d, tag: 'added vertices and degree', reason: 'Use the handshake lemma: $2E = \\sum\\deg(v) = Vd$.' },
    ], answer),
    concept: { label: 'Handshake lemma', formula: 'Σ deg(v) = 2E' },
  });
}

function graphPlanarBound(rng, level) {
  const V = rng.int(4, level >= 3 ? 16 : 11);
  const mode = rng.chance(0.5) ? 'edges' : 'faces';
  const answer = mode === 'edges' ? 3 * V - 6 : 2 * V - 4;
  return nq('graphs', {
    subtopic: 'graph-planar-bound', title: 'Planar graph edge bound', difficulty: level,
    prompt: mode === 'edges'
      ? `What is the maximum number of edges in a simple connected planar graph with $${V}$ vertices ($V \\ge 3$)?`
      : `What is the maximum number of faces (including the outer face) in a simple connected planar graph with $${V}$ vertices ($V \\ge 3$)?`,
    answer, answerDisplay: String(answer),
    hints: [
      'In a simple planar graph with $V \\ge 3$, every face has at least 3 boundary edges, so $3F \\le 2E$. Combine with Euler: $V - E + F = 2$.',
      mode === 'edges' ? 'This gives $E \\le 3V - 6$, achieved by a triangulation.' : 'The bound $E \\le 3V - 6$ together with $F = E - V + 2$ gives $F \\le 2V - 4$.',
    ],
    solution: `From $3F \\le 2E$ and $V-E+F=2$: $E \\le 3V-6 = ${3 * V - 6}$. Hence $F = E-V+2 \\le (3V-6)-V+2 = 2V-4 = ${2 * V - 4}$. The requested maximum is $${answer}$.`,
    explain: mode === 'edges' ? `E ≤ 3V − 6 = ${answer}.` : `F ≤ 2V − 4 = ${answer}.`,
    mistakes: cleanMistakes([
      { value: mode === 'edges' ? 3 * V : 2 * V, tag: 'forgot the −6 / −4 correction', reason: `Euler’s formula and face-triple counting subtract constants: E ≤ 3V−6 and F ≤ 2V−4.` },
      { value: mode === 'edges' ? 3 * V - 5 : 2 * V - 3, tag: 'off by one', reason: `Check the standard bounds: E ≤ 3V−6 and F ≤ 2V−4.` },
      { value: mode === 'edges' ? 2 * V - 4 : 3 * V - 6, tag: 'confused faces and edges bounds', reason: `The edge bound is 3V−6 and the face bound is 2V−4; you swapped them.` },
    ], answer),
    concept: { label: 'Planar bounds', formula: 'E ≤ 3V − 6, F ≤ 2V − 4 (simple planar, V ≥ 3)' },
  });
}

function graphPlatonic(rng, level) {
  const solids = [
    { name: 'tetrahedron', V: 4, E: 6, F: 4 },
    { name: 'cube', V: 8, E: 12, F: 6 },
    { name: 'octahedron', V: 6, E: 12, F: 8 },
    { name: 'dodecahedron', V: 20, E: 30, F: 12 },
    { name: 'icosahedron', V: 12, E: 30, F: 20 },
  ];
  const solid = rng.pick(level >= 3 ? solids : solids.slice(0, 4));
  const mode = rng.pick(['F', 'V', 'E']);
  const answer = solid[mode];
  const labels = { F: ['faces', solid.V, solid.E, 'vertices', 'edges'], V: ['vertices', solid.E, solid.F, 'edges', 'faces'], E: ['edges', solid.V, solid.F, 'vertices', 'faces'] };
  const [noun, n1, n2, noun1, noun2] = labels[mode];
  return nq('graphs', {
    subtopic: 'graph-platonic', title: 'Platonic solids & Euler', difficulty: level,
    prompt: `A regular ${solid.name} has ${n1} ${noun1} and ${n2} ${noun2}. How many ${noun} does it have?`,
    answer, answerDisplay: String(answer),
    hints: ['Every Platonic solid is a connected planar graph, so $V - E + F = 2$.', `Substitute the known values into $V - E + F = 2$ and solve for the missing quantity.`],
    solution: `For the ${solid.name}, Euler’s formula gives $V - E + F = ${solid.V} - ${solid.E} + ${solid.F} = 2$, so the number of ${noun} is $${answer}$.`,
    explain: `${solid.name}: V = ${solid.V}, E = ${solid.E}, F = ${solid.F}.`,
    mistakes: cleanMistakes([
      { value: Math.abs(solid.E - solid.V) + (mode === 'F' ? 2 : 0), tag: 'sign slip in Euler', reason: 'Use $F = 2 - V + E$, $V = 2 - F + E$, or $E = V + F - 2$ depending on the missing quantity.' },
      { value: mode === 'F' ? solid.F + 2 : solid[mode] + 2, tag: 'off by two', reason: 'Check the substitution into $V - E + F = 2$ carefully.' },
      { value: mode === 'V' ? solid.V * 2 : solid[mode] / 2, tag: 'guessed a multiple', reason: `Euler’s formula fixes the value directly: V − E + F = 2 for the ${solid.name}.` },
    ], answer),
    concept: { label: 'Platonic solids', formula: 'V − E + F = 2' },
  });
}

function graphDual(rng, level) {
  const V = rng.int(5, 11);
  const E = rng.int(V, Math.min(3 * V - 6, V + 7));
  const F = E - V + 2;
  const mode = rng.pick(['vertices', 'faces', 'edges']);
  const answer = mode === 'vertices' ? F : mode === 'faces' ? V : E;
  return nq('graphs', {
    subtopic: 'graph-dual', title: 'Planar dual graph', difficulty: level,
    prompt: `A connected planar graph has $${V}$ vertices, $${E}$ edges and $${F}$ faces. How many ${mode} does its planar dual graph have?`,
    answer, answerDisplay: String(answer),
    hints: ['The planar dual has one vertex per face of the original graph, one face per original vertex, and the same number of edges (each edge crosses its dual edge).', `So the dual has $V^* = F = ${F}$, $E^* = E = ${E}$, $F^* = V = ${V}$.`],
    solution: `For a connected planar graph, the dual swaps vertices and faces and keeps edges: $V^* = F = ${F}$, $E^* = E = ${E}$, $F^* = V = ${V}$. Therefore the dual has $${answer}$ ${mode}.`,
    explain: 'Dual: V* = F, E* = E, F* = V.',
    mistakes: cleanMistakes([
      { value: mode === 'vertices' ? V : mode === 'faces' ? F : E, tag: 'did not swap vertices and faces', reason: 'The dual has a vertex in each face of the original, and a face around each original vertex.' },
      { value: mode === 'vertices' ? E - V + 1 : V + 1, tag: 'forgot the outer face / Euler', reason: `Faces include the outer face: F = E − V + 2 = ${F}.` },
      { value: E + V, tag: 'added vertices and edges', reason: 'Dual edges equal original edges; dual vertices and faces swap with original faces and vertices.' },
    ], answer),
    concept: { label: 'Planar dual', formula: 'V* = F, E* = E, F* = V' },
  });
}

function graphBipartiteBound(rng, level) {
  const V = rng.int(4, level >= 3 ? 16 : 12);
  const answer = 2 * V - 4;
  return nq('graphs', {
    subtopic: 'graph-bipartite-bound', title: 'Bipartite planar bound', difficulty: level,
    prompt: `What is the maximum number of edges in a simple connected bipartite planar graph with $${V}$ vertices ($V \\ge 3$)?`,
    answer, answerDisplay: String(answer),
    hints: ['Bipartite graphs have no odd cycles, so every face has at least 4 boundary edges: $4F \\le 2E$.', 'Combine $4F \\le 2E$ with Euler $V-E+F=2$ to bound E.'],
    solution: `Every face has length at least 4, so $4F \\le 2E$. With $F = E - V + 2$: $4(E-V+2) \\le 2E \\Rightarrow 2E \\le 4V-8 \\Rightarrow E \\le 2V-4 = ${answer}$.`,
    explain: `Bipartite planar graphs satisfy E ≤ 2V − 4 = ${answer}.`,
    mistakes: cleanMistakes([
      { value: 3 * V - 6, tag: 'used the general planar bound', reason: 'Bipartite graphs have no triangles, so faces are at least 4-sided and the sharper bound is E ≤ 2V−4.' },
      { value: 2 * V, tag: 'forgot the −4 correction', reason: 'Euler’s formula contributes the constant −4 in the bipartite planar bound.' },
      { value: 2 * V - 2, tag: 'off by two', reason: 'Check the derivation: 4F ≤ 2E and F = E−V+2 gives E ≤ 2V−4.' },
    ], answer),
    concept: { label: 'Bipartite planar bound', formula: 'E ≤ 2V − 4' },
  });
}

function graphPlanarChoice(rng, level) {
  const planar = [
    { name: '$K_4$ (complete graph on 4 vertices)', reason: 'K₄ embeds in the plane: place 3 vertices in a triangle and the fourth inside, connected to all three.' },
    { name: 'a 5-cycle $C_5$', reason: 'Any cycle is planar — draw it as a pentagon.' },
    { name: 'the cube graph $Q_3$', reason: 'The cube graph is the skeleton of a 3D cube, which projects to the plane without crossings.' },
    { name: '$K_{2,3}$', reason: 'K₂,₃ is bipartite and small enough to draw without crossings; the forbidden bipartite graph is K₃,₃.' },
    { name: 'a tree with 9 vertices', reason: 'Every tree is planar — draw it without cycles and no edges need to cross.' },
    { name: 'the octahedron graph', reason: 'The octahedron is a Platonic solid; its skeleton embeds on the plane.' },
  ];
  const nonplanar = [
    { name: '$K_5$ (complete graph on 5 vertices)', reason: 'K₅ has V=5, E=10, but a simple planar graph with 5 vertices has at most 3(5)−6 = 9 edges — impossible.' },
    { name: '$K_{3,3}$', reason: 'K₃,₃ violates the bipartite planar bound: V=6, E=9, but 2V−4 = 8.' },
    { name: 'the Petersen graph', reason: 'The Petersen graph contains a minor of K₅ / K₃,₃ and cannot be drawn without crossings.' },
    { name: '$K_6$ (complete graph on 6 vertices)', reason: '$K_6$ contains $K_5$ and has E=15 > 3(6)−6=12, so it is nonplanar.' },
    { name: '$K_{3,4}$', reason: 'K₃,₄ contains K₃,₃ as a subgraph and exceeds the bipartite planar bound.' },
  ];
  const askNonPlanar = rng.chance(0.5);
  const pool = askNonPlanar ? nonplanar : planar;
  const otherPool = askNonPlanar ? planar : nonplanar;
  const correct = rng.pick(pool);
  const wrongs = rng.sample(otherPool, 3);
  const options = [
    { text: correct.name, correct: true, reason: correct.reason },
    ...wrongs.map((w) => ({ text: w.name, reason: w.reason })),
  ];
  return cq('graphs', {
    subtopic: 'graph-planarity-choice', title: 'Planar or nonplanar?', difficulty: level, rng,
    prompt: askNonPlanar ? 'Which of the following graphs is **non-planar**?' : 'Which of the following graphs is **planar**?',
    options,
    hints: ['Use $E \\le 3V - 6$ for simple planar graphs, and the sharper bound $E \\le 2V - 4$ for triangle-free graphs. Kuratowski’s theorem says a graph is nonplanar iff it contains a subdivision of $K_5$ or $K_{3,3}$.', askNonPlanar ? 'K₅ and K₃,₃ are the fundamental forbidden graphs.' : 'Small graphs, cycles, trees and cube skeletons embed without crossings.'],
    solution: `${correct.name} is ${askNonPlanar ? 'non-planar' : 'planar'}: ${correct.reason}`,
    explain: correct.reason,
    concept: { label: 'Planarity', formula: 'Kuratowski: nonplanar ⇔ contains K₅ or K₃,₃ minor' },
  });
}

// ===========================================================================
// PATTERNS & MENTAL GYMNASTICS (non-trivial structures only)
// ===========================================================================
function patDiffSquares(rng, level) {
  const d = rng.int(2, level >= 3 ? 12 : 8);
  const b = rng.int(level >= 3 ? 35 : 18, level >= 3 ? 120 : 85);
  const a = b + d;
  const answer = a * a - b * b;
  const naive = a * a + b * b;
  return nq('patterns', {
    subtopic: 'pat-diff-squares', title: 'Difference of squares', difficulty: level,
    prompt: `Compute $${a}^2 - ${b}^2$ without long multiplication.`,
    answer, answerDisplay: String(answer),
    hints: ['Use the difference-of-squares identity $a^2-b^2=(a-b)(a+b)$ (or $(a-b)(a+b)$ directly).', `Here $a-b=${d}$ and $a+b=${a + b}$, so multiply $${d}\\cdot ${a + b}$.`],
    solution: `$${a}^2 - ${b}^2 = (${a}-${b})(${a}+${b}) = ${d}\\cdot ${a + b} = ${answer}$.`,
    explain: `(a−b)(a+b) = ${d}·${a + b} = ${answer}.`,
    mistakes: cleanMistakes([
      { value: naive, tag: 'added the squares', reason: `a² − b² is a difference, not a sum; try the identity (a−b)(a+b).` },
      { value: d * d, tag: 'squared the difference', reason: '$(a-b)^2$ is not $a^2-b^2$; you need $(a-b)(a+b)$.' },
      { value: d * a, tag: 'multiplied by a instead of a + b', reason: `$a^2-b^2=(a-b)(a+b)=${d}\\cdot ${a + b}$.` },
    ], answer),
    concept: { label: 'Difference of squares', formula: 'a² − b² = (a − b)(a + b)' },
  });
}

function patSquareEnds5(rng, level) {
  const k = rng.int(2, level >= 3 ? 18 : 12);
  const n = 10 * k + 5;
  const answer = n * n;
  return nq('patterns', {
    subtopic: 'pat-square-ends-5', title: 'Squares ending in 5', difficulty: level,
    prompt: `Compute $${n}^2$.`,
    answer, answerDisplay: String(answer),
    hints: ['For a number ending in 5, write it as $10k+5$: $(10k+5)^2 = 100k(k+1) + 25$.', `Here $k=${k}$, so compute $${k}\\cdot ${k + 1} = ${k * (k + 1)}$ and append 25.`],
    solution: `$n=10\\cdot ${k}+5$. Then $n^2 = 100\\cdot ${k}\\cdot ${k + 1} + 25 = ${100 * k * (k + 1)} + 25 = ${answer}$.`,
    explain: `k(k+1) = ${k*(k+1)}; append 25 → ${answer}.`,
    mistakes: cleanMistakes([
      { value: 100 * k * k + 25, tag: 'used k² instead of k(k+1)', reason: `The shortcut is $100k(k+1)+25$; with $k=${k}$ that gives ${answer}, not ${100 * k * k + 25}.` },
      { value: 100 * k * (k + 1), tag: 'forgot the final 25', reason: 'A number ending in 5 always squares to a number ending in 25; add 25.' },
      { value: 10 * k * (10 * k + 5), tag: 'multiplied by 10k instead of 10k+5', reason: `Square $${n}$ itself, not just the tens part.` },
    ], answer),
    concept: { label: 'Square ending in 5', formula: '(10k+5)² = 100k(k+1) + 25' },
  });
}

function patNearBase100(rng, level) {
  const u = rng.int(1, 9), v = rng.int(1, 9);
  const a = 100 - u, b = 100 - v;
  const answer = a * b;
  const base = 100;
  return nq('patterns', {
    subtopic: 'pat-near-100', title: 'Multiply near 100', difficulty: level,
    prompt: `Compute $${a} \\times ${b}$ using a base-100 shortcut.`,
    answer, answerDisplay: String(answer),
    hints: ['Write $a=100-u$ and $b=100-v$: $(100-u)(100-v)=100(100-u-v)+uv$.', `Here $u=${u}$ and $v=${v}$, so the hundreds part is $100-${u}-${v}=${100 - u - v}$ and the units part is $${u}\\cdot ${v}=${u * v}$.`],
    solution: `$${a}\\times ${b} = (100-${u})(100-${v}) = 100(100-${u}-${v}) + ${u}\\cdot ${v} = 100\\cdot ${100 - u - v} + ${u * v} = ${answer}$.`,
    explain: `100(100−u−v)+uv = 100·${100 - u - v} + ${u * v} = ${answer}.`,
    mistakes: cleanMistakes([
      { value: 100 * (100 - u - v), tag: 'forgot the uv term', reason: `The product of the two deficits is $${u}\\cdot ${v}=${u * v}$; add it to the hundreds part.` },
      { value: 100 * (100 - u - v) - u * v, tag: 'subtracted uv instead of adding', reason: '$(-u)(-v)=+uv$, so the units term is added.' },
      { value: 10000 - u * v, tag: 'used (100−u)(100−v) = 10000 − uv', reason: 'The cross terms −100u − 100v also appear; the hundreds part is 100(100−u−v).' },
    ], answer),
    concept: { label: 'Base-100 multiplication', formula: '(100−u)(100−v) = 100(100−u−v) + uv' },
  });
}

function patFirstOdds(rng, level) {
  const n = rng.int(level >= 3 ? 15 : 8, level >= 3 ? 40 : 28);
  const answer = n * n;
  return nq('patterns', {
    subtopic: 'pat-first-odds', title: 'Sum of the first n odd numbers', difficulty: level,
    prompt: `Find the sum of the first $${n}$ positive odd numbers: $1 + 3 + 5 + \\cdots + ${2 * n - 1}$.`,
    answer, answerDisplay: String(answer),
    hints: ['Pair the first and last terms: each pair sums to $2n$, and there are $n/2$ pairs (or see the geometric square picture).', `The sum of the first $n$ odd numbers is the perfect square $n^2$.`],
    solution: `The arithmetic series has $${n}$ terms with average $\\frac{1+(2\\cdot ${n}-1)}{2} = ${n}$, so the sum is $${n}\\cdot ${n} = ${n * n}$.`,
    explain: `First n odd numbers sum to n² = ${n}² = ${answer}.`,
    mistakes: cleanMistakes([
      { value: n * (2 * n - 1), tag: 'multiplied n by the last term', reason: `The average term is ${n}, not the last term ${2 * n - 1}; the sum is n².` },
      { value: 2 * n * n, tag: 'doubled the square', reason: 'The first n odd numbers sum to n², not 2n².' },
      { value: (n * (n + 1)) / 2, tag: 'summed 1 through n', reason: 'That is the sum of the first n positive integers, not the first n odd numbers.' },
    ], answer),
    concept: { label: 'Odd-number sum', formula: '1 + 3 + ⋯ + (2n−1) = n²' },
  });
}

function patRangeSum(rng, level) {
  const a = rng.int(level >= 3 ? 15 : 5, level >= 3 ? 60 : 35);
  const len = rng.int(5, level >= 3 ? 25 : 15);
  const b = a + len - 1;
  const answer = ((a + b) * len) / 2;
  const full = (b * (b + 1)) / 2;
  return nq('patterns', {
    subtopic: 'pat-range-sum', title: 'Sum a consecutive range', difficulty: level,
    prompt: `Compute $${a} + ${a + 1} + \\cdots + ${b}$.`,
    answer, answerDisplay: String(answer),
    hints: ['Pair the first and last terms: every pair sums to $a+b$.', `There are $${len}$ terms, so the sum is $\\frac{(${a}+${b})\\cdot ${len}}{2}$.`],
    solution: `This arithmetic series has $${len}$ terms with first term $${a}$ and last term $${b}$. Sum $= \\frac{${a}+${b}}{2}\\cdot ${len} = ${answer}$.`,
    explain: `Average term ${(a + b) / 2} × ${len} terms = ${answer}.`,
    mistakes: cleanMistakes([
      { value: (a + b) * len, tag: 'forgot to divide by 2', reason: `$(${a}+${b})${len}$ counts each pair twice; divide by 2.` },
      { value: (len * (len + 1)) / 2, tag: 'summed 1 through the number of terms', reason: `The series starts at ${a}, not 1; use the average term $(${a}+${b})/2$.` },
      { value: full, tag: 'summed from 1 to b', reason: `That includes 1 through ${a - 1}; subtract $\\frac{${a - 1}\\cdot ${a}}{2}$ from it.` },
    ], answer),
    concept: { label: 'Consecutive sum', formula: 'a + (a+1) + ⋯ + b = (a+b)(b−a+1)/2' },
  });
}

// ===========================================================================
// Registry
// ===========================================================================
function registerTopic(topic, defs) {
  return defs.map((def) => ({
    id: def.id, topic, subtopic: def.subtopic || def.id, gen: def.gen,
  }));
}

const RAW_BANKS = {
  numbertheory: [
    { id: 'nt-mod-pow', gen: ntModPow },
    { id: 'nt-units-digit', gen: ntUnitsDigit },
    { id: 'nt-gcd-lcm', gen: ntGcdLcm },
    { id: 'nt-divisors', gen: ntDivisors },
    { id: 'nt-totient', gen: ntTotient },
    { id: 'nt-trailing-zeros', gen: ntTrailingZeros },
    { id: 'nt-crt', gen: ntCRT },
    { id: 'nt-linear-congruence', gen: ntLinearCongruence },
  ],
  trig: [
    { id: 'trig-exact-ratio', gen: trigExactRatio },
    { id: 'trig-wave-features', gen: trigWaveFeatures },
    { id: 'trig-equation-count', gen: trigEquationCount },
    { id: 'trig-identity-choice', gen: trigIdentityChoice },
    { id: 'trig-law-cosines', gen: trigLawCosines },
    { id: 'trig-special-value', gen: trigSpecialValue },
  ],
  complex: [
    { id: 'cx-product', gen: cxProductComponent },
    { id: 'cx-quotient', gen: cxQuotientComponent },
    { id: 'cx-modulus', gen: cxModulus },
    { id: 'cx-polar-power', gen: cxPolarPower },
    { id: 'cx-roots-unity', gen: cxRootsNonReal },
    { id: 'cx-argument', gen: cxArgument },
  ],
  quaternion: [
    { id: 'quat-norm', gen: quatNorm },
    { id: 'quat-product', gen: quatProductComponent },
    { id: 'quat-pure-square', gen: quatPureSquare },
    { id: 'quat-rotation-angle', gen: quatAngleFromQ },
    { id: 'quat-rotation-action', gen: quatRotationChoice },
    { id: 'quat-basis-product', gen: quatBasisProduct },
  ],
  geometry: [
    { id: 'geo-distance', gen: geoDistance },
    { id: 'geo-section', gen: geoSection },
    { id: 'geo-centroid', gen: geoCentroid },
    { id: 'geo-area', gen: geoArea },
    { id: 'geo-inradius', gen: geoInradius },
    { id: 'geo-conic', gen: geoConic },
    { id: 'geo-circle', gen: geoCircle },
    { id: 'geo-line-distance', gen: geoLineDistance },
    { id: 'geo-parallelogram', gen: geoParallelogramArea },
  ],
  graphs: [
    { id: 'graph-euler-faces', gen: graphEulerFaces },
    { id: 'graph-tree', gen: graphTree },
    { id: 'graph-handshake', gen: graphHandshake },
    { id: 'graph-planar-bound', gen: graphPlanarBound },
    { id: 'graph-platonic', gen: graphPlatonic },
    { id: 'graph-dual', gen: graphDual },
    { id: 'graph-bipartite-bound', gen: graphBipartiteBound },
    { id: 'graph-planarity-choice', gen: graphPlanarChoice },
  ],
  patterns: [
    { id: 'pat-diff-squares', gen: patDiffSquares },
    { id: 'pat-square-ends-5', gen: patSquareEnds5 },
    { id: 'pat-near-100', gen: patNearBase100 },
    { id: 'pat-first-odds', gen: patFirstOdds },
    { id: 'pat-range-sum', gen: patRangeSum },
  ],
};

const BANKS = {};
for (const [topic, defs] of Object.entries(RAW_BANKS)) BANKS[topic] = registerTopic(topic, defs);
// Calculus families come from the full course generator registry.
BANKS.calculus = [];
for (const unit of CALC_UNITS) {
  for (const { id, gen } of CALC_GENERATORS[unit.id]) {
    BANKS.calculus.push({
      id: `calc-${id}`, topic: 'calculus', unit: unit.id, subtopic: id,
      gen: (rng, level) => {
        const q = gen(rng, level);
        return { ...q, topic: 'calculus', topicLabel: unit.title, unit: unit.id, subtopic: id, generatorId: `calc-${id}` };
      },
    });
  }
}

// Curated “interesting problems” pack (aux/newversion): a fixed, hand-picked
// minority of tasks alongside the procedural majority. They are available in
// their subject pools (so Mixed Everything and subject quizzes can draw them),
// in the dedicated `curated` topic, and two are mixed into every Daily Mix.
const CURATED_GENERATORS = [...CURATED_BANK_DEFS, ...CURATED_GOLD_DEFS].map((def) => ({
  id: def.id,
  topic: def.topic,
  subtopic: def.subtopic || def.id.replace(/^curated-/, ''),
  curated: true,
  gen: (rng, level) => {
    const q = def.gen(rng, level);
    return {
      ...q,
      topic: def.topic,
      unit: q.unit || null,
      subtopic: q.subtopic || def.subtopic || def.id,
      generatorId: def.id,
      curated: true,
    };
  },
}));
for (const g of CURATED_GENERATORS) {
  if (!BANKS[g.topic]) BANKS[g.topic] = [];
  BANKS[g.topic].push(g);
}
BANKS.curated = CURATED_GENERATORS;

// 40 procedural generators adapted from aux/newversion (29 calculus + 11 mixed
// cross-topic families). They extend existing subject pools and create the new
// Linear Algebra topic.
for (const g of AUX_BANK_GENERATORS) {
  if (!BANKS[g.topic]) BANKS[g.topic] = [];
  BANKS[g.topic].push(g);
}
BANKS.linearalgebra = BANKS.linearalgebra || [];
for (const def of LINEAR_ALGEBRA_GENERATORS) {
  BANKS.linearalgebra.push({
    id: def.id,
    topic: 'linearalgebra',
    subtopic: def.id,
    gen: (rng, level) => {
      const q = def.gen(rng, level);
      return { ...q, topic: 'linearalgebra', subtopic: def.id, generatorId: def.id };
    },
  });
}
BANKS.probability = PROBABILITY_GENERATORS.map((def) => ({
  id: def.id,
  topic: 'probability',
  subtopic: def.id,
  gen: (rng, level) => {
    const q = def.gen(rng, level);
    return { ...q, topic: 'probability', subtopic: def.id, generatorId: def.id };
  },
}));

export const QUIZ_TOPICS = [
  { id: 'mixed', name: 'Mixed Everything', icon: 'spark', color: '#3B63F6', desc: 'Balanced interleaving across every topic — the best daily workout.' },
  { id: 'calculus', name: 'Calculus', icon: 'function', color: '#7A54E8', desc: 'Limits, derivatives, integrals, series, ODEs and applications — procedural + curated gems.' },
  { id: 'curated', name: 'Interesting Problems', icon: 'star', color: '#E44C8C', desc: '36 curated gems: surprising classics and calculus archetypes with staged hints, worked solutions and per-mistake feedback.' },
  { id: 'linearalgebra', name: 'Linear Algebra', icon: 'transform', color: '#FF6B4A', desc: 'Determinants, inverses, eigenvalues, matrix–vector products and linear systems.' },
  { id: 'probability', name: 'Probability & Counting', icon: 'shapes', color: '#C0266D', desc: 'Birthday matches, dice maxima, coupon collector, binomial counts, Catalan paths, derangements and inclusion–exclusion.' },
  { id: 'numbertheory', name: 'Number Theory', icon: 'shapes', color: '#10B981', desc: 'Power cycles, divisors, totients, CRT and linear congruences.' },
  { id: 'trig', name: 'Trigonometry', icon: 'orbit', color: '#3B63F6', desc: 'Identities, quadrant signs, waves, equations and triangles.' },
  { id: 'complex', name: 'Complex Numbers', icon: 'spark', color: '#855CF8', desc: 'Products, quotients, moduli, powers, roots of unity and arguments.' },
  { id: 'quaternion', name: 'Quaternions', icon: 'layers', color: '#D6820B', desc: 'Norms, Hamilton products, pure squares and 3D rotation actions.' },
  { id: 'geometry', name: 'Geometry', icon: 'shapes', color: '#0E9E7B', desc: 'Distances, section formula, centres, conics, circles and determinants.' },
  { id: 'graphs', name: 'Graphs & Euler', icon: 'transform', color: '#0D9FBD', desc: 'Euler faces, trees, handshake lemma, planar bounds, duals and planarity.' },
  { id: 'patterns', name: 'Patterns & Tricks', icon: 'calculator', color: '#E29212', desc: 'Difference of squares, near-100 products, squares ending in 5 and series tricks.' },
];

export const TOPIC_BY_ID = Object.fromEntries(QUIZ_TOPICS.map((t) => [t.id, t]));
export const CURATED_GEM_IDS = CURATED_GENERATORS.map((g) => g.id);
export function getCuratedProblem(id, seed = 'potd') {
  const g = CURATED_GENERATORS.find((x) => x.id === id || x.id === `curated-${id}`) || CURATED_GENERATORS[0];
  const qRng = createRng(`${String(seed)}:${g.id}`);
  const q = g.gen(qRng, 2);
  return {
    ...q,
    id: `${g.id}#${String(seed)}`,
    topic: g.topic,
    unit: q.unit || null,
    subtopic: q.subtopic || g.subtopic,
    generatorId: g.id,
    curated: true,
    difficulty: q.difficulty || 2,
    topicLabel: q.topicLabel || TOPIC_BY_ID[g.topic]?.name || g.topic,
  };
}
// Core subject topics used for interleaving. `curated` is a selectable
// problem-set topic, while its 36 gems also live in their subject pools.
export const TOPIC_IDS = QUIZ_TOPICS.filter((t) => t.id !== 'mixed' && t.id !== 'curated').map((t) => t.id);
export const CURATED_TOPIC_ID = 'curated';
export const CURATED_GENERATOR_COUNT = CURATED_GENERATORS.length;
export const PROCEDURAL_GENERATOR_COUNT = TOPIC_IDS.reduce(
  (n, id) => n + getTopicGenerators(id).filter((g) => !g.curated).length, 0,
);
export const CALCULUS_GENERATOR_COUNT = getTopicGenerators('calculus').filter((g) => !g.curated).length;

export function getTopicGenerators(topicId) {
  if (topicId === 'mixed') {
    const seen = new Set();
    const out = [];
    for (const id of TOPIC_IDS) {
      for (const g of BANKS[id] || []) {
        if (!seen.has(g.id)) { seen.add(g.id); out.push(g); }
      }
    }
    return out;
  }
  if (topicId === 'curated') return CURATED_GENERATORS;
  return BANKS[topicId] || [];
}

export function topicGeneratorCount(topicId) {
  return getTopicGenerators(topicId).length;
}

export function allGenerators() {
  const ids = new Set();
  const out = [];
  for (const id of TOPIC_IDS) {
    for (const g of BANKS[id] || []) {
      if (!ids.has(g.id)) { ids.add(g.id); out.push(g); }
    }
  }
  return out;
}

export function getGeneratorById(id) {
  for (const t of TOPIC_IDS) {
    const g = (BANKS[t] || []).find((x) => x.id === id);
    if (g) return g;
  }
  return null;
}

/** Generate one question from a specific generator family (used by inline lesson checks). */
export function generateQuestionById(id, seed = 'inline', level = 2) {
  const g = getGeneratorById(id);
  if (!g) return null;
  const qRng = createRng(`${String(seed)}:${g.id}`);
  const q = g.gen(qRng, level);
  return {
    ...q,
    id: `${g.id}#${String(seed)}`,
    topic: g.topic,
    unit: q.unit || g.unit || null,
    subtopic: q.subtopic || g.subtopic,
    generatorId: g.id,
    difficulty: level,
    topicLabel: q.topicLabel || TOPIC_BY_ID[g.topic]?.name || g.topic,
  };
}

function pickBalanced(topicIds, count, rng, unitFilter = null) {
  const pools = {};
  for (const t of topicIds) {
    const pool = getTopicGenerators(t).filter((g) => !unitFilter || unitFilter(g));
    pools[t] = rng.shuffle(pool);
  }
  const chosen = [];
  const used = new Set();
  let order = rng.shuffle(topicIds);
  let rounds = 0;
  while (chosen.length < count && rounds < count + 4) {
    let progressed = false;
    for (const t of order) {
      if (chosen.length >= count) break;
      const pool = pools[t] || [];
      let g = pool.find((x) => !used.has(x.id));
      if (!g) continue;
      used.add(g.id);
      chosen.push(g);
      progressed = true;
    }
    if (!progressed) {
      // recycle: allow repeat families when count exceeds the distinct pool
      let guard = 0;
      while (chosen.length < count && guard < count + 4) {
        let added = false;
        for (const t of order) {
          if (chosen.length >= count) break;
          const pool = getTopicGenerators(t).filter((g) => !unitFilter || unitFilter(g));
          if (!pool.length) continue;
          chosen.push(rng.pick(pool));
          added = true;
        }
        if (!added) break;
        guard++;
      }
      break;
    }
    rounds++;
  }
  return chosen;
}

/**
 * Generate a fresh procedural quiz.
 * @param {{topic?:string,count?:number,level?:number|number[],seed?:string|number,unit?:string|null}} opts
 */
export function generateQuestions({
  topic = 'mixed', count = 10, level = 2, seed = 'lattice',
  unit = null,
} = {}) {
  const rng = createRng(seed);
  const validTopic = topic === 'curated' || Boolean(BANKS[topic]);
  const topicIds = topic === 'mixed' ? TOPIC_IDS : (validTopic ? [topic] : TOPIC_IDS);
  const unitFilter = unit ? (g) => g.unit === unit : null;
  let chosen = pickBalanced(topicIds, Math.max(1, count), rng, unitFilter);
  // Most tasks stay procedural: cap curated gems at 25% of any non-curated quiz.
  if (topic !== 'curated') {
    const maxCurated = Math.max(1, Math.floor(chosen.length * 0.25));
    let curatedCount = chosen.filter((g) => g.curated).length;
    if (curatedCount > maxCurated) {
      const usedIds = new Set(chosen.map((g) => g.id));
      const alternatives = [];
      for (const t of topicIds) {
        for (const g of getTopicGenerators(t)) {
          if (g.curated || usedIds.has(g.id)) continue;
          if (unitFilter && !unitFilter(g)) continue;
          alternatives.push(g);
        }
      }
      const shuffledAlts = rng.shuffle(alternatives);
      let altIdx = 0;
      chosen = chosen.map((g) => {
        if (!g.curated || curatedCount <= maxCurated) return g;
        while (altIdx < shuffledAlts.length && usedIds.has(shuffledAlts[altIdx].id)) altIdx++;
        if (altIdx >= shuffledAlts.length) return g;
        const rep = shuffledAlts[altIdx++];
        usedIds.add(rep.id);
        curatedCount -= 1;
        return rep;
      });
    }
  }
  const questions = chosen.map((g, i) => {
    const lvl = Array.isArray(level)
      ? level[Math.min(i, level.length - 1)]
      : (typeof level === 'function' ? level(i, g, rng) : level);
    const qRng = createRng(`${String(seed)}:${i}:${g.id}`);
    const q = g.gen(qRng, lvl);
    const topicId = g.topic;
    return {
      ...q,
      id: `${g.id}#${i}-${Math.floor(qRng.next() * 0xffffff).toString(36)}`,
      topic: topicId,
      unit: q.unit || g.unit || null,
      subtopic: q.subtopic || g.subtopic,
      generatorId: g.id,
      difficulty: lvl,
      topicLabel: q.topicLabel || TOPIC_BY_ID[topicId]?.name || topicId,
    };
  });
  return questions;
}

/**
 * Curated daily mix: 10 interesting tasks — 8 interleaved procedural families
 * (one from every core domain, plus fillers) and 2 curated “aha” problems.
 */
export function generateDailyMix({ seed = `daily-${new Date().toDateString()}`, count = 10 } = {}) {
  const rng = createRng(seed);
  const curatedCount = Math.min(2, CURATED_GENERATORS.length, Math.max(0, count - 1));
  const curatedPicks = rng.sample(CURATED_GENERATORS, curatedCount);
  const used = new Set(curatedPicks.map((g) => g.id));
  const proceduralTarget = Math.max(0, count - curatedCount);
  const chosen = [];
  // One procedural task from every core topic first (so the mix always spans all domains).
  const order = rng.shuffle(TOPIC_IDS);
  for (const t of order) {
    if (chosen.length >= proceduralTarget) break;
    const pool = getTopicGenerators(t).filter((g) => !g.curated && !used.has(g.id));
    if (!pool.length) continue;
    const g = rng.pick(pool);
    used.add(g.id);
    chosen.push(g);
  }
  // Fill remaining procedural slots with fresh families, cycling domains.
  let guard = 0;
  while (chosen.length < proceduralTarget && guard < proceduralTarget + 6) {
    let added = false;
    for (const t of rng.shuffle(TOPIC_IDS)) {
      if (chosen.length >= proceduralTarget) break;
      const pool = getTopicGenerators(t).filter((g) => !g.curated && !used.has(g.id));
      if (!pool.length) continue;
      const g = rng.pick(pool);
      used.add(g.id);
      chosen.push(g);
      added = true;
    }
    if (!added) {
      for (const t of TOPIC_IDS) {
        if (chosen.length >= proceduralTarget) break;
        const pool = getTopicGenerators(t).filter((g) => !g.curated);
        if (!pool.length) continue;
        chosen.push(rng.pick(pool));
      }
      break;
    }
    guard++;
  }
  const combined = [...chosen, ...curatedPicks].slice(0, count);
  // Deterministic daily order is shuffled so topics interleave, not grouped.
  const ordered = rng.shuffle(combined);
  const levels = [2, 2, 2, 1, 2, 3, 2, 2, 1, 2, 3, 2];
  return ordered.map((g, i) => {
    const lvl = levels[i % levels.length];
    const qRng = createRng(`${String(seed)}:daily:${i}:${g.id}`);
    const q = g.gen(qRng, lvl);
    return {
      ...q,
      id: `${g.id}#daily-${i}`,
      topic: g.topic,
      unit: q.unit || g.unit || null,
      subtopic: q.subtopic || g.subtopic,
      generatorId: g.id,
      difficulty: lvl,
      curated: Boolean(g.curated || q.meta?.curated),
      topicLabel: q.topicLabel || TOPIC_BY_ID[g.topic]?.name || g.topic,
      track: 'daily',
    };
  });
}

export const BANK_META = {
  calculus: '75 procedural families + 13 curated gems',
  linearalgebra: '7 procedural families',
  probability: '8 procedural families',
  numbertheory: '11 procedural families + 4 curated gems',
  trig: '6 procedural families',
  complex: '9 procedural families + 1 curated gem',
  quaternion: '7 procedural families + 1 curated gem',
  geometry: '10 procedural families + 4 curated gems',
  graphs: '9 procedural families + 2 curated gems',
  patterns: '5 procedural families + 7 curated gems',
  curated: '36 curated gems',
};
