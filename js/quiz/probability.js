/**
 * Procedural probability & counting families for the Auto Quiz topic
 * “Probability & Counting”, complementing the curated combinatorics gems
 * (derangements, Catalan paths, dice maximum, coupon collector, birthday).
 */
import {
  numericQuestion, frac, fracAdd, fracMul, fracNum, approx, gcd, lcm,
} from './core.js';

const TOPIC = 'probability';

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

const fracTex = (f) => (f.d === 1 ? String(f.n).replace('-', '−') : `${f.n < 0 ? '−' : ''}\\frac{${Math.abs(f.n)}}{${f.d}}`);
const fracDisplay = (f) => (f.d === 1 ? String(f.n).replace('-', '−') : `$${fracTex(f)}$`);
const choose = (n, k) => {
  if (k < 0 || k > n) return 0;
  k = Math.min(k, n - k);
  let r = 1;
  for (let i = 1; i <= k; i++) r = (r * (n - k + i)) / i;
  return Math.round(r);
};
const factorial = (n) => { let r = 1; for (let i = 2; i <= n; i++) r *= i; return r; };

// 1. Expected birthday matches via linearity
function probMatchPairs(rng, level) {
  const n = rng.int(level >= 3 ? 6 : 4, level >= 3 ? 15 : 10);
  const pairs = (n * (n - 1)) / 2;
  const f = frac(pairs, 365);
  const answer = fracNum(f);
  const ordered = fracNum(frac(n * (n - 1), 365));
  const forgotPairs = fracNum(frac(n, 365));
  return numericQuestion({
    topic: TOPIC, subtopic: 'prob-birthday-pairs', title: 'Expected shared-birthday pairs', difficulty: level,
    prompt: `Assuming 365 equally likely birthdays and independence, what is the expected number of unordered pairs of people sharing a birthday among $${n}$ people?`,
    answer, answerDisplay: fracDisplay(f),
    hints: [
      'Use indicator variables: let $I_{ij}=1$ if persons $i$ and $j$ share a birthday.',
      'Each pair matches with probability $\\frac1{365}$. By linearity of expectation, add the probabilities over all $\\binom{n}{2}$ pairs.',
      `There are $\\binom{${n}}{2} = ${pairs}$ pairs, so $E = ${pairs}\\cdot\\frac1{365}$.`,
    ],
    solution: `There are $\\binom{n}{2}=\\binom{${n}}{2}=${pairs}$ unordered pairs. Each pair shares a birthday with probability $1/365$. By linearity of expectation (no independence between pairs required), $E = \\frac{${pairs}}{365} = ${fracTex(f)}\\approx ${answer.toFixed(4)}$.`,
    explain: 'Linearity of expectation: sum 1/365 over all C(n,2) pairs.',
    mistakes: clean([
      { value: ordered, tag: 'ordered pairs instead of unordered', reason: `There are $n(n-1)/2$ unordered pairs, not $n(n-1)$ ordered pairs.` },
      { value: forgotPairs, tag: 'divided n by 365', reason: 'Each pair contributes probability 1/365; multiply 1/365 by the number of pairs C(n,2), not by n.' },
      { value: pairs, tag: 'forgot the probability 1/365', reason: `You counted the ${pairs} pairs; each matches with probability 1/365, so divide by 365.` },
    ], answer),
    concept: { label: 'Linearity of expectation', formula: 'E[# matches] = C(n,2) / 365' },
  });
}

