/** Mendelian inheritance: parent genotype pickers + live Punnett square and phenotype ratio. */
import { toggleBtns, readoutRow, statusPill, cleanupBag, C } from './util.js';

const G = ['A', 'a'];
function combos(p1, p2) {
  const a1 = p1.split(''), a2 = p2.split('');
  const cells = [];
  for (const x of a1) for (const y of a2) {
    const g = [x, y].sort().join('');
    cells.push({ alleles: [x, y], genotype: g, purple: g.includes('A') });
  }
  return cells;
}
function gcd(a, b) { while (b) { [a, b] = [b, a % b]; } return a || 1; }
function ratioStr(purple, white) {
  if (purple === 0) return `0 : 1`;
  if (white === 0) return `1 : 0`;
  const g = gcd(purple, white);
  return `${purple / g} : ${white / g}`;
}

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || '#4ADE9C';
  const mode = cfg.mode || 'explore';
  const target = cfg.ratio || null;
  const bag = cleanupBag();
  let solved = false;
  let p1 = cfg.p1 || (mode === 'target' ? 'AA' : 'Aa');
  let p2 = cfg.p2 || (mode === 'target' ? 'AA' : 'Aa');
  const solve = () => { if (solved) return; solved = true; status.set('● Ratio matched — keep exploring or continue', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim sim-genetics';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);

  const controls = document.createElement('div');
  controls.className = 'sim-controls sim-gen-controls';
  const parentWrap = document.createElement('div');
  parentWrap.className = 'gen-parents';
  const mkParent = (label, initial, onChange) => {
    const box = document.createElement('div');
    box.className = 'gen-parent';
    box.innerHTML = `<div class="eyebrow">${label}</div>`;
    const tabs = toggleBtns(['AA', 'Aa', 'aa'].map((g) => ({ id: g, label: g })), {
      active: initial,
      onPick: (g) => onChange(g),
    });
    box.appendChild(tabs.el);
    return { box, tabs };
  };
  let tabs1, tabs2;
  const p1El = mkParent('Parent 1', p1, (g) => { p1 = g; tabs1.setActive(g); render(); });
  const p2El = mkParent('Parent 2', p2, (g) => { p2 = g; tabs2.setActive(g); render(); });
  tabs1 = p1El.tabs; tabs2 = p2El.tabs;
  parentWrap.append(p1El.box, p2El.box);
  controls.appendChild(parentWrap);
  root.appendChild(controls);

  const board = document.createElement('div');
  board.className = 'gen-board';
  root.appendChild(board);

  const ro = readoutRow([
    { key: 'genotypes', label: 'genotypes', value: '—', wide: true },
    { key: 'pheno', label: 'purple : white', value: '—' },
    { key: 'pct', label: 'purple share', value: '—' },
  ]);
  const status = statusPill(mode === 'target' ? `Goal: purple : white = ${ratioStr(target[0], target[1])}` : 'Choose parent genotypes to shuffle the alleles', '');
  root.append(ro.el, status.el);

  function render() {
    const cells = combos(p1, p2);
    const purple = cells.filter((c) => c.purple).length;
    const white = 4 - purple;
    const alleles1 = p1.split(''), alleles2 = p2.split('');
    board.innerHTML = `
      <div class="punnett" role="img" aria-label="Punnett square for ${p1} and ${p2}">
        <div class="pn-corner"></div>
        ${alleles2.map((a) => `<div class="pn-head">${a}</div>`).join('')}
        ${alleles1.map((a, r) => `
          <div class="pn-head pn-side">${a}</div>
          ${cells.slice(r * 2, r * 2 + 2).map((c) => `
            <div class="pn-cell ${c.purple ? 'is-purple' : 'is-white'}">
              <span class="pn-flower" aria-hidden="true">✿</span>
              <strong>${c.genotype}</strong>
              <small>${c.purple ? 'purple' : 'white'}</small>
            </div>`).join('')}
        `).join('')}
      </div>`;
    // simplify genotype count
    const counts = {};
    cells.forEach((c) => { counts[c.genotype] = (counts[c.genotype] || 0) + 1; });
    ro.set('genotypes', Object.entries(counts).map(([k, v]) => `${v} ${k}`).join(' · '));
    ro.set('pheno', `${purple} : ${white}  (${ratioStr(purple, white)})`);
    ro.set('pct', `${Math.round(purple / 4 * 100)}%`);
    if (mode === 'target' && target) {
      const sum = target[0] + target[1];
      const ok = sum > 0 && purple * sum === 4 * target[0] && white * sum === 4 * target[1];
      if (ok) {
        status.set(`● ${p1} × ${p2} gives ${ratioStr(purple, white)} — target reached`, 'is-ok');
        solve();
      } else {
        status.set(`Current ${p1} × ${p2} = ${ratioStr(purple, white)} · need ${ratioStr(target[0], target[1])}`, '');
      }
    }
  }
  render();
  return { destroy() { bag.run(); } };
}
