/** Logic gates + binary bit switches. Two linked mini-labs in one scene. */
import { toggleBtns, btn, readoutRow, statusPill, cleanupBag, C } from './util.js';
import { esc } from '../ui.js';

const GATE_DEFS = {
  AND: { fn: (a, b) => a & b, hint: '1 only when both inputs are 1' },
  OR: { fn: (a, b) => a | b, hint: '1 when at least one input is 1' },
  XOR: { fn: (a, b) => a ^ b, hint: '1 only when inputs differ' },
  NAND: { fn: (a, b) => (a & b) ? 0 : 1, hint: 'opposite of AND' },
  NOR: { fn: (a, b) => (a | b) ? 0 : 1, hint: '1 only when both inputs are 0' },
  XNOR: { fn: (a, b) => (a ^ b) ? 0 : 1, hint: '1 only when inputs match' },
};

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || '#A78BFA';
  const mode = cfg.mode || 'gates';
  const bag = cleanupBag();
  let solved = false;
  let status = null;
  const solve = () => { if (solved) return; solved = true; status.set('● Solved — keep exploring or continue', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);

  if (mode === 'bits') {
    const target = cfg.target ?? 42;
    let value = 0;
    const stage = document.createElement('div');
    stage.className = 'bits-stage';
    root.appendChild(stage);
    const controls = document.createElement('div');
    controls.className = 'sim-controls';
    const actions = document.createElement('div');
    actions.className = 'sim-actions';
    actions.append(btn('Clear bits', { iconName: 'reset', onClick: () => { value = 0; render(); } }));
    controls.appendChild(actions);
    root.appendChild(controls);
    const ro = readoutRow([
      { key: 'dec', label: 'decimal', value: '0' },
      { key: 'hex', label: 'hexadecimal', value: '0x00' },
      { key: 'bin', label: 'binary', value: '00000000', wide: true },
    ]);
    status = statusPill(`Goal: set the bits to decimal ${target}`, '');
    root.append(ro.el, status.el);

    function render() {
      stage.innerHTML = '';
      for (let i = 7; i >= 0; i--) {
        const bit = 1 << i;
        const on = (value & bit) !== 0;
        const b = document.createElement('button');
        b.type = 'button';
        b.className = 'bit' + (on ? ' is-on' : '');
        b.innerHTML = `<span class="bit-weight">${bit}</span><strong class="bit-val">${on ? 1 : 0}</strong><span class="bit-idx">bit ${i}</span>`;
        b.setAttribute('aria-pressed', String(on));
        b.setAttribute('aria-label', `Bit ${i}, value ${bit}, currently ${on ? 1 : 0}`);
        b.addEventListener('click', () => { value ^= bit; render(); });
        stage.appendChild(b);
      }
      ro.set('dec', String(value));
      ro.set('hex', '0x' + value.toString(16).toUpperCase().padStart(2, '0'));
      ro.set('bin', value.toString(2).padStart(8, '0').replace(/(.{4})/, '$1 '));
      if (value === target) {
        status.set(`● ${target} = ${value.toString(2).padStart(8, '0')}₂ — target reached`, 'is-ok');
        solve();
      } else {
        const diff = target - value;
        status.set(`Goal: ${target} · currently ${value} (${diff > 0 ? '+' : ''}${diff})`, '');
      }
    }
    render();
    return { destroy() { bag.run(); } };
  }

  // gates mode
  const targetGate = cfg.targetGate || null;
  let a = 1, b = 0;
  let gate = targetGate ? 'AND' : 'OR';
  if (mode === 'explore') gate = 'AND';

  const controls = document.createElement('div');
  controls.className = 'sim-controls logic-controls';
  const inputRow = document.createElement('div');
  inputRow.className = 'logic-inputs';
  const mkInput = (key, initial, set) => {
    const btnEl = document.createElement('button');
    btnEl.type = 'button';
    btnEl.className = 'logic-input' + (initial ? ' is-on' : '');
    btnEl.setAttribute('aria-pressed', String(Boolean(initial)));
    btnEl.innerHTML = `<span>${key}</span><strong>${initial}</strong>`;
    btnEl.addEventListener('click', () => { const next = initial ? 0 : 1; set(next); });
    return btnEl;
  };
  let inputA, inputB;
  const makeInputs = () => {
    inputRow.innerHTML = '';
    inputA = mkInput('A', a, (v) => { a = v; makeInputs(); render(); });
    inputB = mkInput('B', b, (v) => { b = v; makeInputs(); render(); });
    inputRow.append(inputA, inputB);
  };
  makeInputs();
  controls.appendChild(inputRow);
  const gateRow = document.createElement('div');
  gateRow.className = 'logic-gates';
  const gateTabs = toggleBtns(Object.keys(GATE_DEFS).map((g) => ({ id: g, label: g })), {
    active: gate,
    onPick: (g) => {
      gate = g;
      render();
      if (targetGate) {
        if (g === targetGate) {
          status.set(`● ${g} matches the rule — output 0 only when both inputs are 1`, 'is-ok');
          solve();
        } else {
          status.set(`That is ${g}: ${GATE_DEFS[g].hint}. Keep searching for NAND's rule.`, 'is-warn');
        }
      }
    },
  });
  gateRow.appendChild(gateTabs.el);
  controls.appendChild(gateRow);
  root.append(controls);

  const stage = document.createElement('div');
  stage.className = 'logic-stage';
  root.appendChild(stage);
  const ro = readoutRow([
    { key: 'out', label: 'output', value: '—' },
    { key: 'rule', label: 'rule', value: '—', wide: true },
  ]);
  status = statusPill(targetGate ? `Goal: select the gate that outputs 0 only when A=1 and B=1` : 'Flip inputs and switch gates — watch the truth table', '');
  root.append(ro.el, status.el);

  function render() {
    const out = GATE_DEFS[gate].fn(a, b);
    stage.innerHTML = `
      <svg viewBox="0 0 500 170" class="logic-svg" role="img" aria-label="Logic circuit showing inputs A and B feeding a ${gate} gate, output ${out}">
        <defs><filter id="lampglow"><feGaussianBlur stdDeviation="7" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter></defs>
        <line x1="58" y1="55" x2="188" y2="55" stroke="${a ? accent : 'rgba(205,228,221,.3)'}" stroke-width="${a ? 3 : 1.6}"/>
        <line x1="58" y1="115" x2="188" y2="115" stroke="${b ? accent : 'rgba(205,228,221,.3)'}" stroke-width="${b ? 3 : 1.6}"/>
        <circle cx="52" cy="55" r="18" fill="${a ? accent : 'rgba(205,228,221,.1)'}" stroke="${a ? accent : 'rgba(205,228,221,.35)'}" stroke-width="1.5"/>
        <text x="52" y="61" text-anchor="middle" font-size="15" font-weight="800" fill="${a ? '#0A0F12' : '#F4EFE4'}">${a}</text>
        <text x="52" y="24" text-anchor="middle" font-size="11" font-family="JetBrains Mono, monospace" fill="#7E918B">A</text>
        <circle cx="52" cy="115" r="18" fill="${b ? accent : 'rgba(205,228,221,.1)'}" stroke="${b ? accent : 'rgba(205,228,221,.35)'}" stroke-width="1.5"/>
        <text x="52" y="121" text-anchor="middle" font-size="15" font-weight="800" fill="${b ? '#0A0F12' : '#F4EFE4'}">${b}</text>
        <text x="52" y="152" text-anchor="middle" font-size="11" font-family="JetBrains Mono, monospace" fill="#7E918B">B</text>
        <rect x="188" y="42" width="142" height="86" rx="20" fill="#142126" stroke="${accent}" stroke-width="2"/>
        <text x="259" y="82" text-anchor="middle" font-size="22" font-weight="800" font-family="JetBrains Mono, monospace" fill="#F4EFE4">${esc(gate)}</text>
        <text x="259" y="104" text-anchor="middle" font-size="10" font-family="JetBrains Mono, monospace" fill="#7E918B">${a} , ${b} → ${out}</text>
        <line x1="330" y1="85" x2="410" y2="85" stroke="${out ? accent : 'rgba(205,228,221,.3)'}" stroke-width="${out ? 3 : 1.6}"/>
        <circle cx="442" cy="85" r="25" fill="${out ? accent : 'rgba(205,228,221,.08)'}" stroke="${out ? '#F4EFE4' : 'rgba(205,228,221,.32)'}" stroke-width="2" ${out ? 'filter="url(#lampglow)"' : ''}/>
        <text x="442" y="91" text-anchor="middle" font-size="18" font-weight="800" font-family="JetBrains Mono, monospace" fill="${out ? '#0A0F12' : '#7E918B'}">${out}</text>
        <text x="442" y="132" text-anchor="middle" font-size="10" font-family="JetBrains Mono, monospace" fill="#7E918B">OUTPUT</text>
      </svg>
      <div class="truth-table" role="table" aria-label="Truth table for ${gate} gate">
        <div class="tt-row tt-head"><span>A</span><span>B</span><span>${gate}</span></div>
        ${[[0,0],[0,1],[1,0],[1,1]].map(([x,y]) => {
          const o = GATE_DEFS[gate].fn(x, y);
          const cur = x === a && y === b;
          return `<div class="tt-row ${cur ? 'is-current' : ''}"><span>${x}</span><span>${y}</span><span class="tt-out ${o ? 'is-on' : ''}">${o}</span></div>`;
        }).join('')}
      </div>`;
    ro.set('out', String(out));
    ro.set('rule', GATE_DEFS[gate].hint);
    if (!targetGate && mode !== 'explore') {
      // no-op
    }
  }
  render();
  if (targetGate) {
    // ensure banner after render doesn't override status
    status.set(`Goal: select the gate that outputs 0 only when A=1 and B=1`, '');
  }
  return { destroy() { bag.run(); } };
}
