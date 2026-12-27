/** Main views: Home, Explore, World, Paths, Atlas, Field Notes. */
import { el, esc, icon, renderRich, renderInline, renderFormula, toast, openModal, closeModal, fmt } from './ui.js';
import { WORLDS, WORLD_BY_ID } from './content/worlds.js';
import { LESSONS, LESSON_BY_ID, LESSON_IDS, lessonsOfWorld, conceptsOfLesson, ALL_CONCEPTS, TOTAL_STEPS, nextLesson } from './content/lessons.js';
import { PATHS } from './content/paths.js';
import { SPARKS } from './content/sparks.js';
import { SOURCES, LEARNING_NOTES } from './content/sources.js';
import * as store from './store.js';

const DISCIPLINE = { math: 'Mathematical', physics: 'Natural', chemistry: 'Natural', biology: 'Natural', cs: 'Computational', data: 'Computational', engineering: 'Applied' };

function hashStr(s) { let h = 2166136261; for (let i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 16777619); } return h >>> 0; }

function lessonState(lesson) {
  const rec = store.lessonRecord(lesson.id);
  const pct = Math.round(store.lessonProgress(lesson.id, lesson.steps.length) * 100);
  if (rec?.completed) return { label: 'Explored', cls: 'is-done', pct: 100, rec };
  if (pct > 0 || rec?.steps?.some(Boolean)) return { label: `Continue · ${pct}%`, cls: 'is-progress', pct, rec };
  return { label: 'Start', cls: '', pct: 0, rec };
}

function worldProgressPct(world) {
  return Math.round(store.worldProgress(lessonsOfWorld(world.id)) * 100);
}

function footerHTML() {
  return `<footer class="site-foot">
    <div class="site-foot-brand">${icon('spark', 15)} Polymath</div>
    <div class="site-foot-note">An interactive STEM studio · real NASA, NOAA & periodic-table data · progress stays in this browser · <button class="quiet-link" data-open-sources>sources & learning design</button></div>
  </footer>`;
}

// ---------------------------------------------------------------------------
// Home
// ---------------------------------------------------------------------------
export function renderHome(root, ctx) {
  const state = store.getState();
  const doneLessons = LESSON_IDS.filter((id) => state.lessons[id]?.completed).length;
  const resumeId = store.resumeLessonId(LESSON_IDS);
  const resumeLesson = LESSON_BY_ID[resumeId];
  const resumeCompleted = Boolean(state.lessons[resumeId]?.completed);
  const started = store.totalStepsDone() > 0;
  const resumeCta = !started ? 'Begin with The Shape of Change' : resumeCompleted ? `Replay · ${resumeLesson.title}` : `Continue · ${resumeLesson.title}`;
  const conceptsDone = ALL_CONCEPTS.filter((c) => state.lessons[c.lessonId]?.completed).length;
  const spark = SPARKS[hashStr(store.todayKey()) % SPARKS.length];
  const sparkWorld = WORLD_BY_ID[spark.world];

  root.innerHTML = `
    <div class="home-page">
      <section class="hero">
        <div class="hero-grid">
          <div class="hero-copy">
            <div class="eyebrow light"><span class="live-dot"></span>POLYMATH · INTERACTIVE STEM STUDIO</div>
            <h1>Learn the universe<br><em>by turning its dials.</em></h1>
            <p class="hero-lede">Seven worlds. Fourteen hands-on explorations. Real data, living simulations, and the big ideas that connect calculus to climate, atoms to algorithms.</p>
            <div class="hero-actions">
              <button class="btn btn-primary btn-lg" data-go="#/lesson/${resumeLesson.id}">
                ${icon('play', 15)}<span>${esc(resumeCta)}</span>
              </button>
              <button class="btn btn-ghost-light btn-lg" data-go="#/explore">Explore all worlds ${icon('arrow', 16)}</button>
            </div>
            <div class="hero-stats">
              <div><strong>${WORLDS.length}</strong><span>worlds</span></div>
              <div><strong>${LESSONS.length}</strong><span>explorations</span></div>
              <div><strong>${TOTAL_STEPS}</strong><span>interactive steps</span></div>
              <div><strong>3</strong><span>real datasets</span></div>
            </div>
            ${started ? `<div class="hero-progress-chip">${icon('chart', 15)}<span>${doneLessons}/${LESSONS.length} explorations complete · ${conceptsDone}/${ALL_CONCEPTS.length} big ideas collected</span></div>` : ''}
          </div>
          <div class="hero-visual">
            <div class="hero-stage">
              <canvas class="hero-canvas" aria-hidden="true"></canvas>
              <div class="stage-tag"><span class="live-dot"></span>LIVE CONSTELLATION</div>
              <div class="hero-hint">Click a world node to enter it</div>
            </div>
          </div>
        </div>
      </section>

      <section class="section spark-section" id="spark">
        <div class="section-heading">
          <div><div class="eyebrow">TODAY'S SPARK · ${esc(new Date().toLocaleDateString('en-US', { weekday: 'long', month: 'short', day: 'numeric' }))}</div><h2>One question. <em>Every world is fair game.</em></h2></div>
          <div class="spark-streak">${icon('flame', 16)} <strong>${store.currentStreak()} day streak</strong></div>
        </div>
        <div class="spark-card" style="--accent:${sparkWorld.accent};" data-spark-card></div>
      </section>

      <section class="section">
        <div class="section-heading">
          <div><div class="eyebrow">THE MAP</div><h2>Seven worlds to <em>wander.</em></h2></div>
          <button class="text-link" data-go="#/explore">Explore the full curriculum ${icon('arrow', 15)}</button>
        </div>
        <div class="world-grid">
          ${WORLDS.map((w) => {
            const pct = worldProgressPct(w);
            const wLessons = lessonsOfWorld(w.id);
            const done = wLessons.filter((l) => state.lessons[l.id]?.completed).length;
            return `<article class="world-card" style="--accent:${w.accent};--accent2:${w.accent2};">
              <button class="world-card-hit" data-go="#/world/${w.id}" aria-label="Open ${esc(w.name)}"></button>
              <div class="world-card-top">
                <span class="world-glyph">${w.glyph}</span>
                <span class="world-order">${String(w.order).padStart(2, '0')}</span>
              </div>
              <div class="eyebrow">${esc(w.eyebrow)}</div>
              <h3>${esc(w.name)}</h3>
              <p>${esc(w.tagline)}</p>
              <div class="world-card-foot">
                <div class="world-card-meta"><span>${wLessons.length} explorations</span><span>${pct}%</span></div>
                <div class="mini-progress"><i style="width:${pct}%"></i></div>
                <div class="world-card-status">${done === wLessons.length ? `${icon('check', 13)} World explored` : done > 0 ? `${done} of ${wLessons.length} explored` : pct > 0 ? `In progress · ${pct}%` : 'Open world'} ${icon('arrow', 14)}</div>
              </div>
            </article>`;
          }).join('')}
        </div>
      </section>

      <section class="section">
        <div class="section-heading">
          <div><div class="eyebrow">CONNECTIONS ARE THE POINT</div><h2>Follow a thread across <em>boundaries.</em></h2></div>
          <button class="text-link" data-go="#/paths">All constellations ${icon('arrow', 15)}</button>
        </div>
        <div class="home-paths">
          ${PATHS.slice(0, 2).map((p) => pathMiniHTML(p, state)).join('')}
        </div>
      </section>

      <section class="section home-manifesto">
        <div class="eyebrow">HOW THIS WORKS</div>
        <div class="manifesto-grid">
          ${LEARNING_NOTES.map((n) => `<div class="manifesto-item"><strong>${esc(n.label)}</strong><p>${esc(n.text)}</p></div>`).join('')}
        </div>
        <div class="home-manifesto-foot">
          <span>${icon('book', 15)} ${ALL_CONCEPTS.length} big ideas · ${SPARKS.length} interleaved daily sparks</span>
          <button class="text-link" data-go="#/notes">Open field notes ${icon('arrow', 15)}</button>
        </div>
      </section>
      ${footerHTML()}
    </div>`;

  root.querySelectorAll('[data-go]').forEach((b) => b.addEventListener('click', () => ctx.navigate(b.dataset.go)));
  root.querySelector('[data-open-sources]')?.addEventListener('click', () => ctx.openSources());
  renderSparkCard(root.querySelector('[data-spark-card]'), ctx, spark, sparkWorld);
  const heroCleanup = initHeroOrrery(root.querySelector('.hero-canvas'), root.querySelector('.hero-stage'), ctx);
  return () => { heroCleanup?.(); };
}

