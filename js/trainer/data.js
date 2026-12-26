/**
 * Training content: mode metadata, curated visual puzzles and question generators.
 */
import { PRESETS, clonePresetItems } from '../data/presets.js';
import { prettyMath } from '../math/parser.js';

export const MODES = {
  mental: {
    mode: 'mental', title: 'Mental Math', eyebrow: 'MENTAL MATH', icon: 'calculator', color: '#E29212',
    total: 10, xp: 10, desc: 'Quick arithmetic with a visual scratchpad.',
  },
  numbertheory: {
    mode: 'numbertheory', title: 'Number Theory', eyebrow: 'NUMBER THEORY', icon: 'shapes', color: '#0E9E7B',
    total: 8, xp: 15, desc: 'Factors, primes, gcds & remainders.',
  },
  forge: {
    mode: 'forge', title: 'Function Forge', eyebrow: 'FUNCTION FORGE · BLOCK BUILDER', icon: 'function', color: '#3B63F6',
    total: 4, xp: 20, desc: 'Build a function to match the target curve.',
  },
  systems: {
    mode: 'systems', title: 'System Detective', eyebrow: 'SYSTEM DETECTIVE · VISUAL QUIZ', icon: 'orbit', color: '#855CF8',
    total: 5, xp: 15, desc: 'Read the live system and choose its property.',
  },
  matrix: {
    mode: 'matrix', title: 'Matrix Forge', eyebrow: 'MATRIX FORGE · LINEAR ALGEBRA', icon: 'transform', color: '#FF6B4A',
    total: 5, xp: 20, desc: 'Write the matrix behind each transformation.',
  },
  numberline: {
    mode: 'numberline', title: 'Number Line', eyebrow: 'NUMBER LINE · DRAG & MATCH', icon: 'numberLine', color: '#0D9FBD',
    total: 5, xp: 15, desc: 'Reposition, stretch, flip and shear a number line.',
  },
  daily: {
    mode: 'daily', title: 'Daily Mix', eyebrow: 'DAILY MIX · INTERLEAVED PROCEDURAL', icon: 'spark', color: '#3B63F6',
    total: 10, xp: 10, desc: 'Ten fresh, non-trivial tasks interleaved across every domain.',
  },
  quiz: {
    mode: 'quiz', title: 'Auto Quiz', eyebrow: 'AUTO QUIZ · PROCEDURAL GENERATOR', icon: 'shuffle', color: '#3B63F6',
    total: 10, xp: 10, desc: 'Generate endless seeded quizzes with question-specific hints and slip diagnoses.',
  },
};

export const TRACKS = [
  {
    mode: 'forge', title: 'Function Forge', tag: 'Block builder', icon: 'function', color: '#3B63F6',
    desc: 'Stack transformation blocks on basic functions until your curve lands on the target.',
    meta: '4 curve puzzles', preview: 'forge',
  },
  {
    mode: 'systems', title: 'System Detective', tag: 'Visual quiz', icon: 'orbit', color: '#855CF8',
    desc: 'Read live orbits and systems like a detective — then pick the property that must be true.',
    meta: '5 visual cases', preview: 'systems',
  },
  {
    mode: 'matrix', title: 'Matrix Forge', tag: 'Linear algebra', icon: 'transform', color: '#FF6B4A',
    desc: 'Read a transformed plane and write the 2×2 matrix that produces it. Watch your answer move the grid.',
    meta: '5 matrix puzzles', preview: 'matrix',
  },
  {
    mode: 'numberline', title: 'Number Line', tag: 'Drag & match', icon: 'numberLine', color: '#0D9FBD',
    desc: 'Reposition, stretch, reflect and shear a number line by dragging its endpoints onto the target.',
    meta: '5 drag challenges', preview: 'numberline',
  },
  {
    mode: 'mental', title: 'Mental Math', tag: 'Speed sprint', icon: 'calculator', color: '#E29212',
    desc: 'Add, subtract, multiply and divide in your head while a visual scratchpad shows the structure.',
    meta: '10 questions · speed bonus', preview: 'mental',
  },
  {
    mode: 'numbertheory', title: 'Number Theory', tag: 'Pattern hunt', icon: 'shapes', color: '#0E9E7B',
    desc: 'Primes, factors, gcds, lcms and remainders — see why numbers behave the way they do.',
    meta: '8 questions', preview: 'numbertheory',
  },
];

// ===========================================================================
// Function Forge
// ===========================================================================
export const BASE_SHAPES = [
  { id: 'square', label: 'x²', expr: 'x^2', display: 'x²' },
  { id: 'abs', label: '|x|', expr: 'abs(x)', display: '|x|' },
  { id: 'sqrt', label: '√x', expr: 'sqrt(x)', display: '√x' },
  { id: 'sin', label: 'sin x', expr: 'sin(x)', display: 'sin(x)' },
  { id: 'cos', label: 'cos x', expr: 'cos(x)', display: 'cos(x)' },
  { id: 'recip', label: '1/x', expr: '1/x', display: '1/x' },
  { id: 'cubic', label: 'x³', expr: 'x^3', display: 'x³' },
  { id: 'exp2', label: '2ˣ', expr: '2^x', display: '2ˣ' },
];

