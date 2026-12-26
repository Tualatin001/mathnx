/* Cross-topic procedural generators for the MathNX daily mix and extra lessons:
 * number theory, complex numbers, quaternions, linear algebra, geometry, graphs.
 */
import {
  randInt, pick, fracStr, powMod, numericTask, choiceTask, addMistake, addOptionMistake,
} from './core.js';

const meta = (topic, skill, difficulty = 'core', level = 2, tags = []) => ({ topic, skill, difficulty, level, tags });

export const ntPowerCycle = {
  id: 'nt-power-cycle', ...meta('nt-modular', 'Modular power cycles', 'challenge', 2, ['number-theory', 'modular', 'powers']),
  make(rng) {
    const bases = [3, 7, 9, 11, 13, 17, 19, 21];
    const a = pick(rng, bases);
    const e = randInt(rng, 120, 260);
    const ans = powMod(a, e, 100);
    const task = numericTask({
      generator: 'nt-power-cycle', ...meta('nt-modular', 'Modular power cycles', 'challenge', 2, ['number-theory', 'modular', 'powers']),
      prompt: `What is the remainder when $${a}^{${e}}$ is divided by $100$? (Give an integer from 0 to 99.)`,
      answer: ans, display: String(ans), tolerance: 1e-9,
      hints: [
        `Work modulo 100. Since $\\gcd(${a},100)=1$, Euler's theorem gives $${a}^{\\varphi(100)}=${a}^{40}\\equiv1\\pmod{100}$.`,
        `Reduce the exponent modulo 40: $${e}=40\\cdot${Math.floor(e / 40)}+${e % 40}$.`,
        `Compute $${a}^{${e % 40}}\\bmod100$ by repeated squaring (take residues at each step).`,
      ],
      solution: `Since $\\gcd(${a},100)=1$ and $\\varphi(100)=40$, $${a}^{40}\\equiv1\\pmod{100}$. Now $${e}=40\\cdot${Math.floor(e / 40)}+${e % 40}$, so $${a}^{${e}}\\equiv${a}^{${e % 40}}\\pmod{100}$. Repeated squaring modulo 100 gives $${a}^{${e % 40}}\\bmod100=${ans}$.`,
      insight: 'Euler\'s theorem shrinks huge exponents modulo φ(100)=40; never compute the full power.',
    });
    addMistake(task, powMod(a, e, 10), 'Gave only the units digit', `$${a}^{${e}}\\bmod10=${powMod(a, e, 10)}$ is only the last digit, not the remainder mod 100.`, 'Compute modulo 100, not 10.');
    addMistake(task, powMod(a, e % 4, 100), 'Reduced the exponent mod 4', `There is no universal period 4 mod 100; the exponent reduces modulo φ(100)=40.`, 'Use Euler’s theorem with φ(100)=40.');
    addMistake(task, a % 100, 'Gave the base', `You answered the base ${a}; the huge exponent changes the residue.`, 'Reduce the exponent modulo 40 first.');
    return task;
  },
};

export const ntModInverse = {
  id: 'nt-mod-inverse', ...meta('nt-modular', 'Modular inverse', 'core', 2, ['number-theory', 'modular', 'inverse']),
  make(rng) {
    const m = pick(rng, [7, 11, 13, 17, 19]);
    const a = randInt(rng, 2, m - 1);
    let x = 1;
    while ((a * x) % m !== 1) x++;
    const k = (a * x - 1) / m;
    const task = numericTask({
      generator: 'nt-mod-inverse', ...meta('nt-modular', 'Modular inverse', 'core', 2, ['number-theory', 'modular', 'inverse']),
      prompt: `Find the integer $x$ with $1\\le x\\le ${m - 1}$ such that $${a}x\\equiv1\\pmod{${m}}$.`,
      answer: x, display: String(x), tolerance: 1e-9,
      hints: [
        `You need a multiple of ${a} that is 1 more than a multiple of ${m}.`,
        `List multiples ${a}, ${2 * a}, ${3 * a}, … and check their remainders mod ${m}.`,
        `Find $k$ with $${a}x=1+${m}k$.`,
      ],
      solution: `We need $${a}x=1+${m}k$. Testing $k=0,1,2,\\ldots$ gives $${a}\\cdot${x}=${a * x}=1+${m}\\cdot${k}$, so $x=${x}$ (and $x\\in[1,${m - 1}]$ is unique).`,
      insight: 'Because m is prime and a is nonzero, a has an inverse modulo m; extended Euclid finds it fast.',
    });
    addMistake(task, m - a, 'Used −a mod m', `$${m - a}\\equiv-${a}$ is the additive opposite, not the multiplicative inverse. Multiplying ${a}\\cdot${m - a} gives ${(a * (m - a)) % m}, not 1.`, `Test multiples of ${a} mod ${m}.`);
    addMistake(task, a, 'Gave the multiplier', `x=${a} is the coefficient; the inverse is the number you multiply by it to reach 1 mod ${m}.`, 'Find the partner of a mod m.');
    addMistake(task, (a * a) % m, 'Squared a', `$a^2\\bmod m=${(a * a) % m}$ is not generally the inverse.`, `Solve ${a}x ≡ 1.`);
    return task;
  },
};

