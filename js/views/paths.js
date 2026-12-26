/**
 * Guided learning paths — Brilliant-style sequences that connect lessons,
 * labs, trainers, Auto Quiz topics, blitzes, curated problems and exam papers.
 * Progress is inferred live from the existing stores.
 */
import { icon } from '../icons.js';
import { esc } from '../ui.js';
import { PATHS, PATH_BY_ID } from '../quiz/paths.js';
import { getState } from '../store.js';
import { getUnitStats, getCourseState, getDeepLessonState } from '../quiz/course-store.js';
import { getExamData } from '../arena-store.js';

const KIND_META = {
  deep: { label: 'Deep-dive lesson', icon: 'library' },
  'unit-test': { label: 'Unit test', icon: 'target' },
  final: { label: 'Final exam', icon: 'trophy' },
  lab: { label: 'Interactive lab', icon: 'orbit' },
  trainer: { label: 'Trainer', icon: 'sliders' },
  blitz: { label: 'Timed blitz', icon: 'clockFast' },
  quiz: { label: 'Auto Quiz', icon: 'shuffle' },
  exam: { label: 'Mock paper', icon: 'trophy' },
  problem: { label: 'Interesting problem', icon: 'star' },
};

export function stepDone(step) {
  const st = getState();
  switch (step.kind) {
    case 'deep': return Boolean(getDeepLessonState(step.id).completed);
    case 'unit-test': return Boolean(getUnitStats(step.id).testPassed);
    case 'final': return Boolean(getCourseState().final?.passed);
    case 'lab': return (st.modes?.[`lab:${step.id}`]?.solved || 0) > 0;
    case 'trainer': return (st.modes?.[step.id]?.solved || 0) > 0;
    case 'blitz': return (st.modes?.[`marathon:${step.id}`]?.solved || 0) > 0;
    case 'quiz': return (st.modes?.[`autoquiz:${step.id}`]?.solved || 0) > 0;
    case 'exam': return Boolean(getExamData().bests?.[step.id]);
    case 'problem': return (st.modes?.[`potd:${step.id}`]?.solved || 0) > 0;
    default: return false;
  }
}

export function pathProgressFor(path) {
  const done = path.steps.map((step) => stepDone(step));
  const doneCount = done.filter(Boolean).length;
  const nextIdx = done.findIndex((d) => !d);
  const next = nextIdx >= 0 ? path.steps[nextIdx] : null;
  return {
    done,
    doneCount,
    total: path.steps.length,
    pct: Math.round((doneCount / Math.max(1, path.steps.length)) * 100),
    next,
    nextIdx,
    complete: doneCount === path.steps.length,
  };
}

