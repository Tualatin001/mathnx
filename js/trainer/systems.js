/**
 * System Detective — live systems beside multiple-choice property questions.
 */
import { MODES, SYSTEM_CHALLENGES } from './data.js';
import { createSession, feedbackCard } from './common.js';
import { MathWorld, makeItem } from '../math/world.js';
import { GraphCanvas } from '../graph/graph-canvas.js';
import { icon } from '../icons.js';
import { isModalOpen, esc } from '../ui.js';

const LETTERS = ['A', 'B', 'C', 'D', 'E'];

export function mountSystems(root, ctx) {
  root.dataset.ownKeys = 'true';
  const meta = MODES.systems;
  const cases = SYSTEM_CHALLENGES;
  const s = createSession(root, ctx, meta, cases.length);
  let index = 0;
  let c = cases[0];
  let answered = false;

  s.stage.innerHTML = `
    <section class="canvas-panel system-canvas-panel" aria-label="Live system graph">
      <div class="canvas-host"><canvas id="systems-canvas" aria-label="Graph of the system"></canvas></div>
      <div class="canvas-overlay-top">
        <div class="system-chip" id="system-chip"></div>
        <div class="canvas-tools">
          <button class="tool-btn" data-sg="zoom-in" title="Zoom in">${icon('plus', 17)}</button>
          <button class="tool-btn" data-sg="zoom-out" title="Zoom out">${icon('minus', 17)}</button>
          <button class="tool-btn" data-sg="reset" title="Reset view (R)">${icon('reset', 16)}</button>
        </div>
      </div>
      <div class="canvas-hint"><span class="hint-dot"></span><span id="system-hint">Explore the graph: drag to pan, scroll to zoom${''}</span></div>
    </section>
  `;
  const graph = new GraphCanvas(s.stage.querySelector('#systems-canvas'), {
    initialBounds: c.world.view, fitPadding: 34, labels: true, pan: true, zoom: true,
  });
  const world = new MathWorld([]);
  graph.setWorld(world);

  s.stage.querySelectorAll('[data-sg]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const a = btn.dataset.sg;
      if (a === 'zoom-in') graph.zoomBy(1.25);
      else if (a === 'zoom-out') graph.zoomBy(0.8);
      else graph.resetView();
    });
  });

  function buildWorld() {
    graph.pause();
    const items = c.items.map((it) => makeItem(it.text, {
      color: it.color, hidden: it.hidden, dash: it.dash, lineWidth: it.lineWidth, pointRadius: it.pointRadius, slider: it.slider,
    }));
    world.setItems(items);
    graph.setHomeView(c.world.view, 34, true);
    const chip = s.stage.querySelector('#system-chip');
    chip.innerHTML = `<span class="live-dot ${c.autoplay ? 'is-live' : ''}"></span>${icon('orbit', 14)}<span>${esc(c.tag)}</span>`;
    const hint = s.stage.querySelector('#system-hint');
    hint.textContent = c.autoplay
      ? 'Live system: drag to pan, scroll to zoom, drag points to reshape — even while it plays'
      : 'Explore the graph: drag to pan, scroll to zoom, drag free points to reshape';
    if (c.autoplay && world.hasAnimated()) graph.play();
  }

  function renderQuestion() {
    answered = false;
    c = cases[index];
    buildWorld();
    s.panel.innerHTML = `
      <div class="round-head">
        <div class="eyebrow">CASE ${index + 1} OF ${cases.length} · VISUAL QUIZ</div>
        <h2 class="round-title">${esc(c.title)}</h2>
        <p class="round-sub">${esc(c.intro)}</p>
      </div>
      <div class="system-formula">
        <span class="mini-label">THE SYSTEM</span>
        <div class="formula-code">${esc(c.formula)}</div>
      </div>
      <div class="system-question">${esc(c.question)}</div>
      <div class="choice-list" id="sys-choices">
        ${c.options.map((opt, i) => `
          <button type="button" class="choice-btn" data-index="${i}">
            <span class="choice-letter">${LETTERS[i]}</span>
            <span class="choice-text">${esc(opt)}</span>
            <span class="choice-key">${i + 1}</span>
          </button>
        `).join('')}
      </div>
      <div class="round-foot-note">${icon('mouse', 15)}<span>Use the live graph as evidence. Choose with <kbd>A</kbd>–<kbd>D</kbd> or <kbd>1</kbd>–<kbd>4</kbd>.</span></div>
    `;
    s.panel.querySelector('#sys-choices').addEventListener('click', (e) => {
      const btn = e.target.closest('[data-index]');
      if (!btn || answered) return;
      choose(Number(btn.dataset.index));
    });
  }

  function choose(i) {
    if (answered || s.finished) return;
    const correct = i === c.correct;
    answered = true;
    s.record(correct, correct ? meta.xp : 0);
    renderAnswered(i, correct);
  }

  function renderAnswered(chosen, correct) {
    const last = index >= cases.length - 1;
    const title = correct ? 'Sharp eye — that’s right.' : `Not quite — the answer is ${LETTERS[c.correct]}.`;
    s.panel.innerHTML = `
      <div class="round-head">
        <div class="eyebrow">CASE ${index + 1} OF ${cases.length} · VISUAL QUIZ</div>
        <h2 class="round-title">${esc(c.title)}</h2>
      </div>
      <div class="system-formula">
        <span class="mini-label">THE SYSTEM</span>
        <div class="formula-code">${esc(c.formula)}</div>
      </div>
      <div class="system-question">${esc(c.question)}</div>
      <div class="choice-list is-answered">
        ${c.options.map((opt, i) => {
          const isCorrect = i === c.correct;
          const isChosenWrong = !correct && i === chosen;
          const cls = isCorrect ? 'is-correct' : isChosenWrong ? 'is-wrong' : 'is-muted';
          return `<div class="choice-btn ${cls}"><span class="choice-letter">${LETTERS[i]}</span><span class="choice-text">${esc(opt)}</span><span class="choice-mark">${isCorrect ? icon('check', 16) : isChosenWrong ? icon('x', 15) : ''}</span></div>`;
        }).join('')}
      </div>
      ${feedbackCard({
        correct,
        title,
        body: esc(c.explanation),
        extra: correct ? '' : `<div class="feedback-extra">Correct answer: <strong>${LETTERS[c.correct]} — ${esc(c.options[c.correct])}</strong></div>`,
      })}
      <button class="btn btn-primary btn-lg btn-block" id="sys-next">${last ? 'See my results' : 'Next case'} ${icon('arrowRight', 16)}<kbd>Enter</kbd></button>
    `;
    s.panel.querySelector('#sys-next').addEventListener('click', next);
    setTimeout(() => s.panel.querySelector('#sys-next')?.focus({ preventScroll: true }), 30);
  }

  function next() {
    if (s.finished) return;
    if (index >= cases.length - 1) {
      s.finish({
        subline: 'You read each system before choosing — that is exactly how mathematicians explore a conjecture.',
        actionLabel: 'Open the recipe library',
        action: () => ctx.navigate('library'),
      });
      return;
    }
    s.advance();
    index += 1;
    renderQuestion();
  }

  function onKey(e) {
    if (s.finished || isModalOpen()) return;
    const t = e.target;
    const onButton = t && t.tagName === 'BUTTON';
    if (e.key === 'Enter') {
      if (answered) {
        e.preventDefault();
        next();
      } else if (onButton) {
        // let a focused choice handle its own Enter
        return;
      }
      return;
    }
    if (answered) return;
    const key = e.key.toLowerCase();
    let idx = -1;
    const li = ['a', 'b', 'c', 'd', 'e'].indexOf(key);
    if (li >= 0 && li < c.options.length) idx = li;
    if (['1', '2', '3', '4', '5'].includes(key)) idx = Number(key) - 1;
    if (idx >= 0 && idx < c.options.length) {
      e.preventDefault();
      choose(idx);
    }
    if (e.key === 'r' || e.key === 'R') graph.resetView();
  }
  window.addEventListener('keydown', onKey);

  renderQuestion();

  return () => {
    window.removeEventListener('keydown', onKey);
    graph.destroy();
  };
}
