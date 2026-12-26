/**
 * Calculus — one complete procedural practice course.
 *
 * Seven units: lesson (big ideas, worked example, pitfalls, formula sheet,
 * animated explanations from the aux pack) → adaptive procedural practice →
 * timed unit test (fresh seed every retake, 70% to pass) → comprehensive
 * timed final. Progress, weak subtopics and test bests persist locally.
 */
import { icon } from '../icons.js';
import { esc } from '../ui.js';
import { renderMathText, renderInlineMathText } from '../math/tex.js';
import { CALC_UNITS, CALC_FINAL } from '../quiz/calculus.js';
import { generateQuestions, getTopicGenerators, generateQuestionById, getCuratedProblem } from '../quiz/banks.js';
import { mountInlineCheck } from '../quiz/inline.js';
import { LESSON_CHECK_IDS } from '../quiz/inline_checks.js';
import { createRng } from '../quiz/core.js';
import { QuizRunner } from '../quiz/runner.js';
import {
  getUnitStats, unitMastery, courseCompletion, recordPractice, recordUnitTest,
  recordFinalExam, getDeepLessonState, openDeepLesson, setDeepLessonComplete,
  toggleDeepLessonComplete, deepLessonProgress,
} from '../quiz/course-store.js';
import { mountAnimation } from '../animations/index.js';
import { CALCULUS_COURSE } from '../quiz/calc_course.js';
import { EXTRA_LESSONS } from '../quiz/extra_lessons.js';

const UNIT_IDS = CALC_UNITS.map((u) => u.id);
const UNIT_BY_ID = Object.fromEntries(CALC_UNITS.map((u) => [u.id, u]));

const FALLBACK_ANIMATIONS = {
  limits: ['limit-approach'],
  derivatives: ['secant-to-tangent', 'chain-reaction'],
  applications: ['related-rates-ripple', 'derivative-walk'],
  integrals: ['riemann-sums', 'ftc-sweep'],
  techniques: ['chain-reaction', 'solid-revolution'],
  series: ['taylor-sine'],
  odes: ['slope-field'],
};
const UNIT_ANIMATIONS = Object.fromEntries(CALC_UNITS.map((u) => [
  u.id, (u.lesson.animations && u.lesson.animations.length ? u.lesson.animations : FALLBACK_ANIMATIONS[u.id]) || [],
]));
const TOTAL_ANIMATIONS = new Set(Object.values(UNIT_ANIMATIONS).flat()).size;
// Full deep-dive lessons (12 calculus + 6 cross-topic = 18 lessons) from the
// aux/newversion course pack, surfaced as a browsable lesson library.
const DEEP_CALC_LESSONS = CALCULUS_COURSE.lessons || [];
const DEEP_EXTRA_LESSONS = EXTRA_LESSONS.lessons || [];
const DEEP_LESSONS = [...DEEP_CALC_LESSONS, ...DEEP_EXTRA_LESSONS];
const DEEP_BY_ID = Object.fromEntries(DEEP_LESSONS.map((l) => [l.id, l]));
const DEEP_GROUPS = [
  { id: 'calc', title: CALCULUS_COURSE.title, subtitle: CALCULUS_COURSE.subtitle, modules: CALCULUS_COURSE.modules || [], lessons: DEEP_CALC_LESSONS, color: '#7A54E8' },
  { id: 'extra', title: EXTRA_LESSONS.title, subtitle: EXTRA_LESSONS.subtitle, modules: EXTRA_LESSONS.modules || [], lessons: DEEP_EXTRA_LESSONS, color: '#855CF8' },
];
const DEEP_UNIT_LINK = {
  'calc-limits': 'limits', 'calc-derivatives': 'derivatives', 'calc-rules': 'derivatives',
  'calc-applications': 'applications', 'calc-curve-analysis': 'applications',
  'calc-integrals': 'integrals', 'calc-ftc': 'integrals',
  'calc-techniques': 'techniques', 'calc-integration-apps': 'techniques',
  'calc-series': 'series', 'calc-diffeq': 'odes', 'calc-capstone': null,
};
const DEEP_LAB_LINK = {
  'nt-modular': 'numbertheory', 'complex-euler': 'complex', 'quaternion-rotation': 'quaternion',
  'geometry-pythagoras': 'geometry', 'graphs-euler': 'graphs', 'la-eigen': 'linearalgebra',
};
const DEEP_QUIZ_TOPIC = {
  'nt-modular': 'numbertheory', 'complex-euler': 'complex', 'quaternion-rotation': 'quaternion',
  'geometry-pythagoras': 'geometry', 'graphs-euler': 'graphs', 'la-eigen': 'linearalgebra',
  'calc-capstone': 'curated',
};
const DEEP_LABELS = { concept: 'CONCEPT', formula: 'FORMULA', procedure: 'PROCEDURE', insight: 'INSIGHT', caution: 'CAUTION', story: 'STORY' };

function unitGenerators(unitId) {
  return getTopicGenerators('calculus').filter((g) => !g.curated && g.unit === unitId);
}

const TOTAL_GENERATORS = CALC_UNITS.reduce((n, u) => n + unitGenerators(u.id).length, 0);

function prettyId(id) {
  return String(id).replace(/^aux-/, '').replace(/^(lim|deriv|app|int|series|ode)-/, '').replace(/-/g, ' ');
}

function cleanFormula(s) {
  return String(s ?? '').replace(/&nbsp;/g, ' ');
}

function formulaCardHTML(unit, title = 'FORMULA SHEET') {
  return `
    <div class="calc-formula-card">
      <div class="eyebrow">${esc(title)}</div>
      <div class="calc-formula-list">
        ${unit.lesson.formulas.map((f) => `<div class="calc-formula-line">${renderInlineMathText(cleanFormula(f))}</div>`).join('')}
      </div>
    </div>`;
}

function asideForUnit(unit) {
  const gens = unitGenerators(unit.id);
  const mastery = unitMastery(unit.id, gens.length);
  const weak = mastery.weak.slice(0, 4);
  return `
    ${formulaCardHTML(unit)}
    <div class="quiz-aside-card">
      <div class="eyebrow">PRACTICE FAMILIES · ${gens.length}</div>
      <details class="calc-gen-fold">
        <summary>What you'll practice</summary>
        <ul class="calc-gen-list">
          ${gens.map(({ id }) => `<li>${esc(prettyId(id))}</li>`).join('')}
        </ul>
      </details>
      ${weak.length ? `<div class="calc-weak-box"><span class="mini-label">WEAK SPOTS TO REVIEW</span>${weak.map((id) => `<span>${esc(prettyId(id))}</span>`).join('')}</div>` : ''}
      <div class="calc-aside-note">Every practice, test and final question is freshly generated from these ${gens.length} families.</div>
    </div>`;
}

function statPill(label, value, tone = '') {
  return `<span class="calc-pill ${tone}"><strong>${esc(String(value))}</strong><span>${esc(label)}</span></span>`;
}

