/** Immersive lesson player: scene + Socratic prompt + checks + completion. */
import { $, el, esc, icon, renderRich, renderInline, fmt, renderFormula } from './ui.js';
import { LESSON_BY_ID, LESSONS, lessonsOfWorld, nextLesson, worldOf, conceptsOfLesson } from './content/lessons.js';
import * as store from './store.js';
import { mountScene } from './scenes/index.js';

function parseNum(raw) {
  if (raw == null) return null;
  let s = String(raw).trim().replace(/[−–—]/g, '-').replace(/,/g, '').replace(/\s+/g, '');
  if (!s) return null;
  if (s.startsWith('=')) s = s.slice(1);
  if (/^[+-]?\d+(\.\d+)?\/[+-]?\d+(\.\d+)?$/.test(s)) {
    const [a, b] = s.split('/');
    const n = Number(a), d = Number(b);
    return d === 0 ? null : n / d;
  }
  if (/^[+-]?(\d+\.?\d*|\.\d+)$/.test(s)) return Number(s);
  return null;
}

const TYPE_LABEL = { explore: 'Explore', challenge: 'Challenge', choice: 'Check', numeric: 'Calculate', insight: 'Big idea' };
const CONTINUE_LABEL = { explore: 'Continue', challenge: 'Continue', choice: 'Continue', numeric: 'Continue', insight: 'Close the loop' };