function pathMiniHTML(p, state) {
  const done = p.lessons.filter((id) => state.lessons[id]?.completed).length;
  const pct = Math.round((done / p.lessons.length) * 100);
  const nextId = p.lessons.find((id) => !state.lessons[id]?.completed) || p.lessons[0];
  const nextL = LESSON_BY_ID[nextId];
  const nextWorld = WORLD_BY_ID[nextL.world];
  return `<article class="path-mini" style="--pc:${p.color};">
    <div class="eyebrow">${esc(p.eyebrow)}</div>
    <h3>${esc(p.title)}</h3>
    <p>${esc(p.blurb)}</p>
    <div class="path-mini-chain">
      ${p.lessons.map((id, i) => {
        const l = LESSON_BY_ID[id]; const w = WORLD_BY_ID[l.world]; const dn = state.lessons[id]?.completed;
        return `<span class="mini-node ${dn ? 'is-done' : ''} ${id === nextId ? 'is-next' : ''}" style="--nc:${w.accent};" title="${esc(l.title)}">${String(i + 1).padStart(2, '0')}</span>${i < p.lessons.length - 1 ? '<i class="mini-link"></i>' : ''}`;
      }).join('')}
    </div>
    <div class="path-mini-foot">
      <span>${done}/${p.lessons.length} explored</span>
      <div class="mini-progress"><i style="width:${pct}%"></i></div>
      <button class="text-link" data-go="#/lesson/${nextId}">${done ? 'Continue' : 'Start path'} with ${esc(nextL.title)} ${icon('arrow', 14)}</button>
    </div>
  </article>`;
}

