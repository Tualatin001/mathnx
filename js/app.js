import { initTheme, toggleTheme, getThemeName } from './theme.js';
import { icon, logoMark } from './icons.js';
import { getState, subscribeStore, dayProgress } from './store.js';
import { toast, openModal, closeModal, isModalOpen, esc } from './ui.js';
import { mountStudio } from './views/studio.js';
import { mountLibrary } from './views/library.js';
import { mountTransform } from './views/transform.js';
import { mountTrainer } from './views/trainer.js';
import { mountMarathons } from './views/marathons.js';
import { mountExams } from './views/exams.js';
import { mountLabs } from './views/labs.js';
import { mountCalculus } from './views/calculus.js';

const ROUTES = ['practice', 'calculus', 'studio', 'transform', 'library', 'marathons', 'labs', 'exams'];
const ROUTE_TITLES = {
  practice: 'Practice',
  calculus: 'Calculus Course',
  studio: 'Graph Studio',
  transform: 'Transform Lab',
  library: 'Recipe Library',
  marathons: 'Marathon Arena',
  labs: 'Interactive Labs',
  exams: 'Exam Hall',
};
const ROUTE_LABELS = {
  practice: 'Practice',
  calculus: 'Calculus',
  studio: 'Studio',
  transform: 'Transform',
  library: 'Library',
  marathons: 'Marathons',
  labs: 'Labs',
  exams: 'Exams',
};
const ROUTE_ICONS = {
  practice: 'practice',
  calculus: 'layers',
  studio: 'studio',
  transform: 'transform',
  library: 'library',
  marathons: 'clockFast',
  labs: 'orbit',
  exams: 'trophy',
};

initTheme();

document.getElementById('app').innerHTML = `
  <header class="topbar">
    <a class="brand" href="#/practice" aria-label="Lattice — visual math trainer">
      <span class="brand-mark">${logoMark(34)}</span>
      <span class="brand-word">lattice</span>
      <span class="brand-tag">visual math trainer</span>
    </a>
    <nav class="main-nav" id="main-nav" aria-label="Primary navigation">
      ${ROUTES.map((r, i) => `
        <a class="nav-link" href="#/${r}" data-route="${r}" title="${ROUTE_TITLES[r]} (${i + 1})">
          ${icon(ROUTE_ICONS[r], 17)}
          <span>${ROUTE_LABELS[r]}</span>
        </a>
      `).join('')}
    </nav>
    <div class="top-actions">
      <div class="stat-pill streak" id="streak-pill" title="Daily practice streak">
        ${icon('flame', 16)}<span id="streak-num">0</span>
      </div>
      <div class="stat-pill xp" id="xp-pill" title="Total experience points">
        ${icon('bolt', 15)}<span id="xp-num">0 XP</span>
      </div>
      <span class="top-divider"></span>
      <button class="icon-btn" id="theme-btn" title="Switch theme" aria-label="Switch colour theme"></button>
      <button class="icon-btn help-btn" id="help-btn" title="Help & shortcuts (?)" aria-label="Help and shortcuts">?</button>
    </div>
  </header>
  <main id="view-root" tabindex="-1"></main>
  <div id="modal-root"></div>
  <div id="toast-root" aria-live="polite"></div>
`;

const viewRoot = document.getElementById('view-root');
const navEl = document.getElementById('main-nav');
const themeBtn = document.getElementById('theme-btn');

let currentCleanup = null;
let currentRoot = '';

// ---------------------------------------------------------------------------
// Header stats & theme
// ---------------------------------------------------------------------------
function refreshHeader() {
  const s = getState();
  document.getElementById('streak-num').textContent = String(s.dayStreak || 0);
  document.getElementById('xp-num').textContent = `${s.xp} XP`;
  const streakPill = document.getElementById('streak-pill');
  streakPill.classList.toggle('is-lit', (s.dayStreak || 0) > 0);
}

function refreshThemeButton() {
  const dark = getThemeName() === 'midnight';
  themeBtn.innerHTML = icon(dark ? 'sun' : 'moon', 18);
  themeBtn.title = dark ? 'Switch to paper theme' : 'Switch to midnight theme';
}