export const BLOCK_DEFS = {
  shiftR: { label: 'Shift right', arrow: '→', group: 'move', hasValue: true, default: 1, verb: (v) => `right ${v}` },
  shiftL: { label: 'Shift left', arrow: '←', group: 'move', hasValue: true, default: 1, verb: (v) => `left ${v}` },
  shiftU: { label: 'Shift up', arrow: '↑', group: 'move', hasValue: true, default: 1, verb: (v) => `up ${v}` },
  shiftD: { label: 'Shift down', arrow: '↓', group: 'move', hasValue: true, default: 1, verb: (v) => `down ${v}` },
  scaleV: { label: 'Scale y', arrow: '↕', group: 'scale', hasValue: true, default: 2, min: 0.05, verb: (v) => `×${v} vertically` },
  scaleH: { label: 'Scale x', arrow: '↔', group: 'scale', hasValue: true, default: 2, min: 0.05, verb: (v) => `×${v} horizontally` },
  reflectX: { label: 'Flip x-axis', arrow: '⇅', group: 'flip', hasValue: false, verb: () => 'flip over x-axis' },
  reflectY: { label: 'Flip y-axis', arrow: '⇄', group: 'flip', hasValue: false, verb: () => 'flip over y-axis' },
};

function numStr(v) {
  const r = Math.round(v * 1000) / 1000;
  return String(Object.is(r, -0) ? 0 : r);
}

function tidyParens(expr) {
  let s = expr;
  for (let i = 0; i < 5; i++) {
    const next = s
      .replace(/\(\((-?x(?: [+-] [0-9.]+)?)\)\)/g, '($1)')
      .replace(/\(\(([^()]+)\)\)/g, '($1)');
    if (next === s) break;
    s = next;
  }
  return s;
}

function hasTopLevelAddSub(s) {
  let depth = 0;
  for (let i = 0; i < s.length; i++) {
    const c = s[i];
    if (c === '(') depth++;
    else if (c === ')') depth = Math.max(0, depth - 1);
    else if (depth === 0 && (c === '+' || c === '-')) return true;
  }
  return false;
}
function wrapLow(s) { return hasTopLevelAddSub(s) ? `(${s})` : s; }

/** Compile visual blocks into a plain math expression in x. */
export function buildForgeExpression(baseId, blocks) {
  const base = BASE_SHAPES.find((b) => b.id === baseId) || BASE_SHAPES[0];
  let s = base.expr;
  const subX = (expr, rep) => expr.replace(/\bx\b/g, rep);
  for (const block of blocks) {
    const k = numStr(Math.abs(block.value ?? 0));
    switch (block.type) {
      case 'shiftR': if (k !== '0') s = subX(s, `(x - ${k})`); break;
      case 'shiftL': if (k !== '0') s = subX(s, `(x + ${k})`); break;
      case 'shiftU': if (k !== '0') s = `${wrapLow(s)} + ${k}`; break;
      case 'shiftD': if (k !== '0') s = `${wrapLow(s)} - ${k}`; break;
      case 'scaleV': if (k !== '1') s = `${k} * ${wrapLow(s)}`; break;
      case 'scaleH': if (k !== '1') s = subX(s, `(x / ${k})`); break;
      case 'reflectX': s = `-${wrapLow(s)}`; break;
      case 'reflectY': s = subX(s, '(-x)'); break;
      default: break;
    }
    s = tidyParens(s);
  }
  return tidyParens(s);
}