// 2. Expected maximum of two d-sided dice
function probDiceMax(rng, level) {
  const d = rng.pick(level >= 3 ? [6, 8, 10, 12, 20] : [4, 6, 8, 10]);
  let sumSq = 0;
  for (let k = 1; k <= d; k++) sumSq += (k - 1) * (k - 1);
  const total = d * d * d - sumSq;
  const f = frac(total, d * d);
  const answer = fracNum(f);
  const single = (d + 1) / 2;
  const maxPossible = d;
  const wrongHalf = fracNum(frac(total, d));
  return numericQuestion({
    topic: TOPIC, subtopic: 'prob-dice-max', title: 'Expected maximum of two dice', difficulty: level,
    prompt: `Two fair $${d}$-sided dice are rolled. What is the expected value of the larger of the two numbers? Give an exact fraction or decimal.`,
    answer, answerDisplay: fracDisplay(f),
    hints: [
      'Use the tail-sum formula for a positive integer variable: $E[M]=\\sum_{k=1}^{d} P(M\\ge k)$.',
      `The complement is easier: $P(M<k)=\\left(\\frac{k-1}{${d}}\\right)^2$, so $P(M\\ge k)=1-\\frac{(k-1)^2}{${d}^2}$.`,
      `Sum for $k=1,\\ldots,${d}$: $${d}-\\frac{0^2+1^2+\\cdots+(${d - 1})^2}{${d}^2}$.`,
    ],
    solution: `Let $M=\\max(D_1,D_2)$. For integer values $1..${d}$, $E[M]=\\sum_{k=1}^{${d}}P(M\\ge k)$. Since $P(M<k)=((k-1)/${d})^2$, $E[M]=\\sum_{k=1}^{${d}}\\left(1-\\frac{(k-1)^2}{${d}^2}\\right)=${d}-\\frac{${d * d - total}}{${d * d}}=${fracTex(f)}\\approx ${answer.toFixed(4)}$.`,
    explain: 'Tail-sum formula E[M] = Σ P(M ≥ k), with P(M < k) = ((k−1)/d)².',
    mistakes: clean([
      { value: single, tag: 'used the single-die mean', reason: `${single} is the expected value of one ${d}-sided die; the maximum of two dice must be larger.` },
      { value: maxPossible, tag: 'gave the maximum possible value', reason: `${d} is the largest face, not the expected maximum; smaller maxima also occur.` },
      { value: wrongHalf, tag: 'forgot one d in the denominator', reason: `Each probability has denominator $${d}^2$; summing ${d} terms gives ${total}/${d * d}, not ${total}/${d}.` },
    ], answer),
    concept: { label: 'Tail-sum expectation', formula: 'E[M] = Σₖ P(M ≥ k); P(M < k) = ((k−1)/d)²' },
  });
}

// 3. Coupon collector expectation
function probCoupon(rng, level) {
  const n = rng.int(level >= 3 ? 5 : 4, level >= 3 ? 9 : 7);
  let harmonic = frac(0, 1);
  for (let k = 1; k <= n; k++) harmonic = fracAdd(harmonic, frac(1, k));
  const f = fracMul(frac(n, 1), harmonic);
  const answer = fracNum(f);
  const wrongN = n;
  const wrongSquare = n * n;
  const missingLast = fracNum(fracSubInt(f, 1));
  return numericQuestion({
    topic: TOPIC, subtopic: 'prob-coupon', title: 'Coupon collector expectation', difficulty: level,
    prompt: `A fair $${n}$-sided die (or $${n}$ equally likely coupons) is rolled until every face has appeared at least once. What is the expected number of rolls? Give a decimal to 3 places.`,
    answer, answerDisplay: `${fracTex(f)} = ${answer.toFixed(4)}`,
    tolerance: 0.01,
    hints: [
      `When $k$ distinct faces have been seen, the chance the next roll is new is $\\frac{${n}-k}{${n}}$.`,
      'The wait for a new face is geometric with success probability $p_k=(n-k)/n$, whose expectation is $1/p_k=n/(n-k)$.',
      `Sum over $k=0,\\ldots,${n - 1}$: $n\\left(1+\\frac12+\\cdots+\\frac1{${n}}\\right)=${n}H_{${n}}$.`,
    ],
    solution: `After seeing $k$ faces, the waiting time for a new face is geometric with success probability $\\frac{${n}-k}{${n}}$, so expected wait $\\frac{${n}}{${n}-k}$. Summing: $\\sum_{k=0}^{${n - 1}}\\frac{${n}}{${n}-k}=${n}H_{${n}}=${fracTex(f)}\\approx ${answer.toFixed(3)}$.`,
    explain: `Expected rolls = n H_n = ${n}·H_${n} = ${fracTex(f)} ≈ ${answer.toFixed(3)}.`,
    mistakes: clean([
      { value: wrongN, tag: 'one roll per coupon', reason: 'Rolls repeat faces; collecting all coupons requires far more than n rolls in expectation. Sum the geometric waits n/(n−k).' },
      { value: wrongSquare, tag: 'used n²', reason: `The expectation is ${n}H_${n} = ${fracTex(f)}, not n².` },
      { value: missingLast, tag: 'stopped one stage early', reason: `The last new face still takes an expected n rolls (probability 1/n), so include the k=n−1 waiting time.` },
    ], answer),
    concept: { label: 'Coupon collector', formula: 'E = n Hₙ = n(1 + 1/2 + ⋯ + 1/n)' },
  });
}

