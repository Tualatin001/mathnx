/**
 * Graph Lab — build and drag planar graphs, watch faces light up, inspect the
 * dual graph, and verify Euler's formula V − E + F = 2 live. Includes Euler
 * formula, Platonic solid and face/dual drills.
 */
import { icon } from '../icons.js';
import { labHeader, fmt, clamp } from './shared.js';
import { DrillRunner } from './drill.js';
import { mountAnimation } from '../animations/index.js';

const W = 720, H = 470;

// ===========================================================================
// Presets
// ===========================================================================
const PRESETS = {
  cube: {
    label: 'Cube',
    vertices: [[170, 85], [550, 85], [550, 385], [170, 385], [255, 150], [465, 150], [465, 320], [255, 320]],
    edges: [[0, 1], [1, 2], [2, 3], [3, 0], [4, 5], [5, 6], [6, 7], [7, 4], [0, 4], [1, 5], [2, 6], [3, 7]],
  },
  cycle: {
    label: 'C₅',
    vertices: [[360, 85], [498, 185], [450, 347], [270, 347], [222, 185]],
    edges: [[0, 1], [1, 2], [2, 3], [3, 4], [4, 0]],
  },
  k4: {
    label: 'K₄',
    vertices: [[360, 75], [195, 385], [525, 385], [360, 265]],
    edges: [[0, 1], [1, 2], [2, 0], [0, 3], [1, 3], [2, 3]],
  },
  octahedron: {
    label: 'Octahedron',
    vertices: [[360, 55], [155, 405], [565, 405], [360, 250], [305, 190], [415, 190]],
    edges: [[0, 1], [1, 2], [2, 0], [3, 4], [4, 5], [5, 3], [0, 4], [0, 5], [1, 4], [1, 3], [2, 5], [2, 3]],
  },
  wheel: {
    label: 'Wheel W₇',
    vertices: [[360, 230], [500, 230], [430, 351], [290, 351], [220, 230], [290, 109], [430, 109]],
    edges: [[0, 1], [0, 2], [0, 3], [0, 4], [0, 5], [0, 6], [1, 2], [2, 3], [3, 4], [4, 5], [5, 6], [6, 1]],
  },
  tree: {
    label: 'Tree',
    vertices: [[360, 75], [235, 190], [485, 190], [160, 350], [300, 350], [420, 350], [560, 350]],
    edges: [[0, 1], [0, 2], [1, 3], [1, 4], [2, 5], [2, 6]],
  },
  single: {
    label: 'Single vertex',
    vertices: [[360, 230]],
    edges: [],
  },
};

