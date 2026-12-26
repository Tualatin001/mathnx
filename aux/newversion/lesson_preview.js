/* MathNX lessons reference UI — shows how the auxiliary content pack plugs together:
 * course JSON + animated explanations + procedural generators + curated problems.
 * Served from the repo root (`python3 -m http.server`) so it can import js/math/tex.js.
 */
import { CALCULUS_COURSE } from './course/calculus_course.js';
import { EXTRA_LESSONS } from './course/extra_lessons.js';
import { mountAnimation, ANIMATIONS } from './animations/index.js';
import { GENERATORS, generateTask } from './generators/index.js';
import { normalizeProblem, INTERESTING_PROBLEMS, buildDailyQuiz } from './generators/daily_mix.js';
import { renderMathText, renderInlineMathText } from '../../js/math/tex.js';

const COURSES = [CALCULUS_COURSE, EXTRA_LESSONS];
const PROBLEM_BY_ID = Object.fromEntries(INTERESTING_PROBLEMS.problems.map((p) => [p.id, p]));
const DONE_KEY = 'mathnx.preview.completed.v1';
const THEME_KEY = 'mathnx.preview.theme';

const sideEl = document.getElementById('side');
const mainEl = document.getElementById('main');
const modalRoot = document.getElementById('modal-root');

let activeCourse = CALCULUS_COURSE;
let activeLesson = null;
let animCleanup = null;
let theme = 'paper';
let completed = new Set();
let taskSession = null;
let nextTaskFactory = null;

function loadCompleted() {
  try { completed = new Set(JSON.parse(localStorage.getItem(DONE_KEY) || '[]')); } catch { completed = new Set(); }
}
function saveCompleted() {
  try { localStorage.setItem(DONE_KEY, JSON.stringify([...completed])); } catch { /* ignore */ }
}
function applyTheme() {
  if (theme === 'midnight') document.documentElement.dataset.theme = 'midnight';
  else delete document.documentElement.dataset.theme;
}
function courseLessons() { return activeCourse.lessons; }
function findLesson(id) {
  return courseLessons().find((l) => l.id === id) || COURSES.flatMap((c) => c.lessons).find((l) => l.id === id) || null;
}
function esc(s) { return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c])); }
function mathBlock(text) { return renderMathText(text || ''); }
function mathInline(text) { return renderInlineMathText(text || ''); }

function renderSide() {
  const lessons = courseLessons();
  const doneCount = lessons.filter((l) => completed.has(l.id)).length;
  const pct = lessons.length ? Math.round((doneCount / lessons.length) * 100) : 0;
  const modules = activeCourse.modules.map((m) => `
    <div class="lp-module">
      <div class="lp-module-title">${esc(m.title)}</div>
      ${m.lessons.map((id) => {
        const l = findLesson(id);
        if (!l) return '';
        const done = completed.has(id);
        const active = activeLesson && activeLesson.id === id;
        return `<button type="button" class="lp-lesson-btn ${active ? 'is-active' : ''} ${done ? 'is-done' : ''}" data-lesson="${id}">
          <span class="lp-dot">${done ? '✓' : ''}</span><span>${esc(l.title)}</span>
        </button>`;
      }).join('')}
    </div>`).join('');
  sideEl.innerHTML = `
    <div class="lp-brand">
      <div>MathNX <small>new-version content preview</small></div>
      <button class="lp-theme-btn" id="lp-theme" type="button">${theme === 'midnight' ? 'Light' : 'Dark'}</button>
    </div>
    <div class="lp-course-tabs">
      ${COURSES.map((c) => `<button type="button" data-course="${c.id}" class="${c.id === activeCourse.id ? 'is-active' : ''}">${c.id === 'calculus' ? 'Calculus' : 'Extra topics'}</button>`).join('')}
    </div>
    <div class="lp-progress">
      ${doneCount} / ${lessons.length} lessons complete · ${pct}%
      <div class="lp-progress-bar"><span style="width:${pct}%"></span></div>
    </div>
    <div class="lp-modules">${modules}</div>
    <div class="lp-side-foot">
      <button type="button" id="lp-daily-launch">✦ Start interesting daily mix (8)</button>
      <a href="./animations/index.html" target="_blank" rel="noopener">Open animation gallery ↗</a>
      <span>Preview only · drop the modules into js/lessons/ to ship.</span>
    </div>`;
  sideEl.querySelector('#lp-theme').addEventListener('click', () => {
    theme = theme === 'midnight' ? 'paper' : 'midnight';
    applyTheme();
    try { localStorage.setItem(THEME_KEY, theme); } catch { /* ignore */ }
    renderSide();
  });
  sideEl.querySelectorAll('[data-course]').forEach((b) => b.addEventListener('click', () => {
    const course = COURSES.find((c) => c.id === b.dataset.course);
    if (!course) return;
    activeCourse = course;
    showLesson(course.lessons[0].id);
  }));
  sideEl.querySelectorAll('[data-lesson]').forEach((b) => b.addEventListener('click', () => showLesson(b.dataset.lesson)));
  sideEl.querySelector('#lp-daily-launch').addEventListener('click', openDailyMix);
}