function renderSparkCard(card, ctx, spark, world) {
  if (!card) return;
  const key = store.todayKey();
  const rec = store.sparkRecord(key);
  const lesson = LESSON_BY_ID[spark.lessonId];
  if (rec?.done) {
    card.innerHTML = `
      <div class="spark-meta"><span class="spark-world">${world.glyph} ${esc(world.name)}</span><span class="spark-done">${icon('check', 14)} Completed today</span></div>
      <div class="spark-q rich">${renderRich(spark.prompt)}</div>
      <div class="spark-options">
        ${spark.options.map((o, i) => `<div class="spark-opt ${o.correct ? 'is-correct' : 'is-muted'}"><span class="option-key">${String.fromCharCode(65 + i)}</span><span class="rich">${renderInline(o.text)}</span></div>`).join('')}
      </div>
      <div class="answer-feedback is-ok"><strong>${icon('check', 15)} ${esc(spark.options.find((o) => o.correct)?.feedback || 'Correct.')}</strong></div>
      <div class="spark-foot"><button class="btn btn-ghost btn-sm" data-go="#/lesson/${lesson.id}">Explore the full idea · ${esc(lesson.title)} ${icon('arrow', 14)}</button></div>`;
    card.querySelector('[data-go]')?.addEventListener('click', () => ctx.navigate(`#/lesson/${lesson.id}`));
    return;
  }
  card.innerHTML = `
    <div class="spark-meta"><span class="spark-world">${world.glyph} ${esc(world.name)}</span><span class="spark-xp">${icon('bolt', 13)} +15 XP</span></div>
    <div class="spark-q rich">${renderRich(spark.prompt)}</div>
    <div class="spark-options">
      ${spark.options.map((o, i) => `<button type="button" class="spark-opt" data-i="${i}" data-correct="${o.correct ? '1' : '0'}"><span class="option-key">${String.fromCharCode(65 + i)}</span><span class="rich">${renderInline(o.text)}</span></button>`).join('')}
    </div>
    <div class="spark-feedback-slot"></div>`;
  const slot = card.querySelector('.spark-feedback-slot');
  card.querySelectorAll('.spark-opt').forEach((btn) => {
    btn.addEventListener('click', () => {
      const i = Number(btn.dataset.i);
      const opt = spark.options[i];
      if (opt.correct) {
        const gained = store.recordSpark(key, 15);
        card.querySelectorAll('.spark-opt').forEach((b) => { b.disabled = true; if (b.dataset.correct === '1') b.classList.add('is-correct'); else b.classList.add('is-muted'); });
        const xpBadge = card.querySelector('.spark-xp');
        if (xpBadge) { xpBadge.className = 'spark-done'; xpBadge.innerHTML = `${icon('check', 14)} Completed today`; }
        slot.innerHTML = `<div class="answer-feedback is-ok"><strong>${icon('check', 15)} Correct · +${gained || 15} XP.</strong> ${esc(opt.feedback || '')}</div>`;
        if (gained) toast('Daily Spark complete · +15 XP', 'success');
        // show explore link at bottom
        const foot = document.createElement('div');
        foot.className = 'spark-foot';
        foot.innerHTML = `<button class="btn btn-ghost btn-sm" data-go="#/lesson/${lesson.id}">Explore the full idea · ${esc(lesson.title)} ${icon('arrow', 14)}</button>`;
        foot.querySelector('[data-go]').addEventListener('click', () => ctx.navigate(`#/lesson/${lesson.id}`));
        card.appendChild(foot);
      } else {
        btn.disabled = true;
        btn.classList.add('is-wrong');
        slot.innerHTML = `<div class="answer-feedback is-warn"><strong>Not quite.</strong> ${esc(opt.wrong || 'Try another angle.')}</div>`;
      }
    });
  });
}