export const ntCrt = {
  id: 'nt-crt', ...meta('nt-modular', 'Chinese Remainder Theorem', 'challenge', 2, ['number-theory', 'crt', 'modular']),
  make(rng) {
    const [m, n] = pick(rng, [[3, 5], [3, 7], [4, 5], [5, 7], [3, 8], [5, 8]]);
    const a = randInt(rng, 1, m - 1), b = randInt(rng, 1, n - 1);
    const M = m * n;
    let x = 0;
    while (!(x % m === a && x % n === b)) x++;
    const k = (x - b) / n;
    const task = numericTask({
      generator: 'nt-crt', ...meta('nt-modular', 'Chinese Remainder Theorem', 'challenge', 2, ['number-theory', 'crt', 'modular']),
      prompt: `Find the integer $x$ with $0\\le x<${M}$ satisfying $x\\equiv${a}\\pmod{${m}}$ and $x\\equiv${b}\\pmod{${n}}$.`,
      answer: x, display: String(x), tolerance: 1e-9,
      hints: [
        `List numbers congruent to ${b} mod ${n}: ${b}, ${b + n}, ${b + 2 * n}, …`,
        `For each candidate, test whether it leaves remainder ${a} mod ${m}.`,
        `The moduli ${m} and ${n} are coprime, so the solution is unique modulo ${M}.`,
      ],
      solution: `Numbers congruent to ${b} mod ${n} are $${b}+${n}k$. Testing k=0,1,2,…: for $k=${k}$, $x=${b}+${n}\\cdot${k}=${x}$ and $${x}\\bmod${m}=${a}$. Since $\\gcd(${m},${n})=1$, CRT guarantees a unique solution mod ${M}: $x=${x}$.`,
      insight: 'CRT combines independent clock constraints into one residue modulo the product when moduli are coprime.',
    });
    addMistake(task, (a + b) % M, 'Added the residues', `Adding the residues happens to give ${(a + b) % M}, which does not satisfy both congruences in general. Solve one congruence and test the other.`, `List x ≡ ${b} (mod ${n}) and test mod ${m}.`);
    addMistake(task, b, 'Ignored the first congruence', `x=${b} satisfies mod ${n} but ${b} mod ${m}=${b % m}≠${a}.`, 'Check both congruences.');
    addMistake(task, a * n + b, 'Guessed a linear combination', `There is a unique solution mod ${M}; follow the candidate list from x≡${b} (mod ${n}).`, 'Substitute candidates.');
    return task;
  },
};

