/**
 * Graph Studio — a live expression list beside an interactive graphing canvas.
 */
import { MathWorld, makeItem, PALETTE, fmt } from '../math/world.js';
import { PRESETS, getPreset, clonePresetItems } from '../data/presets.js';
import { GraphCanvas } from '../graph/graph-canvas.js';
import { icon } from '../icons.js';
import { esc, toast, openColorPopover, openModal, closeModal, isModalOpen } from '../ui.js';

/** Preserved across route changes so work is never lost. */
const memory = {
  items: null,
  presetId: null,
  title: null,
  category: null,
  edited: false,
  home: null,
  view: null,
  showGrid: true,
};

const CAT_ICON = {
  'Orbits & Motion': 'orbit',
  Geometry: 'shapes',
  Curves: 'function',
  Symmetry: 'star',
  Functions: 'function',
};
const CAT_COLOR = {
  'Orbits & Motion': '#3B63F6',
  Geometry: '#0E9E7B',
  Curves: '#855CF8',
  Symmetry: '#FF6B4A',
  Functions: '#0E9E7B',
};

function sliderDecimals(step) {
  if (!(step > 0)) return 2;
  if (step >= 1) return 0;
  if (step >= 0.1) return 1;
  if (step >= 0.01) return 2;
  return 3;
}