/** Human recipe rendered in the formula preview (compiled expression stays separate). */
export function forgeFormulaDisplay(baseId, blocks) {
  const base = BASE_SHAPES.find((b) => b.id === baseId);
  if (!base) return '';
  const expr = buildForgeExpression(baseId, blocks);
  return prettyMath(expr)
    .replace(/abs\(/g, 'abs(')
    .replace(/sqrt\(/g, '√(');
}

const FORGE_CHALLENGES = [
  {
    id: 'parabola', title: 'Uphill parabola',
    brief: 'A parabola with its vertex at (2, −1).',
    hint: 'Base x² → shift right 2 → shift down 1.',
    base: 'square', blocks: [{ type: 'shiftR', value: 2 }, { type: 'shiftD', value: 1 }],
    view: { xMin: -3.4, xMax: 6.4, yMin: -3.2, yMax: 7.6 },
  },
  {
    id: 'arch', title: 'Flipped arch',
    brief: 'An upside-down parabola peaking at (−1, 4).',
    hint: 'Base x² → flip over the x-axis → shift left 1 → shift up 4.',
    base: 'square', blocks: [{ type: 'reflectX' }, { type: 'shiftL', value: 1 }, { type: 'shiftU', value: 4 }],
    view: { xMin: -5.6, xMax: 3.6, yMin: -5.2, yMax: 5.4 },
  },
  {
    id: 'vshape', title: 'Stretched V',
    brief: 'A steep V with its point at (1, −2).',
    hint: 'Base |x| → scale y ×3 → shift right 1 → shift down 2.',
    base: 'abs', blocks: [{ type: 'scaleV', value: 3 }, { type: 'shiftR', value: 1 }, { type: 'shiftD', value: 2 }],
    view: { xMin: -4.2, xMax: 6.2, yMin: -4.2, yMax: 7.8 },
  },
  {
    id: 'wave', title: 'Wave rider',
    brief: 'A sine wave with amplitude 2, shifted to (1, 1).',
    hint: 'Base sin x → scale y ×2 → shift right 1 → shift up 1.',
    base: 'sin', blocks: [{ type: 'scaleV', value: 2 }, { type: 'shiftR', value: 1 }, { type: 'shiftU', value: 1 }],
    view: { xMin: -6.6, xMax: 6.6, yMin: -2.4, yMax: 4.2 },
  },
  {
    id: 'radical', title: 'Radical shift',
    brief: 'A square-root curve starting at (−3, −2).',
    hint: 'Base √x → shift left 3 → shift down 2.',
    base: 'sqrt', blocks: [{ type: 'shiftL', value: 3 }, { type: 'shiftD', value: 2 }],
    view: { xMin: -5.6, xMax: 6.4, yMin: -4.4, yMax: 3.8 },
  },
  {
    id: 'hyperbola', title: 'Mirror hyperbola',
    brief: 'The reciprocal curve 1/x, moved to (−1, 1) and stretched ×2.',
    hint: 'Base 1/x → shift left 1 → scale y ×2 → shift up 1.',
    base: 'recip', blocks: [{ type: 'shiftL', value: 1 }, { type: 'scaleV', value: 2 }, { type: 'shiftU', value: 1 }],
    view: { xMin: -6.6, xMax: 4.6, yMin: -4.4, yMax: 6.2 },
  },
  {
    id: 'cubic', title: 'Cubic valley',
    brief: 'A gentle S-curve with a plateau at (2, 1).',
    hint: 'Base x³ → shift right 2 → scale y ×0.25 → shift up 1.',
    base: 'cubic', blocks: [{ type: 'shiftR', value: 2 }, { type: 'scaleV', value: 0.25 }, { type: 'shiftU', value: 1 }],
    view: { xMin: -2.4, xMax: 6.4, yMin: -3.2, yMax: 5.2 },
  },
  {
    id: 'cosine', title: 'Cosine stretch',
    brief: 'A cosine wave stretched to period 4π, amplitude 2, shifted down 1.',
    hint: 'Base cos x → scale x ×2 → scale y ×2 → shift down 1.',
    base: 'cos', blocks: [{ type: 'scaleH', value: 2 }, { type: 'scaleV', value: 2 }, { type: 'shiftD', value: 1 }],
    view: { xMin: -7.8, xMax: 7.8, yMin: -3.8, yMax: 2.8 },
  },
].map((c) => ({
  ...c,
  targetExpr: buildForgeExpression(c.base, c.blocks),
}));

/** Pick 4 challenges: always start with the parabola, then 3 others at random. */
export function pickForgeChallenges() {
  const first = FORGE_CHALLENGES[0];
  const rest = shuffle(FORGE_CHALLENGES.slice(1)).slice(0, 3);
  return [first, ...rest];
}

// ===========================================================================
// System Detective
// ===========================================================================
function presetWorld(presetId) {
  const p = PRESETS.find((x) => x.id === presetId);
  return { items: clonePresetItems(p), view: { ...p.view } };
}

export const SYSTEM_CHALLENGES = [
  {
    id: 'orbit', title: 'Orbital paths',
    tag: 'Orbital system · e = 0.68',
    intro: 'A planet moves around its sun along',
    formula: 'P(a) = (4 cos a, 4√(1 − e²) sin a)',
    question: 'What best describes the path of the planet?',
    options: ['A circle', 'An ellipse', 'A parabola', 'A hyperbola'],
    correct: 1,
    explanation: 'Squashing only the y-coordinate turns the circle into an ellipse. Since 0 < e < 1, the path stays closed around the sun — open the Elliptical Orbit recipe in Graph Studio to drag e and watch the orbit flatten.',
    world: presetWorld('orbit'), autoplay: true,
  },
  {
    id: 'symmetry', title: 'Hidden symmetry',
    tag: 'Six-fold flower · petals from one shape',
    intro: 'The outer flower is built by rotating one petal by 60° repeatedly around O.',
    formula: 'Petal, Rotate(Petal, 60°, O), Rotate(Petal, 120°, O), …',
    question: 'What is the rotational symmetry order of the full outer flower?',
    options: ['3', '4', '6', '12'],
    correct: 2,
    explanation: 'A 60° turn maps the flower onto itself, and 360° ÷ 60° = 6. Drag A, B or C on the canvas — every rotated copy updates and the six-fold symmetry survives.',
    world: presetWorld('symmetry'), autoplay: true,
  },
  {
    id: 'tangent', title: 'A touching pair',
    tag: 'Two circles · one shared point?',
    intro: 'Two circles share a plane:',
    formula: 'x² + y² = 9   and   (x − 5)² + y² = 4',
    question: 'How many points satisfy both equations at once?',
    options: ['0 — they miss each other', '1 — they are tangent', '2 — they cross twice', 'Infinitely many'],
    correct: 1,
    explanation: 'Their centres are 5 apart, while the radii are 3 and 2. Because 5 = 3 + 2, the circles touch externally at exactly one point: T = (3, 0).',
    world: {
      view: { xMin: -4.9, xMax: 8.7, yMin: -4.0, yMax: 4.0 },
      items: [
        { text: 'x^2 + y^2 = 9', color: '#3B63F6' },
        { text: '(x - 5)^2 + y^2 = 4', color: '#FF6B4A' },
        { text: 'O = (0, 0)', color: '#64748B', pointRadius: 4.5 },
        { text: 'C = (5, 0)', color: '#FF6B4A', pointRadius: 4.5 },
        { text: 'T = (3, 0)', color: '#E29212', pointRadius: 6 },
        { text: 'Segment(O, C)', color: '#64748B', dash: [4, 5], lineWidth: 1.8 },
      ],
    },
    autoplay: false,
  },
  {
    id: 'parabola', title: 'Line meets parabola',
    tag: 'Nonlinear system · count the crossings',
    intro: 'A line and a parabola share one plane:',
    formula: 'y = x² − 2   and   y = 2x + 1',
    question: 'How many real solutions (x, y) does this system have?',
    options: ['0', '1', '2', '3'],
    correct: 2,
    explanation: 'Set the right sides equal: x² − 2 = 2x + 1 → x² − 2x − 3 = 0 → (x − 3)(x + 1) = 0. So x = −1 and x = 3: two intersection points, (−1, −1) and (3, 7). Pan or zoom to check both.',
    world: {
      view: { xMin: -4.4, xMax: 5.0, yMin: -4.2, yMax: 8.6 },
      items: [
        { text: 'y = x^2 - 2', color: '#3B63F6' },
        { text: 'y = 2x + 1', color: '#FF6B4A' },
      ],
    },
    autoplay: false,
  },
  {
    id: 'rose', title: 'Counting petals',
    tag: 'Polar rose · k = 3',
    intro: 'A polar curve winds around the origin:',
    formula: 'r = 3 cos(3θ)',
    question: 'How many petals does this rose have?',
    options: ['2', '3', '4', '6'],
    correct: 1,
    explanation: 'For r = a cos(kθ), an odd k gives exactly k petals; an even k gives 2k petals. Here k = 3, so the rose closes after 3 petals. Compare with the k = 4 recipe in the library, which has 8 petals.',
    world: presetWorld('rose'), autoplay: false, lockSliders: true,
  },
].map((c) => ({
  ...c,
  items: c.world.items.map((it) => ({ ...it })),
}));

// ===========================================================================
// Matrix Forge
// ===========================================================================
export const MATRIX_CHALLENGES = [
  {
    id: 'rot90', title: 'Quarter turn',
    prompt: 'Write the matrix that rotates the plane 90° counter-clockwise.',
    hint: 'Where does î = (1, 0) land? Where does ĵ = (0, 1) land? Those two landing points are the columns of the matrix.',
    target: [[0, -1], [1, 0]],
    explanation: 'A 90° turn sends î = (1, 0) to (0, 1) and ĵ = (0, 1) to (−1, 0). Putting those images in as columns gives [[0, −1], [1, 0]].',
    verdict: 'det = 1: a pure rotation preserves area and orientation.',
  },
  {
    id: 'stretch', title: 'Stretch east–west',
    prompt: 'Write the matrix that doubles every x-coordinate and leaves y unchanged.',
    hint: '(x, y) ↦ (2x, y). Track what happens to the two basis vectors.',
    target: [[2, 0], [0, 1]],
    explanation: 'î stretches to (2, 0) while ĵ stays at (0, 1). As columns that is [[2, 0], [0, 1]]. The determinant 2 says areas double.',
    verdict: 'det = 2: areas grow by a factor of 2.',
  },
  {
    id: 'shearx', title: 'Horizontal shear',
    prompt: 'Write the matrix for the shear (x, y) ↦ (x + y, y).',
    hint: 'The x-coordinate gets y added to it. î stays put; ĵ slides one unit to the right.',
    target: [[1, 1], [0, 1]],
    explanation: 'î = (1, 0) ↦ (1, 0) and ĵ = (0, 1) ↦ (1, 1). As columns: [[1, 1], [0, 1]]. A shear keeps area unchanged but slants the grid.',
    verdict: 'det = 1: shear is area-preserving.',
  },
  {
    id: 'reflect', title: 'Mirror across y = x',
    prompt: 'Write the matrix that reflects every point across the line y = x.',
    hint: 'Reflection swaps the coordinates: (x, y) ↦ (y, x). Follow î and ĵ.',
    target: [[0, 1], [1, 0]],
    explanation: 'î = (1, 0) ↦ (0, 1) and ĵ = (0, 1) ↦ (1, 0), so the columns swap: [[0, 1], [1, 0]]. The determinant is −1, which flags a mirror flip.',
    verdict: 'det = −1: orientation flips, area is preserved.',
  },
  {
    id: 'diag', title: 'Rotate and grow',
    prompt: 'Write the matrix that sends î to (1, 1) and ĵ to (−1, 1).',
    hint: 'The image of î is the first column, and the image of ĵ is the second column. Read the amber arrows!',
    target: [[1, -1], [1, 1]],
    explanation: 'Columns are the images of î and ĵ: (1, 1) and (−1, 1), so A = [[1, −1], [1, 1]]. It rotates by 45° and stretches lengths by √2, so area doubles: det = 2.',
    verdict: 'det = 2: rotate by 45° and scale by √2.',
  },
];

// ===========================================================================
// Number Line challenges
// ===========================================================================
export const NUMBERLINE_CHALLENGES = [
  {
    id: 'reposition', title: 'Slide to the right', kind: 'Reposition',
    prompt: 'Move the whole number line so every marker sits on its amber target.',
    hint: 'Keep the length and direction the same — shift both endpoints 2 units right.',
    start: { x: 0, y: 0 }, end: { x: 4, y: 0 },
    target: { a: { x: 2, y: 0 }, b: { x: 6, y: 0 } },
    explanation: 'Both endpoints moved by (2, 0), so the rule is T(n) = (2 + n, 0). The length and direction stayed exactly the same.',
  },
  {
    id: 'stretch', title: 'Stretch it out', kind: 'Scale',
    prompt: 'Move the endpoints so the markers match the amber target.',
    hint: 'Keep marker 0 at the origin. Pull marker 4 from x = 4 to x = 6.',
    start: { x: 0, y: 0 }, end: { x: 4, y: 0 },
    target: { a: { x: 0, y: 0 }, b: { x: 6, y: 0 } },
    explanation: 'Every unit step grew from 1 to 1.5: T(n) = (1.5n, 0). That is a uniform stretch by a factor of 3/2.',
  },
  {
    id: 'reflect', title: 'Flip direction', kind: 'Reflection',
    prompt: 'Move the endpoints so the markers match the amber target.',
    hint: 'Marker 0 stays at the origin, but the positive direction now points left.',
    start: { x: 0, y: 0 }, end: { x: 4, y: 0 },
    target: { a: { x: 0, y: 0 }, b: { x: -4, y: 0 } },
    explanation: 'Each positive number moved to its negative: T(n) = (−n, 0). The line was reflected across 0.',
  },
  {
    id: 'shear', title: 'Tilt it like a shear', kind: 'Shear',
    prompt: 'Move the endpoints so the markers match the amber target.',
    hint: 'Leave marker 0 at the origin and drag marker 4 up to (4, 2).',
    start: { x: 0, y: 0 }, end: { x: 4, y: 0 },
    target: { a: { x: 0, y: 0 }, b: { x: 4, y: 2 } },
    explanation: 'Each unit step now moves (1, 0.5): T(n) = (n, 0.5n). The horizontal spacing stayed the same while height drifted upward — that is a shear.',
  },
  {
    id: 'composite', title: 'Move, squash & tilt', kind: 'Composite',
    prompt: 'Move the endpoints so the markers match the amber target.',
    hint: 'Marker 0 belongs at (−1.5, −0.5) and marker 4 at (1.5, 1.5).',
    start: { x: 0, y: 0 }, end: { x: 4, y: 0 },
    target: { a: { x: -1.5, y: -0.5 }, b: { x: 1.5, y: 1.5 } },
    explanation: 'The rule is T(n) = (−1.5, −0.5) + n·(0.75, 0.5). It combines a shift with a shorter, tilted step — a shear plus a scale.',
  },
];

// ===========================================================================
// Mental Math generators
// ===========================================================================
function rnd(min, max) { return Math.floor(Math.random() * (max - min + 1)) + min; }
function pick(arr) { return arr[Math.floor(Math.random() * arr.length)]; }
export function shuffle(arr) {
  const a = [...arr];
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}

function qAdd() {
  const a = rnd(24, 78), b = rnd(18, 69);
  return {
    kind: 'add', a, b, answer: a + b,
    text: `${a} + ${b}`, title: 'Add in your head',
    explain: `Break it apart: ${a} + ${b} = ${a} + ${Math.floor(b / 10) * 10} + ${b % 10} = ${a + Math.floor(b / 10) * 10} + ${b % 10} = ${a + b}.`,
    visual: { type: 'line', start: a, delta: b, answer: a + b, domain: [0, Math.ceil((a + b) / 10) * 10] },
  };
}
function qSub() {
  const a = rnd(52, 98), b = rnd(17, 48);
  return {
    kind: 'sub', a, b, answer: a - b,
    text: `${a} − ${b}`, title: 'Subtract in your head',
    explain: `Count up or take away in parts: ${a} − ${b} = ${a} − ${Math.floor(b / 10) * 10} − ${b % 10} = ${a - Math.floor(b / 10) * 10} − ${b % 10} = ${a - b}.`,
    visual: { type: 'line', start: a, delta: -b, answer: a - b, domain: [0, Math.ceil(a / 10) * 10] },
  };
}
function qMulBig() {
  const a = rnd(21, 39), b = rnd(3, 5);
  return {
    kind: 'mul', a, b, answer: a * b,
    text: `${a} × ${b}`, title: 'Multiply in your head',
    explain: `Split ${a} into ${Math.floor(a / 10) * 10} + ${a % 10}: (${Math.floor(a / 10) * 10} × ${b}) + (${a % 10} × ${b}) = ${Math.floor(a / 10) * 10 * b} + ${(a % 10) * b} = ${a * b}.`,
    visual: { type: 'groups', value: a, groups: b, answer: a * b },
  };
}
function qMul2() {
  const a = rnd(12, 19), b = rnd(3, 8);
  return {
    kind: 'mul', a, b, answer: a * b,
    text: `${a} × ${b}`, title: 'Multiply in your head',
    explain: `Split ${a} into 10 + ${a - 10}: (10 × ${b}) + (${a - 10} × ${b}) = ${10 * b} + ${(a - 10) * b} = ${a * b}.`,
    visual: { type: 'groups', value: a, groups: b, answer: a * b },
  };
}
function qSquare() {
  const n = rnd(11, 19);
  return {
    kind: 'square', a: n, answer: n * n,
    text: `${n}²`, title: 'Square it',
    explain: `Use (10 + ${n - 10})² = 100 + 2·10·${n - 10} + ${n - 10}² = 100 + ${20 * (n - 10)} + ${(n - 10) ** 2} = ${n * n}.`,
    visual: { type: 'square', n, answer: n * n },
  };
}
function qPercent() {
  const p = pick([10, 20, 25, 50, 10, 20]);
  const n = p === 25 ? pick([40, 60, 80, 120, 160, 200]) : p === 20 ? pick([35, 45, 65, 80, 120, 150]) : pick([30, 50, 70, 90, 120, 150, 240]);
  return {
    kind: 'percent', p, a: n, answer: (p / 100) * n,
    text: `${p}% of ${n}`, title: 'Find the percentage',
    explain: `${p}% = ${p}/100. Take 10% of ${n} (which is ${n / 10}) and scale: ${p / 100} × ${n} = ${(p / 100) * n}.`,
    visual: { type: 'percent', p, n, answer: (p / 100) * n },
  };
}
function qDiv() {
  const b = rnd(3, 9), q = rnd(4, 12), a = b * q;
  return {
    kind: 'div', a, b, answer: q,
    text: `${a} ÷ ${b}`, title: 'Divide in your head',
    explain: `Ask “${b} times what is ${a}?” Since ${b} × ${q} = ${a}, the answer is ${q}.`,
    visual: { type: 'divide', total: a, groupSize: b, answer: q },
  };
}
function qMissing() {
  const a = rnd(3, 8), b = rnd(4, 12), product = a * b;
  return {
    kind: 'missing', a, b, answer: b, product,
    text: `${a} × ? = ${product}`, title: 'Find the missing factor',
    explain: `${product} ÷ ${a} = ${b}, so the missing factor is ${b}.`,
    visual: { type: 'array', rows: a, cols: b, askCols: true, answer: b },
  };
}
function qAdd3() {
  const a = rnd(112, 388), b = rnd(24, 79);
  return {
    kind: 'add', a, b, answer: a + b,
    text: `${a} + ${b}`, title: 'Add in your head',
    explain: `Add the tens and ones separately, or round ${b} to ${Math.ceil(b / 10) * 10} and adjust: ${a} + ${Math.ceil(b / 10) * 10} − ${Math.ceil(b / 10) * 10 - b} = ${a + b}.`,
    visual: { type: 'line', start: a, delta: b, answer: a + b, domain: [0, Math.ceil((a + b) / 20) * 20] },
  };
}

export function generateMentalQuestions(count = 10) {
  const qs = [qAdd(), qSub(), qMul2(), qSquare(), qPercent(), qDiv(), qMissing(), qMulBig(), qAdd3(), qSub()];
  return qs.slice(0, count);
}

// ===========================================================================
// Number Theory generators
// ===========================================================================
function primeFactors(n) {
  const fac = [];
  let x = n;
  for (let p = 2; p * p <= x; p++) {
    while (x % p === 0) { fac.push(p); x /= p; }
  }
  if (x > 1) fac.push(x);
  return fac;
}
function gcd(a, b) { while (b) [a, b] = [b, a % b]; return a; }
function lcm(a, b) { return (a / gcd(a, b)) * b; }
function factorString(fac) {
  const counts = new Map();
  for (const p of fac) counts.set(p, (counts.get(p) || 0) + 1);
  return [...counts.entries()].map(([p, e]) => (e === 1 ? `${p}` : `${p}${sup(e)}`)).join(' × ');
}
function sup(n) {
  const map = { 0: '⁰', 1: '¹', 2: '²', 3: '³', 4: '⁴', 5: '⁵', 6: '⁶' };
  return String(n).split('').map((c) => map[c] || c).join('');
}
function divisorCount(n) {
  const fac = primeFactors(n);
  const counts = new Map();
  for (const p of fac) counts.set(p, (counts.get(p) || 0) + 1);
  return { tau: [...counts.values()].reduce((acc, e) => acc * (e + 1), 1), counts, fac };
}

function ntGcd() {
  const [a, b] = pick([[24, 36], [18, 30], [36, 48], [42, 56], [54, 72], [30, 45], [48, 60], [28, 42], [40, 64]]);
  const ans = gcd(a, b);
  return {
    type: 'gcd', answerType: 'number', title: 'Greatest common divisor',
    text: `What is the greatest common divisor of ${a} and ${b}?`, answer: ans,
    explain: `${a} = ${factorString(primeFactors(a))} and ${b} = ${factorString(primeFactors(b))}. Shared prime factors give gcd = ${ans}.`,
    visual: { type: 'tiles', a, b, mode: 'gcd', answer: ans },
  };
}
function ntLcm() {
  const [a, b] = pick([[6, 8], [4, 10], [6, 9], [8, 12], [5, 6], [9, 12], [10, 15], [12, 18], [8, 14]]);
  const ans = lcm(a, b);
  return {
    type: 'lcm', answerType: 'number', title: 'Least common multiple',
    text: `What is the least common multiple of ${a} and ${b}?`, answer: ans,
    explain: `${a} = ${factorString(primeFactors(a))} and ${b} = ${factorString(primeFactors(b))}. Take the highest power of each prime: lcm = ${factorString(primeFactors(ans))} = ${ans}.`,
    visual: { type: 'tiles', a, b, mode: 'lcm', answer: ans },
  };
}
function ntMod() {
  const m = pick([4, 5, 6, 7, 8, 9]);
  const k = rnd(2, 5), r = rnd(1, m - 1), n = m * k + r;
  return {
    type: 'mod', answerType: 'number', title: 'Modular arithmetic',
    text: `What is ${n} mod ${m}?`, answer: r,
    explain: `${n} = ${m} × ${k} + ${r}. On a clock with ${m} hours, ${n} steps lands on ${r}, so ${n} mod ${m} = ${r}.`,
    visual: { type: 'clock', n, m, answer: r, hidePointer: false },
  };
}
function ntDivisors() {
  const n = pick([24, 36, 40, 48, 60, 72, 84, 96, 100]);
  const { tau, counts } = divisorCount(n);
  const pieces = [...counts.entries()].map(([p, e]) => `(${e} + 1)`);
  return {
    type: 'divisors', answerType: 'number', title: 'Counting divisors',
    text: `How many positive divisors does ${n} have?`, answer: tau,
    explain: `${n} = ${factorString(primeFactors(n))}. A divisor picks each prime exponent from 0 up to its maximum, so the count is ${pieces.join(' × ')} = ${tau}.`,
    visual: { type: 'factorwall', n, mode: 'divisors', answer: tau },
  };
}
function ntPrime() {
  const sets = [
    { list: [51, 57, 59, 63], prime: 59 },
    { list: [33, 39, 41, 49], prime: 41 },
    { list: [67, 69, 77, 87], prime: 67 },
    { list: [73, 75, 81, 91], prime: 73 },
    { list: [53, 55, 65, 85], prime: 53 },
    { list: [79, 87, 93, 95], prime: 79 },
  ];
  const s = pick(sets);
  const options = shuffle(s.list);
  return {
    type: 'prime', answerType: 'choice', title: 'Prime spotting',
    text: 'Which of these numbers is prime?', options: options.map(String), answer: String(s.prime), correctIndex: options.indexOf(s.prime),
    explain: `${s.prime} has no divisors other than 1 and itself. The others factor: ${options.filter((x) => x !== s.prime).map((x) => `${x} = ${primeFactors(x)[0]} × ${x / primeFactors(x)[0]}`).join(', ')}.`,
    visual: { type: 'cards', mode: 'prime', candidates: options, answer: s.prime },
  };
}
function ntFactorize() {
  const n = pick([36, 48, 60, 72, 84, 90, 96, 100, 120, 54]);
  const fac = primeFactors(n);
  const right = factorString(fac);
  const wrongs = new Set();
  while (wrongs.size < 3) {
    const f = [...fac];
    // perturb exponents / primes
    const mutated = [];
    const counts = new Map();
    for (const p of f) counts.set(p, (counts.get(p) || 0) + 1);
    const keys = [...counts.keys()];
    const key = pick(keys);
    const e = counts.get(key);
    const variants = [key, ...keys.filter((k) => k !== key), 2, 3, 5, 7];
    const newP = pick(variants);
    counts.set(key, e - 1);
    counts.set(newP, (counts.get(newP) || 0) + 1);
    for (const [p, ex] of counts.entries()) {
      if (ex <= 0) continue;
      for (let i = 0; i < ex; i++) mutated.push(p);
    }
    const val = mutated.reduce((a, b) => a * b, 1);
    if (val !== n) wrongs.add(factorString(mutated.sort((a, b) => a - b)));
  }
  const options = shuffle([right, ...wrongs]);
  return {
    type: 'factor', answerType: 'choice', title: 'Prime factorisation',
    text: `What is the prime factorisation of ${n}?`, options, answer: right, correctIndex: options.indexOf(right),
    explain: `${n} = ${right}. Divide repeatedly by the smallest prime that fits: ${fac.join(' → ')}.`,
    visual: { type: 'factorwall', n, mode: 'factor', answer: right },
  };
}
function ntRemainder() {
  const m = pick([4, 5, 6, 7, 8, 9]);
  const r = rnd(1, m - 1), k = rnd(2, 5);
  const good = m * k + r;
  const options = new Set([good]);
  while (options.size < 4) {
    const cand = m * rnd(1, 7) + pick([0, 1, 2, m - 1, (r + 1) % m, (r + m - 1) % m]);
    if (cand > 0 && cand !== good) options.add(cand);
  }
  const arr = shuffle([...options]);
  return {
    type: 'remainder', answerType: 'choice', title: 'Remainders',
    text: `Which number leaves a remainder of ${r} when divided by ${m}?`,
    options: arr.map(String), answer: String(good), correctIndex: arr.indexOf(good),
    explain: `${good} = ${m} × ${k} + ${r}, so its remainder is ${r}. Check others by dividing by ${m}.`,
    visual: { type: 'clock', n: good, m, answer: r, hidePointer: true },
  };
}
function ntDivisibility() {
  const d = pick([3, 4, 6, 9]);
  const base = d * rnd(12, 45);
  const distractors = new Set();
  while (distractors.size < 3) {
    const x = base + rnd(1, 11) * (Math.random() < 0.5 ? 1 : -1);
    if (x > 10 && x % d !== 0) distractors.add(x);
  }
  const arr = shuffle([base, ...distractors]);
  return {
    type: 'divisibility', answerType: 'choice', title: 'Divisibility rules',
    text: `Which number is divisible by ${d}?`,
    options: arr.map(String), answer: String(base), correctIndex: arr.indexOf(base),
    explain: `${base} ÷ ${d} = ${base / d} exactly. ${d === 3 ? 'A number is divisible by 3 when its digit sum is divisible by 3.' : d === 9 ? 'A number is divisible by 9 when its digit sum is divisible by 9.' : d === 4 ? 'A number is divisible by 4 when its last two digits form a multiple of 4.' : 'A number is divisible by 6 when it is divisible by both 2 and 3.'}`,
    visual: { type: 'cards', mode: 'div', candidates: arr, answer: base, divisor: d },
  };
}

export function generateNumberTheoryQuestions() {
  return [ntGcd(), ntLcm(), ntMod(), ntDivisors(), ntPrime(), ntFactorize(), ntRemainder(), ntDivisibility()];
}

/** Mixed daily warm-up: 4 arithmetic + 4 number theory questions. */
export function generateDailyQuestions() {
  const mental = [qAdd(), qMulBig(), qSquare(), qPercent()];
  const nt = [ntGcd(), ntMod(), ntPrime(), ntDivisors()];
  return [...mental, ...nt].map((q) => ({
    ...q,
    track: q.visual?.type === 'tiles' || q.visual?.type === 'clock' || q.visual?.type === 'factorwall' || q.visual?.type === 'cards' ? 'numbertheory' : 'mental',
  }));
}
