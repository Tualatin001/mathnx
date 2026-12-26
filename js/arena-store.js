/** Local records for Marathon blitzes and Exam Hall attempts. */
import { recordBlitzResult, recordExamResult } from './store.js';

const BLITZ_KEY = 'lattice.blitz.v1';
const EXAM_KEY = 'lattice.exams.v1';

function read(key, fallback) {
  try {
    const raw = localStorage.getItem(key);
    if (!raw) return fallback;
    const parsed = JSON.parse(raw);
    return parsed && typeof parsed === 'object' ? parsed : fallback;
  } catch {
    return fallback;
  }
}
function write(key, value) {
  try { localStorage.setItem(key, JSON.stringify(value)); } catch { /* ignore */ }
}

export const BLITZ_META = {
  gauss: {
    id: 'gauss', name: 'Gauss Blitz', short: 'Gauss', color: '#3B63F6', icon: 'layers',
    tag: 'Linear systems',
    blurb: 'Solve 2×2 and 3×3 linear systems with Gaussian elimination. Fields auto-check; hints keep the task open until you solve it.',
    points: ['Auto-check + vivid hint on a miss', '2×2 warm-up → 3×3 systems', 'Playbook: worked example, formulas, algorithm'],
    tip: 'Look for a pivot of ±1 before eliminating. Swap rows to bring it into place, clear its column, then back-substitute.',
  },
  det: {
    id: 'det', name: 'Determinant Rush', short: 'Determinants', color: '#D6820B', icon: 'grid',
    tag: 'Determinants',
    blurb: 'Blaze through 2×2 and 3×3 determinants, then crack sparse 4×4 matrices by expanding along zeros — with instant auto-check and on-the-spot hints.',
    points: ['2×2 reps → 3×3 cofactor expansion', 'Sparse 4×4 matrices at Tier 3', 'Cofactor-sign hints without skipping'],
    tip: 'Create zeros with a row or column operation, then expand along the zero-rich line. Count every row swap as a sign flip.',
  },
  products: {
    id: 'products', name: 'Product Blitz', short: 'Products', color: '#7A54E8', icon: 'transform',
    tag: 'Matrices · vectors · scalars',
    blurb: 'Multiply everything: dot and cross products, scalar–vector, matrix–vector and matrix–matrix products. Every cell has a letter shortcut.',
    points: ['Fields bound to A, B, C, D, …', 'Matrix × vector and matrix × matrix', '2×3 × 3×2 products unlock at Tier 3'],
    tip: 'Matrices are row × column. Dot products pair matching entries. Cross products follow the cyclic i → j → k pattern.',
  },
  gauntlet: {
    id: 'gauntlet', name: 'Operative Gauntlet', short: 'Gauntlet', color: '#0B9070', icon: 'bolt',
    tag: 'Mixed marathon',
    blurb: 'A moving mix of mental arithmetic, remainders, GCD, percentages, determinants, systems and matrix products — streamlined with auto-check and hints that teach in the moment.',
    points: ['Switch modes every task', 'Quick arithmetic + number sense + linear algebra', 'Playbook paged with PgUp / PgDn'],
    tip: 'Name the operation before you compute. If a task stalls you, submit your best answer and keep the clock moving — read the worked review after the run.',
  },
  trig: {
    id: 'trig', name: 'Trig Blitz', short: 'Trig', color: '#D9532B', icon: 'function',
    tag: 'Identities · equations · applications',
    blurb: 'Unit-circle identities, trig equations and wave applications — auto-checked, with a vivid hint and a playbook of formulas at your side.',
    points: ['Identities, equations, applications', 'Unit-circle and wave reasoning', 'Playbook: identities, equations, algorithm'],
    tip: 'For identities, look for Pythagoras, double-angle forms or reciprocal pairs. For equations, find the reference angle, place it in each quadrant, then count inside the interval.',
  },
  complex: {
    id: 'complex', name: 'Complex Blitz', short: 'Complex', color: '#0E8FA8', icon: 'orbit',
    tag: 'Multiply · divide · powers · modulus',
    blurb: 'Multiply and divide complex numbers with FOIL and conjugates, evaluate powers of i, and spot moduli from Pythagorean triples.',
    points: ['Products and quotients (Re, Im fields)', 'Powers of i and squares', 'Modulus using Pythagorean triples'],
    tip: 'Multiply with FOIL and i² = −1. Divide by multiplying top and bottom by the conjugate. For |a + bi|, look for a Pythagorean triple.',
  },
  quaternion: {
    id: 'quaternion', name: 'Quaternion Blitz', short: 'Quaternions', color: '#B65A1F', icon: 'layers',
    tag: 'Add · subtract · Hamilton product · rotations',
    blurb: 'Add and subtract four-dimensional quaternions, multiply them with Hamilton’s rules, and act on vectors by rotations q v q*.',
    points: ['Four fields bound to 1, i, j, k', 'Hamilton products at Tier 2–3', 'Rotation action with axis and half-angle'],
    tip: 'Use i² = j² = k² = ijk = −1 and collect 1, i, j, k. A unit quaternion cos(θ/2) + u sin(θ/2) rotates by θ around axis u via q v q*.',
  },
  geometry: {
    id: 'geometry', name: 'Geometry Blitz', short: 'Geometry', color: '#0E9E7B', icon: 'shapes',
    tag: 'Triangles · sections · curves · planes',
    blurb: 'Divide segments by ratios, average centroids, crack right-triangle radii, complete the square for circles and ellipses, and measure distance to a plane.',
    points: ['Section formula and centroid', 'Inradius, circumradius, distances', 'Circles, ellipses and normal planes'],
    tip: 'Write the formula first: cross-weight the section formula, average the centroid, use r = (a + b − c)/2 for right triangles, and complete the square for circles.',
  },
  graphs: {
    id: 'graphs', name: 'Euler Graph Blitz', short: 'Graphs', color: '#C0266D', icon: 'transform',
    tag: 'V − E + F = 2 · planar graphs',
    blurb: 'Apply Euler’s formula to connected planar graphs, Platonic solids, trees and triangulations. Missing faces, edges and vertices fall in seconds.',
    points: ['V − E + F = 2 with the outer face', 'Platonic solids and trees', 'Triangulations: E = 3V − 6'],
    tip: 'For a connected planar graph V − E + F = 2. A tree has E = V − 1; a triangulation has E = 3V − 6. Rearrange for the missing count.',
  },
};
export const BLITZ_MODE_IDS = ['gauss', 'det', 'products', 'gauntlet', 'trig', 'complex', 'quaternion', 'geometry', 'graphs'];

