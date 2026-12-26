/**
 * Practice home + trainer session router.
 */
import { icon } from '../icons.js';
import { getState, subscribeStore, dayProgress } from '../store.js';
import { TRACKS } from '../trainer/data.js';
import { PRESETS, clonePresetItems } from '../data/presets.js';
import { MathWorld } from '../math/world.js';
import { GraphCanvas } from '../graph/graph-canvas.js';
import { esc } from '../ui.js';
import { mountMental } from '../trainer/mental.js';
import { mountNumberTheory } from '../trainer/numbertheory.js';
import { mountForge } from '../trainer/forge.js';
import { mountSystems } from '../trainer/systems.js';
import { mountMatrix } from '../trainer/matrix.js';
import { mountNumberLine } from '../trainer/numberline.js';
import { mountDailyMix, mountAutoQuiz } from './quiz.js';
import { LABS } from '../labs/shared.js';
import { CURATED_GENERATOR_COUNT, CURATED_GEM_IDS, getCuratedProblem } from '../quiz/banks.js';
import { hashSeed } from '../quiz/core.js';
import { renderMathText } from '../math/tex.js';
import { PATHS } from '../quiz/paths.js';
import { mountPaths, pathProgressFor } from './paths.js';

const SESSION_MOUNTS = {
  mental: mountMental,
  numbertheory: mountNumberTheory,
  forge: mountForge,
  systems: mountSystems,
  matrix: mountMatrix,
  numberline: mountNumberLine,
  daily: mountDailyMix,
  quiz: mountAutoQuiz,
  paths: mountPaths,
};

