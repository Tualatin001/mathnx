/** Shared metadata + small HTML helpers for the six interactive labs. */
import { icon } from '../icons.js';
import { labLessonFoldHTML } from './lessons.js';

export const LABS = [
  {
    id: 'trig', title: 'Trig Lab', eyebrow: 'TRIGONOMETRY LAB', short: 'Trig',
    tagline: 'Unit circle · waves · identities · equations',
    color: '#3B63F6', icon: 'function', mode: 'lab:trig',
    blurb: 'Spin the unit circle, bend waves with sliders and drill identities, equations and applications with instant hints.',
    bullets: ['Interactive unit circle & wave plotter', 'Identity / equation / application drills', 'Cast, double-angle & wave formulas'],
  },
  {
    id: 'complex', title: 'Complex Lab', eyebrow: 'COMPLEX NUMBERS LAB', short: 'Complex',
    tagline: 'Argand plane · polar form · functions',
    color: '#7A54E8', icon: 'orbit', mode: 'lab:complex',
    blurb: 'Multiply and divide on the Argand plane, see rotations and scaling, map curves with z², z³, 1/z and drill the algebra.',
    bullets: ['Live z·w and z/w with polar readouts', 'Function maps z², z³, 1/z, conjugate', 'Multiplication, division & modulus drills'],
  },
  {
    id: 'quaternion', title: 'Quaternion Lab', eyebrow: 'QUATERNIONS & ROTATION', short: 'Quaternions',
    tagline: 'ℍ · 4D algebra · 3D rotation',
    color: '#D6820B', icon: 'layers', mode: 'lab:quaternion',
    blurb: 'Add, subtract and multiply quaternions, then watch a unit quaternion q = cos(θ/2) + sin(θ/2)u rotate a 3D vector around an axis.',
    bullets: ['Hamilton product with full working', 'Live axis–angle rotation stage', 'Use-cases, n-dim complex & beautiful facts'],
  },
  {
    id: 'geometry', title: 'Geometry Lab', eyebrow: 'GEOMETRY & CURVES LAB', short: 'Geometry',
    tagline: 'Triangle centres · section formula · conics',
    color: '#0E9E7B', icon: 'shapes', mode: 'lab:geometry',
    blurb: 'Drag a triangle to reveal its centres, cevians and ratios, divide a segment by any ratio, and decode conics and planes into defining features.',
    bullets: ['Incentre, circumcentre, orthocentre, centroid', 'Angle bisectors, medians, altitudes & radii', 'Section formula, conics, normal-form plane'],
  },
  {
    id: 'graphs', title: 'Graph Lab', eyebrow: 'PLANAR GRAPHS & EULER', short: 'Graphs',
    tagline: 'V − E + F = 2',
    color: '#0D9FBD', icon: 'transform', mode: 'lab:graphs',
    blurb: 'Build and drag planar graphs, watch faces light up, inspect the dual graph and discover why V − E + F = 2 for every connected planar map.',
    bullets: ['Draggable vertices, add/delete edges', 'Live faces, dual graph & Euler characteristic', 'Platonic solids and Euler drills'],
  },
  {
    id: 'numbertheory', title: 'Number Theory Lab', eyebrow: 'NUMBER THEORY LAB', short: 'Number theory',
    tagline: 'Modular cycles · divisors & primes · congruences · totient',
    color: '#10B981', icon: 'shapes', mode: 'lab:numbertheory',
    blurb: 'Drill the backbone of olympiad number theory: remainders and power cycles, gcd/lcm and divisor counts, then linear congruences and applications with instant hints and worked explanations.',
    bullets: ['Interactive modular multiplication clock', '21 drills across modular, divisors & congruence', 'Euclid, Fermat, CRT & totient formula sheet'],
  },
  {
    id: 'linearalgebra', title: 'Linear Algebra Lab', eyebrow: 'LINEAR ALGEBRA LAB', short: 'Linear algebra',
    tagline: 'Matrices · eigenvectors · determinants · linear maps',
    color: '#FF6B4A', icon: 'transform', mode: 'lab:linearalgebra',
    blurb: 'Drag the four entries of a 2×2 matrix and watch the transformed grid, unit-square area, determinant, trace and eigen-directions respond live; then drill determinants, eigenvalues, inverses and systems.',
    bullets: ['Live 2×2 map with transformed grid & unit square', 'Real/complex eigenvalues and eigen-directions', '22 drills: determinants, eigenvectors, systems & inverses'],
  },
];

export function labMeta(id) {
  return LABS.find((l) => l.id === id) || LABS[0];
}

export function labBackButton() {
  return `<button type="button" class="session-back" id="lab-back">${icon('arrowLeft', 17)}<span>Labs</span></button>`;
}

export function labHeader(lab) {
  return `
    <header class="lab-top">
      ${labBackButton()}
      <div class="lab-title">
        <span class="lab-ico">${icon(lab.icon, 21)}</span>
        <div>
          <div class="eyebrow">${lab.eyebrow}</div>
          <h1>${lab.title}</h1>
        </div>
      </div>
      <div class="lab-tagline">${lab.tagline}</div>
    </header>
    ${labLessonFoldHTML(lab.id)}`;
}

export function fmt(v, digits = 2) {
  if (!Number.isFinite(v)) return '—';
  const r = Number(v.toFixed(digits));
  return String(Object.is(r, -0) ? 0 : r);
}

export function fmtDeg(v) {
  return `${fmt(v, 1)}°`;
}

/** Render a vector of coordinates cleanly. */
export function fmtVec(v, digits = 2) {
  return `(${v.map((x) => fmt(x, digits)).join(', ')})`;
}

export function clamp(v, lo, hi) { return Math.max(lo, Math.min(hi, v)); }