export const complexPower = {
  id: 'complex-power', ...meta('complex-euler', 'Powers of a complex number', 'core', 2, ['complex', 'powers', 'algebra']),
  make(rng) {
    let a = 0, b = 0;
    while (a === 0 && b === 0) { a = randInt(rng, -3, 3); b = randInt(rng, -3, 3); }
    const n = pick(rng, [2, 3]);
    const part = pick(rng, ['real', 'imaginary']);
    let re = 1, im = 0;
    for (let k = 0; k < n; k++) [re, im] = [re * a - im * b, re * b + im * a];
    const ans = part === 'real' ? re : im;
    // targeted formulas for common mistakes
    const wrongs = [];
    if (n === 2) {
      if (part === 'real') {
        wrongs.push({ v: a * a + b * b, label: 'Forgot i² = −1', fb: `For (a+bi)², the middle and last terms give a²−b²; you used a²+b² (as if i²=+1).`, hint: 'i² = −1 changes the sign of b².' });
        wrongs.push({ v: b * b - a * a, label: 'Reversed a²−b²', fb: `The real part is a²−b², not b²−a².`, hint: 'FOIL: (a+bi)(a+bi) = a² + 2abi + b²i² = (a²−b²)+2abi.' });
      } else {
        wrongs.push({ v: -2 * a * b, label: 'Sign error in 2ab', fb: `The imaginary part of a²+2abi+b²i² is +2ab, not −2ab.`, hint: 'FOIL gives +2abi.' });
        wrongs.push({ v: a * b, label: 'Lost the factor 2', fb: `There are two cross terms abi + bai = 2ab i.`, hint: 'Add both cross terms.' });
      }
    } else {
      if (part === 'real') {
        wrongs.push({ v: a ** 3 + 3 * a * b * b, label: 'Sign error on 3ab²', fb: `(a+bi)³ = a³ + 3a²bi − 3ab² − b³i, so the real part is a³ − 3ab² (minus sign).`, hint: 'Use i²=−1 and i³=−i.' });
        wrongs.push({ v: a ** 3, label: 'Ignored imaginary terms', fb: `Imaginary terms contribute −3ab² to the real part.`, hint: 'Expand or use polar form.' });
      } else {
        wrongs.push({ v: -3 * a * a * b + b ** 3, label: 'Flipped signs', fb: `The imaginary part is 3a²b − b³, with opposite signs.`, hint: 'i³ = −i makes the b³ term negative.' });
        wrongs.push({ v: 3 * a * b * b - a ** 3, label: 'Swapped a and b', fb: `Compute (a+bi)³ using i²=−1, i³=−i; imaginary part is 3a²b−b³.`, hint: 'Expand term by term.' });
      }
    }
    const task = numericTask({
      generator: 'complex-power', ...meta('complex-euler', 'Powers of a complex number', 'core', 2, ['complex', 'powers', 'algebra']),
      prompt: `Let $z=${a}${b >= 0 ? '+' : '-'}${Math.abs(b)}i$. Compute the ${part} part of $z^{${n}}$.`,
      answer: ans, display: String(ans), tolerance: 1e-9,
      hints: [
        n === 2 ? 'Use FOIL: $(a+bi)^2=(a^2-b^2)+2abi$.' : 'Expand $(a+bi)^3$ or multiply $z^2$ by $z$.',
        `Here $a=${a}$ and $b=${b}$; keep $i^2=-1$.`,
        `Compute and read off the ${part} coefficient.`,
      ],
      solution: n === 2
        ? `$${a}${b >= 0 ? '+' : '-'}${Math.abs(b)}i$ squared: real part $a^2-b^2=${a * a}-${b * b}=${a * a - b * b}$, imaginary part $2ab=${2 * a * b}$. So the ${part} part is ${ans}.`
        : `Cube it: $(a+bi)^3=(a^3-3ab^2)+(3a^2b-b^3)i$. Substituting $a=${a}$, $b=${b}$ gives real part $${a ** 3 - 3 * a * b * b}$ and imaginary part $${3 * a * a * b - b ** 3}$. The ${part} part is ${ans}.`,
      insight: 'Complex powers multiply modulus to the nth power and add n times the argument; rectangular expansion works for small n.',
    });
    wrongs.forEach((w) => addMistake(task, w.v, w.label, w.fb, w.hint));
    return task;
  },
};