export function mountCalculus(root, ctx) {
  root.dataset.ownKeys = 'true';
  const disposers = [];
  const addDisposer = (fn) => { if (typeof fn === 'function') disposers.push(fn); };
  const sub = ctx.params?.sub || null;
  const action = ctx.params?.action || null;

  // Route dispatch
  if (!sub) {
    renderHub();
  } else if (sub === 'final') {
    if (action === 'test') startFinal();
    else renderFinalOverview();
  } else if (sub === 'lessons') {
    if (action && DEEP_BY_ID[action]) renderDeepLesson(DEEP_BY_ID[action]);
    else renderDeepIndex();
  } else if (UNIT_BY_ID[sub]) {
    const unit = UNIT_BY_ID[sub];
    if (action === 'practice') startPractice(unit);
    else if (action === 'test') startTest(unit);
    else renderLesson(unit);
  } else {
    renderHub();
  }

  return () => {
    for (const fn of disposers) { try { fn(); } catch { /* ignore */ } }
  };

  // -------------------------------------------------------------------------
  // Hub
  // -------------------------------------------------------------------------
  function renderHub() {
    const completion = courseCompletion(UNIT_IDS, DEEP_LESSONS.map((l) => l.id));
    const deepProg = deepLessonProgress(DEEP_LESSONS.map((l) => l.id));
    const firstOpen = CALC_UNITS.find((u) => !unitMastery(u.id, unitGenerators(u.id).length).testPassed) || CALC_UNITS[0];
    const totalPractice = CALC_UNITS.reduce((a, u) => a + (getUnitStats(u.id).solved || 0), 0);
    root.innerHTML = `
      <div class="view calc-view calc-hub" style="--uc:#7A54E8">
        <header class="calc-hub-hero">
          <div class="calc-hub-copy">
            <div class="eyebrow"><span class="eyebrow-dot" style="background:#7A54E8"></span>FULL PRACTICE COURSE · 7 UNITS · ${TOTAL_GENERATORS} GENERATORS</div>
            <h1>Calculus, from limits<br>to <em>differential equations.</em></h1>
            <p>One complete course: read a tight lesson, play with an animated explanation, drill procedurally generated problems with mistake-specific feedback, prove each unit on a fresh 12-question test, then sit a timed final. Everything is saved in this browser.</p>
            <div class="hero-actions calc-hero-actions">
              <button type="button" class="btn btn-primary btn-lg" id="calc-continue">${icon('play', 16)} ${completion.unitsPassed > 0 ? 'Continue course' : 'Start Unit 1'} <span class="btn-meta">${esc(firstOpen.title)}</span></button>
              <button type="button" class="btn btn-ghost-light btn-lg" id="calc-deep-link">${icon('library', 16)} Deep-dive library <span class="btn-meta">${DEEP_LESSONS.length} lessons</span></button>
              <button type="button" class="btn btn-ghost-light btn-lg" id="calc-final-link">${icon('trophy', 16)} Final exam <span class="btn-meta">16 Q · 40 min</span></button>
            </div>
            <div class="calc-hub-stats">
              ${statPill('units tested', `${completion.unitsPassed}/${completion.totalUnits}`, completion.unitsPassed === completion.totalUnits ? 'is-good' : '')}
              ${statPill('first-try practice solves', totalPractice)}
              ${statPill('visual explanations', TOTAL_ANIMATIONS)}
              ${statPill('final best', completion.finalBestPct ? `${completion.finalBestPct}%` : '—', completion.finalPassed ? 'is-good' : '')}
            </div>
            ${completion.complete ? `<div class="calc-certificate">${icon('trophy', 18)}<div><strong>Calculus course complete</strong><span>All seven unit tests passed and the comprehensive final is cleared.</span></div></div>` : ''}
          </div>
          <div class="calc-hub-anim-card">
            <div class="calc-hub-anim-head"><span class="live-badge"><i></i>ANIMATED EXPLANATION</span><span>inside each lesson</span></div>
            <div id="calc-hero-anim"></div>
            <div class="calc-hub-anim-foot">${icon('spark', 14)} Ten interactive explanations are embedded inside the unit lessons — drag, play and read the live readouts.</div>
          </div>
        </header>

        <section class="calc-units-section">
          <div class="section-head">
            <div><div class="eyebrow">COURSE MAP</div><h2>Seven units. <em>One climb.</em></h2></div>
            <div class="section-note">Lesson → animated insight → practice → unit test → final</div>
          </div>
          <div class="calc-unit-grid">
            ${CALC_UNITS.map((unit) => {
              const gens = unitGenerators(unit.id);
              const mastery = unitMastery(unit.id, gens.length);
              const anims = UNIT_ANIMATIONS[unit.id] || [];
              const status = mastery.testPassed ? `Test passed${mastery.bestTestPct ? ` · ${mastery.bestTestPct}%` : ''}` : mastery.practiced ? `Practicing · ${mastery.solved} solved` : 'Not started';
              return `
                <article class="calc-unit-card ${mastery.testPassed ? 'is-passed' : ''}" style="--uc:${unit.color}" data-unit-card="${unit.id}">
                  <div class="calc-unit-top">
                    <span class="calc-unit-num">UNIT ${String(unit.n).padStart(2, '0')}</span>
                    <span class="calc-unit-ico">${icon(unit.icon, 20)}</span>
                    <span class="calc-unit-status ${mastery.testPassed ? 'is-good' : ''}">${mastery.testPassed ? icon('check', 12, 2.5) : ''}${esc(status)}</span>
                  </div>
                  <h3>${esc(unit.title)}</h3>
                  <p>${esc(unit.blurb)}</p>
                  <div class="calc-unit-meta">
                    <span>${icon('shuffle', 12)} ${gens.length} generators</span>
                    <span>${icon('play', 12)} ${anims.length} animation${anims.length === 1 ? '' : 's'}</span>
                    <span>${icon('function', 12)} ${unit.lesson.formulas.length} formulas</span>
                  </div>
                  <div class="calc-unit-bar"><i style="width:${mastery.pct}%"></i></div>
                  <div class="calc-unit-foot">
                    <span class="calc-unit-pct">${mastery.testPassed ? 'Mastered' : `${mastery.pct}% mastery`}</span>
                    <div class="calc-unit-actions">
                      <button type="button" class="btn btn-ghost btn-sm" data-calc-action="practice" data-unit="${unit.id}">${icon('bolt', 13)} Practice</button>
                      <button type="button" class="btn btn-primary btn-sm" data-calc-action="lesson" data-unit="${unit.id}">Open lesson ${icon('arrowRight', 13)}</button>
                    </div>
                  </div>
                </article>`;
            }).join('')}
          </div>
        </section>

        <section class="calc-deep-strip">
          <div class="calc-deep-strip-copy">
            <div class="eyebrow">DEEP-DIVE LESSON LIBRARY · ${DEEP_LESSONS.length} LESSONS</div>
            <h2>Beyond the tight unit lessons</h2>
            <p>Go deeper with ${DEEP_CALC_LESSONS.length} full calculus lessons across limits, derivatives, applications, integration, series and differential equations, plus ${DEEP_EXTRA_LESSONS.length} cross-topic lessons in number theory, complex numbers, eigenvalues, quaternions, geometry and planar graphs. Each includes objectives, worked examples, common mistakes, a recap and linked animation where one exists.</p>
          </div>
          <div class="calc-deep-strip-side">
            <div class="calc-deep-strip-pills">
              ${DEEP_GROUPS.map((g) => `<span><strong>${g.lessons.length}</strong> ${esc(g.id === 'calc' ? 'calculus deep dives' : 'beyond-calculus lessons')}</span>`).join('')}
              <span><strong>${new Set(DEEP_LESSONS.map((l) => l.animation?.id).filter(Boolean)).size}</strong> linked animations</span>
              <span><strong>${deepProg.done}/${deepProg.total}</strong> completed</span>
            </div>
            <button type="button" class="btn btn-dark btn-lg" id="calc-deep-open">${deepProg.done > 0 ? 'Continue the lesson library' : 'Open the lesson library'} ${icon('arrowRight', 16)}</button>
          </div>
        </section>

        <section class="calc-final-card" style="--uc:#C0266D">
          <div class="calc-final-copy">
            <div class="eyebrow">CAPSTONE · TIMED FINAL</div>
            <h2>${esc(CALC_FINAL.title)}</h2>
            <p>${esc(CALC_FINAL.blurb)}</p>
            <ul class="calc-final-points">
              <li>${icon('check', 13, 2.4)} 16 procedural questions, two to three from every unit</li>
              <li>${icon('clock', 13, 2.4)} ${CALC_FINAL.minutes} minutes · fresh seed every attempt</li>
              <li>${icon('target', 13, 2.4)} 70% first-try to pass · full worked review afterwards</li>
            </ul>
          </div>
          <div class="calc-final-side">
            <div class="calc-final-score"><strong>${completion.finalBestPct ? `${completion.finalBestPct}%` : '—'}</strong><span>best final score</span></div>
            <div class="calc-final-status">${completion.finalPassed ? `${icon('circleCheck', 15)} Final passed` : 'Not yet passed'}</div>
            <button type="button" class="btn btn-primary btn-lg" data-calc-action="final">${icon('trophy', 16)} Open final ${icon('arrowRight', 15)}</button>
          </div>
        </section>

        <section class="calc-how">
          <div class="calc-how-card"><span>${icon('library', 18)}</span><h3>1 · Learn with visuals</h3><p>Each unit opens with a concise lesson, formulas, a worked example, pitfalls and interactive animated explanations you can scrub and play.</p></div>
          <div class="calc-how-card"><span>${icon('shuffle', 18)}</span><h3>2 · Drill procedurally</h3><p>Every practice task is generated fresh with its own hints, worked solution and named diagnosis when your value matches a classic slip.</p></div>
          <div class="calc-how-card"><span>${icon('target', 18)}</span><h3>3 · Prove it</h3><p>Unit tests use a new seed every retake. Pass at 70% first-try, then take the timed mixed final to complete the course.</p></div>
        </section>
      </div>`;

    root.querySelector('#calc-continue').addEventListener('click', () => ctx.navigate(`calculus/${firstOpen.id}`));
    root.querySelector('#calc-final-link').addEventListener('click', () => ctx.navigate('calculus/final'));
    root.querySelector('#calc-deep-link').addEventListener('click', () => ctx.navigate('calculus/lessons'));
    root.querySelector('#calc-deep-open').addEventListener('click', () => ctx.navigate('calculus/lessons'));
    root.querySelectorAll('[data-calc-action]').forEach((btn) => btn.addEventListener('click', (e) => {
      e.stopPropagation();
      const unitId = btn.dataset.unit;
      const act = btn.dataset.calcAction;
      if (act === 'lesson' && unitId) ctx.navigate(`calculus/${unitId}`);
      else if (act === 'practice' && unitId) ctx.navigate(`calculus/${unitId}/practice`);
      else if (act === 'final') ctx.navigate('calculus/final');
    }));
    root.querySelectorAll('[data-unit-card]').forEach((card) => card.addEventListener('click', (e) => {
      if (e.target.closest('button')) return;
      ctx.navigate(`calculus/${card.dataset.unitCard}`);
    }));

    const animHost = root.querySelector('#calc-hero-anim');
    if (animHost) {
      try {
        addDisposer(mountAnimation('secant-to-tangent', animHost, { compact: true }));
      } catch (err) {
        console.warn('Calculus hub animation failed', err);
        animHost.innerHTML = '<div class="calc-anim-fallback">Interactive animations load in the unit lessons.</div>';
      }
    }
  }

  // -------------------------------------------------------------------------
  // Lesson
  // -------------------------------------------------------------------------
  function renderLesson(unit) {
    const gens = unitGenerators(unit.id);
    const mastery = unitMastery(unit.id, gens.length);
    const animIds = UNIT_ANIMATIONS[unit.id] || [];
    const prev = CALC_UNITS.find((u) => u.n === unit.n - 1);
    const next = CALC_UNITS.find((u) => u.n === unit.n + 1);
    const lesson = unit.lesson;
    const weak = mastery.weak.slice(0, 4);

    root.innerHTML = `
      <div class="view calc-view calc-lesson" style="--uc:${unit.color}">
        <header class="calc-lesson-top">
          <button type="button" class="session-back" id="calc-back-course">${icon('arrowLeft', 17)}<span>Course</span></button>
          <div class="calc-lesson-id">
            <span class="calc-lesson-badge">UNIT ${String(unit.n).padStart(2, '0')}</span>
            <div>
              <div class="eyebrow">CALCULUS COURSE</div>
              <h1>${esc(unit.title)}</h1>
            </div>
          </div>
          <div class="calc-lesson-progress">
            <div class="calc-progress-top"><span>${mastery.testPassed ? `Test passed · best ${mastery.bestTestPct}%` : mastery.practiced ? `${mastery.solved} practice solves` : 'New unit'}</span><strong>${mastery.testPassed ? '100%' : `${mastery.pct}%`}</strong></div>
            <div class="calc-unit-bar"><i style="width:${mastery.pct}%"></i></div>
          </div>
        </header>

        <section class="calc-lesson-hero">
          <div>
            <div class="eyebrow" style="color:${unit.color}">UNIT ${unit.n} · ${gens.length} PRACTICE FAMILIES · ${animIds.length} ANIMATED INSIGHT${animIds.length === 1 ? '' : 'S'}</div>
            <p class="calc-lesson-lede">${esc(unit.blurb)}</p>
            <div class="calc-lesson-actions">
              <button type="button" class="btn btn-primary btn-lg" id="calc-practice-btn">${icon('bolt', 16)} Practice unit <span class="btn-meta">10 procedural tasks</span></button>
              <button type="button" class="btn btn-dark btn-lg" id="calc-test-btn">${icon('target', 16)} Unit test <span class="btn-meta">12 Q · 70% to pass</span></button>
            </div>
            ${weak.length ? `<div class="calc-weak-inline">${icon('bulb', 14)} Focus next: ${weak.map((id) => `<span>${esc(prettyId(id))}</span>`).join('')}</div>` : ''}
          </div>
          <div class="calc-lesson-hero-art" aria-hidden="true">
            <span class="calc-art-orb o1"></span><span class="calc-art-orb o2"></span>
            <div class="calc-art-formula">${renderInlineMathText(cleanFormula(lesson.formulas[0]))}</div>
          </div>
        </section>

        <div class="calc-lesson-layout">
          <main class="calc-lesson-main">
            <section class="calc-panel calc-intro-panel">
              <div class="eyebrow">THE BIG PICTURE</div>
              <h2>What this unit is really about</h2>
              <div class="calc-intro-body">${renderMathText(lesson.intro)}</div>
            </section>

            <section class="calc-panel">
              <div class="eyebrow">CORE IDEAS</div>
              <h2>Core ideas that unlock the unit</h2>
              <ol class="calc-ideas-list">
                ${lesson.bigIdeas.map((idea, i) => `<li><span class="calc-idea-n">${i + 1}</span><div>${renderInlineMathText(cleanFormula(idea))}</div></li>`).join('')}
              </ol>
            </section>

            <section class="calc-panel calc-example-panel">
              <div class="eyebrow">WORKED EXAMPLE</div>
              <h2>${esc(lesson.example.title)}</h2>
              <ol class="calc-example-steps">
                ${lesson.example.steps.map((step, i) => `<li><span class="calc-step-n">${i + 1}</span><div>${renderMathText(step)}</div></li>`).join('')}
              </ol>
            </section>

            <section class="calc-panel calc-anims-panel">
              <div class="eyebrow">SEE IT MOVE · INTERACTIVE ANIMATED EXPLANATIONS</div>
              <h2>${animIds.length === 1 ? 'Play with the idea' : 'Two ways to see the idea'}</h2>
              <div class="calc-anim-stack">
                ${animIds.map((id, i) => `<div class="calc-anim-slot" data-anim-slot="${i}"></div>`).join('')}
              </div>
            </section>

            ${(() => {
              const deepIds = (lesson.deepDiveLessons || []).filter((id) => DEEP_BY_ID[id]);
              if (!deepIds.length) return '';
              return `<section class="calc-panel calc-deepdive-panel">
                <div class="eyebrow">DEEP-DIVE LESSON LIBRARY</div>
                <h2>Go deeper on this unit</h2>
                <div class="calc-deepdive-grid">
                  ${deepIds.map((id) => {
                    const dl = DEEP_BY_ID[id];
                    return `<button type="button" class="calc-deepdive-card" data-calc-deep="${esc(id)}">
                      <span class="calc-deepdive-meta">${esc(String(dl.level || 'Core').toUpperCase())} · ${dl.minutes || 20} MIN${dl.animation?.id ? ' · ANIMATED' : ''}</span>
                      <strong>${esc(dl.title)}</strong>
                      <em>${esc(dl.subtitle || '')}</em>
                      <span class="calc-deepdive-go">Read the full lesson ${icon('arrowRight', 13)}</span>
                    </button>`;
                  }).join('')}
                </div>
              </section>`;
            })()}

            <section class="calc-panel calc-pitfalls-panel">
              <div class="eyebrow">PITFALLS TO AVOID</div>
              <h2>Where marks quietly disappear</h2>
              <div class="calc-pitfalls-grid">
                ${lesson.pitfalls.map((p) => `<div class="calc-pitfall">${icon('x', 13, 2.4)}<span>${renderInlineMathText(cleanFormula(p))}</span></div>`).join('')}
              </div>
            </section>

            <nav class="calc-lesson-nav">
              ${prev ? `<button type="button" class="btn btn-ghost" data-calc-go="${prev.id}">${icon('arrowLeft', 15)} Unit ${prev.n}: ${esc(prev.title)}</button>` : '<span></span>'}
              ${next ? `<button type="button" class="btn btn-ghost" data-calc-go="${next.id}">Unit ${next.n}: ${esc(next.title)} ${icon('arrowRight', 15)}</button>` : `<button type="button" class="btn btn-ghost" data-calc-go="final">Capstone final ${icon('arrowRight', 15)}</button>`}
            </nav>
          </main>

          <aside class="calc-lesson-side">
            ${formulaCardHTML(unit)}
            <div class="calc-side-card">
              <div class="eyebrow">PRACTICE FAMILIES · ${gens.length}</div>
              <p class="calc-aside-note">Every practice, test and final question is freshly generated from ${gens.length} family${gens.length === 1 ? '' : 'ies'} — numbers, points, functions and contexts change every run, with hints and slip diagnoses computed from that exact variant.</p>
              <details class="calc-gen-fold">
                <summary>What you'll practice</summary>
                <ul class="calc-gen-list">
                  ${gens.map(({ id }) => `<li>${esc(prettyId(id))}</li>`).join('')}
                </ul>
              </details>
            </div>
            <div class="calc-side-card calc-side-cta">
              <strong>Ready to test yourself?</strong>
              <span>The unit test draws fresh variants from all ${gens.length} families. 70% first-try passes the unit.</span>
              <button type="button" class="btn btn-primary" id="calc-side-test">${icon('target', 15)} Take the unit test</button>
            </div>
          </aside>
        </div>
      </div>`;

    root.querySelector('#calc-back-course').addEventListener('click', () => ctx.navigate('calculus'));
    root.querySelector('#calc-practice-btn').addEventListener('click', () => ctx.navigate(`calculus/${unit.id}/practice`));
    root.querySelector('#calc-test-btn').addEventListener('click', () => ctx.navigate(`calculus/${unit.id}/test`));
    root.querySelector('#calc-side-test').addEventListener('click', () => ctx.navigate(`calculus/${unit.id}/test`));
    root.querySelectorAll('[data-calc-go]').forEach((btn) => btn.addEventListener('click', () => {
      const dest = btn.dataset.calcGo;
      if (dest === 'final') ctx.navigate('calculus/final');
      else ctx.navigate(`calculus/${dest}`);
    }));
    root.querySelectorAll('[data-calc-deep]').forEach((btn) => btn.addEventListener('click', () => {
      ctx.navigate(`calculus/lessons/${btn.dataset.calcDeep}`);
    }));

    // Mount the aux animated explanations into their lesson slots.
    const slots = root.querySelectorAll('[data-anim-slot]');
    slots.forEach((slot, i) => {
      const id = animIds[i];
      if (!id) return;
      try {
        addDisposer(mountAnimation(id, slot));
      } catch (err) {
        console.warn('Animation failed to mount:', id, err);
        slot.innerHTML = `<div class="calc-anim-fallback">Interactive explanation unavailable: ${esc(id)}</div>`;
      }
    });
    window.scrollTo(0, 0);
  }

  // -------------------------------------------------------------------------
  // Deep-dive lesson library (12 calculus + 6 cross-topic full lessons)
  // -------------------------------------------------------------------------
  function lessonGroup(lesson) {
    return DEEP_CALC_LESSONS.includes(lesson) ? DEEP_GROUPS[0] : DEEP_GROUPS[1];
  }

  function lessonModule(group, lesson) {
    return (group.modules || []).find((m) => (m.lessons || []).includes(lesson.id))
      || (group.modules || []).find((m) => m.id === lesson.module)
      || { id: lesson.module || 'general', title: group.id === 'calc' ? 'Calculus' : 'Beyond calculus', lessons: [] };
  }

  function lessonCardHTML(lesson, accent = '#7A54E8') {
    const st = getDeepLessonState(lesson.id);
    return `<button type="button" class="calc-deep-card ${st.completed ? 'is-complete' : ''}" data-open-deep="${esc(lesson.id)}" style="--dc:${accent}">
      <div class="calc-deep-card-top">
        <span class="calc-deep-num">${String(lesson.order || 1).padStart(2, '0')}</span>
        <span class="calc-deep-chip">${esc(String(lesson.level || 'Core').toUpperCase())}</span>
        <span class="calc-deep-chip">${lesson.minutes || 20} min</span>
        ${lesson.animation?.id ? `<span class="calc-deep-chip is-anim">${icon('play', 10)} animation</span>` : ''}
        ${st.completed ? `<span class="calc-deep-done-chip">${icon('check', 10, 2.6)} done</span>` : ''}
      </div>
      <strong>${esc(lesson.title)}</strong>
      <em>${esc(lesson.subtitle || '')}</em>
      <span class="calc-deep-card-foot">${st.completed ? `${icon('check', 12, 2.4)} Completed · revisit` : `${icon('library', 12)} Open lesson`} ${icon('arrowRight', 13)}</span>
    </button>`;
  }

  function renderDeepIndex() {
    const calAnimCount = new Set(DEEP_LESSONS.map((l) => l.animation?.id).filter(Boolean)).size;
    const deepProg = deepLessonProgress(DEEP_LESSONS.map((l) => l.id));
    const firstIncomplete = DEEP_LESSONS.find((l) => !getDeepLessonState(l.id).completed) || DEEP_LESSONS[0];
    const lastOpened = DEEP_LESSONS
      .map((l) => ({ l, at: getDeepLessonState(l.id).lastOpened || '' }))
      .filter((x) => x.at)
      .sort((a, b) => b.at.localeCompare(a.at))[0]?.l;
    const continueLesson = firstIncomplete || lastOpened || DEEP_LESSONS[0];
    root.innerHTML = `
      <div class="view calc-view calc-deep-index" style="--uc:#7A54E8">
        <header class="calc-lesson-top">
          <button type="button" class="session-back" id="calc-deep-back">${icon('arrowLeft', 17)}<span>Course</span></button>
          <div class="calc-lesson-id">
            <span class="calc-lesson-badge">${DEEP_LESSONS.length} LESSONS</span>
            <div><div class="eyebrow">DEEP-DIVE LESSON LIBRARY</div><h1>Full lessons beyond the unit sheets</h1></div>
          </div>
        </header>

        <section class="calc-deep-hero">
          <div>
            <div class="eyebrow"><span class="eyebrow-dot"></span>${DEEP_LESSONS.length} FULL LESSONS · ${calAnimCount} LINKED ANIMATIONS</div>
            <h2>Read the story.<br><em>Then drill the idea.</em></h2>
            <p>${esc(CALCULUS_COURSE.subtitle || '')} ${esc(EXTRA_LESSONS.subtitle || '')}</p>
            <div class="calc-lesson-actions">
              <button type="button" class="btn btn-primary btn-lg" id="calc-deep-start">${icon('play', 16)} ${deepProg.done > 0 ? `Continue: ${esc(continueLesson.title)}` : `Start with ${esc(DEEP_LESSONS[0].title)}`}</button>
              <button type="button" class="btn btn-ghost btn-lg" id="calc-deep-hub">${icon('layers', 16)} Back to course map</button>
            </div>
            <div class="calc-deep-progress">
              <div class="calc-deep-progress-head"><span>${icon('check', 13, 2.4)} Deep-dive progress</span><strong>${deepProg.done} / ${deepProg.total} lessons complete · ${deepProg.pct}%</strong></div>
              <div class="calc-unit-bar"><i style="width:${deepProg.pct}%"></i></div>
            </div>
          </div>
          <div class="calc-deep-hero-stats">
            ${DEEP_GROUPS.map((g) => `<div><strong>${g.lessons.length}</strong><span>${esc(g.id === 'calc' ? 'calculus deep dives' : 'beyond-calculus lessons')}</span></div>`).join('')}
            <div><strong>${DEEP_LESSONS.reduce((n, l) => n + (l.sections?.length || 0), 0)}</strong><span>teaching sections</span></div>
            <div><strong>${DEEP_LESSONS.reduce((n, l) => n + (l.examples?.length || 0), 0)}</strong><span>worked examples</span></div>
          </div>
        </section>

        ${DEEP_GROUPS.map((group) => `
          <section class="calc-deep-group" style="--gc:${group.color}">
            <div class="calc-deep-group-head">
              <div>
                <div class="eyebrow">${group.id === 'calc' ? 'CALCULUS · 12 DEEP DIVES' : 'BEYOND CALCULUS · 6 CROSS-TOPIC LESSONS'}</div>
                <h2>${esc(group.title)}</h2>
                <p>${esc(group.subtitle || '')}</p>
              </div>
              <span class="calc-deep-group-count">${group.lessons.length} lessons</span>
            </div>
            ${(group.modules || []).map((mod) => {
              const modLessons = (mod.lessons || []).map((id) => group.lessons.find((l) => l.id === id)).filter(Boolean);
              if (!modLessons.length) return '';
              return `<div class="calc-deep-module">
                <div class="calc-deep-module-head"><span class="eyebrow">${esc(mod.title || mod.id)}</span>${mod.blurb ? `<span>${esc(mod.blurb)}</span>` : ''}</div>
                <div class="calc-deep-grid">${modLessons.map((l) => lessonCardHTML(l, group.color)).join('')}</div>
              </div>`;
            }).join('')}
          </section>`).join('')}
      </div>`;

    root.querySelector('#calc-deep-back').addEventListener('click', () => ctx.navigate('calculus'));
    root.querySelector('#calc-deep-hub').addEventListener('click', () => ctx.navigate('calculus'));
    root.querySelector('#calc-deep-start').addEventListener('click', () => ctx.navigate(`calculus/lessons/${continueLesson.id}`));
    root.querySelectorAll('[data-open-deep]').forEach((btn) => btn.addEventListener('click', () => ctx.navigate(`calculus/lessons/${btn.dataset.openDeep}`)));
    window.scrollTo(0, 0);
  }

  function renderDeepLesson(lesson) {
    openDeepLesson(lesson.id);
    const deepState = getDeepLessonState(lesson.id);
    const group = lessonGroup(lesson);
    const mod = lessonModule(group, lesson);
    const idx = DEEP_LESSONS.indexOf(lesson);
    const prevLesson = DEEP_LESSONS[idx - 1];
    const nextLesson = DEEP_LESSONS[idx + 1];
    const unitId = DEEP_UNIT_LINK[lesson.id] || null;
    const labId = DEEP_LAB_LINK[lesson.id] || null;
    const quizTopic = DEEP_QUIZ_TOPIC[lesson.id] || (group.id === 'calc' ? 'calculus' : 'mixed');
    const moduleLessons = (mod.lessons || []).map((id) => DEEP_BY_ID[id]).filter(Boolean);
    const anim = lesson.animation && lesson.animation.id ? lesson.animation : null;
    const practice = lesson.practice || {};
    const checkQuestions = (LESSON_CHECK_IDS[lesson.id] || [])
      .map((gid, i) => generateQuestionById(gid, `${lesson.id}:check:${i}`, 2))
      .filter(Boolean);
    const practiceNote = unitId
      ? `Practice these ideas in the ${UNIT_BY_ID[unitId]?.title || 'matching'} unit.`
      : labId
        ? `Explore interactively in the ${(DEEP_BY_ID[lesson.id] && lesson.title.split(':')[0]) || 'matching'} lab, or generate fresh Auto Quiz variants.`
        : 'Generate a fresh Auto Quiz set to put the ideas into practice.';

    root.innerHTML = `
      <div class="view calc-view calc-deep-lesson" style="--uc:${group.color}">
        <header class="calc-lesson-top">
          <button type="button" class="session-back" id="calc-deep-lesson-back">${icon('arrowLeft', 17)}<span>Lesson library</span></button>
          <div class="calc-lesson-id">
            <span class="calc-lesson-badge">${group.id === 'calc' ? `CALCULUS ${String(lesson.order || idx + 1).padStart(2, '0')}` : 'BEYOND CALCULUS'}</span>
            <div><div class="eyebrow">${esc(group.title.toUpperCase())} · ${String(idx + 1)} / ${DEEP_LESSONS.length}</div><h1>${esc(lesson.title)}</h1></div>
          </div>
          <div class="calc-lesson-progress">
            <div class="calc-progress-top"><span>${esc(mod.title || '')}</span><strong>${lesson.minutes || 20} min</strong></div>
            <div class="calc-unit-bar"><i style="width:${Math.round(((idx + 1) / DEEP_LESSONS.length) * 100)}%"></i></div>
          </div>
        </header>

        <section class="calc-deep-hero calc-deep-hero-lesson">
          <div>
            <div class="eyebrow"><span class="eyebrow-dot" style="background:${group.color}"></span>${esc(String(lesson.level || 'Core').toUpperCase())} · ${lesson.minutes || 20} MIN · ${esc(mod.title || '')}</div>
            <h2>${esc(lesson.title)}</h2>
            <p class="calc-deep-subtitle">${esc(lesson.subtitle || '')}</p>
            <div class="calc-deep-hook">${renderMathText(lesson.hook || '')}</div>
            <div class="calc-lesson-actions">
              ${unitId ? `<button type="button" class="btn btn-primary btn-lg" data-deep-action="unit-practice" data-unit="${esc(unitId)}">${icon('bolt', 16)} Practice this unit <span class="btn-meta">${esc(UNIT_BY_ID[unitId]?.title || '')}</span></button>` : ''}
              ${lesson.id === 'calc-capstone' ? `<button type="button" class="btn btn-primary btn-lg" id="deep-final-btn">${icon('trophy', 16)} Open the final exam</button>` : ''}
              ${labId ? `<button type="button" class="btn btn-primary btn-lg" data-deep-action="lab" data-lab="${esc(labId)}">${icon('orbit', 16)} Open the interactive lab</button>` : ''}
              <button type="button" class="btn btn-dark btn-lg" data-deep-action="quiz" data-topic="${esc(quizTopic)}">${icon('shuffle', 16)} Auto Quiz on this topic</button>
              <button type="button" class="btn btn-ghost-light btn-lg ${deepState.completed ? 'is-complete' : ''}" data-deep-complete>${deepState.completed ? `${icon('check', 16, 2.5)} Lesson complete — click to reopen` : `${icon('check', 16, 2.4)} Mark lesson complete`}</button>
            </div>
          </div>
          <div class="calc-deep-hero-side">
            <div class="calc-deep-hero-card">
              <span class="mini-label">LESSON AT A GLANCE</span>
              <strong>${esc(mod.title || 'Deep dive')}</strong>
              <small>${(lesson.sections || []).length} sections · ${(lesson.examples || []).length} worked examples · ${(lesson.objectives || []).length} objectives</small>
              ${anim ? `<span class="calc-deep-anim-tag">${icon('play', 12)} ${esc(anim.id)}</span>` : '<span class="calc-deep-anim-tag is-muted">text + worked examples</span>'}
              <span class="calc-deep-complete-status ${deepState.completed ? 'is-done' : ''}">${deepState.completed ? `${icon('circleCheck', 13)} Completed` : 'Not completed yet'}</span>
            </div>
          </div>
        </section>

        <div class="calc-lesson-layout">
          <main class="calc-lesson-main">
            ${anim ? `
            <section class="calc-panel calc-deep-anim-panel">
              <div class="eyebrow">ANIMATED EXPLANATION · INTERACTIVE</div>
              <h2>${esc(lesson.id === 'calc-capstone' ? 'See the whole course in motion' : 'See the idea move')}</h2>
              ${anim.note ? `<p class="calc-deep-anim-note">${renderInlineMathText(anim.note)}</p>` : ''}
              <div id="deep-anim-host"></div>
            </section>` : ''}

            <section class="calc-panel">
              <div class="eyebrow">OBJECTIVES</div>
              <h2>By the end of this lesson you can…</h2>
              <ul class="calc-deep-objectives">
                ${(lesson.objectives || []).map((o) => `<li>${icon('check', 13, 2.5)}<span>${renderInlineMathText(o)}</span></li>`).join('')}
              </ul>
            </section>

            ${(lesson.sections || []).map((sec) => `
              <section class="calc-panel calc-deep-section" data-kind="${esc(sec.kind || 'concept')}">
                <div class="calc-deep-section-top">
                  <span class="calc-deep-kind">${esc(DEEP_LABELS[sec.kind] || String(sec.kind || 'CONCEPT').toUpperCase())}</span>
                </div>
                <h2>${renderInlineMathText(sec.heading || '')}</h2>
                <div class="calc-deep-body">${renderMathText(sec.body || '')}</div>
                ${sec.bullets?.length ? `<ul class="calc-deep-bullets">${sec.bullets.map((b) => `<li>${renderInlineMathText(b)}</li>`).join('')}</ul>` : ''}
              </section>`).join('')}

            ${(lesson.examples || []).length ? `
            <section class="calc-panel calc-deep-examples">
              <div class="eyebrow">WORKED EXAMPLES</div>
              <h2>Step-by-step, with the reasoning visible</h2>
              <div class="calc-deep-example-list">
                ${(lesson.examples || []).map((ex, i) => `
                  <article class="calc-deep-example">
                    <div class="calc-deep-example-head"><span class="calc-step-n">${i + 1}</span><h3>${renderInlineMathText(ex.title || 'Example')}</h3></div>
                    <div class="calc-deep-problem">${renderMathText(ex.problem || '')}</div>
                    <ol class="calc-deep-steps">${(ex.steps || []).map((st) => `<li>${renderInlineMathText(st)}</li>`).join('')}</ol>
                    ${ex.answer ? `<div class="calc-deep-answer"><span class="mini-label">ANSWER</span><strong>${renderInlineMathText(ex.answer)}</strong></div>` : ''}
                    ${ex.takeaway ? `<div class="calc-deep-takeaway">${icon('bulb', 14)}<span>${renderInlineMathText(ex.takeaway)}</span></div>` : ''}
                  </article>`).join('')}
              </div>
            </section>` : ''}

            ${checkQuestions.length ? `
            <section class="calc-panel calc-inline-panel">
              <div class="eyebrow">QUICK CHECK · TRY IT BEFORE MOVING ON</div>
              <h2>Prove the idea to yourself</h2>
              <p class="calc-deep-anim-note">Two fresh procedural questions generated for this lesson. Solve both to mark the lesson complete automatically — hints, slip diagnosis and the worked answer are here when you need them.</p>
              <div id="deep-check-host"></div>
            </section>` : ''}

            ${(lesson.commonMistakes || []).length ? `
            <section class="calc-panel calc-deep-mistakes">
              <div class="eyebrow">COMMON MISTAKES &amp; EXACT FIXES</div>
              <h2>Where marks quietly disappear</h2>
              <div class="calc-pitfalls-grid">
                ${(lesson.commonMistakes || []).map((m) => `
                  <div class="calc-deep-mistake">
                    <div class="calc-deep-mistake-head">${icon('x', 13, 2.4)}<strong>${renderInlineMathText(m.mistake || '')}</strong></div>
                    <p><span class="mini-label">WHY IT HAPPENS</span>${renderInlineMathText(m.why || '')}</p>
                    <p class="calc-deep-fix"><span class="mini-label">THE FIX</span>${renderInlineMathText(m.fix || '')}</p>
                  </div>`).join('')}
              </div>
            </section>` : ''}

            ${(lesson.recap || []).length ? `
            <section class="calc-panel calc-deep-recap">
              <div class="eyebrow">RECAP</div>
              <h2>Take these five ideas with you</h2>
              <ul class="calc-deep-recap-list">${(lesson.recap || []).map((r) => `<li>${renderInlineMathText(r)}</li>`).join('')}</ul>
            </section>` : ''}

            <section class="calc-panel calc-deep-practice-panel">
              <div class="eyebrow">PRACTICE THIS LESSON</div>
              <h2>Turn the reading into reflex</h2>
              <p class="calc-deep-practice-note">${esc(practiceNote)}${practice.mastery ? ` <em>Target:</em> ${renderInlineMathText(practice.mastery)}` : ''}</p>
              ${(practice.generators || []).length ? `<details class="calc-gen-fold calc-deep-gen-fold"><summary>${icon('shuffle', 13)} ${practice.generators.length} fresh procedural famil${practice.generators.length === 1 ? 'y' : 'ies'} for this lesson</summary><div class="calc-gen-list calc-deep-practice-gens">${practice.generators.map((g) => `<span>${esc(String(g).replace(/-/g, ' '))}</span>`).join('')}</div></details>` : ''}
              ${(practice.interesting || []).length ? `<div class="calc-deep-interesting"><span class="mini-label">CURATED INTERESTING PROBLEMS</span><div class="calc-deep-interesting-links">${practice.interesting.map((p) => `<a href="#/practice/quiz?problem=curated-${esc(p)}">${icon('star', 11)} ${esc(getCuratedProblem(p)?.title || String(p).replace(/-/g, ' '))}</a>`).join('')}</div></div>` : ''}
              <div class="calc-deep-practice-actions">
                ${unitId ? `<button type="button" class="btn btn-primary" data-deep-action="unit-practice" data-unit="${esc(unitId)}">${icon('bolt', 15)} Practice ${esc(UNIT_BY_ID[unitId]?.title || '')}</button>` : ''}
                ${labId ? `<button type="button" class="btn btn-primary" data-deep-action="lab" data-lab="${esc(labId)}">${icon('orbit', 15)} Open the lab</button>` : ''}
                <button type="button" class="btn btn-dark" data-deep-action="quiz" data-topic="${esc(quizTopic)}">${icon('shuffle', 15)} Generate an Auto Quiz</button>
                ${unitId ? `<button type="button" class="btn btn-ghost" data-deep-action="unit" data-unit="${esc(unitId)}">${icon('layers', 15)} Unit lesson sheet</button>` : ''}
              </div>
            </section>

            ${(lesson.furtherReading || []).length || (lesson.tools || []).length ? `
            <section class="calc-panel calc-deep-more">
              <div class="calc-deep-more-grid">
                ${(lesson.furtherReading || []).length ? `<div><div class="eyebrow">FURTHER READING</div><ul class="calc-deep-reading">${lesson.furtherReading.map((r) => typeof r === 'string' ? `<li>${esc(r)}</li>` : `<li><strong>${esc(r.label || '')}</strong>${r.note ? `<span>${esc(r.note)}</span>` : ''}</li>`).join('')}</ul></div>` : ''}
                ${(lesson.tools || []).length ? `<div><div class="eyebrow">TOOLS IN LATTICE</div><div class="calc-deep-tools">${lesson.tools.map((t) => `<a class="calc-deep-tool" href="${esc(t.href || '#/practice')}">${icon('arrowUpRight', 13)}<span><strong>${esc(t.label || '')}</strong>${t.note ? `<small>${esc(t.note)}</small>` : ''}</span></a>`).join('')}</div></div>` : ''}
              </div>
            </section>` : ''}

            <nav class="calc-lesson-nav">
              ${prevLesson ? `<button type="button" class="btn btn-ghost" data-deep-nav="${esc(prevLesson.id)}">${icon('arrowLeft', 15)} ${esc(prevLesson.title)}</button>` : '<span></span>'}
              ${nextLesson ? `<button type="button" class="btn btn-ghost" data-deep-nav="${esc(nextLesson.id)}">${esc(nextLesson.title)} ${icon('arrowRight', 15)}</button>` : `<button type="button" class="btn btn-ghost" id="deep-finish-library">Back to lesson library ${icon('arrowRight', 15)}</button>`}
            </nav>
          </main>

          <aside class="calc-lesson-side">
            <div class="calc-side-card">
              <div class="eyebrow">${esc(mod.title || 'MODULE')}</div>
              <p class="calc-aside-note">${esc(mod.blurb || '')}</p>
              <div class="calc-deep-module-list">
                ${moduleLessons.map((l) => `<button type="button" class="calc-deep-module-item ${l.id === lesson.id ? 'is-current' : ''}" data-deep-nav="${esc(l.id)}"><span>${String(l.order || '').padStart(2, '0')}</span><strong>${esc(l.title)}</strong>${l.id === lesson.id ? icon('check', 12, 2.4) : ''}</button>`).join('')}
              </div>
            </div>
            ${unitId ? `<div class="calc-side-card calc-side-cta"><strong>${esc(UNIT_BY_ID[unitId]?.title || '')}</strong><span>This deep dive belongs to the ${UNIT_BY_ID[unitId]?.n || ''}${['1','2','3'].includes(String(UNIT_BY_ID[unitId]?.n)) ? ['st','nd','rd'][UNIT_BY_ID[unitId].n - 1] : 'th'} unit. Jump straight to its practice set, unit test or tight lesson sheet.</span><button type="button" class="btn btn-primary" data-deep-action="unit-practice" data-unit="${esc(unitId)}">${icon('bolt', 15)} Unit practice</button><button type="button" class="btn btn-ghost btn-sm" data-deep-action="unit" data-unit="${esc(unitId)}">Unit lesson sheet</button></div>` : ''}
            <div class="calc-side-card">
              <div class="eyebrow">ALL ${DEEP_LESSONS.length} DEEP DIVES</div>
              <p class="calc-aside-note">${group.id === 'calc' ? '12 full calculus lessons in 4 modules.' : '6 cross-topic lessons matched to interactive labs and animations.'} Hand-picked for depth, intuition and problem-solving.</p>
              <button type="button" class="btn btn-ghost btn-sm" id="deep-all-library">Open lesson library ${icon('arrowRight', 13)}</button>
            </div>
          </aside>
        </div>
      </div>`;

    root.querySelector('#calc-deep-lesson-back').addEventListener('click', () => ctx.navigate('calculus/lessons'));
    root.querySelector('#deep-all-library')?.addEventListener('click', () => ctx.navigate('calculus/lessons'));
    root.querySelector('#deep-finish-library')?.addEventListener('click', () => ctx.navigate('calculus/lessons'));
    root.querySelector('#deep-final-btn')?.addEventListener('click', () => ctx.navigate('calculus/final'));
    root.querySelectorAll('[data-deep-nav]').forEach((btn) => btn.addEventListener('click', () => ctx.navigate(`calculus/lessons/${btn.dataset.deepNav}`)));
    function setCompleteUI(completed) {
      root.querySelectorAll('[data-deep-complete]').forEach((b) => {
        b.classList.toggle('is-complete', completed);
        b.innerHTML = completed
          ? `${icon('check', 16, 2.5)} Lesson complete — click to reopen`
          : `${icon('check', 16, 2.4)} Mark lesson complete`;
      });
      const status = root.querySelector('.calc-deep-complete-status');
      if (status) {
        status.innerHTML = completed ? `${icon('circleCheck', 13)} Completed` : 'Not completed yet';
        status.classList.toggle('is-done', completed);
      }
      const prog = deepLessonProgress(DEEP_LESSONS.map((l) => l.id));
      const top = root.querySelector('.calc-progress-top');
      if (top) {
        const strong = top.querySelector('strong');
        if (strong) strong.textContent = `${prog.done}/${prog.total} done`;
      }
    }
    root.querySelectorAll('[data-deep-complete]').forEach((btn) => btn.addEventListener('click', () => {
      const next = toggleDeepLessonComplete(lesson.id);
      setCompleteUI(next.completed);
    }));
    if (checkQuestions.length) {
      const checkHost = root.querySelector('#deep-check-host');
      if (checkHost) {
        addDisposer(mountInlineCheck(checkHost, {
          questions: checkQuestions,
          accent: group.color,
          mode: `lesson-check:${lesson.id}`,
          label: 'QUICK CHECK',
          onAllDone: () => {
            setDeepLessonComplete(lesson.id, true);
            setCompleteUI(true);
          },
        }));
      }
    }
    root.querySelectorAll('[data-deep-action]').forEach((btn) => btn.addEventListener('click', () => {
      const act = btn.dataset.deepAction;
      if (act === 'unit-practice') ctx.navigate(`calculus/${btn.dataset.unit}/practice`);
      else if (act === 'unit') ctx.navigate(`calculus/${btn.dataset.unit}`);
      else if (act === 'lab') ctx.navigate(`labs/${btn.dataset.lab}`);
      else if (act === 'quiz') ctx.navigate('practice', { mode: 'quiz', topic: btn.dataset.topic || 'mixed' });
    }));

    if (anim) {
      const host = root.querySelector('#deep-anim-host');
      if (host) {
        try {
          addDisposer(mountAnimation(anim.id, host, { compact: false }));
        } catch (err) {
          console.warn('Deep-dive animation failed', anim.id, err);
          host.innerHTML = `<div class="calc-anim-fallback">Interactive explanation unavailable: ${esc(anim.id)}</div>`;
        }
      }
    }
    window.scrollTo(0, 0);
  }

  // -------------------------------------------------------------------------
  // Practice / test / final runners
  // -------------------------------------------------------------------------
  function buildUnitQuestions(unit, count, seed, mode) {
    const mastery = unitMastery(unit.id, unitGenerators(unit.id).length);
    const levelFor = (i, g, rng) => {
      if (mode === 'test') return i % 4 === 0 ? 3 : 2;
      if (mastery.testPassed) return rng.pick([2, 3, 3]);
      if (!mastery.practiced && i < 3) return 1;
      return rng.pick([1, 2, 2, 3]);
    };
    return generateQuestions({ topic: 'calculus', unit: unit.id, count, level: levelFor, seed });
  }

  function startPractice(unit) {
    const seed = `${unit.id}-practice-${Date.now().toString(36)}-${Math.floor(Math.random() * 0xffffff).toString(36)}`;
    const questions = buildUnitQuestions(unit, 10, seed, 'practice');
    const runner = new QuizRunner(root, {
      questions,
      meta: {
        mode: `course:${unit.id}`,
        title: `${unit.title} · Practice`,
        eyebrow: `CALCULUS · UNIT ${unit.n} · PROCEDURAL PRACTICE`,
        icon: unit.icon,
        color: unit.color,
      },
      asideHTML: asideForUnit(unit),
      backLabel: 'Unit lesson',
      onBack: () => ctx.navigate(`calculus/${unit.id}`),
      onRetry: () => ctx.navigate(`calculus/${unit.id}/practice`),
      retryLabel: 'New practice set · fresh parameters',
      onAnswer: (q, res) => {
        recordPractice(unit.id, q, { firstTry: res.firstTry, attempts: res.attempts });
      },
      onFinish: (result) => {
        const gens = unitGenerators(unit.id).length;
        const mastery = unitMastery(unit.id, gens);
        const weak = mastery.weak.slice(0, 4);
        return {
          headline: result.firstTryCount >= 8 ? 'Unit practice locked in.' : result.firstTryCount >= 5 ? 'Good reps — the patterns are forming.' : 'Slow reps now, fast tests later.',
          subline: `You solved ${result.firstTryCount} of ${result.total} first try in ${unit.title}. ${weak.length ? `Slips clustered around: ${weak.map(prettyId).join(', ')}. The next set will revisit those families.` : 'No weak family stood out — the unit test is the next step.'}`,
          extraHTML: `
            <div class="calc-result-banner">
              <div><span class="mini-label">UNIT MASTERY</span><strong>${mastery.testPassed ? '100%' : `${mastery.pct}%`}</strong></div>
              <div><span class="mini-label">BEST UNIT TEST</span><strong>${mastery.bestTestPct ? `${mastery.bestTestPct}%` : '—'}</strong></div>
              <div><span class="mini-label">PRACTICE SOLVES</span><strong>${mastery.solved}</strong></div>
            </div>`,
          actions: [
            { label: 'Take the unit test', icon: 'target', onClick: () => ctx.navigate(`calculus/${unit.id}/test`) },
            { label: 'Open unit lesson', icon: 'library', ghost: true, onClick: () => ctx.navigate(`calculus/${unit.id}`) },
          ],
        };
      },
    });
    addDisposer(() => runner.destroy());
    runner.start();
    window.scrollTo(0, 0);
  }

  function startTest(unit) {
    const seed = `${unit.id}-test-${Date.now().toString(36)}-${Math.floor(Math.random() * 0xffffff).toString(36)}`;
    const questions = buildUnitQuestions(unit, 12, seed, 'test');
    const runner = new QuizRunner(root, {
      questions,
      timerSeconds: 20 * 60,
      meta: {
        mode: `course-test:${unit.id}`,
        title: `${unit.title} · Unit Test`,
        eyebrow: `CALCULUS · UNIT ${unit.n} · TIMED TEST · 12 Q · 70% TO PASS`,
        icon: 'target',
        color: unit.color,
      },
      asideHTML: asideForUnit(unit),
      backLabel: 'Unit lesson',
      onBack: () => ctx.navigate(`calculus/${unit.id}`),
      onRetry: () => ctx.navigate(`calculus/${unit.id}/test`),
      retryLabel: 'Fresh unit test · new seed',
      onAnswer: () => {},
      onFinish: (result) => {
        const saved = recordUnitTest(unit.id, result);
        const mastery = unitMastery(unit.id, unitGenerators(unit.id).length);
        const weak = mastery.weak.slice(0, 4);
        return {
          headline: saved.passed ? `Unit test passed — ${saved.pct}% first-try` : `Not passed yet — ${saved.pct}% first-try`,
          subline: saved.passed
            ? `You cleared the 70% bar${saved.pct >= 90 ? ' with room to spare' : ''}. Every retake generates a fresh 12-question paper, so the pass reflects the ideas rather than memorized numbers.`
            : `The pass mark is 70% first-try; this attempt scored ${result.firstTryCount}/${result.total}. Read each named slip below, revisit the lesson animation, then retake with a fresh seed.`,
          extraHTML: `
            <div class="calc-result-banner ${saved.passed ? 'is-pass' : 'is-fail'}">
              <div><span class="mini-label">THIS ATTEMPT</span><strong>${saved.pct}%</strong></div>
              <div><span class="mini-label">BEST TEST</span><strong>${mastery.bestTestPct}%</strong></div>
              <div><span class="mini-label">PASS MARK</span><strong>70%</strong></div>
              <div><span class="mini-label">STATUS</span><strong>${saved.passed ? 'Passed' : 'Retake'}</strong></div>
            </div>
            ${weak.length ? `<div class="calc-review-weak">${icon('bulb', 15)} <strong>Revisit families:</strong> ${weak.map((id) => esc(prettyId(id))).join(' · ')}</div>` : ''}`,
          actions: [
            { label: 'Practice weak spots', icon: 'bolt', onClick: () => ctx.navigate(`calculus/${unit.id}/practice`) },
            { label: 'Open unit lesson', icon: 'library', ghost: true, onClick: () => ctx.navigate(`calculus/${unit.id}`) },
            ...(saved.passed ? [{ label: 'Final exam', icon: 'trophy', onClick: () => ctx.navigate('calculus/final') }] : []),
          ],
        };
      },
    });
    addDisposer(() => runner.destroy());
    runner.start();
    window.scrollTo(0, 0);
  }

  function renderFinalOverview() {
    const completion = courseCompletion(UNIT_IDS);
    root.innerHTML = `
      <div class="view calc-view calc-final-view" style="--uc:#C0266D">
        <header class="calc-lesson-top">
          <button type="button" class="session-back" id="calc-final-back">${icon('arrowLeft', 17)}<span>Course</span></button>
          <div class="calc-lesson-id">
            <span class="calc-lesson-badge">FINAL</span>
            <div><div class="eyebrow">CALCULUS COURSE · CAPSTONE</div><h1>${esc(CALC_FINAL.title)}</h1></div>
          </div>
          <div class="calc-lesson-progress"><div class="calc-progress-top"><span>Best score</span><strong>${completion.finalBestPct ? `${completion.finalBestPct}%` : '—'}</strong></div><div class="calc-unit-bar"><i style="width:${completion.finalBestPct}%"></i></div></div>
        </header>
        <section class="calc-final-overview">
          <div class="calc-final-overview-copy">
            <div class="eyebrow" style="color:#C0266D">${CALC_FINAL.minutes} MINUTES · 16 QUESTIONS · 70% TO PASS</div>
            <h2>One timed paper.<br><em>All seven units.</em></h2>
            <p>${esc(CALC_FINAL.blurb)} Two to three questions are drawn from each unit at mixed difficulty; every attempt uses a fresh seed so the numbers and functions change while the concepts stay the same. Your first-try score is the mark; hints keep tasks open and a second miss reveals the worked answer, but a question solved after a miss no longer counts as first-try.</p>
            <div class="calc-final-overview-actions">
              <button type="button" class="btn btn-primary btn-lg" id="calc-final-start">${icon('trophy', 17)} Start final exam <span class="btn-meta">${CALC_FINAL.minutes}:00 on the clock</span></button>
              <button type="button" class="btn btn-ghost" id="calc-final-practice">${icon('bolt', 15)} Practice a unit first</button>
            </div>
          </div>
          <div class="calc-final-checklist">
            <div class="eyebrow">UNIT READINESS</div>
            ${CALC_UNITS.map((unit) => {
              const m = unitMastery(unit.id, unitGenerators(unit.id).length);
              return `<button type="button" class="calc-check-row ${m.testPassed ? 'is-done' : ''}" data-final-unit="${unit.id}">
                <span class="calc-check-ico">${m.testPassed ? icon('check', 13, 2.6) : String(unit.n)}</span>
                <span class="calc-check-copy"><strong>${esc(unit.title)}</strong><small>${m.testPassed ? `Unit test passed · ${m.bestTestPct}%` : m.practiced ? `Practicing · ${m.bestTestPct ? `best test ${m.bestTestPct}%` : `${m.solved} solved`}` : 'Not started yet'}</small></span>
                ${icon('chevronRight', 15)}
              </button>`;
            }).join('')}
            <p class="calc-checklist-note">Unit tests are recommended preparation, not a hard lock — the final draws from all seven units regardless.</p>
          </div>
        </section>
      </div>`;
    root.querySelector('#calc-final-back').addEventListener('click', () => ctx.navigate('calculus'));
    root.querySelector('#calc-final-start').addEventListener('click', () => ctx.navigate('calculus/final/test'));
    root.querySelector('#calc-final-practice').addEventListener('click', () => {
      const open = CALC_UNITS.find((u) => !unitMastery(u.id, unitGenerators(u.id).length).testPassed) || CALC_UNITS[0];
      ctx.navigate(`calculus/${open.id}/practice`);
    });
    root.querySelectorAll('[data-final-unit]').forEach((btn) => btn.addEventListener('click', () => ctx.navigate(`calculus/${btn.dataset.finalUnit}`)));
    window.scrollTo(0, 0);
  }

  function buildFinalQuestions(seed) {
    const counts = { limits: 2, derivatives: 3, applications: 2, integrals: 2, techniques: 2, series: 2, odes: 3 };
    const all = [];
    for (const unit of CALC_UNITS) {
      const n = counts[unit.id] || 2;
      const part = generateQuestions({
        topic: 'calculus', unit: unit.id, count: n, seed: `${seed}:${unit.id}`,
        level: (i) => (i === 0 || i === n - 1 ? 2 : 3),
      });
      all.push(...part);
    }
    // Interleave units deterministically so the paper mixes domains.
    return createRng(`${seed}:final-order`).shuffle(all).map((q, i) => ({ ...q, id: `${q.generatorId}#final-${i}` }));
  }

  function startFinal() {
    const seed = `final-${Date.now().toString(36)}-${Math.floor(Math.random() * 0xffffff).toString(36)}`;
    const questions = buildFinalQuestions(seed);
    const runner = new QuizRunner(root, {
      questions,
      timerSeconds: CALC_FINAL.minutes * 60,
      meta: {
        mode: 'course-final',
        title: CALC_FINAL.title,
        eyebrow: `CALCULUS FINAL · ${CALC_FINAL.minutes} MIN · 16 Q · 70% TO PASS`,
        icon: 'trophy',
        color: '#C0266D',
      },
      backLabel: 'Final overview',
      onBack: () => ctx.navigate('calculus/final'),
      onRetry: () => ctx.navigate('calculus/final/test'),
      retryLabel: 'Retake final · fresh seed',
      onFinish: (result) => {
        const saved = recordFinalExam(result);
        const completion = courseCompletion(UNIT_IDS);
        const weakest = CALC_UNITS
          .map((unit) => ({ unit, m: unitMastery(unit.id, unitGenerators(unit.id).length) }))
          .sort((a, b) => a.m.pct - b.m.pct)[0];
        return {
          headline: saved.passed ? `Final passed — ${saved.pct}% first-try` : `Final not passed yet — ${saved.pct}%`,
          subline: saved.passed
            ? (completion.complete
              ? 'All seven unit tests are passed and the comprehensive final is cleared. The full calculus course is complete — keep the streak alive with mixed auto quizzes.'
              : 'You cleared the final. Finish any remaining unit tests to stamp the complete-course certificate on the hub.')
            : `The pass mark is 70% (at least 12 of 16 first-try). Your ${result.firstTryCount}/${result.total} shows the ideas that are still fragile; the topic breakdown and worked review below target them.`,
          extraHTML: `
            <div class="calc-result-banner ${saved.passed ? 'is-pass' : 'is-fail'}">
              <div><span class="mini-label">FINAL SCORE</span><strong>${saved.pct}%</strong></div>
              <div><span class="mini-label">BEST FINAL</span><strong>${completion.finalBestPct}%</strong></div>
              <div><span class="mini-label">PASS MARK</span><strong>70%</strong></div>
              <div><span class="mini-label">UNITS TESTED</span><strong>${completion.unitsPassed}/${completion.totalUnits}</strong></div>
            </div>
            ${completion.complete ? `<div class="calc-certificate is-inline">${icon('trophy', 18)}<div><strong>Course complete</strong><span>All unit tests + final passed.</span></div></div>` : ''}`,
          actions: [
            { label: 'Back to course hub', icon: 'library', onClick: () => ctx.navigate('calculus') },
            ...(weakest && weakest.m.pct < 100 ? [{ label: `Practice ${weakest.unit.title}`, icon: 'bolt', ghost: true, onClick: () => ctx.navigate(`calculus/${weakest.unit.id}/practice`) }] : []),
          ],
        };
      },
    });
    addDisposer(() => runner.destroy());
    runner.start();
    window.scrollTo(0, 0);
  }
}