function renderSection(s) {
  const labels = { concept: 'Concept', formula: 'Formula', procedure: 'Procedure', insight: 'Insight', caution: 'Watch out', history: 'Story' };
  const bullets = s.bullets && s.bullets.length
    ? `<ul>${s.bullets.map((b) => `<li>${mathInline(b)}</li>`).join('')}</ul>` : '';
  return `<section class="lp-section lp-kind-${esc(s.kind || 'concept')}">
    <div class="lp-section-kind">${labels[s.kind] || 'Idea'}</div>
    <h3>${mathInline(s.heading)}</h3>
    <div class="lp-prose">${mathBlock(s.body)}</div>
    ${bullets}
  </section>`;
}

function renderExample(ex, index) {
  return `<details class="lp-example" ${index === 0 ? 'open' : ''}>
    <summary>${esc(ex.title)}</summary>
    <div class="lp-example-body">
      <div class="lp-example-problem">${mathBlock(ex.problem)}</div>
      <ol class="lp-steps">${ex.steps.map((st) => `<li>${mathInline(st)}</li>`).join('')}</ol>
      <div class="lp-answer">✓ ${mathInline(ex.answer)}</div>
      ${ex.takeaway ? `<div class="lp-takeaway">${mathInline(ex.takeaway)}</div>` : ''}
    </div>
  </details>`;
}

function practiceLabel(id) {
  const g = GENERATORS[id];
  return g ? g.skill : id;
}

