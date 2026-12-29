/**
 * Geometry Lab — draggable triangle with centres, cevians and Euler line;
 * segment division by ratio; conic analyser; plane normal form with a new
 * basis. Drills cover triangles, section formula, curves and planes.
 */
import { icon } from '../icons.js';
import { labHeader, fmt, clamp } from './shared.js';
import { DrillRunner } from './drill.js';
import { mountAnimation } from '../animations/index.js';

const DEG = Math.PI / 180;
const sub = (a, b) => [a[0] - b[0], a[1] - b[1]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
const cross2 = (a, b) => a[0] * b[1] - a[1] * b[0];
const d2 = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
const cm = (v) => `(${fmt(v[0], 2)}, ${fmt(v[1], 2)})`;
const c3 = (v) => `(${fmt(v[0], 2)}, ${fmt(v[1], 2)}, ${fmt(v[2], 2)})`;
const deg = (rad) => rad / DEG;

function angleAt(P, Q, R) {
  const u = sub(Q, P), v = sub(R, P);
  const lu = Math.hypot(u[0], u[1]), lv = Math.hypot(v[0], v[1]);
  if (lu < 1e-9 || lv < 1e-9) return 0;
  return deg(Math.acos(clamp(dot(u, v) / (lu * lv), -1, 1)));
}
function footOnLine(P, X, Y) {
  const d = sub(Y, X);
  const dd = dot(d, d);
  if (dd < 1e-12) return [...X];
  const t = dot(sub(P, X), d) / dd;
  return [X[0] + t * d[0], X[1] + t * d[1]];
}
function centroidOf(A, B, C) { return [(A[0] + B[0] + C[0]) / 3, (A[1] + B[1] + C[1]) / 3]; }
function incenterOf(A, B, C) {
  const a = d2(B, C), b = d2(C, A), c = d2(A, B), p = a + b + c;
  return [(a * A[0] + b * B[0] + c * C[0]) / p, (a * A[1] + b * B[1] + c * C[1]) / p];
}
function circumcenterOf(A, B, C) {
  const d = 2 * (A[0] * (B[1] - C[1]) + B[0] * (C[1] - A[1]) + C[0] * (A[1] - B[1]));
  if (Math.abs(d) < 1e-9) return null;
  const a2 = A[0] * A[0] + A[1] * A[1], b2 = B[0] * B[0] + B[1] * B[1], c2 = C[0] * C[0] + C[1] * C[1];
  return [
    (a2 * (B[1] - C[1]) + b2 * (C[1] - A[1]) + c2 * (A[1] - B[1])) / d,
    (a2 * (C[0] - B[0]) + b2 * (A[0] - C[0]) + c2 * (B[0] - A[0])) / d,
  ];
}
function solveTriangle(T) {
  const { A, B, C } = T;
  const a = d2(B, C), b = d2(C, A), c = d2(A, B);
  const area = Math.abs(cross2(sub(B, A), sub(C, A))) / 2;
  const G = centroidOf(A, B, C);
  const O = circumcenterOf(A, B, C);
  const H = O ? [A[0] + B[0] + C[0] - 2 * O[0], A[1] + B[1] + C[1] - 2 * O[1]] : null;
  const I = area > 1e-6 ? incenterOf(A, B, C) : null;
  const R = O ? d2(O, A) : 0;
  const r = area > 1e-6 ? area / ((a + b + c) / 2) : 0;
  const D_A = area > 1e-6 ? [(b * B[0] + c * C[0]) / (b + c), (b * B[1] + c * C[1]) / (b + c)] : null;
  const D_B = area > 1e-6 ? [(a * A[0] + c * C[0]) / (a + c), (a * A[1] + c * C[1]) / (a + c)] : null;
  const D_C = area > 1e-6 ? [(a * A[0] + b * B[0]) / (a + b), (a * A[1] + b * B[1]) / (a + b)] : null;
  return {
    a, b, c, area, G, O, H, I, R, r, D_A, D_B, D_C, degenerate: area < 0.05,
    angles: { A: angleAt(A, B, C), B: angleAt(B, C, A), C: angleAt(C, A, B) },
    mid: { BC: [(B[0] + C[0]) / 2, (B[1] + C[1]) / 2], CA: [(C[0] + A[0]) / 2, (C[1] + A[1]) / 2], AB: [(A[0] + B[0]) / 2, (A[1] + B[1]) / 2] },
    altFoot: { A: footOnLine(A, B, C), B: footOnLine(B, C, A), C: footOnLine(C, A, B) },
  };
}

// ===========================================================================
// Drills
// ===========================================================================
const FXY = [{ label: 'x' }, { label: 'y' }];
const FXYZ = [{ label: 'x' }, { label: 'y' }, { label: 'z' }];
const TASKS = {
  triangle: [
    { category: 'TRIANGLE', prompt: '<p>Triangle <span class="tex">ABC</span> has vertices <span class="tex">A(0, 0)</span>, <span class="tex">B(6, 0)</span>, <span class="tex">C(3, 9)</span>. Find its centroid <span class="tex">G</span>.</p>', type: 'numeric', fields: FXY, answer: [3, 3], display: '(3, 3)', hint: 'Average the vertices: G = ((x_A + x_B + x_C)/3, (y_A + y_B + y_C)/3).', solution: 'G = ((0+6+3)/3, (0+0+9)/3) = (3, 3).', explain: 'The centroid is the balance point of the three vertices.', visual: { ws: 'triangle', A: [0, 0], B: [6, 0], C: [3, 9] } },
    { category: 'TRIANGLE', prompt: '<p>A right triangle has legs <span class="tex">6</span> and <span class="tex">8</span>. Find its inradius <span class="tex">r</span>.</p>', type: 'numeric', fields: [{ label: 'r' }], answer: [2], display: '2', hint: 'Hypotenuse c = √(6² + 8²) = 10. For a right triangle r = (a + b − c)/2.', solution: 'r = (6 + 8 − 10)/2 = 2.', explain: 'Area = 24 and semiperimeter s = 12, so r = Area/s = 2.', visual: { ws: 'triangle', A: [1, 1], B: [7, 1], C: [1, 9] } },
    { category: 'TRIANGLE', prompt: '<p>A right triangle has legs <span class="tex">6</span> and <span class="tex">8</span>. Find its circumradius <span class="tex">R</span>.</p>', type: 'numeric', fields: [{ label: 'R' }], answer: [5], display: '5', hint: 'Hypotenuse c = √(6² + 8²) = 10. The circumcentre of a right triangle is the midpoint of the hypotenuse: R = c/2.', solution: 'c = 10 → R = 5.', explain: 'Thales: the hypotenuse is a diameter of the circumcircle.', visual: { ws: 'triangle', A: [1, 1], B: [7, 1], C: [1, 9] } },
    { category: 'TRIANGLE', prompt: '<p>Triangle <span class="tex">ABC</span> has <span class="tex">A(0, 0)</span>, <span class="tex">B(6, 0)</span>, <span class="tex">C(0, 8)</span>. The right angle is at A. Find its circumcentre <span class="tex">O</span>.</p>', type: 'numeric', fields: FXY, answer: [3, 4], display: '(3, 4)', hint: 'For a right triangle, O is the midpoint of the hypotenuse — here BC.', solution: 'O = ((6+0)/2, (0+8)/2) = (3, 4). Its distance to A, B and C is 5.', explain: 'R = 5 = half the hypotenuse BC = 10.', visual: { ws: 'triangle', A: [0, 0], B: [6, 0], C: [0, 8] } },
    { category: 'TRIANGLE', prompt: '<p>In triangle <span class="tex">ABC</span>, <span class="tex">AB = 4</span>, <span class="tex">AC = 8</span> and <span class="tex">BC = 9</span>. The bisector from A meets BC at D. Find <span class="tex">BD</span>.</p>', type: 'numeric', fields: [{ label: 'BD' }], answer: [3], display: '3', hint: 'Angle-bisector theorem: BD/DC = AB/AC = 4/8 = 1/2. Also BD + DC = 9.', solution: 'BD = BC · AB/(AB + AC) = 9 · 4/12 = 3 (and DC = 6).', explain: 'The bisector divides the opposite side in the ratio of the adjacent sides.', visual: { ws: 'triangle', A: [2.83, 4.56], B: [1, 1], C: [10, 1], toggles: { bisectors: true } } },
    { category: 'TRIANGLE', prompt: '<p>On the Euler line of a triangle, <span class="tex">O</span> is the circumcentre, <span class="tex">G</span> the centroid and <span class="tex">H</span> the orthocentre. What is <span class="tex">OG : GH</span>?</p>', type: 'choice', options: ['<span class="tex">1 : 2</span>', '<span class="tex">1 : 1</span>', '<span class="tex">2 : 1</span>', '<span class="tex">1 : 3</span>'], correct: 0, hint: 'G lies between O and H, one third of the way from O to H.', solution: 'OG : GH = 1 : 2, and H = A + B + C − 2O.', explain: 'The centroid trisects the Euler segment OH.', visual: { ws: 'triangle', toggles: { euler: true, medians: true } } },
    { category: 'TRIANGLE', prompt: '<p>For a right triangle with legs <span class="tex">a, b</span> and hypotenuse <span class="tex">c</span>, the inradius is:</p>', type: 'choice', options: ['<span class="tex">(a + b − c)/2</span>', '<span class="tex">(a + b + c)/2</span>', '<span class="tex">c/2</span>', '<span class="tex">ab/c</span>'], correct: 0, hint: 'Use r = Area/s with Area = ab/2 and s = (a + b + c)/2; also a² + b² = c².', solution: 'r = Area/s = (ab)/(a + b + c) = (a + b − c)/2 after using a² + b² = c².', explain: 'Check 6–8–10: (6 + 8 − 10)/2 = 2 ✓', visual: { ws: 'triangle', A: [1, 1], B: [7, 1], C: [1, 9], toggles: { incircle: true } } },
  ],
  section: [
    { category: 'SECTION', prompt: '<p>Point <span class="tex">P</span> divides <span class="tex">AB</span> internally with <span class="tex">A(1, 2)</span>, <span class="tex">B(7, 5)</span> and <span class="tex">AP : PB = 2 : 1</span>. Find <span class="tex">P</span>.</p>', type: 'numeric', fields: FXY, answer: [5, 4], display: '(5, 4)', hint: 'P = (n·A + m·B)/(m+n) with m = 2, n = 1. Cross-weight the endpoints.', solution: 'P = (1·(1,2) + 2·(7,5))/3 = (15/3, 12/3) = (5, 4).', explain: 'AP = (4, 2) and PB = (2, 1), so AP : PB = 2 : 1 ✓', visual: { ws: 'segment', A: [1, 2], B: [7, 5], m: 2, n: 1 } },
    { category: 'SECTION', prompt: '<p><span class="tex">P</span> divides <span class="tex">AB</span> with <span class="tex">A(2, 1)</span>, <span class="tex">B(8, 7)</span> and <span class="tex">AP : PB = 1 : 2</span>. Find <span class="tex">P</span>.</p>', type: 'numeric', fields: FXY, answer: [4, 3], display: '(4, 3)', hint: 'Here m = 1, n = 2: P = (2A + 1B)/3.', solution: 'P = (2·(2,1) + 1·(8,7))/3 = (12/3, 9/3) = (4, 3).', explain: 'P is one third of the way from A to B.', visual: { ws: 'segment', A: [2, 1], B: [8, 7], m: 1, n: 2 } },
    { category: 'SECTION', prompt: '<p>Find the midpoint of <span class="tex">A(1, 2)</span> and <span class="tex">B(7, 5)</span>.</p>', type: 'numeric', fields: FXY, answer: [4, 3.5], display: '(4, 3.5)', hint: 'Midpoint = ((x_A + x_B)/2, (y_A + y_B)/2).', solution: 'M = ((1+7)/2, (2+5)/2) = (4, 3.5).', explain: 'The midpoint is the 1 : 1 section point.', visual: { ws: 'segment', A: [1, 2], B: [7, 5], m: 1, n: 1 } },
    { category: 'SECTION', prompt: '<p><span class="tex">A(0, 0)</span>, <span class="tex">B(8, 4)</span>, and <span class="tex">P</span> divides <span class="tex">AB</span> with <span class="tex">AP : PB = 1 : 3</span>. Find <span class="tex">P</span>.</p>', type: 'numeric', fields: FXY, answer: [2, 1], display: '(2, 1)', hint: 'm = 1, n = 3: P = (3A + 1B)/4.', solution: 'P = (3·(0,0) + 1·(8,4))/4 = (2, 1).', explain: 'One quarter of the way from A to B.', visual: { ws: 'segment', A: [0, 0], B: [8, 4], m: 1, n: 3 } },
    { category: 'SECTION', prompt: '<p><span class="tex">A(2, 1)</span>, <span class="tex">B(8, 7)</span>, and <span class="tex">P(4, 3)</span> lies on <span class="tex">AB</span>. What is <span class="tex">AP : PB</span>?</p>', type: 'choice', options: ['<span class="tex">1 : 2</span>', '<span class="tex">2 : 1</span>', '<span class="tex">1 : 3</span>', '<span class="tex">3 : 1</span>'], correct: 0, hint: 'AP = (2, 2) and PB = (4, 4). Compare their lengths.', solution: 'AP = √8 = 2√2 and PB = √32 = 4√2, so AP : PB = 1 : 2.', explain: 'P sits one third of the way along AB.', visual: { ws: 'segment', A: [2, 1], B: [8, 7], m: 1, n: 2 } },
    { category: 'SECTION', prompt: '<p><span class="tex">P</span> divides <span class="tex">A(0, 1)</span> to <span class="tex">B(3, 7)</span> in the ratio <span class="tex">AP : PB = 1 : 2</span>. Find <span class="tex">P</span>.</p>', type: 'numeric', fields: FXY, answer: [1, 3], display: '(1, 3)', hint: 'P = (2A + 1B)/3.', solution: 'P = (2·(0,1) + (3,7))/3 = (3/3, 9/3) = (1, 3).', explain: 'AP : PB = 1 : 2 ✓', visual: { ws: 'segment', A: [0, 1], B: [3, 7], m: 1, n: 2 } },
    { category: 'SECTION', prompt: '<p><span class="tex">A(1, 1)</span>, <span class="tex">B(9, 5)</span>, and <span class="tex">AP : PB = 3 : 1</span>. Find <span class="tex">P</span>.</p>', type: 'numeric', fields: FXY, answer: [7, 4], display: '(7, 4)', hint: 'm = 3, n = 1: P = (1A + 3B)/4 — closer to B because AP is the larger part.', solution: 'P = ((1,1) + 3·(9,5))/4 = (28/4, 16/4) = (7, 4).', explain: 'Check: AP = (6, 3), PB = (2, 1) → 3 : 1 ✓', visual: { ws: 'segment', A: [1, 1], B: [9, 5], m: 3, n: 1 } },
  ],
  curves: [
    { category: 'CURVES', prompt: '<p>Find the centre of the circle <span class="tex">x² + y² − 6x + 4y − 12 = 0</span>.</p>', type: 'numeric', fields: FXY, answer: [3, -2], display: '(3, −2)', hint: 'Complete the square: group x² − 6x = (x − 3)² − 9 and y² + 4y = (y + 2)² − 4.', solution: '(x − 3)² + (y + 2)² = 25 → centre (3, −2), radius 5.', explain: 'Always complete the square for both variables.', visual: { ws: 'conic', type: 'circle', a: 5, b: 3 } },
    { category: 'CURVES', prompt: '<p>Find the radius of the circle <span class="tex">x² + y² + 8x − 2y + 8 = 0</span>.</p>', type: 'numeric', fields: [{ label: 'r' }], answer: [3], display: '3', hint: '(x + 4)² − 16 + (y − 1)² − 1 + 8 = 0 → (x + 4)² + (y − 1)² = 9.', solution: 'Centre (−4, 1), r² = 9 → r = 3.', explain: 'R² = (D/2)² + (E/2)² − F = 16 + 1 − 8 = 9.', visual: { ws: 'conic', type: 'circle', a: 3, b: 3 } },
    { category: 'CURVES', prompt: '<p>For the ellipse <span class="tex">x²/25 + y²/9 = 1</span>, find the focal distance <span class="tex">c</span>.</p>', type: 'numeric', fields: [{ label: 'c' }], answer: [4], display: '4', hint: 'For x²/a² + y²/b² = 1 with a &gt; b, c² = a² − b² = 25 − 9.', solution: 'c² = 16 → c = 4; foci (±4, 0).', explain: 'Here a = 5, b = 3, and 3–4–5 is hiding.', visual: { ws: 'conic', type: 'ellipse', a: 5, b: 3 } },
    { category: 'CURVES', prompt: '<p>For the ellipse <span class="tex">x²/169 + y²/25 = 1</span>, find the focal distance <span class="tex">c</span>.</p>', type: 'numeric', fields: [{ label: 'c' }], answer: [12], display: '12', hint: 'c² = 169 − 25 = 144.', solution: 'c = 12; foci (±12, 0), eccentricity e = 12/13.', explain: 'A 5–12–13 triple scaled by 1.', visual: { ws: 'conic', type: 'ellipse', a: 13, b: 5 } },
    { category: 'CURVES', prompt: '<p>For the hyperbola <span class="tex">x²/9 − y²/16 = 1</span>, find the focal distance <span class="tex">c</span>.</p>', type: 'numeric', fields: [{ label: 'c' }], answer: [5], display: '5', hint: 'For a hyperbola, c² = a² + b² (plus, not minus): 9 + 16.', solution: 'c² = 9 + 16 = 25 → c = 5; foci (±5, 0).', explain: 'Hyperbola: c² = a² + b²; ellipse: c² = a² − b².', visual: { ws: 'conic', type: 'hyperbola', a: 3, b: 4 } },
    { category: 'CURVES', prompt: '<p>The parabola <span class="tex">y² = 12x</span> has focus <span class="tex">(p, 0)</span>. Find <span class="tex">p</span>.</p>', type: 'numeric', fields: [{ label: 'p' }], answer: [3], display: '3', hint: 'Compare with y² = 4px: the coefficient of x is 4p.', solution: '4p = 12 → p = 3; focus (3, 0), directrix x = −3.', explain: 'The latus rectum has length 4p = 12.', visual: { ws: 'conic', type: 'parabola', p: 3 } },
    { category: 'CURVES', prompt: '<p>Which conic is <span class="tex">x²/9 − y²/4 = 1</span>?</p>', type: 'choice', options: ['Hyperbola', 'Ellipse', 'Circle', 'Parabola'], correct: 0, hint: 'The x² and y² terms have opposite signs (one minus).', solution: 'x²/9 − y²/4 = 1 is a hyperbola opening left/right with a = 3, b = 2.', explain: 'Same signs → ellipse (or circle if equal); opposite signs → hyperbola; one squared variable → parabola.' },
    { category: 'CURVES', prompt: '<p>Find the radius of <span class="tex">x² + y² − 4x + 6y + 9 = 0</span>.</p>', type: 'numeric', fields: [{ label: 'r' }], answer: [2], display: '2', hint: '(x − 2)² − 4 + (y + 3)² − 9 + 9 = 0.', solution: '(x − 2)² + (y + 3)² = 4 → r = 2, centre (2, −3).', explain: 'R² = 4 + 9 − 9 = 4.', visual: { ws: 'conic', type: 'circle', a: 2, b: 2 } },
  ],
  plane: [
    { category: 'PLANE', prompt: '<p>Find the distance from the origin to the plane <span class="tex">2x − 3y + 6z = 14</span>.</p>', type: 'numeric', fields: [{ label: 'distance' }], answer: [2], display: '2', hint: 'Normal n = (2, −3, 6), |n| = √(4 + 9 + 36) = 7. Distance = |d|/|n|.', solution: 'distance = 14/7 = 2.', explain: 'Distance = |d| / √(a² + b² + c²).', visual: { ws: 'plane', a: 2, b: -3, c: 6, d: 14 } },
    { category: 'PLANE', prompt: '<p>Find the distance from the origin to <span class="tex">x + 2y + 2z = 9</span>.</p>', type: 'numeric', fields: [{ label: 'distance' }], answer: [3], display: '3', hint: '|n| = √(1 + 4 + 4) = 3.', solution: 'distance = 9/3 = 3.', explain: 'The foot of the perpendicular is (1, 2, 2).', visual: { ws: 'plane', a: 1, b: 2, c: 2, d: 9 } },
    { category: 'PLANE', prompt: '<p>Find the distance from the origin to <span class="tex">3x + 4y = 10</span>.</p>', type: 'numeric', fields: [{ label: 'distance' }], answer: [2], display: '2', hint: 'n = (3, 4, 0), |n| = 5.', solution: 'distance = 10/5 = 2.', explain: 'The plane is vertical (parallel to the z-axis).', visual: { ws: 'plane', a: 3, b: 4, c: 0, d: 10 } },
    { category: 'PLANE', prompt: '<p>Find the distance from the origin to <span class="tex">2x + 6y + 9z = 33</span>.</p>', type: 'numeric', fields: [{ label: 'distance' }], answer: [3], display: '3', hint: '|n| = √(4 + 36 + 81) = √121 = 11.', solution: 'distance = 33/11 = 3.', explain: 'The foot is 3·n/11 = (6/11, 18/11, 27/11).', visual: { ws: 'plane', a: 2, b: 6, c: 9, d: 33 } },
    { category: 'PLANE', prompt: '<p>Which vector is normal to the plane <span class="tex">4x − y + 2z = 7</span>?</p>', type: 'choice', options: ['<span class="tex">(4, −1, 2)</span>', '<span class="tex">(4, 1, 2)</span>', '<span class="tex">(−1, 2, 7)</span>', '<span class="tex">(7, 0, 0)</span>'], correct: 0, hint: 'In ax + by + cz = d, the coefficients (a, b, c) form a normal vector.', solution: 'n = (4, −1, 2) is normal to 4x − y + 2z = 7.', explain: 'The normal is perpendicular to every direction vector in the plane.', visual: { ws: 'plane', a: 4, b: -1, c: 2, d: 7 } },
    { category: 'PLANE', prompt: '<p>Find the distance from the origin to <span class="tex">4x + 4y + 7z = 18</span>.</p>', type: 'numeric', fields: [{ label: 'distance' }], answer: [2], display: '2', hint: '|n| = √(16 + 16 + 49) = √81 = 9.', solution: 'distance = 18/9 = 2.', explain: 'Plane equation in normal form: (4x + 4y + 7z)/9 = 2.', visual: { ws: 'plane', a: 4, b: 4, c: 7, d: 18 } },
    { category: 'PLANE', prompt: '<p>Find the distance from the origin to <span class="tex">2x − 3y + 6z = 35</span>.</p>', type: 'numeric', fields: [{ label: 'distance' }], answer: [5], display: '5', hint: '|n| = √(4 + 9 + 36) = 7.', solution: 'distance = 35/7 = 5.', explain: 'The closest point is 5·(2, −3, 6)/7.', visual: { ws: 'plane', a: 2, b: -3, c: 6, d: 35 } },
    { category: 'PLANE', prompt: '<p>Find the foot of the perpendicular from the origin to <span class="tex">2x + 2y + z = 9</span>.</p>', type: 'numeric', fields: FXYZ, answer: [2, 2, 1], display: '(2, 2, 1)', hint: 'Foot P = d·n/|n|². Here n = (2, 2, 1), |n|² = 9, so P = 9·(2, 2, 1)/9.', solution: 'P = (2, 2, 1). Its distance is 3 and 2·2 + 2·2 + 1 = 9 ✓', explain: 'The foot is the point on the plane closest to the origin.', visual: { ws: 'plane', a: 2, b: 2, c: 1, d: 9 } },
  ],
};

// ===========================================================================
// Lab mount
// ===========================================================================
export function mountGeometryLab(root, ctx, lab) {
  let destroyed = false;
  let animMounted = false;
  let animCleanup = null;
  let category = 'triangle';
  let drag = null;
  let camDrag = null;
  let workspace = 'triangle';

  const tri = {
    A: [1.5, 1], B: [12.5, 1], C: [5.5, 8],
    toggles: { circum: true, incircle: true, medians: true, bisectors: false, altitudes: false, euler: true },
  };
  const seg = { A: [2, 2.5], B: [10, 5], m: 2, n: 1 };
  const conic = { type: 'ellipse', a: 5, b: 3, p: 1.5, h: 0, k: 0 };
  const plane = { a: 2, b: -3, c: 6, d: 14, yaw: 0.65, pitch: 0.38 };

  const TV = { ox: 90, oy: 430, unit: 36 };
  const SV = { ox: 90, oy: 420, unit: 44 };
  const CV = { cx: 360, cy: 240, scale: 28 };
  let conicScale = 28;
  const W = 720, H = 480;

  root.innerHTML = `
    <div class="view lab-view geometry-lab" style="--lc:${lab.color}">
      ${labHeader(lab)}
      <div class="lab-layout">
        <section class="lab-panel">
          <div class="lab-cats four" id="geo-cats" role="tablist">
            <button type="button" class="lab-cat is-active" data-cat="triangle">Triangle</button>
            <button type="button" class="lab-cat" data-cat="section">Section</button>
            <button type="button" class="lab-cat" data-cat="curves">Curves</button>
            <button type="button" class="lab-cat" data-cat="plane">Plane</button>
          </div>
          <div id="geo-drill"></div>
          <div class="lab-formula-card">
            <div class="eyebrow">GEOMETRY FORMULAS</div>
            <div class="lab-formula-grid two">
              <span>Section: P = (nA + mB)/(m+n), AP : PB = m : n</span><span>Midpoint M = (A + B)/2</span>
              <span>Centroid G = (A + B + C)/3</span><span>Incenter I = (aA + bB + cC)/(a + b + c)</span>
              <span>Right triangle: r = (a + b − c)/2, R = c/2</span><span>Angle bisector: BD/DC = AB/AC</span>
              <span>Euler line: H = A + B + C − 2O, OG : GH = 1 : 2</span><span>Circle: (x − h)² + (y − k)² = r²</span>
              <span>Ellipse c² = a² − b², e = c/a</span><span>Hyperbola c² = a² + b²</span>
              <span>Parabola y² = 4px: focus (p, 0), directrix x = −p</span><span>Plane: n·(r − P) = 0, distance = |d|/|n|</span>
            </div>
          </div>
        </section>
        <section class="lab-stage">
          <div class="lab-stage-head">
            <div><div class="eyebrow">GEOMETRY WORKBENCH · LIVE</div><h3 id="geo-stage-title">Drag the vertices — every centre follows</h3></div>
            <div class="stage-chips" id="geo-chips"></div>
          </div>
          <div class="lab-controls geo-ws-tabs">
            <div class="seg-toggle" id="geo-workspace">
              <button type="button" data-ws="triangle" class="is-active">Triangle</button>
              <button type="button" data-ws="segment">Segment</button>
              <button type="button" data-ws="conic">Conics</button>
              <button type="button" data-ws="plane">Plane</button>
            </div>
          </div>
          <div class="lab-canvas-wrap">
            <svg id="geo-svg" viewBox="0 0 720 480" role="img" aria-label="Interactive geometry workbench"></svg>
          </div>
          <div class="lab-controls" id="geo-controls"></div>
          <div class="lab-facts-row geo-facts-row" id="geo-facts"></div>
          <details class="nt-anim-fold lab-anim-fold" data-lab-anim="pythagoras-pieces">
            <summary>${icon('play', 13)} Animated explanation · Proof without words: a² + b² = c²</summary>
            <div class="nt-anim-host" id="pythagoras-pieces-host"></div>
          </details>
        </section>
      </div>
    </div>`;

  const svg = root.querySelector('#geo-svg');
  const controls = root.querySelector('#geo-controls');
  const facts = root.querySelector('#geo-facts');
  const drillEl = root.querySelector('#geo-drill');
  const drill = new DrillRunner(drillEl, {
    mode: 'lab:geometry', accent: lab.color,
    onVisual: (task, info) => {
      if (info.stage === 'new' && task.visual) applyVisual(task.visual);
    },
  });

  function applyVisual(v) {
    if (v.ws) workspace = v.ws;
    if (v.ws === 'triangle' || (!v.ws && (v.A || v.B || v.C))) {
      if (v.A) tri.A = [...v.A];
      if (v.B) tri.B = [...v.B];
      if (v.C) tri.C = [...v.C];
      if (v.toggles) tri.toggles = { ...tri.toggles, ...v.toggles };
    }
    if (v.ws === 'segment' || (!v.ws && v.B && v.m)) {
      if (v.A) seg.A = [clamp(v.A[0], 0, 12), clamp(v.A[1], 0, 7.8)];
      if (v.B) seg.B = [clamp(v.B[0], 0, 12), clamp(v.B[1], 0, 7.8)];
      if (v.m) seg.m = v.m;
      if (v.n) seg.n = v.n;
    }
    if (v.ws === 'conic') {
      conic.type = v.type || conic.type;
      if (v.a !== undefined) conic.a = v.a;
      if (v.b !== undefined) conic.b = v.b;
      if (v.p !== undefined) conic.p = v.p;
      conic.h = v.h !== undefined ? v.h : 0;
      conic.k = v.k !== undefined ? v.k : 0;
      normalizeConic();
    }
    if (v.ws === 'plane') {
      if (v.a !== undefined) plane.a = v.a;
      if (v.b !== undefined) plane.b = v.b;
      if (v.c !== undefined) plane.c = v.c;
      if (v.d !== undefined) plane.d = v.d;
    }
    renderWorkspace();
  }

  // ---- coordinate helpers ----
  function triToPx(p) { return [TV.ox + p[0] * TV.unit, TV.oy - p[1] * TV.unit]; }
  function segToPx(p) { return [SV.ox + p[0] * SV.unit, SV.oy - p[1] * SV.unit]; }
  function conToPx(p) { return [CV.cx + p[0] * conicScale, CV.cy - p[1] * conicScale]; }
  function svgPoint(evt) {
    const rect = svg.getBoundingClientRect();
    if (!rect.width || !rect.height) return [0, 0];
    return [(evt.clientX - rect.left) * (W / rect.width), (evt.clientY - rect.top) * (H / rect.height)];
  }
  function pxToMath(p, V) { return [(p[0] - V.ox) / V.unit, (V.oy - p[1]) / V.unit]; }

  // =========================================================================
  // TRIANGLE
  // =========================================================================
  const TOGGLE_DEFS = [
    ['circum', 'Circumcircle'], ['incircle', 'Incircle'], ['medians', 'Medians'], ['bisectors', 'Bisectors'], ['altitudes', 'Altitudes'], ['euler', 'Euler line'],
  ];
  function renderTriangleSvg() {
    const S = solveTriangle(tri);
    const { A, B, C } = tri;
    let g = gridSVG(TV, 15, 10, 'triangle');
    if (S.O && tri.toggles.circum) {
      const po = triToPx(S.O);
      g += `<circle cx="${po[0].toFixed(1)}" cy="${po[1].toFixed(1)}" r="${(S.R * TV.unit).toFixed(1)}" fill="rgba(122,84,232,.05)" stroke="#7A54E8" stroke-width="1.8" stroke-dasharray="6 5" opacity=".85"/>`;
    }
    if (S.I && (tri.toggles.incircle || tri.toggles.bisectors)) {
      const pi = triToPx(S.I);
      if (tri.toggles.incircle) g += `<circle cx="${pi[0].toFixed(1)}" cy="${pi[1].toFixed(1)}" r="${(S.r * TV.unit).toFixed(1)}" fill="rgba(14,158,123,.12)" stroke="#0E9E7B" stroke-width="2"/>`;
    }
    if (tri.toggles.euler && S.O && S.H) {
      const po = triToPx(S.O), ph = triToPx(S.H), pg = triToPx(S.G);
      g += `<line x1="${po[0]}" y1="${po[1]}" x2="${ph[0]}" y2="${ph[1]}" stroke="#D6820B" stroke-width="1.8" stroke-dasharray="7 5"/>`;
      g += `<line x1="${po[0]}" y1="${po[1]}" x2="${pg[0]}" y2="${pg[1]}" stroke="#D6820B" stroke-width="1.4" stroke-dasharray="2 3"/>`;
    }
    const seg = (p, q, color, w, dash = '') => {
      const a = triToPx(p), b = triToPx(q);
      return `<line x1="${a[0].toFixed(1)}" y1="${a[1].toFixed(1)}" x2="${b[0].toFixed(1)}" y2="${b[1].toFixed(1)}" stroke="${color}" stroke-width="${w}" stroke-linecap="round" ${dash ? `stroke-dasharray="${dash}"` : ''}/>`;
    };
    if (tri.toggles.medians) {
      g += seg(A, S.mid.BC, '#3B63F6', 1.6, '4 4') + seg(B, S.mid.CA, '#3B63F6', 1.6, '4 4') + seg(C, S.mid.AB, '#3B63F6', 1.6, '4 4');
    }
    if (tri.toggles.bisectors && S.D_A) {
      g += seg(A, S.D_A, '#0E9E7B', 1.8, '6 4') + seg(B, S.D_B, '#0E9E7B', 1.4, '3 4') + seg(C, S.D_C, '#0E9E7B', 1.4, '3 4');
    }
    if (tri.toggles.altitudes) {
      g += seg(A, S.altFoot.A, '#FF6B4A', 1.6, '5 4') + seg(B, S.altFoot.B, '#FF6B4A', 1.4, '5 4') + seg(C, S.altFoot.C, '#FF6B4A', 1.4, '5 4');
    }
    const pa = triToPx(A), pb = triToPx(B), pc = triToPx(C);
    g += `<polygon points="${pa[0]},${pa[1]} ${pb[0]},${pb[1]} ${pc[0]},${pc[1]}" fill="rgba(14,158,123,.13)" stroke="#0E9E7B" stroke-width="2.6" stroke-linejoin="round"/>`;
    // side labels
    const mid = (p, q) => [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2];
    const sBC = triToPx(mid(B, C)), sCA = triToPx(mid(C, A)), sAB = triToPx(mid(A, B));
    const sideLabel = (pos, text, dx = 0, dy = 0) => `<text x="${(pos[0] + dx).toFixed(1)}" y="${(pos[1] + dy).toFixed(1)}" text-anchor="middle" class="geo-side-label">${text}</text>`;
    g += sideLabel(sBC, `a = ${fmt(S.a, 2)}`) + sideLabel(sCA, `b = ${fmt(S.b, 2)}`) + sideLabel(sAB, `c = ${fmt(S.c, 2)}`, 0, -8);
    // points
    const mark = (p, color, label, r = 6, dx = 12, dy = 4) => {
      const q = triToPx(p);
      return `<circle cx="${q[0].toFixed(1)}" cy="${q[1].toFixed(1)}" r="${r}" fill="${color}" stroke="var(--panel)" stroke-width="2.2"/><text x="${(q[0] + dx).toFixed(1)}" y="${(q[1] + dy).toFixed(1)}" class="geo-point-label" style="fill:${color}">${label}</text>`;
    };
    if (tri.toggles.circum && S.O) g += mark(S.O, '#7A54E8', 'O', 5.5, 10, -8);
    if (tri.toggles.euler && S.H) g += mark(S.H, '#FF6B4A', 'H', 5.5, 10, 16);
    if (tri.toggles.incircle && S.I) g += mark(S.I, '#0E9E7B', 'I', 5.5, 10, 14);
    if ((tri.toggles.medians || tri.toggles.euler) && S.G) g += mark(S.G, '#3B63F6', 'G', 5.5, 10, 4);
    g += mark(A, '#1A2521', 'A', 7, -18, 16) + mark(B, '#1A2521', 'B', 7, 8, 16) + mark(C, '#1A2521', 'C', 7, 8, -10);
    if (S.degenerate) {
      g += `<rect x="180" y="20" width="360" height="34" rx="10" fill="var(--amber-soft)" stroke="var(--amber)"/><text x="360" y="42" text-anchor="middle" class="lab-svg-small" style="fill:var(--amber);font-weight:800">A, B and C are collinear — centres are undefined.</text>`;
    }
    g += `<text x="20" y="28" class="lab-svg-small muted">Drag A, B or C · snap 0.5</text>`;
    svg.innerHTML = g;
    // chips + facts + metrics
    root.querySelector('#geo-chips').innerHTML = `<span class="chip green">Area = ${fmt(S.area, 2)}</span><span class="chip amber">r = ${fmt(S.r, 2)}</span><span class="chip violet">R = ${fmt(S.R, 2)}</span>`;
    root.querySelector('#geo-stage-title').textContent = 'Drag the vertices — every centre follows';
    facts.innerHTML = `
      <div class="lab-fact"><span class="fact-k">Centroid G</span><strong>${cm(S.G)}</strong><small>average of the three vertices</small></div>
      <div class="lab-fact"><span class="fact-k">Circumcentre O</span><strong>${S.O ? cm(S.O) : '—'}</strong><small>${S.O ? `R = ${fmt(S.R, 3)} · perpendicular bisectors` : 'undefined when collinear'}</small></div>
      <div class="lab-fact"><span class="fact-k">Orthocentre H</span><strong>${S.H ? cm(S.H) : '—'}</strong><small>${S.H ? 'altitudes meet · H = A + B + C − 2O' : 'undefined when collinear'}</small></div>
      <div class="lab-fact"><span class="fact-k">Incentre I</span><strong>${S.I ? cm(S.I) : '—'}</strong><small>${S.I ? `r = ${fmt(S.r, 3)} · angle-bisector meeting point` : 'undefined when collinear'}</small></div>`;
    const metrics = root.querySelector('#geo-metrics');
    if (metrics) {
      metrics.innerHTML = [
        ['Sides', `a = BC = ${fmt(S.a, 2)} · b = CA = ${fmt(S.b, 2)} · c = AB = ${fmt(S.c, 2)}`],
        ['Angles', `A = ${fmt(S.angles.A, 1)}° · B = ${fmt(S.angles.B, 1)}° · C = ${fmt(S.angles.C, 1)}° · sum = 180°`],
        ['Area · perimeter', `${fmt(S.area, 2)} · ${fmt(S.a + S.b + S.c, 2)}`],
        ['Euler line', S.O && S.H ? `O, G, H collinear · OG : GH = 1 : 2 · OH = ${fmt(d2(S.O, S.H), 2)}` : 'undefined for collinear points'],
        ['Angle bisector from A', S.D_A ? `D = ${cm(S.D_A)} on BC · BD : DC = AB : AC = ${fmt(S.c, 2)} : ${fmt(S.b, 2)}` : '—'],
      ].map(([k, v]) => `<div class="geo-metric"><span>${k}</span><strong>${v}</strong></div>`).join('');
    }
  }
  function renderTriangleControls() {
    controls.innerHTML = `
      <div class="lab-control-row wrap">
        <span class="lab-control-label">layers</span>
        <div class="geo-toggles">
          ${TOGGLE_DEFS.map(([k, label]) => `<button type="button" class="chip-btn ${tri.toggles[k] ? 'is-on' : ''}" data-toggle="${k}">${tri.toggles[k] ? icon('check', 12, 2.5) : ''}${label}</button>`).join('')}
        </div>
        <button type="button" class="chip-btn" data-geo-act="reset-tri">Reset triangle</button>
      </div>
      <div class="geo-metrics" id="geo-metrics"></div>`;
    renderTriangleSvg();
  }

  // =========================================================================
  // SEGMENT
  // =========================================================================
  function renderSegmentSvg() {
    const S = { ox: SV.ox, oy: SV.oy, unit: SV.unit };
    let g = gridSVG(SV, 12, 8, 'segment');
    const { A, B, m, n } = seg;
    const P = [(n * A[0] + m * B[0]) / (m + n), (n * A[1] + m * B[1]) / (m + n)];
    const pa = segToPx(A), pb = segToPx(B), pp = segToPx(P);
    const pm = segToPx([(A[0] + B[0]) / 2, (A[1] + B[1]) / 2]);
    const apLen = d2(A, P), pbLen = d2(P, B), abLen = d2(A, B);
    g += `<line x1="${pa[0]}" y1="${pa[1]}" x2="${pb[0]}" y2="${pb[1]}" stroke="var(--ink)" stroke-width="2" stroke-dasharray="5 5" opacity=".35"/>`;
    g += `<line x1="${pa[0]}" y1="${pa[1]}" x2="${pp[0]}" y2="${pp[1]}" stroke="#FF6B4A" stroke-width="4.4" stroke-linecap="round"/>`;
    g += `<line x1="${pp[0]}" y1="${pp[1]}" x2="${pb[0]}" y2="${pb[1]}" stroke="#3B63F6" stroke-width="4.4" stroke-linecap="round"/>`;
    g += `<line x1="${pp[0]}" y1="${pp[1]}" x2="${pm[0]}" y2="${pm[1]}" stroke="#7A54E8" stroke-width="1.5" stroke-dasharray="3 4" opacity=".8"/>`;
    // component guides for P
    g += `<line x1="${pp[0]}" y1="${pp[1]}" x2="${pp[0]}" y2="${SV.oy}" stroke="var(--line-strong)" stroke-width="1.2" stroke-dasharray="3 4"/>`;
    g += `<line x1="${SV.ox}" y1="${pp[1]}" x2="${pp[0]}" y2="${pp[1]}" stroke="var(--line-strong)" stroke-width="1.2" stroke-dasharray="3 4"/>`;
    const mark = (p, color, label, dx = 10, dy = -10) => `<circle cx="${p[0].toFixed(1)}" cy="${p[1].toFixed(1)}" r="6.5" fill="${color}" stroke="var(--panel)" stroke-width="2.2"/><text x="${(p[0] + dx).toFixed(1)}" y="${(p[1] + dy).toFixed(1)}" class="geo-point-label" style="fill:${color}">${label}</text>`;
    g += `<circle cx="${pm[0].toFixed(1)}" cy="${pm[1].toFixed(1)}" r="4.5" fill="var(--panel)" stroke="#7A54E8" stroke-width="2"/>`;
    g += mark(pa, '#FF6B4A', `A ${cm(A)}`, -6, 20);
    g += mark(pb, '#3B63F6', `B ${cm(B)}`, -20, 20);
    g += mark(pp, '#D6820B', `P ${cm(P)} (${m} : ${n})`, 10, -12);
    // ratio badges along segments
    const midAP = [(pa[0] + pp[0]) / 2, (pa[1] + pp[1]) / 2], midPB = [(pp[0] + pb[0]) / 2, (pp[1] + pb[1]) / 2];
    g += `<text x="${midAP[0].toFixed(1)}" y="${(midAP[1] - 10).toFixed(1)}" text-anchor="middle" class="geo-side-label" style="fill:#FF6B4A">AP = ${fmt(apLen, 2)}</text>`;
    g += `<text x="${midPB[0].toFixed(1)}" y="${(midPB[1] - 10).toFixed(1)}" text-anchor="middle" class="geo-side-label" style="fill:#3B63F6">PB = ${fmt(pbLen, 2)}</text>`;
    g += `<text x="20" y="28" class="lab-svg-small muted">Drag A or B · snap 0.25 · P follows the ratio</text>`;
    svg.innerHTML = g;
    root.querySelector('#geo-chips').innerHTML = `<span class="chip coral">AP : PB = ${m} : ${n}</span><span class="chip amber">P = ${cm(P)}</span><span class="chip blue">AB = ${fmt(abLen, 2)}</span>`;
    root.querySelector('#geo-stage-title').textContent = 'Divide a segment in any internal ratio';
    facts.innerHTML = `
      <div class="lab-fact"><span class="fact-k">Point P</span><strong>${cm(P)}</strong><small>${m} : ${n} from A to B</small></div>
      <div class="lab-fact"><span class="fact-k">Lengths</span><strong>AP ${fmt(apLen, 2)} · PB ${fmt(pbLen, 2)}</strong><small>AB = ${fmt(abLen, 2)} · ratio checks ${m} : ${n}</small></div>
      <div class="lab-fact"><span class="fact-k">Midpoint M</span><strong>${cm([(A[0] + B[0]) / 2, (A[1] + B[1]) / 2])}</strong><small>the 1 : 1 point — purple ring</small></div>
      <div class="lab-fact"><span class="fact-k">Vectors</span><strong>AP = ${cm(sub(P, A))}</strong><small>PB = ${cm(sub(B, P))} · same direction, scale ${m}:${n}</small></div>`;
    const live = root.querySelector('#geo-seg-formula');
    if (live) {
      live.innerHTML = `<span class="mini-label">SECTION FORMULA</span><div class="cx-live-formula">P = (n·A + m·B)/(m + n) = (${n}·${cm(A)} + ${m}·${cm(B)}) / ${m + n} = ${cm(P)}</div>`;
    }
  }
  function renderSegmentControls() {
    controls.innerHTML = `
      <div class="lab-control-row wrap">
        <span class="lab-control-label">ratio AP : PB</span>
        <div class="seg-toggle" id="geo-ratio-presets">
          <button type="button" data-ratio="1:1">1 : 1</button>
          <button type="button" data-ratio="2:1">2 : 1</button>
          <button type="button" data-ratio="1:2">1 : 2</button>
          <button type="button" data-ratio="3:2">3 : 2</button>
          <button type="button" data-ratio="3:1">3 : 1</button>
        </div>
      </div>
      <label class="lab-slider-row"><span class="lab-control-label">m (part AP) <b id="geo-m-val">${seg.m}</b></span><input type="range" id="geo-m" min="1" max="6" step="1" value="${seg.m}"></label>
      <label class="lab-slider-row"><span class="lab-control-label">n (part PB) <b id="geo-n-val">${seg.n}</b></span><input type="range" id="geo-n" min="1" max="6" step="1" value="${seg.n}"></label>
      <div class="cx-live-box" id="geo-seg-formula"></div>`;
    renderSegmentSvg();
  }

  // =========================================================================
  // CONIC — centre/foci/vertices/directrix are draggable; formulas follow live
  // =========================================================================
  let conicHandles = [];
  function normalizeConic() {
    if (conic.type === 'circle') {
      conic.a = clamp(conic.a, 1.5, 6);
    } else if (conic.type === 'ellipse') {
      conic.a = clamp(conic.a, 2.5, 13);
      conic.b = clamp(conic.b, 1, Math.min(8, conic.a - 0.5));
    } else if (conic.type === 'hyperbola') {
      conic.a = clamp(conic.a, 1.5, 4.5);
      conic.b = clamp(conic.b, 1, 4);
    } else {
      conic.p = clamp(conic.p, 0.5, 3);
    }
    const sc = conicScaleFor();
    const extX = conic.type === 'circle' ? conic.a : conic.type === 'ellipse' ? conic.a : conic.type === 'hyperbola' ? Math.min(9, Math.hypot(conic.a, conic.b)) : 7.5;
    const extY = conic.type === 'circle' ? conic.a : conic.type === 'ellipse' ? conic.b : conic.type === 'hyperbola' ? Math.min(6, conic.b * 1.6) : 7.2;
    const maxH = Math.max(0.25, (W / 2 - 34) / sc - extX);
    const maxK = Math.max(0.25, (H / 2 - 30) / sc - extY);
    conic.h = clamp(conic.h || 0, -maxH, maxH);
    conic.k = clamp(conic.k || 0, -maxK, maxK);
  }
  function conicScaleFor() {
    if (conic.type === 'circle') return Math.min(28, 300 / (conic.a + 0.8), 190 / (conic.a + 0.8));
    if (conic.type === 'ellipse') return Math.min(28, 300 / (conic.a + 0.8), 190 / (conic.b + 0.8));
    if (conic.type === 'hyperbola') return Math.min(28, 300 / (Math.hypot(conic.a, conic.b) + 1), 190 / 4.6);
    return Math.min(28, 300 / 8.8, 190 / 7.8);
  }
  const shiftedX = (h, lead = 'x') => (Math.abs(h) < 1e-9 ? `${lead}²` : `(${lead} ${h > 0 ? '−' : '+'} ${fmt(Math.abs(h), 2)})²`);
  const shiftedY = (k, lead = 'y') => (Math.abs(k) < 1e-9 ? `${lead}²` : `(${lead} ${k > 0 ? '−' : '+'} ${fmt(Math.abs(k), 2)})²`);
  function conicDef() {
    const { type, h, k } = conic;
    const at = (p) => [p[0] + h, p[1] + k];
    if (type === 'circle') {
      const r = conic.a;
      return {
        equation: `${shiftedX(h)} + ${shiftedY(k)} = ${fmt(r * r, 2)}`,
        center: cm([h, k]),
        foci: `centre only (all points at distance r)`,
        extra: `centre (${fmt(h, 2)}, ${fmt(k, 2)}) · radius r = ${fmt(r, 2)} · diameter = ${fmt(2 * r, 2)} · circumference = ${fmt(2 * Math.PI * r, 2)}`,
        note: 'Every point on the circle is exactly r from the centre. Drag the blue centre or the amber radius handle — the equation follows.',
        pts: Array.from({ length: 181 }, (_, i) => at([r * Math.cos(i / 180 * Math.PI * 2), r * Math.sin(i / 180 * Math.PI * 2)])),
        markers: [
          { p: [h, k], color: '#3B63F6', label: 'centre', drag: 'center' },
          { p: [h + r, k], color: '#D6820B', label: 'r', drag: 'radius' },
        ],
        lines: [],
        chips: [`centre (${fmt(h, 2)}, ${fmt(k, 2)})`, `r = ${fmt(r, 2)}`, `${shiftedX(h)} + ${shiftedY(k)} = ${fmt(r * r, 2)}`],
      };
    }
    if (type === 'ellipse') {
      const a = conic.a, b = Math.min(conic.b, a - 0.25, 8), c = Math.sqrt(Math.max(0, a * a - b * b));
      const e = c / a;
      return {
        equation: `${shiftedX(h)}/${fmt(a * a, 2)} + ${shiftedY(k)}/${fmt(b * b, 2)} = 1`,
        center: cm([h, k]),
        foci: `(${fmt(h + c, 2)}, ${fmt(k, 2)}) and (${fmt(h - c, 2)}, ${fmt(k, 2)})`,
        extra: `a = ${fmt(a, 2)}, b = ${fmt(b, 2)} · c = √(a² − b²) = ${fmt(c, 2)} · e = ${fmt(e, 3)} · latus rectum ${fmt(2 * b * b / a, 2)}`,
        note: 'Sum of distances to the two foci is constant = 2a. Drag the centre, a focus or a vertex — the equation follows live.',
        pts: Array.from({ length: 181 }, (_, i) => at([a * Math.cos(i / 180 * Math.PI * 2), b * Math.sin(i / 180 * Math.PI * 2)])),
        markers: [
          { p: [h, k], color: '#3B63F6', label: 'centre', drag: 'center' },
          { p: [h + c, k], color: '#FF6B4A', label: 'F⁺', drag: 'focus+' },
          { p: [h - c, k], color: '#FF6B4A', label: 'F⁻', drag: 'focus-' },
          { p: [h + a, k], color: '#0E9E7B', label: 'V⁺', drag: 'vertex+' },
          { p: [h - a, k], color: '#0E9E7B', label: 'V⁻', drag: 'vertex-' },
        ],
        lines: [],
        chips: [`centre (${fmt(h, 2)}, ${fmt(k, 2)})`, `c = ${fmt(c, 2)}`, `e = ${fmt(e, 3)}`],
      };
    }
    if (type === 'hyperbola') {
      const a = conic.a, b = conic.b, c = Math.sqrt(a * a + b * b), e = c / a;
      const pts = [];
      for (const sign of [1, -1]) {
        for (let i = 0; i <= 80; i++) {
          const u = -1.55 + (i / 80) * 3.1;
          pts.push(at([sign * a * Math.cosh(u), b * Math.sinh(u)]));
        }
      }
      return {
        equation: `${shiftedX(h)}/${fmt(a * a, 2)} − ${shiftedY(k)}/${fmt(b * b, 2)} = 1`,
        center: cm([h, k]),
        foci: `(${fmt(h + c, 2)}, ${fmt(k, 2)}) and (${fmt(h - c, 2)}, ${fmt(k, 2)})`,
        extra: `a = ${fmt(a, 2)}, b = ${fmt(b, 2)} · c = √(a² + b²) = ${fmt(c, 2)} · e = ${fmt(e, 3)} · asymptotes y − ${fmt(k, 2)} = ±${fmt(b / a, 2)}(x − ${fmt(h, 2)})`,
        note: 'Difference of distances to the two foci is constant = 2a. Drag the centre, focus or vertex — the equation and asymptotes follow.',
        pts,
        markers: [
          { p: [h, k], color: '#3B63F6', label: 'centre', drag: 'center' },
          { p: [h + c, k], color: '#FF6B4A', label: 'F⁺', drag: 'focus+' },
          { p: [h - c, k], color: '#FF6B4A', label: 'F⁻', drag: 'focus-' },
          { p: [h + a, k], color: '#0E9E7B', label: 'V⁺', drag: 'vertex+' },
          { p: [h - a, k], color: '#0E9E7B', label: 'V⁻', drag: 'vertex-' },
        ],
        lines: [
          [at([-8, -8 * b / a]), at([8, 8 * b / a]), '#D6820B'],
          [at([-8, 8 * b / a]), at([8, -8 * b / a]), '#D6820B'],
        ],
        chips: [`centre (${fmt(h, 2)}, ${fmt(k, 2)})`, `a = ${fmt(a, 2)}`, `c = ${fmt(c, 2)}`],
      };
    }
    // parabola: (y − k)² = 4p(x − h)
    const p = conic.p;
    const yMax = Math.min(7.6, Math.sqrt(4 * p * 8.4));
    const pts = [];
    for (let i = 0; i <= 120; i++) {
      const y = -yMax + (i / 120) * 2 * yMax;
      pts.push(at([y * y / (4 * p), y]));
    }
    const shiftH = (lead) => (Math.abs(h) < 1e-9 ? lead : `(${lead} ${h > 0 ? '−' : '+'} ${fmt(Math.abs(h), 2)})`);
    return {
      equation: `${shiftedY(k)} = ${fmt(4 * p, 2)}${shiftH('x')}`,
      center: `vertex (${fmt(h, 2)}, ${fmt(k, 2)})`,
      foci: `focus (${fmt(h + p, 2)}, ${fmt(k, 2)})`,
      extra: `4p = ${fmt(4 * p, 2)} · p = ${fmt(p, 2)} · directrix x = ${fmt(h - p, 2)} · latus rectum 4p = ${fmt(4 * p, 2)}`,
      note: 'Every point on the parabola is equidistant from the focus and the directrix. Drag the vertex, focus or the directrix line — the equation follows.',
      pts,
      markers: [
        { p: [h, k], color: '#3B63F6', label: 'vertex', drag: 'vertex' },
        { p: [h + p, k], color: '#FF6B4A', label: 'focus', drag: 'focus' },
        { p: [h - p, k + 1.8], color: '#D6820B', label: 'directrix', drag: 'directrix' },
      ],
      lines: [[[h - p, k - 8], [h - p, k + 8], '#D6820B']],
      chips: [`vertex (${fmt(h, 2)}, ${fmt(k, 2)})`, `p = ${fmt(p, 2)}`, `${shiftedY(k)} = ${fmt(4 * p, 2)}${shiftH('x')}`],
    };
  }
  function syncConicControls() {
    const setRange = (id, val, min, max) => {
      const el = root.querySelector(`#${id}`);
      if (el) { if (min !== undefined) el.min = String(min); if (max !== undefined) el.max = String(max); el.value = String(val); }
      const lab = root.querySelector(`#${id}-val`);
      if (lab) lab.textContent = fmt(val, 2);
    };
    if (conic.type === 'circle' || conic.type === 'ellipse' || conic.type === 'hyperbola') setRange('geo-c-a', conic.a);
    if (conic.type === 'ellipse' || conic.type === 'hyperbola') setRange('geo-c-b', conic.b, 1, conic.type === 'hyperbola' ? 4 : Math.max(1, Math.min(8, conic.a - 0.5)));
    if (conic.type === 'parabola') setRange('geo-c-p', conic.p);
    const centre = root.querySelector('#geo-conic-center');
    if (centre) centre.textContent = `(${fmt(conic.h, 2)}, ${fmt(conic.k, 2)})`;
  }
  function renderConicSvg() {
    conicScale = conicScaleFor();
    normalizeConic();
    const D = conicDef();
    conicHandles = [];
    let g = gridSVG(CV, 12, 8, 'conic');
    for (const [a, b, color] of D.lines) {
      const p = conToPx(a), q = conToPx(b);
      g += `<line x1="${p[0].toFixed(1)}" y1="${p[1].toFixed(1)}" x2="${q[0].toFixed(1)}" y2="${q[1].toFixed(1)}" stroke="${color}" stroke-width="1.7" stroke-dasharray="6 5" opacity=".8"/>`;
    }
    // curve path (break between branches)
    let path = '';
    D.pts.forEach((pt, i) => {
      const q = conToPx(pt);
      path += `${i === 0 ? 'M' : 'L'} ${q[0].toFixed(1)} ${q[1].toFixed(1)} `;
    });
    g += `<path d="${path}" fill="none" stroke="${lab.color}" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>`;
    D.markers.forEach((m) => {
      const q = conToPx(m.p);
      const draggable = Boolean(m.drag);
      if (draggable) conicHandles.push({ x: q[0], y: q[1], kind: m.drag });
      const r = draggable ? 6.6 : 5.2;
      g += `${draggable ? `<circle cx="${q[0].toFixed(1)}" cy="${q[1].toFixed(1)}" r="${r + 5}" fill="${m.color}" opacity=".14"/>` : ''}` +
        `<circle cx="${q[0].toFixed(1)}" cy="${q[1].toFixed(1)}" r="${r.toFixed(1)}" fill="${m.color}" stroke="var(--panel)" stroke-width="2"${draggable ? ` data-handle="${m.drag}" style="cursor:grab"` : ''}/>` +
        `<text x="${(q[0] + 10).toFixed(1)}" y="${(q[1] - 9).toFixed(1)}" class="lab-svg-label" style="fill:${m.color}">${m.label}</text>`;
    });
    g += `<text x="20" y="28" class="lab-svg-small muted">Drag centre, foci, vertices or directrix — equation follows · grid = 1 unit</text>`;
    svg.innerHTML = g;
    root.querySelector('#geo-chips').innerHTML = D.chips.map((c, i) => `<span class="chip ${['green', 'amber', 'blue', 'violet'][i % 4]}">${c}</span>`).join('');
    root.querySelector('#geo-stage-title').textContent = `Drag the ${conic.type} handles — equation, centre and foci follow`;
    facts.innerHTML = `
      <div class="lab-fact"><span class="fact-k">Equation</span><strong>${D.equation}</strong><small>live equation · drag handles to move and reshape</small></div>
      <div class="lab-fact"><span class="fact-k">Centre / vertex</span><strong>${D.center}</strong><small>symmetry centre of the curve</small></div>
      <div class="lab-fact"><span class="fact-k">Foci</span><strong>${D.foci}</strong><small>defining points of the conic</small></div>
      <div class="lab-fact"><span class="fact-k">Defining features</span><strong>${D.extra}</strong><small>${D.note}</small></div>`;
    syncConicControls();
  }
  function renderConicControls() {
    const { type } = conic;
    let sliders = '';
    if (type === 'circle') {
      sliders = `<label class="lab-slider-row"><span class="lab-control-label">radius r <b id="geo-c-a-val">${fmt(conic.a, 2)}</b></span><input type="range" id="geo-c-a" min="1.5" max="6" step="0.25" value="${conic.a}"></label>`;
    } else if (type === 'parabola') {
      sliders = `<label class="lab-slider-row"><span class="lab-control-label">focal parameter p <b id="geo-c-p-val">${fmt(conic.p, 2)}</b></span><input type="range" id="geo-c-p" min="0.5" max="3" step="0.25" value="${conic.p}"></label>`;
    } else {
      sliders = `
        <label class="lab-slider-row"><span class="lab-control-label">a <b id="geo-c-a-val">${fmt(conic.a, 2)}</b></span><input type="range" id="geo-c-a" min="${type === 'hyperbola' ? 1.5 : 2.5}" max="${type === 'hyperbola' ? 4.5 : 13}" step="0.25" value="${conic.a}"></label>
        <label class="lab-slider-row"><span class="lab-control-label">b <b id="geo-c-b-val">${fmt(conic.b, 2)}</b></span><input type="range" id="geo-c-b" min="1" max="${type === 'hyperbola' ? 4 : 8}" step="0.25" value="${conic.b}"></label>`;
    }
    controls.innerHTML = `
      <div class="lab-control-row wrap">
        <span class="lab-control-label">conic</span>
        <div class="seg-toggle" id="geo-conic-type">
          ${['circle', 'ellipse', 'parabola', 'hyperbola'].map((t) => `<button type="button" data-ct="${t}" class="${t === type ? 'is-active' : ''}">${t}</button>`).join('')}
        </div>
        <span class="chip violet" id="geo-conic-center">(${fmt(conic.h, 2)}, ${fmt(conic.k, 2)})</span>
        <button type="button" class="chip-btn" data-geo-act="reset-conic">Reset conic</button>
      </div>
      ${sliders}`;
    renderConicSvg();
  }

  // =========================================================================
  // PLANE
  // =========================================================================
  const vsub3 = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
  const vadd3 = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
  const vscale3 = (a, s) => [a[0] * s, a[1] * s, a[2] * s];
  const vdot3 = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const vcross3 = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const vlen3 = (a) => Math.hypot(a[0], a[1], a[2]);
  function vnorm3(a) { const l = vlen3(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; }

  function planeData() {
    const n = [plane.a, plane.b, plane.c];
    const len = vlen3(n);
    if (len < 1e-6) return null;
    const nh = vscale3(n, 1 / len);
    const ref = Math.abs(nh[0]) < 0.85 ? [1, 0, 0] : [0, 1, 0];
    const e1 = vnorm3(vcross3(nh, ref));
    const e2 = vnorm3(vcross3(nh, e1));
    const foot = vscale3(n, plane.d / (len * len));
    const dist = Math.abs(plane.d) / len;
    return { n, len, nh, e1, e2, foot, dist };
  }
  const PC = { cx: 360, cy: 250 };
  let planeScale = 44;
  function p3project(p) {
    const cy = Math.cos(plane.yaw), sy = Math.sin(plane.yaw);
    const cp = Math.cos(plane.pitch), sp = Math.sin(plane.pitch);
    const x1 = p[0] * cy - p[1] * sy;
    const y1 = p[0] * sy + p[1] * cy;
    const z1 = p[2];
    const up = z1 * cp - y1 * sp;
    return [PC.cx + x1 * planeScale, PC.cy - up * planeScale, y1 * cp + z1 * sp];
  }
  function renderPlaneSvg() {
    const D = planeData();
    let g = '';
    if (!D) {
      g += `<text x="360" y="240" text-anchor="middle" class="lab-svg-title">Normal vector is zero — move a, b or c.</text>`;
      svg.innerHTML = g;
      return;
    }
    planeScale = Math.min(62, 232 / Math.max(3.3, vlen3(D.foot) + 3.25));
    // axes
    const axes = [
      [[0, 0, 0], [3.6, 0, 0], '#D9532B', 'x'],
      [[0, 0, 0], [0, 3.6, 0], '#0E9E7B', 'y'],
      [[0, 0, 0], [0, 0, 3.6], '#B8860B', 'z'],
    ];
    axes.forEach(([a, b, color, label]) => {
      const pa = p3project(a), pb = p3project(b);
      g += `<line x1="${pa[0].toFixed(1)}" y1="${pa[1].toFixed(1)}" x2="${pb[0].toFixed(1)}" y2="${pb[1].toFixed(1)}" stroke="${color}" stroke-width="1.35" stroke-dasharray="4 5" opacity=".65"/>`;
      g += `<text x="${(pb[0] + 6).toFixed(1)}" y="${(pb[1] - 4).toFixed(1)}" class="lab-svg-small" style="fill:${color};font-weight:800">${label}</text>`;
    });
    // plane patch
    const P = D.foot;
    const U = 2.4, Vv = 1.8;
    const corner = (su, sv) => vadd3(P, vadd3(vscale3(D.e1, su * U), vscale3(D.e2, sv * Vv)));
    const corners = [corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1)].map(p3project);
    g += `<polygon points="${corners.map((c) => `${c[0].toFixed(1)},${c[1].toFixed(1)}`).join(' ')}" fill="rgba(14,158,123,.15)" stroke="#0E9E7B" stroke-width="2.2" stroke-linejoin="round"/>`;
    // grid lines on plane
    for (let i = -2; i <= 2; i++) {
      const t = i / 2; // -1..1
      const a1 = p3project(corner(t, -1)), b1 = p3project(corner(t, 1));
      g += `<line x1="${a1[0].toFixed(1)}" y1="${a1[1].toFixed(1)}" x2="${b1[0].toFixed(1)}" y2="${b1[1].toFixed(1)}" stroke="rgba(14,158,123,.34)" stroke-width="1"/>`;
      const a2 = p3project(corner(-1, t)), b2 = p3project(corner(1, t));
      g += `<line x1="${a2[0].toFixed(1)}" y1="${a2[1].toFixed(1)}" x2="${b2[0].toFixed(1)}" y2="${b2[1].toFixed(1)}" stroke="rgba(14,158,123,.34)" stroke-width="1"/>`;
    }
    // basis arrows at P
    const arrow3 = (from, to, color, w = 2.6) => {
      const a = p3project(from), b = p3project(to);
      const dx = b[0] - a[0], dy = b[1] - a[1], len = Math.hypot(dx, dy) || 1;
      const ux = dx / len, uy = dy / len, hx = b[0] - ux * 10, hy = b[1] - uy * 10, px = -uy * 5, py = ux * 5;
      return `<line x1="${a[0].toFixed(1)}" y1="${a[1].toFixed(1)}" x2="${hx.toFixed(1)}" y2="${hy.toFixed(1)}" stroke="${color}" stroke-width="${w}" stroke-linecap="round"/>` +
        `<path d="M ${b[0].toFixed(1)} ${b[1].toFixed(1)} L ${(hx + px).toFixed(1)} ${(hy + py).toFixed(1)} L ${(hx - px).toFixed(1)} ${(hy - py).toFixed(1)} Z" fill="${color}"/>`;
    };
    g += arrow3(P, vadd3(P, vscale3(D.e1, 1.5)), '#FF6B4A', 2.4) + arrow3(P, vadd3(P, vscale3(D.e2, 1.5)), '#3B63F6', 2.4);
    g += arrow3(P, vadd3(P, vscale3(D.nh, 1.7)), '#7A54E8', 3.1);
    // O to P
    const po = p3project([0, 0, 0]), pp = p3project(P);
    g += `<line x1="${po[0].toFixed(1)}" y1="${po[1].toFixed(1)}" x2="${pp[0].toFixed(1)}" y2="${pp[1].toFixed(1)}" stroke="#D6820B" stroke-width="2.4" stroke-dasharray="6 4"/>`;
    g += `<circle cx="${po[0].toFixed(1)}" cy="${po[1].toFixed(1)}" r="5" fill="var(--ink)" stroke="var(--panel)" stroke-width="2"/><text x="${(po[0] + 9).toFixed(1)}" y="${(po[1] + 17).toFixed(1)}" class="geo-point-label">O</text>`;
    g += `<circle cx="${pp[0].toFixed(1)}" cy="${pp[1].toFixed(1)}" r="5.6" fill="#D6820B" stroke="var(--panel)" stroke-width="2"/><text x="${(pp[0] + 9).toFixed(1)}" y="${(pp[1] - 8).toFixed(1)}" class="geo-point-label" style="fill:#D6820B">P foot</text>`;
    const pn = p3project(vadd3(P, vscale3(D.nh, 1.7)));
    g += `<text x="${(pn[0] + 8).toFixed(1)}" y="${(pn[1] - 6).toFixed(1)}" class="lab-svg-label" style="fill:#7A54E8">n = (${plane.a}, ${plane.b}, ${plane.c})</text>`;
    const pe1 = p3project(vadd3(P, vscale3(D.e1, 1.5))), pe2 = p3project(vadd3(P, vscale3(D.e2, 1.5)));
    g += `<text x="${(pe1[0] + 7).toFixed(1)}" y="${(pe1[1] + 4).toFixed(1)}" class="lab-svg-label" style="fill:#FF6B4A">e₁</text><text x="${(pe2[0] + 7).toFixed(1)}" y="${(pe2[1] + 4).toFixed(1)}" class="lab-svg-label" style="fill:#3B63F6">e₂</text>`;
    g += `<text x="20" y="28" class="lab-svg-small muted">Drag to orbit · plane patch centred at the foot P from the origin</text>`;
    svg.innerHTML = g;

    const X = vadd3(P, vadd3(vscale3(D.e1, 1.5), vscale3(D.e2, 1.0)));
    root.querySelector('#geo-chips').innerHTML = `<span class="chip violet">|n| = ${fmt(D.len, 2)}</span><span class="chip amber">distance = ${fmt(D.dist, 2)}</span><span class="chip green">foot = ${c3(P)}</span>`;
    root.querySelector('#geo-stage-title').textContent = 'Write the plane equation — normal, foot, new coordinates';
    facts.innerHTML = `
      <div class="lab-fact"><span class="fact-k">Equation</span><strong>${planeEq(plane.a, plane.b, plane.c, plane.d)}</strong><small>general form · normal form n·(r − P) = 0</small></div>
      <div class="lab-fact"><span class="fact-k">Normal &amp; norm</span><strong>n = (${plane.a}, ${plane.b}, ${plane.c})</strong><small>|n| = √(${plane.a}² + ${plane.b}² + ${plane.c}²) = ${fmt(D.len, 2)}</small></div>
      <div class="lab-fact"><span class="fact-k">Distance &amp; foot</span><strong>${fmt(D.dist, 2)} · P = ${c3(P)}</strong><small>dist(O, plane) = |d|/|n| · foot P = d·n/|n|²</small></div>
      <div class="lab-fact"><span class="fact-k">New basis</span><strong>e₁ = ${c3(D.e1)}</strong><small>e₂ = ${c3(D.e2)} · X = P + 1.5e₁ + 1.0e₂ = ${c3(X)} → basis coords (1.5, 1.0, 0)</small></div>`;
  }
  function planeEq(a, b, c, d) {
    const term = (coef, v) => {
      if (coef === 0) return '';
      const abs = Math.abs(coef);
      const body = abs === 1 ? v : `${abs}${v}`;
      return { sign: coef < 0 ? ' − ' : ' + ', body };
    };
    let lhs = '';
    for (const [coef, v] of [[a, 'x'], [b, 'y'], [c, 'z']]) {
      const t = term(coef, v);
      if (!t) continue;
      if (!lhs) lhs = (coef < 0 ? '−' : '') + t.body;
      else lhs += t.sign + t.body;
    }
    return `${lhs || '0'} = ${d < 0 ? '−' : ''}${Math.abs(d)}`;
  }
  function renderPlaneControls() {
    const sRow = (id, label, val, min, max) => `<label class="lab-slider-row compact"><span class="lab-control-label">${label} <b id="geo-p-${id}-val">${val}</b></span><input type="range" id="geo-p-${id}" min="${min}" max="${max}" step="1" value="${val}"></label>`;
    controls.innerHTML = `
      <div class="lab-control-row wrap">
        <span class="lab-control-label">normal &amp; offset</span>
        <div class="geo-plane-sliders">
          ${sRow('a', 'a', plane.a, -9, 9)}${sRow('b', 'b', plane.b, -9, 9)}${sRow('c', 'c', plane.c, -9, 9)}${sRow('d', 'd', plane.d, -36, 36)}
        </div>
        <button type="button" class="chip-btn" data-geo-act="reset-plane">Reset plane</button>
      </div>`;
    renderPlaneSvg();
  }

  // ---- shared grid ----
  function gridSVG(V, xMax, yMax, kind) {
    let g = '';
    if (kind === 'conic') {
      const s = conicScale;
      for (let x = -Math.ceil(CV.cx / s); x <= Math.ceil((W - CV.cx) / s); x++) {
        const px = CV.cx + x * s;
        if (px < 6 || px > W - 6) continue;
        g += `<line x1="${px.toFixed(1)}" y1="8" x2="${px.toFixed(1)}" y2="${H - 8}" class="lab-svg-grid"/>`;
        if (x !== 0 && x % 2 === 0) g += `<text x="${px.toFixed(1)}" y="${H - 10}" text-anchor="middle" class="lab-svg-tick">${x < 0 ? `−${-x}` : x}</text>`;
      }
      for (let y = -Math.ceil((H - CV.cy) / s); y <= Math.ceil(CV.cy / s); y++) {
        const py = CV.cy - y * s;
        if (py < 6 || py > H - 6) continue;
        g += `<line x1="8" y1="${py.toFixed(1)}" x2="${W - 8}" y2="${py.toFixed(1)}" class="lab-svg-grid"/>`;
        if (y !== 0 && y % 2 === 0) g += `<text x="24" y="${(py + 4).toFixed(1)}" text-anchor="middle" class="lab-svg-tick">${y < 0 ? `−${-y}` : y}</text>`;
      }
      const o = conToPx([0, 0]);
      g += `<line x1="8" y1="${o[1]}" x2="${W - 8}" y2="${o[1]}" class="lab-svg-axis"/><line x1="${o[0]}" y1="8" x2="${o[0]}" y2="${H - 8}" class="lab-svg-axis"/>`;
      g += `<text x="${W - 22}" y="${o[1] - 8}" class="lab-svg-tick">x</text><text x="${o[0] + 9}" y="24" class="lab-svg-tick">y</text>`;
      return g;
    }
    const toPx = (x, y) => kind === 'segment' ? segToPx([x, y]) : triToPx([x, y]);
    for (let x = 0; x <= xMax; x++) {
      const p1 = toPx(x, 0);
      if (p1[0] < 8 || p1[0] > W - 8) continue;
      g += `<line x1="${p1[0].toFixed(1)}" y1="8" x2="${p1[0].toFixed(1)}" y2="${H - 8}" class="lab-svg-grid"/>`;
      if (x % 2 === 0) g += `<text x="${p1[0].toFixed(1)}" y="${H - 10}" text-anchor="middle" class="lab-svg-tick">${x}</text>`;
    }
    for (let y = 0; y <= yMax; y++) {
      const p = toPx(0, y);
      if (p[1] < 8 || p[1] > H - 8) continue;
      g += `<line x1="8" y1="${p[1].toFixed(1)}" x2="${W - 8}" y2="${p[1].toFixed(1)}" class="lab-svg-grid"/>`;
      if (y > 0 && y % 2 === 0) g += `<text x="24" y="${(p[1] + 4).toFixed(1)}" text-anchor="middle" class="lab-svg-tick">${y}</text>`;
    }
    const o = toPx(0, 0);
    g += `<line x1="8" y1="${o[1]}" x2="${W - 8}" y2="${o[1]}" class="lab-svg-axis"/><line x1="${o[0]}" y1="8" x2="${o[0]}" y2="${H - 8}" class="lab-svg-axis"/>`;
    g += `<text x="${W - 22}" y="${o[1] - 8}" class="lab-svg-tick">x</text><text x="${o[0] + 9}" y="24" class="lab-svg-tick">y</text>`;
    return g;
  }

  // =========================================================================
  // Workspace orchestration
  // =========================================================================
  function renderSvg() {
    if (workspace === 'triangle') renderTriangleSvg();
    else if (workspace === 'segment') renderSegmentSvg();
    else if (workspace === 'conic') renderConicSvg();
    else renderPlaneSvg();
  }
  function renderWorkspace() {
    root.querySelectorAll('#geo-workspace button').forEach((b) => b.classList.toggle('is-active', b.dataset.ws === workspace));
    if (workspace === 'triangle') renderTriangleControls();
    else if (workspace === 'segment') renderSegmentControls();
    else if (workspace === 'conic') renderConicControls();
    else renderPlaneControls();
    root.querySelector('#geo-facts').classList.toggle('geo-facts-wide', workspace === 'conic' || workspace === 'plane');
  }

  // ---- pointer interaction ----
  svg.addEventListener('pointerdown', (e) => {
    const vp = svgPoint(e);
    if (workspace === 'plane') {
      camDrag = { x: e.clientX, y: e.clientY, yaw: plane.yaw, pitch: plane.pitch };
      try { svg.setPointerCapture(e.pointerId); } catch { /* ignore */ }
      e.preventDefault();
      return;
    }
    if (workspace === 'triangle') {
      let best = null, bd = 26;
      for (const k of ['A', 'B', 'C']) {
        const p = triToPx(tri[k]);
        const d = Math.hypot(p[0] - vp[0], p[1] - vp[1]);
        if (d < bd) { bd = d; best = k; }
      }
      if (!best) return;
      drag = { ws: 'triangle', key: best };
    } else if (workspace === 'segment') {
      let best = null, bd = 26;
      const P = [(seg.n * seg.A[0] + seg.m * seg.B[0]) / (seg.m + seg.n), (seg.n * seg.A[1] + seg.m * seg.B[1]) / (seg.m + seg.n)];
      for (const [k, pt] of [['A', seg.A], ['B', seg.B], ['P', P]]) {
        const p = segToPx(pt);
        const d = Math.hypot(p[0] - vp[0], p[1] - vp[1]);
        if (d < bd) { bd = d; best = k; }
      }
      if (!best) return;
      drag = { ws: 'segment', key: best };
    } else if (workspace === 'conic') {
      let best = null, bd = 30;
      for (const h of conicHandles) {
        const d = Math.hypot(h.x - vp[0], h.y - vp[1]);
        if (d < bd) { bd = d; best = h; }
      }
      if (!best) return;
      drag = { ws: 'conic', kind: best.kind };
    } else return;
    try { svg.setPointerCapture(e.pointerId); } catch { /* ignore */ }
    e.preventDefault();
    onDragMove(e);
  });
  function onDragMove(e) {
    const vp = svgPoint(e);
    if (drag?.ws === 'triangle') {
      const [mx, my] = pxToMath(vp, TV);
      tri[drag.key] = [clamp(Math.round(mx * 2) / 2, 0, 14.5), clamp(Math.round(my * 2) / 2, 0, 10)];
      renderTriangleSvg();
    } else if (drag?.ws === 'segment') {
      const [mx, my] = pxToMath(vp, SV);
      if (drag.key === 'P') {
        const dx = seg.B[0] - seg.A[0], dy = seg.B[1] - seg.A[1];
        const len2 = dx * dx + dy * dy;
        if (len2 > 1e-9) {
          const t = clamp(((mx - seg.A[0]) * dx + (my - seg.A[1]) * dy) / len2, 0.08, 0.92);
          const total = seg.m + seg.n;
          const nextM = clamp(Math.round(t * total), 1, total - 1);
          seg.m = nextM;
          seg.n = total - nextM;
          const mEl = root.querySelector('#geo-m');
          const nEl = root.querySelector('#geo-n');
          if (mEl) mEl.value = String(seg.m);
          if (nEl) nEl.value = String(seg.n);
          const mLab = root.querySelector('#geo-m-val');
          const nLab = root.querySelector('#geo-n-val');
          if (mLab) mLab.textContent = String(seg.m);
          if (nLab) nLab.textContent = String(seg.n);
          renderSegmentSvg();
        }
      } else {
        seg[drag.key] = [clamp(Math.round(mx * 4) / 4, 0, 12.2), clamp(Math.round(my * 4) / 4, 0, 7.8)];
        renderSegmentSvg();
      }
    } else if (drag?.ws === 'conic') {
      const mx = (vp[0] - CV.cx) / conicScale;
      const my = (CV.cy - vp[1]) / conicScale;
      const snap = (v) => Math.round(v * 4) / 4;
      const kind = drag.kind;
      if (kind === 'center') {
        conic.h = snap(mx);
        conic.k = snap(my);
        normalizeConic();
      } else if (kind === 'radius') {
        conic.a = clamp(Math.hypot(mx - conic.h, my - conic.k), 1.5, 6);
        normalizeConic();
      } else if (kind === 'vertex' || kind === 'vertex+' || kind === 'vertex-') {
        if (conic.type === 'ellipse') {
          conic.a = clamp(Math.abs(mx - conic.h), Math.max(2.5, conic.b + 0.5), 13);
        } else if (conic.type === 'hyperbola') {
          conic.a = clamp(Math.abs(mx - conic.h), 1.5, 4.5);
        }
        normalizeConic();
      } else if (kind === 'focus+' || kind === 'focus-') {
        if (conic.type === 'ellipse') {
          const b = conic.b;
          const maxC = Math.sqrt(Math.max(0, 13 * 13 - b * b));
          const c = clamp(Math.abs(mx - conic.h), 0.25, maxC);
          conic.a = clamp(Math.sqrt(c * c + b * b), Math.max(2.5, b + 0.5), 13);
        } else if (conic.type === 'hyperbola') {
          const c = Math.abs(mx - conic.h);
          conic.b = clamp(Math.sqrt(Math.max(0, c * c - conic.a * conic.a)), 1, 4);
        }
        normalizeConic();
      } else if (kind === 'focus') {
        if (conic.type === 'parabola') {
          conic.p = clamp(Math.abs(mx - conic.h), 0.5, 3);
        }
        normalizeConic();
      } else if (kind === 'directrix') {
        if (conic.type === 'parabola') {
          conic.p = clamp(conic.h - mx, 0.5, 3);
        }
        normalizeConic();
      }
      renderConicSvg();
    }
  }
  svg.addEventListener('pointermove', (e) => {
    if (drag) { e.preventDefault(); onDragMove(e); return; }
    if (camDrag) {
      const dx = e.clientX - camDrag.x, dy = e.clientY - camDrag.y;
      plane.yaw = camDrag.yaw - dx * 0.008;
      plane.pitch = clamp(camDrag.pitch + dy * 0.008, -1.25, 1.3);
      renderPlaneSvg();
    }
  });
  const endPointer = () => { drag = null; camDrag = null; };
  svg.addEventListener('pointerup', endPointer);
  svg.addEventListener('pointercancel', endPointer);
  svg.addEventListener('lostpointercapture', endPointer);

  // ---- controls listeners (delegated) ----
  controls.addEventListener('click', (e) => {
    const tog = e.target.closest('[data-toggle]');
    if (tog) {
      tri.toggles[tog.dataset.toggle] = !tri.toggles[tog.dataset.toggle];
      renderTriangleControls();
      return;
    }
    const ratio = e.target.closest('[data-ratio]');
    if (ratio) {
      const [m, n] = ratio.dataset.ratio.split(':').map(Number);
      seg.m = m; seg.n = n;
      renderSegmentControls();
      return;
    }
    const ct = e.target.closest('[data-ct]');
    if (ct) {
      conic.type = ct.dataset.ct;
      conic.h = 0; conic.k = 0;
      if (conic.type === 'circle') conic.a = clamp(conic.a, 1.5, 6);
      if (conic.type === 'ellipse') { conic.a = clamp(conic.a, 3, 6); conic.b = clamp(conic.b, 1, 4.5); }
      if (conic.type === 'hyperbola') { conic.a = clamp(conic.a, 2, 4); conic.b = clamp(conic.b, 1, 3); }
      normalizeConic();
      renderConicControls();
      return;
    }
    const act = e.target.closest('[data-geo-act]');
    if (act) {
      if (act.dataset.geoAct === 'reset-tri') {
        tri.A = [1.5, 1]; tri.B = [12.5, 1]; tri.C = [5.5, 8];
        renderTriangleControls();
      } else if (act.dataset.geoAct === 'reset-conic') {
        conic.h = 0; conic.k = 0;
        if (conic.type === 'circle') conic.a = 4;
        if (conic.type === 'ellipse') { conic.a = 5; conic.b = 3; }
        if (conic.type === 'hyperbola') { conic.a = 3; conic.b = 2; }
        if (conic.type === 'parabola') conic.p = 1.5;
        normalizeConic();
        renderConicControls();
      } else if (act.dataset.geoAct === 'reset-plane') {
        plane.a = 2; plane.b = -3; plane.c = 6; plane.d = 14; plane.yaw = 0.65; plane.pitch = 0.38;
        renderPlaneControls();
      }
    }
  });
  controls.addEventListener('input', (e) => {
    const id = e.target.id;
    const val = Number(e.target.value);
    if (id === 'geo-m') {
      seg.m = val; document.getElementById('geo-m-val').textContent = String(val);
      renderSegmentSvg();
    } else if (id === 'geo-n') {
      seg.n = val; document.getElementById('geo-n-val').textContent = String(val);
      renderSegmentSvg();
    } else if (id === 'geo-c-a') {
      conic.a = val;
      if (conic.type === 'ellipse') conic.b = Math.min(conic.b, conic.a - 0.5);
      normalizeConic();
      const lab = document.getElementById('geo-c-a-val');
      if (lab) lab.textContent = fmt(conic.a, 2);
      const bs = document.getElementById('geo-c-b');
      if (bs) { bs.max = String(Math.max(1, Math.min(6, conic.a - 0.5))); bs.value = String(conic.b); const bl = document.getElementById('geo-c-b-val'); if (bl) bl.textContent = fmt(conic.b, 2); }
      renderConicSvg();
    } else if (id === 'geo-c-b') {
      conic.b = val;
      normalizeConic();
      const bl = document.getElementById('geo-c-b-val');
      if (bl) bl.textContent = fmt(conic.b, 2);
      renderConicSvg();
    } else if (id === 'geo-c-p') {
      conic.p = val;
      const lab = document.getElementById('geo-c-p-val');
      if (lab) lab.textContent = fmt(conic.p, 2);
      renderConicSvg();
    } else if (id.startsWith('geo-p-')) {
      const key = id.slice(-1);
      if (key === 'a' || key === 'b' || key === 'c') {
        plane[key] = val;
        if (Math.abs(plane.a) + Math.abs(plane.b) + Math.abs(plane.c) < 1) {
          plane.a = 1;
          renderPlaneControls();
          return;
        }
      } else if (key === 'd') {
        plane.d = val;
      }
      const lab = document.getElementById(`geo-p-${key}-val`);
      if (lab) lab.textContent = String(plane[key]);
      renderPlaneSvg();
    }
  });

  root.querySelectorAll('#geo-cats .lab-cat').forEach((btn) => btn.addEventListener('click', () => {
    category = btn.dataset.cat;
    root.querySelectorAll('#geo-cats .lab-cat').forEach((b) => b.classList.toggle('is-active', b === btn));
    const wsMap = { triangle: 'triangle', section: 'segment', curves: 'conic', plane: 'plane' };
    workspace = wsMap[category] || workspace;
    renderWorkspace();
    drill.setTasks(TASKS[category]);
  }));
  root.querySelector('#geo-workspace').addEventListener('click', (e) => {
    const b = e.target.closest('[data-ws]');
    if (!b) return;
    workspace = b.dataset.ws;
    const catMap = { triangle: 'triangle', segment: 'section', conic: 'curves', plane: 'plane' };
    category = catMap[workspace];
    root.querySelectorAll('#geo-cats .lab-cat').forEach((btn) => btn.classList.toggle('is-active', btn.dataset.cat === category));
    renderWorkspace();
    drill.setTasks(TASKS[category]);
  });

  root.querySelector('[data-lab-anim="pythagoras-pieces"]')?.addEventListener('toggle', () => {
    if (animMounted || destroyed) return;
    animMounted = true;
    try {
      animCleanup = mountAnimation('pythagoras-pieces', root.querySelector('#pythagoras-pieces-host'));
    } catch (err) {
      console.warn('pythagoras-pieces animation failed', err);
      root.querySelector('#pythagoras-pieces-host').innerHTML = '<div class="calc-anim-fallback">Animation unavailable.</div>';
    }
  });
  root.querySelector('#lab-back').addEventListener('click', () => ctx.navigate('labs'));
  const onKey = (e) => {
    if (destroyed) return;
    if (e.key === 'Escape' && !document.querySelector('.modal-overlay')) ctx.navigate('labs');
  };
  window.addEventListener('keydown', onKey);

  drill.setTasks(TASKS[category]);
  renderWorkspace();

  return () => {
    destroyed = true;
    window.removeEventListener('keydown', onKey);
    drill.destroy();
    if (typeof animCleanup === 'function') animCleanup();
  };
}
