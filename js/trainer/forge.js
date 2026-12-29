/**
 * Function Forge — build a function from a base shape and stacked
 * transformation blocks until it matches the amber target curve.
 */
import { MODES, pickForgeChallenges, BASE_SHAPES, BLOCK_DEFS, buildForgeExpression } from './data.js';
import { createSession, feedbackCard } from './common.js';
import { MathWorld, makeItem } from '../math/world.js';
import { parse, compileAst, prettyMath } from '../math/parser.js';
import { GraphCanvas } from '../graph/graph-canvas.js';
import { icon } from '../icons.js';
import { isModalOpen, esc } from '../ui.js';

const PALETTE_BLOCKS = ['shiftR', 'shiftL', 'shiftU', 'shiftD', 'scaleV', 'scaleH', 'reflectX', 'reflectY'];
const PALETTE_LABELS = {
  shiftR: 'Right', shiftL: 'Left', shiftU: 'Up', shiftD: 'Down',
  scaleV: 'Stretch y', scaleH: 'Stretch x', reflectX: 'Flip x', reflectY: 'Flip y',
};

export function mountForge(root, ctx) {
  root.dataset.ownKeys = 'true';
  const meta = MODES.forge;
  const challenges = pickForgeChallenges();
  const s = createSession(root, ctx, meta, meta.total);

  let index = 0;
  let ch = challenges[0];
  let state = null;
  let graph = null;
  let world = null;
  let targetId = null;
  let userId = null;
  let hintOpen = false;

  // Persistent stage with canvas
  s.stage.innerHTML = `
    <section class="canvas-panel forge-canvas-panel" aria-label="Function graph">
      <div class="canvas-host"><canvas id="forge-canvas" aria-label="Target curve and your function"></canvas></div>
      <div class="canvas-overlay-top">
        <div class="forge-legend">
          <span><i class="sw target"></i>target curve</span>
          <span><i class="sw yours"></i>your f(x)</span>
        </div>
        <div class="canvas-tools">
          <button class="tool-btn" data-fg="zoom-in" title="Zoom in">${icon('plus', 17)}</button>
          <button class="tool-btn" data-fg="zoom-out" title="Zoom out">${icon('minus', 17)}</button>
          <button class="tool-btn" data-fg="reset" title="Reset view (R)">${icon('reset', 16)}</button>
        </div>
      </div>
      <div class="canvas-hint forge-hintbar"><span class="hint-dot"></span><span>Hover either curve to read coordinates · drag the plane to pan · scroll to zoom</span></div>
    </section>
  `;
  graph = new GraphCanvas(s.stage.querySelector('#forge-canvas'), {
    initialBounds: ch.view, fitPadding: 34, labels: true, pan: true, zoom: true,
  });
  world = new MathWorld([]);
  graph.setWorld(world);

  s.stage.querySelectorAll('[data-fg]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const a = btn.dataset.fg;
      if (a === 'zoom-in') graph.zoomBy(1.25);
      else if (a === 'zoom-out') graph.zoomBy(0.8);
      else graph.resetView();
    });
  });

  function setupWorld() {
    const targetItem = makeItem(`y = (${ch.targetExpr})`, { color: '#E29212', dash: [9, 7], lineWidth: 3.2 });
    const userItem = makeItem(`f(x) = ${buildForgeExpression(state.base, state.blocks)}`, { color: '#3B63F6', lineWidth: 3 });
    targetId = targetItem.id;
    userId = userItem.id;
    world.setItems([targetItem, userItem]);
    graph.setHomeView(ch.view, 34, true);
  }

  function loadChallenge() {
    ch = challenges[index];
    state = {
      base: 'square',
      blocks: [],
      firstChecked: false,
      solved: false,
      hintOpen: false,
      match: { pct: 0, pass: false },
      feedback: null,
    };
    hintOpen = false;
    setupWorld();
    renderPanel();
    updatePreview();
  }

  function renderPanel() {
    s.panel.innerHTML = `
      <div class="round-head">
        <div class="eyebrow">CURVE PUZZLE ${index + 1} OF ${challenges.length}</div>
        <h2 class="round-title">${esc(ch.title)}</h2>
        <p class="round-sub">${esc(ch.brief)} Stack blocks so your curve lands exactly on the amber target.</p>
      </div>

      <div class="forge-formula-card">
        <div class="formula-head">
          <span class="mini-label">YOUR FUNCTION</span>
          <span class="match-pill" id="match-pill">Match 0%</span>
        </div>
        <div class="forge-formula" id="forge-formula">f(x) = …</div>
        <div class="match-bar"><span id="match-fill"></span></div>
      </div>

      <div class="forge-section">
        <div class="block-head"><span class="mini-label">1 · Base shape</span><span class="mini-hint">pick the family</span></div>
        <div class="base-grid" id="base-grid">
          ${BASE_SHAPES.map((b) => `<button type="button" class="base-btn ${b.id === state.base ? 'is-active' : ''}" data-base="${b.id}">${esc(b.label)}</button>`).join('')}
        </div>
      </div>

      <div class="forge-section">
        <div class="block-head"><span class="mini-label">2 · Stack transforms</span><span class="mini-hint">applied top to bottom</span></div>
        <div class="forge-stack" id="forge-stack"></div>
        <div class="forge-palette" id="forge-palette">
          ${PALETTE_BLOCKS.map((id) => {
            const d = BLOCK_DEFS[id];
            return `<button type="button" class="palette-btn group-${d.group}" data-block="${id}" title="${esc(d.label)}"><span class="pal-arrow">${d.arrow}</span><span>${esc(PALETTE_LABELS[id])}</span></button>`;
          }).join('')}
        </div>
      </div>

      <div id="forge-feedback"></div>
      <div id="forge-hint" class="forge-hint" ${state.hintOpen ? '' : 'hidden'}></div>

      <div class="forge-actions">
        <button class="btn btn-primary btn-lg" id="forge-check">Check function <kbd>Enter</kbd></button>
        <button class="btn btn-ghost btn-lg" id="forge-hint-btn">${icon('bulb', 16)} Hint</button>
        <button class="btn btn-ghost btn-icon" id="forge-reset" title="Reset this puzzle" aria-label="Reset this puzzle">${icon('reset', 16)}</button>
      </div>
      <div class="round-foot-note">${icon('keyboard', 15)}<span>Click a transform to stack it, then edit its number. <kbd>Enter</kbd> checks. <kbd>H</kbd> toggles a hint.</span></div>
    `;

    s.panel.querySelector('#base-grid').addEventListener('click', (e) => {
      const btn = e.target.closest('[data-base]');
      if (!btn || state.solved) return;
      state.base = btn.dataset.base;
      s.panel.querySelectorAll('.base-btn').forEach((b) => b.classList.toggle('is-active', b.dataset.base === state.base));
      updatePreview();
    });

    s.panel.querySelector('#forge-palette').addEventListener('click', (e) => {
      const btn = e.target.closest('[data-block]');
      if (!btn || state.solved) return;
      const id = btn.dataset.block;
      const def = BLOCK_DEFS[id];
      state.blocks.push({ type: id, value: def.default });
      renderStack();
      if (def.hasValue) {
        const inputs = s.panel.querySelectorAll('.stack-value input');
        const last = inputs[inputs.length - 1];
        if (last) { last.focus({ preventScroll: true }); last.select(); }
      }
      updatePreview();
    });

    const stackEl = s.panel.querySelector('#forge-stack');
    stackEl.addEventListener('click', (e) => {
      const btn = e.target.closest('[data-remove]');
      if (!btn || state.solved) return;
      state.blocks.splice(Number(btn.dataset.remove), 1);
      renderStack();
      updatePreview();
    });
    stackEl.addEventListener('input', (e) => {
      const inp = e.target.closest('.stack-value input');
      if (!inp || state.solved) return;
      const idx = Number(inp.dataset.idx);
      const block = state.blocks[idx];
      if (!block) return;
      const def = BLOCK_DEFS[block.type];
      let v = parseFloat(inp.value);
      if (!Number.isFinite(v)) { inp.classList.add('is-invalid'); return; }
      if (def.group === 'scale') {
        if (v <= 0) { inp.classList.add('is-invalid'); return; }
      } else if (v < 0) {
        inp.classList.add('is-invalid'); return;
      }
      inp.classList.remove('is-invalid');
      block.value = v;
      updatePreview();
    });
    stackEl.addEventListener('focusout', (e) => {
      const inp = e.target.closest('.stack-value input');
      if (!inp) return;
      const idx = Number(inp.dataset.idx);
      const block = state.blocks[idx];
      if (block) inp.value = formatNum(block.value);
      inp.classList.remove('is-invalid');
    });

    s.panel.querySelector('#forge-check').addEventListener('click', handleCheckOrNext);
    s.panel.querySelector('#forge-hint-btn').addEventListener('click', toggleHint);
    s.panel.querySelector('#forge-reset').addEventListener('click', resetPuzzle);
    renderStack();
    renderHint();
    renderFeedback();
    updateCheckLabel();
  }

  function renderStack() {
    const stackEl = s.panel.querySelector('#forge-stack');
    if (!stackEl) return;
    if (!state.blocks.length) {
      stackEl.innerHTML = `<div class="stack-empty">${icon('layers', 16)}<span>No transforms yet — your curve is the plain base shape. Add a block from the tray below.</span></div>`;
      return;
    }
    stackEl.innerHTML = state.blocks.map((b, i) => {
      const d = BLOCK_DEFS[b.type];
      return `
        <div class="stack-block group-${d.group}" data-idx="${i}">
          <span class="stack-num">${i + 1}</span>
          <span class="stack-arrow">${d.arrow}</span>
          <span class="stack-label">${esc(d.label)}</span>
          ${d.hasValue ? `<label class="stack-value"><span>${d.group === 'scale' ? '×' : 'by'}</span><input type="number" inputmode="decimal" step="0.25" data-idx="${i}" value="${formatNum(b.value)}" aria-label="${esc(d.label)} amount"></label>` : `<span class="stack-novalue">flip it</span>`}
          <button type="button" class="stack-remove" data-remove="${i}" title="Remove block" aria-label="Remove block">${icon('x', 14)}</button>
        </div>`;
    }).join('');
  }

  function formatNum(v) {
    const r = Math.round(Number(v) * 1000) / 1000;
    return String(Object.is(r, -0) ? 0 : r);
  }

  function renderHint() {
    const el = s.panel.querySelector('#forge-hint');
    if (!el) return;
    el.hidden = !state.hintOpen;
    el.innerHTML = state.hintOpen ? `${icon('bulb', 16)}<span><strong>Hint:</strong> ${esc(ch.hint)}</span>` : '';
    const btn = s.panel.querySelector('#forge-hint-btn');
    if (btn) btn.classList.toggle('is-active', state.hintOpen);
  }

  function toggleHint() {
    state.hintOpen = !state.hintOpen;
    renderHint();
  }

  function updatePreview() {
    const expr = buildForgeExpression(state.base, state.blocks);
    world.setText(userId, `f(x) = ${expr}`);
    const formulaEl = s.panel.querySelector('#forge-formula');
    if (formulaEl) formulaEl.innerHTML = `<span class="fx-prefix">f(x) =</span> ${esc(prettyMath(expr))}`;
    state.match = computeMatch(expr, ch.targetExpr, ch.view);
    const pill = s.panel.querySelector('#match-pill');
    const fill = s.panel.querySelector('#match-fill');
    if (pill) {
      pill.textContent = state.solved ? 'Exact match' : (state.match.pass ? 'Ready to check!' : `Match ${state.match.pct}%`);
      pill.className = `match-pill ${state.match.pass || state.solved ? 'is-perfect' : state.match.pct >= 70 ? 'is-close' : ''}`;
    }
    if (fill) {
      fill.style.width = `${state.match.pass ? 100 : state.match.pct}%`;
      fill.classList.toggle('is-perfect', state.match.pass || state.solved);
    }
  }

  function computeMatch(userExpr, targetExpr, view) {
    let uf, tf;
    try {
      uf = compileAst(parse(userExpr), { vars: { x: 0 }, numbers: {} });
      tf = compileAst(parse(targetExpr), { vars: { x: 0 }, numbers: {} });
    } catch {
      return { pct: 0, pass: false };
    }
    const N = 241;
    const x0 = view.xMin, x1 = view.xMax;
    let total = 0, penalty = 0, good = 0, bothFinite = 0;
    for (let i = 0; i <= N; i++) {
      const x = x0 + ((x1 - x0) * i) / N;
      let u, t;
      try { u = uf([x]); } catch { u = NaN; }
      try { t = tf([x]); } catch { t = NaN; }
      const ufOk = Number.isFinite(u), tfOk = Number.isFinite(t);
      if (!ufOk && !tfOk) continue;
      total++;
      if (!ufOk || !tfOk) { penalty += 1; continue; }
      bothFinite++;
      const diff = Math.abs(u - t);
      const denom = 0.2 + 0.055 * Math.abs(t);
      penalty += Math.min(1, diff / denom);
      if (diff <= 0.05 + 0.02 * Math.abs(t)) good++;
    }
    const pct = total ? Math.max(0, Math.min(100, Math.round((1 - penalty / total) * 100))) : 0;
    const pass = total >= 40 && bothFinite === total && good === total;
    return { pct: pass ? 100 : Math.min(pct, 99), pass };
  }

  function renderFeedback() {
    const el = s.panel.querySelector('#forge-feedback');
    if (!el) return;
    if (!state.feedback) { el.innerHTML = ''; return; }
    if (state.feedback.kind === 'success') {
      el.innerHTML = feedbackCard({
        correct: true,
        title: 'Exact match!',
        body: `Your function is <strong>f(x) = ${esc(prettyMath(buildForgeExpression(state.base, state.blocks)))}</strong>. ${ch.hint}`,
      });
    } else {
      el.innerHTML = feedbackCard({
        correct: false,
        title: 'Not a match yet',
        body: `Your curve is at <strong>${state.match.pct}%</strong>. Compare the vertex, direction, stretch or period with the amber target and adjust a block.`,
      });
    }
  }

  function updateCheckLabel() {
    const btn = s.panel.querySelector('#forge-check');
    if (!btn) return;
    const last = index >= challenges.length - 1;
    if (state.solved) btn.innerHTML = `${last ? 'See my results' : 'Next curve'} ${icon('arrowRight', 16)}<kbd>Enter</kbd>`;
    else btn.innerHTML = `${state.firstChecked ? 'Check again' : 'Check function'} <kbd>Enter</kbd>`;
    btn.classList.toggle('is-success', state.solved);
  }

  function handleCheckOrNext() {
    if (s.finished) return;
    if (state.solved) { nextChallenge(); return; }
    const pass = state.match.pass;
    if (!state.firstChecked) {
      state.firstChecked = true;
      s.record(pass, pass ? meta.xp : 0);
    }
    if (pass) {
      state.solved = true;
      state.feedback = { kind: 'success' };
      graph.setShowLabels(true);
      const f = s.panel.querySelector('#forge-feedback');
      updateCheckLabel();
      renderFeedback();
      const pill = s.panel.querySelector('#match-pill');
      if (pill) { pill.textContent = 'Exact match'; pill.className = 'match-pill is-perfect'; }
      const fill = s.panel.querySelector('#match-fill');
      if (fill) { fill.style.width = '100%'; fill.classList.add('is-perfect'); }
      s.panel.querySelector('#forge-check')?.focus({ preventScroll: true });
      void f;
    } else {
      state.feedback = { kind: 'fail' };
      renderFeedback();
      const btn = s.panel.querySelector('#forge-check');
      if (btn) btn.innerHTML = 'Check again <kbd>Enter</kbd>';
    }
  }

  function resetPuzzle() {
    if (state.solved) return;
    state.base = 'square';
    state.blocks = [];
    state.feedback = null;
    s.panel.querySelectorAll('.base-btn').forEach((b) => b.classList.toggle('is-active', b.dataset.base === 'square'));
    renderStack();
    renderFeedback();
    updatePreview();
  }

  function nextChallenge() {
    if (s.finished) return;
    if (index >= challenges.length - 1) {
      s.finish({
        subline: 'You built every curve from basic shapes and transformations — that is function fluency.',
        actionLabel: 'Open Graph Studio',
        action: () => ctx.navigate('studio'),
      });
      return;
    }
    s.advance();
    index += 1;
    loadChallenge();
  }

  function onKey(e) {
    if (s.finished || isModalOpen()) return;
    const t = e.target;
    const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT');
    if (e.key === 'Enter') {
      const onButton = t && t.tagName === 'BUTTON';
      if (onButton && !t.closest('#forge-check')) return;
      e.preventDefault();
      handleCheckOrNext();
      return;
    }
    if (e.key === 'h' || e.key === 'H') { e.preventDefault(); toggleHint(); return; }
    if (typing) return;
    if (e.key === 'r' || e.key === 'R') graph.resetView();
    if (e.key === '+' || e.key === '=') graph.zoomBy(1.2);
    if (e.key === '-' || e.key === '_') graph.zoomBy(0.8);
  }
  window.addEventListener('keydown', onKey);

  loadChallenge();

  return () => {
    window.removeEventListener('keydown', onKey);
    if (graph) graph.destroy();
  };
}