function showLesson(lessonId) {
  const lesson = findLesson(lessonId);
  if (!lesson) return;
  if (activeCourse.lessons.every((l) => l.id !== lesson.id)) {
    activeCourse = COURSES.find((c) => c.lessons.some((l) => l.id === lesson.id)) || activeCourse;
  }
  activeLesson = lesson;
  if (animCleanup) { animCleanup(); animCleanup = null; }
  if (taskSession) { taskSession.destroy(); taskSession = null; }
  nextTaskFactory = null;
  try { history.replaceState(null, '', `#/${activeCourse.id}/${lesson.id}`); } catch { /* ignore */ }

  const idx = courseLessons().findIndex((l) => l.id === lesson.id);
  const prev = idx > 0 ? courseLessons()[idx - 1] : null;
  const next = idx < courseLessons().length - 1 ? courseLessons()[idx + 1] : null;
  const MODULE_TITLES = Object.fromEntries(activeCourse.modules.map((m) => [m.id, m.title]));
  const animMeta = lesson.animation ? ANIMATIONS[lesson.animation.id] : null;
  const genChips = lesson.practice.generators.filter((id) => GENERATORS[id]).map((id) =>
    `<button type="button" class="lp-chip-btn" data-generator="${esc(id)}" title="${esc(GENERATORS[id].skill)}">${esc(practiceLabel(id))}</button>`).join('');
  const probChips = lesson.practice.interesting.filter((id) => PROBLEM_BY_ID[id]).map((id) =>
    `<button type="button" class="lp-chip-btn is-problem" data-problem="${esc(id)}">${esc(PROBLEM_BY_ID[id].title)}</button>`).join('');
  const done = completed.has(lesson.id);

  mainEl.innerHTML = `
    <article class="lp-lesson">
      <header class="lp-lesson-head">
        <div>
          <div class="lp-eyebrow">${esc(MODULE_TITLES[lesson.module] || activeCourse.title)} · ${esc(activeCourse.title)}</div>
          <h1 class="lp-title">${esc(lesson.title)}</h1>
          <p class="lp-sub">${esc(lesson.subtitle)}</p>
          <div class="lp-meta">
            <span class="lp-chip">${lesson.minutes} min</span>
            <span class="lp-chip">${esc(lesson.level)}</span>
            <span class="lp-chip is-accent">Lesson ${idx + 1} / ${courseLessons().length}</span>
            ${animMeta ? `<span class="lp-chip">▶ ${esc(animMeta.topic)}</span>` : ''}
          </div>
        </div>
        <div class="lp-head-actions">
          <button type="button" class="lp-btn is-soft" id="lp-mark-done">${done ? '✓ Completed' : 'Mark complete'}</button>
          <button type="button" class="lp-btn is-primary" id="lp-daily-top">✦ Daily mix</button>
        </div>
      </header>

      <div class="lp-card lp-hook">${mathBlock(lesson.hook)}</div>

      <div class="lp-two">
        <div class="lp-card">
          <h3>By the end of this lesson</h3>
          <ul class="lp-list">${lesson.objectives.map((o) => `<li>${mathInline(o)}</li>`).join('')}</ul>
        </div>
        <div class="lp-card">
          <h3>How to work through it</h3>
          <ol class="lp-list">
            <li>Predict the animation prompt, then press Play and drag the controls.</li>
            <li>Try each worked example before opening its steps.</li>
            <li>Drill with the procedural tasks; the feedback names your specific slip.</li>
            <li>Finish with one interesting problem and explain it out loud.</li>
          </ol>
        </div>
      </div>

      ${lesson.animation && animMeta ? `<div class="lp-anim-wrap">
        ${lesson.animation.note ? `<div class="lp-anim-note">${esc(lesson.animation.note)}</div>` : ''}
        <div id="lp-anim-slot"></div>
      </div>` : ''}

      <div class="lp-lesson-sections">${lesson.sections.map(renderSection).join('')}</div>

      <section class="lp-card">
        <h3>Worked examples</h3>
        ${lesson.examples.map(renderExample).join('')}
      </section>

      <section class="lp-card">
        <h3>Common mistakes & specific fixes</h3>
        <div class="lp-mistakes">
          ${lesson.commonMistakes.map((m) => `<div class="lp-mistake">
            <strong>${esc(m.mistake)}</strong>
            <p>${mathInline(m.why)}</p>
            <p class="lp-fix">${mathInline(m.fix)}</p>
          </div>`).join('')}
        </div>
      </section>

      <section class="lp-card" id="lp-practice">
        <h3>Practice this lesson</h3>
        <div class="lp-practice-layout">
          <div class="lp-practice-menu">
            <h4>Procedural drills</h4>
            <div class="lp-chips">${genChips}</div>
            <h4>Interesting problems</h4>
            <div class="lp-chips">${probChips}</div>
            <div class="lp-footnote" style="font-size:11.5px;color:var(--muted)">Goal: ${lesson.practice.target} tasks · ${esc(lesson.practice.mastery)}</div>
          </div>
          <div id="lp-task-host">
            <div class="lp-task" style="color:var(--muted);font-weight:600">Pick a procedural drill or an interesting problem to start. Every generated task is seeded, auto-graded and returns feedback tailored to common mistakes.</div>
          </div>
        </div>
      </section>

      <section class="lp-card">
        <h3>Recap</h3>
        <div class="lp-recap">${lesson.recap.map((r) => `<span>${mathInline(r)}</span>`).join('')}</div>
        ${lesson.tools && lesson.tools.length ? `<div class="lp-tools">${lesson.tools.map((t) => `<a class="lp-tool-link" href="${esc(t.href || '#')}">${esc(t.label)} <small>${esc(t.note || '')}</small></a>`).join('')}</div>` : ''}
      </section>

      <section class="lp-card">
        <h3>Further reading</h3>
        <div class="lp-further">${lesson.furtherReading.map((f) => `<div><strong>${esc(f.label)}</strong><span>${esc(f.note)}</span></div>`).join('')}</div>
      </section>

      <nav class="lp-footnav">
        ${prev ? `<button type="button" class="lp-btn" id="lp-prev">← ${esc(prev.title)}</button>` : '<span></span>'}
        ${next ? `<button type="button" class="lp-btn is-primary" id="lp-next">${esc(next.title)} →</button>` : '<span></span>'}
      </nav>
    </article>`;

  // animation mount
  if (lesson.animation && animMeta) {
    const slot = mainEl.querySelector('#lp-anim-slot');
    try { animCleanup = mountAnimation(lesson.animation.id, slot); } catch (err) { console.warn('animation mount failed', err); }
  }

  // buttons
  mainEl.querySelector('#lp-mark-done').addEventListener('click', () => {
    if (completed.has(lesson.id)) completed.delete(lesson.id); else completed.add(lesson.id);
    saveCompleted();
    showLesson(lesson.id);
  });
  mainEl.querySelector('#lp-daily-top').addEventListener('click', openDailyMix);
  mainEl.querySelector('#lp-prev')?.addEventListener('click', () => showLesson(prev.id));
  mainEl.querySelector('#lp-next')?.addEventListener('click', () => showLesson(next.id));

  // task host + player
  const taskHost = mainEl.querySelector('#lp-task-host');
  const player = createTaskSession(taskHost, {
    nextLabel: 'New task',
    onNext: () => { if (nextTaskFactory) nextTaskFactory(); },
  });
  taskSession = player;
  const loadGenerated = (genId) => {
    const seed = (Math.floor(Math.random() * 0x7fffffff) ^ Date.now()) >>> 0;
    const task = generateTask(genId, seed);
    nextTaskFactory = () => loadGenerated(genId);
    player.load(task);
    taskHost.scrollIntoView({ behavior: 'smooth', block: 'center' });
  };
  const loadProblem = (pid) => {
    const prob = PROBLEM_BY_ID[pid];
    if (!prob) return;
    nextTaskFactory = () => loadProblem(pid);
    player.load(normalizeProblem(prob));
    taskHost.scrollIntoView({ behavior: 'smooth', block: 'center' });
  };
  mainEl.querySelectorAll('[data-generator]').forEach((b) => b.addEventListener('click', () => loadGenerated(b.dataset.generator)));
  mainEl.querySelectorAll('[data-problem]').forEach((b) => b.addEventListener('click', () => loadProblem(b.dataset.problem)));

  renderSide();
  window.scrollTo({ top: 0, behavior: 'instant' in window ? 'instant' : 'auto' });
}