export const complexRootsUnity = {
  id: 'complex-roots-unity', ...meta('complex-euler', 'Roots of unity', 'core', 2, ['complex', 'roots-of-unity', 'algebra']),
  make(rng) {
    const n = randInt(rng, 5, 12);
    const realRoots = n % 2 === 0 ? 2 : 1;
    const ans = n - realRoots;
    const task = numericTask({
      generator: 'complex-roots-unity', ...meta('complex-euler', 'Roots of unity', 'core', 2, ['complex', 'roots-of-unity', 'algebra']),
      prompt: `How many distinct solutions of $z^{${n}}=1$ are **not** real?`,
      answer: ans, display: String(ans), tolerance: 1e-9,
      hints: [
        `The ${n} roots are equally spaced on the unit circle: $e^{2\\pi ik/${n}}$ for $k=0,1,\\ldots,${n - 1}$.`,
        'Which roots lie on the real axis? z=1 always; z=−1 only when n is even.',
        `${n % 2 === 0 ? `Both 1 and −1 are roots (${n} is even), so subtract 2.` : `Only 1 is real (${n} is odd), so subtract 1.`}`,
      ],
      solution: `The solutions of $z^{${n}}=1$ are the ${n} equally spaced roots $e^{2\\pi ik/${n}}$. The real roots are $z=1$ always${n % 2 === 0 ? ', plus $z=-1$ because $n$ is even' : '; when $n$ is odd, $z=-1$ is not an $n$-th root'}. Hence the number of non-real roots is $${n}-${realRoots}=${ans}$.`,
      insight: 'Roots of unity form a regular n-gon on the unit circle; real roots depend on parity of n.',
    });
    addMistake(task, n, 'Counted all roots', `All ${n} roots include the real one(s); exclude the ${realRoots} real root(s).`, 'Which vertices of the regular n-gon lie on the real axis?');
    addMistake(task, n - 1, 'Assumed −1 is always a root', `−1 is an n-th root only when n is even. Here n=${n} is ${n % 2 === 0 ? 'even, so both ±1 are real (subtract 2).' : 'odd, so only 1 is real (subtract 1).'}`, 'Check (−1)^n = 1.');
    addMistake(task, (n - 1) / 2, 'Halved the count', 'All non-real roots occur in conjugate pairs, but the question asks how many roots, not pairs.', 'Count each complex root individually.');
    return task;
  },
};

export const complexModulus = {
  id: 'complex-modulus', ...meta('complex-euler', 'Modulus of a product', 'core', 1, ['complex', 'modulus', 'algebra']),
  make(rng) {
    let a = 0, b = 0, c = 0, d = 0;
    while (a === 0 && b === 0) { a = randInt(rng, -4, 4); b = randInt(rng, -4, 4); }
    while (c === 0 && d === 0) { c = randInt(rng, -4, 4); d = randInt(rng, -4, 4); }
    const z2 = a * a + b * b, w2 = c * c + d * d;
    const ans = z2 * w2;
    const task = numericTask({
      generator: 'complex-modulus', ...meta('complex-euler', 'Modulus of a product', 'core', 1, ['complex', 'modulus', 'algebra']),
      prompt: `For $z=${a}${b >= 0 ? '+' : '-'}${Math.abs(b)}i$ and $w=${c}${d >= 0 ? '+' : '-'}${Math.abs(d)}i$, find $|zw|^2$.`,
      answer: ans, display: String(ans), tolerance: 1e-9,
      hints: [
        'Use the multiplicative property of modulus: $|zw|=|z||w|$.',
        'Therefore $|zw|^2=|z|^2|w|^2=(a^2+b^2)(c^2+d^2)$.',
        `Here $|z|^2=${z2}$ and $|w|^2=${w2}$.`,
      ],
      solution: `$|zw|^2=|z|^2|w|^2=(a^2+b^2)(c^2+d^2)$. Substituting $a=${a}, b=${b}, c=${c}, d=${d}$: $(${a * a}+${b * b})(${c * c}+${d * d})=${z2}\\cdot${w2}=${ans}$.`,
      insight: 'Modulus is multiplicative — multiply lengths and rotate arguments, so squared moduli multiply too.',
    });
    addMistake(task, z2 + w2, 'Added the squared moduli', `$|zw|^2$ multiplies the squared moduli, not adds them: $|zw|^2=|z|^2|w|^2$.`, `Multiply ${z2} and ${w2}.`);
    addMistake(task, (a + b) * (c + d), 'Multiplied coordinate sums', `Modulus squared is a²+b², not (a+b)².`, `Compute a²+b²=${z2} and c²+d²=${w2}.`);
    addMistake(task, (a * c) ** 2 + (b * d) ** 2, 'Multiplied components separately', `Complex products mix real and imaginary parts; use the modulus property or multiply z and w then take modulus squared.`, 'Use |z|²|w|².');
    return task;
  },
};