function previewSVG(kind) {
  const wrap = (inner) => `<svg viewBox="0 0 124 76" aria-hidden="true">${inner}</svg>`;
  const grid = (stroke = 'var(--line)') => {
    let s = '';
    for (let x = 12; x <= 112; x += 16) s += `<line x1="${x}" y1="6" x2="${x}" y2="70" style="stroke:${stroke};stroke-width:1" opacity=".55"/>`;
    for (let y = 14; y <= 70; y += 16) s += `<line x1="6" y1="${y}" x2="118" y2="${y}" style="stroke:${stroke};stroke-width:1" opacity=".55"/>`;
    return s;
  };
  switch (kind) {
    case 'forge':
      return wrap(`
        ${grid()}
        <path d="M12 38 Q40 4 62 34 T112 26" fill="none" style="stroke:#E29212;stroke-width:2.5;stroke-dasharray:5 4"/>
        <path d="M12 62 Q44 22 66 42 T112 46" fill="none" style="stroke:#3B63F6;stroke-width:3;stroke-linecap:round"/>
        <rect x="8" y="52" width="26" height="16" rx="5" style="fill:var(--panel);stroke:var(--line-strong)"/>
        <text x="21" y="63" text-anchor="middle" style="font:700 9px Manrope;fill:var(--ink)">→ 2</text>
        <rect x="38" y="52" width="26" height="16" rx="5" style="fill:#E9EEFF;stroke:#3B63F6"/>
        <text x="51" y="63" text-anchor="middle" style="font:700 9px Manrope;fill:#3B63F6">↓ 1</text>`);
    case 'systems':
      return wrap(`
        <ellipse cx="62" cy="38" rx="44" ry="21" fill="none" style="stroke:#855CF8;stroke-width:2.6" transform="rotate(-14 62 38)"/>
        <ellipse cx="62" cy="38" rx="13" ry="8" fill="none" style="stroke:#E29212;stroke-width:2" transform="rotate(-14 62 38)"/>
        <circle cx="62" cy="38" r="5" style="fill:#E29212"/>
        <circle cx="99" cy="24" r="5.5" style="fill:#FF6B4A;stroke:var(--panel);stroke-width:2"/>
        <circle cx="26" cy="53" r="3.4" style="fill:#0E9E7B"/>
        <path d="M84 24l10 -3" style="stroke:var(--line-strong);stroke-width:1.5;stroke-dasharray:2 3"/>`);
    case 'matrix':
      return wrap(`
        ${grid()}
        <path d="M30 58 L30 22 L66 22 L66 58 Z" fill="none" style="stroke:var(--line-strong);stroke-width:1.5;stroke-dasharray:4 4"/>
        <path d="M30 58 L64 58 L86 22 L52 22 Z" fill="rgba(59,99,246,.16)" style="stroke:#3B63F6;stroke-width:2.4;stroke-linejoin:round"/>
        <line x1="30" y1="58" x2="64" y2="58" style="stroke:#FF6B4A;stroke-width:3;stroke-linecap:round"/>
        <path d="M64 58l-7 -4v8z" style="fill:#FF6B4A"/>
        <line x1="30" y1="58" x2="46" y2="34" style="stroke:#0E9E7B;stroke-width:3;stroke-linecap:round"/>
        <path d="M46 34l-8 2 6 5z" style="fill:#0E9E7B"/>
        <circle cx="30" cy="58" r="3.4" style="fill:var(--ink)"/>`);
    case 'numberline':
      return wrap(`
        ${grid()}
        <line x1="18" y1="56" x2="86" y2="24" style="stroke:#D99212;stroke-width:2.5;stroke-dasharray:5 4;stroke-linecap:round"/>
        <line x1="24" y1="54" x2="96" y2="36" style="stroke:#3B63F6;stroke-width:3.2;stroke-linecap:round"/>
        <g style="fill:#3B63F6">
          <circle cx="24" cy="54" r="4.5"/><circle cx="42" cy="49.5" r="3.2"/><circle cx="60" cy="45" r="3.2"/><circle cx="78" cy="40.5" r="3.2"/><circle cx="96" cy="36" r="4.5"/>
        </g>
        <g style="fill:none;stroke:#D99212;stroke-width:2">
          <circle cx="18" cy="56" r="5"/><circle cx="35" cy="48" r="2.6"/><circle cx="52" cy="40" r="2.6"/><circle cx="69" cy="32" r="2.6"/><circle cx="86" cy="24" r="5"/>
        </g>
        <circle cx="24" cy="54" r="8.5" fill="none" style="stroke:#3B63F6;stroke-width:1.6" opacity=".45"/>
        <circle cx="96" cy="36" r="8.5" fill="none" style="stroke:#3B63F6;stroke-width:1.4" opacity=".45"/>`);
    case 'mental':
      return wrap(`
        <line x1="12" y1="48" x2="112" y2="48" style="stroke:var(--ink);stroke-width:2;stroke-linecap:round"/>
        <path d="M86 48l-6 -4v8z" style="fill:var(--ink)"/>
        <path d="M30 44 Q56 8 84 44" fill="none" style="stroke:#E29212;stroke-width:2.6;stroke-linecap:round"/>
        <path d="M84 44l-9 -3 4 6z" style="fill:#E29212"/>
        <text x="57" y="19" text-anchor="middle" style="font:700 10px 'JetBrains Mono';fill:#E29212">+ 26</text>
        <circle cx="30" cy="48" r="5" style="fill:#3B63F6"/>
        <circle cx="84" cy="48" r="5.5" style="fill:#0E9E7B"/>
        <g style="fill:var(--line-strong)">
          <circle cx="20" cy="48" r="2"/><circle cx="44" cy="48" r="2"/><circle cx="58" cy="48" r="2"/><circle cx="72" cy="48" r="2"/><circle cx="98" cy="48" r="2"/><circle cx="108" cy="48" r="2"/>
        </g>
        <text x="30" y="66" text-anchor="middle" style="font:700 9px 'JetBrains Mono';fill:#3B63F6">61</text>
        <text x="84" y="66" text-anchor="middle" style="font:700 9px 'JetBrains Mono';fill:#0E9E7B">87</text>`);
    case 'numbertheory':
      return wrap(`
        <g style="font:800 13px 'JetBrains Mono';fill:#fff;text-anchor:middle">
          <rect x="20" y="20" width="28" height="28" rx="8" style="fill:#3B63F6"/><text x="34" y="38">2</text>
          <rect x="52" y="20" width="28" height="28" rx="8" style="fill:#3B63F6"/><text x="66" y="38">2</text>
          <rect x="84" y="20" width="28" height="28" rx="8" style="fill:#FF6B4A"/><text x="98" y="38">3</text>
        </g>
        <path d="M34 53h40M66 53h32" fill="none" style="stroke:var(--line-strong);stroke-width:1.5;stroke-dasharray:2 4"/>
        <g style="font:800 11px 'JetBrains Mono';fill:#0E9E7B;text-anchor:middle">
          <rect x="18" y="58" width="54" height="18" rx="9" style="fill:var(--emerald-soft);stroke:#0E9E7B;stroke-width:1.3"/><text x="45" y="70">gcd 12</text>
        </g>`);
    default:
      return '';
  }
}

