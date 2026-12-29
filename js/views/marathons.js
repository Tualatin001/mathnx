/**
 * Marathon Arena — streamlined five-minute algorithm blitzes.
 *
 * Flow: answer fields are bound in layout order to QWERTY keys (Q, W, E, …;
 * digit row aliases 1, 2, 3, …) and empty cells count as 0. Auto-check waits
 * while the typed text is still a plausible prefix of the answer, then fires
 * once it is correct or the initial symbols are already wrong. A miss pauses
 * auto-check so the student edits and presses Enter; a miss shows a vivid hint
 * without skipping the task, and the second miss reveals the worked solution. The side panel is an interactive
 * playbook (Example · Formulas · Algorithm · Refs) paged with PageUp/PageDown.
 * All task generation, grading and summaries are handled by the Rust backend.
 */
import { apiPost, ApiUnavailableError, backendHintHTML } from '../api.js';
import { enterFocus, leaveFocus } from '../focus.js';
import { loadSession, saveSession, clearSession } from '../quiz/session-store.js';
import { icon } from '../icons.js';
import { esc, toast, openModal, closeModal, isModalOpen } from '../ui.js';
import {
  BLITZ_META, BLITZ_MODE_IDS, getBlitzData, saveBlitzRun, formatDurationLabel,
} from '../arena-store.js';
import {
  FIELD_KEYS, fieldKeyFor, fieldKeyLabel, fieldIndexForKey,
  multiAutoState, expectedFromPrefixes, normalizeNumericText,
} from '../quiz/answer-guide.js';

export const DURATIONS = [
  { secs: 180, label: '3:00', name: 'Sprint' },
  { secs: 300, label: '5:00', name: 'Blitz' },
  { secs: 600, label: '10:00', name: 'Long haul' },
];

const TIER_NAMES = ['Foundation', 'Flow', 'Overdrive'];
const TIER_STEPS = [1, 2, 3];
const AUTO_CHECK_MS = 600;
const COMPLETE_NUMBER = /^[+-]?(\d+(\.\d*)?|\.\d+)(\/[+-]?\d+(\.\d*)?)?$/;