// ===========================================================================
// Drills
// ===========================================================================
const TASKS = {
  euler: [
    { category: 'EULER FORMULA', prompt: '<p>A connected planar graph has <span class="tex">V = 8</span> vertices and <span class="tex">E = 12</span> edges. How many faces <span class="tex">F</span> (including the outer face)?</p>', type: 'numeric', fields: [{ label: 'F' }], answer: [6], display: '6', hint: 'Euler: V − E + F = 2. Rearrange: F = E − V + 2.', solution: 'F = 12 − 8 + 2 = 6. (A planar cube drawing!)', explain: 'V − E + F = 8 − 12 + 6 = 2 ✓', visual: { preset: 'cube' } },
    { category: 'EULER FORMULA', prompt: '<p>A connected planar graph has <span class="tex">V = 6</span> vertices and <span class="tex">F = 5</span> faces. How many edges <span class="tex">E</span>?</p>', type: 'numeric', fields: [{ label: 'E' }], answer: [9], display: '9', hint: 'Rearrange V − E + F = 2 for E: E = V + F − 2.', solution: 'E = 6 + 5 − 2 = 9.', explain: 'Check: 6 − 9 + 5 = 2 ✓' },
    { category: 'EULER FORMULA', prompt: '<p>A connected planar graph has <span class="tex">E = 15</span> edges and <span class="tex">F = 7</span> faces. How many vertices <span class="tex">V</span>?</p>', type: 'numeric', fields: [{ label: 'V' }], answer: [10], display: '10', hint: 'V = E − F + 2.', solution: 'V = 15 − 7 + 2 = 10.', explain: 'Check: 10 − 15 + 7 = 2 ✓' },
    { category: 'EULER FORMULA', prompt: '<p>A tree has <span class="tex">V = 11</span> vertices. How many edges <span class="tex">E</span> does it have?</p>', type: 'numeric', fields: [{ label: 'E' }], answer: [10], display: '10', hint: 'A tree is connected and acyclic: E = V − 1. It has F = 1 face (the outer one).', solution: 'E = 11 − 1 = 10.', explain: 'Check: 11 − 10 + 1 = 2 ✓', visual: { preset: 'tree' } },
    { category: 'EULER FORMULA', prompt: '<p>A connected planar graph has <span class="tex">V = 12</span> vertices and <span class="tex">F = 8</span> faces. How many edges <span class="tex">E</span>?</p>', type: 'numeric', fields: [{ label: 'E' }], answer: [18], display: '18', hint: 'E = V + F − 2.', solution: 'E = 12 + 8 − 2 = 18.', explain: 'This is the edge count of an icosahedron.', visual: { preset: 'octahedron' } },
    { category: 'EULER FORMULA', prompt: '<p>In Euler’s formula <span class="tex">V − E + F = 2</span> for a connected planar graph, does <span class="tex">F</span> include the unbounded outer region?</p>', type: 'choice', options: ['Yes — F counts all faces, including the outside', 'No — only bounded regions', 'Only when the graph is a tree', 'Only for convex polyhedra'], correct: 0, hint: 'In a planar drawing the outside region counts as one face. For a tree, F must equal 1 to make V − (V−1) + F = 2.', solution: 'F counts every region of the plane, including the unbounded outer face.', explain: 'With the outer face included, every connected planar graph satisfies V − E + F = 2.' },
    { category: 'EULER FORMULA', prompt: '<p>A triangulation is a connected planar graph where every face (including the outer face) is a triangle. If <span class="tex">V = 7</span>, how many edges <span class="tex">E</span>?</p>', type: 'numeric', fields: [{ label: 'E' }], answer: [15], display: '15', hint: 'Each triangle has 3 sides and each edge is shared by 2 faces → 3F = 2E. Combine with Euler to get E = 3V − 6.', solution: 'E = 3V − 6 = 3·7 − 6 = 15 (and F = 2V − 4 = 10).', explain: 'Check: 7 − 15 + 10 = 2 ✓' },
  ],
  platonic: [
    { category: 'PLATONIC SOLIDS', prompt: '<p>A cube has <span class="tex">V = 8</span> vertices and <span class="tex">E = 12</span> edges. How many faces <span class="tex">F</span>?</p>', type: 'numeric', fields: [{ label: 'F' }], answer: [6], display: '6', hint: 'Every Platonic solid is a connected planar graph: V − E + F = 2.', solution: 'F = 12 − 8 + 2 = 6 square faces.', explain: '8 − 12 + 6 = 2 ✓', visual: { preset: 'cube' } },
    { category: 'PLATONIC SOLIDS', prompt: '<p>A regular tetrahedron has <span class="tex">V = 4</span> vertices and <span class="tex">E = 6</span> edges. How many faces <span class="tex">F</span>?</p>', type: 'numeric', fields: [{ label: 'F' }], answer: [4], display: '4', hint: 'F = E − V + 2.', solution: 'F = 6 − 4 + 2 = 4 triangles.', explain: '4 − 6 + 4 = 2 ✓', visual: { preset: 'k4' } },
    { category: 'PLATONIC SOLIDS', prompt: '<p>A regular octahedron has <span class="tex">V = 6</span> vertices and <span class="tex">F = 8</span> faces. How many edges <span class="tex">E</span>?</p>', type: 'numeric', fields: [{ label: 'E' }], answer: [12], display: '12', hint: 'E = V + F − 2.', solution: 'E = 6 + 8 − 2 = 12.', explain: '6 − 12 + 8 = 2 ✓', visual: { preset: 'octahedron' } },
    { category: 'PLATONIC SOLIDS', prompt: '<p>A regular dodecahedron has <span class="tex">V = 20</span> vertices and <span class="tex">E = 30</span> edges. How many faces <span class="tex">F</span>?</p>', type: 'numeric', fields: [{ label: 'F' }], answer: [12], display: '12', hint: 'F = E − V + 2.', solution: 'F = 30 − 20 + 2 = 12 pentagons.', explain: '20 − 30 + 12 = 2 ✓' },
    { category: 'PLATONIC SOLIDS', prompt: '<p>A regular icosahedron has <span class="tex">E = 30</span> edges and <span class="tex">F = 20</span> faces. How many vertices <span class="tex">V</span>?</p>', type: 'numeric', fields: [{ label: 'V' }], answer: [12], display: '12', hint: 'V = E − F + 2.', solution: 'V = 30 − 20 + 2 = 12.', explain: '12 − 30 + 20 = 2 ✓' },
    { category: 'PLATONIC SOLIDS', prompt: '<p>Which Platonic solid has <span class="tex">6</span> vertices and <span class="tex">8</span> triangular faces?</p>', type: 'choice', options: ['Octahedron', 'Cube', 'Tetrahedron', 'Icosahedron'], correct: 0, hint: 'Use Euler to find its edge count: E = V + F − 2 = 12. Which solid has 6 vertices and 8 faces?', solution: 'The regular octahedron has V = 6, E = 12, F = 8.', explain: 'Its dual is the cube (8 vertices, 6 faces).', visual: { preset: 'octahedron' } },
    { category: 'PLATONIC SOLIDS', prompt: '<p>A dodecahedron has <span class="tex">F = 12</span> faces and <span class="tex">E = 30</span> edges. How many vertices <span class="tex">V</span>?</p>', type: 'numeric', fields: [{ label: 'V' }], answer: [20], display: '20', hint: 'V = E − F + 2.', solution: 'V = 30 − 12 + 2 = 20.', explain: 'Dodecahedron: (V, E, F) = (20, 30, 12).' },
  ],
  faces: [
    { category: 'FACES & DUALS', prompt: '<p><span class="tex">K₄</span> is drawn planar with <span class="tex">V = 4</span> and <span class="tex">E = 6</span>. How many faces <span class="tex">F</span> (including the outer face)?</p>', type: 'numeric', fields: [{ label: 'F' }], answer: [4], display: '4', hint: 'F = E − V + 2.', solution: 'F = 6 − 4 + 2 = 4 (three bounded triangles + the outer face).', explain: '4 − 6 + 4 = 2 ✓', visual: { preset: 'k4' } },
    { category: 'FACES & DUALS', prompt: '<p>A tree has <span class="tex">V = 9</span> vertices. How many faces <span class="tex">F</span> does its planar drawing have, including the outer face?</p>', type: 'numeric', fields: [{ label: 'F' }], answer: [1], display: '1', hint: 'A tree has E = V − 1 edges and no bounded regions — only the outer face.', solution: 'E = 8, so F = E − V + 2 = 8 − 9 + 2 = 1.', explain: 'A tree never separates the plane; its complement is one connected region.', visual: { preset: 'tree' } },
    { category: 'FACES & DUALS', prompt: '<p>A connected planar graph has <span class="tex">V = 6</span> and <span class="tex">E = 10</span>. How many <b>bounded</b> faces (excluding the outer face)?</p>', type: 'numeric', fields: [{ label: 'bounded faces' }], answer: [5], display: '5', hint: 'First find total F = E − V + 2, then subtract 1 for the outer face.', solution: 'F = 10 − 6 + 2 = 6 total, so 6 − 1 = 5 bounded faces.', explain: 'Bounded faces + outer face = total F.' },
    { category: 'FACES & DUALS', prompt: '<p>The dual graph of a connected planar graph has <span class="tex">V* = 7</span> vertices. How many faces did the original graph have?</p>', type: 'numeric', fields: [{ label: 'F' }], answer: [7], display: '7', hint: 'In the dual, each face of the original becomes a vertex: V* = F.', solution: 'F = V* = 7.', explain: 'Duality swaps vertices ↔ faces and preserves edges: V* = F, E* = E, F* = V.' },
    { category: 'FACES & DUALS', prompt: '<p>A connected planar graph has <span class="tex">V = 6</span> and <span class="tex">E = 12</span>. Its dual graph has how many vertices and edges?</p>', type: 'choice', options: ['8 vertices and 12 edges', '6 vertices and 12 edges', '12 vertices and 8 edges', '8 vertices and 6 edges'], correct: 0, hint: 'Dual: V* = F and E* = E. First find F = E − V + 2.', solution: 'F = 12 − 6 + 2 = 8, so the dual has V* = 8 vertices and E* = 12 edges.', explain: 'The dual of the octahedron is the cube: 8 vertices, 12 edges, 6 faces.', visual: { preset: 'octahedron' } },
    { category: 'FACES & DUALS', prompt: '<p>A wheel graph has one hub joined to every vertex of a 7-vertex rim (<span class="tex">V = 8</span>, <span class="tex">E = 14</span>). How many faces <span class="tex">F</span> including the outer face?</p>', type: 'numeric', fields: [{ label: 'F' }], answer: [8], display: '8', hint: 'F = E − V + 2.', solution: 'F = 14 − 8 + 2 = 8 (seven triangles + outer).', explain: '8 − 14 + 8 = 2 ✓', visual: { preset: 'wheel' } },
    { category: 'FACES & DUALS', prompt: '<p>A connected planar triangulation has <span class="tex">V = 10</span> vertices and every face (including the outer face) is a triangle. How many faces <span class="tex">F</span>?</p>', type: 'numeric', fields: [{ label: 'F' }], answer: [16], display: '16', hint: '3F = 2E and V − E + F = 2. Eliminate E: F = 2V − 4.', solution: 'F = 2·10 − 4 = 16 (and E = 24).', explain: 'Check: 10 − 24 + 16 = 2 ✓' },
  ],
};