export const quatRotationAngle = {
  id: 'quat-rotation-angle', ...meta('quaternion-rotation', 'Quaternion half-angle', 'core', 1, ['quaternions', 'rotation', '3d']),
  make(rng) {
    const alpha = pick(rng, [30, 45, 60, 75, 90, 120]);
    const ans = 2 * alpha;
    const task = numericTask({
      generator: 'quat-rotation-angle', ...meta('quaternion-rotation', 'Quaternion half-angle', 'core', 1, ['quaternions', 'rotation', '3d']),
      prompt: `Let $q=\\cos(${alpha}^\\circ)+\\mathbf u\\sin(${alpha}^\\circ)$ where $\\mathbf u$ is a unit axis. The map $v\\to qvq^*$ rotates 3D vectors by an angle of how many degrees?`,
      answer: ans, display: `${ans}`,
      hints: [
        'A unit quaternion is written as $\\cos(\\theta/2)+u\\sin(\\theta/2)$ for rotation angle θ.',
        `Here the quaternion angle is ${alpha}°, which equals θ/2.`,
        'Rotate by θ = 2 × (quaternion angle).',
      ],
      solution: `For a unit quaternion $q=\\cos\\alpha+u\\sin\\alpha$, the sandwich $qvq^*$ rotates vectors by $2\\alpha$ about axis $u$. With $\\alpha=${alpha}^\\circ$, the rotation angle is $2\\cdot${alpha}^\\circ=${ans}^\\circ$.`,
      insight: 'The quaternion stores half the rotation angle; q and −q represent the same rotation (double cover).',
    });
    addMistake(task, alpha, 'Forgot to double the angle', `The quaternion angle is the half-angle: rotation = 2·${alpha}°.`, 'Double α.');
    addMistake(task, 360 - ans, 'Used the complementary angle', `The rotation angle is 2α=${ans}°, not 360°−2α.`, 'Use θ = 2α directly.');
    addMistake(task, 4 * alpha, 'Quadrupled', `The formula has factor 2, not 4: rotation angle = 2α.`, 'Double once.');
    return task;
  },
};

export const laDet2x2 = {
  id: 'la-det-2x2', ...meta('la-eigen', 'Determinant of a 2×2 matrix', 'core', 1, ['linear-algebra', 'determinant', 'matrices']),
  make(rng) {
    const a = randInt(rng, -5, 5), b = randInt(rng, -5, 5), c = randInt(rng, -5, 5), d = randInt(rng, -5, 5);
    const ans = a * d - b * c;
    const task = numericTask({
      generator: 'la-det-2x2', ...meta('la-eigen', 'Determinant of a 2×2 matrix', 'core', 1, ['linear-algebra', 'determinant', 'matrices']),
      prompt: `Compute the determinant of $A=\\begin{pmatrix}${a}&${b}\\\\${c}&${d}\\end{pmatrix}$.`,
      answer: ans, display: String(ans), tolerance: 1e-9,
      hints: [
        'For $\\begin{pmatrix}a&b\\\\c&d\\end{pmatrix}$, $\\det A=ad-bc$.',
        `Here $ad=${a * d}$ and $bc=${b * c}$.`,
        'Subtract: ad − bc.',
      ],
      solution: `$\\det A=ad-bc=(${a})(${d})-(${b})(${c})=${a * d}-(${b * c})=${ans}$.`,
      insight: 'The determinant is the signed area scaling factor of the linear map; zero means the plane collapses to a line.',
    });
    addMistake(task, a * d + b * c, 'Added bc instead of subtracting', `The formula is ad−bc, not ad+bc.`, 'Subtract the off-diagonal product.');
    addMistake(task, b * c - a * d, 'Reversed the order', `You computed bc−ad, the negative of the determinant.`, 'Use ad−bc.');
    addMistake(task, a * d, 'Forgot bc', `The determinant has two terms: ad−bc.`, 'Subtract bc.');
    return task;
  },
};