// ===========================================================================
// Playbook content (example · formulas · algorithm · references)
// ===========================================================================
const PLAYBOOK = {
  gauss: [
    { label: 'Example', html: `
      <div class="pb-k">Solve by elimination</div>
      <div class="pb-formula">2x + 3y = 12<br>x − y = 1</div>
      <ol class="pb-steps">
        <li>From R₂: <b>x = y + 1</b>.</li>
        <li>Substitute into R₁: 2(y + 1) + 3y = 12 → 5y = 10 → <b>y = 2</b>.</li>
        <li>Back-substitute: <b>x = 3</b>. Check: 2·3 + 3·2 = 12 ✓</li>
      </ol>
      <div class="pb-note">Pivot of ±1? Use it — no fractions needed.</div>
    ` },
    { label: 'Formulas', html: `
      <div class="pb-formula">Rᵢ ← Rᵢ − c·Rⱼ &nbsp;(solution set unchanged)</div>
      <div class="pb-formula">Rᵢ ↔ Rⱼ &nbsp;(row swap, det changes sign)</div>
      <div class="pb-formula">Rᵢ ← k·Rᵢ &nbsp;(k ≠ 0)</div>
      <p><b>2×2 shortcut.</b> For ax + by = e, cx + dy = f with Δ = ad − bc ≠ 0:</p>
      <div class="pb-formula">x = (ed − bf)/Δ &nbsp;&nbsp; y = (af − ec)/Δ</div>
      <p><b>Rank rule.</b> A consistent n×n system is unique ⇔ det A ≠ 0. Fewer pivots than unknowns ⇒ at least one free variable.</p>
    ` },
    { label: 'Algorithm', html: `
      <ol class="pb-steps">
        <li><b>Scan for a ±1 pivot</b> in column x. Swap its row to the top if needed.</li>
        <li><b>Clear below:</b> Rⱼ ← Rⱼ − (aⱼ₁/a₁₁)·R₁ for each lower row.</li>
        <li><b>Repeat</b> on the remaining 2×2 block for y, then z.</li>
        <li><b>Back-substitute</b> from the last equation upward.</li>
        <li><b>Check</b> in the original first or second row (one line, 3 seconds).</li>
      </ol>
    ` },
    { label: 'Refs', html: `
      <div class="pb-ref"><b>Gaussian elimination</b> — the standard row-reduction algorithm; named after Carl Friedrich Gauss (though known earlier in China).</div>
      <div class="pb-ref"><b>Gauss–Jordan / RREF</b> — continue clearing <i>above</i> pivots to read solutions directly.</div>
      <div class="pb-ref"><b>Partial pivoting</b> — in numerical work, swap in the largest-magnitude pivot to reduce round-off error.</div>
      <div class="pb-ref">Gilbert Strang, <i>Introduction to Linear Algebra</i>, Ch. 1–2; David Lay, <i>Linear Algebra and Its Applications</i>, Ch. 1.</div>
    ` },
  ],
  det: [
    { label: 'Example', html: `
      <div class="pb-k">Expand along a sparse row</div>
      <div class="pb-formula">| 2 &nbsp;1 &nbsp;0 ; 1 &nbsp;3 &nbsp;1 ; 0 &nbsp;1 &nbsp;2 |</div>
      <ol class="pb-steps">
        <li>Row 1 has a zero: det = 2·(3·2 − 1·1) − 1·(1·2 − 1·0) + 0</li>
        <li>= 2·5 − 1·2 = <b>8</b>.</li>
      </ol>
      <div class="pb-note">Cofactor sign board: + − + / − + − / + − +</div>
    ` },
    { label: 'Formulas', html: `
      <div class="pb-formula">2×2: &nbsp;|a b; c d| = ad − bc</div>
      <div class="pb-formula">3×3: &nbsp;a(ei − fh) − b(di − fg) + c(dh − eg)</div>
      <div class="pb-formula">det(AB) = det A · det B &nbsp;&nbsp; det(A⁻¹) = 1/det A</div>
      <div class="pb-formula">det(kA) = kⁿ det A &nbsp;&nbsp; det(Aᵀ) = det A</div>
      <p>Row swap flips the sign; adding a multiple of one row to another leaves det unchanged; scaling a row by k scales det by k. Triangular ⇒ product of diagonal entries.</p>
    ` },
    { label: 'Algorithm', html: `
      <ol class="pb-steps">
        <li><b>Hunt for zeros</b> in a row or column — each zero removes a cofactor.</li>
        <li>Optionally create zeros with row operations, <b>counting swaps</b>.</li>
        <li><b>Expand</b> along that line using the checkerboard signs.</li>
        <li>For sparse 4×4, reduce to three 3×3 determinants (or two if two zeros).</li>
        <li><b>Sanity check:</b> parity of row swaps and sign of each product.</li>
      </ol>
    ` },
    { label: 'Refs', html: `
      <div class="pb-ref"><b>Leibniz formula</b> — det A = Σ sign(σ) ∏ aᵢ,σ(i) over all permutations.</div>
      <div class="pb-ref"><b>Laplace expansion</b> — cofactor expansion along any row or column.</div>
      <div class="pb-ref"><b>Bareiss algorithm</b> — fraction-free Gaussian elimination (used by this app's Rust engine).</div>
      <div class="pb-ref"><b>Cramer's rule</b> — solve linear systems with ratios of determinants; also the Vandermonde determinant.</div>
    ` },
  ],
  products: [
    { label: 'Example', html: `
      <div class="pb-k">Three products, one habit: row × column</div>
      <div class="pb-formula">(2, −1, 3) · (1, 4, −2) = 2 − 4 − 6 = <b>−8</b></div>
      <div class="pb-formula">[1 2; 3 4]·[2 0; −1 1] = [0 2; 2 4]</div>
      <div class="pb-formula">(1, 2, 3) × (4, 5, 6) = (−3, 6, −3)</div>
      <div class="pb-note">Row i of A dotted with column j of B gives entry cᵢⱼ.</div>
    ` },
    { label: 'Formulas', html: `
      <div class="pb-formula">u · v = u₁v₁ + u₂v₂ + u₃v₃ = |u||v| cos θ</div>
      <div class="pb-formula">u × v = (u₂v₃ − u₃v₂, &nbsp;u₃v₁ − u₁v₃, &nbsp;u₁v₂ − u₂v₁)</div>
      <div class="pb-formula">(Av)ᵢ = Σⱼ aᵢⱼ vⱼ &nbsp;&nbsp; (AB)ᵢⱼ = Σₖ aᵢₖ bₖⱼ</div>
      <p>k·(x, y, z) = (kx, ky, kz). Cross product is anti-commutative: <b>v × u = −(u × v)</b>; u × v is orthogonal to both.</p>
    ` },
    { label: 'Algorithm', html: `
      <ol class="pb-steps">
        <li><b>Identify dimensions first.</b> (m×k)(k×n) → m×n; inner sizes must match.</li>
        <li><b>Row × column:</b> sweep A's row across B's columns, accumulating products.</li>
        <li><b>Cross product:</b> write i, j, k, repeat the first two columns, then use the zig-zag diagonals — or the three-component formula.</li>
        <li><b>Sign sweep:</b> re-check every minus before submitting.</li>
      </ol>
    ` },
    { label: 'Refs', html: `
      <div class="pb-ref"><b>Inner product spaces</b> — dot products generalise to any dimension; Cauchy–Schwarz bounds |u·v| ≤ |u||v|.</div>
      <div class="pb-ref"><b>Matrix multiplication</b> — composition of linear maps; associative but not commutative.</div>
      <div class="pb-ref"><b>Cross product</b> — a 3D Lie-algebra product tied to quaternions: pure quaternions multiply as u×v − u·v.</div>
      <div class="pb-ref">Strang, Ch. 1–4; 3Blue1Brown, <i>Essence of Linear Algebra</i> (matrix multiplication as composition).</div>
    ` },
  ],
  gauntlet: [
    { label: 'Example', html: `
      <div class="pb-k">Mixed-mode openers</div>
      <div class="pb-formula">106 mod 7: 7·15 = 105 → <b>1</b></div>
      <div class="pb-formula">gcd(84, 36): 84 mod 36 = 12, 36 mod 12 = 0 → <b>12</b></div>
      <div class="pb-formula">28 × 5 = 140 &nbsp;·&nbsp; 20% of 65 = 13</div>
      <div class="pb-formula">det[3 −1; 7 −3] = −9 + 7 = <b>−2</b></div>
      <div class="pb-note">Every miss is a hint, not a skip. Use it, then finish the task.</div>
    ` },
    { label: 'Formulas', html: `
      <div class="pb-formula">a = qm + r, 0 ≤ r &lt; m &nbsp;→&nbsp; a mod m = r</div>
      <div class="pb-formula">gcd(a, b) = gcd(b, a mod b)</div>
      <div class="pb-formula">p% of n = (p/100)·n &nbsp;·&nbsp; 10% = ÷10, 20% = 2×10%, 25% = ¼</div>
      <div class="pb-formula">det[ad−bc] · u·v · row×column &nbsp;(the blitz staples)</div>
    ` },
    { label: 'Algorithm', html: `
      <ol class="pb-steps">
        <li><b>Name the operation</b> before touching the keys: remainder, gcd, percent, dot, determinant, system, product?</li>
        <li><b>Estimate</b> the size/sign in one second.</li>
        <li><b>Execute the shortest route</b> (split tens/ones, Euclid, sparse expansion).</li>
        <li><b>Auto-check fires</b> when complete on the first try — after a miss, edit and press Enter.</li>
      </ol>
    ` },
    { label: 'Refs', html: `
      <div class="pb-ref"><b>Operative thinking</b> — selecting and executing the right procedure under time pressure; the core skill of mathematical fluency.</div>
      <div class="pb-ref"><b>Euclid's Elements</b> (c. 300 BCE) — gcd algorithm and geometric algebra.</div>
      <div class="pb-ref"><b>Deliberate practice</b> — Ericsson's research on expert performance: short, focused, feedback-rich reps.</div>
      <div class="pb-ref">Pair this gauntlet with the Number Theory trainer and Exam Hall for transfer.</div>
    ` },
  ],
  trig: [
    { label: 'Example', html: `
      <div class="pb-k">Identity and equation in one breath</div>
      <div class="pb-formula">cos 2θ + 2 sin²θ = (1 − 2 sin²θ) + 2 sin²θ = 1</div>
      <div class="pb-formula">2 sin θ = 1 → sin θ = 1/2 → θ = 30°, 150°</div>
      <ol class="pb-steps">
        <li>Spot the identity: double-angle, Pythagorean or reciprocal pair.</li>
        <li>For equations, isolate the trig function and take the reference angle (here 30°).</li>
        <li>Place it in the quadrants where the sign fits, and count only angles in the interval.</li>
      </ol>
      <div class="pb-note">sin positive → QI & QII; cos positive → QI & QIV; tan positive → QI & QIII.</div>
    ` },
    { label: 'Formulas', html: `
      <div class="pb-formula">sin²θ + cos²θ = 1 &nbsp;·&nbsp; 1 + tan²θ = sec²θ &nbsp;·&nbsp; sec²θ − tan²θ = 1</div>
      <div class="pb-formula">tan θ = sin θ / cos θ &nbsp;·&nbsp; cot θ = 1/tan θ &nbsp;·&nbsp; csc θ = 1/sin θ</div>
      <div class="pb-formula">sin(α ± β) = sin α cos β ± cos α sin β</div>
      <div class="pb-formula">cos(α ± β) = cos α cos β ∓ sin α sin β</div>
      <div class="pb-formula">sin 2θ = 2 sin θ cos θ &nbsp;·&nbsp; cos 2θ = 1 − 2 sin²θ = 2 cos²θ − 1</div>
      <p><b>Wave y = A sin(B(x − C)) + D.</b> Amplitude |A| · period 360°/B (degrees) or 2π/B (radians) · max D + |A| · min D − |A|.</p>
      <p><b>Exact values:</b> sin 30° = 1/2, sin 45° = cos 45° = √2/2, sin 60° = cos 30° = √3/2, cos 60° = 1/2, tan 45° = 1, tan 60° = √3.</p>
    ` },
    { label: 'Algorithm', html: `
      <ol class="pb-steps">
        <li><b>Identity?</b> Convert everything to sin/cos, or match a Pythagorean / double-angle pattern.</li>
        <li><b>Equation?</b> Isolate the trig function. If the argument is 2θ, let u = 2θ and widen the interval: 0° ≤ u &lt; 720°.</li>
        <li><b>Reference angle</b> from the positive value; then ASTC decides the quadrants.</li>
        <li><b>Count</b> solutions inside the half-open interval — 360° itself is excluded; out-of-range like sin θ = 2 gives 0.</li>
        <li><b>Application?</b> Draw the triangle or wave: SOH-CAH-TOA, or read |A|, period and centre line.</li>
      </ol>
    ` },
    { label: 'Refs', html: `
      <div class="pb-ref"><b>Unit circle.</b> (cos θ, sin θ) traces the circle of radius 1; tangent is the slope of the radius line.</div>
      <div class="pb-ref"><b>ASTC rule.</b> All · Sine · Tangent · Cosine positive in quadrants I · II · III · IV.</div>
      <div class="pb-ref"><b>Euler’s formula.</b> e<sup>iθ</sup> = cos θ + i sin θ — open Complex Lab to see the bridge.</div>
      <div class="pb-ref">OpenStax <i>Algebra and Trigonometry</i>, ch. 7–8; Khan Academy “Trigonometric equations and identities”.</div>
    ` },
  ],
  complex: [
    { label: 'Example', html: `
      <div class="pb-k">Product and quotient</div>
      <div class="pb-formula">(2 + 3i)(1 − 4i) = 2 − 8i + 3i − 12i² = 14 − 5i</div>
      <div class="pb-formula">(5 + 10i) ÷ (2 + i) = (5 + 10i)(2 − i)/5 = (20 + 15i)/5 = 4 + 3i</div>
      <div class="pb-formula">|3 − 4i| = √(9 + 16) = 5</div>
      <ol class="pb-steps">
        <li>FOIL and replace i² by −1.</li>
        <li>For division, multiply top and bottom by the conjugate of the denominator.</li>
        <li>The denominator becomes a real number: c² + d².</li>
      </ol>
      <div class="pb-note">Fields are Re and Im — type integers or fractions like 7/5.</div>
    ` },
    { label: 'Formulas', html: `
      <div class="pb-formula">z = a + bi, &nbsp; z̄ = a − bi, &nbsp; |z| = √(a² + b²), &nbsp; z·z̄ = |z|²</div>
      <div class="pb-formula">(a + bi)(c + di) = (ac − bd) + (ad + bc)i</div>
      <div class="pb-formula">(a + bi)/(c + di) = [(ac + bd) + (bc − ad)i] / (c² + d²)</div>
      <div class="pb-formula">(a + bi)² = (a² − b²) + 2ab·i</div>
      <div class="pb-formula">z = r(cos θ + i sin θ) = r e<sup>iθ</sup> &nbsp;·&nbsp; z·w: multiply r, add θ &nbsp;·&nbsp; z/w: divide r, subtract θ</div>
      <div class="pb-formula">De Moivre: (r e<sup>iθ</sup>)ⁿ = rⁿ e<sup>inθ</sup></div>
      <p><b>Powers of i:</b> i¹ = i, i² = −1, i³ = −i, i⁴ = 1 — reduce the exponent mod 4.</p>
    ` },
    { label: 'Algorithm', html: `
      <ol class="pb-steps">
        <li><b>Multiply:</b> FOIL four terms, change i² to −1, collect real and imaginary parts.</li>
        <li><b>Divide:</b> write the conjugate of the bottom; multiply both parts; set the real denominator c² + d².</li>
        <li><b>Modulus:</b> square both components, add, take the root — watch for 3–4–5, 6–8–10, 5–12–13 and 8–15–17.</li>
        <li><b>Powers:</b> replace iⁿ by its residue mod 4; square with (a² − b²) + 2ab·i.</li>
        <li><b>Sanity check:</b> multiply your quotient by the divisor — you should recover the numerator.</li>
      </ol>
    ` },
    { label: 'Refs', html: `
      <div class="pb-ref"><b>Argand plane.</b> z = a + bi is the point (a, b); multiplication rotates by arg z and scales by |z|.</div>
      <div class="pb-ref"><b>Euler & De Moivre.</b> e<sup>iθ</sup> = cos θ + i sin θ turns multiplication into adding angles.</div>
      <div class="pb-ref"><b>Fundamental theorem of algebra.</b> Every degree-n polynomial has n complex roots, counted with multiplicity.</div>
      <div class="pb-ref"><b>Beautiful fact.</b> i<sup>i</sup> = e<sup>−π/2</sup> is real — the principal value is about 0.2079.</div>
      <div class="pb-ref">Open <b>Complex Lab</b> for the live Argand plane, function maps and formulas.</div>
    ` },
  ],
  quaternion: [
    { label: 'Example', html: `
      <div class="pb-k">Hamilton product and a 90° rotation</div>
      <div class="pb-formula">q = 1 + 2i + 3j + 4k, &nbsp; r = 5 + 6i + 7j + 8k</div>
      <div class="pb-formula">q·r = −60 + 12i + 30j + 24k</div>
      <div class="pb-formula">q = cos 45° + k sin 45° → 90° about z: &nbsp; i → j, &nbsp; j → −i</div>
      <ol class="pb-steps">
        <li>Expand all 16 products with i² = j² = k² = ijk = −1.</li>
        <li>ij = k, ji = −k, jk = i, kj = −i, ki = j, ik = −j.</li>
        <li>Collect real, i, j and k coefficients.</li>
        <li>For rotation: read θ = 2·atan2(|v|, w) and axis u = v/|v| from the unit quaternion.</li>
      </ol>
      <div class="pb-note">Order matters: q·r ≠ r·q in general!</div>
    ` },
    { label: 'Formulas', html: `
      <div class="pb-formula">q = a + bi + cj + dk &nbsp;·&nbsp; i² = j² = k² = ijk = −1</div>
      <div class="pb-formula">q·r = (a₁a₂ − b₁b₂ − c₁c₂ − d₁d₂)<br>+ (a₁b₂ + b₁a₂ + c₁d₂ − d₁c₂)i<br>+ (a₁c₂ − b₁d₂ + c₁a₂ + d₁b₂)j<br>+ (a₁d₂ + b₁c₂ − c₁b₂ + d₁a₂)k</div>
      <div class="pb-formula">q* = a − bi − cj − dk &nbsp;·&nbsp; |q| = √(a² + b² + c² + d²) &nbsp;·&nbsp; q⁻¹ = q*/|q|²</div>
      <div class="pb-formula">Rotation: q = cos(θ/2) + u sin(θ/2), &nbsp; v′ = q v q*</div>
      <p><b>Use-cases:</b> 3D graphics & game engines (no gimbal lock), robotics and drone attitude, spacecraft guidance (Apollo), GPS/INS, computer vision and molecular geometry.</p>
    ` },
    { label: 'Algorithm', html: `
      <ol class="pb-steps">
        <li><b>Add / subtract:</b> combine the 1, i, j, k slots independently.</li>
        <li><b>Multiply:</b> write q = (a, v) and r = (e, w). Then q·r = (ae − v·w, a w + e v + v × w) — scalar part, then vector part.</li>
        <li><b>Rotation:</b> θ from the half-angle, axis = vector part direction. Rotate by the right-hand rule; a pure vector is a quaternion with real part 0.</li>
        <li><b>Check:</b> |q·r| = |q|·|r|; for unit q, q⁻¹ = q* and q v q* has the same length as v.</li>
      </ol>
    ` },
    { label: 'Refs', html: `
      <div class="pb-ref"><b>Hamilton (1843).</b> Carved i² = j² = k² = ijk = −1 into Brougham Bridge in Dublin. Quaternions form a 4-dimensional division algebra over ℝ.</div>
      <div class="pb-ref"><b>n-dimensional complex?</b> ℂ lives inside ℍ: a + bi = a + b·i. Hamilton tried to build a 3D number system and found he needed four coordinates. Beyond ℍ sit the octonions 𝕆 (8D, non-associative). Frobenius: the only finite-dimensional real division algebras are ℝ, ℂ and ℍ.</div>
      <div class="pb-ref"><b>Double cover.</b> Unit quaternions are the 3-sphere S³ and cover 3D rotations two-to-one: q and −q are the same rotation. A 360° turn gives −1 — Dirac’s belt trick / spin-½.</div>
      <div class="pb-ref"><b>Beautiful facts.</b> Unit quaternions form a group under multiplication; the commutator subgroup is the whole group (not solvable); S³ → SO(3) is the Hopf fibration with circle fibres.</div>
      <div class="pb-ref">Open <b>Quaternion Lab</b> for the live rotation stage and algebra table.</div>
    ` },
  ],
  geometry: [
    { label: 'Example', html: `
      <div class="pb-k">Section formula and triangle centres</div>
      <div class="pb-formula">A(1, 2), B(7, 5), AP : PB = 2 : 1<br>P = (1·A + 2·B)/3 = (15/3, 12/3) = (5, 4)</div>
      <div class="pb-formula">A(0,0), B(6,0), C(0,8): O(3,4), H(0,0), I(2,2), G(2, 8/3), r = 2, R = 5</div>
      <ol class="pb-steps">
        <li>AP : PB = m : n weights the far endpoint by m: P = (nA + mB)/(m+n).</li>
        <li>Centroid = average of the vertices.</li>
        <li>Right triangle: circumcentre O = midpoint of the hypotenuse, orthocentre H = right-angle vertex, inradius r = (a + b − c)/2.</li>
      </ol>
      <div class="pb-note">Euler line: O, G, H are collinear and OG : GH = 1 : 2.</div>
    ` },
    { label: 'Formulas', html: `
      <div class="pb-formula">Section: P = (nA + mB)/(m+n) for AP : PB = m : n &nbsp;·&nbsp; midpoint = (A + B)/2</div>
      <div class="pb-formula">Centroid G = (A + B + C)/3 &nbsp;·&nbsp; Incenter I = (aA + bB + cC)/(a + b + c)</div>
      <div class="pb-formula">Inradius r = Area/s (s = semiperimeter) &nbsp;·&nbsp; Circumradius R = abc/(4·Area)</div>
      <div class="pb-formula">Right triangle: r = (leg₁ + leg₂ − hyp)/2, R = hyp/2, Area = ½·leg₁·leg₂</div>
      <div class="pb-formula">Angle bisector from A: BD/DC = AB/AC &nbsp;·&nbsp; Euler line: H = A + B + C − 2O, OG : GH = 1 : 2</div>
      <div class="pb-formula">Distance: √(Δx² + Δy²) &nbsp;·&nbsp; Plane ax + by + cz = d: dist(origin) = |d|/√(a² + b² + c²)</div>
      <p><b>Conics.</b> Circle: (x − h)² + (y − k)² = r². Ellipse x²/a² + y²/b² = 1 (a &gt; b): c² = a² − b², foci (±c, 0), e = c/a. Parabola y² = 4px: focus (p, 0), directrix x = −p.</p>
    ` },
    { label: 'Algorithm', html: `
      <ol class="pb-steps">
        <li><b>Divide a segment:</b> cross-weight endpoints by n and m; add and divide by m + n.</li>
        <li><b>Triangle centres:</b> draw it; O from perpendicular bisectors (or hypotenuse midpoint for right triangles), H = A + B + C − 2O, G = average, I = side-length weighted average.</li>
        <li><b>Curve?</b> Complete the square, read centre and radius; for an ellipse read a², b², compute c² = a² − b².</li>
        <li><b>Plane?</b> Read normal n = (a, b, c); unit normal n/|n|; distance = |d|/|n|; foot of perpendicular from origin = d·n/|n|².</li>
      </ol>
    ` },
    { label: 'Refs', html: `
      <div class="pb-ref"><b>Euclid’s Elements</b> (c. 300 BCE) — angle bisectors, incentre, circumcircle, similar triangles.</div>
      <div class="pb-ref"><b>Euler line (1765)</b> — circumcentre, centroid and orthocentre always collinear, with OG : GH = 1 : 2.</div>
      <div class="pb-ref"><b>Nine-point circle & Feuerbach</b> — midpoints, feet of altitudes and midpoints from H to vertices lie on one circle through O, G, H midpoints; tangent to incircle and excircles.</div>
      <div class="pb-ref"><b>Apollonius & conics</b> — circle as distance locus; ellipse as sum of focal distances = 2a; parabola as equal focus/directrix distances.</div>
      <div class="pb-ref">Open <b>Geometry Lab</b> to drag triangles and switch centre layers live.</div>
    ` },
  ],
  graphs: [
    { label: 'Example', html: `
      <div class="pb-k">Euler’s formula on a cube</div>
      <div class="pb-formula">V = 8, &nbsp; E = 12, &nbsp; F = 6 &nbsp;→&nbsp; 8 − 12 + 6 = 2</div>
      <div class="pb-formula">Tree: V − (V − 1) + 1 = 2</div>
      <div class="pb-formula">Triangulation: E = 3V − 6, &nbsp; F = 2V − 4</div>
      <ol class="pb-steps">
        <li>Count vertices V and edges E.</li>
        <li>Count bounded regions and add 1 for the outer face → F.</li>
        <li>Check V − E + F = 2.</li>
      </ol>
      <div class="pb-note">Faces count the unbounded outside region too!</div>
    ` },
    { label: 'Formulas', html: `
      <div class="pb-formula">Connected planar graph: &nbsp;V − E + F = 2</div>
      <div class="pb-formula">With C connected components: &nbsp;V − E + F = 1 + C</div>
      <div class="pb-formula">Triangulation (all faces triangles): E = 3V − 6, F = 2V − 4</div>
      <div class="pb-formula">Simple planar graph (V ≥ 3): E ≤ 3V − 6 &nbsp;·&nbsp; bipartite: E ≤ 2V − 4</div>
      <div class="pb-formula">Dual graph: V* = F, E* = E, F* = V</div>
      <p><b>Platonic solids:</b> tetrahedron (4, 6, 4) · cube (8, 12, 6) · octahedron (6, 12, 8) · dodecahedron (20, 30, 12) · icosahedron (12, 30, 20).</p>
    ` },
    { label: 'Algorithm', html: `
      <ol class="pb-steps">
        <li><b>Missing face?</b> F = E − V + 2.</li>
        <li><b>Missing edge?</b> E = V + F − 2.</li>
        <li><b>Missing vertex?</b> V = E − F + 2.</li>
        <li><b>Tree?</b> E = V − 1 and F = 1.</li>
        <li><b>Triangulation?</b> E = 3V − 6 (derived from 3F = 2E plus Euler).</li>
        <li><b>Platonic solid?</b> Substitute the known two counts — every one is a connected planar graph.</li>
      </ol>
    ` },
    { label: 'Refs', html: `
      <div class="pb-ref"><b>Euler (1750/1758).</b> For a convex polyhedron V − E + F = 2; Cauchy turned it into a rigorous proof for polyhedra.</div>
      <div class="pb-ref"><b>Planarity.</b> Kuratowski’s theorem: a graph is planar iff it has no subdivision of K₅ or K₃,₃. Wagner’s theorem uses contractions instead.</div>
      <div class="pb-ref"><b>Duality & Steinitz.</b> Dual graphs swap vertices and faces; Steinitz: 3-connected planar graphs are exactly the graphs of convex polyhedra. The four-colour theorem colours every planar map with 4 colours.</div>
      <div class="pb-ref">Open <b>Graph Lab</b> to drag planar graphs, light up faces, see the dual and test V − E + F = 2 live.</div>
    ` },
  ],
};