/** Animated constellation hero canvas */
function initHeroOrrery(canvas, stage, ctx) {
  if (!canvas) return () => {};
  const ctx2d = canvas.getContext('2d');
  const wrap = canvas.parentElement;
  let w = 500, h = 430, dpr = 1, raf = 0, alive = true;
  let mouse = { x: -999, y: -999, active: false };
  let nodes = [];
  const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)')?.matches;
  let t0 = performance.now();

  const resize = () => {
    const rect = wrap.getBoundingClientRect();
    if (!rect.width) return;
    dpr = Math.min(window.devicePixelRatio || 1, 2);
    w = rect.width; h = Math.max(280, rect.height);
    canvas.width = Math.round(w * dpr); canvas.height = Math.round(h * dpr);
    ctx2d.setTransform(dpr, 0, 0, dpr, 0, 0);
  };
  const ro = new ResizeObserver(resize); ro.observe(wrap); resize();

  const layout = (time) => {
    const cx = w * 0.5, cy = h * 0.5;
    const rad = Math.min(w, h) * 0.39;
    const out = WORLDS.map((world, i) => {
      const ang = (i / WORLDS.length) * Math.PI * 2 - Math.PI / 2 + Math.sin(time * 0.00012 + i) * 0.05;
      const wobble = 0.84 + 0.16 * Math.sin(time * 0.00016 + i * 1.7);
      let x = cx + Math.cos(ang) * rad * wobble;
      let y = cy + Math.sin(ang) * rad * 0.86 * wobble;
      if (mouse.active) {
        const dx = x - mouse.x, dy = y - mouse.y; const d = Math.hypot(dx, dy);
        if (d < 90 && d > 0.1) { const push = (90 - d) / 90 * 14; x += dx / d * push; y += dy / d * push; }
      }
      return { world, x, y, r: 24 + (i === 0 ? 2 : 0) };
    });
    return out;
  };

  function draw(now) {
    if (!alive) return;
    const time = reduced ? 0 : (now - t0);
    ctx2d.clearRect(0, 0, w, h);
    // ambient gradient
    const bg = ctx2d.createRadialGradient(w * 0.48, h * 0.46, 10, w * 0.5, h * 0.5, Math.max(w, h) * 0.62);
    bg.addColorStop(0, 'rgba(38, 57, 65, .58)'); bg.addColorStop(.55, 'rgba(18, 29, 34, .3)'); bg.addColorStop(1, 'rgba(9, 14, 17, 0)');
    ctx2d.fillStyle = bg; ctx2d.fillRect(0, 0, w, h);
    // starfield
    for (let i = 0; i < 54; i++) {
      const sx = (Math.sin(i * 78.233) * 43758.5453 % 1 + 1) % 1 * w;
      const sy = (Math.sin(i * 12.9898) * 43758.5453 % 1 + 1) % 1 * h;
      const tw = 0.25 + 0.2 * Math.sin(time * 0.001 + i);
      ctx2d.beginPath(); ctx2d.arc(sx, sy, i % 7 === 0 ? 1.3 : 0.8, 0, Math.PI * 2);
      ctx2d.fillStyle = `rgba(230, 240, 234, ${tw})`; ctx2d.fill();
    }
    nodes = layout(time);
    // links
    for (let i = 0; i < nodes.length; i++) {
      for (let j = i + 1; j < nodes.length; j++) {
        const a = nodes[i], b = nodes[j];
        const d = Math.hypot(a.x - b.x, a.y - b.y);
        if (d < Math.min(w, h) * 0.52) {
          const alpha = 0.11 * (1 - d / (Math.min(w, h) * 0.52));
          const grad = ctx2d.createLinearGradient(a.x, a.y, b.x, b.y);
          grad.addColorStop(0, a.world.accent); grad.addColorStop(1, b.world.accent);
          ctx2d.strokeStyle = grad; ctx2d.globalAlpha = alpha * 2.2; ctx2d.lineWidth = 1;
          ctx2d.beginPath(); ctx2d.moveTo(a.x, a.y); ctx2d.lineTo(b.x, b.y); ctx2d.stroke();
          ctx2d.globalAlpha = 1;
        }
      }
    }
    // center mark
    const cx = w * 0.5, cy = h * 0.5;
    ctx2d.beginPath(); ctx2d.arc(cx, cy, 6, 0, Math.PI * 2); ctx2d.fillStyle = 'rgba(244,239,228,.8)'; ctx2d.fill();
    for (let k = 0; k < 3; k++) {
      ctx2d.beginPath(); ctx2d.arc(cx, cy, 16 + k * 12 + Math.sin(time * 0.001 + k) * 2, 0, Math.PI * 2);
      ctx2d.strokeStyle = 'rgba(244,239,228,.07)'; ctx2d.lineWidth = 1; ctx2d.stroke();
    }
    // nodes
    nodes.forEach((n, i) => {
      const w = n.world;
      ctx2d.save();
      const pulse = reduced ? 1 : 1 + 0.04 * Math.sin(time * 0.0018 + i * 1.4);
      const rr = n.r * pulse;
      // glow
      const glow = ctx2d.createRadialGradient(n.x, n.y, rr * .3, n.x, n.y, rr * 2.1);
      glow.addColorStop(0, w.accent + '55'); glow.addColorStop(1, w.accent + '00');
      ctx2d.fillStyle = glow; ctx2d.beginPath(); ctx2d.arc(n.x, n.y, rr * 2.1, 0, Math.PI * 2); ctx2d.fill();
      // circle
      ctx2d.beginPath(); ctx2d.arc(n.x, n.y, rr, 0, Math.PI * 2);
      ctx2d.fillStyle = '#0E171B'; ctx2d.fill();
      ctx2d.strokeStyle = w.accent; ctx2d.lineWidth = 1.8; ctx2d.stroke();
      // glyph
      ctx2d.fillStyle = w.accent; ctx2d.font = '600 19px Fraunces, Georgia, serif'; ctx2d.textAlign = 'center'; ctx2d.textBaseline = 'middle';
      ctx2d.fillText(w.glyph, n.x, n.y + 1);
      // done ring
      const done = LESSON_IDS.filter((id) => LESSON_BY_ID[id].world === w.id).every((id) => store.getState().lessons[id]?.completed);
      if (done) { ctx2d.beginPath(); ctx2d.arc(n.x, n.y, rr + 5, 0, Math.PI * 2); ctx2d.strokeStyle = w.accent + '88'; ctx2d.lineWidth = 1.2; ctx2d.stroke(); }
      // label
      ctx2d.fillStyle = 'rgba(244,239,228,.82)'; ctx2d.font = '700 10px Manrope, sans-serif';
      const dy = n.y > cy ? rr + 17 : -rr - 11;
      ctx2d.fillText(w.name, n.x, n.y + dy);
      ctx2d.restore();
    });
    if (!reduced) raf = requestAnimationFrame(draw);
  }
  const onClick = (ev) => {
    const rect = canvas.getBoundingClientRect(); const x = ev.clientX - rect.left, y = ev.clientY - rect.top;
    const hit = nodes.find((n) => Math.hypot(n.x - x, n.y - y) <= n.r + 8);
    if (hit) ctx.navigate(`#/world/${hit.world.id}`);
  };
  const onMove = (ev) => { const rect = canvas.getBoundingClientRect(); mouse = { x: ev.clientX - rect.left, y: ev.clientY - rect.top, active: true }; };
  const onLeave = () => { mouse.active = false; };
  canvas.addEventListener('click', onClick);
  canvas.addEventListener('pointermove', onMove);
  canvas.addEventListener('pointerleave', onLeave);
  raf = requestAnimationFrame(draw);
  return () => { alive = false; cancelAnimationFrame(raf); ro.disconnect(); canvas.removeEventListener('click', onClick); canvas.removeEventListener('pointermove', onMove); canvas.removeEventListener('pointerleave', onLeave); };
}