function fracSubInt(f, n) {
  return frac(f.n - n * f.d, f.d);
}

// 4. Binomial counts
function probChoose(rng, level) {
  const n = rng.int(level >= 3 ? 8 : 6, level >= 3 ? 16 : 11);
  const k = rng.int(1, n - 1);
  const answer = choose(n, k);
  const total = 2 ** n;
  const perms = factorial(n) / factorial(n - k);
  const wrong = choose(n - 1, k); // differs from C(n,k) for 1 <= k <= n-1
  return numericQuestion({
    topic: TOPIC, subtopic: 'prob-binomial-count', title: 'Counting coin-flip sequences', difficulty: level,
    prompt: `A fair coin is flipped $${n}$ times. How many of the $${total}$ possible sequences have exactly $${k}$ heads?`,
    answer, answerDisplay: String(answer),
    hints: [
      'Choose which k of the n positions contain heads; order within heads/tails does not matter.',
      `The count is $\\binom{${n}}{${k}}=\\frac{${n}!}{${k}!\\,${n - k}!}$.`,
      `Compute $\\binom{${n}}{${k}}$ carefully.`,
    ],
    solution: `Choose the $${k}$ head positions out of $${n}$: $\\binom{${n}}{${k}}=\\frac{${n}!}{${k}!\\,${n - k}!}=${answer}$.`,
    explain: 'Exactly k heads corresponds to choosing k of the n positions: C(n,k).',
    mistakes: clean([
      { value: total, tag: 'counted all sequences', reason: `2^${n}=${total} counts sequences with every possible number of heads; fix exactly ${k} heads.` },
      { value: perms, tag: 'used a permutation count', reason: `Positions of heads are an unordered subset: divide by ${k}! (use C(${n},${k}), not P(${n},${k})).` },
      { value: wrong, tag: 'off-by-one binomial', reason: `Choose ${k} head positions from ${n}: C(${n},${k})=${answer}.` },
    ], answer),
    concept: { label: 'Binomial count', formula: 'C(n,k) = n! / (k!(n−k)!)' },
  });
}

// 5. Catalan paths
function probCatalan(rng, level) {
  const n = rng.int(3, level >= 3 ? 8 : 6);
  const total = choose(2 * n, n);
  const answer = choose(2 * n, n) / (n + 1);
  const wrongDivN = choose(2 * n, n) / n;
  return numericQuestion({
    topic: TOPIC, subtopic: 'prob-catalan-paths', title: 'Catalan lattice paths', difficulty: level,
    prompt: `How many monotone lattice paths from $(0,0)$ to $(${n},${n})$ (using only right/up steps) never go above the diagonal $y=x$?`,
    answer, answerDisplay: String(answer),
    hints: [
      `The total number of monotone paths is $\\binom{${2 * n}}{${n}}=${total}$.`,
      'By the reflection principle, the number that rise above the diagonal equals $\\binom{2n}{n-1}$, leaving the Catalan number.',
      `Use $C_n=\\frac{1}{n+1}\\binom{2n}{n}$.`,
    ],
    solution: `The paths that never rise above $y=x$ are counted by the Catalan number $C_{${n}}=\\frac{1}{${n}+1}\\binom{${2 * n}}{${n}}=\\frac{${total}}{${n + 1}}=${answer}$.`,
    explain: `Catalan C_${n} = binom(2n,n)/(n+1) = ${answer}.`,
    mistakes: clean([
      { value: total, tag: 'counted all monotone paths', reason: `The total $\\binom{${2 * n}}{${n}}=${total}$ includes paths that rise above the diagonal; apply the reflection principle / Catalan formula.` },
      { value: wrongDivN, tag: 'divided by n instead of n + 1', reason: `Catalan divides by $n+1=${n + 1}$, not by n.` },
      { value: choose(2 * n, n - 1), tag: 'counted bad paths', reason: `That is the number of paths that go above the diagonal; subtract from ${total} to get ${answer}.` },
    ], answer),
    concept: { label: 'Catalan numbers', formula: 'Cₙ = (1/(n+1)) · C(2n,n)' },
  });
}