/* ---------------------------------------------------------------------------
 * Task session widget: numeric/choice, staged hints, mistake feedback,
 * second-miss worked solution, next task callback.
 * ------------------------------------------------------------------------- */
function createTaskSession(host, { nextLabel = 'New task', onNext = null } = {}) {
  let task = null;
  let attempts = 0;
  let shownHints = 0;
  let solved = false;
  let solutionOpen = false;
  let failedChoices = new Set();
  let destroyed = false;

  function difficultyLabel(d) {
    return d ? d.charAt(0).toUpperCase() + d.slice(1) : 'Core';
  }

  function render() {
    if (destroyed || !task) return;
    const hints = task.hints || [];
    const sourceLabel = task.source === 'curated' ? 'interesting problem' : (task.source === 'generated' ? 'procedural · fresh numbers' : 'task');
    const answerHTML = task.type === 'choice'
      ? `<div class="lp-choice-list">${task.options.map((opt, i) => {
          const failed = failedChoices.has(i);
          const isCorrect = solved && i === task.correctIndex;
          const cls = isCorrect ? 'is-correct' : failed ? 'is-wrong' : (solved ? 'is-muted' : '');
          return `<button type="button" class="lp-choice ${cls}" data-choice="${i}" ${solved || failed ? 'disabled' : ''}>
            <span class="lp-letter">${String.fromCharCode(65 + i)}</span><span>${mathInline(opt)}</span>
          </button>`;
        }).join('')}</div>`
      : `<div class="lp-answer-row">
          <input class="lp-input" id="lp-task-input" type="text" inputmode="decimal" autocomplete="off" spellcheck="false" placeholder="type a number or fraction" ${solved ? 'disabled' : ''} aria-label="Your answer">
          <button type="button" class="lp-btn is-primary" id="lp-task-check" ${solved ? 'disabled' : ''}>Check</button>
        </div>`;
    host.innerHTML = `
      <div class="lp-task" data-task="${esc(task.generator || 'task')}">
        <div class="lp-task-top">
          <div class="lp-task-meta">
            <span class="lp-chip">${esc(task.topic || 'math')}</span>
            <span class="lp-chip">${esc(task.skill || '')}</span>
            <span class="lp-chip">${esc(difficultyLabel(task.difficulty))}</span>
            <span>${esc(sourceLabel)}</span>
          </div>
          <div class="lp-task-meta">
            ${hints.length ? `<button type="button" class="lp-btn is-soft" id="lp-task-hint" style="padding:5px 8px;font-size:11px">Hint ${shownHints}/${hints.length}</button>` : ''}
            <button type="button" class="lp-btn is-soft" id="lp-task-solution" style="padding:5px 8px;font-size:11px">${solutionOpen ? 'Hide solution' : 'Worked solution'}</button>
          </div>
        </div>
        <div class="lp-task-prompt">${mathBlock(task.prompt)}</div>
        ${task.expression ? `<div class="lp-task-expression">${mathInline(task.expression)}</div>` : ''}
        ${answerHTML}
        <div id="lp-task-hints"></div>
        <div id="lp-task-feedback"></div>
        <div id="lp-task-solution"></div>
        <div class="lp-task-actions" id="lp-task-actions"></div>
      </div>`;

    const input = host.querySelector('#lp-task-input');
    const check = host.querySelector('#lp-task-check');
    if (input) {
      input.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); submit(input.value); } });
      input.addEventListener('input', () => input.classList.remove('is-wrong'));
      check.addEventListener('click', () => submit(input.value));
      if (!solved) setTimeout(() => { try { input.focus({ preventScroll: true }); } catch { input.focus(); } }, 20);
    }
    host.querySelectorAll('[data-choice]').forEach((b) => b.addEventListener('click', () => {
      const i = Number(b.dataset.choice);
      if (solved || failedChoices.has(i)) return;
      submit(String.fromCharCode(65 + i), i);
    }));
    host.querySelector('#lp-task-hint')?.addEventListener('click', () => {
      shownHints = shownHints >= hints.length ? 0 : shownHints + 1;
      renderHints();
    });
    host.querySelector('#lp-task-solution')?.addEventListener('click', () => {
      solutionOpen = !solutionOpen;
      renderSolution();
    });
    renderHints();
    renderSolution();
  }

  function renderHints() {
    const el = host.querySelector('#lp-task-hints');
    if (!el) return;
    const hints = (task && task.hints) || [];
    const btn = host.querySelector('#lp-task-hint');
    if (btn) btn.textContent = `Hint ${shownHints}/${hints.length}`;
    if (!shownHints || !hints.length) { el.innerHTML = ''; return; }
    el.innerHTML = `<div class="lp-hint"><strong>Hints</strong>${hints.slice(0, shownHints).map((h, i) => `<p style="margin:4px 0 0">${i + 1}. ${mathInline(h)}</p>`).join('')}</div>`;
  }

  function renderSolution() {
    const el = host.querySelector('#lp-task-solution');
    if (!el) return;
    const btn = host.querySelector('#lp-task-solution');
    if (btn) btn.textContent = solutionOpen ? 'Hide solution' : 'Worked solution';
    el.innerHTML = solutionOpen && task.solution
      ? `<div class="lp-solution"><h4>Worked solution</h4>${mathBlock(task.solution)}</div>` : '';
  }

  function renderFeedback(res, raw) {
    const el = host.querySelector('#lp-task-feedback');
    if (!el) return;
    if (res.correct) {
      const extra = task.insight ? `<p><strong>Why it works:</strong> ${mathInline(task.insight)}</p>` : '';
      el.innerHTML = `<div class="lp-feedback is-correct">
        <strong>✓ Correct</strong>
        <p>${mathInline(res.feedback || task.insight || 'Correct.')}</p>${extra}
        <div class="lp-task-answerline">Answer: ${mathInline(task.display || res.expected)}</div>
      </div>`;
    } else {
      const label = res.label && res.label !== 'not yet' ? `<strong>${esc(res.label)}</strong>` : '<strong>Not quite — check the step named below</strong>';
      el.innerHTML = `<div class="lp-feedback is-wrong">
        ${label}
        <p>${mathInline(res.feedback || 'Not quite.')}</p>
        ${res.hint ? `<p><strong>Try next:</strong> ${mathInline(res.hint)}</p>` : ''}
      </div>`;
    }
  }

  function submit(raw, chosenIndex = null) {
    if (destroyed || solved || !task) return;
    const value = raw == null ? '' : String(raw);
    if (task.type === 'numeric' && !value.trim()) {
      const input = host.querySelector('#lp-task-input');
      input?.classList.add('is-wrong');
      input?.focus();
      return;
    }
    const res = gradeTaskForUi(task, value);
    attempts += 1;
    if (res.correct) {
      solved = true;
      solutionOpen = false;
      render();
      renderFeedback(res);
      const actions = host.querySelector('#lp-task-actions');
      if (actions && onNext) {
        actions.innerHTML = `<button type="button" class="lp-btn is-primary" id="lp-task-next">${esc(nextLabel)} →</button>`;
        actions.querySelector('#lp-task-next').addEventListener('click', () => onNext());
      }
      const fb = host.querySelector('#lp-task-feedback');
      fb?.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
    } else {
      if (chosenIndex != null) failedChoices.add(chosenIndex);
      if (attempts === 1) shownHints = Math.max(shownHints, 1);
      if (attempts >= 2) solutionOpen = true;
      // Re-render to update disabled choices/input styling, but keep feedback and hints.
      const inputVal = host.querySelector('#lp-task-input')?.value ?? '';
      render();
      const input = host.querySelector('#lp-task-input');
      if (input) { input.value = inputVal; input.classList.add('is-wrong'); input.focus(); }
      renderFeedback(res);
      if (attempts >= 2 && !solutionOpen) solutionOpen = true;
      renderSolution();
    }
  }

  function load(t) {
    task = t;
    attempts = 0;
    shownHints = 0;
    solved = false;
    solutionOpen = false;
    failedChoices = new Set();
    render();
  }

  return {
    load,
    destroy() { destroyed = true; },
    get solved() { return solved; },
    get task() { return task; },
  };
}