// ---------------------------------------------------------------------------
// Explore
// ---------------------------------------------------------------------------
export function renderExplore(root, ctx) {
  let filter = 'All';
  const categories = ['All', 'Mathematical', 'Natural', 'Computational', 'Applied'];
  const render = () => {
    const state = store.getState();
    const list = WORLDS.filter((w) => filter === 'All' || DISCIPLINE[w.id] === filter);
    root.innerHTML = `
      <div class="page explore-page">
        <header class="page-head">
          <div>
            <div class="eyebrow">THE CURRICULUM</div>
            <h1>Seven worlds. <em>One way of thinking.</em></h1>
            <p>Start anywhere. Each exploration is a short, hands-on sequence: manipulate a working model, make a prediction, get immediate feedback, then keep the big idea.</p>
          </div>
          <div class="page-head-stats">
            <div><strong>${LESSONS.length}</strong><span>explorations</span></div>
            <div><strong>${TOTAL_STEPS}</strong><span>interactive steps</span></div>
            <div><strong>${ALL_CONCEPTS.length}</strong><span>big ideas</span></div>
          </div>
        </header>
        <div class="filter-row" role="group" aria-label="Filter worlds">
          ${categories.map((c) => `<button type="button" class="filter-chip ${c === filter ? 'is-active' : ''}" data-filter="${c}">${c}</button>`).join('')}
        </div>
        <div class="explore-list">
          ${list.map((w) => {
            const pct = worldProgressPct(w);
            const wLessons = lessonsOfWorld(w.id);
            return `<article class="world-row" style="--accent:${w.accent};--accent2:${w.accent2};">
              <div class="world-row-mark">
                <span class="world-glyph xl">${w.glyph}</span>
                <div class="eyebrow">${esc(w.eyebrow)}</div>
                <h2>${esc(w.name)}</h2>
                <p>${esc(w.blurb)}</p>
                <div class="world-row-outcomes">
                  ${w.outcomes.map((o) => `<span>${icon('check', 13)} ${renderInline(o)}</span>`).join('')}
                </div>
                <div class="world-row-progress">
                  <div class="mini-progress"><i style="width:${pct}%"></i></div>
                  <span>${pct}% explored</span>
                </div>
              </div>
              <div class="world-row-lessons">
                ${wLessons.map((l) => {
                  const st = lessonState(l);
                  return `<button class="lesson-row" data-go="#/lesson/${l.id}">
                    <span class="lesson-row-num">${String(l.order).padStart(2, '0')}</span>
                    <span class="lesson-row-copy"><strong>${esc(l.title)}</strong><small>${esc(l.subtitle)} · ${l.minutes} min</small></span>
                    <span class="lesson-row-status ${st.cls}">${esc(st.label)}</span>
                    ${icon('chevron', 16)}
                  </button>`;
                }).join('')}
                <div class="world-row-foot">
                  <button class="btn btn-ghost btn-sm" data-go="#/world/${w.id}">World overview ${icon('arrow', 14)}</button>
                  <span class="muted mono">${DISCIPLINE[w.id]} · ${wLessons.length} explorations</span>
                </div>
              </div>
            </article>`;
          }).join('')}
        </div>
        ${footerHTML()}
      </div>`;
    root.querySelectorAll('[data-filter]').forEach((b) => b.addEventListener('click', () => { filter = b.dataset.filter; render(); }));
    root.querySelectorAll('[data-go]').forEach((b) => b.addEventListener('click', () => ctx.navigate(b.dataset.go)));
    root.querySelector('[data-open-sources]')?.addEventListener('click', () => ctx.openSources());
  };
  render();
  return () => {};
}