// ===========================================================================
// Formatting helpers
// ===========================================================================
function fmtInt(n) {
  if (!Number.isFinite(Number(n))) return '?';
  const v = Number(n);
  return v < 0 ? `−${Math.abs(v)}` : String(v);
}
function fmtPct(v, digits = 0) {
  if (!Number.isFinite(v)) return '—';
  return `${Number(Number(v).toFixed(digits))}%`;
}
function fmtExpected(expected) {
  if (!expected || !expected.length) return '—';
  return expected.map(fmtInt).join(', ');
}
function timeAgo(iso) {
  const t = new Date(iso).getTime();
  if (!Number.isFinite(t)) return '';
  const diff = Math.max(0, Date.now() - t);
  const mins = Math.floor(diff / 60000);
  if (mins < 1) return 'just now';
  if (mins < 60) return `${mins}m ago`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.floor(hours / 24);
  if (days < 7) return `${days}d ago`;
  return new Date(t).toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
}
function loadPreferredDuration() {
  const saved = Number(localStorage.getItem('lattice.arena.duration'));
  return DURATIONS.some((d) => d.secs === saved) ? saved : 300;
}
function isCompleteNumber(raw) {
  const t = raw.trim();
  if (!t || !COMPLETE_NUMBER.test(t)) return false;
  if (t.includes('/')) {
    const den = t.split('/')[1];
    if (!den || /^[+-]?0*(\.0*)?$/.test(den)) return false;
  }
  return true;
}

// ===========================================================================
// Task rendering
// ===========================================================================
function matrixHTML(matrix, kind = 'square') {
  const cols = matrix[0]?.length || 0;
  const cls = kind === 'bars' ? 'is-bars' : kind === 'paren' ? 'is-paren' : 'is-square';
  return `<span class="tmat ${cls}"><span class="tmat-bracket left"></span><span class="tmat-grid" style="grid-template-columns:repeat(${cols},auto)">${matrix.flat().map((v) => `<span>${fmtInt(v)}</span>`).join('')}</span><span class="tmat-bracket right"></span></span>`;
}
function vectorColumnHTML(v) {
  return `<span class="tmat is-square tvec"><span class="tmat-bracket left"></span><span class="tmat-grid" style="grid-template-columns:auto">${(v || []).map((x) => `<span>${fmtInt(x)}</span>`).join('')}</span><span class="tmat-bracket right"></span></span>`;
}
function vectorRowHTML(v) {
  return `<span class="trow">(${v.map(fmtInt).join(', ')})</span>`;
}
function tokenTrayHTML(task) {
  const tokens = task?.data?.tokens;
  if (!Array.isArray(tokens) || !tokens.length) return '';
  return `<div class="ans-token-tray" data-token-tray aria-label="Drag a value into an answer cell">
    <span class="ans-token-label">Drag or tap a value</span>
    <div class="ans-tokens">${tokens.map((tok) => {
      const v = String(tok);
      const shown = v.replace(/^-/, '−').replace(/\//g, '/');
      return `<button type="button" class="ans-token" draggable="true" data-token="${esc(v)}" title="Drag to a cell or click to fill">${esc(shown)}</button>`;
    }).join('')}</div>
  </div>`;
}
function systemRowsHTML(task) {
  const vars = task.answer_shape.labels || ['x', 'y'];
  return task.data.matrix.map((row, ri) => {
    let lhs = '';
    row.forEach((coef, ci) => {
      if (coef === 0) return;
      const abs = Math.abs(coef);
      const term = abs === 1 ? vars[ci] : `${abs}${vars[ci]}`;
      if (!lhs) lhs = (coef < 0 ? '−' : '') + term;
      else lhs += (coef < 0 ? ' − ' : ' + ') + term;
    });
    if (!lhs) lhs = '0';
    return `<div class="sys-row is-draggable" draggable="true" data-row-index="${ri}" title="Drag to reorder rows for elimination"><span class="sys-lhs">${lhs}</span><span class="sys-eq">=</span><span class="sys-rhs">${fmtInt(task.data.rhs[ri])}</span></div>`;
  }).join('');
}
function quatText(q) {
  const names = ['', 'i', 'j', 'k'];
  let out = '';
  (q || []).forEach((c, i) => {
    if (!c) return;
    const abs = Math.abs(c);
    const body = i === 0 ? String(abs) : abs === 1 ? names[i] : `${abs}${names[i]}`;
    if (!out) out = (c < 0 ? '−' : '') + body;
    else out += (c < 0 ? ' − ' : ' + ') + body;
  });
  return out || '0';
}
function taskDisplayHTML(task) {
  const d = task.data || {};
  switch (task.kind) {
    case 'system2': case 'system3':
      return `<div class="sys-display">${systemRowsHTML(task)}</div>`;
    case 'det2': case 'det3': case 'det4':
      return `<div class="expr-line"><span class="expr-prefix">det</span>${matrixHTML(d.matrix, 'bars')}</div>`;
    case 'scalar_vec':
      return `<div class="expr-line expr-vector-op"><span class="expr-num">${fmtInt(d.scalar)}</span><span class="expr-op">·</span>${vectorColumnHTML(d.vector)}</div>`;
    case 'dot':
      return `<div class="expr-line expr-vector-op">${vectorColumnHTML(d.u)}<span class="expr-op">·</span>${vectorColumnHTML(d.v)}</div>`;
    case 'cross':
      return `<div class="expr-line expr-vector-op">${vectorColumnHTML(d.u)}<span class="expr-op">×</span>${vectorColumnHTML(d.v)}</div>`;
    case 'vec_add':
      return `<div class="expr-line expr-vector-op">${vectorColumnHTML(d.u)}<span class="expr-op">+</span>${vectorColumnHTML(d.v)}</div>`;
    case 'vec_sub':
      return `<div class="expr-line expr-vector-op">${vectorColumnHTML(d.u)}<span class="expr-op">−</span>${vectorColumnHTML(d.v)}</div>`;
    case 'matvec':
      return `<div class="expr-line expr-vector-op">${matrixHTML(d.matrix)}<span class="expr-op">·</span>${vectorColumnHTML(d.vector)}</div>`;
    case 'matmul':
      return `<div class="expr-line">${matrixHTML(d.a)}<span class="expr-op">·</span>${matrixHTML(d.b)}</div>`;
    case 'arithmetic':
      return `<div class="expr-big">${esc(d.text || `${d.a} ${d.op} ${d.b}`)}</div>`;
    case 'mod':
      return `<div class="expr-big">${fmtInt(d.a)} <span class="expr-small-word">mod</span> ${fmtInt(d.m)}</div>`;
    case 'gcd':
      return `<div class="expr-big"><span class="expr-small-word">gcd</span>(${fmtInt(d.a)}, ${fmtInt(d.b)})</div>`;
    case 'percent':
      return `<div class="expr-big">${fmtInt(d.p)}% <span class="expr-small-word">of</span> ${fmtInt(d.n)}</div>`;
    case 'quat_add': case 'quat_mul':
      return `<div class="quat-display"><div class="quat-line"><span class="quat-var">q</span><span class="quat-eq">=</span><span class="quat-val">${esc(quatText(d.q))}</span></div><div class="quat-line"><span class="quat-var">r</span><span class="quat-eq">=</span><span class="quat-val">${esc(quatText(d.r))}</span></div></div>`;
    case 'trig_identity': case 'trig_equation': case 'trig_application':
    case 'cx_mul': case 'cx_div': case 'cx_mod': case 'cx_pow':
    case 'quat_rot':
    case 'geo_section': case 'geo_centroid': case 'geo_distance': case 'geo_inradius': case 'geo_circumradius': case 'geo_area':
    case 'geo_circle_center': case 'geo_circle_radius': case 'geo_ellipse_focus': case 'geo_plane_dist':
    case 'graph_euler': case 'graph_platonic': case 'graph_tree':
      return `<div class="expr-big expr-text">${esc(d.expr || task.title)}</div>`;
    default:
      return `<div class="expr-big">${esc(task.title)}</div>`;
  }
}

function inputHTML(idx, extraClass, ariaLabel) {
  const key = fieldKeyFor(idx);
  return `<input class="blitz-input ${extraClass}" data-idx="${idx}" data-key="${key}" data-letter="${key}" type="text" inputmode="decimal" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" aria-label="${esc(ariaLabel)} (shortcut ${fieldKeyLabel(idx)})">`;
}

function answerAreaHTML(task) {
  const sh = task.answer_shape || { type: 'scalar' };
  if (sh.type === 'scalar') {
    return `<div class="ans-scalar"><span class="ans-eq">=</span><span class="ans-field-wrap"><span class="field-key">${fieldKeyFor(0)}</span>${inputHTML(0, 'ans-scalar-input', task.fields?.[0] || 'Answer')}</span></div>`;
  }
  if (sh.type === 'vector') {
    const labels = sh.labels || task.fields || [];
    return `<div class="ans-line"><span class="ans-eq">=</span><span class="tmat ans-bracket-wrap is-square"><span class="tmat-bracket left"></span><span class="ans-vec-fields">${labels.map((lab, i) => `<span class="ans-vec-row"><span class="ans-field-label">${esc(lab)}</span><span class="ans-field-wrap"><span class="field-key">${fieldKeyFor(i)}</span>${inputHTML(i, 'ans-cell', task.fields[i] || lab)}</span></span>`).join('')}</span><span class="tmat-bracket right"></span></span></div>`;
  }
  const rows = sh.rows || 1;
  const cols = sh.cols || 1;
  const inputs = Array.from({ length: rows * cols }, (_, i) => `<span class="ans-field-wrap"><span class="field-key">${fieldKeyFor(i)}</span>${inputHTML(i, 'ans-cell', task.fields[i] || `entry ${i + 1}`)}</span>`).join('');
  return `<div class="ans-line"><span class="ans-eq">=</span><span class="tmat ans-bracket-wrap is-square"><span class="tmat-bracket left"></span><span class="ans-grid" style="grid-template-columns:repeat(${cols},auto)">${inputs}</span><span class="tmat-bracket right"></span></span></div>`;
}

