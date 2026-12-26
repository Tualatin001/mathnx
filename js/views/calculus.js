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
import { CALC_UNITS, CALC_FINAL, CALC_GENERATORS } from '../quiz/calculus.js';
import { generateQuestions } from '../quiz/banks.js';
import { createRng } from '../quiz/core.js';
import { QuizRunner } from '../quiz/runner.js';
import {
  getUnitStats, unitMastery, courseCompletion, recordPractice, recordUnitTest,
  recordFinalExam,
} from '../quiz/course-store.js';
import { mountAnimation } from '../animations/index.js';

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
const TOTAL_GENERATORS = Object.values(CALC_GENERATORS).flat().length;

function unitGenerators(unitId) {
  return CALC_GENERATORS[unitId] || [];
}

function prettyId(id) {
  return String(id).replace(/^(lim|deriv|app|int|series|ode)-/, '').replace(/-/g, ' ');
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
      <div class="eyebrow">GENERATOR FAMILIES · ${gens.length}</div>
      <ul class="calc-gen-list">
        ${gens.map(({ id }) => `<li>${esc(prettyId(id))}</li>`).join('')}
      </ul>
      ${weak.length ? `<div class="calc-weak-box"><span class="mini-label">WEAK SPOTS TO REVIEW</span>${weak.map((id) => `<span>${esc(prettyId(id))}</span>`).join('')}</div>` : ''}
      <div class="calc-aside-note">Every practice, test and final question is freshly generated from these families.</div>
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
    const completion = courseCompletion(UNIT_IDS);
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
            <div class="calc-hub-anim-head"><span class="live-badge"><i></i>ANIMATED EXPLANATION</span><span>from the aux visual pack</span></div>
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
            <div class="eyebrow" style="color:${unit.color}">UNIT ${unit.n} · ${gens.length} GENERATOR FAMILIES · ${animIds.length} ANIMATED INSIGHT${animIds.length === 1 ? '' : 'S'}</div>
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
              <div class="eyebrow">GENERATOR FAMILIES · ${gens.length}</div>
              <ul class="calc-gen-list">
                ${gens.map(({ id }) => `<li>${esc(prettyId(id))}</li>`).join('')}
              </ul>
              <p class="calc-aside-note">Each family randomizes numbers, points, functions and contexts every time — with hints and slip diagnoses computed from that exact variant.</p>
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