// ---------------------------------------------------------------------------
// World overview
// ---------------------------------------------------------------------------
export function renderWorld(root, ctx, worldId) {
  const world = WORLD_BY_ID[worldId];
  if (!world) {
    root.innerHTML = `<div class="page"><div class="empty-state"><h2>World not found</h2><button class="btn btn-primary" data-go="#/explore">Explore worlds</button></div></div>`;
    root.querySelector('[data-go]')?.addEventListener('click', () => ctx.navigate('#/explore'));
    return () => {};
  }
  const state = store.getState();
  const wLessons = lessonsOfWorld(world.id);
  const pct = worldProgressPct(world);
  const nextL = wLessons.find((l) => !state.lessons[l.id]?.completed) || wLessons[0];
  const concepts = wLessons.flatMap((l) => conceptsOfLesson(l));
  const relatedPaths = PATHS.filter((p) => p.lessons.some((id) => LESSON_BY_ID[id].world === world.id));
  root.innerHTML = `
    <div class="page world-page" style="--accent:${world.accent};--accent2:${world.accent2};">
      <div class="world-hero">
        <div class="world-hero-bg" aria-hidden="true"><span>${world.glyph}</span></div>
        <div class="world-hero-copy">
          <button class="back-link" data-go="#/explore">${icon('arrowLeft', 15)} All worlds</button>
          <div class="eyebrow"><span class="dot"></span>${esc(world.eyebrow)}</div>
          <h1>${esc(world.name)}</h1>
          <p class="world-tagline">${esc(world.tagline)}</p>
          <p class="world-blurb">${esc(world.blurb)}</p>
          <div class="world-hero-actions">
            <button class="btn btn-primary btn-lg" data-go="#/lesson/${nextL.id}">${icon('play', 15)} ${state.lessons[nextL.id]?.completed ? 'Replay' : state.lessons[nextL.id]?.steps?.some(Boolean) ? 'Continue' : 'Begin'} · ${esc(nextL.title)}</button>
            <div class="world-progress-ring" style="--pct:${pct}"><span>${pct}%</span></div>
          </div>
        </div>
        <div class="world-hero-side">
          <div class="eyebrow light">WHAT YOU'LL LEARN</div>
          ${world.outcomes.map((o) => `<div class="outcome-item">${icon('check', 14)}<span>${renderInline(o)}</span></div>`).join('')}
        </div>
      </div>

      <section class="world-lessons-section">
        <div class="section-heading"><div><div class="eyebrow">EXPLORATIONS</div><h2>${wLessons.length} hands-on journeys</h2></div></div>
        <div class="world-lessons-list">
          ${wLessons.map((l) => {
            const st = lessonState(l);
            return `<article class="world-lesson-card">
              <div class="wlc-num">${String(l.order).padStart(2, '0')}</div>
              <div class="wlc-copy">
                <div class="wlc-meta"><span>${esc(l.level)}</span><span>${l.minutes} min</span><span>${l.steps.length} interactive steps</span></div>
                <h3>${esc(l.title)}</h3>
                <p class="wlc-sub">${esc(l.subtitle)}</p>
                <p class="wlc-hook">${esc(l.hook)}</p>
                <div class="wlc-outcomes">${l.outcomes.map((o) => `<span>${renderInline(o)}</span>`).join('')}</div>
              </div>
              <div class="wlc-side">
                <div class="mini-progress"><i style="width:${st.pct}%"></i></div>
                <span class="wlc-status ${st.cls}">${esc(st.label)}</span>
                <button class="btn ${st.cls === 'is-done' ? 'btn-ghost' : 'btn-primary'}" data-go="#/lesson/${l.id}">${st.cls === 'is-done' ? 'Replay' : st.cls ? 'Continue' : 'Start'} ${icon('arrow', 15)}</button>
              </div>
            </article>`;
          }).join('')}
        </div>
      </section>

      <section class="world-extra-grid">
        <div class="panel world-ideas-panel">
          <div class="eyebrow">BIG IDEAS IN THIS WORLD</div>
          <div class="world-ideas-list">
            ${concepts.map((c) => `<button class="idea-row" data-go="#/lesson/${c.lessonId}">
              <div><strong>${esc(c.label)}</strong><span>${esc(c.text)}</span></div>
              ${state.lessons[c.lessonId]?.completed ? `<span class="idea-status is-collected">${icon('check', 13)} collected</span>` : `<span class="idea-status">in ${esc(LESSON_BY_ID[c.lessonId].title)}</span>`}
            </button>`).join('')}
          </div>
        </div>
        <div class="panel world-paths-panel">
          <div class="eyebrow">CONNECTIONS</div>
          <p class="muted">This world shows up in these cross-disciplinary constellations.</p>
          ${relatedPaths.map((p) => `<button class="path-link-row" data-go="#/paths" style="--pc:${p.color};"><span class="dot"></span><div><strong>${esc(p.title)}</strong><small>${esc(p.eyebrow)}</small></div>${icon('chevron', 16)}</button>`).join('')}
          <button class="btn btn-ghost btn-sm" data-go="#/atlas">Open concept atlas ${icon('arrow', 14)}</button>
        </div>
      </section>
      ${footerHTML()}
    </div>`;
  root.querySelectorAll('[data-go]').forEach((b) => b.addEventListener('click', () => ctx.navigate(b.dataset.go)));
  root.querySelector('[data-open-sources]')?.addEventListener('click', () => ctx.openSources());
  return () => {};
}

// ---------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------
export function renderPaths(root, ctx) {
  const state = store.getState();
  root.innerHTML = `
    <div class="page paths-page">
      <header class="page-head">
        <div>
          <div class="eyebrow">POLYMATHS · GUIDED CONSTELLATIONS</div>
          <h1>Follow a thread <em>across worlds.</em></h1>
          <p>A polymath connects what specialists keep apart. Each constellation strings lessons from different disciplines into one story — follow it in order, or hop anywhere along the chain.</p>
        </div>
        <div class="page-head-stats"><div><strong>${PATHS.length}</strong><span>constellations</span></div><div><strong>${PATHS.reduce((n, p) => n + p.lessons.length, 0)}</strong><span>linked steps</span></div></div>
      </header>
      <div class="paths-list">
        ${PATHS.map((p) => {
          const done = p.lessons.filter((id) => state.lessons[id]?.completed).length;
          const pct = Math.round((done / p.lessons.length) * 100);
          const nextId = p.lessons.find((id) => !state.lessons[id]?.completed) || p.lessons[0];
          const nextL = LESSON_BY_ID[nextId];
          return `<article class="path-card" style="--pc:${p.color};">
            <div class="path-card-head">
              <div><div class="eyebrow">${esc(p.eyebrow)}</div><h2>${esc(p.title)}</h2><p>${esc(p.blurb)}</p></div>
              <div class="path-progress-box"><div class="mini-progress big"><i style="width:${pct}%"></i></div><span>${done}/${p.lessons.length} explored · ${pct}%</span></div>
            </div>
            <div class="path-chain">
              ${p.lessons.map((id, i) => {
                const l = LESSON_BY_ID[id]; const w = WORLD_BY_ID[l.world]; const dn = state.lessons[id]?.completed; const isNext = id === nextId;
                const st = lessonState(l);
                return `${i ? `<span class="chain-link ${dn ? 'is-done' : ''}"></span>` : ''}
                  <button class="chain-node ${dn ? 'is-done' : ''} ${isNext ? 'is-next' : ''}" data-go="#/lesson/${id}" style="--nc:${w.accent};" title="Open ${esc(l.title)}">
                    <span class="chain-dot">${dn ? icon('check', 14) : String(i + 1).padStart(2, '0')}</span>
                    <span class="chain-world">${w.glyph} ${esc(w.name)}</span>
                    <strong>${esc(l.title)}</strong>
                    <small>${esc(st.label)}</small>
                  </button>`;
              }).join('')}
            </div>
            <div class="path-card-foot">
              <span class="outcome-line">${icon('target', 15)}<span>${esc(p.outcome)}</span></span>
              <button class="btn btn-primary" data-go="#/lesson/${nextId}">${done ? 'Continue path' : 'Start path'} · ${esc(nextL.title)} ${icon('arrow', 15)}</button>
            </div>
          </article>`;
        }).join('')}
      </div>
      ${footerHTML()}
    </div>`;
  root.querySelectorAll('[data-go]').forEach((b) => b.addEventListener('click', () => ctx.navigate(b.dataset.go)));
  root.querySelector('[data-open-sources]')?.addEventListener('click', () => ctx.openSources());
  return () => {};
}