export function getBlitzData() {
  const d = read(BLITZ_KEY, { bests: {}, runs: [] });
  if (!d.bests) d.bests = {};
  if (!Array.isArray(d.runs)) d.runs = [];
  return d;
}

export function saveBlitzRun(run) {
  const data = getBlitzData();
  const date = new Date().toISOString();
  const entry = {
    id: `r${Date.now().toString(36)}`,
    mode: run.mode,
    solved: run.solved,
    attempts: run.attempts,
    accuracy: Math.round(run.accuracy * 10) / 10,
    bestCombo: run.bestCombo,
    xp: run.xp,
    durationSecs: run.durationSecs,
    date,
  };
  const prev = data.bests[run.mode] || null;
  const better = !prev
    || entry.solved > prev.solved
    || (entry.solved === prev.solved && entry.accuracy > prev.accuracy)
    || (entry.solved === prev.solved && entry.accuracy === prev.accuracy && entry.xp > prev.xp);
  let isBest = false;
  if (better) {
    data.bests[run.mode] = { ...entry, previous: prev ? { solved: prev.solved, accuracy: prev.accuracy, xp: prev.xp, date: prev.date } : null };
    isBest = true;
  }
  data.runs.unshift(entry);
  data.runs = data.runs.slice(0, 14);
  const totals = data.totals || { runs: 0, solved: 0, xp: 0, bestCombo: 0 };
  totals.runs = (totals.runs || 0) + 1;
  totals.solved = (totals.solved || 0) + entry.solved;
  totals.xp = (totals.xp || 0) + entry.xp;
  totals.bestCombo = Math.max(totals.bestCombo || 0, entry.bestCombo || 0);
  data.totals = totals;
  write(BLITZ_KEY, data);
  recordBlitzResult({ mode: run.mode, xp: entry.xp, solved: entry.solved });
  return { entry, isBest, prevBest: prev, data };
}

export function getExamData() {
  const d = read(EXAM_KEY, { bests: {}, attempts: [] });
  if (!d.bests) d.bests = {};
  if (!Array.isArray(d.attempts)) d.attempts = [];
  return d;
}

export function saveExamAttempt({ examId, title, correct, total, pct, elapsedSecs }) {
  const data = getExamData();
  const date = new Date().toISOString();
  const attempt = { id: `a${Date.now().toString(36)}`, examId, title, correct, total, pct: Math.round(pct * 10) / 10, elapsedSecs, date };
  const prev = data.bests[examId] || null;
  const isBest = !prev || attempt.pct > prev.pct || (attempt.pct === prev.pct && attempt.correct > prev.correct);
  if (isBest) {
    data.bests[examId] = { ...attempt, attempts: (prev?.attempts || 0) + 1, date };
  } else if (prev) {
    prev.attempts = (prev.attempts || 0) + 1;
    data.bests[examId] = prev;
  }
  data.attempts.unshift(attempt);
  data.attempts = data.attempts.slice(0, 20);
  write(EXAM_KEY, data);
  const xp = correct * 10 + (total > 0 && correct === total ? 20 : 0);
  recordExamResult({ examId, xp, correct });
  return { attempt, isBest, prevBest: prev, xpGained: xp, data };
}

export function formatDurationLabel(secs) {
  const m = Math.floor(secs / 60);
  const s = secs % 60;
  return `${m}:${String(s).padStart(2, '0')}`;
}