function renderHome(root, ctx) {
  let destroyed = false;
  let graph = null;
  let unsub = null;
  const dayNow = new Date();
  const potdDay = `${dayNow.getFullYear()}-${String(dayNow.getMonth() + 1).padStart(2, '0')}-${String(dayNow.getDate()).padStart(2, '0')}`;
  const potdId = CURATED_GEM_IDS[hashSeed(potdDay) % CURATED_GEM_IDS.length];
  const potd = getCuratedProblem(potdId, potdDay);
  const pathCards = PATHS.map((p) => ({ p, prog: pathProgressFor(p) }));
  const pathDone = pathCards.reduce((a, x) => a + x.prog.doneCount, 0);
  const pathTotal = pathCards.reduce((a, x) => a + x.prog.total, 0);
  const labSolved = LABS.reduce((a, l) => a + (getState().modes?.[l.mode]?.solved || 0), 0);

  root.innerHTML = `
    <div class="view trainer-home">
      <section class="hero home-hero">
        <div class="hero-copy">
          <div class="eyebrow light"><span class="eyebrow-dot"></span>VISUAL MATH TRAINER</div>
          <h1>See the math.<br><em>Then solve it.</em></h1>
          <p class="hero-lede">A complete calculus course, endless practice, interactive labs and mock exams — every idea rendered live and saved on this device.</p>
          <div class="hero-actions">
            <button class="btn btn-primary btn-lg" id="hero-start">${icon('spark', 17)} <span id="hero-start-label">Start daily mix</span> <span class="btn-meta">10 tasks</span></button>
            <button class="btn btn-ghost-light btn-lg" id="hero-quiz">${icon('shuffle', 17)} Auto Quiz</button>
            <button class="btn btn-ghost-light btn-lg" id="hero-calculus">${icon('layers', 17)} Calculus course</button>
          </div>
          <div class="hero-progress">
            <div class="daily-ring" id="daily-ring" aria-label="Daily goal progress"></div>
            <div class="hero-progress-copy">
              <strong id="daily-copy">Today’s goal · 0 / 60 XP</strong>
              <span>Small daily reps beat cramming.</span>
            </div>
          </div>
        </div>
        <div class="hero-visual">
          <div class="hero-graph-card">
            <div class="hero-graph-head">
              <span class="live-badge"><i></i>LIVE SYSTEM</span>
              <span class="hero-graph-title">Elliptical orbit</span>
              <button class="hero-expand" id="hero-expand" title="Open in Graph Studio">${icon('arrowUpRight', 15)}</button>
            </div>
            <div class="hero-graph-host"><canvas id="hero-canvas" aria-label="Animated elliptical orbit"></canvas></div>
            <div class="hero-graph-foot"><span>A planet, a moon &amp; a sun — from editable lines</span><button id="hero-open">Open in Studio ${icon('arrowRight', 13)}</button></div>
          </div>
        </div>
      </section>

      <section class="home-today">
        <div class="home-today-copy">
          <div class="eyebrow"><span class="eyebrow-dot" style="background:#E44C8C"></span>PROBLEM OF THE DAY · ${esc(potd.topicLabel || 'MATHEMATICS')} · ~${potd.meta?.minutes || 4} MIN</div>
          <h2>${esc(potd.title || 'An interesting problem')}</h2>
          <div class="home-today-prompt">${renderMathText(potd.prompt)}</div>
        </div>
        <div class="home-today-actions">
          <button type="button" class="btn btn-primary btn-lg" id="home-potd-solve">Solve today’s problem ${icon('arrowRight', 15)}</button>
          <button type="button" class="qb-quiet-link" id="home-potd-all">All ${CURATED_GENERATOR_COUNT} interesting problems</button>
        </div>
      </section>

      <section class="home-study">
        <div class="home-study-grid">
          <button type="button" class="home-study-card" id="home-quiz-card" style="--sc:#3B63F6">
            <span class="hsc-top"><span class="hsc-ico">${icon('shuffle', 19)}</span><span class="hsc-tag">AUTO QUIZ</span></span>
            <strong>Fresh practice, every time.</strong>
            <small>Pick a topic or mix everything. Hints and slip diagnoses adapt to each variant.</small>
            <span class="hsc-foot">Build a set ${icon('arrowRight', 14)}</span>
          </button>
          <button type="button" class="home-study-card" id="home-calc-card" style="--sc:#7A54E8">
            <span class="hsc-top"><span class="hsc-ico">${icon('layers', 19)}</span><span class="hsc-tag">CALCULUS COURSE</span></span>
            <strong>Limits to differential equations.</strong>
            <small>Seven units with animated lessons, adaptive practice, unit tests and a final.</small>
            <span class="hsc-foot">Open the course ${icon('arrowRight', 14)}</span>
          </button>
          <button type="button" class="home-study-card" id="home-paths-link" style="--sc:#0E9E7B">
            <span class="hsc-top"><span class="hsc-ico">${icon('target', 19)}</span><span class="hsc-tag">GUIDED PATHS</span></span>
            <strong>One idea at a time.</strong>
            <small>${PATHS.length} short paths linking lessons, labs, proofs and exams.</small>
            <span class="hsc-foot">${pathDone}/${pathTotal} steps done · Open paths ${icon('arrowRight', 14)}</span>
          </button>
        </div>
      </section>

      <section class="home-explore">
        <div class="home-explore-grid">
          <button type="button" class="home-explore-card" id="home-labs-link" style="--ec:#7A54E8">
            <span class="hec-ico">${icon('orbit', 19)}</span>
            <span class="hec-copy"><strong>Interactive labs</strong><small>${LABS.length} live laboratories${labSolved ? ` · ${labSolved} drills solved` : ''}</small></span>
            ${icon('arrowUpRight', 16)}
          </button>
          <button type="button" class="home-explore-card" id="home-arena-link" style="--ec:#E29212">
            <span class="hec-ico">${icon('clockFast', 19)}</span>
            <span class="hec-copy"><strong>Marathon arena</strong><small>9 timed blitzes with adaptive tiers</small></span>
            ${icon('arrowUpRight', 16)}
          </button>
          <button type="button" class="home-explore-card" id="home-exams-link" style="--ec:#C0266D">
            <span class="hec-ico">${icon('trophy', 19)}</span>
            <span class="hec-copy"><strong>Exam hall</strong><small>Mock papers · instant marking · worked solutions</small></span>
            ${icon('arrowUpRight', 16)}
          </button>
        </div>
      </section>

      <section class="tracks-section home-trainers">
        <div class="section-head">
          <div>
            <div class="eyebrow">TRAINING GROUNDS</div>
            <h2>Quick visual drills.</h2>
          </div>
          <div class="section-note">6 skills <span>·</span> no setup</div>
        </div>
        <div class="track-grid" id="track-grid">
          ${TRACKS.map((t) => `
            <button class="track-card" data-mode="${t.mode}" style="--tc:${t.color}" aria-label="Start ${esc(t.title)}">
              <div class="track-top">
                <span class="track-icon">${icon(t.icon, 21)}</span>
                <span class="track-tag">${esc(t.tag)}</span>
                <span class="track-preview">${previewSVG(t.preview)}</span>
              </div>
              <div class="track-body">
                <h3>${esc(t.title)}</h3>
                <p>${esc(t.desc)}</p>
              </div>
              <div class="track-foot">
                <span class="track-meta">${icon('clock', 13)} ${esc(t.meta)}</span>
                <span class="track-solved" data-solved="${t.mode}"></span>
                <span class="track-go">${icon('arrowUpRight', 18)}</span>
              </div>
            </button>
          `).join('')}
        </div>
      </section>
    </div>
  `;

  // Hero live graph
  const orbit = PRESETS.find((p) => p.id === 'orbit');
  const world = new MathWorld(clonePresetItems(orbit));
  graph = new GraphCanvas(root.querySelector('#hero-canvas'), {
    initialBounds: orbit.view, compact: true, labels: false, axisLabels: false,
    interactive: false, pan: false, zoom: false, fitPadding: 14,
  });
  graph.setShowGrid(true);
  graph.setWorld(world);
  graph.play();

  function refreshDaily() {
    if (destroyed) return;
    const prog = dayProgress();
    const pct = Math.round(prog.pct * 100);
    const C = 2 * Math.PI * 18;
    const ring = root.querySelector('#daily-ring');
    if (ring) {
      ring.innerHTML = `<svg viewBox="0 0 44 44"><circle cx="22" cy="22" r="18" class="ring-bg"/><circle cx="22" cy="22" r="18" class="ring-fill" style="stroke-dasharray:${C.toFixed(1)};stroke-dashoffset:${(C * (1 - prog.pct)).toFixed(1)}"/></svg><span>${pct >= 100 ? '✓' : `${pct}%`}</span>`;
    }
    const copy = root.querySelector('#daily-copy');
    if (copy) copy.textContent = prog.pct >= 1 ? `Daily goal complete · ${prog.xp} / ${prog.goal} XP` : `Today’s goal · ${prog.xp} / ${prog.goal} XP`;
    const startLabel = root.querySelector('#hero-start-label');
    if (startLabel) startLabel.textContent = prog.xp > 0 && prog.pct < 1 ? 'Continue daily mix' : 'Start daily mix';
    const st = getState();
    root.querySelectorAll('[data-solved]').forEach((el) => {
      const m = st.modes[el.dataset.solved];
      el.textContent = m && m.solved ? `${m.solved} solved` : 'New';
    });
  }
  refreshDaily();
  unsub = subscribeStore(refreshDaily);

  root.querySelector('#hero-start').addEventListener('click', () => ctx.navigate('practice', { mode: 'daily' }));
  root.querySelector('#hero-quiz').addEventListener('click', () => ctx.navigate('practice', { mode: 'quiz' }));
  root.querySelector('#hero-calculus').addEventListener('click', () => ctx.navigate('calculus'));
  root.querySelector('#home-quiz-card').addEventListener('click', () => ctx.navigate('practice', { mode: 'quiz' }));
  root.querySelector('#home-calc-card').addEventListener('click', () => ctx.navigate('calculus'));
  root.querySelector('#home-paths-link').addEventListener('click', () => ctx.navigate('practice/paths'));
  root.querySelector('#home-potd-solve').addEventListener('click', () => ctx.navigate('practice', { mode: 'quiz', problem: potd.generatorId }));
  root.querySelector('#home-potd-all').addEventListener('click', () => ctx.navigate('practice', { mode: 'quiz', topic: 'curated' }));
  root.querySelector('#hero-expand').addEventListener('click', () => ctx.navigate('studio', { preset: 'orbit' }));
  root.querySelector('#hero-open').addEventListener('click', () => ctx.navigate('studio', { preset: 'orbit' }));
  root.querySelector('#track-grid').addEventListener('click', (e) => {
    const card = e.target.closest('[data-mode]');
    if (card) ctx.navigate('practice', { mode: card.dataset.mode });
  });
  root.querySelector('#home-arena-link').addEventListener('click', () => ctx.navigate('marathons'));
  root.querySelector('#home-labs-link').addEventListener('click', () => ctx.navigate('labs'));
  root.querySelector('#home-exams-link').addEventListener('click', () => ctx.navigate('exams'));

  return () => {
    destroyed = true;
    if (unsub) unsub();
    if (graph) graph.destroy();
  };
}

export function mountTrainer(root, ctx) {
  const mode = ctx.params?.mode;
  if (mode && SESSION_MOUNTS[mode]) {
    root.dataset.ownKeys = 'true';
    return SESSION_MOUNTS[mode](root, ctx);
  }
  root.dataset.ownKeys = 'false';
  return renderHome(root, ctx);
}

