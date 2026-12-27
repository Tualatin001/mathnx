/** Real periodic table explorer (118 elements, web dataset) with property heatmaps & challenges. */
import { toggleBtns, btn, statusPill, cleanupBag, C, withAlpha } from './util.js';
import { esc, fmt, icon } from '../ui.js';
import { loadData } from '../data.js';

const PROPS = {
  electronegativity: { label: 'Electronegativity', unit: '', get: (e) => e.electronegativity, display: (v) => fmt(v, 2), min: 0.7, max: 4.0 },
  density: { label: 'Density', unit: 'g/cm³', get: (e) => e.density, display: (v) => v < 0.01 ? v.toExponential(1) : fmt(v, 2), log: true, min: Math.log10(0.00008), max: Math.log10(23) },
  melt: { label: 'Melting point', unit: 'K', get: (e) => e.melt, display: (v) => `${fmt(v, 0)} K`, min: 0, max: 4000 },
  mass: { label: 'Atomic mass', unit: 'u', get: (e) => e.mass, display: (v) => fmt(v, 2), min: 1, max: 295 },
  category: { label: 'Category', get: (e) => e.category, display: (v) => v },
};

const CAT_COLORS = {
  'alkali metal': '#FF8A65',
  'alkaline earth metal': '#FFB454',
  'transition metal': '#5CC8F5',
  'post-transition metal': '#7DD3FC',
  'metalloid': '#4ADE9C',
  'nonmetal': '#A7F3D0',
  'noble gas': '#A78BFA',
  'lanthanide': '#F472B6',
  'actinide': '#FB7185',
  unknown: '#7E918B',
};

