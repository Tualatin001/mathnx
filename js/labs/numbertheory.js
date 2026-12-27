/**
 * Number Theory Lab — interactive modular-multiplication clock, formula
 * sheet, beautiful facts and 21 drills. Drill bank merged from the auxiliary
 * content pack (aux/extensions/content/labs_extra.json).
 */
import { icon } from '../icons.js';
import { labHeader, fmt } from './shared.js';
import { DrillRunner } from './drill.js';
import { mountAnimation } from '../animations/index.js';

const NT_TASKS = [
  {
    "id": "modular",
    "title": "Modular arithmetic",
    "tasks": [
      {
        "id": "nt-modular-1",
        "category": "MODULAR ARITHMETIC",
        "prompt": "<p>What is the remainder when 7¹⁰ is divided by 5?</p>",
        "hint": "Reduce the base first: 7 ≡ 2 (mod 5). Then find the cycle of powers of 2 modulo 5.",
        "solution": "7 ≡ 2 (mod 5), so 7¹⁰ ≡ 2¹⁰ (mod 5). Since 2⁴ = 16 ≡ 1 (mod 5), 2¹⁰ = 2⁸ · 2² ≡ 1 · 4 = 4 (mod 5).",
        "explain": "The cycle of powers of 2 modulo 5 is 2, 4, 3, 1; the exponent 10 has remainder 2 modulo 4.",
        "type": "numeric",
        "fields": [
          {
            "label": "remainder"
          }
        ],
        "answer": [
          4
        ],
        "display": "4"
      },
      {
        "id": "nt-modular-2",
        "category": "MODULAR ARITHMETIC",
        "prompt": "<p>What is the last digit of 3²⁰²⁶?</p>",
        "hint": "Last digits of powers of 3 repeat with period 4: 3, 9, 7, 1. Reduce the exponent modulo 4.",
        "solution": "The units digits of 3ⁿ cycle as 3, 9, 7, 1 with period 4. Since 2026 = 4 · 506 + 2, the last digit matches 3² = 9.",
        "explain": "2026 ≡ 2 (mod 4), and the second entry in the cycle 3, 9, 7, 1 is 9.",
        "type": "numeric",
        "fields": [
          {
            "label": "last digit"
          }
        ],
        "answer": [
          9
        ],
        "display": "9"
      },
      {
        "id": "nt-modular-3",
        "category": "MODULAR ARITHMETIC",
        "prompt": "<p>What is the remainder when 1,234,567 is divided by 9?</p>",
        "hint": "A number and its digit sum have the same remainder modulo 9.",
        "solution": "The digit sum is 1 + 2 + 3 + 4 + 5 + 6 + 7 = 28. Since 28 = 3 · 9 + 1, the remainder is 1.",
        "explain": "Modulo 9, 10 ≡ 1, so replacing each power of 10 by 1 gives the digit sum 28 ≡ 1.",
        "type": "numeric",
        "fields": [
          {
            "label": "remainder"
          }
        ],
        "answer": [
          1
        ],
        "display": "1"
      },
      {
        "id": "nt-modular-4",
        "category": "MODULAR ARITHMETIC",
        "prompt": "<p>What is the smallest positive integer x such that 3x ≡ 1 (mod 7)?</p>",
        "hint": "List multiples of 3 modulo 7, or use the inverse 3⁻¹ ≡ 5 (mod 7) because 3 · 5 = 15 ≡ 1.",
        "solution": "We need 3x ≡ 1 (mod 7). Testing x = 1, 2, …: 3 · 5 = 15 = 2 · 7 + 1, so x = 5 works and is the smallest positive solution.",
        "explain": "5 is the modular inverse of 3 modulo 7: 3 · 5 = 15 ≡ 1 (mod 7).",
        "type": "numeric",
        "fields": [
          {
            "label": "x"
          }
        ],
        "answer": [
          5
        ],
        "display": "5"
      },
      {
        "id": "nt-modular-5",
        "category": "MODULAR ARITHMETIC",
        "prompt": "<p>Which number is congruent to 2²⁰ modulo 17?</p>",
        "hint": "Compute 2⁴ modulo 17 first. It is −1, so raising to the fifth power is easy.",
        "solution": "2⁴ = 16 ≡ −1 (mod 17), so 2²⁰ = (2⁴)⁵ ≡ (−1)⁵ = −1 ≡ 16 (mod 17).",
        "explain": "Since 2⁴ ≡ −1 modulo 17, an odd number of factors of 2⁴ gives −1 ≡ 16.",
        "type": "choice",
        "options": [
          "1",
          "4",
          "16",
          "15"
        ],
        "correct": 2
      },
      {
        "id": "nt-modular-6",
        "category": "MODULAR ARITHMETIC",
        "prompt": "<p>How many integers n with 1 ≤ n ≤ 60 satisfy n² ≡ 4 (mod 7)?</p>",
        "hint": "Squares modulo 7 are 0, 1, 2, 4. Find which residues n mod 7 square to 4, then count them in 1..60.",
        "solution": "Modulo 7, n² ≡ 4 when n ≡ 2 or 5 (mod 7). In 1..60 there are 9 numbers ≡ 2 (2, 9, …, 58) and 8 numbers ≡ 5 (5, 12, …, 54), for 17 in total.",
        "explain": "60 = 7 · 8 + 4, so every residue appears 8 times plus residues 1, 2, 3, 4 once more; the extra residue 2 adds one to the 8 + 8 = 16 base count.",
        "type": "numeric",
        "fields": [
          {
            "label": "count"
          }
        ],
        "answer": [
          17
        ],
        "display": "17"
      },
      {
        "id": "nt-modular-7",
        "category": "MODULAR ARITHMETIC",
        "prompt": "<p>What is the units digit of 2¹⁰⁰ + 3¹⁰⁰?</p>",
        "hint": "Powers of 2 modulo 10 have period 4 (2, 4, 8, 6); powers of 3 have period 4 (3, 9, 7, 1). Both exponents are multiples of 4.",
        "solution": "2¹⁰⁰: since 100 ≡ 0 (mod 4), the units digit is the fourth term of 2, 4, 8, 6, namely 6. 3¹⁰⁰: similarly the fourth term of 3, 9, 7, 1 is 1. The sum ends in 6 + 1 = 7.",
        "explain": "Both cycles have period 4, and 100 is divisible by 4, so take 2⁴ ≡ 6 and 3⁴ ≡ 1 (mod 10).",
        "type": "numeric",
        "fields": [
          {
            "label": "units digit"
          }
        ],
        "answer": [
          7
        ],
        "display": "7"
      }
    ]
  },
  {
    "id": "divisibility",
    "title": "Divisors & primes",
    "tasks": [
      {
        "id": "nt-divisibility-1",
        "category": "DIVISORS & PRIMES",
        "prompt": "<p>Find gcd(1071, 462).</p>",
        "hint": "Use the Euclidean algorithm: divide 1071 by 462, then replace (1071, 462) with (462, remainder).",
        "solution": "1071 = 2 · 462 + 147. Then 462 = 3 · 147 + 21, and 147 = 7 · 21 + 0. The last nonzero remainder is 21, so gcd(1071, 462) = 21.",
        "explain": "Euclid's algorithm: 1071 → 462 → 147 → 21 → 0, so the gcd is 21.",
        "type": "numeric",
        "fields": [
          {
            "label": "gcd"
          }
        ],
        "answer": [
          21
        ],
        "display": "21"
      },
      {
        "id": "nt-divisibility-2",
        "category": "DIVISORS & PRIMES",
        "prompt": "<p>Find lcm(18, 24).</p>",
        "hint": "Factor both numbers into primes, or use lcm(a, b) = ab / gcd(a, b).",
        "solution": "18 = 2 · 3² and 24 = 2³ · 3. Taking the highest power of each prime gives lcm = 2³ · 3² = 8 · 9 = 72. Equivalently, 18 · 24 / gcd(18, 24) = 432 / 6 = 72.",
        "explain": "The largest prime powers are 2³ and 3², whose product is 72.",
        "type": "numeric",
        "fields": [
          {
            "label": "lcm"
          }
        ],
        "answer": [
          72
        ],
        "display": "72"
      },
      {
        "id": "nt-divisibility-3",
        "category": "DIVISORS & PRIMES",
        "prompt": "<p>How many positive divisors does 360 have?</p>",
        "hint": "Write 360 as a product of prime powers, then multiply (exponent + 1) for each prime.",
        "solution": "360 = 36 · 10 = (2² · 3²)(2 · 5) = 2³ · 3² · 5. A divisor is 2^a 3^b 5^c with a ∈ {0,1,2,3}, b ∈ {0,1,2}, c ∈ {0,1}, so there are 4 · 3 · 2 = 24 divisors.",
        "explain": "Each exponent ranges independently: (3 + 1)(2 + 1)(1 + 1) = 24.",
        "type": "numeric",
        "fields": [
          {
            "label": "divisors"
          }
        ],
        "answer": [
          24
        ],
        "display": "24"
      },
      {
        "id": "nt-divisibility-4",
        "category": "DIVISORS & PRIMES",
        "prompt": "<p>What is the smallest prime factor of 221?</p>",
        "hint": "Test primes up to √221 ≈ 14.9: 2, 3, 5, 7, 11, 13.",
        "solution": "221 is odd and not divisible by 3 (digit sum 5), 5, 7 (7 · 31 = 217), or 11 (alternating sum 2 − 2 + 1 = 1). Trying 13 gives 221 = 13 · 17, so the smallest prime factor is 13.",
        "explain": "221 = 13 · 17; both factors are prime, so 13 is the smallest.",
        "type": "numeric",
        "fields": [
          {
            "label": "prime"
          }
        ],
        "answer": [
          13
        ],
        "display": "13"
      },
      {
        "id": "nt-divisibility-5",
        "category": "DIVISORS & PRIMES",
        "prompt": "<p>How many trailing zeros does 100! have?</p>",
        "hint": "Each trailing zero needs a factor 10 = 2 · 5. Count the factors of 5 in 100! with Legendre's formula ⌊100/5⌋ + ⌊100/25⌋ + ⌊100/125⌋.",
        "solution": "Factors of 2 are plentiful, so trailing zeros equal factors of 5: ⌊100/5⌋ + ⌊100/25⌋ = 20 + 4 = 24. (The next term ⌊100/125⌋ is 0.)",
        "explain": "Legendre's formula counts multiples of 5 (20) plus extra factors of 5 from multiples of 25 (4), totaling 24.",
        "type": "numeric",
        "fields": [
          {
            "label": "trailing zeros"
          }
        ],
        "answer": [
          24
        ],
        "display": "24"
      },
      {
        "id": "nt-divisibility-6",
        "category": "DIVISORS & PRIMES",
        "prompt": "<p>Which of these numbers is prime?</p>",
        "hint": "Check divisibility by small primes 2, 3, 5, 7, 11. Note that several options factor as 7 · something.",
        "solution": "91 = 7 · 13, 119 = 7 · 17, and 143 = 11 · 13. The number 127 is not divisible by 2, 3, 5, 7, or 11, and √127 < 12, so 127 is prime.",
        "explain": "Each composite option hides a factor of 7 or 11; 127 survives every small-prime test up to its square root.",
        "type": "choice",
        "options": [
          "91",
          "119",
          "127",
          "143"
        ],
        "correct": 2
      },
      {
        "id": "nt-divisibility-7",
        "category": "DIVISORS & PRIMES",
        "prompt": "<p>What is the sum of all positive divisors of 12?</p>",
        "hint": "List the divisor pairs of 12, or use σ(12) = (1 + 2 + 4)(1 + 3) from 12 = 2² · 3.",
        "solution": "The positive divisors of 12 are 1, 2, 3, 4, 6 and 12. Their sum is 1 + 2 + 3 + 4 + 6 + 12 = 28. Using the formula: σ(12) = (1 + 2 + 4)(1 + 3) = 7 · 4 = 28.",
        "explain": "Pairing 1 with 12, 2 with 6, 3 with 4 gives 13 + 8 + 7 = 28.",
        "type": "numeric",
        "fields": [
          {
            "label": "sum"
          }
        ],
        "answer": [
          28
        ],
        "display": "28"
      }
    ]
  },
  {
    "id": "diophantine",
    "title": "Congruences & applications",
    "tasks": [
      {
        "id": "nt-diophantine-1",
        "category": "CONGRUENCES & APPLICATIONS",
        "prompt": "<p>Find x in 1 ≤ x ≤ 20 satisfying x ≡ 3 (mod 5) and x ≡ 4 (mod 7).</p>",
        "hint": "Numbers congruent to 4 mod 7 in range are 4, 11, 18. Check which is also ≡ 3 mod 5.",
        "solution": "Candidates for x ≡ 4 (mod 7) are 4, 11, 18. Modulo 5 they are 4, 1, 3 respectively, so x = 18. Since gcd(5, 7) = 1, the solution is unique modulo 35.",
        "explain": "The certificates are coprime; matching 18 ≡ 3 (mod 5) and 18 ≡ 4 (mod 7) pins down the unique solution below 35.",
        "type": "numeric",
        "fields": [
          {
            "label": "x"
          }
        ],
        "answer": [
          18
        ],
        "display": "18"
      },
      {
        "id": "nt-diophantine-2",
        "category": "CONGRUENCES & APPLICATIONS",
        "prompt": "<p>What is the remainder when 2¹⁰⁰ is divided by 7?</p>",
        "hint": "Find the order of 2 modulo 7: 2³ = 8 ≡ 1 (mod 7). Then reduce 100 modulo 3.",
        "solution": "Since 2³ = 8 ≡ 1 (mod 7), powers repeat with period 3. Write 100 = 3 · 33 + 1, so 2¹⁰⁰ = (2³)³³ · 2 ≡ 1 · 2 = 2 (mod 7).",
        "explain": "2³ ≡ 1, and 100 ≡ 1 (mod 3), so the remainder is 2.",
        "type": "numeric",
        "fields": [
          {
            "label": "remainder"
          }
        ],
        "answer": [
          2
        ],
        "display": "2"
      },
      {
        "id": "nt-diophantine-3",
        "category": "CONGRUENCES & APPLICATIONS",
        "prompt": "<p>How many positive integers n ≤ 100 are divisible by 3 or 5?</p>",
        "hint": "Use inclusion–exclusion: ⌊100/3⌋ + ⌊100/5⌋ − ⌊100/15⌋.",
        "solution": "Multiples of 3: ⌊100/3⌋ = 33. Multiples of 5: 20. Multiples of 15 were counted twice: ⌊100/15⌋ = 6. Thus 33 + 20 − 6 = 47.",
        "explain": "Inclusion–exclusion removes the six multiples of 15 counted in both groups.",
        "type": "numeric",
        "fields": [
          {
            "label": "count"
          }
        ],
        "answer": [
          47
        ],
        "display": "47"
      },
      {
        "id": "nt-diophantine-4",
        "category": "CONGRUENCES & APPLICATIONS",
        "prompt": "<p>A positive integer n leaves remainder 2 when divided by 3 and remainder 3 when divided by 5. What is the smallest such n?</p>",
        "hint": "Numbers ≡ 3 (mod 5) are 3, 8, 13, …; test them modulo 3.",
        "solution": "Numbers congruent to 3 modulo 5 are 3, 8, 13, … . Modulo 3 they are 0, 2, 1, …; the first one congruent to 2 modulo 3 is 8. Check: 8 = 2 · 3 + 2 and 8 = 1 · 5 + 3.",
        "explain": "Combining n ≡ 3 (mod 5) with n ≡ 2 (mod 3) gives n = 8.",
        "type": "numeric",
        "fields": [
          {
            "label": "n"
          }
        ],
        "answer": [
          8
        ],
        "display": "8"
      },
      {
        "id": "nt-diophantine-5",
        "category": "CONGRUENCES & APPLICATIONS",
        "prompt": "<p>Which of these is a solution of 6x ≡ 4 (mod 8)?</p>",
        "hint": "Reduce the congruence by dividing through by gcd(6, 8) = 2, or simply test the four options.",
        "solution": "Testing: 6 · 2 = 12 ≡ 4 (mod 8). The other options give 6, 18 ≡ 2, and 24 ≡ 0 modulo 8. Dividing by 2 gives 3x ≡ 2 (mod 4), so x ≡ 2 (mod 4).",
        "explain": "The solutions modulo 8 are x = 2 and x = 6, so 2 is the smallest positive one.",
        "type": "choice",
        "options": [
          "1",
          "2",
          "3",
          "4"
        ],
        "correct": 1
      },
      {
        "id": "nt-diophantine-6",
        "category": "CONGRUENCES & APPLICATIONS",
        "prompt": "<p>What is φ(36), Euler's totient of 36?</p>",
        "hint": "Factor 36 = 2² · 3², then use φ(pᵏ) = pᵏ − pᵏ⁻¹ or φ(36) = 36(1 − 1/2)(1 − 1/3).",
        "solution": "36 = 2² · 3². Thus φ(36) = 36 · (1 − 1/2) · (1 − 1/3) = 36 · 1/2 · 2/3 = 12. Equivalently φ(4)φ(9) = 2 · 6 = 12.",
        "explain": "φ counts numbers 1..36 coprime to 36; excluding multiples of 2 or 3 leaves 12.",
        "type": "numeric",
        "fields": [
          {
            "label": "φ(36)"
          }
        ],
        "answer": [
          12
        ],
        "display": "12"
      },
      {
        "id": "nt-diophantine-7",
        "category": "CONGRUENCES & APPLICATIONS",
        "prompt": "<p>What is the smallest positive integer with exactly 6 positive divisors?</p>",
        "hint": "A number with 6 divisors has prime exponent pattern (5) or (2, 1). Try n = p⁵ and n = p²q for small primes.",
        "solution": "For 6 divisors, exponent patterns are (5) or (2, 1). The smallest p⁵ is 2⁵ = 32. For p²q, choose p = 2, q = 3: 2² · 3 = 12 (the alternative 3² · 2 = 18 is larger). Thus 12 is the smallest; its divisors are 1, 2, 3, 4, 6, 12.",
        "explain": "12 = 2² · 3 has (2 + 1)(1 + 1) = 6 divisors, and every smaller number has at most 4.",
        "type": "numeric",
        "fields": [
          {
            "label": "n"
          }
        ],
        "answer": [
          12
        ],
        "display": "12"
      }
    ]
  }
];