// Import gradeTask lazily via direct module import to keep this file readable.
import { gradeTask } from './generators/core.js';
function gradeTaskForUi(task, raw) { return gradeTask(task, raw); }

/* ---------------------------------------------------------------------------
 * Daily mix modal
 * ------------------------------------------------------------------------- */
let dailyCleanup = null;
function openDailyMix() {
  if (modalRoot.querySelector('.lp-modal')) return;
  const tasks = buildDailyQuiz({ seed: (Date.now() & 0xffffffff) >>> 0, count: 8, curatedCount: 2 });
  let index = 0;
  let correct = 0;
  let answered = 0;
  const modal = document.createElement('div');
  modal.className = 'lp-modal';
  modal.innerHTML = `<div class="lp-modal-card" role="dialog" aria-modal="true" aria-label="Interesting daily mix">
    <div class="lp-modal-head">
      <div>
        <div class="lp-eyebrow">DAILY PRACTICE · MIXED INTERESTING TASKS</div>
        <h2>Today's interesting mix</h2>
      </div>
      <button type="button" class="lp-btn" id="lp-daily-close">Close ✕</button>
    </div>
    <div id="lp-daily-body"></div>
  </div>`;
  modalRoot.appendChild(modal);
  const body = modal.querySelector('#lp-daily-body');
  let session = null;
  function cleanup() {
    try { session?.destroy(); } catch { /* ignore */ }
    modal.remove();
  }
  modal.querySelector('#lp-daily-close').addEventListener('click', cleanup);
  modal.addEventListener('click', (e) => { if (e.target === modal) cleanup(); });
  dailyCleanup = cleanup;

  function renderTask() {
    const task = tasks[index];
    body.innerHTML = `<div class="lp-task-meta" style="margin-bottom:8px"><span class="lp-chip">Task ${index + 1} / ${tasks.length}</span><span class="lp-chip">${esc(task.topic || '')}</span><span class="lp-chip">${task.source === 'curated' ? 'interesting problem' : 'procedural'}</span></div><div id="lp-daily-task"></div>`;
    const host = body.querySelector('#lp-daily-task');
    session = createTaskSession(host, {
      nextLabel: index === tasks.length - 1 ? 'See results' : 'Next task',
      onNext: () => {
        answered += 1;
        if (session && session.solved) correct += 1;
        index += 1;
        if (index >= tasks.length) showSummary();
        else renderTask();
      },
    });
    session.load(task);
  }
  function showSummary() {
    const pct = tasks.length ? Math.round((correct / tasks.length) * 100) : 0;
    body.innerHTML = `<div class="lp-daily-summary">
      <div class="lp-eyebrow">MIX COMPLETE</div>
      <h3>${correct === tasks.length ? 'Flawless mix.' : correct >= tasks.length * 0.7 ? 'Strong session.' : 'Good reps — the patterns will stick.'}</h3>
      <p style="color:var(--muted);font-weight:600">You worked across ${new Set(tasks.map((t) => t.topic)).size} topics, including ${tasks.filter((t) => t.source === 'curated').length} curated “aha” problems.</p>
      <div class="lp-daily-stats">
        <div><strong>${correct}/${tasks.length}</strong>solved</div>
        <div><strong>${pct}%</strong>accuracy</div>
        <div><strong>${new Set(tasks.map((t) => t.topic)).size}</strong>topics</div>
      </div>
      <button type="button" class="lp-btn is-primary" id="lp-daily-again">Another daily mix ↻</button>
    </div>`;
    body.querySelector('#lp-daily-again').addEventListener('click', () => {
      cleanup();
      openDailyMix();
    });
  }
  renderTask();
}

/* ---------------------------------------------------------------------------
 * Boot
 * ------------------------------------------------------------------------- */
function boot() {
  loadCompleted();
  try { theme = localStorage.getItem(THEME_KEY) === 'midnight' ? 'midnight' : 'paper'; } catch { theme = 'paper'; }
  applyTheme();
  const raw = location.hash.replace(/^#\/?/, '');
  const [courseId, lessonId] = raw.split('/').map((p) => { try { return decodeURIComponent(p); } catch { return p; } });
  const course = COURSES.find((c) => c.id === courseId) || CALCULUS_COURSE;
  activeCourse = course;
  const lesson = course.lessons.find((l) => l.id === lessonId) || course.lessons[0];
  renderSide();
  showLesson(lesson.id);
}

window.addEventListener('beforeunload', () => {
  if (animCleanup) animCleanup();
  if (taskSession) taskSession.destroy();
  if (dailyCleanup) dailyCleanup();
});
boot();