export const laEigenTrace = {
  id: 'la-eigen-trace', ...meta('la-eigen', 'Eigenvalues via trace & determinant', 'challenge', 2, ['linear-algebra', 'eigenvalues', 'matrices']),
  make(rng) {
    const a = randInt(rng, -4, 4), b = randInt(rng, -4, 4), c = randInt(rng, -4, 4), d = randInt(rng, -4, 4);
    const T = a + d, D = a * d - b * c;
    const ans = T * T - 2 * D;
    const task = numericTask({
      generator: 'la-eigen-trace', ...meta('la-eigen', 'Eigenvalues via trace & determinant', 'challenge', 2, ['linear-algebra', 'eigenvalues', 'matrices']),
      prompt: `For $A=\\begin{pmatrix}${a}&${b}\\\\${c}&${d}\\end{pmatrix}$ with eigenvalues $\\lambda_1,\\lambda_2$, compute $\\lambda_1^2+\\lambda_2^2$.`,
      answer: ans, display: String(ans), tolerance: 1e-9,
      hints: [
        'Use Vieta: $\\lambda_1+\\lambda_2=\\operatorname{tr}A$ and $\\lambda_1\\lambda_2=\\det A$.',
        '$\\lambda_1^2+\\lambda_2^2=(\\lambda_1+\\lambda_2)^2-2\\lambda_1\\lambda_2$.',
        `Here trace $=${T}$ and determinant $=${D}$.`,
      ],
      solution: `The trace is $\\operatorname{tr}A=(${a})+(${d})=${T}$ and the determinant is $\\det A=${a * d}-(${b * c})=${D}$. Since $\\lambda_1+\\lambda_2=${T}$ and $\\lambda_1\\lambda_2=${D}$, we get $\\lambda_1^2+\\lambda_2^2=(\\lambda_1+\\lambda_2)^2-2\\lambda_1\\lambda_2=${T}^2-2(${D})=${ans}$.`,
      insight: 'Symmetric sums of eigenvalues are traces of powers: λ1²+λ2² = tr(A²) = (tr A)² − 2 det A.',
    });
    addMistake(task, T * T, 'Forgot −2 det A', `Squaring the sum counts 2λ1λ2; subtract 2 det A.`, 'Use (sum)²−2(product).');
    addMistake(task, T * T + 2 * D, 'Plus instead of minus 2 det', `The identity is (sum)² − 2(product), not plus.`, 'Expand (λ1+λ2)².');
    addMistake(task, D, 'Gave the determinant', `det A=${D} is λ1λ2, not the sum of squares.`, 'Use trace²−2 det.');
    return task;
  },
};

export const graphEulerCount = {
  id: 'graph-euler-count', ...meta('graphs-euler', 'Euler faces with outer face', 'core', 2, ['graphs', 'euler', 'planar']),
  make(rng) {
    const V = randInt(rng, 4, 12);
    const maxE = 3 * V - 6;
    const E = randInt(rng, V - 1, Math.max(V - 1, Math.min(maxE, V + 7)));
    const F = 2 - V + E;
    const task = numericTask({
      generator: 'graph-euler-count', ...meta('graphs-euler', 'Euler faces with outer face', 'core', 2, ['graphs', 'euler', 'planar']),
      prompt: `A connected planar graph has $V=${V}$ vertices and $E=${E}$ edges. How many faces $F$ does a planar drawing have, counting the outer face?`,
      answer: F, display: String(F), tolerance: 1e-9,
      hints: [
        'Use Euler\'s formula for a connected planar graph: $V-E+F=2$.',
        'Solve for F: $F=2-V+E$.',
        `Substitute: $2-${V}+${E}$.`,
      ],
      solution: `Euler's formula gives $V-E+F=2$, so $F=2-V+E=2-${V}+${E}=${F}$. This count includes the unbounded outer face.`,
      insight: 'For C connected components the formula becomes V−E+F=1+C; don\'t forget the outer face.',
    });
    addMistake(task, F - 1, 'Forgot the outer face', `You counted only bounded faces; add 1 for the outer face: ${F - 1}+1=${F}.`, 'Euler\'s F includes the unbounded region.');
    addMistake(task, E - V, 'Off by 2 in Euler rearrangement', `From V−E+F=2, F=E−V+2=${E}-${V}+2=${F}. You used E−V=${E - V}.`, 'Add 2 after rearranging.');
    addMistake(task, V - E + 2, 'Flipped signs', `Solve V−E+F=2 for F: F=2−V+E, not 2+V−E.`, 'Move V−E to the other side.');
    return task;
  },
};