subscribeStore(refreshHeader);
window.addEventListener('themechange', refreshThemeButton);
refreshHeader();
refreshThemeButton();

themeBtn.addEventListener('click', () => { toggleTheme(); });
document.getElementById('help-btn').addEventListener('click', () => openHelp('shortcuts'));

// ---------------------------------------------------------------------------
// Help modal
// ---------------------------------------------------------------------------
function shortcutsHTML() {
  const groups = [
    {
      title: 'Move around',
      rows: [
        ['<kbd>1</kbd> … <kbd>8</kbd>', 'Practice · Calculus · Studio · Transform · Library · Marathons · Labs · Exams', true],
        ['<kbd>?</kbd>', 'Open this help sheet', true],
        ['<kbd>Esc</kbd>', 'Close popovers, menus, modals — or exit a blitz / lab', true],
      ],
    },
    {
      title: 'Daily Mix, Auto Quiz & Calculus',
      rows: [
        ['Daily Mix', '10 fresh, non-trivial procedural tasks interleaved across all domains — no plain arithmetic drills', false],
        ['Auto Quiz', 'Pick a topic (or Mixed Everything), level and length; every seed generates a new paper with specific slip diagnoses', false],
        ['Calculus course', '7 units with animated explanations, formula sheets, adaptive practice, timed unit tests (70% pass) and a timed final', false],
        ['<kbd>Q</kbd>/<kbd>1</kbd> · <kbd>Enter</kbd> · <kbd>H</kbd>', 'Focus field · check / continue · reveal a hint (works even while typing). Empty fields count as 0. Auto-check never fails while your text is still a correct prefix; after a miss it pauses until you press Enter.', false],
      ],
    },
    {
      title: 'Marathons & Exam Hall',
      rows: [
        ['<kbd>Q</kbd>/<kbd>1</kbd>, <kbd>W</kbd>/<kbd>2</kbd>, <kbd>E</kbd>/<kbd>3</kbd> …', 'Blitz: jump to answer cells in layout order (QWERTY row or digit-row aliases). Empty cells are treated as 0.', false],
        ['<kbd>Tab</kbd> / <kbd>↑</kbd> <kbd>↓</kbd>', 'Move between answer cells', false],
        ['Auto-check', 'Blitz waits while your entry is still a correct prefix, then checks automatically when ready — or press <kbd>Enter</kbd>. Empty cells = 0. After a miss, auto-check pauses: edit and press <kbd>Enter</kbd>. <kbd>H</kbd> toggles a hint; drag value tiles into cells or drag Gauss rows to reorder.', false],
        ['<kbd>Enter</kbd>', 'Check now · advance after a correct answer. On a miss the task stays open with a hint; a second miss reveals the worked answer', false],
        ['<kbd>PageUp</kbd> / <kbd>PageDown</kbd>', 'Blitz playbook: flip through Example · Formulas · Algorithm · Refs', false],
        ['<kbd>Escape</kbd>', 'Leave a blitz run (with confirmation)', false],
        ['<kbd>A</kbd>–<kbd>D</kbd> · <kbd>1</kbd>–<kbd>4</kbd>', 'Exam Hall: pick a multiple-choice option; <kbd>Enter</kbd> checks, then advances', false],
      ],
    },
    {
      title: 'Interactive Labs',
      rows: [
        ['<kbd>Q</kbd>/<kbd>1</kbd>, <kbd>W</kbd>/<kbd>2</kbd> …', 'Pick a drill choice (A–D) or jump to fields in QWERTY layout order; <kbd>H</kbd> shows a hint; <kbd>Enter</kbd> checks and continues', false],
        ['<kbd>Esc</kbd>', 'Back to the Labs hub', false],
        ['<kbd>Q</kbd>–<kbd>P</kbd> or <kbd>1</kbd>–<kbd>0</kbd>', 'Drill fields follow QWERTY layout order; empty fields count as 0', false],
        ['Drag (Geometry / Conics)', 'Drag triangle vertices, segment endpoints/P, or a conic centre, foci, vertices and directrix — equations and facts update live; empty fields = 0', false],
        ['Drag (Complex / Quaternion / Plane)', 'Drag z and w on the Argand plane, or orbit the 3D stage', false],
        ['Click (Graph Lab)', 'Click one vertex then another to add or remove an edge; drag vertices to move; <kbd>Delete</kbd> removes the selected vertex', false],
      ],
    },
    {
      title: 'Graph Studio',
      rows: [
        ['<kbd>Space</kbd>', 'Play or pause animated sliders', false],
        ['<kbd>N</kbd>', 'Add a new expression line', false],
        ['<kbd>/</kbd>', 'Jump to the last expression input', false],
        ['<kbd>Enter</kbd>', 'While editing a line: add the next line', false],
        ['<kbd>R</kbd>', 'Reset the view to fit the recipe', false],
        ['<kbd>G</kbd>', 'Toggle the graph-paper grid', false],
        ['<kbd>+</kbd> / <kbd>−</kbd>', 'Zoom in and out', false],
        ['Drag · Scroll', 'Pan the plane · zoom around the pointer · drag points, centres, line/vector endpoints — formulas and intersections update live', false],
      ],
    },
    {
      title: 'Training rounds',
      rows: [
        ['<kbd>Enter</kbd>', 'Submit an answer or continue to the next question', false],
        ['<kbd>A</kbd>–<kbd>D</kbd> or <kbd>1</kbd>–<kbd>4</kbd>', 'Pick a multiple-choice answer', false],
        ['Drag', 'Move points, matrix targets and number-line handles', false],
      ],
    },
  ];
  return groups.map((g) => `
    <div class="help-group">
      <h3>${g.title}</h3>
      <div class="help-rows">
        ${g.rows.map(([keys, desc]) => `<div class="help-row"><span class="help-keys">${keys}</span><span>${desc}</span></div>`).join('')}
      </div>
    </div>
  `).join('');
}