export function mountLesson(root, ctx, lessonId) {
  const lesson = LESSON_BY_ID[lessonId];
  if (!lesson) {
    root.innerHTML = `<div class="page"><div class="empty-state"><h2>Exploration not found</h2><p>That route doesn't match a Polymath lesson.</p><button class="btn btn-primary" data-go="#/explore">Explore worlds</button></div></div>`;
    root.querySelector('[data-go]')?.addEventListener('click', () => ctx.navigate('#/explore'));
    return () => {};
  }
  const world = worldOf(lesson);
  const accent = world.accent;
  document.body.classList.add('lesson-mode');
  document.body.style.setProperty('--lesson-accent', accent);

  const rec = store.ensureLesson(lesson.id, lesson.steps.length);
  const startStep = rec.completed ? 0 : Math.min(Math.max(0, rec.step || 0), lesson.steps.length - 1);
  let idx = startStep;
  let destroyed = false;
  let scene = null;
  let sceneToken = 0;
  let stepDone = false;
  let solved = false;
  let hintUsed = false;
  let attempts = 0;
  let chosen = new Set();
  let selectedOption = null;
  let stepXp = 0;
  let sessionFirstTry = 0;
  let finished = false;
  let keyHandler = null;
  let stageExtraCleanup = null;

  const cleanupScene = () => {
    sceneToken++;
    if (scene && typeof scene.destroy === 'function') { try { scene.destroy(); } catch { /* ignore */ } }
    scene = null;
    if (stageExtraCleanup) { try { stageExtraCleanup(); } catch { /* ignore */ } stageExtraCleanup = null; }
  };
  const exit = () => { cleanupScene(); ctx.navigate(`#/world/${lesson.world}`); };
  const go = (hash) => { cleanupScene(); ctx.navigate(hash); };

  keyHandler = (e) => {
    if (e.key === 'Escape' && !$('.pm-overlay')) { e.preventDefault(); exit(); return; }
    if (e.key === 'Enter' && !$('.pm-overlay')) {
      const t = e.target;
      const tag = (t?.tagName || '').toLowerCase();
      if (tag === 'button' || tag === 'input' || tag === 'textarea' || tag === 'select' || tag === 'a') return;
      const next = root.querySelector('.lesson-next:not(:disabled)');
      if (next) { e.preventDefault(); next.click(); }
    }
  };
  document.addEventListener('keydown', keyHandler);

  function stepXpFor(type, firstTry, hinted) {
    if (type === 'explore' || type === 'insight') return 4;
    return firstTry && !hinted ? 10 : 5;
  }

  function lessonHeader(stepIndex) {
    const segs = lesson.steps.map((s, i) => {
      const done = rec.steps[i] || i < stepIndex;
      return `<span class="lesson-seg${done ? ' is-done' : ''}${i === stepIndex && !finished ? ' is-current' : ''}"></span>`;
    }).join('');
    return `
      <header class="lesson-bar">
        <button class="lesson-exit" data-exit aria-label="Exit lesson">${icon('arrowLeft', 17)}<span>${esc(world.name)}</span></button>
        <div class="lesson-bar-title"><span class="lesson-world-dot"></span><span>${esc(lesson.title)}</span></div>
        <div class="lesson-bar-right">
          <span class="lesson-xp-chip">${icon('bolt', 14)}<span>${store.getState().xp} XP</span></span>
        </div>
      </header>
      <div class="lesson-rail" aria-hidden="true">${segs}</div>`;
  }

  function renderCompletion() {
    finished = true;
    cleanupScene();
    const worldLessons = lessonsOfWorld(lesson.world);
    const next = nextLesson(lesson.id);
    const concepts = conceptsOfLesson(lesson);
    const fresh = store.getState().lessons[lesson.id];
    const xpTotal = fresh?.xp ?? 0;
    const recSparks = store.getState().sparks || {};
    root.innerHTML = `
      <div class="lesson lesson-done" style="--accent:${accent};">
        ${lessonHeader(lesson.steps.length)}
        <main class="completion">
          <div class="completion-orbit" aria-hidden="true">
            <svg viewBox="0 0 220 220"><circle cx="110" cy="110" r="82" class="co-ring"/><circle cx="110" cy="110" r="56" class="co-ring co-ring-2"/><ellipse cx="110" cy="110" rx="98" ry="34" class="co-orbit" transform="rotate(-24 110 110)"/><ellipse cx="110" cy="110" rx="98" ry="34" class="co-orbit" transform="rotate(36 110 110)"/><circle cx="110" cy="110" r="16" class="co-core"/><circle cx="178" cy="62" r="5" class="co-node"/><circle cx="52" cy="152" r="4" class="co-node"/></svg>
          </div>
          <div class="eyebrow">EXPLORATION COMPLETE · ${esc(world.eyebrow)}</div>
          <h1>${esc(lesson.title)}</h1>
          <p class="completion-sub">${esc(lesson.hook)}</p>
          <div class="completion-stats">
            <div><strong>+${xpTotal}</strong><span>XP earned</span></div>
            <div><strong>${lesson.steps.length}</strong><span>steps explored</span></div>
            <div><strong>${concepts.length}</strong><span>big ideas collected</span></div>
            <div><strong>${store.currentStreak()}</strong><span>day streak</span></div>
          </div>
          ${concepts.map((c) => `
            <div class="completion-idea">
              <div class="eyebrow">${esc(c.label)}</div>
              <div class="completion-formula">${renderFormula(c.formula)}</div>
              <p>${esc(c.text)}</p>
            </div>`).join('')}
          <div class="completion-actions">
            ${next ? `<button class="btn btn-primary btn-lg" data-go="#/lesson/${next.id}">Next exploration · ${esc(next.title)} ${icon('arrow', 16)}</button>` : ''}
            <button class="btn btn-ghost" data-go="#/world/${lesson.world}">Back to ${esc(world.name)}</button>
            <button class="btn btn-ghost" data-go="#/paths">See paths ${icon('chevron', 15)}</button>
          </div>
        </main>
      </div>`;
    root.querySelector('[data-exit]')?.addEventListener('click', exit);
    root.querySelectorAll('[data-go]').forEach((b) => b.addEventListener('click', () => go(b.dataset.go)));
    window.scrollTo({ top: 0, behavior: 'smooth' });
  }

  function finishStep() {
    if (stepDone) return;
    stepDone = true;
    const step = lesson.steps[idx];
    const stepFirstTry = attempts === 0 && !hintUsed;
    if (stepFirstTry && (step.type === 'choice' || step.type === 'numeric' || step.type === 'challenge')) sessionFirstTry++;
    stepXp = stepXpFor(step.type, attempts === 0, hintUsed);
    const gained = store.markStep(lesson.id, idx, stepXp);
    if (gained > 0) ctx.notify(`+${gained} XP · step complete`);
    if (idx + 1 >= lesson.steps.length) {
      const bonus = store.completeLesson(lesson.id, 25);
      if (bonus > 0) setTimeout(() => ctx.notify(`+${bonus} XP · exploration complete`), 450);
      renderCompletion();
    } else {
      idx++;
      store.setResumeStep(lesson.id, idx);
      renderStep();
      window.scrollTo({ top: 0, behavior: 'smooth' });
    }
  }

  function renderStep() {
    cleanupScene();
    stepDone = false;
    solved = false;
    hintUsed = false;
    attempts = 0;
    chosen = new Set();
    selectedOption = null;
    stepXp = 0;
    const step = lesson.steps[idx];
    const panel = step.panel || null;
    const hasScene = Boolean(step.scene);
    const showPanel = !hasScene && (panel || step.type === 'insight');

    root.innerHTML = `
      <div class="lesson" style="--accent:${accent};">
        ${lessonHeader(idx)}
        <main class="lesson-grid${showPanel ? ' has-panel' : ''}">
          <section class="lesson-copy">
            <div class="lesson-kicker"><span class="dot"></span>${String(idx + 1).padStart(2, '0')} · ${TYPE_LABEL[step.type] || 'Step'}</div>
            <h1 class="lesson-step-title">${esc(step.title || lesson.title)}</h1>
            <div class="lesson-body rich">${renderRich(step.body || '')}</div>
            <div class="step-task-slot"></div>
            <div class="lesson-feedback-slot"></div>
            <div class="lesson-actions"></div>
          </section>
          <section class="lesson-stage" aria-label="Interactive stage">
            ${hasScene ? `<div class="scene-shell"><div class="scene-loading"><span class="spinner"></span>Preparing instrument…</div><div class="scene-host"></div></div>` : ''}
            ${showPanel ? `<div class="field-note" style="--accent:${accent};"></div>` : ''}
          </section>
        </main>
        <footer class="lesson-foot">
          <span><kbd>Esc</kbd> leave lesson</span>
          <span>${esc(world.name)} · ${esc(lesson.title)}</span>
          <span><kbd>Enter</kbd> continue / check</span>
        </footer>
      </div>`;

    root.querySelector('[data-exit]')?.addEventListener('click', exit);
    const taskSlot = $('.step-task-slot', root);
    const fbSlot = $('.lesson-feedback-slot', root);
    const actionsEl = $('.lesson-actions', root);

    const showFeedback = (html, kind = '') => { fbSlot.innerHTML = `<div class="answer-feedback ${kind}">${html}</div>`; };
    const clearFeedback = () => { fbSlot.innerHTML = ''; };

    const renderActions = ({ canContinue, hintText, continueLabel }) => {
      actionsEl.innerHTML = '';
      if (hintText && !solved && !stepDone) {
        const hb = document.createElement('button');
        hb.type = 'button';
        hb.className = 'btn btn-ghost btn-hint';
        hb.innerHTML = `${icon('bulb', 15)}<span>${hintUsed ? 'Hint shown' : (step.type === 'numeric' ? 'Need a hint?' : 'Need a hint?')}</span>`;
        hb.disabled = hintUsed;
        hb.addEventListener('click', () => {
          hintUsed = true;
          showFeedback(`<strong>Hint.</strong> ${renderRich(hintText)}`, 'is-hint');
          hb.disabled = true;
          hb.querySelector('span').textContent = 'Hint shown';
        });
        actionsEl.appendChild(hb);
      }
      const cont = document.createElement('button');
      cont.type = 'button';
      cont.className = 'btn btn-primary btn-lg lesson-next';
      cont.disabled = !canContinue;
      cont.innerHTML = `<span>${continueLabel || CONTINUE_LABEL[step.type] || 'Continue'}</span>${icon('arrow', 17)}`;
      cont.addEventListener('click', finishStep);
      actionsEl.appendChild(cont);
    };

    const enableContinue = (label) => {
      const btnEl = $('.lesson-next', actionsEl);
      if (btnEl) { btnEl.disabled = false; if (label) btnEl.querySelector('span').textContent = label; }
    };

    // ── Panel / insight stage ──────────────────────────────────────────────
    if (showPanel) {
      const note = $('.field-note', root);
      if (step.type === 'insight' && step.insight) {
        const ins = step.insight;
        note.innerHTML = `
          <div class="note-label">${icon('spark', 15)} ${esc(ins.label || 'The big idea')}</div>
          <div class="note-formula">${renderFormula(ins.formula || '')}</div>
          <div class="note-text">${esc(ins.text || '')}</div>
          ${ins.remember ? `<div class="note-remember"><span>Remember</span>${esc(ins.remember)}</div>` : ''}`;
      } else {
        note.innerHTML = `
          <div class="note-label">${icon(world.icon || 'spark', 15)} Field note · ${esc(world.name)}</div>
          ${panel?.label ? `<div class="note-eyebrow">${esc(panel.label)}</div>` : ''}
          ${panel?.formula ? `<div class="note-formula">${renderFormula(panel.formula)}</div>` : ''}
          ${panel?.caption ? `<div class="note-text">${esc(panel.caption)}</div>` : `<div class="note-text">${esc(lesson.subtitle || '')}</div>`}
          <div class="note-watermark" aria-hidden="true">${esc(world.glyph || '✦')}</div>`;
      }
    }

    // ── Interactive scene ──────────────────────────────────────────────────
    if (hasScene) {
      const host = $('.scene-host', root);
      const loadWrap = $('.scene-loading', root);
      const token = ++sceneToken;
      mountScene(step.scene, host, {
        config: step.config || {},
        accent,
        onSolve: () => {
          if (token !== sceneToken || destroyed) return;
          solved = true;
          showFeedback(`<strong>${icon('check', 15)} Goal reached.</strong> ${renderRich(step.success || '')}`, 'is-ok');
          enableContinue();
        },
      }).then((inst) => {
        if (token !== sceneToken || destroyed) { try { inst?.destroy?.(); } catch { /* ignore */ } return; }
        scene = inst;
        loadWrap?.remove();
      }).catch((e) => {
        if (token !== sceneToken || destroyed) return;
        loadWrap.innerHTML = `<div class="scene-error">Could not load this instrument: ${esc(e?.message || e)}</div>`;
      });
      if (step.type === 'challenge') {
        const goal = document.createElement('div');
        goal.className = 'step-goal';
        goal.innerHTML = `<span class="goal-ico">${icon('target', 15)}</span><div><span class="eyebrow">Your mission</span><strong>${esc(step.goal || 'Solve the challenge')}</strong></div>`;
        taskSlot.appendChild(goal);
        renderActions({ canContinue: false, hintText: step.hint, continueLabel: 'Continue' });
      } else {
        renderActions({ canContinue: true, hintText: '', continueLabel: 'Continue' });
      }
    }

    // ── Choice step ────────────────────────────────────────────────────────
    if (step.type === 'choice') {
      const q = document.createElement('div');
      q.className = 'choice-block';
      q.innerHTML = `<div class="step-question rich">${renderRich(step.question || '')}</div><div class="choice-options"></div>`;
      taskSlot.appendChild(q);
      const optsWrap = $('.choice-options', q);
      step.options.forEach((opt, i) => {
        const b = document.createElement('button');
        b.type = 'button';
        b.className = 'option-btn';
        b.innerHTML = `<span class="option-key">${String.fromCharCode(65 + i)}</span><span class="option-text rich">${renderInline(opt.text)}</span>`;
        b.addEventListener('click', () => {
          if (stepDone || chosen.has(i) || opt.correct && selectedOption != null) return;
          if (opt.correct) {
            selectedOption = i;
            b.classList.add('is-correct');
            optsWrap.querySelectorAll('.option-btn').forEach((x) => { x.disabled = true; x.classList.add('is-locked'); });
            showFeedback(`<strong>${icon('check', 15)} Correct.</strong> ${renderRich(opt.feedback || '')}${step.explain ? `<div class="feedback-more">${renderRich(step.explain)}</div>` : ''}`, 'is-ok');
            solved = true;
            enableContinue();
          } else {
            attempts++;
            chosen.add(i);
            b.classList.add('is-wrong');
            b.disabled = true;
            showFeedback(`<strong>Not quite.</strong> ${renderRich(opt.feedback || '')}`, 'is-warn');
          }
        });
        optsWrap.appendChild(b);
      });
      renderActions({ canContinue: false, hintText: '', continueLabel: 'Continue' });
    }

    // ── Numeric step ───────────────────────────────────────────────────────
    if (step.type === 'numeric') {
      const wrap = document.createElement('div');
      wrap.className = 'numeric-block';
      wrap.innerHTML = `
        <div class="step-question rich">${renderRich(step.question || '')}</div>
        <div class="numeric-row">
          <div class="numeric-field">
            <input type="text" inputmode="decimal" autocomplete="off" spellcheck="false" aria-label="Your answer" placeholder="Your answer" />
            ${step.unit ? `<span class="numeric-unit">${esc(step.unit)}</span>` : ''}
          </div>
          <button type="button" class="btn btn-primary btn-check">${icon('check', 15)}<span>Check</span></button>
        </div>
        <div class="numeric-hint">${step.hints?.[0] ? `<button type="button" class="quiet-link show-hint">Need a hint?</button>` : ''}</div>`;
      taskSlot.appendChild(wrap);
      const input = $('input', wrap);
      const checkBtn = $('.btn-check', wrap);
      const hintLink = $('.show-hint', wrap);
      let revealed = false;
      const feedbackMsg = (html, kind) => showFeedback(html, kind);
      if (hintLink) {
        hintLink.addEventListener('click', () => {
          hintUsed = true;
          hintLink.remove();
          feedbackMsg(`<strong>Hint.</strong> ${renderRich(step.hints[0])}`, 'is-hint');
        });
      }
      const check = () => {
        if (solved || stepDone || revealed) return;
        const raw = input.value;
        const parsed = parseNum(raw);
        if (parsed == null) {
          feedbackMsg('<strong>Enter a number.</strong> Try a decimal or a simple fraction such as 3/4.', 'is-warn');
          input.focus();
          return;
        }
        const tol = step.tolerance ?? 0.001;
        if (Math.abs(parsed - step.answer) <= tol) {
          input.disabled = true; checkBtn.disabled = true;
          input.classList.add('is-correct');
          solved = true;
          feedbackMsg(`<strong>${icon('check', 15)} Correct.</strong> ${renderRich(step.solution || `${fmt(step.answer, 2)} is right.`)}`, 'is-ok');
          enableContinue();
        } else {
          attempts++;
          input.classList.add('is-shake');
          setTimeout(() => input.classList.remove('is-shake'), 350);
          if (attempts >= 2 && !revealed) {
            revealed = true;
            input.disabled = true; checkBtn.disabled = true;
            feedbackMsg(`<strong>Worked answer.</strong> ${renderRich(step.solution || '')}`, 'is-solution');
            enableContinue('Continue');
          } else {
            const hint = step.hints?.[0] ? ` ${renderRich(step.hints[0])}` : '';
            feedbackMsg(`<strong>Not quite.</strong>${hint || ' Check your calculation and units, then try again.'}`, 'is-warn');
          }
        }
      };
      checkBtn.addEventListener('click', check);
      input.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); check(); } });
      renderActions({ canContinue: false, hintText: '', continueLabel: 'Continue' });
      setTimeout(() => input.focus({ preventScroll: true }), 80);
    }

    // ── Insight step ───────────────────────────────────────────────────────
    if (step.type === 'insight') {
      renderActions({ canContinue: true, hintText: '', continueLabel: idx + 1 >= lesson.steps.length ? 'Finish exploration' : 'Continue' });
      solved = true;
    }
  }

  renderStep();
  return () => {
    destroyed = true;
    cleanupScene();
    document.removeEventListener('keydown', keyHandler);
    document.body.classList.remove('lesson-mode');
    document.body.style.removeProperty('--lesson-accent');
  };
}