export const geoPointPlane = {
  id: 'geo-point-plane', ...meta('geometry-pythagoras', 'Point-to-plane distance', 'core', 2, ['geometry', 'distance', 'planes']),
  make(rng) {
    const [a, b, c] = pick(rng, [[2, -1, 2], [1, 2, 2], [2, 2, -1], [-2, 1, 2]]);
    const x0 = randInt(rng, -4, 4), y0 = randInt(rng, -4, 4), z0 = randInt(rng, -4, 4);
    const k = pick(rng, [-3, -2, -1, 1, 2, 3]);
    const d = a * x0 + b * y0 + c * z0 - 3 * k; // norm of normal = 3, signed numerator = 3k
    const ans = Math.abs(k);
    const planeTex = `${a === 1 ? '' : a === -1 ? '-' : a}x${b < 0 ? ' - ' : ' + '}${Math.abs(b) === 1 ? '' : Math.abs(b)}y${c < 0 ? ' - ' : ' + '}${Math.abs(c) === 1 ? '' : Math.abs(c)}z`;
    const task = numericTask({
      generator: 'geo-point-plane', ...meta('geometry-pythagoras', 'Point-to-plane distance', 'core', 2, ['geometry', 'distance', 'planes']),
      prompt: `Find the distance from $P(${x0}, ${y0}, ${z0})$ to the plane $${planeTex}=${d}$.`,
      answer: ans, display: String(ans), tolerance: 1e-6,
      hints: [
        'Distance from $(x_0,y_0,z_0)$ to $ax+by+cz=d$ is $\\frac{|ax_0+by_0+cz_0-d|}{\\sqrt{a^2+b^2+c^2}}$.',
        `Numerator: $|(${a})(${x0})+(${b})(${y0})+(${c})(${z0})-(${d})|$.`,
        `The normal vector $(${a},${b},${c})$ has length $\\sqrt{${a * a}+${b * b}+${c * c}}=3$. Divide.`,
      ],
      solution: `The normal vector $(${a},${b},${c})$ has length $\\sqrt{${a * a}+${b * b}+${c * c}}=3$. Evaluating the left side at P gives $(${a})(${x0})+(${b})(${y0})+(${c})(${z0})=${a * x0 + b * y0 + c * z0}$, so the numerator is $|${a * x0 + b * y0 + c * z0}-(${d})|=${Math.abs(3 * k)}$. The distance is $\\frac{${Math.abs(3 * k)}}{3}=${ans}$.`,
      insight: 'Point-to-plane distance is the absolute projection of a displacement vector onto the unit normal.',
    });
    addMistake(task, Math.abs(3 * k), 'Forgot to divide by the normal length', `You computed the numerator ${Math.abs(3 * k)}; divide by $|n|=3$.`, 'Divide by √(a²+b²+c²).');
    addMistake(task, Math.abs(3 * k) / 9, 'Used |n|² instead of |n|', `The denominator is $\\sqrt{a^2+b^2+c^2}=3$, not $a^2+b^2+c^2=9$.`, 'Take the square root of the sum of squares.');
    addMistake(task, k, 'Sign dropped/added', `Distance is nonnegative: use the absolute value of the numerator.`, 'Take |...|.');
    return task;
  },
};

export const MIXED = [
  ntPowerCycle, ntModInverse, ntCrt, complexPower, complexRootsUnity, complexModulus,
  quatRotationAngle, laDet2x2, laEigenTrace, graphEulerCount, geoPointPlane,
];
