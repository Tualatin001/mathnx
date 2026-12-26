/**
 * Labs hub + router for the six interactive visual labs:
 * Trig, Complex, Quaternion, Geometry, Graphs (Euler) and Number Theory.
 */
import { icon } from '../icons.js';
import { esc } from '../ui.js';
import { getState } from '../store.js';
import { LABS, labMeta } from '../labs/shared.js';
import { mountTrigLab } from '../labs/trig.js';
import { mountComplexLab } from '../labs/complex.js';
import { mountQuaternionLab } from '../labs/quaternion.js';
import { mountGeometryLab } from '../labs/geometry.js';
import { mountGraphLab } from '../labs/graphs.js';
import { mountNumberTheoryLab } from '../labs/numbertheory.js';
import { mountLinearAlgebraLab } from '../labs/linearalgebra.js';

const MOUNTS = {
  trig: mountTrigLab,
  complex: mountComplexLab,
  quaternion: mountQuaternionLab,
  geometry: mountGeometryLab,
  graphs: mountGraphLab,
  numbertheory: mountNumberTheoryLab,
  linearalgebra: mountLinearAlgebraLab,
};

function previewSVG(id) {
  const w = (inner) => `<svg viewBox="0 0 220 112" aria-hidden="true">${inner}</svg>`;
  if (id === 'trig') {
    return w(`
      <line x1="16" y1="62" x2="204" y2="62" class="pv-axis"/>
      <path d="M16 62 C40 8, 62 8, 86 62 S132 116, 156 62 S196 24, 204 46" fill="none" class="pv-curve" style="stroke:#3B63F6"/>
      <circle cx="170" cy="50" r="28" fill="none" class="pv-soft" style="stroke:#3B63F6"/>
      <line x1="170" y1="50" x2="190" y2="30" style="stroke:#FF6B4A;stroke-width:2.4;stroke-linecap:round"/>
      <line x1="170" y1="50" x2="170" y2="30" style="stroke:#0E9E7B;stroke-width:2;stroke-dasharray:3 3"/>
      <circle cx="170" cy="50" r="3" style="fill:#3B63F6"/>
      <text x="182" y="25" style="font:700 9px 'JetBrains Mono';fill:#FF6B4A">sin θ</text>`);
  }
  if (id === 'complex') {
    return w(`
      <line x1="20" y1="64" x2="204" y2="64" class="pv-axis"/><line x1="110" y1="10" x2="110" y2="102" class="pv-axis"/>
      <circle cx="110" cy="64" r="34" fill="none" class="pv-soft" style="stroke:#7A54E8"/>
      <line x1="110" y1="64" x2="150" y2="42" style="stroke:#7A54E8;stroke-width:3;stroke-linecap:round"/>
      <line x1="110" y1="64" x2="142" y2="86" style="stroke:#FF6B4A;stroke-width:2.4;stroke-linecap:round"/>
      <line x1="110" y1="64" x2="84" y2="26" style="stroke:#0E9E7B;stroke-width:2.6;stroke-linecap:round"/>
      <path d="M138 52 A34 34 0 0 0 124 34" fill="none" style="stroke:#E29212;stroke-width:2"/>
      <text x="154" y="38" style="font:700 10px 'JetBrains Mono';fill:#7A54E8">z·w</text>
      <text x="148" y="96" style="font:700 10px 'JetBrains Mono';fill:#FF6B4A">z</text>
      <text x="58" y="22" style="font:700 10px 'JetBrains Mono';fill:#0E9E7B">w</text>`);
  }
  if (id === 'quaternion') {
    return w(`
      <line x1="110" y1="58" x2="110" y2="16" class="pv-axis"/><line x1="110" y1="58" x2="186" y2="78" class="pv-axis"/><line x1="110" y1="58" x2="36" y2="80" class="pv-axis"/>
      <circle cx="110" cy="58" r="30" fill="none" class="pv-soft" style="stroke:#D6820B"/>
      <line x1="110" y1="58" x2="162" y2="42" style="stroke:#FF6B4A;stroke-width:3;stroke-linecap:round"/>
      <line x1="110" y1="58" x2="70" y2="28" style="stroke:#3B63F6;stroke-width:3;stroke-linecap:round"/>
      <path d="M156 50 Q136 16 82 30" fill="none" style="stroke:#0E9E7B;stroke-width:2.2;stroke-dasharray:4 4"/>
      <circle cx="162" cy="42" r="4" style="fill:#FF6B4A"/><circle cx="70" cy="28" r="4" style="fill:#3B63F6"/>
      <text x="166" y="34" style="font:700 9px 'JetBrains Mono';fill:#FF6B4A">v</text>
      <text x="54" y="22" style="font:700 9px 'JetBrains Mono';fill:#3B63F6">q v q*</text>`);
  }
  if (id === 'geometry') {
    return w(`
      <polygon points="40,88 180,82 96,20" fill="rgba(14,158,123,.10)" style="stroke:#0E9E7B;stroke-width:2.5;stroke-linejoin:round"/>
      <circle cx="106" cy="62" r="30" fill="none" style="stroke:#3B63F6;stroke-width:1.8;stroke-dasharray:4 4"/>
      <line x1="96" y1="20" x2="112" y2="85" style="stroke:#FF6B4A;stroke-width:2.2"/>
      <line x1="40" y1="88" x2="156" y2="46" style="stroke:#E29212;stroke-width:1.8;stroke-dasharray:4 4"/>
      <circle cx="96" cy="20" r="4" style="fill:#1A2521"/><circle cx="40" cy="88" r="4" style="fill:#1A2521"/><circle cx="180" cy="82" r="4" style="fill:#1A2521"/>
      <circle cx="112" cy="85" r="4" style="fill:#FF6B4A"/><circle cx="111" cy="63" r="4" style="fill:#3B63F6"/><circle cx="106" cy="62" r="3.5" style="fill:#0E9E7B"/>
      <text x="86" y="14" style="font:700 9px 'JetBrains Mono';fill:var(--ink)">A</text>
      <text x="28" y="102" style="font:700 9px 'JetBrains Mono';fill:var(--ink)">B</text>
      <text x="186" y="96" style="font:700 9px 'JetBrains Mono';fill:var(--ink)">C</text>`);
  }
  if (id === 'linearalgebra') {
    return w(`
      <g style="stroke:#FF6B4A;stroke-width:1.4;opacity:.35">
        <line x1="30" y1="88" x2="190" y2="20"/><line x1="70" y1="104" x2="198" y2="54"/><line x1="20" y1="42" x2="162" y2="96"/><line x1="58" y1="16" x2="190" y2="76"/>
      </g>
      <polygon points="72,78 132,50 166,82 106,106" fill="rgba(255,107,74,.14)" style="stroke:#FF6B4A;stroke-width:2.2;stroke-linejoin:round"/>
      <line x1="72" y1="78" x2="132" y2="50" style="stroke:#FF6B4A;stroke-width:3;stroke-linecap:round"/>
      <line x1="72" y1="78" x2="106" y2="106" style="stroke:#0E9E7B;stroke-width:3;stroke-linecap:round"/>
      <line x1="20" y1="78" x2="202" y2="34" style="stroke:#855CF8;stroke-width:1.8;stroke-dasharray:4 4"/>
      <circle cx="72" cy="78" r="4" style="fill:#1A2521"/>
      <text x="146" y="92" style="font:700 9px 'JetBrains Mono';fill:#FF6B4A">det · λ</text>`);
  }
  if (id === 'numbertheory') {
    return w(`
      <circle cx="110" cy="58" r="36" fill="none" style="stroke:#10B981;stroke-width:2"/>
      <g style="stroke:#10B981;stroke-width:1.6;opacity:.75">
        <line x1="110" y1="22" x2="141" y2="40"/><line x1="146" y1="58" x2="110" y2="58"/><line x1="110" y1="94" x2="79" y2="76"/><line x1="74" y1="58" x2="110" y2="58"/><line x1="110" y1="22" x2="146" y2="58"/><line x1="79" y1="76" x2="74" y2="58"/><line x1="146" y1="58" x2="110" y2="94"/><line x1="79" y1="76" x2="110" y2="22"/>
      </g>
      <g style="font:800 9px 'JetBrains Mono';fill:#10B981;text-anchor:middle">
        <circle cx="110" cy="22" r="8" style="fill:var(--panel);stroke:#10B981;stroke-width:1.8"/><text x="110" y="25">1</text>
        <circle cx="146" cy="58" r="8" style="fill:var(--panel);stroke:#10B981;stroke-width:1.8"/><text x="146" y="61">3</text>
        <circle cx="110" cy="94" r="8" style="fill:var(--panel);stroke:#10B981;stroke-width:1.8"/><text x="110" y="97">2</text>
        <circle cx="74" cy="58" r="8" style="fill:var(--panel);stroke:#10B981;stroke-width:1.8"/><text x="74" y="61">6</text>
      </g>
      <circle cx="110" cy="58" r="14" fill="rgba(16,185,129,.12)"/>
      <text x="110" y="62" text-anchor="middle" style="font:800 10px 'JetBrains Mono';fill:#10B981">×3</text>`);
  }
  return w(`
    <polygon points="110,20 172,54 172,88 110,84 48,88 48,54" fill="rgba(13,159,189,.10)" style="stroke:#0D9FBD;stroke-width:2.4;stroke-linejoin:round"/>
    <line x1="110" y1="20" x2="110" y2="84" style="stroke:#0D9FBD;stroke-width:2"/>
    <line x1="110" y1="20" x2="48" y2="88" style="stroke:#0D9FBD;stroke-width:2" opacity=".55"/>
    <line x1="110" y1="20" x2="172" y2="88" style="stroke:#0D9FBD;stroke-width:2" opacity=".55"/>
    <line x1="48" y1="54" x2="172" y2="54" style="stroke:#0D9FBD;stroke-width:2" opacity=".55"/>
    <circle cx="110" cy="20" r="4" style="fill:#E29212"/><circle cx="172" cy="54" r="4" style="fill:#0D9FBD"/><circle cx="172" cy="88" r="4" style="fill:#0D9FBD"/>
    <circle cx="110" cy="84" r="4" style="fill:#0D9FBD"/><circle cx="48" cy="88" r="4" style="fill:#0D9FBD"/><circle cx="48" cy="54" r="4" style="fill:#0D9FBD"/>
    <circle cx="110" cy="54" r="3.2" style="fill:#FF6B4A"/>
    <text x="118" y="44" style="font:700 11px 'JetBrains Mono';fill:#0D9FBD">F=3</text>
    <text x="16" y="106" style="font:700 9px 'JetBrains Mono';fill:var(--muted)">V − E + F = 2</text>`);
}