// ===========================================================================
// Graph analysis helpers
// ===========================================================================
function orient(a, b, c) { return (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x); }
function segmentsCross(a, b, c, d) {
  const o1 = orient(a, b, c), o2 = orient(a, b, d), o3 = orient(c, d, a), o4 = orient(c, d, b);
  return ((o1 > 1e-6 && o2 < -1e-6) || (o1 < -1e-6 && o2 > 1e-6)) && ((o3 > 1e-6 && o4 < -1e-6) || (o3 < -1e-6 && o4 > 1e-6));
}
function polyCentroid(pts) {
  let a = 0, cx = 0, cy = 0;
  for (let i = 0; i < pts.length; i++) {
    const p = pts[i], q = pts[(i + 1) % pts.length];
    const cr = p.x * q.y - q.x * p.y;
    a += cr; cx += (p.x + q.x) * cr; cy += (p.y + q.y) * cr;
  }
  if (Math.abs(a) < 1e-6) {
    return [pts.reduce((s, p) => s + p.x, 0) / pts.length, pts.reduce((s, p) => s + p.y, 0) / pts.length];
  }
  return [cx / (3 * a), cy / (3 * a)];
}
function analyze(G) {
  const { vertices, edges } = G;
  const n = vertices.length;
  const idToIdx = new Map(vertices.map((v, i) => [v.id, i]));
  const adj = Array.from({ length: n }, () => []);
  const edgeEls = [];
  const seen = new Set();
  for (const e of edges) {
    const ai = idToIdx.get(e.a), bi = idToIdx.get(e.b);
    if (ai === undefined || bi === undefined || ai === bi) continue;
    const k = ai < bi ? `${ai}-${bi}` : `${bi}-${ai}`;
    if (seen.has(k)) continue;
    seen.add(k);
    adj[ai].push(bi);
    adj[bi].push(ai);
    edgeEls.push([ai, bi]);
  }
  // crossings between edges without shared endpoints
  const crossings = [];
  for (let i = 0; i < edgeEls.length; i++) {
    for (let j = i + 1; j < edgeEls.length; j++) {
      const [a, b] = edgeEls[i], [c, d] = edgeEls[j];
      if (a === c || a === d || b === c || b === d) continue;
      if (segmentsCross(vertices[a], vertices[b], vertices[c], vertices[d])) crossings.push([i, j]);
    }
  }
  // connected components
  const comp = new Array(n).fill(-1);
  let compCount = 0;
  for (let i = 0; i < n; i++) {
    if (comp[i] >= 0) continue;
    const stack = [i];
    comp[i] = compCount;
    while (stack.length) {
      const u = stack.pop();
      for (const v of adj[u]) if (comp[v] < 0) { comp[v] = compCount; stack.push(v); }
    }
    compCount++;
  }
  // sort neighbors counter-clockwise around each vertex
  for (let v = 0; v < n; v++) {
    adj[v].sort((p, q) => Math.atan2(vertices[p].y - vertices[v].y, vertices[p].x - vertices[v].x) - Math.atan2(vertices[q].y - vertices[v].y, vertices[q].x - vertices[v].x));
  }
  // half-edge face traversal: (u→v) → (v→w) with w the neighbor just clockwise from u at v
  const visited = new Set();
  const faces = [];
  const halfFace = new Map();
  for (let u = 0; u < n; u++) {
    for (const v of adj[u]) {
      if (visited.has(`${u}>${v}`)) continue;
      const cycle = [];
      let cu = u, cv = v, guard = 0;
      while (!visited.has(`${cu}>${cv}`) && guard++ < 8000) {
        visited.add(`${cu}>${cv}`);
        cycle.push(cu);
        const list = adj[cv];
        const idx = list.indexOf(cu);
        const nw = list[(idx - 1 + list.length) % list.length];
        cu = cv; cv = nw;
      }
      let area = 0;
      for (let i = 0; i < cycle.length; i++) {
        const p = vertices[cycle[i]], q = vertices[cycle[(i + 1) % cycle.length]];
        area += p.x * q.y - q.x * p.y;
      }
      area /= 2;
      const bounded = area > 1e-4;
      const pts = cycle.map((i) => vertices[i]);
      const face = { cycle, area, bounded, idx: faces.length, centroid: polyCentroid(pts) };
      faces.push(face);
      for (let i = 0; i < cycle.length; i++) halfFace.set(`${cycle[i]}>${cycle[(i + 1) % cycle.length]}`, face.idx);
    }
  }
  const boundedFaces = faces.filter((f) => f.bounded);
  // Give each bounded face a display number.
  boundedFaces.forEach((f, i) => { f.num = i + 1; });
  const F = n === 0 ? 0 : boundedFaces.length + 1;
  const E = edgeEls.length;
  const isConnected = n > 0 && compCount === 1;
  const euler = n - E + F;
  const hasCrossings = crossings.length > 0;
  const degreeSum = adj.reduce((s, l) => s + l.length, 0);
  return { n, E, F, adj, edgeEls, faces, boundedFaces, halfFace, crossings, hasCrossings, compCount, isConnected, euler, degreeSum, nVertices: n };
}