const TARGET_SYMBOLS = new Set(['H', 'He', 'Li', 'Be', 'B', 'C', 'N', 'O', 'F', 'Ne', 'Na', 'Mg', 'Al', 'Si', 'P', 'S', 'Cl', 'Ar', 'K', 'Ca', 'Fe', 'Cu', 'Zn', 'Br', 'Ag', 'I', 'Au', 'Hg', 'Pb', 'U']);

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || '#FF6B4A';
  const mode = cfg.mode || 'explore';
  const bag = cleanupBag();
  let destroyed = false;
  let solved = false;
  let status = null;
  const solve = () => { if (solved) return; solved = true; status?.set('● Correct element — keep exploring or continue', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim sim-periodic';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);
  const loading = document.createElement('div');
  loading.className = 'sim-loading';
  loading.textContent = 'Loading 118 elements…';
  root.appendChild(loading);

  let elements = [];
  let propKey = cfg.prop || 'electronegativity';
  let selectedZ = 26;
  let wrongSym = null;

  const init = async () => {
    try {
      const data = await loadData('elements');
      if (destroyed) return;
      elements = data.elements;
    } catch (e) {
      loading.textContent = 'Could not load element data.';
      return;
    }
    loading.remove();
    const top = document.createElement('div');
    top.className = 'ptable-top';
    const controls = document.createElement('div');
    controls.className = 'ptable-controls';
    if (mode === 'explore') {
      const tabs = toggleBtns(Object.entries(PROPS).map(([id, p]) => ({ id, label: p.label })), {
        active: propKey,
        onPick: (id) => { propKey = id; renderTable(); updateInspector(); },
      });
      controls.appendChild(tabs.el);
    } else if (mode === 'compare') {
      const prompt = document.createElement('div');
      prompt.className = 'ptable-prompt';
      prompt.innerHTML = `<span class="eyebrow">COMPARE</span> <strong>${esc(cfg.pair.join('  vs  '))}</strong> · property: ${esc(PROPS[propKey]?.label || propKey)}`;
      controls.appendChild(prompt);
    } else if (mode === 'find') {
      const prompt = document.createElement('div');
      prompt.className = 'ptable-prompt';
      prompt.innerHTML = `<span class="eyebrow">PERIOD ${cfg.period} · FIND THE EXTREME</span> <strong>${esc(PROPS[propKey]?.label || propKey)}</strong>`;
      controls.appendChild(prompt);
    }
    top.appendChild(controls);
    const legend = document.createElement('div');
    legend.className = 'ptable-legend';
    top.appendChild(legend);
    root.appendChild(top);
    const swipeHint = document.createElement('div');
    swipeHint.className = 'ptable-swipe-hint';
    swipeHint.textContent = 'Swipe sideways to explore all 18 columns →';
    root.appendChild(swipeHint);

    const scroll = document.createElement('div');
    scroll.className = 'ptable-scroll';
    const grid = document.createElement('div');
    grid.className = 'ptable';
    grid.setAttribute('role', 'grid');
    grid.setAttribute('aria-label', 'Periodic table of elements');
    scroll.appendChild(grid);
    root.appendChild(scroll);

    const bottom = document.createElement('div');
    bottom.className = 'ptable-bottom';
    const inspector = document.createElement('div');
    inspector.className = 'ptable-inspector';
    bottom.appendChild(inspector);
    status = statusPill(mode === 'explore' ? 'Click any element to inspect its real properties' : mode === 'compare' ? 'Click the element with the stronger pull on electrons' : 'Only period-' + cfg.period + ' elements can be selected', '');
    bottom.appendChild(status.el);
    root.appendChild(bottom);

    function renderLegend() {
      const p = PROPS[propKey];
      legend.innerHTML = '';
      if (propKey === 'category') {
        for (const [k, col] of Object.entries(CAT_COLORS)) {
          const sp = document.createElement('span');
          sp.innerHTML = `<i style="background:${col}"></i>${esc(k.replace('unknown', 'unknown'))}`;
          legend.appendChild(sp);
        }
      } else {
        const grad = propKey === 'density' ? `linear-gradient(90deg, ${withAlpha(accent, .08)}, ${accent})` : `linear-gradient(90deg, ${withAlpha(accent, .1)}, ${accent})`;
        legend.innerHTML = `<span class="ptable-scale"><b>low</b><i style="background:${grad}"></i><b>high</b></span><span class="ptable-unit">${esc(p.label)}${p.unit ? ' · ' + p.unit : ''}</span>`;
      }
    }

    function cellColor(e) {
      if (propKey === 'category') return withAlpha(CAT_COLORS[e.category] || CAT_COLORS.unknown, .24);
      const p = PROPS[propKey];
      const v = p.get(e);
      if (v == null || !Number.isFinite(v)) return 'rgba(205,228,221,.055)';
      let t;
      if (p.log) t = (Math.log10(Math.max(1e-9, v)) - p.min) / (p.max - p.min);
      else t = (v - p.min) / (p.max - p.min);
      t = Math.max(0.12, Math.min(1, t));
      return withAlpha(accent, 0.1 + t * 0.78);
    }

    function renderTable() {
      renderLegend();
      grid.innerHTML = '';
      for (const e of elements) {
        let row = e.period, col = e.group;
        if (e.z >= 57 && e.z <= 71) { row = 9; col = 4 + (e.z - 57); }
        else if (e.z >= 89 && e.z <= 103) { row = 10; col = 4 + (e.z - 89); }
        if (!col) continue;
        const cell = document.createElement('button');
        cell.type = 'button';
        cell.className = 'pt-cell';
        cell.style.gridColumn = String(col);
        cell.style.gridRow = String(row);
        cell.style.background = cellColor(e);
        cell.dataset.sym = e.symbol;
        cell.dataset.z = String(e.z);
        cell.setAttribute('aria-label', `${e.name}, atomic number ${e.z}`);
        const showLabel = TARGET_SYMBOLS.has(e.symbol) || cellColor(e) !== 'rgba(205,228,221,.055)';
        cell.innerHTML = `<span class="pt-z">${e.z}</span><strong class="pt-sym">${e.symbol}</strong>${showLabel ? `<span class="pt-name">${esc(e.name)}</span>` : ''}`;
        if (mode === 'compare' && !cfg.pair.includes(e.symbol)) cell.classList.add('is-dim');
        if (mode === 'compare' && cfg.pair.includes(e.symbol)) cell.classList.add('is-candidate');
        if (mode === 'find' && e.period !== cfg.period) cell.classList.add('is-dim');
        if (mode !== 'explore' && e.symbol === wrongSym) cell.classList.add('is-wrong');
        if (e.z === selectedZ) cell.classList.add('is-selected');
        cell.addEventListener('click', () => onCellClick(e));
        grid.appendChild(cell);
      }
      // gaps/placeholder labels for f-block
      const ph1 = document.createElement('div');
      ph1.className = 'pt-placeholder';
      ph1.style.gridColumn = '3'; ph1.style.gridRow = '6'; ph1.textContent = '57–71';
      grid.appendChild(ph1);
      const ph2 = document.createElement('div');
      ph2.className = 'pt-placeholder';
      ph2.style.gridColumn = '3'; ph2.style.gridRow = '7'; ph2.textContent = '89–103';
      grid.appendChild(ph2);
    }

    function onCellClick(e) {
      if (mode === 'explore') {
        selectedZ = e.z;
        renderTable();
        updateInspector();
        return;
      }
      if (mode === 'compare') {
        if (!cfg.pair.includes(e.symbol)) return;
        const p = PROPS[propKey];
        const pair = cfg.pair.map((sym) => elements.find((x) => x.symbol === sym));
        const values = pair.map((x) => p.get(x));
        const correctIdx = values[0] >= values[1] ? 0 : 1;
        const chosenIdx = cfg.pair.indexOf(e.symbol);
        selectedZ = e.z;
        renderTable();
        updateInspector();
        if (chosenIdx === correctIdx) {
          const winner = pair[correctIdx], loser = pair[1 - correctIdx];
          status.set(`● ${winner.name} wins: ${p.display(values[correctIdx])} vs ${p.display(values[1 - correctIdx])}`, 'is-ok');
          solve();
        } else {
          wrongSym = e.symbol;
          renderTable();
          status.set(`Not ${e.name}: ${p.get(e) != null ? fmt(p.get(e), 2) : '—'}. Compare the group and period trend and try the other element.`, 'is-warn');
        }
        return;
      }
      if (mode === 'find') {
        if (e.period !== cfg.period) {
          status.set(`That is in period ${e.period}. Focus on the highlighted period ${cfg.period} row.`, 'is-warn');
          return;
        }
        selectedZ = e.z;
        if (e.symbol === cfg.target) {
          renderTable();
          updateInspector();
          status.set(`● ${e.name} is the period-${cfg.period} maximum`, 'is-ok');
          solve();
        } else {
          wrongSym = e.symbol;
          renderTable();
          updateInspector();
          const val = PROPS[propKey].get(e);
          status.set(`${e.name} = ${val != null ? fmt(val, 2) : 'no value'}. Move toward the upper right of the period and try again.`, 'is-warn');
        }
      }
    }

    function updateInspector() {
      const e = elements.find((x) => x.z === selectedZ) || elements[0];
      const p = PROPS[propKey];
      const pv = p.get(e);
      const propLine = propKey === 'category' ? e.category : (pv != null ? `${p.display(pv)}${p.unit ? ' ' + p.unit : ''}` : 'not defined');
      inspector.innerHTML = `
        <div class="pt-insp-symbol" style="--c:${CAT_COLORS[e.category] || accent}">${esc(e.symbol)}<small>${e.z}</small></div>
        <div class="pt-insp-main">
          <div><strong>${esc(e.name)}</strong> <span class="pt-insp-cat">${esc(e.category)}</span></div>
          <div class="pt-insp-grid">
            <span><b>${esc(p.label)}</b> ${esc(propLine)}</span>
            <span><b>Mass</b> ${fmt(e.mass, 2)} u</span>
            <span><b>Group / period</b> ${e.group ?? '—'} · ${e.period}</span>
            <span><b>Phase</b> ${esc(e.phase || '—')}</span>
            <span><b>Density</b> ${e.density != null ? (e.density < 0.01 ? e.density.toExponential(1) : fmt(e.density, 2)) + ' g/cm³' : '—'}</span>
            <span><b>Electronegativity</b> ${e.electronegativity != null ? fmt(e.electronegativity, 2) : '—'}</span>
          </div>
          <code class="pt-config">${esc(e.config || '')}</code>
        </div>`;
    }

    renderTable();
    updateInspector();
  };
  init();
  return { destroy() { destroyed = true; bag.run(); } };
}