const NT_FORMULAS = [
  "a ≡ b (mod m) means m divides a − b",
  "If a ≡ b (mod m), then aᵏ ≡ bᵏ (mod m)",
  "Fermat: a^(p−1) ≡ 1 (mod p) for prime p not dividing a",
  "Euler: a^φ(m) ≡ 1 (mod m) whenever gcd(a, m) = 1",
  "ax ≡ b (mod m) has gcd(a, m) solutions mod m iff gcd(a, m) divides b",
  "gcd(a, b) by Euclid; lcm(a, b) · gcd(a, b) = ab",
  "If n = ∏ pᵢ^eᵢ: divisor count d(n) = ∏ (eᵢ + 1)",
  "σ(n) = ∏ (pᵢ^(eᵢ+1) − 1) / (pᵢ − 1) for n = ∏ pᵢ^eᵢ",
  "φ(pᵏ) = pᵏ − pᵏ⁻¹; φ is multiplicative on coprime factors",
  "Trailing zeros of n! = Σ ⌊n / 5ᵏ⌋",
  "CRT: if gcd(m, n) = 1, x ≡ a (mod m), x ≡ b (mod n) has one solution mod mn",
  "Divisibility: 3 and 9 by digit sum; 11 by alternating sum; 4 by last two digits; 8 by last three"
];