function syntaxHTML() {
  const items = [
    ['Functions of x', '<code>y = 2 sin(x) + 1</code>', '<code>f(x) = x^2 / 3</code>', '<code>x = y^2 - 2</code>'],
    ['Equations & shading', '<code>x^2 + y^2 = 25</code>', '<code>x^2/16 + y^2/9 &lt;= 1</code>', '<code>(x^2+y^2-1)^3 - x^2 y^3 = 0</code>'],
    ['Parametric & polar', '<code>Orbit = (4 cos(t), 3 sin(t))</code>', '<code>r = 3 cos(4θ)</code>', '<code>P = (cos(3t), sin(2t))</code>'],
    ['Points & shapes', '<code>A = (2, 1)</code>', '<code>Circle(A, 1.5)</code>', '<code>Polygon(A, B, C)</code>', '<code>Segment(A, B)</code>', '<code>Vector((0,0), (2,1))</code>', '<code>Line(A, B)</code>', '<code>Midpoint(A, B)</code>', '<code>Intersection(Line(A, B), Line(C, D))</code>'],
    ['Transform shapes', '<code>Rotate(Petal, 60°, O)</code>', '<code>Translate(tri, (2, 1))</code>', '<code>Reflect(tri, Line(A, B))</code>', '<code>Scale(tri, 1.5, O)</code>'],
    ['Sliders & animation', '<code>a = 2</code>', '<code>b = 2a + 1</code>', 'Any plain number line becomes a slider — open its settings for range, speed, looping and animation.'],
    ['Good to know', 'Implicit multiplication: <code>2x</code>, <code>2(x+1)</code>', 'Powers: <code>x^2</code> or <code>x**2</code>', 'Degrees: <code>sin(30°)</code>', 'Constants & functions: <code>pi</code>, <code>e</code>, <code>sqrt</code>, <code>abs</code>, <code>ln</code>, <code>log</code>, <code>floor</code>', 'Drag any literal point like <code>A = (2, 1)</code> directly on the canvas — dependent shapes, circles, lines, vectors and intersections update live while their formulas follow. In Geometry Lab you can also drag a conic centre, foci, vertices and directrix.'],
  ];
  return items.map(([title, ...lines]) => {
    const codes = lines.filter((l) => l.trim().startsWith('<code>'));
    const prose = lines.filter((l) => !l.trim().startsWith('<code>'));
    return `
      <div class="syntax-group">
        <h3>${title}</h3>
        ${codes.length ? `<div class="syntax-row">${codes.join('')}</div>` : ''}
        ${prose.map((p) => `<p>${p}</p>`).join('')}
      </div>
    `;
  }).join('');
}