// ===========================================================================
// View
// ===========================================================================
export function mountMarathons(root, ctx) {
  let destroyed = false;
  let run = null;
  let selectedDuration = loadPreferredDuration();
  let focusOn = false;

  function setOwnKeys(v) { root.dataset.ownKeys = v ? 'true' : 'false'; }

  function setFocus(on) {
    if (on && !focusOn) { enterFocus(); focusOn = true; }
    else if (!on && focusOn) { leaveFocus(); focusOn = false; }
  }

  function stopRun() {
    setFocus(false);
    if (run) {
      run.destroyed = true;
      run.ended = true;
      if (run.advanceTimer) clearTimeout(run.advanceTimer);
      if (run.autoTimer) clearTimeout(run.autoTimer);
      if (run.timerInt) clearInterval(run.timerInt);
      run = null;
    }
  }

  // -------------------------------------------------------------------------
  // Hub
  // -------------------------------------------------------------------------
  function renderHub() {
    stopRun();
    setOwnKeys(false);
    const data = getBlitzData();
    const runs = data.runs || [];
    const totals = data.totals || {
      runs: runs.length,
      solved: runs.reduce((a, r) => a + r.solved, 0),
      xp: runs.reduce((a, r) => a + r.xp, 0),
      bestCombo: runs.reduce((a, r) => Math.max(a, r.bestCombo), 0),
    };
    const activeDuration = DURATIONS.find((d) => d.secs === selectedDuration) || DURATIONS[1];

    root.innerHTML = `
      <div class="view marathons-view">
        <header class="arena-hero">
          <div class="arena-hero-copy">
            <div class="eyebrow light"><span class="eyebrow-dot"></span>MARATHON ARENA</div>
            <h1>Five minutes.<br><em>Full focus.</em></h1>
            <p>Streamlined algorithm blitzes for speed and operative thinking. Smart auto-check waits while your text is still a correct prefix, then checks; a miss gives a vivid method hint and keeps the task open until you edit and press Enter. Press H for a hint, drag tile values into cells, or drag Gauss rows to reorder them. Two correct first-try answers climb a tier, every solved task lights the momentum rail, and the Rust engine grades instantly.</p>
            <div class="arena-hero-actions">
              <button class="btn btn-primary btn-lg" data-start="gauss">${icon('play', 15)} Start ${activeDuration.label} Gauss Blitz</button>
              <button class="btn btn-ghost-light btn-lg" id="arena-exams-btn">${icon('trophy', 16)} Exam Hall ${icon('arrowRight', 14)}</button>
            </div>
          </div>
          <div class="arena-hero-side">
            <div class="arena-stopwatch" aria-hidden="true">
              <svg viewBox="0 0 120 120"><circle cx="60" cy="60" r="48" class="sw-bg"/><circle cx="60" cy="60" r="48" class="sw-fg"/><circle cx="60" cy="60" r="4" class="sw-dot"/><line x1="60" y1="60" x2="60" y2="28" class="sw-hand"/><line x1="60" y1="60" x2="82" y2="70" class="sw-hand thin"/></svg>
              <span>05:00</span>
            </div>
            <div class="arena-hero-stats">
              <div><strong>${totals.runs || 0}</strong><span>blitzes run</span></div>
              <div><strong>${totals.solved || 0}</strong><span>tasks solved</span></div>
              <div><strong>×${totals.bestCombo || 0}</strong><span>best combo</span></div>
              <div><strong>${totals.xp || 0}</strong><span>XP earned</span></div>
            </div>
            <div class="arena-duration">
              <span class="arena-duration-label">Round length</span>
              <div class="duration-chips" role="group" aria-label="Round length">
                ${DURATIONS.map((d) => `<button type="button" class="duration-chip ${d.secs === selectedDuration ? 'is-active' : ''}" data-duration="${d.secs}">${d.label}<small>${d.name}</small></button>`).join('')}
              </div>
            </div>
          </div>
        </header>

        <section class="arena-modes">
          <div class="section-head">
            <div>
              <div class="eyebrow">CHOOSE YOUR BLITZ</div>
              <h2>Pick a discipline. <em>Beat the clock.</em></h2>
            </div>
            <div class="section-note">${activeDuration.label} per run <span>·</span> auto-check &amp; hints <span>·</span> 3 adaptive tiers</div>
          </div>
          <div class="arena-grid">
            ${BLITZ_MODE_IDS.map((id) => {
              const meta = BLITZ_META[id];
              const best = data.bests?.[id];
              return `
                <article class="arena-card" style="--mc:${meta.color}">
                  <div class="arena-card-top">
                    <span class="arena-ico">${icon(meta.icon, 20)}</span>
                    <span class="arena-tag">${esc(meta.tag)}</span>
                    <span class="arena-preview">${modePreviewSVG(id)}</span>
                  </div>
                  <h3>${esc(meta.name)}</h3>
                  <p>${esc(meta.blurb)}</p>
                  <ul class="arena-points">${meta.points.map((pt) => `<li>${icon('check', 13, 2.4)}<span>${esc(pt)}</span></li>`).join('')}</ul>
                  <div class="arena-card-foot">
                    <div class="arena-best ${best ? 'has-best' : ''}">
                      <span class="mini-label">PERSONAL BEST</span>
                      ${best ? `<strong>${best.solved} solved <i>·</i> ${fmtPct(best.accuracy)}</strong><small>×${best.bestCombo} combo · ${best.xp} XP</small>` : `<strong>No run yet</strong><small>Your first score lands here</small>`}
                    </div>
                    <button type="button" class="btn btn-mode" data-start="${id}">${icon('play', 14)} Start ${activeDuration.label}</button>
                  </div>
                </article>`;
            }).join('')}
          </div>
        </section>

        <div class="arena-lower">
          <section class="arena-panel how-panel">
            <div class="eyebrow">HOW A BLITZ WORKS</div>
            <h3>Type. Auto-check. Fix. Flow.</h3>
            <div class="how-steps">
              <div><span class="how-num">1</span><div><strong>Fields bound in QWERTY order</strong><p>Every cell wears a key badge — Q, W, E, R, … (or the digit row 1, 2, 3, …) in layout order. Press the key to jump to and select that cell, or Tab between cells. Empty cells count as 0. Auto-check waits while you are still typing a correct prefix, then checks automatically (or press Enter immediately).</p></div></div>
              <div><span class="how-num">2</span><div><strong>A miss is a hint, not a skip</strong><p>The task stays open. You get a vivid method hint right on the card (click Need a hint? or press H anytime); auto-check pauses after a miss, so edit your answer and press Enter. A second miss unlocks the full worked answer while the task still waits for you. First-try solves earn full XP and build combo; retry solves earn +5 XP.</p></div></div>
              <div><span class="how-num">3</span><div><strong>Playbook at your side</strong><p>The side panel pages through a worked Example, Formulas, an Algorithm and References for the current mode. Click the tabs or press <kbd>PageDown</kbd> / <kbd>PageUp</kbd>. Two correct first-try solves climb a tier; solved tasks light the momentum rail.</p></div></div>
            </div>
          </section>
          <section class="arena-panel log-panel">
            <div class="panel-head"><div><div class="eyebrow">MARATHON LOG</div><h3>Recent runs</h3></div><span class="log-count">${totals.runs || 0} total</span></div>
            ${runs.length ? `<div class="run-log">${runs.slice(0, 7).map((r) => {
              const meta = BLITZ_META[r.mode] || BLITZ_META.gauss;
              return `<div class="run-row" style="--mc:${meta.color}">
                <span class="run-ico">${icon(meta.icon, 15)}</span>
                <span class="run-mode"><strong>${esc(meta.name)}</strong><small>${timeAgo(r.date)} · ${formatDurationLabel(r.durationSecs)}</small></span>
                <span class="run-stat"><strong>${r.solved}</strong><small>solved</small></span>
                <span class="run-stat"><strong>${fmtPct(r.accuracy)}</strong><small>accuracy</small></span>
                <span class="run-xp">+${r.xp} XP</span>
              </div>`;
            }).join('')}</div>` : `<div class="log-empty">${icon('clockFast', 20)}<p>No blitzes yet. A five-minute run writes the first line of your marathon log — and every solved task adds a step to the rail.</p></div>`}
          </section>
        </div>
      </div>
    `;

    root.querySelectorAll('[data-start]').forEach((btn) => btn.addEventListener('click', () => startRun(btn.dataset.start)));
    root.querySelector('#arena-exams-btn')?.addEventListener('click', () => ctx.navigate('exams'));
    root.querySelectorAll('[data-duration]').forEach((btn) => btn.addEventListener('click', () => {
      selectedDuration = Number(btn.dataset.duration);
      try { localStorage.setItem('lattice.arena.duration', String(selectedDuration)); } catch { /* ignore */ }
      renderHub();
    }));
  }

  function modePreviewSVG(id) {
    const w = (inner) => `<svg viewBox="0 0 112 60" aria-hidden="true">${inner}</svg>`;
    if (id === 'gauss') {
      return w(`<text x="8" y="20" style="font:600 11px 'JetBrains Mono';fill:var(--ink)">2x + 3y = 12</text><text x="8" y="38" style="font:600 11px 'JetBrains Mono';fill:var(--ink)">x − y = 1</text><rect x="8" y="46" width="22" height="8" rx="4" style="fill:#3B63F6"/><text x="36" y="54" style="font:600 9px 'JetBrains Mono';fill:#3B63F6">x = 3</text>`);
    }
    if (id === 'det') {
      return w(`<path d="M28 10h-6v40h6M84 10h6v40h-6" fill="none" style="stroke:var(--ink);stroke-width:2.2;stroke-linecap:round"/><g style="font:700 12px 'JetBrains Mono';fill:var(--ink);text-anchor:middle"><text x="42" y="28">2</text><text x="62" y="28">−1</text><text x="42" y="46">0</text><text x="62" y="46">4</text></g>`);
    }
    if (id === 'products') {
      return w(`<path d="M14 34h30M38 29l7 5-7 5" fill="none" style="stroke:var(--ink);stroke-width:2.2;stroke-linecap:round;stroke-linejoin:round"/><g style="font:700 11px 'JetBrains Mono';fill:#7A54E8;text-anchor:middle"><text x="68" y="26">A</text><text x="68" y="44">B</text></g><rect x="80" y="20" width="24" height="24" rx="6" style="fill:rgba(122,84,232,.16);stroke:#7A54E8;stroke-width:2"/>`);
    }
    if (id === 'trig') {
      return w(`<circle cx="28" cy="32" r="19" fill="none" style="stroke:#D9532B;stroke-width:2"/><line x1="28" y1="32" x2="42" y2="18" style="stroke:#D9532B;stroke-width:2.4;stroke-linecap:round"/><line x1="28" y1="32" x2="42" y2="32" style="stroke:#0E9E7B;stroke-width:2.4;stroke-linecap:round"/><line x1="28" y1="32" x2="42" y2="18" style="stroke:#FF6B4A;stroke-width:1.4;stroke-dasharray:2 2"/><path d="M56 34 Q66 8 76 34 T96 34" fill="none" style="stroke:var(--ink);stroke-width:2.2;stroke-linecap:round"/><text x="74" y="50" style="font:700 8.5px 'JetBrains Mono';fill:#D9532B">sin θ</text>`);
    }
    if (id === 'complex') {
      return w(`<line x1="12" y1="34" x2="100" y2="34" style="stroke:var(--line-strong);stroke-width:1.4"/><line x1="44" y1="8" x2="44" y2="54" style="stroke:var(--line-strong);stroke-width:1.4"/><line x1="44" y1="34" x2="72" y2="18" style="stroke:#0E8FA8;stroke-width:2.6;stroke-linecap:round"/><line x1="44" y1="34" x2="70" y2="42" style="stroke:#FF6B4A;stroke-width:2.2;stroke-linecap:round"/><circle cx="44" cy="34" r="2.4" style="fill:#0E8FA8"/><text x="76" y="18" style="font:700 8.5px 'JetBrains Mono';fill:#0E8FA8">z·w</text><text x="74" y="47" style="font:700 8.5px 'JetBrains Mono';fill:#FF6B4A">z</text>`);
    }
    if (id === 'quaternion') {
      return w(`<circle cx="52" cy="31" r="20" fill="none" style="stroke:#B65A1F;stroke-width:2"/><ellipse cx="52" cy="31" rx="20" ry="7" fill="none" style="stroke:var(--line-strong);stroke-width:1.2;stroke-dasharray:3 3"/><line x1="52" y1="31" x2="68" y2="19" style="stroke:#FF6B4A;stroke-width:2.6;stroke-linecap:round"/><line x1="52" y1="31" x2="36" y2="21" style="stroke:#3B63F6;stroke-width:2.6;stroke-linecap:round"/><text x="74" y="17" style="font:700 8.5px 'JetBrains Mono';fill:#FF6B4A">v</text><text x="12" y="17" style="font:700 8.5px 'JetBrains Mono';fill:#3B63F6">qvq*</text>`);
    }
    if (id === 'geometry') {
      return w(`<polygon points="20,46 48,46 32,14" fill="rgba(14,158,123,.12)" style="stroke:#0E9E7B;stroke-width:2.2;stroke-linejoin:round"/><line x1="32" y1="14" x2="36" y2="46" style="stroke:#FF6B4A;stroke-width:1.8"/><circle cx="34" cy="36" r="3" style="fill:#3B63F6"/><text x="58" y="25" style="font:700 8.5px 'JetBrains Mono';fill:var(--ink)">I · O · H</text><text x="58" y="41" style="font:700 8.5px 'JetBrains Mono';fill:#0E9E7B">r · R</text>`);
    }
    if (id === 'graphs') {
      return w(`<g style="stroke:#C0266D;stroke-width:2.1;fill:none;stroke-linejoin:round"><polygon points="32,22 76,20 90,42 58,52 24,42" fill="rgba(192,38,109,.10)"/><path d="M32 22 L58 52 M76 20 L24 42 M90 42 L32 22"/></g><g style="fill:#C0266D"><circle cx="32" cy="22" r="3"/><circle cx="76" cy="20" r="3"/><circle cx="90" cy="42" r="3"/><circle cx="58" cy="52" r="3"/><circle cx="24" cy="42" r="3"/></g><text x="8" y="12" style="font:700 8.5px 'JetBrains Mono';fill:#C0266D">V−E+F=2</text>`);
    }
    return w(`<path d="M60 8l-14 24h12l-3 20 16-26H59l1-18z" style="fill:#0B9070"/><g style="font:700 10px 'JetBrains Mono';fill:var(--muted)"><text x="8" y="22">×</text><text x="96" y="26">mod</text><text x="8" y="48">det</text><text x="88" y="50">Av</text></g>`);
  }

  function renderStartLoading(mode, duration) {
    const meta = BLITZ_META[mode] || BLITZ_META.gauss;
    root.innerHTML = `
      <div class="view marathons-view arena-loading" style="--mc:${meta.color}">
        <button class="session-back" id="arena-loading-back">${icon('arrowLeft', 16)}<span>Arena</span></button>
        <div class="arena-loading-card">
          <div class="loading-ring"><span></span></div>
          <div class="eyebrow">${esc(meta.name.toUpperCase())} · ${formatDurationLabel(duration)}</div>
          <h2>Setting the clock…</h2>
          <p>Generating your first adaptive task.</p>
        </div>
      </div>`;
    root.querySelector('#arena-loading-back')?.addEventListener('click', () => ctx.navigate('marathons'));
  }

  function renderArenaError(err, retryFn) {
    setOwnKeys(false);
    const offline = err instanceof ApiUnavailableError;
    root.innerHTML = `
      <div class="view marathons-view arena-error-view">
        ${offline ? backendHintHTML() : `<div class="backend-offline"><div class="eyebrow">MARATHON ERROR</div><h2>Could not start the blitz.</h2><p>${esc(err.message || String(err))}</p></div>`}
        <div class="error-actions">
          <button class="btn btn-primary" id="arena-retry">${icon('reset', 15)} Try again</button>
          <button class="btn btn-ghost" id="arena-back">${icon('arrowLeft', 15)} Back to Arena</button>
        </div>
      </div>`;
    root.querySelector('#arena-retry')?.addEventListener('click', retryFn);
    root.querySelector('#arena-back')?.addEventListener('click', () => ctx.navigate('marathons'));
  }

  // -------------------------------------------------------------------------
  // Run lifecycle
  // -------------------------------------------------------------------------
  async function startRun(mode, durationSecs = selectedDuration) {
    if (!BLITZ_MODE_IDS.includes(mode)) return;
    clearSession('blitz');
    stopRun();
    setOwnKeys(true);
    renderStartLoading(mode, durationSecs);
    try {
      const res = await apiPost('/api/blitz/start', { mode, duration_secs: durationSecs });
      if (destroyed) return;
      beginRun(mode, res);
    } catch (err) {
      if (destroyed) return;
      renderArenaError(err, () => startRun(mode, durationSecs));
    }
  }

  function beginRun(mode, res, snapshot = null) {
    const meta = BLITZ_META[mode];
    if (!meta) return;
    const savedPage = Number(localStorage.getItem(`lattice.arena.playbook.${mode}`));
    const restored = snapshot && snapshot.mode === mode ? snapshot : null;
    const now = Date.now();
    run = {
      mode, meta,
      sessionId: restored?.sessionId || res.session_id,
      durationSecs: restored?.durationSecs || res.duration_secs,
      endAt: restored?.endAt || now + res.duration_secs * 1000,
      startedAt: restored?.startedAt || now,
      task: restored?.task || res.task,
      taskShownAt: performance.now(),
      phase: 'answering',
      editablePhase: 'answering',
      editedSinceMiss: false,
      hintOpen: false,
      ended: false,
      destroyed: false,
      timeline: Array.isArray(restored?.timeline) ? restored.timeline : [],
      solvedTimeline: Array.isArray(restored?.solvedTimeline) ? restored.solvedTimeline : [],
      missMap: new Map(Array.isArray(restored?.missMapEntries) ? restored.missMapEntries : []),
      solveOrder: Number(restored?.solveOrder) || 0,
      nextTask: restored?.nextTask || null,
      advanceTimer: null,
      autoTimer: null,
      timerInt: null,
      playbookIdx: Number.isInteger(restored?.playbookIdx)
        ? Math.max(0, Math.min(PLAYBOOK[mode].length - 1, restored.playbookIdx))
        : (Number.isInteger(savedPage) && savedPage >= 0 && savedPage < PLAYBOOK[mode].length ? savedPage : 0),
      stats: restored?.stats || { solved: 0, firstTrySolved: 0, attempts: 0, accuracy: 0, combo: 0, bestCombo: 0, xp: 0, level: 1, levelStreak: 0 },
    };
    setOwnKeys(true);
    setFocus(true);
    root.innerHTML = `
      <div class="view blitz-run" style="--mc:${meta.color}">
        <header class="blitz-top">
          <button class="session-back" id="blitz-exit">${icon('arrowLeft', 17)}<span>Arena</span></button>
          <div class="blitz-id">
            <span class="blitz-ico">${icon(meta.icon, 19)}</span>
            <div>
              <div class="eyebrow">${esc(meta.name.toUpperCase())} · ${formatDurationLabel(res.duration_secs)}</div>
              <h1>${esc(meta.name)}</h1>
            </div>
          </div>
          <div class="blitz-hud">
            <div class="hud-box combo" id="hud-combo-box"><span>Combo</span><strong id="hud-combo">×0</strong></div>
            <div class="hud-box"><span>Solved</span><strong id="hud-solved">0</strong></div>
            <div class="hud-box xp"><span>XP</span><strong id="hud-xp">0</strong></div>
            <div class="blitz-timer" id="blitz-timer" aria-label="Time remaining">
              <svg viewBox="0 0 56 56"><circle class="t-bg" cx="28" cy="28" r="23"/><circle class="t-fg" id="timer-ring" cx="28" cy="28" r="23"/></svg>
              <span id="timer-text">${formatDurationLabel(res.duration_secs)}</span>
            </div>
          </div>
        </header>

        <section class="blitz-momentum" id="blitz-momentum">
          <div class="bp-head">
            <div><div class="eyebrow">MOMENTUM RAIL</div><span class="bp-sub" id="bp-sub">Every solved task lights a step.</span></div>
            <div class="bp-right"><span id="pace-label">0.0 tasks/min</span><span class="bp-sep">·</span><span id="avg-label">— avg</span></div>
          </div>
          <div class="bp-rail-wrap"><div class="bp-rail" id="bp-rail"></div></div>
        </section>

        <div class="blitz-main">
          <section class="blitz-card" id="blitz-card" data-phase="answering" aria-live="polite"></section>
          <aside class="blitz-side">
            <section class="side-card playbook-card">
              <div class="side-head"><span class="eyebrow">PLAYBOOK</span><span class="pb-keys"><kbd>PgUp</kbd><kbd>PgDn</kbd></span></div>
              <div class="playbook-tabs" id="playbook-tabs" role="tablist">
                ${PLAYBOOK[mode].map((p, i) => `<button type="button" class="pb-tab" role="tab" data-pb="${i}">${esc(p.label)}</button>`).join('')}
              </div>
              <div class="pb-content" id="pb-content"></div>
              <div class="pb-foot"><span id="pb-page-label">Page 1 / ${PLAYBOOK[mode].length}</span><span>click a tab or PgUp/PgDn</span></div>
            </section>
            <section class="side-card tier-card">
              <div class="side-head"><span class="eyebrow">ADAPTIVE TIER</span><span class="tier-streak" id="tier-streak">2 first-try solves to tier up</span></div>
              <div class="tier-ladder" id="tier-ladder">
                ${TIER_STEPS.map((t) => `<div class="tier-step" data-tier="${t}"><span class="tier-dot">${t}</span><div><strong>Tier ${t} · ${TIER_NAMES[t - 1]}</strong><small>${t === 1 ? 'Warm-up sizes & smaller numbers' : t === 2 ? 'Bigger systems, determinants, products' : 'Boss-level tasks & larger entries'}</small></div></div>`).join('')}
              </div>
            </section>
            <section class="side-card tempo-card">
              <div class="side-head"><span class="eyebrow">TEMPO &amp; ACCURACY</span><span class="side-accuracy" id="side-accuracy">—</span></div>
              <div class="tempo-graph" id="tempo-graph"><span class="tempo-empty">Bars appear as you answer — green digits = correct, coral = hint used, taller = faster.</span></div>
              <div class="tempo-foot"><span id="side-avg-time">avg —</span><span id="side-best-combo">best combo ×0</span></div>
            </section>
            <div class="side-keys">
              <span><kbd>Q</kbd>–<kbd>Y</kbd> or <kbd>1</kbd>–<kbd>6</kbd> field</span>
              <span><kbd>H</kbd> hint</span>
              <span><kbd>Enter</kbd> check / next</span>
              <span><kbd>Tab</kbd> next cell</span>
              <span><kbd>PgUp</kbd><kbd>PgDn</kbd> playbook</span>
              <span><kbd>Esc</kbd> exit</span>
            </div>
          </aside>
        </div>
      </div>
    `;
    root.querySelector('#blitz-exit').addEventListener('click', confirmExit);
    root.querySelectorAll('.pb-tab').forEach((btn) => btn.addEventListener('click', () => setPlaybookPage(Number(btn.dataset.pb))));
    renderPlaybook();
    renderHud();
    renderRail();
    renderSide();
    renderTempo();
    showTask(run.task);
    if (restored) {
      const inputs = getInputs();
      (restored.inputs || []).forEach((v, i) => { if (inputs[i]) inputs[i].value = v; });
      const card = root.querySelector('#blitz-card');
      const fbEl = root.querySelector('#blitz-feedback');
      run.phase = ['answering', 'hint', 'success'].includes(restored.phase) ? restored.phase : 'answering';
      run.editablePhase = ['answering', 'hint'].includes(restored.editablePhase) ? restored.editablePhase : run.phase;
      run.editedSinceMiss = Boolean(restored.editedSinceMiss);
      run.hintOpen = Boolean(restored.hintOpen);
      run.nextTask = restored.nextTask || null;
      if (run.hintOpen) refreshHintUI();
      if (restored.feedback && fbEl) {
        fbEl.hidden = false;
        fbEl.className = restored.feedback.className || 'blitz-feedback';
        fbEl.innerHTML = restored.feedback.html || '';
      }
      if (card) {
        card.dataset.phase = run.phase;
        if (run.phase === 'hint') { card.classList.add('is-hint'); inputs.forEach((inp) => inp.classList.add('is-wrong')); }
        if (run.phase === 'success') { card.classList.add('is-correct'); inputs.forEach((inp) => { inp.disabled = true; }); }
      }
      if (run.phase === 'hint') {
        setAutoLine('hintstate', 'Edit your answer, then press Enter to check (auto-check paused after a miss)');
      } else if (run.phase === 'success') {
        setAutoLine('checking', 'Solved! Loading the next task…');
        fbEl?.addEventListener('click', () => advancePending(), { once: true });
        run.advanceTimer = setTimeout(advancePending, 700);
      } else {
        setAutoLine('idle', allFieldsComplete() ? 'Answer restored — edit or press Enter to check' : 'Answer restored — finish the value and press Enter.');
      }
    }
    persistRun();
    run.timerInt = setInterval(updateTimer, 100);
    updateTimer();
  }

  function persistRun() {
    if (!run || run.ended || run.destroyed || !run.sessionId) return;
    if (!['answering', 'hint', 'success'].includes(run.phase)) return;
    const inputs = getInputs();
    const fbEl = root.querySelector('#blitz-feedback');
    const feedback = fbEl && !fbEl.hidden ? { className: fbEl.className, html: fbEl.innerHTML } : null;
    saveSession('blitz', {
      mode: run.mode,
      sessionId: run.sessionId,
      durationSecs: run.durationSecs,
      endAt: run.endAt,
      startedAt: run.startedAt,
      task: run.task,
      phase: run.phase,
      editablePhase: run.editablePhase,
      editedSinceMiss: Boolean(run.editedSinceMiss),
      hintOpen: Boolean(run.hintOpen),
      timeline: run.timeline,
      solvedTimeline: run.solvedTimeline,
      missMapEntries: [...run.missMap.entries()],
      solveOrder: run.solveOrder,
      nextTask: run.nextTask,
      playbookIdx: run.playbookIdx,
      stats: run.stats,
      inputs: inputs.map((inp) => inp.value),
      feedback,
    });
  }

  function setPlaybookPage(idx) {
    if (!run) return;
    const pages = PLAYBOOK[run.mode];
    run.playbookIdx = ((idx % pages.length) + pages.length) % pages.length;
    try { localStorage.setItem(`lattice.arena.playbook.${run.mode}`, String(run.playbookIdx)); } catch { /* ignore */ }
    renderPlaybook();
    persistRun();
  }

  function renderPlaybook() {
    if (!run) return;
    const pages = PLAYBOOK[run.mode];
    const page = pages[run.playbookIdx] || pages[0];
    root.querySelectorAll('.pb-tab').forEach((b) => {
      const on = Number(b.dataset.pb) === run.playbookIdx;
      b.classList.toggle('is-active', on);
      b.setAttribute('aria-selected', String(on));
    });
    const content = root.querySelector('#pb-content');
    if (content) {
      content.innerHTML = page.html;
      content.scrollTop = 0;
    }
    const label = root.querySelector('#pb-page-label');
    if (label) label.textContent = `Page ${run.playbookIdx + 1} / ${pages.length} · ${page.label}`;
  }

  function updateTimer() {
    if (!run || run.ended) return;
    const remaining = Math.max(0, run.endAt - Date.now());
    const ring = root.querySelector('#timer-ring');
    const text = root.querySelector('#timer-text');
    const timerBox = root.querySelector('#blitz-timer');
    if (!text) return;
    const total = run.durationSecs * 1000;
    const secs = Math.ceil(remaining / 1000);
    text.textContent = `${String(Math.floor(secs / 60)).padStart(2, '0')}:${String(secs % 60).padStart(2, '0')}`;
    if (ring) {
      const C = 2 * Math.PI * 23;
      ring.style.strokeDasharray = String(C);
      ring.style.strokeDashoffset = String(C * (1 - remaining / total));
    }
    timerBox?.classList.toggle('is-urgent', remaining <= 15000);
    if (remaining <= 0) {
      clearInterval(run.timerInt);
      run.timerInt = null;
      finishRun();
    }
  }

  function renderHud() {
    if (!run) return;
    const st = run.stats;
    const set = (sel, val) => { const el = root.querySelector(sel); if (el) el.textContent = val; };
    set('#hud-combo', `×${st.combo}`);
    set('#hud-solved', String(st.solved));
    set('#hud-xp', String(st.xp));
    const comboBox = root.querySelector('#hud-combo-box');
    if (comboBox) {
      comboBox.classList.toggle('is-hot', st.combo >= 2);
      comboBox.classList.toggle('is-blazing', st.combo >= 5);
    }
  }

  function renderRail(highlightSolved = false) {
    if (!run) return;
    const rail = root.querySelector('#bp-rail');
    if (!rail) return;
    const solved = run.stats.solved;
    const attempts = run.stats.attempts;
    const misses = Math.max(0, attempts - solved);
    const nextMilestone = Math.floor(solved / 5 + 1) * 5;
    const slotCount = Math.min(60, Math.max(20, Math.ceil((solved + 8) / 5) * 5));
    rail.innerHTML = Array.from({ length: slotCount }, (_, i) => {
      const done = i < solved;
      const milestone = (i + 1) % 5 === 0;
      const isNext = i === solved;
      const justDone = highlightSolved && i === solved - 1;
      return `<div class="bp-step ${done ? 'is-done' : ''} ${milestone ? 'is-milestone' : ''} ${isNext ? 'is-next' : ''} ${justDone ? 'just-done' : ''}">
        <span class="bp-dot">${done ? icon('check', 12, 2.8) : milestone ? icon('star', 11, 2) : ''}</span>
        <span class="bp-num">${milestone ? i + 1 : (isNext ? 'next' : '')}</span>
      </div>`;
    }).join('');
    const sub = root.querySelector('#bp-sub');
    if (sub) sub.innerHTML = `<strong>${solved}</strong> solved${misses ? ` · ${misses} hint${misses === 1 ? '' : 's'} used` : ' · no hints yet'} · next checkpoint at <strong>${nextMilestone}</strong>`;
    const elapsedMin = Math.max(1 / 60, (Math.min(Date.now(), run.endAt) - run.startedAt) / 60000);
    const paceEl = root.querySelector('#pace-label');
    if (paceEl) paceEl.textContent = `${(solved / elapsedMin).toFixed(1)} tasks/min`;
    const avgEl = root.querySelector('#avg-label');
    if (avgEl) avgEl.textContent = run.solvedTimeline.length ? `${(run.solvedTimeline.reduce((a, t) => a + t.ms, 0) / run.solvedTimeline.length / 1000).toFixed(1)}s avg` : '— avg';
    const active = rail.querySelector('.is-next') || rail.querySelector('.just-done');
    if (active) {
      const left = active.offsetLeft - rail.clientWidth / 2 + active.clientWidth / 2;
      rail.scrollTo({ left: Math.max(0, left), behavior: 'smooth' });
    }
  }

  function renderSide() {
    if (!run) return;
    const st = run.stats;
    const accuracyEl = root.querySelector('#side-accuracy');
    if (accuracyEl) accuracyEl.textContent = st.attempts ? fmtPct(st.accuracy) : '—';
    const avgEl = root.querySelector('#side-avg-time');
    if (avgEl) avgEl.textContent = run.solvedTimeline.length ? `avg ${(run.solvedTimeline.reduce((a, t) => a + t.ms, 0) / run.solvedTimeline.length / 1000).toFixed(1)}s / solved` : 'avg —';
    const bestEl = root.querySelector('#side-best-combo');
    if (bestEl) bestEl.textContent = `best combo ×${st.bestCombo}`;
    root.querySelectorAll('.tier-step').forEach((el) => {
      const tier = Number(el.dataset.tier);
      el.classList.toggle('is-current', tier === st.level);
      el.classList.toggle('is-done', tier < st.level);
    });
    const streakEl = root.querySelector('#tier-streak');
    if (streakEl) {
      streakEl.textContent = st.level >= 3
        ? (st.levelStreak >= 2 ? 'Overdrive maxed — stay sharp' : `${2 - st.levelStreak} first-try solve${st.levelStreak === 1 ? '' : 's'} to hold Overdrive`)
        : `${2 - st.levelStreak} first-try solve${st.levelStreak === 1 ? '' : 's'} to tier up`;
    }
  }

  function renderTempo() {
    if (!run) return;
    const graph = root.querySelector('#tempo-graph');
    if (!graph) return;
    const recent = run.timeline.slice(-22);
    if (!recent.length) {
      graph.innerHTML = '<span class="tempo-empty">Bars appear as you answer — green = correct, coral = hint used, taller = faster.</span>';
      return;
    }
    const maxMs = Math.max(6000, ...recent.map((t) => t.ms));
    graph.innerHTML = recent.map((t, i) => {
      const h = Math.max(16, Math.round(100 * (1 - Math.min(1, t.ms / maxMs)) + 8));
      return `<span class="tempo-bar ${t.correct ? 'is-ok' : 'is-miss'} ${i === recent.length - 1 ? 'is-latest' : ''}" style="height:${Math.min(100, h)}%" title="Attempt ${run.timeline.length - recent.length + i + 1}: ${(t.ms / 1000).toFixed(1)}s · ${t.correct ? 'correct' : 'hint used'}"></span>`;
    }).join('');
  }

  // -------------------------------------------------------------------------
  // Task card: auto-check, field-letter hotkeys, persistent hints
  // -------------------------------------------------------------------------
  function getInputs() {
    const card = root.querySelector('#blitz-card');
    return card ? [...card.querySelectorAll('.blitz-input')] : [];
  }

  function setAutoLine(mode, text) {
    const el = root.querySelector('#blitz-autoline');
    if (!el) return;
    el.classList.remove('is-arming', 'is-checking', 'is-idle', 'is-hintstate');
    el.classList.add(`is-${mode}`);
    const label = el.querySelector('.auto-text');
    if (label) label.textContent = text;
  }

  function expectedValuesForTask(task) {
    return expectedFromPrefixes(task?.answer_prefixes);
  }

  function autoStateForInputs(inputs) {
    const raws = inputs.map((inp) => inp.value.trim());
    if (!raws.length) return 'empty';
    const expected = expectedValuesForTask(run?.task);
    if (expected && expected.length === raws.length) return multiAutoState(raws, expected).state;
    // Fallback for older snapshots without answer guides: never fail while the
    // text is an unfinished number token; empty cells count as zero.
    if (raws.every((v) => !v)) return 'empty';
    if (raws.some((v) => v !== '' && !isCompleteNumber(v))) return 'pending';
    if (raws.some((v) => /[+\-./]$/.test(v))) return 'pending';
    return 'ready';
  }

  function refreshHintUI() {
    const card = root.querySelector('#blitz-card');
    if (!card || !run) return;
    const btn = card.querySelector('#blitz-hint-btn');
    const box = card.querySelector('#blitz-hint');
    if (btn) {
      btn.innerHTML = `${icon('bulb', 14)} ${run.hintOpen ? 'Hide hint' : 'Need a hint?'} <kbd>H</kbd>`;
      btn.classList.toggle('is-active', Boolean(run.hintOpen));
      btn.setAttribute('aria-expanded', String(Boolean(run.hintOpen)));
    }
    if (box) {
      box.hidden = !run.hintOpen;
      box.innerHTML = run.hintOpen
        ? `<span class="blitz-hint-ico">${icon('bulb', 15)}</span><span>${esc(run.task?.hint || 'No hint for this task.')}</span>`
        : '';
    }
  }

  function toggleHint() {
    if (!run || run.ended || !run.task) return;
    if (!['answering', 'hint', 'checking'].includes(run.phase)) return;
    run.hintOpen = !run.hintOpen;
    refreshHintUI();
    persistRun();
  }

  function setupRowDrag(card) {
    const rows = [...card.querySelectorAll('.sys-row.is-draggable')];
    if (!rows.length || !run?.task?.data?.matrix) return;
    let fromIndex = null;
    const clearTargets = () => rows.forEach((r) => r.classList.remove('is-drop-target'));
    rows.forEach((row) => {
      row.addEventListener('dragstart', (e) => {
        fromIndex = Number(row.dataset.rowIndex);
        row.classList.add('is-dragging');
        if (e.dataTransfer) { e.dataTransfer.effectAllowed = 'move'; e.dataTransfer.setData('text/plain', `row:${fromIndex}`); }
      });
      row.addEventListener('dragend', () => {
        row.classList.remove('is-dragging');
        clearTargets();
      });
      row.addEventListener('dragover', (e) => {
        if (fromIndex == null) return;
        e.preventDefault();
        if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
        row.classList.add('is-drop-target');
      });
      row.addEventListener('dragleave', () => row.classList.remove('is-drop-target'));
      row.addEventListener('drop', (e) => {
        if (fromIndex == null) return;
        e.preventDefault();
        e.stopPropagation();
        const toIndex = Number(row.dataset.rowIndex);
        clearTargets();
        const from = fromIndex;
        fromIndex = null;
        if (!Number.isInteger(from) || !Number.isInteger(toIndex) || from === toIndex) return;
        const data = run.task.data;
        const movedRow = data.matrix.splice(from, 1)[0];
        const movedRhs = data.rhs.splice(from, 1)[0];
        data.matrix.splice(toIndex, 0, movedRow);
        data.rhs.splice(toIndex, 0, movedRhs);
        refreshTaskDisplay();
        persistRun();
      });
    });
  }

  function refreshTaskDisplay() {
    const card = root.querySelector('#blitz-card');
    if (!card || !run) return;
    const display = card.querySelector('.task-display');
    if (display) display.innerHTML = taskDisplayHTML(run.task);
    setupRowDrag(card);
  }

  function setupTokensAndDrops(card, inputs) {
    const dropValue = (inp, rawValue) => {
      const value = String(rawValue ?? '');
      if (!value || !inp || inp.disabled) return;
      inp.value = value;
      inp.dispatchEvent(new Event('input', { bubbles: true }));
      try { inp.focus({ preventScroll: true }); } catch { inp.focus(); }
    };
    inputs.forEach((inp) => {
      inp.addEventListener('dragover', (e) => {
        e.preventDefault();
        if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
        inp.classList.add('is-drop-target');
      });
      inp.addEventListener('dragleave', () => inp.classList.remove('is-drop-target'));
      inp.addEventListener('drop', (e) => {
        e.preventDefault();
        inp.classList.remove('is-drop-target');
        dropValue(inp, e.dataTransfer?.getData('text/plain') || '');
      });
    });
    card.querySelectorAll('.ans-token').forEach((btn) => {
      btn.addEventListener('dragstart', (e) => {
        const value = btn.dataset.token || '';
        if (e.dataTransfer) {
          e.dataTransfer.effectAllowed = 'copy';
          e.dataTransfer.setData('text/plain', value);
        }
        btn.classList.add('is-dragging');
      });
      btn.addEventListener('dragend', () => btn.classList.remove('is-dragging'));
      btn.addEventListener('click', () => {
        const active = document.activeElement;
        const all = getInputs();
        let target = all.includes(active) ? active : null;
        if (!target) target = all.find((inp) => !inp.value.trim()) || all[0] || null;
        dropValue(target, btn.dataset.token || '');
      });
    });
  }

  function showTask(task) {
    if (!run) return;
    if (run.autoTimer) { clearTimeout(run.autoTimer); run.autoTimer = null; }
    if (run.advanceTimer) { clearTimeout(run.advanceTimer); run.advanceTimer = null; }
    run.task = task;
    run.taskShownAt = performance.now();
    run.phase = 'answering';
    run.editablePhase = 'answering';
    run.editedSinceMiss = false;
    run.hintOpen = false;
    run.nextTask = null;
    run.nextTaskPreview = null;
    const card = root.querySelector('#blitz-card');
    if (!card) return;
    card.dataset.phase = 'answering';
    card.className = 'blitz-card';
    const tierName = TIER_NAMES[(task.level || 1) - 1] || TIER_NAMES[0];
    const seq = run.stats.solved + 1;
    const fieldCount = (task.answer_shape?.type === 'scalar') ? 1 : (task.answer_shape?.type === 'vector' ? (task.fields?.length || 0) : (task.answer_shape?.rows * task.answer_shape?.cols));
    const fieldHint = fieldCount > 1
      ? `Keys ${fieldKeyFor(0)}–${fieldKeyFor(fieldCount - 1)} or 1–${Math.min(9, fieldCount)} jump · empty cells = 0 · H hint`
      : 'Type the value (empty = 0) · H hint';
    card.innerHTML = `
      <div class="task-head">
        <div>
          <div class="eyebrow" id="task-eyebrow">TASK ${seq} · ${esc(task.title.toUpperCase())}</div>
          <h2 class="task-instruction">${esc(task.instruction)}</h2>
        </div>
        <div class="task-tags">
          <span class="tier-chip tier-${task.level || 1}">Tier ${task.level || 1} · ${tierName}</span>
        </div>
      </div>
      <div class="task-display">${taskDisplayHTML(task)}</div>
      <form class="blitz-form" id="blitz-form" autocomplete="off" novalidate>
        <div class="ans-row">${answerAreaHTML(task)}${tokenTrayHTML(task)}</div>
        <div class="blitz-autoline is-idle" id="blitz-autoline">
          <span class="auto-dot"></span>
          <span class="auto-text">${esc(fieldHint)}</span>
        </div>
      </form>
      ${task.hint ? `<div class="blitz-hint-row"><button type="button" class="quiz-hint-btn" id="blitz-hint-btn" aria-expanded="false"></button></div><div class="blitz-hint-box" id="blitz-hint" role="note" hidden></div>` : ''}
      <div class="blitz-feedback" id="blitz-feedback" hidden></div>
    `;
    const form = card.querySelector('#blitz-form');
    form.addEventListener('submit', (e) => { e.preventDefault(); submitAnswer(false); });
    const inputs = [...card.querySelectorAll('.blitz-input')];
    inputs.forEach((inp) => {
      inp.addEventListener('input', () => {
        // digits, minus, dot, slash only — answers are numbers/fractions
        const cleaned = inp.value.replace(/[^0-9.\-+/]/g, '').replace(/−/g, '-');
        if (inp.value !== cleaned) inp.value = cleaned;
        inp.classList.remove('is-wrong', 'is-invalid');
        if (run && ['answering', 'hint'].includes(run.phase)) persistRun();
        if (run && run.phase === 'hint') {
          run.editedSinceMiss = true;
          clearAutoCheck();
          setAutoLine('hintstate', autoStateForInputs(getInputs()) === 'ready'
            ? 'Edited — press Enter to check (auto-check paused after a miss)'
            : 'Edit your answer, then press Enter to check (auto-check paused after a miss)');
        } else if (run && run.phase === 'answering') scheduleAutoCheck();
      });
      inp.addEventListener('keydown', (e) => {
        // keep native Tab/Shift+Tab and let Enter bubble to the form
        if (e.key === 'Enter') return;
        if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
          // Left/Right move the caret; Up/Down jump between fields
          const idx = Number(inp.dataset.idx);
          const nextIdx = e.key === 'ArrowDown' ? Math.min(inputs.length - 1, idx + 1) : Math.max(0, idx - 1);
          if (nextIdx !== idx) { e.preventDefault(); focusField(nextIdx); }
        }
      });
    });
    setupTokensAndDrops(card, inputs);
    setupRowDrag(card);
    card.querySelector('#blitz-hint-btn')?.addEventListener('click', () => toggleHint());
    refreshHintUI();
    setTimeout(() => {
      if (run && !run.ended && (run.phase === 'answering' || run.phase === 'hint')) inputs[0]?.focus({ preventScroll: true });
    }, 20);
    persistRun();
  }

  function focusField(idx) {
    const inputs = getInputs();
    const inp = inputs[idx];
    if (!inp) return;
    try { inp.focus({ preventScroll: true }); inp.select(); } catch { inp.focus(); }
  }

  function allFieldsComplete() {
    const inputs = getInputs();
    if (!inputs.length) return false;
    return autoStateForInputs(inputs) === 'ready';
  }

  function clearAutoCheck() {
    if (run?.autoTimer) { clearTimeout(run.autoTimer); run.autoTimer = null; }
  }

  function scheduleAutoCheck() {
    if (!run || run.ended) return;
    // Auto-check runs on a fresh task only; after a miss wait for edit + Enter.
    if (run.phase !== 'answering') {
      clearAutoCheck();
      if (run.phase === 'hint') setAutoLine('hintstate', 'Edit your answer, then press Enter to check (auto-check paused after a miss)');
      return;
    }
    clearAutoCheck();
    const inputs = getInputs();
    const state = autoStateForInputs(inputs);
    if (state === 'empty') {
      setAutoLine('idle', inputs.length > 1
        ? `Keys ${fieldKeyFor(0)}–${fieldKeyFor(inputs.length - 1)} or 1–${Math.min(9, inputs.length)} jump · empty cells = 0 · H hint`
        : 'Type the value (empty = 0) · H hint');
      return;
    }
    if (state === 'pending') {
      // Still matches the initial symbols of a correct answer (or a nonzero
      // cell is not filled yet): never fail in the middle of typing.
      const empty = inputs.filter((i) => !i.value.trim()).length;
      setAutoLine('idle', inputs.length > 1
        ? `Keep typing… ${inputs.length - empty} of ${inputs.length} cells filled · empty cells = 0`
        : 'Keep typing… empty = 0 · Enter checks');
      return;
    }
    setAutoLine('arming', `Ready — checking in ${(AUTO_CHECK_MS / 1000).toFixed(1)}s · press Enter now`);
    run.autoTimer = setTimeout(() => {
      run.autoTimer = null;
      if (run && !run.ended && run.phase === 'answering' && autoStateForInputs(getInputs()) === 'ready') submitAnswer(true);
    }, AUTO_CHECK_MS);
  }

  async function submitAnswer(auto = false) {
    if (!run || run.ended) return;
    if (!['answering', 'hint'].includes(run.phase)) return;
    clearAutoCheck();
    const inputs = getInputs();
    if (!inputs.length) return;
    if (run.phase === 'hint' && !run.editedSinceMiss) {
      setAutoLine('hintstate', 'Edit your answer, then press Enter to check (auto-check paused after a miss)');
      focusField(0);
      return;
    }
    const rawValues = inputs.map((i) => i.value.trim());
    const invalidIdx = rawValues.findIndex((v) => v !== '' && !isCompleteNumber(v));
    if (invalidIdx >= 0) {
      inputs.forEach((inp, i) => {
        inp.classList.toggle('is-invalid', i === invalidIdx);
        if (i === invalidIdx) inp.focus();
      });
      setAutoLine('idle', 'Finish that number first — auto-check will resume.');
      return;
    }
    // Empty cells assume value 0.
    const answer = rawValues.map((v) => (v === '' ? '0' : v));
    run.phase = 'checking';
    inputs.forEach((inp) => { inp.disabled = true; inp.classList.remove('is-invalid', 'is-drop-target'); });
    setAutoLine('checking', auto ? 'Auto-checking…' : 'Checking…');
    const elapsed = Math.max(1, Math.min(3_600_000, Math.round(performance.now() - run.taskShownAt)));
    try {
      const res = await apiPost('/api/blitz/answer', {
        session_id: run.sessionId, task_id: run.task.id, answer, elapsed_ms: elapsed,
      });
      if (!run || run.ended || run.destroyed) return;
      handleAnswer(res, answer, elapsed);
    } catch (err) {
      if (!run || run.ended || run.destroyed) return;
      run.phase = run.editablePhase;
      inputs.forEach((inp) => { inp.disabled = false; });
      setAutoLine('idle', allFieldsComplete() ? 'Connection hiccup — press Enter to check again.' : 'Connection hiccup — finish the answer and press Enter.');
      toast(err instanceof ApiUnavailableError ? 'Rust backend is offline — restart it and try again.' : (err.message || 'Could not check that answer.'), 'error');
    }
  }

  function renderAttemptPanel({ correct, title, meta = '', body = '', solution = '', tone = 'ok', nextHint = '' }) {
    const el = root.querySelector('#blitz-feedback');
    if (!el) return;
    el.hidden = false;
    el.className = `blitz-feedback is-${tone}`;
    el.innerHTML = `
      <div class="fb-head">
        <span class="fb-ico">${icon(correct ? 'check' : tone === 'solution' ? 'bulb' : 'bulb', 16, 2.4)}</span>
        <strong>${esc(title)}</strong>
        ${meta ? `<span class="fb-meta">${meta}</span>` : ''}
        ${nextHint ? `<span class="fb-next">${nextHint}</span>` : ''}
      </div>
      ${body ? `<div class="fb-body">${body}</div>` : ''}
      ${solution ? `<div class="fb-solution">${solution}</div>` : ''}
    `;
    persistRun();
  }

  function applyStats(res) {
    run.stats = {
      solved: res.solved, firstTrySolved: res.first_try_solved, attempts: res.attempts, accuracy: res.accuracy,
      combo: res.combo, bestCombo: res.best_combo, xp: res.xp_total, level: res.level, levelStreak: res.level_streak,
    };
  }

  function handleAnswer(res, answer, elapsed) {
    if (!run) return;
    if (res.late || res.finished) { finishRun(); return; }
    const prevLevel = run.stats.level;
    applyStats(res);
    const task = run.task;
    const card = root.querySelector('#blitz-card');
    const inputs = getInputs();

    if (!res.correct) {
      // -------- Miss: hint stays, task stays, fields become editable again --------
      run.timeline.push({ kind: task.kind, title: task.title, correct: false, ms: elapsed, xp: 0, answer, task });
      const existing = run.missMap.get(task.id);
      const wrongAnswers = existing ? [...existing.wrongAnswers, answer.join(', ')] : [answer.join(', ')];
      run.missMap.set(task.id, {
        task,
        order: existing?.order ?? run.missMap.size,
        wrongAnswers,
        hint: res.hint,
        expected: res.show_solution ? res.expected : existing?.expected,
        explanation: res.show_solution ? res.explanation : existing?.explanation,
        attempts: res.attempts_on_task,
        solvedLater: existing?.solvedLater || false,
      });
      renderHud();
      renderRail(false);
      renderSide();
      renderTempo();
      run.phase = 'hint';
      run.editablePhase = 'hint';
      run.editedSinceMiss = false;
      run.taskShownAt = performance.now(); // time the retry attempt from here
      if (card) { card.dataset.phase = 'hint'; card.classList.remove('is-correct'); card.classList.add('is-hint'); }
      inputs.forEach((inp) => { inp.disabled = false; inp.classList.add('is-wrong'); });
      const solutionBlock = res.show_solution
        ? `<div class="fb-solution"><span class="mini-label">WORKED ANSWER</span><div class="fb-answer">Answer: <strong>${esc(fmtExpected(res.expected))}</strong></div><p>${esc(res.explanation)}</p></div>`
        : '';
      renderAttemptPanel({
        correct: false,
        tone: res.show_solution ? 'solution' : 'hint',
        title: res.show_solution ? 'Worked answer unlocked — type it in to finish' : 'Not quite — here’s a quick nudge',
        meta: `<span class="fb-combo-lost">Combo reset</span>`,
        body: res.show_solution ? '' : esc(res.hint),
        solution: solutionBlock || (res.show_solution ? '' : ''),
        nextHint: 'task stays open · edit then Enter to check',
      });
      setAutoLine('hintstate', 'Edit your answer, then press Enter to check (auto-check paused after a miss)');
      focusField(0);
      return;
    }

    // -------- Correct: solved, next task generated by Rust --------
    const firstTry = res.attempts_on_task === 1;
    run.timeline.push({ kind: task.kind, title: task.title, correct: true, ms: elapsed, xp: res.xp_gained, answer, expected: res.expected, explanation: res.explanation, attempts: res.attempts_on_task, task });
    run.solveOrder += 1;
    run.solvedTimeline.push({ kind: task.kind, title: task.title, ms: elapsed, attempts: res.attempts_on_task, firstTry, xp: res.xp_gained, task });
    if (run.missMap.has(task.id)) {
      const miss = run.missMap.get(task.id);
      miss.expected = res.expected;
      miss.explanation = res.explanation;
      miss.solvedLater = true;
      miss.finalAnswer = answer.join(', ');
      miss.totalAttempts = res.attempts_on_task;
    }
    run.phase = 'success';
    run.nextTask = res.next_task || null;
    run.nextTaskPreview = null;
    if (card) { card.dataset.phase = 'success'; card.classList.remove('is-hint'); card.classList.add('is-correct'); }
    inputs.forEach((inp) => { inp.disabled = true; inp.classList.remove('is-wrong'); });
    renderHud();
    renderRail(true);
    renderSide();
    renderTempo();
    setAutoLine('checking', 'Solved! Loading the next task…');
    const xpBadge = res.xp_gained > 0 ? `<span class="fb-xp">+${res.xp_gained} XP</span>` : '';
    const comboBadge = (!firstTry || res.combo >= 2) ? (firstTry ? `<span class="fb-combo">${icon('flame', 13)} ×${res.combo} combo</span>` : '<span class="fb-combo">first-try bonus missed · +5 XP for solving</span>') : '';
    const headTitle = firstTry ? 'Correct!' : 'Solved — hint applied.';
    renderAttemptPanel({
      correct: true,
      tone: 'ok',
      title: headTitle,
      meta: `${xpBadge}${comboBadge}`,
      body: `<span class="fb-checkmark">${esc(res.explanation)}</span>`,
      nextHint: 'Enter for next →',
    });
    root.querySelector('#blitz-feedback')?.addEventListener('click', () => advancePending(), { once: true });
    if (res.solved > 0 && res.solved % 5 === 0) toast(`Checkpoint — ${res.solved} tasks solved!`, 'success');
    if (res.level > prevLevel) toast(`Tier up — Tier ${res.level} · ${TIER_NAMES[res.level - 1]}!`, 'success');
    if (run.advanceTimer) clearTimeout(run.advanceTimer);
    run.advanceTimer = setTimeout(advancePending, firstTry ? 680 : 860);
  }

  function advancePending() {
    if (!run || run.ended || run.phase !== 'success') return;
    if (run.advanceTimer) { clearTimeout(run.advanceTimer); run.advanceTimer = null; }
    const next = run.nextTask;
    run.nextTask = null;
    if (!next) { finishRun(); return; }
    showTask(next);
  }

  async function finishRun() {
    if (!run || run.ended) return;
    run.ended = true;
    run.phase = 'ending';
    clearSession('blitz');
    clearAutoCheck();
    if (run.advanceTimer) { clearTimeout(run.advanceTimer); run.advanceTimer = null; }
    if (run.timerInt) { clearInterval(run.timerInt); run.timerInt = null; }
    const inputs = getInputs();
    inputs.forEach((inp) => { inp.disabled = true; });
    setAutoLine('checking', 'Time! Tallying your run…');
    const el = root.querySelector('#blitz-feedback');
    if (el) {
      el.hidden = false;
      el.className = 'blitz-feedback is-finishing';
      el.innerHTML = `<div class="fb-head"><span class="btn-spinner"></span><strong>Time! Tallying your run…</strong></div>`;
    }
    try {
      const summary = await apiPost('/api/blitz/finish', { session_id: run.sessionId });
      if (destroyed || !run || run.destroyed) return;
      const saveRes = saveBlitzRun({
        mode: summary.mode, solved: summary.solved, attempts: summary.attempts, accuracy: summary.accuracy,
        bestCombo: summary.best_combo, xp: summary.xp, durationSecs: summary.duration_secs,
      });
      run.saveRes = saveRes;
      run.summary = summary;
      renderSummary(summary, run);
    } catch (err) {
      if (destroyed || !run || run.destroyed) return;
      renderFinishError(err);
    }
  }

  function renderFinishError(err) {
    stopRun();
    setOwnKeys(false);
    root.innerHTML = `
      <div class="view marathons-view arena-error-view">
        <div class="backend-offline">
          <div class="eyebrow">COULD NOT SAVE THE RUN</div>
          <h2>The final tally did not reach the server.</h2>
          <p>${esc(err.message || String(err))}</p>
        </div>
        <div class="error-actions">
          <button class="btn btn-primary" id="arena-finish-retry">${icon('reset', 15)} Back to Arena</button>
        </div>
      </div>`;
    root.querySelector('#arena-finish-retry')?.addEventListener('click', () => ctx.navigate('marathons'));
  }

  function confirmExit() {
    if (!run) { ctx.navigate('marathons'); return; }
    if (!run.timeline.length) { clearSession('blitz'); ctx.navigate('marathons'); return; }
    openModal(`
      <div class="confirm-card">
        <div class="confirm-icon">${icon('clockFast', 22)}</div>
        <h2 id="confirm-exit-title">Leave this blitz?</h2>
        <p>Your ${run.stats.solved} solved task${run.stats.solved === 1 ? '' : 's'} in this run will not be saved. The clock keeps running until you decide.</p>
        <div class="confirm-actions">
          <button class="btn btn-ghost" data-exit="stay">Keep going</button>
          <button class="btn btn-primary" data-exit="leave">Leave blitz</button>
        </div>
      </div>
    `, {
      className: 'modal-confirm', labelledBy: 'confirm-exit-title',
      onMount: (card) => {
        card.querySelector('[data-exit="stay"]').addEventListener('click', closeModal);
        card.querySelector('[data-exit="leave"]').addEventListener('click', () => { closeModal(); clearSession('blitz'); ctx.navigate('marathons'); });
      },
    });
  }

  // -------------------------------------------------------------------------
  // Summary
  // -------------------------------------------------------------------------
  function renderSummary(summary, runData) {
    stopRun();
    setOwnKeys(true);
    const meta = BLITZ_META[summary.mode] || BLITZ_META.gauss;
    const save = runData.saveRes || { isBest: false, prevBest: null };
    const solvedLog = runData.solvedTimeline || [];
    const misses = [...runData.missMap.values()].sort((a, b) => a.order - b.order);
    const maxKindAttempts = Math.max(1, ...(summary.by_kind || []).map((k) => k.attempts));
    const maxMs = Math.max(1000, ...solvedLog.map((t) => t.ms));
    const durationText = summary.duration_secs % 60 === 0 ? `${summary.duration_secs / 60} minute` : formatDurationLabel(summary.duration_secs);
    const elapsedRounded = Math.round(summary.elapsed_secs);
    const elapsedLabel = elapsedRounded >= 60 ? `${Math.floor(elapsedRounded / 60)}m ${String(elapsedRounded % 60).padStart(2, '0')}s` : `${elapsedRounded}s`;
    const firstTry = summary.first_try_solved ?? solvedLog.filter((t) => t.firstTry).length;
    const missLine = misses.length === 0
      ? (summary.solved > 0 ? 'A clean sheet — no hints needed, every solved task was first-try.' : 'No solved tasks yet — start the next run and set a baseline.')
      : (misses.length === 1 ? '1 task needed a hint and is broken down below.' : `${misses.length} tasks needed hints and are broken down below.`);
    const bestNote = save.isBest
      ? (save.prevBest ? `New personal best · +${Math.max(0, summary.solved - save.prevBest.solved)} solved` : 'First personal best')
      : (save.prevBest ? `Best: ${save.prevBest.solved} solved` : '');

    root.innerHTML = `
      <div class="view blitz-summary-view" style="--mc:${meta.color}">
        <header class="bs-top">
          <button class="session-back" id="bs-back">${icon('arrowLeft', 17)}<span>Marathon Arena</span></button>
          <div class="eyebrow">MARATHON COMPLETE · ${esc(meta.name.toUpperCase())} · ${durationText.toUpperCase()}</div>
          <div class="bs-top-actions">
            <button class="btn btn-ghost btn-sm" id="bs-exams">${icon('trophy', 15)} Exam Hall</button>
            <button class="btn btn-primary btn-sm" id="bs-retry">${icon('reset', 14)} Run it back</button>
          </div>
        </header>

        <section class="bs-hero" data-tier="${esc(summary.rank_tier)}">
          <div class="bs-rank">
            <div class="bs-medal"><span class="medal-ring"></span>${icon(meta.icon, 36)}</div>
            <div class="eyebrow">${summary.attempts} SUBMISSIONS · ${summary.solved} TASKS SOLVED · TIER ${summary.level} REACHED</div>
            <h1>${esc(summary.rank)}</h1>
            <p>${esc(meta.name)} wrapped in ${elapsedLabel}. ${esc(missLine)}</p>
            ${bestNote ? `<span class="bs-best-chip">${icon('star', 13)} ${esc(bestNote)}</span>` : ''}
          </div>
          <div class="bs-stats">
            <div class="bs-stat big"><span>Solved</span><strong>${summary.solved}</strong><small>${summary.attempts} submission${summary.attempts === 1 ? '' : 's'}</small></div>
            <div class="bs-stat"><span>First-try solves</span><strong>${firstTry}</strong><small>${summary.solved ? `${firstTry} of ${summary.solved} tasks` : 'no tasks solved yet'}</small></div>
            <div class="bs-stat"><span>Accuracy</span><strong>${fmtPct(summary.accuracy, 1)}</strong><small>solved ÷ submissions</small></div>
            <div class="bs-stat"><span>Best combo</span><strong>×${summary.best_combo}</strong><small>consecutive first-try solves</small></div>
            <div class="bs-stat"><span>Avg / solved task</span><strong>${summary.avg_time_ms ? (summary.avg_time_ms / 1000).toFixed(1) : '0'}s</strong><small>includes hint retries</small></div>
            <div class="bs-stat xp"><span>XP earned</span><strong>+${summary.xp}</strong><small>added to profile</small></div>
          </div>
        </section>

        <section class="bs-card bs-timeline-card">
          <div class="bs-card-head">
            <div><div class="eyebrow">SOLVED TASK TIMELINE</div><h3>${summary.solved} task${summary.solved === 1 ? '' : 's'} solved, one green block each</h3></div>
            <div class="bs-legend"><span><i class="lg ok"></i>solved (taller = faster)</span><span><i class="lg hintkey"></i>number = attempts</span></div>
          </div>
          ${solvedLog.length ? `<div class="bs-timeline">${solvedLog.map((t, i) => {
            const h = Math.max(24, Math.min(100, Math.round(20 + 80 * (1 - Math.min(1, t.ms / maxMs)))));
            return `<div class="bs-tl-col is-ok ${t.attempts > 1 ? 'had-hint' : ''}" title="Task ${i + 1}: ${esc(t.title)} · ${(t.ms / 1000).toFixed(1)}s · ${t.attempts} attempt${t.attempts === 1 ? '' : 's'} · ${t.firstTry ? 'first-try' : 'hint used'}">
              <span class="bs-tl-bar" style="height:${h}%">${t.attempts > 1 ? `<i>${t.attempts}</i>` : ''}</span>
              <span class="bs-tl-num">${i + 1}</span>
            </div>`;
          }).join('')}</div>` : `<div class="bs-empty">No solved tasks this run. Start a fresh blitz and put a first block on the timeline.</div>`}
        </section>

        <div class="bs-columns">
          <section class="bs-card">
            <div class="bs-card-head"><div><div class="eyebrow">SKILL SPLIT</div><h3>By task type</h3></div></div>
            ${(summary.by_kind || []).length ? `<div class="bs-kinds">${summary.by_kind.map((k) => {
              return `<div class="bs-kind">
                <div class="bs-kind-top"><strong>${esc(k.label)}</strong><span>${k.correct}/${k.attempts} solved · ${fmtPct(k.accuracy)} · ${k.avg_time_ms ? (k.avg_time_ms / 1000).toFixed(1) + 's avg' : '—'}</span></div>
                <div class="bs-kind-bar" style="--w:${Math.round((k.attempts / maxKindAttempts) * 100)}%"><span style="width:${Math.max(0, Math.min(100, (k.correct / k.attempts) * 100))}%"></span></div>
              </div>`;
            }).join('')}</div>` : `<div class="bs-empty">Solve a few tasks to see your skill split.</div>`}
            <div class="bs-targets">
              ${['bronze', 'silver', 'gold'].map((tier) => {
                const val = summary.targets[tier];
                const reached = summary.solved >= val;
                return `<div class="bs-target ${reached ? 'is-reached' : ''}"><span class="target-medal">${icon(reached ? 'check' : 'star', 14)}</span><div><strong>${tier[0].toUpperCase() + tier.slice(1)} pace</strong><small>${val} solved</small></div><span class="target-status">${reached ? 'reached' : `${Math.max(0, val - summary.solved)} to go`}</span></div>`;
              }).join('')}
            </div>
          </section>
          <section class="bs-card coach-card">
            <div class="bs-card-head"><div><div class="eyebrow">COACH'S NOTES</div><h3>What to do next</h3></div></div>
            <div class="bs-coach">${(summary.coach || []).map((line, i) => `<div class="coach-line"><span class="coach-ico">${icon(i === 0 ? 'bulb' : i === 1 ? 'target' : 'spark', 16)}</span><p>${esc(line)}</p></div>`).join('')}</div>
            <div class="coach-actions">
              <button class="btn btn-primary" id="bs-gauntlet">${icon('bolt', 15)} Try Operative Gauntlet</button>
              <button class="btn btn-ghost" id="bs-another">${icon('layers', 15)} All marathons</button>
            </div>
          </section>
        </div>

        <section class="bs-card bs-review">
          <div class="bs-card-head">
            <div><div class="eyebrow">WORKED REVIEW</div><h3>Tasks that needed a hint <span class="bs-count">${misses.length}</span></h3></div>
            ${misses.length ? '<span class="bs-review-note">Hints, answers and worked steps from the Rust engine</span>' : ''}
          </div>
          ${misses.length ? `<div class="bs-misses">${misses.map((m) => `
            <div class="bs-miss">
              <div class="bs-miss-head"><span class="miss-ico">${icon('bulb', 16)}</span><strong>${esc(m.task.title)}</strong><span class="miss-seq">Task ${m.order + 1}</span><span class="miss-time">${m.solvedLater ? `solved in ${m.totalAttempts || m.attempts} attempts` : 'not solved before time ran out'}</span></div>
              <div class="bs-miss-grid">
                <div class="bs-miss-q">${taskDisplayHTML(m.task)}</div>
                <div class="bs-miss-a"><span>Your answer${m.wrongAnswers.length > 1 ? 's' : ''} <strong>${esc(m.wrongAnswers.join(' → '))}</strong></span><span>Correct answer <strong>${m.expected ? esc(fmtExpected(m.expected)) : 'locked'}</strong></span></div>
              </div>
              <p class="bs-miss-exp"><b>Hint:</b> ${esc(m.hint)}${m.explanation ? `<br><b>Worked:</b> ${esc(m.explanation)}` : ''}</p>
            </div>`).join('')}</div>` : `<div class="bs-mastery">${icon('trophy', 22)}<div><strong>${summary.solved > 0 ? 'No hints needed — every solved task was first-try.' : 'Nothing to review yet.'}</strong><span>${summary.solved > 0 ? 'Push into a longer round or the Operative Gauntlet for a fresh challenge.' : 'Solve at least one task to populate your review.'}</span></div></div>`}
        </section>

        <div class="bs-bottom-actions">
          <button class="btn btn-ghost btn-lg" id="bs-bottom-back">${icon('arrowLeft', 16)} Back to Arena</button>
          <button class="btn btn-ghost btn-lg" id="bs-bottom-exams">${icon('trophy', 16)} Sit a mock exam</button>
          <button class="btn btn-primary btn-lg" id="bs-bottom-retry">${icon('reset', 16)} Run it back</button>
        </div>
      </div>
    `;

    root.querySelector('#bs-back')?.addEventListener('click', () => ctx.navigate('marathons'));
    root.querySelector('#bs-retry')?.addEventListener('click', () => ctx.navigate('marathons', { mode: summary.mode }));
    root.querySelector('#bs-bottom-retry')?.addEventListener('click', () => ctx.navigate('marathons', { mode: summary.mode }));
    root.querySelector('#bs-exams')?.addEventListener('click', () => ctx.navigate('exams'));
    root.querySelector('#bs-bottom-exams')?.addEventListener('click', () => ctx.navigate('exams'));
    root.querySelector('#bs-gauntlet')?.addEventListener('click', () => ctx.navigate('marathons', { mode: 'gauntlet' }));
    root.querySelector('#bs-another')?.addEventListener('click', () => ctx.navigate('marathons'));
    root.querySelector('#bs-bottom-back')?.addEventListener('click', () => ctx.navigate('marathons'));
    window.scrollTo({ top: 0, behavior: 'smooth' });
  }

  // -------------------------------------------------------------------------
  // Keyboard hook: Enter, letter-field jumps, PageUp/PageDown playbook
  // -------------------------------------------------------------------------
  function onKeyDown(e) {
    if (destroyed || !run || isModalOpen()) return;
    if (run.ended) return;
    const t = e.target;
    const onControl = t && t.closest && t.closest('button, a, [role="button"]');
    const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT');
    // Playbook page hotkeys are always available
    if (e.key === 'PageDown' || e.key === 'PageUp') {
      if (run.phase === 'ending') return;
      e.preventDefault();
      setPlaybookPage(run.playbookIdx + (e.key === 'PageDown' ? 1 : -1));
      return;
    }
    if (e.key === 'Escape' && ['answering', 'hint'].includes(run.phase)) {
      confirmExit();
      return;
    }
    if ((e.key === 'h' || e.key === 'H') && !e.ctrlKey && !e.metaKey && !e.altKey) {
      if (run.task?.hint && ['answering', 'hint', 'checking'].includes(run.phase)) {
        e.preventDefault();
        toggleHint();
      }
      return;
    }
    // Enter: check immediately (including inside any answer cell), or advance
    // after a correct answer. Controls keep their native Enter activation.
    if (e.key === 'Enter') {
      if (run.phase === 'success') {
        if (onControl && !t.classList?.contains('blitz-input')) return;
        e.preventDefault();
        advancePending();
        return;
      }
      if (run.phase === 'answering' || run.phase === 'hint') {
        if (onControl && !t.classList?.contains('blitz-input')) return;
        e.preventDefault();
        submitAnswer(false);
      }
      return;
    }
    // Field keys follow QWERTY layout order (Q, W, E, R, …) with digit-row
    // aliases 1, 2, 3, … . Digits stay literal while typing inside a cell.
    if (['answering', 'hint'].includes(run.phase) && !e.ctrlKey && !e.metaKey && !e.altKey && /^[a-zA-Z0-9]$/.test(e.key)) {
      if (typing && /^[0-9]$/.test(e.key)) return;
      const idx = fieldIndexForKey(e.key);
      const inputs = getInputs();
      if (idx >= 0 && idx < inputs.length) {
        e.preventDefault();
        focusField(idx);
      }
    }
  }
  window.addEventListener('keydown', onKeyDown);

  // -------------------------------------------------------------------------
  // Initial render / auto-start from query (?mode=gauss&duration=300)
  // -------------------------------------------------------------------------
  const autoMode = ctx.params?.mode;
  const customDuration = Number(ctx.params?.duration);
  if (autoMode && BLITZ_MODE_IDS.includes(autoMode)) {
    history.replaceState(null, '', '#/marathons');
    const autoDuration = Number.isFinite(customDuration) && customDuration >= 10 && customDuration <= 1800
      ? Math.round(customDuration) : selectedDuration;
    startRun(autoMode, autoDuration);
  } else {
    const savedRun = (() => { const s = loadSession('blitz'); return s && s.v === 1 ? s : null; })();
    if (savedRun && savedRun.sessionId && BLITZ_MODE_IDS.includes(savedRun.mode) && savedRun.task && Number.isFinite(savedRun.endAt) && savedRun.endAt > Date.now()) {
      beginRun(savedRun.mode, { session_id: savedRun.sessionId, duration_secs: savedRun.durationSecs, task: savedRun.task }, savedRun);
    } else {
      if (savedRun) clearSession('blitz');
      renderHub();
    }
  }

  return function cleanup() {
    destroyed = true;
    window.removeEventListener('keydown', onKeyDown);
    stopRun();
  };
}