const NT_FACTS = [
  {
    "title": "Euclid's algorithm (c. 300 BCE)",
    "body": "The oldest algorithm still used every day: replace (a, b) by (b, a mod b) until the remainder is 0. It finds gcd(a, b) in O(log min(a, b)) steps, and back-substitution gives Bézout coefficients u, v with ua + vb = gcd(a, b)."
  },
  {
    "title": "Fermat's little theorem",
    "body": "For a prime p and integer a not divisible by p, a^(p−1) ≡ 1 (mod p). It proves that every nonzero residue mod p has an inverse, powers the Miller–Rabin primality test, and underlies RSA encryption."
  },
  {
    "title": "Chinese Remainder Theorem",
    "body": "Sunzi's classic problem asked for n ≡ 2 (mod 3), n ≡ 3 (mod 5), n ≡ 2 (mod 7); the answer is 23 modulo 105. Coprime moduli behave like independent clocks, and their solutions multiply into one residue modulo the product."
  },
  {
    "title": "Euler's totient and unit groups",
    "body": "φ(n) counts the residues 1..n coprime to n — the size of the multiplicative group (Z/nZ)*. That group is cyclic exactly for n = 1, 2, 4, pᵏ, or 2pᵏ with p an odd prime; φ(36) = 12."
  }
];