function openHelp(initialTab = 'shortcuts') {
  let tab = initialTab;
  openModal(`
    <div class="help-modal">
      <header class="help-head">
        <div>
          <div class="eyebrow">FIELD GUIDE</div>
          <h2 id="help-title">How Lattice works</h2>
        </div>
        <button class="icon-close" data-close aria-label="Close help">${icon('x', 18)}</button>
      </header>
      <div class="help-tabs" role="tablist">
        <button class="help-tab" data-tab="shortcuts" role="tab">Shortcuts</button>
        <button class="help-tab" data-tab="syntax" role="tab">Graph syntax</button>
      </div>
      <div class="help-body" id="help-body"></div>
      <footer class="help-foot">
        <span>${icon('spark', 15)} Tip: every recipe is just editable text — change a number and the whole system responds.</span>
        <button class="btn btn-primary btn-sm" data-close>Got it</button>
      </footer>
    </div>
  `, {
    className: 'modal-help', labelledBy: 'help-title',
    onMount: (card) => {
      const body = card.querySelector('#help-body');
      const render = () => {
        card.querySelectorAll('.help-tab').forEach((b) => {
          const on = b.dataset.tab === tab;
          b.classList.toggle('is-active', on);
          b.setAttribute('aria-selected', String(on));
        });
        body.innerHTML = tab === 'shortcuts' ? shortcutsHTML() : syntaxHTML();
        body.scrollTop = 0;
      };
      card.querySelectorAll('.help-tab').forEach((b) => b.addEventListener('click', () => { tab = b.dataset.tab; render(); }));
      card.querySelectorAll('[data-close]').forEach((b) => b.addEventListener('click', closeModal));
      render();
    },
  });
}