// ---------------------------------------------------------------------------
// Atlas
// ---------------------------------------------------------------------------
export function renderAtlas(root, ctx) {
  const state = store.getState();
  let filter = 'all';
  const render = () => {
    const concepts = ALL_CONCEPTS.filter((c) => filter === 'all' || c.world === filter);
    const collected = ALL_CONCEPTS.filter((c) => state.lessons[c.lessonId]?.completed).length;
    root.innerHTML = `
      <div class="page atlas-page">
        <header class="page-head">
          <div>
            <div class="eyebrow">THE ATLAS</div>
            <h1>Big ideas, <em>connected.</em></h1>
            <p>Every exploration leaves behind a portable idea — a formula, a picture, a way of seeing. Collect them as you travel; use them as anchors for everything else.</p>
          </div>
          <div class="page-head-stats"><div><strong>${collected}/${ALL_CONCEPTS.length}</strong><span>ideas collected</span></div></div>
        </header>
        <div class="filter-row" role="group" aria-label="Filter concepts by world">
          <button class="filter-chip ${filter === 'all' ? 'is-active' : ''}" data-f="all">All worlds</button>
          ${WORLDS.map((w) => `<button class="filter-chip ${filter === w.id ? 'is-active' : ''}" data-f="${w.id}" style="--fc:${w.accent};">${w.glyph} ${esc(w.name)}</button>`).join('')}
        </div>
        <div class="atlas-grid">
          ${concepts.map((c) => {
            const w = WORLD_BY_ID[c.world]; const got = Boolean(state.lessons[c.lessonId]?.completed);
            return `<button class="atlas-card ${got ? 'is-collected' : ''}" data-go="#/lesson/${c.lessonId}" style="--accent:${w.accent};">
              <div class="atlas-top"><span class="atlas-glyph">${w.glyph}</span><span class="atlas-world">${esc(w.name)}</span><span class="atlas-status">${got ? `${icon('check', 12)} collected` : 'to discover'}</span></div>
              <h3>${esc(c.label)}</h3>
              <div class="atlas-formula">${renderFormula(c.formula)}</div>
              <p>${esc(c.text)}</p>
              <div class="atlas-foot">${icon('book', 13)} ${esc(LESSON_BY_ID[c.lessonId].title)}</div>
            </button>`;
          }).join('')}
        </div>
        ${footerHTML()}
      </div>`;
    root.querySelectorAll('[data-f]').forEach((b) => b.addEventListener('click', () => { filter = b.dataset.f; render(); }));
    root.querySelectorAll('[data-go]').forEach((b) => b.addEventListener('click', () => ctx.navigate(b.dataset.go)));
    root.querySelector('[data-open-sources]')?.addEventListener('click', () => ctx.openSources());
  };
  render();
  return () => {};
}