// 6. Derangements
function probDerangement(rng, level) {
  const n = rng.int(level >= 3 ? 6 : 4, level >= 3 ? 9 : 7);
  const der = [1, 0, 1, 2, 9, 44, 265, 1854, 14833, 133496, 1334961];
  const answer = der[n];
  const total = factorial(n);
  const wrongAllButOne = total - 1;
  const wrongHalf = Math.round(total / 2);
  return numericQuestion({
    topic: TOPIC, subtopic: 'prob-derangements', title: 'Counting derangements', difficulty: level,
    prompt: `In how many ways can $${n}$ distinct letters be placed into $${n}$ addressed envelopes so that no letter goes into its own envelope?`,
    answer, answerDisplay: String(answer),
    hints: [
      `Total bijections: ${n}! = ${total}. Subtract those with at least one fixed point using inclusion–exclusion.`,
      'Inclusion–exclusion: $!n = n!\\sum_{j=0}^n\\frac{(-1)^j}{j!}$.',
      `Equivalently $!n=(n-1)(!(n-1)+!(n-2))$ with $!1=0,\\ !2=1$.`,
    ],
    solution: `The number of derangements of $${n}$ objects is $!${n} = ${n}!\\sum_{j=0}^{${n}}\\frac{(-1)^j}{j!} = ${answer}$.`,
    explain: `Derangements follow !n = (n−1)(!(n−1)+!(n−2)); !${n} = ${answer}.`,
    mistakes: clean([
      { value: total, tag: 'counted all bijections', reason: `$${total}$ is $${n}!$; exclude arrangements with one or more fixed points.` },
      { value: wrongAllButOne, tag: 'only excluded one fixed point', reason: 'You must exclude arrangements with any fixed point; inclusion–exclusion handles overlaps and gives ' + answer + '.' },
      { value: wrongHalf, tag: 'assumed exactly half avoid', reason: `The derangement count is ${answer}, not roughly half of ${total}.` },
    ], answer),
    concept: { label: 'Derangements', formula: '!n = n! Σ (−1)^j / j!' },
  });
}

// 7. Complement probability with repeated independent trials
function probAtLeastOne(rng, level) {
  const d = rng.pick(level >= 3 ? [6, 8, 10, 12, 20] : [4, 6, 8, 10]);
  const n = rng.int(2, 5);
  const answer = 1 - ((d - 1) / d) ** n;
  const comp = ((d - 1) / d) ** n;
  const linear = n / d;
  const single = 1 / d;
  return numericQuestion({
    topic: TOPIC, subtopic: 'prob-at-least-one', title: 'At least one success', difficulty: level,
    prompt: `A fair $${d}$-sided die is rolled $${n}$ times. What is the probability that at least one roll shows a 1? Give a decimal to at least 4 places.`,
    answer, answerDisplay: answer.toFixed(6), tolerance: 0.001,
    hints: [
      'Use the complement: $P(\\text{at least one}) = 1 - P(\\text{none})$.',
      `Each roll misses a 1 with probability $\\frac{${d - 1}}{${d}}$, independently, so $P(\\text{none}) = \\left(\\frac{${d - 1}}{${d}}\\right)^{${n}}$.`,
      `Subtract from 1: $1 - \\left(\\frac{${d - 1}}{${d}}\\right)^{${n}}$.`,
    ],
    solution: `$P(\\text{no 1 in ${n} rolls}) = \\left(\\frac{${d - 1}}{${d}}\\right)^{${n}} = ${comp.toFixed(6)}$. Therefore $P(\\text{at least one 1}) = 1 - ${comp.toFixed(6)} = ${answer.toFixed(6)}$.`,
    explain: 'At least one = 1 − (miss probability)^(number of rolls).',
    mistakes: clean([
      { value: comp, tag: 'gave the complement', reason: `That is the probability of no 1 in ${n} rolls; subtract it from 1.` },
      { value: linear, tag: 'added probabilities n/d', reason: `Events are not disjoint; use independence via the complement, not n/d = ${linear.toFixed(4)}.` },
      { value: single, tag: 'used one roll only', reason: `That is the probability for a single roll; there are ${n} independent rolls.` },
    ], answer),
    concept: { label: 'Complement rule', formula: 'P(at least once) = 1 − (1 − p)ⁿ' },
  });
}