// ===========================================================================
// Lab mount
// ===========================================================================
const FACE_COLORS = ['#0E9E7B', '#3B63F6', '#D6820B', '#7A54E8', '#C0266D', '#0E8FA8', '#D9532B'];

export function mountGraphLab(root, ctx, lab) {
  let destroyed = false;
  let animMounted = false;
  let animCleanup = null;
  let category = 'euler';
  const G = { vertices: [], edges: [], nextId: 1, preset: 'cube', showFaces: true, showDual: false, selected: null };
  let pointer = null;

  root.innerHTML = `
    <div class="view lab-view graph-lab" style="--lc:${lab.color}">
      ${labHeader(lab)}
      <div class="lab-layout">
        <section class="lab-panel">
          <div class="lab-cats" id="gr-cats" role="tablist">
            <button type="button" class="lab-cat is-active" data-cat="euler">Euler formula</button>
            <button type="button" class="lab-cat" data-cat="platonic">Platonic solids</button>
            <button type="button" class="lab-cat" data-cat="faces">Faces &amp; duals</button>
          </div>
          <div id="gr-drill"></div>
          <div class="lab-formula-card">
            <div class="eyebrow">PLANAR GRAPH FORMULAS</div>
            <div class="lab-formula-grid two">
              <span>Connected planar: V − E + F = 2</span><span>F includes the outer face</span>
              <span>C components: V − E + F = 1 + C</span><span>Triangulation: E = 3V − 6, F = 2V − 4</span>
              <span>Simple planar (V ≥ 3): E ≤ 3V − 6</span><span>Bipartite planar: E ≤ 2V − 4</span>
              <span>3F ≤ 2E (face lengths ≥ 3)</span><span>Tree: E = V − 1, F = 1</span>
              <span>Dual: V* = F, E* = E, F* = V</span><span>Σ deg(v) = 2E</span>
              <span>Tetrahedron (4, 6, 4) · Cube (8, 12, 6)</span><span>Octahedron (6, 12, 8) · Dodecahedron (20, 30, 12) · Icosahedron (12, 30, 20)</span>
            </div>
          </div>
        </section>
        <section class="lab-stage">
          <div class="lab-stage-head">
            <div><div class="eyebrow">PLANAR GRAPH STUDIO · LIVE</div><h3 id="gr-title">Build a planar graph — watch <em>V − E + F = 2</em></h3></div>
            <div class="stage-chips" id="gr-chips"></div>
          </div>
          <div class="lab-canvas-wrap">
            <svg id="gr-svg" viewBox="0 0 720 470" role="img" aria-label="Interactive planar graph editor"></svg>
          </div>
          <div class="lab-controls">
            <div class="lab-control-row wrap">
              <span class="lab-control-label">presets</span>
              <div class="stage-presets" id="gr-presets">
                ${Object.entries(PRESETS).map(([k, p]) => `<button type="button" class="chip-btn" data-preset="${k}">${p.label}</button>`).join('')}
              </div>
            </div>
            <div class="lab-control-row wrap">
              <span class="lab-control-label">tools</span>
              <button type="button" class="chip-btn" data-act="add">${icon('plus', 13, 2.4)} Add vertex</button>
              <button type="button" class="chip-btn" id="gr-remove">${icon('trash', 13, 2)} Remove selected</button>
              <button type="button" class="chip-btn" id="gr-reset">${icon('reset', 13, 2.2)} Reset graph</button>
              <span class="gr-divider"></span>
              <button type="button" class="chip-btn is-on" id="gr-faces">${icon('eye', 13, 2)} Faces</button>
              <button type="button" class="chip-btn" id="gr-dual">${icon('layers', 13, 2)} Dual</button>
            </div>
            <div class="gr-status" id="gr-status"></div>
          </div>
          <div class="lab-facts-row gr-facts-row" id="gr-facts"></div>
          <details class="nt-anim-fold lab-anim-fold" data-lab-anim="euler-characteristic">
            <summary>${icon('play', 13)} Animated explanation · Why V − E + F = 2: each edge closes one face (aux visual pack)</summary>
            <div class="nt-anim-host" id="euler-characteristic-host"></div>
          </details>
          <div class="gr-why">
            <div class="eyebrow">WHY V − E + F = 2?</div>
            <p><b>Euler’s polyhedron formula.</b> Build a connected planar map face by face: each time you add an edge that closes a cycle you create exactly one new face, while a spanning tree keeps F = 1. Induction on edges gives V − E + F = 2 for every connected planar graph. The outer unbounded region is a face too; that is why a tree (V − E = 1) has exactly F = 1. In 3D this is the same formula for convex polyhedra — the cube gives 8 − 12 + 6 = 2. The dual graph swaps vertices and faces; 3-connected planar graphs are exactly the graphs of convex polyhedra (Steinitz).</p>
          </div>
        </section>
      </div>
    </div>`;

  const svg = root.querySelector('#gr-svg');
  const drillEl = root.querySelector('#gr-drill');
  const drill = new DrillRunner(drillEl, {
    mode: 'lab:graphs', accent: lab.color,
    onVisual: (task, info) => {
      if (info.stage === 'new' && task.visual?.preset) loadPreset(task.visual.preset);
    },
  });

  function loadPreset(key) {
    const p = PRESETS[key] || PRESETS.cube;
    G.vertices = p.vertices.map(([x, y], i) => ({ id: i + 1, x, y }));
    G.edges = p.edges.map(([a, b]) => ({ a: a + 1, b: b + 1 }));
    G.nextId = p.vertices.length + 1;
    G.preset = key;
    G.selected = null;
    pointer = null;
    renderAll();
  }
  function svgPoint(evt) {
    const rect = svg.getBoundingClientRect();
    if (!rect.width || !rect.height) return [0, 0];
    return [(evt.clientX - rect.left) * (W / rect.width), (evt.clientY - rect.top) * (H / rect.height)];
  }
  function vById(id) { return G.vertices.find((v) => v.id === id); }
  function hasEdge(a, b) { return G.edges.some((e) => (e.a === a && e.b === b) || (e.a === b && e.b === a)); }

  function renderAll() {
    root.querySelectorAll('#gr-presets [data-preset]').forEach((b) => b.classList.toggle('is-active', b.dataset.preset === G.preset));
    root.querySelector('#gr-faces').classList.toggle('is-on', G.showFaces);
    root.querySelector('#gr-dual').classList.toggle('is-on', G.showDual);
    root.querySelector('#gr-remove').disabled = G.selected == null;
    renderGraph();
  }

  function renderGraph() {
    const A = analyze(G);
    const byId = new Map(G.vertices.map((v) => [v.id, v]));
    let g = `<rect x="0" y="0" width="${W}" height="${H}" fill="var(--paper)"/>`;
    // subtle dot grid
    for (let x = 40; x < W; x += 40) for (let y = 40; y < H; y += 40) g += `<circle cx="${x}" cy="${y}" r="1.1" fill="var(--line-strong)" opacity=".45"/>`;

    // faces
    if (G.showFaces) {
      A.boundedFaces.forEach((f, i) => {
        const color = FACE_COLORS[i % FACE_COLORS.length];
        const pts = f.cycle.map((idx) => G.vertices[idx]);
        g += `<polygon points="${pts.map((p) => `${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(' ')}" fill="${color}" fill-opacity=".17" stroke="${color}" stroke-opacity=".38" stroke-width="1.4" stroke-linejoin="round"/>`;
        g += `<circle cx="${f.centroid[0].toFixed(1)}" cy="${f.centroid[1].toFixed(1)}" r="12" fill="var(--paper)" fill-opacity=".86" stroke="${color}" stroke-width="1.4"/>`;
        g += `<text x="${f.centroid[0].toFixed(1)}" y="${(f.centroid[1] + 4).toFixed(1)}" text-anchor="middle" class="gr-face-label" style="fill:${color}">F${f.num}</text>`;
      });
    }

    // dual graph
    if (G.showDual) {
      const drawn = new Set();
      for (const [ai, bi] of A.edgeEls) {
        // indices ai, bi are vertex indices in G.vertices; keys use indices
        const f1 = A.halfFace.get(`${ai}>${bi}`);
        const f2 = A.halfFace.get(`${bi}>${ai}`);
        if (f1 === undefined || f2 === undefined || f1 === f2) continue;
        const fa = A.faces[f1], fb = A.faces[f2];
        if (!fa?.bounded || !fb?.bounded) continue;
        const key = fa.num < fb.num ? `${fa.num}-${fb.num}` : `${fb.num}-${fa.num}`;
        if (drawn.has(key)) continue;
        drawn.add(key);
        g += `<line x1="${fa.centroid[0].toFixed(1)}" y1="${fa.centroid[1].toFixed(1)}" x2="${fb.centroid[0].toFixed(1)}" y2="${fb.centroid[1].toFixed(1)}" stroke="#0E9E7B" stroke-width="2" stroke-dasharray="4 4" opacity=".85"/>`;
      }
      A.boundedFaces.forEach((f) => {
        g += `<circle cx="${f.centroid[0].toFixed(1)}" cy="${f.centroid[1].toFixed(1)}" r="5" fill="#0E9E7B" stroke="var(--paper)" stroke-width="1.8"/>`;
      });
    }

    // edges
    for (const [ai, bi] of A.edgeEls) {
      const va = G.vertices[ai], vb = G.vertices[bi];
      const incidentSel = G.selected != null && (va.id === G.selected || vb.id === G.selected);
      g += `<line x1="${va.x.toFixed(1)}" y1="${va.y.toFixed(1)}" x2="${vb.x.toFixed(1)}" y2="${vb.y.toFixed(1)}" stroke="${incidentSel ? '#C0266D' : 'var(--ink)'}" stroke-width="${incidentSel ? 3.4 : 2.8}" stroke-linecap="round"/>`;
    }

    // vertices
    G.vertices.forEach((v, i) => {
      const sel = G.selected === v.id;
      g += `<g class="gr-vertex" data-id="${v.id}" style="cursor:grab">` +
        (sel ? `<circle cx="${v.x}" cy="${v.y}" r="19" fill="none" stroke="#C0266D" stroke-width="2" stroke-dasharray="4 4" opacity=".7"/>` : '') +
        `<circle cx="${v.x}" cy="${v.y}" r="13.5" fill="${sel ? '#C0266D' : 'var(--panel)'}" stroke="${sel ? '#C0266D' : 'var(--ink)'}" stroke-width="2.8"/>` +
        `<text x="${v.x}" y="${v.y + 4.2}" text-anchor="middle" class="gr-v-label" style="fill:${sel ? '#fff' : 'var(--ink)'}">${i + 1}</text></g>`;
    });

    // outer face badge
    if (A.n > 0) {
      g += `<g transform="translate(18, 16)"><rect width="132" height="28" rx="14" fill="var(--panel)" stroke="var(--line-strong)"/><text x="66" y="18.5" text-anchor="middle" class="gr-badge">outer face F₀ counts 1</text></g>`;
    }
    if (A.n === 0) {
      g += `<text x="${W / 2}" y="${H / 2}" text-anchor="middle" class="lab-svg-title">Empty canvas — add a vertex or choose a preset.</text>`;
    }
    if (A.hasCrossings) {
      g += `<g transform="translate(${W / 2 - 185}, 14)"><rect width="370" height="32" rx="12" fill="var(--coral-soft)" stroke="var(--coral)"/><text x="185" y="21" text-anchor="middle" class="gr-warn">Edges cross — drag vertices apart to redraw the planar map.</text></g>`;
    }
    // selected hint
    if (G.selected != null) {
      const v = vById(G.selected);
      if (v) {
        g += `<g transform="translate(${clamp(v.x - 105, 12, W - 220)}, ${clamp(v.y + 24, 20, H - 34)})"><rect width="212" height="26" rx="9" fill="var(--panel)" stroke="var(--line-strong)"/><text x="106" y="17" text-anchor="middle" class="gr-badge">vertex ${G.vertices.findIndex((q) => q.id === v.id) + 1} selected · click another to link</text></g>`;
      }
    }
    svg.innerHTML = g;

    // chips, status, facts
    const chips = root.querySelector('#gr-chips');
    chips.innerHTML = `<span class="chip green">V = ${A.n}</span><span class="chip blue">E = ${A.E}</span><span class="chip amber">F = ${A.F}</span>` +
      (A.hasCrossings ? `<span class="chip coral">crossings!</span>` : (A.n > 0 && !A.isConnected ? `<span class="chip coral">${A.compCount} components</span>` : ''));

    const eulerLine = A.n === 0
      ? 'Add at least one vertex to start.'
      : A.isConnected
        ? `V − E + F = ${A.n} − ${A.E} + ${A.F} = ${A.euler}${!A.hasCrossings ? (A.euler === 2 ? ' ✓' : '') : ''}`
        : `V − E + F = ${A.n} − ${A.E} + ${A.F} = ${A.euler} = 1 + C = ${1 + A.compCount} (C = ${A.compCount} components)`;
    const status = root.querySelector('#gr-status');
    const ok = A.n > 0 && !A.hasCrossings && A.isConnected && A.euler === 2;
    status.innerHTML = `
      <div class="gr-euler ${ok ? 'is-ok' : (A.hasCrossings || (A.n > 0 && !A.isConnected)) ? 'is-warn' : ''}">
        <span class="gr-euler-eq">${eulerLine}</span>
        <span class="gr-euler-note">${ok ? 'Connected planar drawing — Euler holds.' : A.hasCrossings ? 'Crossing edges are not a planar drawing; V − E + F may not equal 2 until you uncross them.' : (A.n === 0 ? '' : 'Euler’s formula generalises to 1 + C for C components — connect the pieces to get 2.')}</span>
      </div>`;

    const faceList = A.boundedFaces.map((f) => `F${f.num}: ${f.cycle.length} sides`).join(' · ') || 'none';
    const degs = A.adj.map((l) => l.length);
    const degText = A.n ? `${A.degreeSum} = 2E = 2·${A.E} ✓` : '—';
    root.querySelector('#gr-facts').innerHTML = `
      <div class="lab-fact"><span class="fact-k">Faces</span><strong>${A.F} total = ${A.boundedFaces.length} bounded + 1 outer</strong><small>${faceList}</small></div>
      <div class="lab-fact"><span class="fact-k">Degree handshake</span><strong>Σ deg = ${degText}</strong><small>${A.n ? `degrees: ${degs.join(', ')} · max ${Math.max(...degs)} · min ${Math.min(...degs)}` : 'no vertices yet'}</small></div>
      <div class="lab-fact"><span class="fact-k">Dual graph</span><strong>V* = F = ${A.F} · E* = E = ${A.E} · F* = V = ${A.n}</strong><small>${G.showDual ? 'dual edges drawn between adjacent bounded faces' : 'turn on “Dual” to see dashed dual edges'}</small></div>
      <div class="lab-fact"><span class="fact-k">Preset</span><strong>${PRESETS[G.preset]?.label || 'Custom'}</strong><small>${A.isConnected && !A.hasCrossings ? `planar connected · ${A.boundedFaces.length + 1} faces` : 'drag, link and reshape freely'}</small></div>`;
    void byId;
  }

  function findVertex(pt) {
    let best = null, bd = 24;
    for (const v of G.vertices) {
      const d = Math.hypot(v.x - pt[0], v.y - pt[1]);
      if (d < bd) { bd = d; best = v; }
    }
    return best;
  }
  function toggleEdge(aId, bId) {
    const idx = G.edges.findIndex((e) => (e.a === aId && e.b === bId) || (e.a === bId && e.b === aId));
    if (idx >= 0) G.edges.splice(idx, 1);
    else G.edges.push({ a: aId, b: bId });
  }
  function handleVertexClick(id) {
    if (G.selected == null) {
      G.selected = id;
    } else if (G.selected === id) {
      G.selected = null;
    } else {
      toggleEdge(G.selected, id);
      G.selected = id;
      G.preset = 'custom';
    }
    renderAll();
  }
  function addVertex() {
    const gold = 2.399963229728653;
    let best = null, bestScore = -1;
    for (let k = 0; k < 24; k++) {
      const ang = G.nextId * 1.7 + k * gold;
      const rad = 90 + ((k * 47) % 120);
      const x = clamp(360 + Math.cos(ang) * rad, 50, W - 50);
      const y = clamp(230 + Math.sin(ang) * rad * 0.85, 50, H - 60);
      const dmin = G.vertices.length ? Math.min(...G.vertices.map((v) => Math.hypot(v.x - x, v.y - y))) : 999;
      if (dmin > bestScore) { bestScore = dmin; best = [x, y]; }
      if (dmin > 95) break;
    }
    const id = G.nextId++;
    G.vertices.push({ id, x: Math.round(best[0]), y: Math.round(best[1]) });
    G.selected = null;
    G.preset = 'custom';
    renderAll();
  }

  // ---- pointer interaction ----
  svg.addEventListener('pointerdown', (e) => {
    const pt = svgPoint(e);
    const hit = findVertex(pt);
    if (!hit) {
      if (G.selected != null) { G.selected = null; renderAll(); }
      return;
    }
    pointer = { id: hit.id, startX: pt[0], startY: pt[1], offX: pt[0] - hit.x, offY: pt[1] - hit.y, moved: false };
    try { svg.setPointerCapture(e.pointerId); } catch { /* ignore */ }
    e.preventDefault();
  });
  svg.addEventListener('pointermove', (e) => {
    if (!pointer) return;
    const pt = svgPoint(e);
    if (!pointer.moved && Math.hypot(pt[0] - pointer.startX, pt[1] - pointer.startY) > 4) pointer.moved = true;
    if (!pointer.moved) return;
    const v = vById(pointer.id);
    if (!v) return;
    v.x = clamp(pt[0] - pointer.offX, 34, W - 34);
    v.y = clamp(pt[1] - pointer.offY, 48, H - 34);
    G.preset = 'custom';
    renderGraph();
    root.querySelectorAll('#gr-presets [data-preset]').forEach((b) => b.classList.remove('is-active'));
  });
  function endPointer(e) {
    if (!pointer) return;
    const p = pointer;
    pointer = null;
    if (!p.moved) {
      handleVertexClick(p.id);
    } else if (e) {
      e.preventDefault?.();
    }
  }
  svg.addEventListener('pointerup', endPointer);
  svg.addEventListener('pointercancel', () => { pointer = null; });
  svg.addEventListener('lostpointercapture', () => { /* pointerup normally handles clicks */ });

  // ---- toolbar ----
  root.querySelector('#gr-presets').addEventListener('click', (e) => {
    const b = e.target.closest('[data-preset]');
    if (b) loadPreset(b.dataset.preset);
  });
  root.querySelector('[data-act="add"]').addEventListener('click', addVertex);
  root.querySelector('#gr-remove').addEventListener('click', () => {
    if (G.selected == null) return;
    G.vertices = G.vertices.filter((v) => v.id !== G.selected);
    G.edges = G.edges.filter((e) => e.a !== G.selected && e.b !== G.selected);
    G.selected = null;
    G.preset = 'custom';
    renderAll();
  });
  root.querySelector('#gr-reset').addEventListener('click', () => loadPreset(PRESETS[G.preset] ? G.preset : 'cube'));
  root.querySelector('#gr-faces').addEventListener('click', () => { G.showFaces = !G.showFaces; renderAll(); });
  root.querySelector('#gr-dual').addEventListener('click', () => { G.showDual = !G.showDual; renderAll(); });

  root.querySelectorAll('#gr-cats .lab-cat').forEach((btn) => btn.addEventListener('click', () => {
    category = btn.dataset.cat;
    root.querySelectorAll('#gr-cats .lab-cat').forEach((b) => b.classList.toggle('is-active', b === btn));
    drill.setTasks(TASKS[category]);
  }));
  root.querySelector('[data-lab-anim="euler-characteristic"]')?.addEventListener('toggle', () => {
    if (animMounted || destroyed) return;
    animMounted = true;
    try {
      animCleanup = mountAnimation('euler-characteristic', root.querySelector('#euler-characteristic-host'));
    } catch (err) {
      console.warn('euler-characteristic animation failed', err);
      root.querySelector('#euler-characteristic-host').innerHTML = '<div class="calc-anim-fallback">Animation unavailable.</div>';
    }
  });
  root.querySelector('#lab-back').addEventListener('click', () => ctx.navigate('labs'));
  const onKey = (e) => {
    if (destroyed) return;
    if (e.key === 'Escape' && !document.querySelector('.modal-overlay')) ctx.navigate('labs');
    if ((e.key === 'Delete' || e.key === 'Backspace') && G.selected != null) {
      const t = e.target;
      if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable)) return;
      if (document.querySelector('.modal-overlay')) return;
      e.preventDefault();
      root.querySelector('#gr-remove').click();
    }
  };
  window.addEventListener('keydown', onKey);

  loadPreset('cube');
  drill.setTasks(TASKS[category]);

  return () => {
    destroyed = true;
    window.removeEventListener('keydown', onKey);
    drill.destroy();
    if (typeof animCleanup === 'function') animCleanup();
  };
}