// ---------------------------------------------------------------------------
// Field notes + sources
// ---------------------------------------------------------------------------
export function renderNotes(root, ctx) {
  const state = store.getState();
  const collected = ALL_CONCEPTS.filter((c) => state.lessons[c.lessonId]?.completed);
  const render = () => {
    const st = store.getState();
    const got = ALL_CONCEPTS.filter((c) => st.lessons[c.lessonId]?.completed);
    root.innerHTML = `
      <div class="page notes-page">
        <header class="page-head">
          <div>
            <div class="eyebrow">FIELD NOTES · OFFLINE & PRIVATE</div>
            <h1>Your commonplace book of <em>big ideas.</em></h1>
            <p>Complete an exploration and its takeaway lands here: formula, intuition, and the one line worth remembering. Everything is stored locally in your browser.</p>
          </div>
          <div class="page-head-stats"><div><strong>${got.length}/${ALL_CONCEPTS.length}</strong><span>ideas collected</span></div><div><strong>${LESSON_IDS.filter((id) => st.lessons[id]?.completed).length}/${LESSONS.length}</strong><span>explorations</span></div><div><strong>${st.xp}</strong><span>total XP</span></div></div>
        </header>
        ${got.length ? `<div class="notes-grid">
          ${got.map((c) => {
            const w = WORLD_BY_ID[c.world];
            return `<article class="note-entry" style="--accent:${w.accent};">
              <div class="note-entry-head"><span>${w.glyph} ${esc(w.name)}</span><small>${new Date(st.lessons[c.lessonId]?.completedAt || Date.now()).toLocaleDateString('en-US', { month: 'short', day: 'numeric' })}</small></div>
              <h3>${esc(c.label)}</h3>
              <div class="note-entry-formula">${renderFormula(c.formula)}</div>
              <p>${esc(c.text)}</p>
              ${c.remember ? `<div class="note-entry-remember">${esc(c.remember)}</div>` : ''}
              <button class="quiet-link" data-go="#/lesson/${c.lessonId}">Revisit ${esc(LESSON_BY_ID[c.lessonId].title)} ${icon('arrow', 13)}</button>
            </article>`;
          }).join('')}
        </div>` : `<div class="empty-state panel"><div class="empty-glyph">${icon('book', 28)}</div><h2>Your notebook is waiting</h2><p>Finish any exploration and its big idea will appear here automatically.</p><button class="btn btn-primary" data-go="#/explore">Choose a world ${icon('arrow', 15)}</button></div>`}

        <section class="sources-section">
          <div class="section-heading"><div><div class="eyebrow">PROVENANCE & SOURCES</div><h2>Where the data and ideas come from</h2></div></div>
          ${SOURCES.map((g) => `<div class="source-group">
            <h3>${esc(g.group)}</h3>
            <div class="source-list">
              ${g.items.map((it) => `<div class="source-row">
                ${it.url.startsWith('http') ? `<a href="${esc(it.url)}" target="_blank" rel="noopener">${esc(it.title)} ${icon('external', 13)}</a>` : `<strong>${esc(it.title)}</strong>`}
                <p>${esc(it.note)}</p>
              </div>`).join('')}
            </div>
          </div>`).join('')}
        </section>

        <section class="how-built">
          <div class="panel">
            <div class="eyebrow">LEARNING DESIGN</div>
            <div class="how-grid">
              ${LEARNING_NOTES.map((n) => `<div><strong>${esc(n.label)}</strong><p>${esc(n.text)}</p></div>`).join('')}
            </div>
          </div>
          <div class="panel">
            <div class="eyebrow">ABOUT THIS BUILD</div>
            <p class="muted">Polymath is an original, zero-build browser studio: plain ES modules, hand-drawn canvas and SVG instruments, self-hosted fonts and a compact local progress store. No account, no tracking, no network calls at runtime — datasets are bundled from public sources above.</p>
            <div class="notes-actions">
              <button class="btn btn-ghost btn-sm" id="export-progress">${icon('copy', 14)} Copy progress JSON</button>
              <button class="btn btn-ghost btn-sm" id="reset-progress">${icon('reset', 14)} Reset local progress</button>
            </div>
          </div>
        </section>
        ${footerHTML()}
      </div>`;
    root.querySelectorAll('[data-go]').forEach((b) => b.addEventListener('click', () => ctx.navigate(b.dataset.go)));
    root.querySelector('[data-open-sources]')?.addEventListener('click', () => ctx.openSources());
    root.querySelector('#export-progress')?.addEventListener('click', () => {
      const json = JSON.stringify(store.exportState(), null, 2);
      navigator.clipboard?.writeText(json).then(() => toast('Progress JSON copied', 'success'), () => toast('Clipboard unavailable', 'info'));
    });
    root.querySelector('#reset-progress')?.addEventListener('click', () => {
      openModal({
        eyebrow: 'RESET LOCAL PROGRESS',
        title: 'Start with a blank notebook?',
        html: `<p class="modal-copy">This clears your XP, streak, completed steps, daily sparks and collected big ideas from this browser. It cannot be undone.</p>
          <div class="modal-actions"><button class="btn btn-ghost" data-close-modal>Keep progress</button><button class="btn btn-primary" id="confirm-reset">Reset everything</button></div>`,
        onMount: (modal) => {
          modal.querySelector('[data-close-modal]')?.addEventListener('click', closeModal);
          modal.querySelector('#confirm-reset')?.addEventListener('click', () => {
            store.resetAll(); closeModal(); toast('Progress reset', 'info'); render(); ctx.refreshHeader?.();
          });
        },
      });
    });
  };
  render();
  return () => {};
}

export function openSourcesModal(ctx) {
  const hero = SOURCES[0].items.slice(0, 3).map((s) => `<li><strong>${esc(s.title)}</strong><span>${esc(s.note.slice(0, 120))}…</span></li>`).join('');
  openModal({
    eyebrow: 'ABOUT POLYMATH',
    title: 'A small studio for big connections',
    html: `
      <p class="modal-copy">Polymath is an interactive STEM immersion built around one loop: <strong>predict → manipulate → notice → explain</strong>. Every world runs live in your browser; progress saves locally.</p>
      <div class="eyebrow">REAL DATA EMBEDDED</div>
      <ul class="modal-list">${hero}</ul>
      <div class="eyebrow">LEARNING DESIGN</div>
      <div class="modal-pills">${LEARNING_NOTES.map((n) => `<span>${esc(n.label)}</span>`).join('')}</div>
      <p class="modal-copy muted">Inspired by the active, visual spirit of Brilliant.org and PhET simulations. All lessons, simulations, writing and visual design here are original; no third-party content is reproduced. Fonts reused from the Lattice project (SIL OFL); TeX renderer adapted from Lattice.</p>
      <div class="modal-actions">
        <button class="btn btn-primary" id="modal-go-notes">Read field notes & full sources ${icon('arrow', 15)}</button>
        <button class="btn btn-ghost" data-close-modal>Close</button>
      </div>`,
    wide: true,
    onMount: (modal) => {
      modal.querySelector('[data-close-modal]')?.addEventListener('click', closeModal);
      modal.querySelector('#modal-go-notes')?.addEventListener('click', () => { closeModal(); ctx.navigate('#/notes'); });
    },
  });
}
