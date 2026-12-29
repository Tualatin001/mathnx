/**
 * Prebuilt worlds for the Graph Studio and Recipe Library.
 * Every world is just a list of expression lines — edit any of them freely.
 */
import { makeItem, PALETTE } from '../math/world.js';

const C = {
  blue: PALETTE[0], coral: PALETTE[1], green: PALETTE[2], amber: PALETTE[3],
  violet: PALETTE[4], rose: PALETTE[5], teal: PALETTE[6], slate: PALETTE[7],
};

function buildItems(specs) {
  return specs.map((spec) => {
    const [text, opts = {}] = Array.isArray(spec) ? spec : [spec, {}];
    return makeItem(text, opts);
  });
}

export const CATEGORIES = ['All', 'Orbits & Motion', 'Geometry', 'Curves', 'Symmetry', 'Functions'];

export const PRESETS = [
  {
    id: 'orbit',
    title: 'Elliptical Orbit',
    category: 'Orbits & Motion',
    blurb: 'A planet, a moon and their sun. Change the eccentricity or press play to set the system in motion.',
    short: 'An elliptical orbit with a moon, a radius vector and two live sliders.',
    autoplay: true,
    view: { xMin: -5.4, xMax: 5.4, yMin: -4.0, yMax: 4.0 },
    items: buildItems([
      ['a = 0.6', { color: C.slate, slider: { min: 0, max: 6.283, step: 0.005, value: 0.6, animate: true, speed: 0.55, loop: true } }],
      ['e = 0.68', { color: C.amber, slider: { min: 0.05, max: 0.85, step: 0.01, value: 0.68, animate: false, speed: 0.15, loop: false } }],
      ['Orbit = (4 cos(t), 4 sqrt(1 - e^2) sin(t))', { color: C.blue }],
      ['P = (4 cos(a), 4 sqrt(1 - e^2) sin(a))', { color: C.coral, pointRadius: 6.5 }],
      ['M = (4 cos(a) + 0.72 cos(7a), 4 sqrt(1 - e^2) sin(a) + 0.72 sin(7a))', { color: C.violet, pointRadius: 4.5 }],
      ['S = (4e, 0)', { color: C.amber, pointRadius: 6.5 }],
      ['Segment(S, P)', { color: C.slate, dash: [4, 5], lineWidth: 1.8 }],
      ['Segment(P, M)', { color: C.violet, dash: [2, 4], lineWidth: 1.8 }],
    ]),
  },
  {
    id: 'circles',
    title: 'Dancing Circles',
    category: 'Orbits & Motion',
    blurb: 'Circles orbiting circles. Tune the radii, then press play and watch the rider trace its path.',
    short: 'A family of moving circles with a rider, guide ring and live radii.',
    autoplay: true,
    view: { xMin: -4.6, xMax: 4.6, yMin: -3.9, yMax: 3.9 },
    items: buildItems([
      ['a = 0', { color: C.slate, slider: { min: 0, max: 6.283, step: 0.005, value: 0.2, animate: true, speed: 0.55, loop: true } }],
      ['R = 2.8', { color: C.amber, slider: { min: 1.6, max: 3.8, step: 0.05, value: 2.8, animate: false, speed: 0.2, loop: true } }],
      ['r = 1.0', { color: C.coral, slider: { min: 0.35, max: 1.8, step: 0.05, value: 1.0, animate: false, speed: 0.2, loop: true } }],
      ['Guide = (R cos(t), R sin(t))', { color: C.amber, dash: [3, 6], lineWidth: 2 }],
      ['O = (0, 0)', { color: C.slate, hidden: true }],
      ['C1 = (R cos(a), R sin(a))', { color: C.coral }],
      ['C2 = (0.55 R cos(-2a + 1), 0.55 R sin(-2a + 1))', { color: C.violet }],
      ['Circle(O, 0.72)', { color: C.blue }],
      ['Circle(C1, r)', { color: C.coral }],
      ['Circle(C2, 0.55 r)', { color: C.violet }],
      ['Segment(O, C1)', { color: C.slate, dash: [4, 4], lineWidth: 1.7 }],
      ['Rider = (R cos(a) + r cos(5a), R sin(a) + r sin(5a))', { color: C.rose, pointRadius: 5.5 }],
    ]),
  },
  {
    id: 'symmetry',
    title: 'Kaleidoscope',
    category: 'Symmetry',
    blurb: 'One petal, rotated six times around the origin. Drag A, B or C and every copy follows.',
    short: 'Six-fold rotational symmetry you can reshape by dragging the vertices.',
    autoplay: true,
    view: { xMin: -4.4, xMax: 4.4, yMin: -4.1, yMax: 4.1 },
    items: buildItems([
      ['a = 0', { color: C.coral, slider: { min: 0, max: 6.283, step: 0.005, value: 0.5, animate: true, speed: 0.32, loop: true } }],
      ['O = (0, 0)', { color: C.slate, hidden: true }],
      ['A = (1.9, 0.2)', { color: C.slate }],
      ['B = (3.1, 1.3)', { color: C.slate }],
      ['C = (1.3, 2.0)', { color: C.slate }],
      ['Petal = Polygon(O, A, B, C)', { color: C.blue }],
      ['Rotate(Petal, 60°, O)', { color: C.violet }],
      ['Rotate(Petal, 120°, O)', { color: C.teal }],
      ['Rotate(Petal, 180°, O)', { color: C.green }],
      ['Rotate(Petal, 240°, O)', { color: C.rose }],
      ['Rotate(Petal, 300°, O)', { color: C.amber }],
      ['D = (1.1, 0.7)', { color: C.slate, hidden: true }],
      ['E = (1.75, 1.35)', { color: C.slate, hidden: true }],
      ['F = (0.6, 1.05)', { color: C.slate, hidden: true }],
      ['Heart = Polygon(O, D, E, F)', { color: C.coral }],
      ['Rotate(Heart, a, O)', { color: C.coral }],
    ]),
  },
  {
    id: 'rose',
    title: 'Polar Rose',
    category: 'Curves',
    blurb: 'r = a cos(kθ). Step k through whole numbers to grow new petals, or drag a to resize the bloom.',
    short: 'A blooming polar rose with whole-number petal control and an orbiting tracer.',
    autoplay: true,
    view: { xMin: -3.8, xMax: 3.8, yMin: -3.6, yMax: 3.6 },
    items: buildItems([
      ['a = 2.6', { color: C.blue, slider: { min: 1, max: 4, step: 0.1, value: 2.6, animate: false, speed: 0.2, loop: true } }],
      ['k = 4', { color: C.amber, slider: { min: 1, max: 9, step: 1, value: 4, animate: false, speed: 0.3, loop: true } }],
      ['b = 0', { color: C.coral, slider: { min: 0, max: 6.283, step: 0.005, value: 0.7, animate: true, speed: 0.8, loop: true } }],
      ['Guide = (a cos(t), a sin(t))', { color: C.amber, dash: [3, 6], lineWidth: 1.8 }],
      ['r = a cos(k theta)', { color: C.blue }],
      ['P = (a cos(k b) cos(b), a cos(k b) sin(b))', { color: C.coral, pointRadius: 6 }],
    ]),
  },
  {
    id: 'lissajous',
    title: 'Lissajous Harmonics',
    category: 'Curves',
    blurb: 'Two perpendicular waves woven together. Change a, b and the phase d to bend the figure.',
    short: 'Interfering sine waves, two tracers and a live phase slider.',
    autoplay: true,
    view: { xMin: -3.9, xMax: 3.9, yMin: -3.3, yMax: 3.3 },
    items: buildItems([
      ['a = 3', { color: C.blue, slider: { min: 1, max: 7, step: 1, value: 3, animate: false, speed: 0.4, loop: true } }],
      ['b = 2', { color: C.violet, slider: { min: 1, max: 6, step: 1, value: 2, animate: false, speed: 0.4, loop: true } }],
      ['d = 0.5', { color: C.amber, slider: { min: 0, max: 6.283, step: 0.01, value: 0.5, animate: false, speed: 0.4, loop: true } }],
      ['p = 0', { color: C.coral, slider: { min: 0, max: 6.283, step: 0.005, value: 0, animate: true, speed: 0.55, loop: true } }],
      ['Weave = (3.2 sin(a t + d), 2.8 sin(b t))', { color: C.blue }],
      ['Echo = (3.2 sin(a t - d), 2.8 sin(b t + d))', { color: C.violet, lineWidth: 2.2 }],
      ['P = (3.2 sin(a p + d), 2.8 sin(b p))', { color: C.coral, pointRadius: 5.5 }],
      ['Q = (3.2 sin(a p - d), 2.8 sin(b p + d))', { color: C.amber, pointRadius: 5.5 }],
    ]),
  },
  {
    id: 'conics',
    title: 'Conic Sections',
    category: 'Curves',
    blurb: 'An ellipse, hyperbola, parabola and circle — four implicit equations that share one plane.',
    short: 'Four classic conics drawn from implicit equations.',
    autoplay: false,
    view: { xMin: -5.4, xMax: 5.4, yMin: -4.2, yMax: 4.2 },
    items: buildItems([
      ['x^2/16 + y^2/9 = 1', { color: C.blue }],
      ['x^2/4 - y^2/4 = 1', { color: C.coral }],
      ['y = x^2/4 - 2.2', { color: C.green }],
      ['(x - 0.9)^2 + (y + 0.6)^2 = 2.25', { color: C.amber }],
    ]),
  },
  {
    id: 'heart',
    title: 'Heart Curve',
    category: 'Curves',
    blurb: 'A single algebraic equation: (x² + y² − 1)³ − x²y³ = 0. One line, one heart.',
    short: 'The classic implicit heart curve.',
    autoplay: false,
    view: { xMin: -2.1, xMax: 2.1, yMin: -1.9, yMax: 2.0 },
    items: buildItems([
      ['(x^2 + y^2 - 1)^3 - x^2 y^3 = 0', { color: C.coral, lineWidth: 3.2 }],
    ]),
  },
  {
    id: 'butterfly',
    title: 'Butterfly Curve',
    category: 'Curves',
    blurb: 'A transcendental polar curve with a single slider-free formula. Zoom in to explore its wings.',
    short: 'A richly detailed polar butterfly from one line of math.',
    autoplay: false,
    view: { xMin: -4.2, xMax: 4.2, yMin: -3.4, yMax: 4.4 },
    items: buildItems([
      ['r = e^(sin(theta)) - 2 cos(4 theta) + sin((2 theta - pi)/24)^5', { color: C.violet, lineWidth: 2.4 }],
    ]),
  },
  {
    id: 'tangent',
    title: 'Tangent Explorer',
    category: 'Functions',
    blurb: 'A parabola, its tangent line and the point where they touch. Press play and watch it roll.',
    short: 'A moving tangent line with live coordinates on y = x²/3.',
    autoplay: true,
    view: { xMin: -4.6, xMax: 4.6, yMin: -2.2, yMax: 5.7 },
    items: buildItems([
      ['a = 1.2', { color: C.coral, slider: { min: -2.6, max: 2.6, step: 0.05, value: 1.2, animate: true, speed: 0.42, loop: false } }],
      ['f(x) = x^2/3', { color: C.blue }],
      ['y = (2a/3)(x - a) + a^2/3', { color: C.coral }],
      ['T = (a, a^2/3)', { color: C.amber, pointRadius: 6 }],
    ]),
  },
  {
    id: 'damped',
    title: 'Damped Harmonics',
    category: 'Functions',
    blurb: 'A travelling sine wave wrapped in a Gaussian envelope. Tune a and w, then let it flow.',
    short: 'A flowing wave with tunable envelope and frequency.',
    autoplay: true,
    view: { xMin: -3.4, xMax: 3.4, yMin: -1.55, yMax: 1.55 },
    items: buildItems([
      ['a = 0.18', { color: C.amber, slider: { min: 0.04, max: 1.2, step: 0.02, value: 0.18, animate: false, speed: 0.15, loop: true } }],
      ['w = 4', { color: C.blue, slider: { min: 0.5, max: 8, step: 0.1, value: 4, animate: false, speed: 0.5, loop: true } }],
      ['p = 0', { color: C.coral, slider: { min: 0, max: 6.283, step: 0.01, value: 0, animate: true, speed: 1.1, loop: true } }],
      ['y = e^(-a x^2) sin(w x + p)', { color: C.blue }],
      ['y = e^(-a x^2)', { color: C.amber, dash: [5, 5], lineWidth: 2 }],
      ['y = -e^(-a x^2)', { color: C.amber, dash: [5, 5], lineWidth: 2 }],
    ]),
  },
  {
    id: 'taylor',
    title: 'Sine & Taylor',
    category: 'Functions',
    blurb: 'How closely does a degree-7 polynomial hug sin(x)? Compare the two curves near the origin.',
    short: 'sin(x) beside its 7th-degree Taylor polynomial.',
    autoplay: false,
    view: { xMin: -6.4, xMax: 6.4, yMin: -2.2, yMax: 2.2 },
    items: buildItems([
      ['Sine = sin(x)', { color: C.slate }],
      ['Taylor7 = x - x^3/6 + x^5/120 - x^7/5040', { color: C.blue }],
      ['Taylor3 = x - x^3/6', { color: C.coral, dash: [4, 5], lineWidth: 2 }],
    ]),
  },
  {
    id: 'construction',
    title: 'Draggable Construction',
    category: 'Geometry',
    blurb: 'Drag points, line and vector endpoints, circle centre and radius point — every intersection and coordinate formula updates live.',
    short: 'Draggable points, lines, vectors, a circle and live intersections with formulas that follow.',
    autoplay: false,
    view: { xMin: -5.2, xMax: 5.2, yMin: -4.2, yMax: 4.2 },
    items: buildItems([
      ['A = (-3, -2)', { color: C.coral, pointRadius: 6.5 }],
      ['B = (3, 2)', { color: C.coral, pointRadius: 6.5 }],
      ['C = (-2.6, 2.3)', { color: C.violet, pointRadius: 6.5 }],
      ['D = (2.7, -1.7)', { color: C.violet, pointRadius: 6.5 }],
      ['O = (0, 0)', { color: C.slate, pointRadius: 5.5 }],
      ['P = (2.2, 0)', { color: C.amber, pointRadius: 5.5 }],
      ['Line1 = Line(A, B)', { color: C.coral, lineWidth: 2.2 }],
      ['Line2 = Line(C, D)', { color: C.violet, lineWidth: 2.2 }],
      ['Vec = Vector(C, D)', { color: C.green, lineWidth: 2.4 }],
      ['Circle1 = Circle(O, P)', { color: C.blue }],
      ['Seg = Segment(A, C)', { color: C.slate, dash: [4, 5], lineWidth: 1.8 }],
      ['X = Intersection(Line1, Line2)', { color: C.amber, pointRadius: 6.5 }],
      ['Y = Intersection(Line1, Circle1)', { color: C.blue, pointRadius: 5.5 }],
    ]),
  },

];

export function getPreset(id) {
  return PRESETS.find((p) => p.id === id) || PRESETS[0];
}

export function clonePresetItems(preset) {
  return preset.items.map((it) => {
    const copy = { ...it };
    if (it.slider) copy.slider = { ...it.slider };
    return copy;
  });
}