// 8. Inclusion–exclusion divisibility count
function probDivisible(rng, level) {
  const pairs = [[3, 5], [4, 6], [5, 7], [6, 8], [4, 9], [6, 10], [8, 12], [9, 15]];
  const [a, b] = rng.pick(pairs);
  const N = rng.int(level >= 3 ? 120 : 60, level >= 3 ? 400 : 220);
  const L = lcm(a, b);
  const ca = Math.floor(N / a), cb = Math.floor(N / b), cl = Math.floor(N / L);
  const answer = ca + cb - cl;
  const sum = ca + cb;
  const onlyL = cl;
  const product = Math.floor(N / (a * b));
  return numericQuestion({
    topic: TOPIC, subtopic: 'prob-inclusion-exclusion', title: 'Divisibility by inclusion–exclusion', difficulty: level,
    prompt: `How many integers from $1$ to $${N}$ (inclusive) are divisible by $${a}$ or $${b}$?`,
    answer, answerDisplay: String(answer),
    hints: [
      'Count multiples of a, multiples of b, then subtract those counted twice (multiples of lcm(a,b)).',
      `$\\lfloor ${N}/${a}\\rfloor=${ca}$ and $\\lfloor ${N}/${b}\\rfloor=${cb}$.`,
      `$\\operatorname{lcm}(${a},${b}) = ${L}$, so $\\lfloor ${N}/${L}\\rfloor=${cl}$ multiples are counted twice.`,
    ],
    solution: `By inclusion–exclusion, the count is $\\lfloor ${N}/${a}\\rfloor + \\lfloor ${N}/${b}\\rfloor - \\lfloor ${N}/${L}\\rfloor = ${ca} + ${cb} - ${cl} = ${answer}$, where $L=\\operatorname{lcm}(${a},${b})=${L}$.`,
    explain: `Add multiples of ${a} and ${b}, subtract the ${cl} multiples of ${L} counted twice.`,
    mistakes: clean([
      { value: sum, tag: 'forgot to subtract overlap', reason: `Multiples of lcm(${a},${b})=${L} were counted twice; subtract ${cl}.` },
      { value: onlyL, tag: 'only counted the overlap', reason: `You found the ${cl} multiples of ${L}; apply inclusion–exclusion to include all multiples of ${a} or ${b}.` },
      { value: product, tag: 'divided by a·b instead of lcm', reason: `Multiples common to both are multiples of lcm(${a},${b})=${L}, not of a·b=${a * b}.` },
    ], answer),
    concept: { label: 'Inclusion–exclusion', formula: '|A ∪ B| = |A| + |B| − |A ∩ B|' },
  });
}

export const PROBABILITY_GENERATORS = [
  { id: 'prob-birthday-pairs', gen: probMatchPairs },
  { id: 'prob-dice-max', gen: probDiceMax },
  { id: 'prob-coupon', gen: probCoupon },
  { id: 'prob-binomial-count', gen: probChoose },
  { id: 'prob-catalan-paths', gen: probCatalan },
  { id: 'prob-derangements', gen: probDerangement },
  { id: 'prob-at-least-one', gen: probAtLeastOne },
  { id: 'prob-inclusion-exclusion', gen: probDivisible },
];