let ntSvgSeq = 0;

export function mountNumberTheoryLab(root, ctx, lab) {
  let destroyed = false;
  let category = NT_TASKS[0].id;
  let animCleanup = null;
  let animMounted = false;
  const clock = { m: 7, a: 3 };

  root.innerHTML = `
    <div class="view lab-view nt-lab" style="--lc:${lab.color}">
      ${labHeader(lab)}
      <div class="lab-layout">
        <section class="lab-panel">
          <div class="lab-cats" id="nt-cats" role="tablist">
            ${NT_TASKS.map((c, i) => `<button type="button" class="lab-cat ${i === 0 ? 'is-active' : ''}" data-cat="${c.id}">${c.title}</button>`).join('')}
          </div>
          <div id="nt-drill"></div>
          <div class="lab-formula-card">
            <div class="eyebrow">NUMBER THEORY FORMULA SHEET</div>
            <div class="lab-formula-grid nt-formula-grid">
              ${NT_FORMULAS.map((f) => `<span>${f.replace(/&/g, '&amp;').replace(/</g, '&lt;')}</span>`).join('')}
            </div>
          </div>
        </section>
        <section class="lab-stage">
          <div class="lab-stage-head">
            <div><div class="eyebrow">MODULAR CLOCK · MULTIPLICATION ORBITS</div><h3>Follow the powers of a modulo m</h3></div>
            <div class="stage-chips" id="nt-readout"></div>
          </div>
          <div class="lab-canvas-wrap"><svg id="nt-clock" viewBox="0 0 760 430" role="img" aria-label="Modular multiplication orbit on a clock"></svg></div>
          <div class="lab-controls">
            <label class="lab-slider-row"><span class="lab-control-label">modulus m <b id="nt-val-m">7</b></span><input type="range" id="nt-m" min="5" max="12" step="1" value="7"></label>
            <label class="lab-slider-row"><span class="lab-control-label">multiplier a <b id="nt-val-a">3</b></span><input type="range" id="nt-a" min="1" max="11" step="1" value="3"></label>
            <div class="nt-preset-row">
              <button type="button" class="btn btn-ghost btn-sm" data-nt-preset="7,3">3 mod 7</button>
              <button type="button" class="btn btn-ghost btn-sm" data-nt-preset="5,3">3 mod 5</button>
              <button type="button" class="btn btn-ghost btn-sm" data-nt-preset="9,2">2 mod 9</button>
              <button type="button" class="btn btn-ghost btn-sm" data-nt-preset="8,3">3 mod 8</button>
            </div>
          </div>
          <div class="lab-facts-row nt-readout-facts">
            <div class="lab-fact"><span class="fact-k">Orbit of 1</span><strong id="nt-fact-orbit">1 → 3 → 2 → 6 → 4 → 5 → 1</strong><small>multiply by a, reduce mod m</small></div>
            <div class="lab-fact"><span class="fact-k">Cycle length</span><strong id="nt-fact-len">6</strong><small>multiplicative order of a mod m</small></div>
            <div class="lab-fact"><span class="fact-k">Euler φ(m)</span><strong id="nt-fact-phi">6</strong><small>units modulo m</small></div>
            <div class="lab-fact"><span class="fact-k">GCD(a, m)</span><strong id="nt-fact-gcd">1</strong><small>invertible iff gcd = 1</small></div>
          </div>
          <details class="nt-anim-fold" id="nt-anim-fold">
            <summary>${icon('play', 13)} Animated explanation · modular multiplication orbits</summary>
            <div class="nt-anim-host" id="nt-anim-host"></div>
          </details>
        </section>
      </div>
      <section class="nt-facts-section">
        <div class="eyebrow">BEAUTIFUL FACTS</div>
        <div class="nt-facts-grid">
          ${NT_FACTS.map((f) => `<article class="nt-fact-card"><h3>${f.title.replace(/&/g, '&amp;').replace(/</g, '&lt;')}</h3><p>${f.body.replace(/&/g, '&amp;').replace(/</g, '&lt;')}</p></article>`).join('')}
        </div>
      </section>
    </div>`;

  const drillEl = root.querySelector('#nt-drill');
  const svg = root.querySelector('#nt-clock');
  const drill = new DrillRunner(drillEl, { mode: 'lab:numbertheory', accent: lab.color });

  function gcd(a, b) { while (b) [a, b] = [b, a % b]; return Math.abs(a); }
  function eulerPhi(n) {
    let result = n;
    for (let p = 2; p * p <= n; p++) {
      if (n % p === 0) { while (n % p === 0) n /= p; result -= result / p; }
    }
    if (n > 1) result -= result / n;
    return Math.round(result);
  }

  function orbitOf(m, a) {
    const seq = [];
    const seen = new Map();
    let x = 1 % m;
    while (!seen.has(x)) {
      seen.set(x, seq.length);
      seq.push(x);
      x = (x * a) % m;
    }
    return { seq, repeatAt: seen.get(x), next: x };
  }

  function renderClock() {
    const m = clock.m, a = clock.a;
    const { seq, repeatAt, next } = orbitOf(m, a);
    const g = gcd(a, m);
    const invertible = g === 1;
    const L = seq.length;
    const cx = 380, cy = 215, R = 156;
    const P = (v) => {
      const ang = (v / m) * Math.PI * 2 - Math.PI / 2;
      return [cx + R * Math.cos(ang), cy + R * Math.sin(ang)];
    };
    const colors = ['#3B63F6', '#0E9E7B', '#E29212', '#FF6B4A', '#855CF8', '#0D9FBD'];
    const visited = new Set(seq);
    const uid = ++ntSvgSeq;
    const markerIds = [0, 1, 2].map((i) => `nt-arrow-${i}-${uid}`);
    let gfx = '';
    // subtle ticks and orbit polygon
    gfx += `<circle cx="${cx}" cy="${cy}" r="${R}" fill="none" stroke="var(--line-strong)" stroke-width="2"/>`;
    gfx += `<circle cx="${cx}" cy="${cy}" r="54" fill="color-mix(in srgb, ${lab.color} 8%, var(--panel))" stroke="var(--line)" stroke-width="1.5" stroke-dasharray="4 4"/>`;
    gfx += `<text x="${cx}" y="${cy - 4}" text-anchor="middle" class="nt-center-main">a = ${a} mod ${m}</text>`;
    gfx += `<text x="${cx}" y="${cy + 14}" text-anchor="middle" class="nt-center-sub">${invertible ? `φ(${m}) = ${eulerPhi(m)}` : `gcd(${a}, ${m}) = ${g}`}</text>`;
    // edges of orbit sequence (curved chords)
    for (let i = 0; i < seq.length; i++) {
      const from = seq[i];
      const nxt = (from * a) % m;
      const [x1, y1] = P(from), [x2, y2] = P(nxt);
      const isCycleEdge = invertible || i >= repeatAt;
      const col = colors[i % colors.length];
      const mx = (x1 + x2) / 2, my = (y1 + y2) / 2;
      const nx = -(y2 - y1), ny = (x2 - x1);
      const nl = Math.hypot(nx, ny) || 1;
      const bend = isCycleEdge ? 26 : 10;
      const cxx = mx + (nx / nl) * bend, cyy = my + (ny / nl) * bend;
      gfx += `<path d="M ${x1.toFixed(1)} ${y1.toFixed(1)} Q ${cxx.toFixed(1)} ${cyy.toFixed(1)} ${x2.toFixed(1)} ${y2.toFixed(1)}" fill="none" stroke="${col}" stroke-width="${isCycleEdge ? 2.4 : 1.4}" opacity="${isCycleEdge ? 0.86 : 0.35}" marker-end="url(#${markerIds[i % 3]})"/>`;
    }
    // arrowhead defs
    gfx += `<defs>${colors.slice(0, 3).map((c, i) => `<marker id="${markerIds[i]}" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 0 L 10 5 L 0 10 z" fill="${c}"/></marker>`).join('')}</defs>`;
    // nodes
    for (let v = 0; v < m; v++) {
      const [x, y] = P(v);
      const inOrbit = visited.has(v);
      const idx = seq.indexOf(v);
      const col = inOrbit ? colors[Math.max(0, idx) % colors.length] : 'var(--line-strong)';
      const radius = inOrbit ? 18 : 13;
      gfx += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${radius}" fill="${inOrbit ? 'var(--panel)' : 'var(--panel-2)'}" stroke="${col}" stroke-width="${inOrbit ? 3 : 1.6}"/>`;
      gfx += `<text x="${x.toFixed(1)}" y="${(y + 4.5).toFixed(1)}" text-anchor="middle" class="nt-node-label" style="fill:${inOrbit ? 'var(--ink)' : 'var(--muted)'}">${v}</text>`;
      if (inOrbit && invertible) {
        const ang = (v / m) * Math.PI * 2 - Math.PI / 2;
        gfx += `<text x="${(cx + (R + 36) * Math.cos(ang)).toFixed(1)}" y="${(cy + (R + 36) * Math.sin(ang) + 4).toFixed(1)}" text-anchor="middle" class="nt-step-label">${String(idx + 1)}</text>`;
      }
    }
    svg.innerHTML = gfx;

    const orbitStr = seq.join(' → ') + (invertible ? ' → 1' : ` → ${next}`);
    root.querySelector('#nt-readout').innerHTML = `
      <span class="chip blue">a = ${a}</span>
      <span class="chip green">m = ${m}</span>
      <span class="chip coral">${invertible ? `order ${L}` : 'not a unit'}</span>`;
    root.querySelector('#nt-val-m').textContent = String(m);
    root.querySelector('#nt-val-a').textContent = String(a);
    root.querySelector('#nt-fact-orbit').textContent = orbitStr.length > 38 ? orbitStr.slice(0, 35) + '…' : orbitStr;
    root.querySelector('#nt-fact-len').textContent = String(L) + (invertible ? '' : ' (preperiod)');
    root.querySelector('#nt-fact-phi').textContent = String(eulerPhi(m));
    root.querySelector('#nt-fact-gcd').textContent = String(g);
    const aSlider = root.querySelector('#nt-a');
    aSlider.max = String(m - 1);
    if (clock.a > m - 1) { clock.a = m - 1; }
    aSlider.value = String(clock.a);
    root.querySelector('#nt-val-a').textContent = String(clock.a);
  }

  root.querySelectorAll('#nt-cats .lab-cat').forEach((btn) => btn.addEventListener('click', () => {
    category = btn.dataset.cat;
    root.querySelectorAll('#nt-cats .lab-cat').forEach((b) => b.classList.toggle('is-active', b === btn));
    const def = NT_TASKS.find((c) => c.id === category);
    drill.setTasks(def ? def.tasks : []);
  }));
  root.querySelector('#nt-m').addEventListener('input', (e) => {
    clock.m = Number(e.target.value);
    if (clock.a > clock.m - 1) clock.a = clock.m - 1;
    renderClock();
  });
  root.querySelector('#nt-a').addEventListener('input', (e) => {
    clock.a = Math.min(clock.m - 1, Math.max(1, Number(e.target.value)));
    renderClock();
  });
  root.querySelectorAll('[data-nt-preset]').forEach((btn) => btn.addEventListener('click', () => {
    const [m, a] = btn.dataset.ntPreset.split(',').map(Number);
    clock.m = m; clock.a = a;
    root.querySelector('#nt-m').value = String(m);
    root.querySelector('#nt-a').max = String(m - 1);
    root.querySelector('#nt-a').value = String(a);
    renderClock();
  }));
  root.querySelector('#nt-anim-fold').addEventListener('toggle', () => {
    if (animMounted || destroyed) return;
    animMounted = true;
    try {
      animCleanup = mountAnimation('modular-clock', root.querySelector('#nt-anim-host'));
    } catch (err) {
      console.warn('modular-clock animation failed', err);
      root.querySelector('#nt-anim-host').innerHTML = '<div class="calc-anim-fallback">Animation unavailable.</div>';
    }
  });

  root.querySelector('#lab-back').addEventListener('click', () => ctx.navigate('labs'));
  const onKey = (e) => {
    if (destroyed) return;
    if (e.key === 'Escape' && !document.querySelector('.modal-overlay')) ctx.navigate('labs');
  };
  window.addEventListener('keydown', onKey);

  drill.setTasks(NT_TASKS[0].tasks);
  renderClock();

  return () => {
    destroyed = true;
    window.removeEventListener('keydown', onKey);
    drill.destroy();
    if (typeof animCleanup === 'function') animCleanup();
  };
}