export function mountStudio(root, ctx) {
  let destroyed = false;
  let world = null;
  let graph = null;
  let unsubWorld = null;
  let presetId = null;
  let title = null;
  let category = null;
  let edited = false;
  let showGrid = memory.showGrid !== false;
  let menuOpen = false;

  root.innerHTML = `
    <div class="view studio-view">
      <section class="expr-panel" aria-label="Expressions">
        <header class="expr-head">
          <div class="expr-title-wrap">
            <div class="eyebrow">GRAPH STUDIO</div>
            <h1 class="expr-title">Expressions <span class="count-badge" id="expr-count">0</span></h1>
          </div>
          <div class="expr-head-actions">
            <button class="btn btn-ghost btn-sm" id="new-btn" title="Start a blank graph">New</button>
            <button class="btn btn-primary btn-sm" id="add-btn" title="Add an expression (N)">${icon('plus', 15, 2.2)} Add</button>
          </div>
        </header>
        <p class="expr-hint">Type functions, equations, points or shapes — every line draws itself live.</p>
        <div class="expr-list" id="expr-list"></div>
        <footer class="expr-foot">
          <button class="syntax-btn" id="syntax-btn">${icon('keyboard', 15)}<span>Syntax & shortcuts</span></button>
          <span class="kbd-hint"><kbd>Space</kbd> play · <kbd>R</kbd> reset</span>
        </footer>
      </section>

      <section class="canvas-panel" aria-label="Graph canvas">
        <div class="canvas-host"><canvas id="studio-canvas" aria-label="Graph of expressions"></canvas></div>

        <div class="canvas-overlay-top">
          <button class="preset-chip" id="preset-chip" aria-haspopup="true" aria-expanded="false"></button>
          <div class="canvas-tools" role="toolbar" aria-label="Canvas controls">
            <button class="tool-btn" data-act="zoom-in" title="Zoom in (+)">${icon('plus', 17)}</button>
            <button class="tool-btn" data-act="zoom-out" title="Zoom out (−)">${icon('minus', 17)}</button>
            <span class="tool-sep"></span>
            <button class="tool-btn" data-act="reset" title="Reset view (R)">${icon('reset', 16)}</button>
            <button class="tool-btn is-active" data-act="grid" id="grid-btn" title="Toggle grid (G)">${icon('grid', 16)}</button>
          </div>
        </div>

        <div class="recipes-menu" id="recipes-menu" hidden></div>

        <div class="canvas-hint" id="canvas-hint">
          <span class="hint-dot"></span>
          <span id="canvas-hint-text">Drag points or pan the plane · scroll to zoom · click a swatch to recolour</span>
        </div>

        <div class="canvas-dock">
          <div class="cursor-readout" id="cursor-readout"><span>x</span> 0.00 <i>·</i> <span>y</span> 0.00</div>
          <div class="transport" id="transport">
            <button class="transport-btn" id="play-btn" title="Play / pause animation (Space)">${icon('play', 16)}</button>
            <span class="transport-label" id="play-label">Play</span>
          </div>
          <div class="scale-readout" id="scale-readout">100%</div>
        </div>
      </section>
    </div>
  `;

  const listEl = root.querySelector('#expr-list');
  const countEl = root.querySelector('#expr-count');
  const chipEl = root.querySelector('#preset-chip');
  const recipesEl = root.querySelector('#recipes-menu');
  const hintTextEl = root.querySelector('#canvas-hint-text');
  const cursorEl = root.querySelector('#cursor-readout');
  const playBtn = root.querySelector('#play-btn');
  const playLabel = root.querySelector('#play-label');
  const transportEl = root.querySelector('#transport');
  const scaleEl = root.querySelector('#scale-readout');
  const gridBtn = root.querySelector('#grid-btn');
  const canvas = root.querySelector('#studio-canvas');

  // -------------------------------------------------------------------------
  // Canvas
  // -------------------------------------------------------------------------
  graph = new GraphCanvas(canvas, {
    initialBounds: { xMin: -7, xMax: 7, yMin: -5, yMax: 5 },
    fitPadding: 32,
    labels: true,
  });
  graph.setShowGrid(showGrid);
  graph.onCursor = (wp) => {
    if (!wp) {
      cursorEl.innerHTML = '<span>x</span> — <i>·</i> <span>y</span> —';
      return;
    }
    const f = (v) => fmt(v, 2).replace('-', '−');
    cursorEl.innerHTML = `<span>x</span> ${f(wp.x)} <i>·</i> <span>y</span> ${f(wp.y)}`;
  };
  graph.onPlayState = (playing) => {
    playBtn.innerHTML = icon(playing ? 'pause' : 'play', 16);
    playLabel.textContent = playing ? 'Pause' : 'Play';
    transportEl.classList.toggle('is-playing', playing);
  };
  graph.onViewChange = () => { if (!destroyed) updateScaleReadout(); };
  graph.onPointDragEnd = () => { markEdited(); syncRows(); };

  function updateScaleReadout() {
    const pct = Math.round((graph.view.scale / 60) * 100);
    scaleEl.textContent = `${pct}%`;
  }

  function updateTransport() {
    const animated = Boolean(world && world.hasAnimated());
    transportEl.classList.toggle('is-disabled', !animated);
    playBtn.disabled = !animated;
    playBtn.title = animated ? 'Play / pause animation (Space)' : 'No animated slider yet — open a slider’s settings to animate it';
    if (!animated) {
      graph.pause();
      playBtn.innerHTML = icon('play', 16);
      playLabel.textContent = 'Static';
      transportEl.classList.remove('is-playing');
    } else if (!graph.playing) {
      playBtn.innerHTML = icon('play', 16);
      playLabel.textContent = 'Play';
    }
  }

  // -------------------------------------------------------------------------
  // Recipe dropdown
  // -------------------------------------------------------------------------
  function renderRecipes() {
    recipesEl.innerHTML = `
      <div class="recipes-head">
        <div>
          <div class="eyebrow">RECIPES</div>
          <strong>Start from a living system</strong>
        </div>
        <button class="icon-close" id="recipes-close" aria-label="Close recipes">${icon('x', 16)}</button>
      </div>
      <div class="recipes-body">
        ${PRESETS.map((p) => `
          <button class="recipe-row ${p.id === presetId ? 'is-current' : ''}" data-preset="${p.id}">
            <span class="recipe-ico" style="--c:${CAT_COLOR[p.category] || '#3B63F6'}">${icon(CAT_ICON[p.category] || 'function', 17)}</span>
            <span class="recipe-copy">
              <strong>${esc(p.title)}</strong>
              <small>${esc(p.category)} · ${p.items.length} lines</small>
            </span>
            ${p.autoplay ? `<span class="recipe-live">live</span>` : ''}
          </button>
        `).join('')}
      </div>
      <button class="recipes-all" id="recipes-all">Browse the full recipe library ${icon('arrowRight', 15)}</button>
    `;
    recipesEl.querySelector('#recipes-close')?.addEventListener('click', () => toggleMenu(false));
    recipesEl.querySelector('#recipes-all')?.addEventListener('click', () => {
      toggleMenu(false);
      ctx.navigate('library');
    });
    recipesEl.querySelectorAll('.recipe-row').forEach((btn) => {
      btn.addEventListener('click', () => {
        toggleMenu(false);
        loadPreset(btn.dataset.preset);
      });
    });
  }

  function toggleMenu(open = !menuOpen) {
    if (open) renderRecipes();
    menuOpen = open;
    recipesEl.hidden = !open;
    chipEl.setAttribute('aria-expanded', String(open));
    chipEl.classList.toggle('is-open', open);
  }

  function updateChip() {
    const label = title || 'Untitled graph';
    const cat = category || 'Custom graph';
    const color = CAT_COLOR[category] || '#64748B';
    chipEl.innerHTML = `
      <span class="chip-mark" style="--c:${color}">${icon(CAT_ICON[category] || 'function', 15)}</span>
      <span class="chip-copy"><strong>${esc(label)}</strong><small>${category ? `${esc(cat)}${edited ? ' · edited' : ''}` : (title === 'Custom graph' ? 'Editable graph' : 'Blank canvas')}</small></span>
      ${icon('chevronDown', 15)}
    `;
    hintTextEl.textContent = category === 'Orbits & Motion'
      ? 'Play the system, drag sliders, or edit any line · scroll to zoom · drag the plane to pan'
      : category === 'Geometry'
        ? 'Drag any point, centre, endpoint or vector — intersections and formulas update live · scroll to zoom'
        : 'Drag points or pan the plane · scroll to zoom · click a swatch to recolour';
  }

  // -------------------------------------------------------------------------
  // Expression list
  // -------------------------------------------------------------------------
  function syncChipTitle() {
    if (presetId) {
      const p = getPreset(presetId);
      title = p.title; category = p.category;
    } else {
      title = world.items.some((it) => it.text.trim()) ? 'Custom graph' : 'Untitled graph';
      category = null;
    }
    updateChip();
  }

  function markEdited() {
    if (!edited) { edited = true; updateChip(); }
  }

  function buildRow(item) {
    const row = document.createElement('div');
    row.className = 'expr-item';
    row.dataset.id = item.id;
    row.innerHTML = `
      <button class="expr-swatch" type="button" title="Change colour" aria-label="Change colour"></button>
      <div class="expr-main">
        <textarea class="expr-input" rows="1" spellcheck="false" autocomplete="off" autocorrect="off" autocapitalize="off" aria-label="Expression" placeholder="Type an expression… e.g. y = sin(x)"></textarea>
        <div class="expr-msg" hidden></div>
        <div class="expr-derived" hidden></div>
        <div class="slider-wrap" hidden>
          <input class="slider-range" type="range" aria-label="Slider value">
          <input class="slider-value" type="number" inputmode="decimal" aria-label="Slider numeric value">
          <button class="slider-gear" type="button" title="Slider settings" aria-label="Slider settings">${icon('sliders', 15)}</button>
        </div>
        <div class="slider-settings" hidden>
          <label><span>min</span><input type="number" data-set="min" step="any"></label>
          <label><span>max</span><input type="number" data-set="max" step="any"></label>
          <label><span>step</span><input type="number" data-set="step" step="any" min="0.0001"></label>
          <label><span>speed</span><input type="number" data-set="speed" step="any" min="0"></label>
          <label class="setting-check"><input type="checkbox" data-set="animate"><span>Animate on play</span></label>
          <label class="setting-check"><input type="checkbox" data-set="loop"><span>Loop (off = bounce)</span></label>
        </div>
      </div>
      <div class="expr-actions">
        <button class="row-btn eye-btn" type="button" title="Hide / show">${icon('eye', 16)}</button>
        <button class="row-btn del-btn" type="button" title="Delete expression">${icon('trash', 16)}</button>
      </div>
    `;

    const input = row.querySelector('.expr-input');
    const swatch = row.querySelector('.expr-swatch');
    const eyeBtn = row.querySelector('.eye-btn');
    const delBtn = row.querySelector('.del-btn');
    const range = row.querySelector('.slider-range');
    const valueInput = row.querySelector('.slider-value');
    const gear = row.querySelector('.slider-gear');
    const settings = row.querySelector('.slider-settings');

    swatch.addEventListener('click', (e) => {
      e.stopPropagation();
      openColorPopover(swatch, PALETTE, item.color, (color) => {
        world.setColor(item.id, color);
        markEdited();
      });
    });

    input.addEventListener('input', () => {
      autoGrow(input);
      world.setText(item.id, input.value);
      markEdited();
    });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        const idx = world.items.findIndex((it) => it.id === item.id);
        const newItem = makeItem('', { color: PALETTE[(world.items.length) % PALETTE.length] });
        world.items.splice(idx + 1, 0, newItem);
        world.recompile();
        world.emit();
        renderList();
        focusRow(newItem.id);
        markEdited();
      } else if (e.key === 'Escape') {
        input.blur();
      }
      e.stopPropagation();
    });
    input.addEventListener('blur', () => { queueMicrotask(syncRows); });

    eyeBtn.addEventListener('click', () => { world.toggleHidden(item.id); });
    delBtn.addEventListener('click', () => {
      world.removeItem(item.id);
      if (presetId) markEdited();
      else syncChipTitle();
    });

    range.addEventListener('input', () => {
      world.updateSliderValue(item.id, parseFloat(range.value));
      markEdited();
    });
    valueInput.addEventListener('input', () => {
      const v = parseFloat(valueInput.value);
      if (Number.isFinite(v)) { world.updateSliderValue(item.id, v); markEdited(); }
    });
    valueInput.addEventListener('blur', () => { queueMicrotask(syncRows); });
    valueInput.addEventListener('keydown', (e) => e.stopPropagation());

    gear.addEventListener('click', (e) => {
      e.stopPropagation();
      const willOpen = settings.hidden;
      settings.hidden = !willOpen;
      gear.classList.toggle('is-active', willOpen);
      if (willOpen) {
        const s = world.getItem(item.id)?.slider;
        if (s) {
          settings.querySelector('[data-set="min"]').value = s.min;
          settings.querySelector('[data-set="max"]').value = s.max;
          settings.querySelector('[data-set="step"]').value = s.step;
          settings.querySelector('[data-set="speed"]').value = s.speed;
          settings.querySelector('[data-set="animate"]').checked = s.animate;
          settings.querySelector('[data-set="loop"]').checked = s.loop;
        }
      }
    });
    settings.querySelectorAll('input').forEach((inp) => {
      inp.addEventListener('change', () => {
        const patch = {};
        settings.querySelectorAll('input[data-set]').forEach((el) => {
          const key = el.dataset.set;
          if (el.type === 'checkbox') patch[key] = el.checked;
          else if (el.value !== '' && Number.isFinite(parseFloat(el.value))) patch[key] = parseFloat(el.value);
        });
        if (patch.min !== undefined && patch.max !== undefined && patch.max <= patch.min) {
          toast('Max must be greater than min', 'error');
          return;
        }
        world.updateSliderMeta(item.id, patch);
        markEdited();
        updateTransport();
        syncRows();
      });
      inp.addEventListener('keydown', (e) => e.stopPropagation());
    });

    return row;
  }

  let rebuilding = false;
  function renderList() {
    rebuilding = true;
    listEl.innerHTML = '';
    for (const item of world.items) listEl.appendChild(buildRow(item));
    rebuilding = false;
    syncRows(false);
  }

  function syncRows(allowRebuild = true) {
    if (!world || rebuilding) return;
    const rows = [...listEl.children];
    if (rows.length !== world.items.length || rows.some((r, i) => r.dataset.id !== world.items[i].id)) {
      if (allowRebuild) renderList();
      return;
    }
    countEl.textContent = String(world.items.filter((it) => it.text.trim()).length);
    for (const row of rows) {
      const item = world.getItem(row.dataset.id);
      if (item) syncRow(row, item, world.getInfo(item.id) || {});
    }
    // keep an empty row available
    if (!world.items.length) {
      // nothing to show; users can press Add
    }
  }

  function syncRow(row, item, info) {
    row.style.setProperty('--expr-color', item.color);
    row.classList.toggle('is-hidden', Boolean(item.hidden));
    row.classList.toggle('has-error', Boolean(info.error));
    row.classList.toggle('is-number', info.kind === 'number');
    row.classList.toggle('is-empty', info.kind === 'empty' && !info.error);

    const input = row.querySelector('.expr-input');
    if (document.activeElement !== input && input.value !== item.text) input.value = item.text;
    autoGrow(input);

    const msg = row.querySelector('.expr-msg');
    if (info.error) {
      msg.hidden = false;
      msg.innerHTML = `${icon('info', 13)}<span>${esc(info.error)}</span>`;
    } else {
      msg.hidden = true;
      msg.innerHTML = '';
    }

    const derived = row.querySelector('.expr-derived');
    const wrap = row.querySelector('.slider-wrap');
    const isSlider = info.kind === 'number' && info.direct && item.slider && !info.error;
    if (isSlider) {
      derived.hidden = true;
      wrap.hidden = false;
      wrap.classList.toggle('is-animating', Boolean(item.slider.animate));
      const pad = Math.min(4, Math.max(0, Math.floor(-Math.log10(item.slider.step || 0.1))));
      void pad;
      const range = row.querySelector('.slider-range');
      const valueInput = row.querySelector('.slider-value');
      range.min = item.slider.min;
      range.max = item.slider.max;
      range.step = item.slider.step;
      if (document.activeElement !== range) range.value = item.slider.value;
      const pct = ((item.slider.value - item.slider.min) / (item.slider.max - item.slider.min || 1)) * 100;
      range.style.setProperty('--pct', `${clampPct(pct)}%`);
      range.setAttribute('aria-valuetext', fmt(item.slider.value, 2));
      valueInput.step = item.slider.step;
      if (document.activeElement !== valueInput) {
        const d = sliderDecimals(item.slider.step);
        valueInput.value = formatSliderValue(item.slider.value, d);
      }
      valueInput.title = item.slider.animate ? 'Animated slider — click the sliders icon for settings' : 'Click the sliders icon for range, speed and animation';
    } else {
      wrap.hidden = true;
      let meta = '';
      if (info.kind === 'number' && !info.error && info.value !== undefined) {
        meta = `${info.name} = ${fmt(info.value, 4)}`;
      } else if (info.kind === 'geometry' && info.meta && !info.error) {
        const t = info.object?.type;
        if (t && t !== 'point') meta = info.meta;
      }
      if (meta) {
        derived.hidden = false;
        derived.textContent = meta;
      } else {
        derived.hidden = true;
        derived.textContent = '';
      }
    }

    const eyeBtn = row.querySelector('.eye-btn');
    if (info.kind === 'number' || info.kind === 'empty') {
      eyeBtn.style.visibility = 'hidden';
    } else {
      eyeBtn.style.visibility = '';
      eyeBtn.innerHTML = icon(item.hidden ? 'eyeOff' : 'eye', 16);
      eyeBtn.title = item.hidden ? 'Show on graph' : 'Hide from graph';
    }
  }

  function focusRow(id) {
    const row = listEl.querySelector(`[data-id="${CSS.escape(id)}"]`);
    if (!row) return;
    row.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
    const inp = row.querySelector('.expr-input');
    setTimeout(() => { inp.focus({ preventScroll: true }); }, 20);
  }

  function addRowAfterLast() {
    if (!world) return;
    if (!world.items.length) {
      world.addItem('');
    } else {
      const last = world.items[world.items.length - 1];
      if (!last.text.trim()) {
        // reuse the trailing empty row
        focusRow(last.id);
        return;
      }
      world.addItem('');
    }
    renderList();
    const last = world.items[world.items.length - 1];
    if (last) focusRow(last.id);
    markEdited();
  }

  // -------------------------------------------------------------------------
  // World binding & presets
  // -------------------------------------------------------------------------
  function bindWorld(nextWorld) {
    if (unsubWorld) unsubWorld();
    world = nextWorld;
    unsubWorld = world.subscribe((evt) => {
      if (destroyed) return;
      if (evt.type === 'tick') {
        queueMicrotask(() => { if (!destroyed) syncRows(); });
        return;
      }
      syncRows();
      updateTransport();
      syncChipTitleIfCustom();
    });
    graph.setWorld(world);
    renderList();
    updateTransport();
  }

  function syncChipTitleIfCustom() {
    if (!presetId) {
      title = world.items.some((it) => it.text.trim()) ? 'Custom graph' : 'Untitled graph';
      category = null;
      updateChip();
    }
  }

  function loadPreset(id, { silent = false } = {}) {
    const p = getPreset(id);
    presetId = p.id;
    edited = false;
    showGrid = true;
    graph.setShowGrid(true);
    gridBtn.classList.add('is-active');
    const items = clonePresetItems(p).map((it) => ({ ...it, id: undefined }));
    const newItems = items.map((it) => makeItem(it.text, {
      color: it.color, hidden: it.hidden, dash: it.dash, lineWidth: it.lineWidth, pointRadius: it.pointRadius,
      slider: it.slider, ...(it.t0 !== undefined ? { t0: it.t0, t1: it.t1 } : {}),
    }));
    bindWorld(new MathWorld(newItems));
    title = p.title; category = p.category;
    updateChip();
    graph.setHomeView(p.view, 34, true);
    updateScaleReadout();
    if (p.autoplay && world.hasAnimated()) {
      graph.play();
    } else {
      graph.pause();
      updateTransport();
    }
    if (!silent) ctx.toast?.(`Loaded “${p.title}” — edit any line to make it yours`, 'info');
  }

  function loadBlank(skipRender = false) {
    presetId = null; edited = true; title = 'Untitled graph'; category = null;
    const blank = [makeItem('', { color: PALETTE[0] })];
    bindWorld(new MathWorld(blank));
    graph.setHomeView({ xMin: -7, xMax: 7, yMin: -5, yMax: 5 }, 32, true);
    updateChip();
    updateScaleReadout();
    if (!skipRender) {
      renderList();
      focusRow(world.items[0].id);
    }
    ctx.replaceHash?.('studio');
  }

  function confirmNew() {
    const hasWork = world.items.some((it) => it.text.trim());
    if (!hasWork) { loadBlank(); return; }
    openModal(`
      <div class="confirm-card">
        <div class="confirm-icon">${icon('spark', 22)}</div>
        <h2 id="confirm-title">Start a blank graph?</h2>
        <p>This clears the current expressions. If you loaded a recipe, you can bring it back any time from the recipe menu.</p>
        <div class="confirm-actions">
          <button class="btn btn-ghost" data-confirm="cancel">Keep editing</button>
          <button class="btn btn-primary" data-confirm="ok">Start fresh</button>
        </div>
      </div>
    `, {
      className: 'modal-confirm', labelledBy: 'confirm-title',
      onMount: (card) => {
        card.querySelector('[data-confirm="cancel"]').addEventListener('click', closeModal);
        card.querySelector('[data-confirm="ok"]').addEventListener('click', () => { closeModal(); loadBlank(); });
      },
    });
  }

  // -------------------------------------------------------------------------
  // Restore or load
  // -------------------------------------------------------------------------
  const queryPreset = ctx.params?.preset;
  if (queryPreset) {
    history.replaceState(null, '', '#/studio');
    renderRecipes();
    loadPresetSilently(queryPreset);
  } else if (ctx.params?.blank) {
    history.replaceState(null, '', '#/studio');
    renderRecipes();
    loadBlank(true);
    setTimeout(() => focusRow(world.items[0].id), 60);
  } else if (memory.items && memory.items.length) {
    presetId = memory.presetId;
    edited = memory.edited;
    showGrid = memory.showGrid !== false;
    graph.setShowGrid(showGrid);
    gridBtn.classList.toggle('is-active', showGrid);
    const restored = memory.items.map((it) => {
      const item = makeItem(it.text, {
        id: it.id, color: it.color, hidden: it.hidden, dash: it.dash,
        lineWidth: it.lineWidth, pointRadius: it.pointRadius, slider: it.slider,
      });
      if (it.slider) item.slider = { ...it.slider };
      if (it.t0 !== undefined) { item.t0 = it.t0; item.t1 = it.t1; }
      return item;
    });
    bindWorld(new MathWorld(restored));
    if (presetId) {
      const p = getPreset(presetId);
      title = p.title; category = p.category;
    } else if (edited) {
      title = 'Custom graph'; category = null;
    } else {
      title = null; category = null;
    }
    updateChip();
    graph.setHomeView(memory.home || { xMin: -7, xMax: 7, yMin: -5, yMax: 5 }, 34, false);
    if (memory.view) graph.view = { ...memory.view };
    graph.requestRender();
    updateScaleReadout();
    renderRecipes();
    if (world.hasAnimated()) graph.play(); else updateTransport();
  } else {
    renderRecipes();
    loadPresetSilently('orbit');
  }

  function loadPresetSilently(id) {
    loadPreset(id, { silent: true });
  }

  // -------------------------------------------------------------------------
  // Event bindings
  // -------------------------------------------------------------------------
  root.querySelector('#add-btn').addEventListener('click', addRowAfterLast);
  root.querySelector('#new-btn').addEventListener('click', confirmNew);
  root.querySelector('#syntax-btn').addEventListener('click', () => ctx.openHelp?.('syntax'));
  chipEl.addEventListener('click', (e) => { e.stopPropagation(); toggleMenu(); });

  root.querySelectorAll('.canvas-tools [data-act]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const act = btn.dataset.act;
      if (act === 'zoom-in') graph.zoomBy(1.25);
      else if (act === 'zoom-out') graph.zoomBy(0.8);
      else if (act === 'reset') { graph.resetView(); updateScaleReadout(); }
      else if (act === 'grid') {
        showGrid = !showGrid;
        graph.setShowGrid(showGrid);
        gridBtn.classList.toggle('is-active', showGrid);
        gridBtn.title = `Toggle grid (G) — ${showGrid ? 'on' : 'off'}`;
      }
    });
  });
  playBtn.addEventListener('click', () => {
    if (!world.hasAnimated()) {
      toast('This graph has no animated slider yet. Open a slider’s settings to turn on Animate.', 'info');
      return;
    }
    graph.togglePlay();
  });

  const onDocPointerDown = (e) => {
    if (!menuOpen) return;
    if (e.target.closest('#recipes-menu') || e.target.closest('#preset-chip')) return;
    toggleMenu(false);
  };
  document.addEventListener('pointerdown', onDocPointerDown);

  const onKeyDown = (e) => {
    if (destroyed || isModalOpen()) return;
    const t = e.target;
    const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable);
    if (e.key === 'Escape') {
      if (menuOpen) { toggleMenu(false); return; }
      if (typing) t.blur();
      return;
    }
    if (typing) return;
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    // let focused buttons/links handle their own Space/Enter activation
    if (t && t.closest && t.closest('button, a, [role="button"]') && (e.code === 'Space' || e.key === 'Enter')) return;
    if (e.code === 'Space') {
      e.preventDefault();
      if (world.hasAnimated()) graph.togglePlay();
      else toast('No animated slider yet — enable Animate in a slider’s settings.', 'info');
    } else if (e.key === 'r' || e.key === 'R') {
      graph.resetView(); updateScaleReadout();
    } else if (e.key === 'g' || e.key === 'G') {
      showGrid = !showGrid; graph.setShowGrid(showGrid);
      gridBtn.classList.toggle('is-active', showGrid);
    } else if (e.key === 'n' || e.key === 'N') {
      e.preventDefault(); addRowAfterLast();
    } else if (e.key === '/') {
      e.preventDefault();
      const inputs = [...listEl.querySelectorAll('.expr-input')];
      (inputs[inputs.length - 1] || null)?.focus();
      if (!inputs.length) addRowAfterLast();
    } else if (e.key === '+' || e.key === '=') {
      graph.zoomBy(1.25);
    } else if (e.key === '-' || e.key === '_') {
      graph.zoomBy(0.8);
    }
  };
  window.addEventListener('keydown', onKeyDown);

  // -------------------------------------------------------------------------
  // Teardown
  // -------------------------------------------------------------------------
  return function cleanup() {
    if (destroyed) return;
    destroyed = true;
    memory.items = world ? world.items.map((it) => {
      const copy = { ...it };
      if (it.slider) copy.slider = { ...it.slider };
      return copy;
    }) : null;
    memory.presetId = presetId;
    memory.edited = edited;
    memory.showGrid = showGrid;
    memory.home = graph._homeBounds ? { ...graph._homeBounds } : null;
    memory.view = { ...graph.view };
    window.removeEventListener('keydown', onKeyDown);
    document.removeEventListener('pointerdown', onDocPointerDown);
    if (unsubWorld) unsubWorld();
    if (graph) graph.destroy();
  };
}

function formatSliderValue(v, decimals) {
  if (!Number.isFinite(v)) return '0';
  return v.toFixed(decimals);
}
function clampPct(v) { return Math.max(0, Math.min(100, v)); }
function autoGrow(ta) {
  if (!ta) return;
  ta.style.height = 'auto';
  const h = Math.max(30, Math.min(160, ta.scrollHeight));
  ta.style.height = `${h}px`;
}