export function mountPaths(root, ctx) {
  root.dataset.ownKeys = 'true';
  const id = ctx.params?.action;
  if (id && PATH_BY_ID[id]) renderDetail(PATH_BY_ID[id]);
  else renderHub();
  window.scrollTo(0, 0);
  return () => {};

  function renderHub() {
    const totalSteps = PATHS.reduce((n, p) => n + p.steps.length, 0);
    const doneSteps = PATHS.reduce((n, p) => n + pathProgressFor(p).doneCount, 0);
    root.innerHTML = `
      <div class="view paths-view">
        <header class="paths-hero">
          <div class="paths-hero-copy">
            <div class="eyebrow"><span class="eyebrow-dot"></span>GUIDED LEARNING PATHS</div>
            <h1>One idea at a time.<br><em>Then connect everything.</em></h1>
            <p>Follow a path like a short course: watch the visual idea, manipulate it live, solve generated checks, then prove it under the clock. Every step launches an existing Lattice experience — lessons, labs, trainers, Auto Quiz, blitzes, mock papers and curated gems — and your progress updates automatically as you solve.</p>
            <div class="paths-hero-actions">
              <a class="btn btn-primary btn-lg" href="#/practice">${icon('arrowLeft', 16)} Back to Practice</a>
              <a class="btn btn-ghost-light btn-lg" href="#/learn-anywhere">${icon('spark', 16)} Surprise me</a>
            </div>
          </div>
          <div class="paths-hero-stats">
            <div><strong>${PATHS.length}</strong><span>guided paths</span></div>
            <div><strong>${totalSteps}</strong><span>connected steps</span></div>
            <div><strong>${doneSteps}/${totalSteps}</strong><span>steps complete</span></div>
          </div>
        </header>
        <div class="paths-grid">
          ${PATHS.map((p) => {
            const prog = pathProgressFor(p);
            return `<a class="path-card ${prog.complete ? 'is-complete' : ''}" href="#/practice/paths/${esc(p.id)}" style="--pc:${p.color}">
              <div class="path-card-top">
                <span class="path-card-ico">${icon(p.icon, 21)}</span>
                <span class="path-card-eyebrow">${esc(p.eyebrow)}</span>
                ${prog.complete ? `<span class="path-complete-badge">${icon('check', 11, 2.6)} Complete</span>` : ''}
              </div>
              <h2>${esc(p.title)}</h2>
              <p>${esc(p.blurb)}</p>
              <div class="path-card-progress">
                <div class="path-bar"><i style="width:${prog.pct}%"></i></div>
                <span>${prog.doneCount} / ${prog.total} steps · ${prog.pct}%</span>
              </div>
              <div class="path-card-next">${prog.next ? `${icon('arrowRight', 13)}<span>Next: ${esc(prog.next.title)}</span>` : `${icon('circleCheck', 13)}<span>All steps complete — revisit anytime</span>`}</div>
              <div class="path-card-foot">Open path ${icon('arrowUpRight', 14)}</div>
            </a>`;
          }).join('')}
        </div>
        <section class="paths-how">
          <div class="paths-how-card"><span>${icon('eye', 18)}</span><h3>See it first</h3><p>Each path starts with the visual or interactive idea — an animation, a lab workbench or a puzzle — before formulas pile up.</p></div>
          <div class="paths-how-card"><span>${icon('bolt', 18)}</span><h3>Solve immediately</h3><p>Quick checks, generated drills and curated problems follow each idea, with specific feedback for the slip you actually made.</p></div>
          <div class="paths-how-card"><span>${icon('trophy', 18)}</span><h3>Prove it under pressure</h3><p>End with a timed blitz, unit test, mock paper or curated gem so the concept is recalled, not recognised.</p></div>
        </section>
      </div>`;
    // "Surprise me" picks a random starting point on this page
    root.querySelector('.paths-hero-actions a[href="#/learn-anywhere"]')?.addEventListener('click', (e) => {
      e.preventDefault();
      const all = PATHS.flatMap((p) => p.steps.map((s) => ({ p, s })));
      const pick = all[Math.floor(Math.random() * all.length)];
      location.hash = pick.s.href.replace(/^#/, '');
    });
  }

  function renderDetail(path) {
    const prog = pathProgressFor(path);
    root.innerHTML = `
      <div class="view paths-detail" style="--pc:${path.color}">
        <header class="paths-top">
          <a class="session-back" href="#/practice/paths">${icon('arrowLeft', 17)}<span>All paths</span></a>
          <a class="session-back" href="#/practice">${icon('practice', 16)}<span>Practice</span></a>
        </header>
        <section class="path-hero">
          <div class="path-hero-main">
            <div class="eyebrow"><span class="eyebrow-dot" style="background:${path.color}"></span>${esc(path.eyebrow)}</div>
            <h1>${esc(path.title)}</h1>
            <p>${esc(path.blurb)}</p>
            <div class="path-outcome">${icon('target', 15)}<span><strong>Outcome:</strong> ${esc(path.outcome)}</span></div>
            <div class="path-hero-actions">
              ${prog.next ? `<a class="btn btn-primary btn-lg" href="${esc(prog.next.href)}">${icon('play', 16)} ${prog.doneCount > 0 ? 'Continue path' : 'Start path'} <span class="btn-meta">${esc(prog.next.title)}</span></a>` : `<a class="btn btn-primary btn-lg" href="${esc(path.steps[0].href)}">${icon('reset', 16)} Revisit first step</a>`}
              <a class="btn btn-ghost btn-lg" href="#/practice/paths">${icon('arrowLeft', 15)} All paths</a>
            </div>
          </div>
          <div class="path-hero-side">
            <div class="path-hero-ico">${icon(path.icon, 32)}</div>
            <div class="path-hero-stat"><strong>${prog.doneCount}/${prog.total}</strong><span>steps complete</span></div>
            <div class="path-bar"><i style="width:${prog.pct}%"></i></div>
            <span class="path-hero-pct">${prog.complete ? `${icon('trophy', 14)} Path complete` : `${prog.pct}% complete`}</span>
          </div>
        </section>

        <div class="path-detail-layout">
          <main class="path-steps">
            <div class="path-steps-head">
              <div class="eyebrow">THE PATH · ${path.steps.length} STEPS</div>
              <h2>${prog.complete ? 'You cleared every step' : prog.doneCount > 0 ? 'Pick up where you left off' : 'Follow the sequence'}</h2>
            </div>
            <ol class="path-step-list">
              ${path.steps.map((step, idx) => {
                const done = prog.done[idx];
                const isNext = idx === prog.nextIdx;
                const km = KIND_META[step.kind] || { label: step.kind, icon: 'spark' };
                return `<li class="path-step ${done ? 'is-done' : ''} ${isNext ? 'is-next' : ''}">
                  <span class="path-step-num">${done ? icon('check', 14, 2.7) : String(idx + 1).padStart(2, '0')}</span>
                  <div class="path-step-body">
                    <div class="path-step-meta">
                      <span class="path-step-kind">${icon(km.icon, 12)} ${esc(km.label)}</span>
                      ${done ? `<span class="path-step-status is-done">${icon('circleCheck', 12)} Done</span>` : isNext ? `<span class="path-step-status is-next">Up next</span>` : `<span class="path-step-status">Upcoming</span>`}
                    </div>
                    <h3>${esc(step.title)}</h3>
                    <p>${esc(step.desc || '')}</p>
                    <a class="btn ${isNext ? 'btn-primary' : done ? 'btn-ghost' : 'btn-dark'} btn-sm path-step-go" href="${esc(step.href)}">${done ? 'Revisit' : isNext ? 'Start this step' : 'Open'} ${icon('arrowRight', 13)}</a>
                  </div>
                </li>`;
              }).join('')}
            </ol>
          </main>
          <aside class="path-side">
            <div class="path-side-card">
              <div class="eyebrow">HOW THIS PATH WORKS</div>
              <p>Every step is an existing app experience, so nothing is duplicated. Progress is read from your real records: completed deep dives, passed unit tests, solved lab drills, Auto Quiz topics, blitzes, curated problems and exam bests.</p>
              <ul class="path-side-list">
                <li>${icon('eye', 13, 2.2)}<span><b>Watch / explore</b> a visual explanation or lab.</span></li>
                <li>${icon('bolt', 13, 2.2)}<span><b>Drill</b> with procedural feedback and slip diagnoses.</span></li>
                <li>${icon('target', 13, 2.2)}<span><b>Prove it</b> in a timed test, blitz, exam or curated gem.</span></li>
              </ul>
            </div>
            <div class="path-side-card">
              <div class="eyebrow">NEIGHBOURING PATHS</div>
              <div class="path-neighbors">
                ${PATHS.filter((p) => p.id !== path.id).slice(0, 4).map((p) => {
                  const pr = pathProgressFor(p);
                  return `<a href="#/practice/paths/${esc(p.id)}" style="--nc:${p.color}"><span>${icon(p.icon, 14)}</span><div><strong>${esc(p.title)}</strong><small>${pr.doneCount}/${pr.total} steps</small></div>${icon('chevronRight', 14)}</a>`;
                }).join('')}
              </div>
            </div>
          </aside>
        </div>
      </div>`;
  }
}