export function mountLabs(root, ctx) {
  const sub = ctx.params?.sub;
  if (sub && MOUNTS[sub]) {
    root.dataset.ownKeys = 'true';
    return MOUNTS[sub](root, ctx, labMeta(sub));
  }
  root.dataset.ownKeys = 'false';
  return renderLabsHub(root, ctx);
}

function renderLabsHub(root, ctx) {
  let destroyed = false;
  const st = getState();
  const solvedTotal = LABS.reduce((a, l) => a + (st.modes?.[l.mode]?.solved || 0), 0);
  root.innerHTML = `
    <div class="view labs-hub">
      <header class="labs-hero">
        <div class="labs-hero-copy">
          <div class="eyebrow"><span class="eyebrow-dot" style="background:var(--violet)"></span>INTERACTIVE LABS</div>
          <h1>See the structure. <em>Play with it.</em></h1>
          <p>${LABS.length} hands-on math laboratories between the trainer and the exam hall — including the new Number Theory Lab with its modular multiplication clock. Drag objects, move sliders, switch formulas and drill each idea with instant hints. Every visual is generated live in your browser — no black boxes.</p>
        </div>
        <div class="labs-hero-side">
          <div class="labs-hero-stat"><strong>${LABS.length}</strong><span>live laboratories</span></div>
          <div class="labs-hero-stat"><strong>${solvedTotal}</strong><span>lab drills solved</span></div>
          <div class="labs-hero-stat"><strong>∞</strong><span>sliders &amp; experiments</span></div>
        </div>
      </header>
      <div class="labs-grid">
        ${LABS.map((lab, i) => {
          const solved = st.modes?.[lab.mode]?.solved || 0;
          return `<article class="lab-card" style="--lc:${lab.color}; --i:${i}" data-lab="${lab.id}">
            <div class="lab-card-top">
              <span class="lab-card-ico">${icon(lab.icon, 21)}</span>
              <span class="lab-card-tag">INTERACTIVE LAB</span>
              <span class="lab-card-preview">${previewSVG(lab.id)}</span>
            </div>
            <h2>${esc(lab.title)}</h2>
            <div class="lab-card-tagline">${esc(lab.tagline)}</div>
            <p>${esc(lab.blurb)}</p>
            <ul class="lab-card-points">${lab.bullets.map((b) => `<li>${icon('check', 13, 2.4)}<span>${esc(b)}</span></li>`).join('')}</ul>
            <div class="lab-card-foot">
              <span class="lab-card-solved">${solved ? `${solved} drill${solved === 1 ? '' : 's'} solved` : 'Open &amp; explore'}</span>
              <button type="button" class="btn btn-mode" data-open-lab="${lab.id}">Open lab ${icon('arrowRight', 14)}</button>
            </div>
          </article>`;
        }).join('')}
        <aside class="lab-card lab-card-info">
          <div class="eyebrow">HOW TO USE A LAB</div>
          <h2>Explore first. <em>Then drill.</em></h2>
          <ul class="lab-card-points">
            <li>${icon('sliders', 14, 2)}<span><b>Move the controls.</b> Sliders, drag handles and toggles update every readout and formula instantly.</span></li>
            <li>${icon('function', 14, 2)}<span><b>Read the formulas.</b> Each lab shows the identity or equation that explains what you are seeing.</span></li>
            <li>${icon('bolt', 14, 2)}<span><b>Hit the drills.</b> Answers auto-check on the first try; a miss shows a hint and keeps the task open — edit and press Enter. Fields are bound to letters A, B, C…</span></li>
            <li>${icon('keyboard', 14, 2)}<span><b>Keyboard.</b> Press <kbd>1</kbd>–<kbd>7</kbd> to switch workspaces, <kbd>Esc</kbd> to return to the Labs hub, and letter keys to jump to answer fields.</span></li>
          </ul>
        </aside>
      </div>
    </div>`;

  root.querySelectorAll('[data-open-lab]').forEach((btn) => btn.addEventListener('click', () => ctx.navigate(`labs/${btn.dataset.openLab}`)));
  root.querySelectorAll('.lab-card[data-lab]').forEach((card) => card.addEventListener('click', (e) => {
    if (e.target.closest('button')) return;
    ctx.navigate(`labs/${card.dataset.lab}`);
  }));

  return () => { destroyed = true; void destroyed; };
}