// ---------------------------------------------------------------------------
// Router
// ---------------------------------------------------------------------------
function parseHash() {
  let raw = location.hash.replace(/^#\/?/, '');
  const [pathPart, queryPart = ''] = raw.split('?');
  const parts = pathPart.split('/').filter(Boolean).map((p) => { try { return decodeURIComponent(p); } catch { return p; } });
  const query = {};
  new URLSearchParams(queryPart).forEach((v, k) => { query[k] = v; });
  return { parts, query };
}

function buildHash(path, params = {}) {
  const [root, ...rest] = String(path).split('/').filter(Boolean);
  let base = `#/${root || 'practice'}`;
  if (rest.length) base += `/${rest.map(encodeURIComponent).join('/')}`;
  const qs = new URLSearchParams();
  for (const [k, v] of Object.entries(params || {})) {
    if (v !== undefined && v !== null && v !== '') qs.set(k, v);
  }
  const q = qs.toString();
  return q ? `${base}?${q}` : base;
}

function navigate(path, params = {}) {
  let fullPath = path;
  const rest = { ...params };
  if (path === 'practice' && params.mode) {
    fullPath = `practice/${params.mode}`;
    delete rest.mode;
  }
  const target = buildHash(fullPath, rest);
  if (location.hash === target) {
    handleRoute();
  } else {
    location.hash = target;
  }
}

function replaceHash(path, params = {}) {
  const target = buildHash(path, params);
  history.replaceState(null, '', target);
}

function updateNav(rootName) {
  navEl.querySelectorAll('.nav-link').forEach((a) => {
    const on = a.dataset.route === rootName;
    a.classList.toggle('is-active', on);
    if (on) a.setAttribute('aria-current', 'page'); else a.removeAttribute('aria-current');
  });
}

function handleRoute() {
  const { parts, query } = parseHash();
  const rootName = ROUTES.includes(parts[0]) ? parts[0] : 'practice';
  const sub = parts[1] || null;

  if (currentCleanup) {
    try { currentCleanup(); } catch (err) { console.error('Cleanup failed', err); }
    currentCleanup = null;
  }
  document.querySelectorAll('.color-popover').forEach((p) => p.remove());

  viewRoot.innerHTML = '';
  viewRoot.dataset.ownKeys = 'false';
  viewRoot.className = `view-root route-${rootName}`;
  updateNav(rootName);
  window.scrollTo(0, 0);

  const ctx = {
    navigate,
    replaceHash,
    toast,
    openHelp,
    params: { ...query, mode: rootName === 'practice' ? sub : (query.mode || null), sub, action: parts[2] || null },
  };

  try {
    if (rootName === 'practice') {
      document.title = `${sub ? 'Practice session' : 'Practice'} · Lattice`;
      currentCleanup = mountTrainer(viewRoot, ctx) || null;
    } else if (rootName === 'calculus') {
      document.title = sub === 'lessons' ? (parts[2] ? 'Deep-dive lesson · Lattice' : 'Lesson Library · Lattice') : sub ? `${sub === 'final' ? 'Calculus Final' : 'Calculus Unit'} · Lattice` : 'Calculus Course · Lattice';
      currentCleanup = mountCalculus(viewRoot, ctx) || null;
    } else if (rootName === 'studio') {
      document.title = 'Graph Studio · Lattice';
      currentCleanup = mountStudio(viewRoot, ctx) || null;
    } else if (rootName === 'transform') {
      document.title = 'Transform Lab · Lattice';
      currentCleanup = mountTransform(viewRoot, ctx) || null;
    } else if (rootName === 'library') {
      document.title = 'Recipe Library · Lattice';
      currentCleanup = mountLibrary(viewRoot, ctx) || null;
    } else if (rootName === 'marathons') {
      document.title = 'Marathon Arena · Lattice';
      currentCleanup = mountMarathons(viewRoot, ctx) || null;
    } else if (rootName === 'labs') {
      document.title = sub ? 'Interactive Lab · Lattice' : 'Interactive Labs · Lattice';
      currentCleanup = mountLabs(viewRoot, ctx) || null;
    } else {
      document.title = sub ? 'Exam paper · Lattice' : 'Exam Hall · Lattice';
      currentCleanup = mountExams(viewRoot, ctx) || null;
    }
  } catch (err) {
    console.error(err);
    viewRoot.innerHTML = `<div class="view"><div class="empty-state"><h2>Something went sideways.</h2><p>${esc(err.message || String(err))}</p><button class="btn btn-primary" onclick="location.hash='#/practice'">Back to Practice</button></div></div>`;
  }
  currentRoot = rootName;
  refreshHeader();
}

// ---------------------------------------------------------------------------
// Global keys
// ---------------------------------------------------------------------------
window.addEventListener('keydown', (e) => {
  if (isModalOpen()) return;
  const t = e.target;
  const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable);
  if (typing) return;
  if (e.key === '?') {
    e.preventDefault();
    openHelp('shortcuts');
    return;
  }
  if (e.metaKey || e.ctrlKey || e.altKey) return;
  if (viewRoot.dataset.ownKeys === 'true') return;
  const navMap = { '1': 'practice', '2': 'calculus', '3': 'studio', '4': 'transform', '5': 'library', '6': 'marathons', '7': 'labs', '8': 'exams' };
  if (navMap[e.key]) {
    e.preventDefault();
    if (currentRoot !== navMap[e.key]) navigate(navMap[e.key]);
  }
});

window.addEventListener('hashchange', handleRoute);

if (!location.hash || location.hash === '#' || location.hash === '#/') {
  history.replaceState(null, '', '#/practice');
}
handleRoute();

export { navigate, openHelp, dayProgress, isModalOpen };
