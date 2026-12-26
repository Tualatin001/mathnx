/**
 * Practice home + trainer session router.
 */
import { icon } from '../icons.js';
import { getState, subscribeStore, dayProgress } from '../store.js';
import { MODES, TRACKS } from '../trainer/data.js';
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
import { apiGet } from '../api.js';
import { BLITZ_META, BLITZ_MODE_IDS, getBlitzData, getExamData } from '../arena-store.js';
import { LABS } from '../labs/shared.js';
import { QUIZ_TOPICS, PROCEDURAL_GENERATOR_COUNT, CURATED_GENERATOR_COUNT, CALCULUS_GENERATOR_COUNT, CURATED_GEM_IDS, getCuratedProblem } from '../quiz/banks.js';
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

  root.innerHTML = `
    <div class="view trainer-home">
      <section class="hero">
        <div class="hero-copy">
          <div class="eyebrow light"><span class="eyebrow-dot"></span>VISUAL MATH TRAINER</div>
          <h1>See the math.<br><em>Then solve it.</em></h1>
          <p class="hero-lede">A full calculus course, a procedural auto-quiz engine with ${PROCEDURAL_GENERATOR_COUNT} generator families + ${CURATED_GENERATOR_COUNT} curated gems, daily mixed practice, six visual training grounds, nine blitz marathons, ${LABS.length} interactive labs and full mock exams — from limits and integrals to matrices, trig, complex numbers, quaternions, geometry, graphs and orbits. Every idea comes alive on a graph you can touch.</p>
          <div class="hero-actions">
            <button class="btn btn-primary btn-lg" id="hero-start">${icon('spark', 17)} <span id="hero-start-label">Start daily mix</span> <span class="btn-meta">10 mixed tasks</span></button>
            <button class="btn btn-ghost-light btn-lg" id="hero-quiz">${icon('shuffle', 17)} Auto Quiz</button>
            <button class="btn btn-ghost-light btn-lg" id="hero-calculus">${icon('layers', 17)} Calculus course</button>
          </div>
          <div class="hero-progress">
            <div class="daily-ring" id="daily-ring" aria-label="Daily goal progress"></div>
            <div class="hero-progress-copy">
              <strong id="daily-copy">Today’s goal · 0 / 60 XP</strong>
              <span>Small daily reps beat cramming. One interleaved daily mix gets you most of the way.</span>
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
            <div class="hero-graph-foot"><span>A planet, a moon &amp; a sun — from 8 editable lines</span><button id="hero-open">Open in Studio ${icon('arrowRight', 13)}</button></div>
          </div>
          <div class="hero-float f1">
            <span class="float-ico" style="--fc:var(--coral)">${icon('function', 17)}</span>
            <div><strong>Function Forge</strong><small>Build curves block by block</small></div>
          </div>
          <div class="hero-float f2">
            <span class="float-ico" style="--fc:var(--emerald)">${icon('target', 17)}</span>
            <div><strong>Daily goal</strong><small id="hero-float-goal">0 of 60 XP</small></div>
          </div>
        </div>
      </section>

      <section class="home-learn">
        <div class="section-head">
          <div>
            <div class="eyebrow">NEW · PROCEDURAL ENGINE &amp; COURSE</div>
            <h2>Fresh questions every time. <em>A course that builds.</em></h2>
          </div>
          <div class="section-note">${PROCEDURAL_GENERATOR_COUNT} procedural + ${CURATED_GENERATOR_COUNT} curated <span>·</span> mistake-specific feedback <span>·</span> 14 animated explanations</div>
        </div>
        <div class="home-learn-grid">
          <button type="button" class="home-learn-card learn-quiz" id="home-quiz-card">
            <div class="hlc-head"><span class="hlc-ico">${icon('shuffle', 22)}</span><span class="hlc-tag">AUTO QUIZ GENERATOR</span></div>
            <h3>Infinite practice.<br><em>Zero photocopies.</em></h3>
            <p>Pick a topic or mix everything. Every seed generates new numbers, contexts and traps — with hints written for the exact variant and diagnoses that name your slip.</p>
            <div class="hlc-stats">
              <span><strong>${PROCEDURAL_GENERATOR_COUNT}</strong> procedural families</span>
              <span><strong>${CURATED_GENERATOR_COUNT}</strong> curated gems</span>
              <span><strong>${QUIZ_TOPICS.length - 2}</strong> domains</span>
              <span><strong>${'∞'}</strong> variants</span>
            </div>
            <div class="hlc-foot"><span>Build a quiz ${icon('arrowRight', 15)}</span><span class="hlc-sub">levels 1–3 · 5/10/15 tasks</span></div>
          </button>
          <button type="button" class="home-learn-card learn-calc" id="home-calc-card">
            <div class="hlc-head"><span class="hlc-ico">${icon('layers', 22)}</span><span class="hlc-tag">FULL PRACTICE COURSE</span></div>
            <h3>Calculus,<br><em>start to final.</em></h3>
            <p>Seven units from limits to differential equations: tight lessons, animated explanations, adaptive procedural practice, fresh-seed unit tests and a timed comprehensive final.</p>
            <div class="hlc-stats">
              <span><strong>7</strong> units</span>
              <span><strong>${CALCULUS_GENERATOR_COUNT}</strong> generator families</span>
              <span><strong>10</strong> animations</span>
              <span><strong>1</strong> final</span>
            </div>
            <div class="hlc-foot"><span>Open the course ${icon('arrowRight', 15)}</span><span class="hlc-sub">70% first-try to pass each test</span></div>
          </button>
        </div>
      </section>

      <section class="home-potd">
        <div class="home-potd-card">
          <div class="home-potd-copy">
            <div class="eyebrow"><span class="eyebrow-dot" style="background:#E44C8C"></span>PROBLEM OF THE DAY · ${esc(potd.topicLabel || 'MATHEMATICS')} · ~${potd.meta?.minutes || 4} MIN</div>
            <h2>${esc(potd.title || 'An interesting problem')}</h2>
            <div class="home-potd-prompt">${renderMathText(potd.prompt)}</div>
            <div class="home-potd-actions">
              <button type="button" class="btn btn-primary btn-lg" id="home-potd-solve">${icon('star', 16)} Solve today's problem ${icon('arrowRight', 15)}</button>
              <button type="button" class="btn btn-ghost btn-lg" id="home-potd-all">All ${CURATED_GENERATOR_COUNT} interesting problems</button>
            </div>
          </div>
          <div class="home-potd-side">
            <div class="home-potd-badge">${icon('star', 26)}</div>
            <strong>One gem a day</strong>
            <p>A hand-picked, non-routine problem. Step-by-step hints, specific slip diagnosis and a worked solution await — no timer, just thinking.</p>
            <span class="home-potd-date">${esc(potdDay)} · problem ${CURATED_GEM_IDS.indexOf(potdId) + 1} of ${CURATED_GENERATOR_COUNT}</span>
          </div>
        </div>
      </section>

      <section class="home-paths">
        <div class="section-head">
          <div>
            <div class="eyebrow">GUIDED PATHS · LEARN BY SOLVING</div>
            <h2>Follow a path. <em>Connect the ideas.</em></h2>
          </div>
          <button type="button" class="section-link" id="home-paths-link">All guided paths ${icon('arrowRight', 15)}</button>
        </div>
        <div class="home-paths-grid">
          ${pathCards.map(({ p, prog }) => `
            <a class="home-path-card" href="#/practice/paths/${esc(p.id)}" style="--pc:${p.color}">
              <div class="hpc-top">
                <span class="hpc-ico">${icon(p.icon, 18)}</span>
                <span class="hpc-eyebrow">${esc(p.eyebrow)}</span>
                ${prog.complete ? `<span class="hpc-done">${icon('check', 11, 2.6)}</span>` : ''}
              </div>
              <strong>${esc(p.title)}</strong>
              <small>${esc(p.blurb)}</small>
              <div class="hpc-bar"><i style="width:${prog.pct}%"></i></div>
              <div class="hpc-foot">
                <span>${prog.doneCount}/${prog.total} steps</span>
                <span>${prog.next ? 'Continue →' : 'Revisit →'}</span>
              </div>
            </a>`).join('')}
        </div>
      </section>

      <section class="home-arena">
        <div class="section-head">
          <div>
            <div class="eyebrow">MARATHON ARENA</div>
            <h2>Five-minute <em>blitzes.</em></h2>
          </div>
          <button class="section-link" id="home-arena-link">Open the arena ${icon('arrowRight', 15)}</button>
        </div>
        <div class="home-blitz-grid">
          ${BLITZ_MODE_IDS.map((id) => {
            const meta = BLITZ_META[id];
            const best = getBlitzData().bests?.[id];
            return `<button type="button" class="home-blitz-card" data-blitz="${id}" style="--mc:${meta.color}">
              <span class="hb-ico">${icon(meta.icon, 21)}</span>
              <span class="hb-copy">
                <strong>${esc(meta.name)}</strong>
                <small>${esc(meta.tag)} · ${best ? `best ${best.solved} solved` : 'set your first score'}</small>
              </span>
              <span class="hb-play">${icon('play', 13)}</span>
            </button>`;
          }).join('')}
        </div>
      </section>

      <section class="home-labs">
        <div class="section-head">
          <div>
            <div class="eyebrow">INTERACTIVE LABS</div>
            <h2>${LABS.length} laboratories. <em>See it, drag it, drill it.</em></h2>
          </div>
          <button class="section-link" id="home-labs-link">Open all labs ${icon('arrowRight', 15)}</button>
        </div>
        <div class="home-lab-grid">
          ${LABS.map((lab) => {
            const solved = getState().modes?.[lab.mode]?.solved || 0;
            return `<button type="button" class="home-lab-card" data-lab="${lab.id}" style="--lc:${lab.color}">
              <span class="hl-top"><span class="hl-ico">${icon(lab.icon, 19)}</span><span class="hl-tag">LAB</span></span>
              <strong>${esc(lab.title)}</strong>
              <small>${esc(lab.tagline)}</small>
              <span class="hl-foot">${solved ? `${solved} drill${solved === 1 ? '' : 's'} solved` : 'Explore &amp; drill'} ${icon('arrowUpRight', 13)}</span>
            </button>`;
          }).join('')}
        </div>
      </section>

      <section class="home-exams">
        <div class="section-head">
          <div>
            <div class="eyebrow">EXAM HALL</div>
            <h2>Mock papers, <em>marked instantly.</em></h2>
          </div>
          <button class="section-link" id="home-exams-link">Browse all exams ${icon('arrowRight', 15)}</button>
        </div>
        <div class="home-exam-grid" id="home-exam-grid">
          <div class="home-exam-loading">Unpacking the exam papers…</div>
        </div>
      </section>

      <section class="tracks-section">
        <div class="section-head">
          <div>
            <div class="eyebrow">TRAINING GROUNDS</div>
            <h2>Pick your <em>playground.</em></h2>
          </div>
          <div class="section-note">6 skills <span>·</span> visual first <span>·</span> no setup</div>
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

      <div class="home-tipbar">
        <span>${icon('keyboard', 15)} <kbd>1</kbd>–<kbd>8</kbd> switch workspaces</span>
        <span>${icon('bulb', 15)} <kbd>?</kbd> opens shortcuts &amp; graph syntax</span>
        <span>${icon('check', 15)} Progress is saved in this browser</span>
      </div>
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
    const floatGoal = root.querySelector('#hero-float-goal');
    if (floatGoal) floatGoal.textContent = prog.pct >= 1 ? 'Goal complete — keep going!' : `${prog.xp} of ${prog.goal} XP`;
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
  root.querySelector('#home-potd-solve').addEventListener('click', () => ctx.navigate('practice', { mode: 'quiz', problem: potd.generatorId }));
  root.querySelector('#home-potd-all').addEventListener('click', () => ctx.navigate('practice', { mode: 'quiz', topic: 'curated' }));
  root.querySelector('#home-paths-link').addEventListener('click', () => ctx.navigate('practice/paths'));
  root.querySelector('#hero-expand').addEventListener('click', () => ctx.navigate('studio', { preset: 'orbit' }));
  root.querySelector('#hero-open').addEventListener('click', () => ctx.navigate('studio', { preset: 'orbit' }));
  root.querySelector('#track-grid').addEventListener('click', (e) => {
    const card = e.target.closest('[data-mode]');
    if (card) ctx.navigate('practice', { mode: card.dataset.mode });
  });
  root.querySelector('#home-arena-link').addEventListener('click', () => ctx.navigate('marathons'));
  root.querySelector('#home-labs-link').addEventListener('click', () => ctx.navigate('labs'));
  root.querySelector('.home-lab-grid').addEventListener('click', (e) => {
    const card = e.target.closest('[data-lab]');
    if (card) ctx.navigate(`labs/${card.dataset.lab}`);
  });
  root.querySelector('#home-exams-link').addEventListener('click', () => ctx.navigate('exams'));
  root.querySelector('.home-blitz-grid').addEventListener('click', (e) => {
    const card = e.target.closest('[data-blitz]');
    if (card) ctx.navigate('marathons', { mode: card.dataset.blitz });
  });
  const examGrid = root.querySelector('#home-exam-grid');
  examGrid.addEventListener('click', (e) => {
    const card = e.target.closest('[data-exam-id]');
    if (card) ctx.navigate(`exams/${card.dataset.examId}`);
  });

  // Async: load exam summaries from the Rust backend for the home strip.
  (async () => {
    try {
      const data = await apiGet('/api/exams');
      if (destroyed || !examGrid.isConnected) return;
      examGrid.innerHTML = renderHomeExamCards(data.exams || []);
    } catch {
      if (destroyed || !examGrid.isConnected) return;
      examGrid.innerHTML = `<div class="home-exam-loading"><span>${icon('info', 15)} The Exam Hall needs the local Rust backend. Start it with <code>cargo run --manifest-path server/Cargo.toml --release</code> and refresh.</span></div>`;
    }
  })();

  return () => {
    destroyed = true;
    if (unsub) unsub();
    if (graph) graph.destroy();
  };
}

function renderHomeExamCards(exams) {
  const records = getExamData().bests || {};
  return exams.slice(0, 7).map((exam) => {
    const best = records[exam.id];
    return `<button type="button" class="home-exam-card" data-exam-id="${esc(exam.id)}" style="--ec:${exam.accent || '#3B63F6'}">
      <span class="he-top"><span class="he-level">${esc(exam.difficulty)}</span><span class="he-time">${icon('clock', 12)} ${exam.duration_minutes} min · ${exam.question_count} Qs</span></span>
      <strong>${esc(exam.title)}</strong>
      <small>${esc(exam.subtitle)}</small>
      <span class="he-foot"><span>${best ? `${icon('trophy', 12)} Best ${Math.round(best.pct)}%` : 'Start paper'}</span>${icon('arrowUpRight', 16)}</span>
    </button>`;
  }).join('');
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

void MODES; void esc;
