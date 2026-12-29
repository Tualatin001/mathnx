/**
 * Recipe Library — a browsable gallery of prebuilt functions and live systems,
 * each with a real rendered preview. Click any card to open it in the studio.
 */
import { PRESETS, CATEGORIES, clonePresetItems } from '../data/presets.js';
import { MathWorld } from '../math/world.js';
import { GraphCanvas } from '../graph/graph-canvas.js';
import { icon } from '../icons.js';
import { esc } from '../ui.js';

const CAT_META = {
  'Orbits & Motion': { icon: 'orbit', color: 'var(--accent)' },
  Geometry: { icon: 'shapes', color: 'var(--emerald)' },
  Curves: { icon: 'function', color: 'var(--violet)' },
  Symmetry: { icon: 'star', color: 'var(--coral)' },
  Functions: { icon: 'spark', color: 'var(--emerald)' },
};

export function mountLibrary(root, ctx) {
  let destroyed = false;
  let activeCategory = ctx.params?.category && CATEGORIES.includes(ctx.params.category) ? ctx.params.category : 'All';
  let canvases = [];

  root.innerHTML = `
    <div class="view library-view">
      <header class="library-hero">
        <div class="library-hero-copy">
          <div class="eyebrow">RECIPE LIBRARY</div>
          <h1>Start from something <em>beautiful.</em></h1>
          <p>Prebuilt curves, orbits and geometric systems — each one is just a handful of editable lines. Open a recipe, then reshape it by dragging points, moving sliders or rewriting any expression.</p>
        </div>
        <div class="library-hero-side">
          <div class="library-stat"><strong>${PRESETS.length}</strong><span>living recipes</span></div>
          <div class="library-stat"><strong>${CATEGORIES.length - 1}</strong><span>math families</span></div>
          <button class="btn btn-dark" id="library-blank">${icon('plus', 16, 2)} Blank canvas</button>
        </div>
      </header>

      <div class="library-bar">
        <div class="filter-chips" id="filter-chips" role="tablist" aria-label="Filter recipes">
          ${CATEGORIES.map((c) => `<button class="filter-chip ${c === activeCategory ? 'is-active' : ''}" data-cat="${esc(c)}" role="tab" aria-selected="${c === activeCategory}">${esc(c)}<span>${c === 'All' ? PRESETS.length : PRESETS.filter((p) => p.category === c).length}</span></button>`).join('')}
        </div>
        <div class="library-tip">${icon('mouse', 15)} Click a card to open it in Graph Studio</div>
      </div>

      <div class="recipe-grid" id="recipe-grid"></div>
    </div>
  `;

  const gridEl = root.querySelector('#recipe-grid');
  const chipsEl = root.querySelector('#filter-chips');

  function destroyCanvases() {
    for (const c of canvases) c.destroy();
    canvases = [];
  }

  function renderGrid() {
    destroyCanvases();
    if (destroyed) return;
    const list = activeCategory === 'All' ? PRESETS : PRESETS.filter((p) => p.category === activeCategory);
    gridEl.innerHTML = list.map((p, idx) => {
      const meta = CAT_META[p.category] || { icon: 'function', color: 'var(--accent)' };
      const sliders = p.items.filter((it) => it.slider).length;
      return `
        <button class="recipe-card" data-preset="${p.id}" style="--i:${idx}; --cat-color:${meta.color}" aria-label="Open ${esc(p.title)} in Graph Studio">
          <div class="recipe-preview">
            <canvas></canvas>
            <span class="recipe-cat">${icon(meta.icon, 13)} ${esc(p.category)}</span>
            ${p.autoplay ? `<span class="recipe-live"><i></i> live</span>` : ''}
          </div>
          <div class="recipe-card-body">
            <div class="recipe-card-title"><h3>${esc(p.title)}</h3><span class="recipe-open">${icon('arrowUpRight', 18)}</span></div>
            <p>${esc(p.blurb)}</p>
            <div class="recipe-card-foot">
              <span>${p.items.length} lines</span>
              <i>·</i>
              <span>${sliders} slider${sliders === 1 ? '' : 's'}</span>
              <i>·</i>
              <span>${p.category === 'Orbits & Motion' || p.category === 'Symmetry' || p.category === 'Geometry' ? 'drag & play' : 'editable'}</span>
            </div>
          </div>
        </button>
      `;
    }).join('');

    // create live previews
    gridEl.querySelectorAll('.recipe-card').forEach((card) => {
      const preset = PRESETS.find((p) => p.id === card.dataset.preset);
      const canvas = card.querySelector('canvas');
      const world = new MathWorld(clonePresetItems(preset));
      const graph = new GraphCanvas(canvas, {
        initialBounds: preset.view,
        compact: true,
        labels: false,
        axisLabels: false,
        interactive: false,
        pan: false,
        zoom: false,
        fitPadding: 14,
      });
      graph.setShowGrid(true);
      graph.setWorld(world);
      canvases.push(graph);
      card.addEventListener('click', () => ctx.navigate('studio', { preset: preset.id }));
    });
  }

  chipsEl.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-cat]');
    if (!btn) return;
    activeCategory = btn.dataset.cat;
    chipsEl.querySelectorAll('.filter-chip').forEach((c) => {
      const on = c.dataset.cat === activeCategory;
      c.classList.toggle('is-active', on);
      c.setAttribute('aria-selected', String(on));
    });
    renderGrid();
  });

  root.querySelector('#library-blank').addEventListener('click', () => {
    ctx.navigate('studio', { blank: true });
  });

  renderGrid();

  return function cleanup() {
    destroyed = true;
    destroyCanvases();
  };
}
