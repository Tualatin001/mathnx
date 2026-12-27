/**
 * Hand-built SVG diagrams for the arithmetic and number-theory sessions.
 * They use CSS classes so they adapt to the paper / midnight themes.
 */
import { esc } from '../ui.js';

const W = 640, H = 440;
const PRIME_COLORS = {
  2: '#3B63F6', 3: '#FF6B4A', 5: '#E29212', 7: '#855CF8', 11: '#0D9FBD', 13: '#E44C8C', 17: '#0E9E7B', 19: '#64748B',
};
const ROW_COLORS = ['#3B63F6', '#FF6B4A', '#0E9E7B', '#E29212', '#855CF8', '#E44C8C', '#0D9FBD', '#64748B'];
let visualUid = 0;

function wrap(inner, label) {
  return `<svg class="viz-svg" viewBox="0 0 ${W} ${H}" role="img" aria-label="${esc(label)}" preserveAspectRatio="xMidYMid meet">${inner}</svg>`;
}
function txt(x, y, content, cls = '', extra = '') {
  return `<text x="${x}" y="${y}" class="${cls}" ${extra}>${content}</text>`;
}
function rr(x, y, w, h, r, cls = '', extra = '') {
  return `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" class="${cls}" ${extra}/>`;
}

// ===========================================================================
// Mental Math diagrams
// ===========================================================================
export function mentalVisualSVG(q, revealed = false) {
  const v = q.visual;
  if (!v) return '';
  if (v.type === 'line') return lineSVG(v, revealed, q);
  if (v.type === 'groups') return groupsSVG(v, revealed, q);
  if (v.type === 'array') return arraySVG(v.rows, v.cols, revealed, v, q);
  if (v.type === 'square') return squareSVG(v, revealed, q);
  if (v.type === 'divide') return divideSVG(v, revealed, q);
  if (v.type === 'percent') return percentSVG(v, revealed, q);
  return '';
}

function lineSVG(v, revealed, q) {
  const [lo, hi] = v.domain;
  const x0 = 64, x1 = 588, axisY = 300;
  const X = (val) => x0 + ((val - lo) / (hi - lo)) * (x1 - x0);
  const sx = X(v.start), ex = X(v.answer);
  const step = hi <= 100 ? 10 : hi <= 250 ? 20 : 50;
  let g = '';
  // axis
  g += `<line x1="${x0 - 12}" y1="${axisY}" x2="${x1 + 16}" y2="${axisY}" class="s-ink axis-line"/>`;
  g += `<path d="M${x1 + 16} ${axisY} l-9 -5 v10 z" class="ink"/>`;
  for (let t = lo; t <= hi + 1e-9; t += step) {
    const x = X(t);
    g += `<line x1="${x}" y1="${axisY - 7}" x2="${x}" y2="${axisY + 7}" class="s-ink tick-line"/>`;
    g += txt(x, axisY + 34, String(t), 'mono muted tick-label', 'text-anchor="middle"');
  }
  // arc
  const mx = (sx + ex) / 2;
  const lift = Math.min(88, 46 + Math.abs(ex - sx) * 0.26);
  const cy = axisY - 2 * lift;
  g += `<path d="M${sx} ${axisY - 14} Q ${mx} ${cy} ${ex} ${axisY - 14}" class="s-coral arc"/>`;
  // arrowhead at end pointing toward axis
  const dir = ex >= sx ? 1 : -1;
  g += `<path d="M${ex} ${axisY - 12} l${-11 * dir} -7 l${4 * dir} 10 z" class="coral"/>`;
  g += txt(mx, axisY - lift - 14, `${v.delta > 0 ? '+' : '−'}${Math.abs(v.delta)}`, 'mono coral arc-label', 'text-anchor="middle"');
  // start dot and label
  g += `<circle cx="${sx}" cy="${axisY}" r="8" fill="#3B63F6" stroke="var(--paper)" stroke-width="3"/>`;
  g += txt(sx, axisY - 26, String(v.start), 'mono blue start-label', 'text-anchor="middle"');
  // end dot
  const endColor = revealed ? '#0E9E7B' : '#E29212';
  g += `<circle cx="${ex}" cy="${axisY}" r="9" fill="${revealed ? endColor : 'var(--paper)'}" stroke="${endColor}" stroke-width="3.5"/>`;
  if (!revealed) g += txt(ex, axisY, '?', 'mono amber end-label', 'text-anchor="middle" dominant-baseline="central"');
  else g += txt(ex, axisY - 26, String(v.answer), 'mono green end-label', 'text-anchor="middle"');
  g += txt(W / 2, 52, q.text.replace(/−/g, '−'), 'mono muted top-expr', `text-anchor="middle" font-size="26"`);
  g += txt(W / 2, 402, revealed ? `Landed on ${v.answer}` : `Start at ${v.start}, then move ${Math.abs(v.delta)} ${v.delta > 0 ? 'right' : 'left'}`, `caption ${revealed ? 'green' : ''}`, 'text-anchor="middle"');
  return wrap(g, `Number line showing a jump from ${v.start} by ${v.delta}`);
}

function dotGrid(rows, cols, x0, y0, areaW, areaH, colorFn, opts = {}) {
  let g = '';
  const gap = Math.min(opts.maxGap || 16, areaW / Math.max(cols, 1), areaH / Math.max(rows, 1));
  const r = Math.max(2.1, Math.min(opts.maxR || 5, gap * 0.3));
  const gw = (cols - 1) * gap, gh = (rows - 1) * gap;
  const left = x0 + (areaW - gw) / 2;
  const top = y0 + (areaH - gh) / 2;
  let idx = 0;
  for (let rI = 0; rI < rows; rI++) {
    for (let c = 0; c < cols; c++) {
      const cx = left + c * gap, cy = top + rI * gap;
      const fill = colorFn(rI, c, idx);
      if (fill === 'ring') g += `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${(r + 1.5).toFixed(1)}" fill="none" stroke="#E29212" stroke-width="1.6" stroke-dasharray="3 3"/>`;
      else if (fill) g += `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${r.toFixed(1)}" fill="${fill}"/>`;
      idx++;
    }
  }
  return { svg: g, gap, r };
}

function groupsSVG(v, revealed, q) {
  const rows = v.groups, cols = v.value;
  let g = txt(W / 2, 48, `${rows} groups of ${cols}`, 'caption muted', 'text-anchor="middle"');
  const grid = dotGrid(rows, cols, 70, 82, 500, 268, (rI) => ROW_COLORS[rI % ROW_COLORS.length], { maxGap: 17, maxR: 5.2 });
  g += grid.svg;
  g += txt(W / 2, 398, revealed ? `${rows} × ${cols} = ${v.answer}` : `${rows * cols} dots in total — what is ${rows} × ${cols}?`, `caption ${revealed ? 'green' : ''}`, 'text-anchor="middle"');
  return wrap(g, `Dot array with ${rows} rows of ${cols} dots`);
}

function arraySVG(rows, cols, revealed, v, q) {
  let g = txt(W / 2, 50, v.askCols ? `${rows} rows × ? columns` : `${rows} × ${cols}`, 'caption muted', 'text-anchor="middle"');
  const grid = dotGrid(rows, cols, 90, 86, 460, 260, (rI, c, idx) => (Math.floor(idx / cols) + (idx % cols)) % 2 === 0 ? '#3B63F6' : '#7C9BFF', { maxGap: 18, maxR: 5.4 });
  g += grid.svg;
  // bracket over columns
  if (v.askCols) {
    const gw = (cols - 1) * grid.gap;
    const left = 90 + (460 - gw) / 2;
    const top = 86 + (260 - (rows - 1) * grid.gap) / 2 - 22;
    g += `<path d="M${left - 4} ${top + 8} v-6 h${gw + 8} v6" class="s-amber bracket"/>`;
    g += txt(left + gw / 2, top - 10, revealed ? `${cols} columns` : '? columns', `mono ${revealed ? 'green' : 'amber'} bracket-label`, 'text-anchor="middle"');
  }
  g += txt(W / 2, 402, revealed ? `${v.rows} × ${v.answer} = ${v.rows * v.answer}` : q.text, `mono caption ${revealed ? 'green' : 'muted'}`, 'text-anchor="middle" font-size="18"');
  return wrap(g, `Array of ${rows} rows with an unknown number of columns`);
}

function squareSVG(v, revealed, q) {
  const n = v.n;
  let g = txt(W / 2, 48, `A ${n} × ${n} square`, 'caption muted', 'text-anchor="middle"');
  const grid = dotGrid(n, n, 100, 78, 440, 290, (rI, c, idx) => (rI + c) % 2 === 0 ? '#3B63F6' : '#8AA5FF', { maxGap: 19, maxR: 5.4 });
  g += grid.svg;
  g += txt(W / 2, 402, revealed ? `${n}² = ${v.answer}` : `${n} rows of ${n}`, `mono caption ${revealed ? 'green' : 'muted'}`, 'text-anchor="middle" font-size="18"');
  return wrap(g, `Square dot grid ${n} by ${n}`);
}

function divideSVG(v, revealed, q) {
  const { total, groupSize, answer } = v;
  const boxW = 26 + groupSize * 13, boxH = 46;
  const perRow = Math.max(1, Math.min(answer, Math.floor(548 / boxW)));
  const rows = Math.ceil(answer / perRow);
  const totalW = perRow * boxW + (perRow - 1) * 14;
  const totalH = rows * boxH + (rows - 1) * 16;
  const startX = (W - totalW) / 2;
  const startY = 92 + (280 - totalH) / 2;
  let g = txt(W / 2, 50, `${total} dots shared into groups of ${groupSize}`, 'caption muted', 'text-anchor="middle"');
  for (let i = 0; i < answer; i++) {
    const rI = Math.floor(i / perRow), c = i % perRow, inRow = Math.min(perRow, answer - rI * perRow);
    const rowW = inRow * boxW + (inRow - 1) * 14;
    const x = (W - rowW) / 2 + c * (boxW + 14);
    const y = startY + rI * (boxH + 16);
    g += rr(x, y, boxW, boxH, 13, 'soft group-box');
    const color = ROW_COLORS[i % ROW_COLORS.length];
    for (let d = 0; d < groupSize; d++) {
      g += `<circle cx="${x + 21 + d * 13}" cy="${y + boxH / 2}" r="4" fill="${color}"/>`;
    }
  }
  g += txt(W / 2, 402, revealed ? `${total} ÷ ${groupSize} = ${answer} groups` : `${total} ÷ ${groupSize} = ? groups`, `mono caption ${revealed ? 'green' : 'muted'}`, 'text-anchor="middle" font-size="18"');
  return wrap(g, `${total} dots arranged into groups of ${groupSize}`);
}

function percentSVG(v, revealed, q) {
  const { p, n, answer } = v;
  const filled = Math.round(p / 10);
  const x0 = 76, y0 = 206, w = 488, h = 58;
  let g = txt(W / 2, 62, `${p}% of ${n}`, 'mono top-expr', 'text-anchor="middle" font-size="28"');
  const clipId = `pctClip-${++visualUid}`;
  g += `<defs><clipPath id="${clipId}"><rect x="${x0}" y="${y0}" width="${w}" height="${h}" rx="16"/></clipPath></defs>`;
  g += `<g clip-path="url(#${clipId})">`;
  for (let i = 0; i < 10; i++) {
    const sx = x0 + (i * w) / 10;
    g += `<rect x="${sx}" y="${y0}" width="${w / 10 + 0.5}" height="${h}" fill="${i < filled ? '#E29212' : 'var(--paper-2)'}"/>`;
    if (i > 0) g += `<line x1="${sx}" y1="${y0}" x2="${sx}" y2="${y0 + h}" class="s-line"/>`;
  }
  g += `</g>`;
  g += rr(x0, y0, w, h, 16, 'none', 'fill="none" style="stroke:var(--line-strong);stroke-width:1.5"');
  g += txt(x0, y0 + h + 30, '0%', 'mono muted tick-label', 'text-anchor="middle"');
  g += txt(x0 + w / 2, y0 + h + 30, '50%', 'mono muted tick-label', 'text-anchor="middle"');
  g += txt(x0 + w, y0 + h + 30, '100%', 'mono muted tick-label', 'text-anchor="middle"');
  // brace
  const bx0 = x0, bx1 = x0 + (filled * w) / 10;
  g += `<path d="M${bx0} ${y0 - 22} v-7 h${bx1 - bx0} v7" class="s-amber bracket"/>`;
  g += txt((bx0 + bx1) / 2, y0 - 40, `${p}%`, 'mono amber bracket-label', 'text-anchor="middle"');
  // total bar under
  g += `<path d="M${x0} ${y0 + h + 58} v6 h${w} v-6" class="s-line bracket"/>`;
  g += txt(x0 + w / 2, y0 + h + 92, `whole = ${n}`, 'mono muted', 'text-anchor="middle"');
  g += txt(W / 2, 400, revealed ? `${p}% of ${n} = ${answer}` : `${filled} of 10 equal parts are shaded`, `mono caption ${revealed ? 'green' : 'muted'}`, 'text-anchor="middle" font-size="17"');
  return wrap(g, `Bar model showing ${p} percent of ${n}`);
}

// ===========================================================================
// Number Theory diagrams
// ===========================================================================
export function ntVisualSVG(q, revealed = false) {
  const v = q.visual;
  if (!v) return '';
  if (v.type === 'tiles') return tilesSVG(v, revealed);
  if (v.type === 'clock') return clockSVG(v, revealed, q);
  if (v.type === 'factorwall') return factorWallSVG(v, revealed);
  if (v.type === 'cards') return cardsSVG(v, revealed);
  return '';
}

function factorList(n) {
  const f = [];
  let x = n;
  for (let p = 2; p * p <= x; p++) while (x % p === 0) { f.push(p); x /= p; }
  if (x > 1) f.push(x);
  return f;
}

function tileRow(factors, startX, y, { matched = null, dim = null, tileW = 42, tileH = 42, gap = 8 } = {}) {
  let g = '';
  factors.forEach((p, i) => {
    const x = startX + i * (tileW + gap);
    const isMatched = matched ? matched[i] : false;
    const isDim = dim ? dim.has(i) : false;
    const op = isDim ? 0.26 : 1;
    g += `<g opacity="${op}">`;
    g += `<rect x="${x}" y="${y}" width="${tileW}" height="${tileH}" rx="11" fill="${PRIME_COLORS[p] || '#64748B'}"/>`;
    if (isMatched) g += `<rect x="${x - 3}" y="${y - 3}" width="${tileW + 6}" height="${tileH + 6}" rx="14" fill="none" stroke="#0E9E7B" stroke-width="3.5"/>`;
    g += `<text x="${x + tileW / 2}" y="${y + tileH / 2 + 1}" text-anchor="middle" dominant-baseline="central" style="font-family:var(--font-mono);font-weight:700;font-size:17px;fill:#fff">${p}</text>`;
    g += `</g>`;
  });
  return g;
}
function tilesSVG(v, revealed) {
  const fa = factorList(v.a), fb = factorList(v.b);
  const isGcd = v.mode === 'gcd';
  let g = txt(W / 2, 46, isGcd ? 'Shared prime tiles build the GCD' : 'Take the highest power of each prime', 'caption muted', 'text-anchor="middle"');

  // compute matched indices
  const matchA = new Array(fa.length).fill(false), matchB = new Array(fb.length).fill(false);
  if (revealed && isGcd) {
    const used = new Array(fb.length).fill(false);
    fa.forEach((p, i) => {
      const j = fb.findIndex((q, k) => !used[k] && q === p);
      if (j >= 0) { used[j] = true; matchA[i] = true; matchB[j] = true; }
    });
  }
  const dimA = new Set(), dimB = new Set();
  if (revealed && isGcd) {
    fa.forEach((_, i) => { if (!matchA[i]) dimA.add(i); });
    fb.forEach((_, i) => { if (!matchB[i]) dimB.add(i); });
  }

  // Card A
  const cardX = 54, cardW = 532;
  g += rr(cardX, 78, cardW, 118, 18, 'soft');
  g += `<circle cx="${cardX + 48}" cy="137" r="28" fill="#3B63F6"/>`;
  g += `<text x="${cardX + 48}" y="138" text-anchor="middle" dominant-baseline="central" style="font-family:var(--font-sans);font-weight:800;font-size:17px;fill:#fff">A</text>`;
  g += `<text x="${cardX + 94}" y="144" style="font-family:var(--font-mono);font-weight:700;font-size:24px;fill:var(--ink)">${v.a}</text>`;
  const rowAStart = cardX + 190;
  g += tileRow(fa, rowAStart, 116, { matched: revealed && isGcd ? matchA : null, dim: revealed && isGcd ? dimA : null });

  // Card B
  g += rr(cardX, 214, cardW, 118, 18, 'soft');
  g += `<circle cx="${cardX + 48}" cy="273" r="28" fill="#FF6B4A"/>`;
  g += `<text x="${cardX + 48}" y="274" text-anchor="middle" dominant-baseline="central" style="font-family:var(--font-sans);font-weight:800;font-size:17px;fill:#fff">B</text>`;
  g += `<text x="${cardX + 94}" y="280" style="font-family:var(--font-mono);font-weight:700;font-size:24px;fill:var(--ink)">${v.b}</text>`;
  g += tileRow(fb, rowAStart, 252, { matched: revealed && isGcd ? matchB : null, dim: revealed && isGcd ? dimB : null });

  if (revealed) {
    g += rr(200, 356, 240, 46, 23, '', 'fill="var(--emerald-soft)" style="stroke:var(--emerald);stroke-width:1.6"');
    const label = isGcd ? `gcd = ${v.answer}` : `lcm = ${v.answer}`;
    g += txt(320, 380, label, 'mono green result-label', 'text-anchor="middle" dominant-baseline="central" font-size="18"');
    g += txt(W / 2, 424, isGcd ? 'Multiply the green-outlined tiles together.' : `${v.a} × ${v.b} ÷ gcd = ${v.answer}`, 'caption muted small', 'text-anchor="middle"');
  } else {
    g += txt(W / 2, 388, isGcd ? 'Which prime tiles appear in both rows?' : 'Each prime appears as many times as its largest exponent.', 'caption muted', 'text-anchor="middle"');
  }
  return wrap(g, `Prime factor tiles for ${v.a} and ${v.b}`);
}

function clockSVG(v, revealed, q) {
  const { m, answer, n, hidePointer } = v;
  const cx = 320, cy = 218, R = 100;
  let g = txt(W / 2, 38, `${m}-hour clock`, 'caption muted', 'text-anchor="middle"');
  g += `<circle cx="${cx}" cy="${cy}" r="${R}" fill="var(--paper)" class="s-line" style="stroke-width:2"/>`;
  g += `<circle cx="${cx}" cy="${cy}" r="${R - 14}" fill="none" class="s-line" style="stroke-width:1;stroke-dasharray:2 7"/>`;
  const pos = (i, rad = R) => {
    const a = -Math.PI / 2 + (i * 2 * Math.PI) / m;
    return { x: cx + rad * Math.cos(a), y: cy + rad * Math.sin(a) };
  };
  for (let i = 0; i < m; i++) {
    const p = pos(i);
    const active = revealed && i === answer;
    const show = !(hidePointer && !revealed);
    g += `<circle cx="${p.x}" cy="${p.y}" r="${active && show ? 15 : 12}" fill="${active && show ? '#0E9E7B' : 'var(--panel)'}" style="stroke:${active && show ? '#0E9E7B' : 'var(--line-strong)'};stroke-width:2"/>`;
    g += `<text x="${p.x}" y="${p.y + 0.5}" text-anchor="middle" dominant-baseline="central" style="font-family:var(--font-mono);font-weight:700;font-size:14px;fill:${active && show ? '#fff' : 'var(--ink)'}">${i}</text>`;
    const lp = pos(i, R + 26);
    void lp;
  }
  g += `<circle cx="${cx}" cy="${cy}" r="5" fill="var(--ink)"/>`;
  const showPointer = !hidePointer || revealed;
  if (showPointer) {
    const end = pos(answer, R - 20);
    const a0 = -Math.PI / 2, a1 = -Math.PI / 2 + (answer * 2 * Math.PI) / m;
    let arc = '';
    if (answer > 0) {
      const span = (answer * 2 * Math.PI) / m;
      const largeArc = span > Math.PI ? 1 : 0; // always sweep clockwise from 0
      const rr2 = R - 34;
      const sx = cx + rr2 * Math.cos(a0), sy = cy + rr2 * Math.sin(a0);
      const ex = cx + rr2 * Math.cos(a1), ey = cy + rr2 * Math.sin(a1);
      arc = `<path d="M${sx} ${sy} A ${rr2} ${rr2} 0 ${largeArc} 1 ${ex} ${ey}" fill="none" stroke="#E29212" stroke-width="4" stroke-linecap="round" opacity="0.9"/>`;
    }
    g += arc;
    g += `<line x1="${cx}" y1="${cy}" x2="${end.x}" y2="${end.y}" stroke="#FF6B4A" stroke-width="4" stroke-linecap="round"/>`;
    g += `<circle cx="${end.x}" cy="${end.y}" r="7" fill="#FF6B4A"/>`;
  } else {
    g += `<circle cx="${cx}" cy="${cy}" r="32" fill="var(--panel)" style="stroke:var(--line-strong);stroke-width:1.5"/>`;
    g += txt(cx, cy + 1, '?', 'mono muted', 'text-anchor="middle" dominant-baseline="central" font-size="24"');
  }
  if (revealed) {
    const label = hidePointer ? `remainder ${answer}` : `${n} mod ${m} = ${answer}`;
    g += rr(214, 356, 212, 42, 21, '', 'fill="var(--emerald-soft)" style="stroke:var(--emerald);stroke-width:1.6"');
    g += txt(320, 378, label, 'mono green result-label', 'text-anchor="middle" dominant-baseline="central" font-size="17"');
    g += txt(W / 2, 422, hidePointer ? 'Count around the clock and stop on the remainder.' : `${n} steps around a ${m}-hour clock lands on ${answer}.`, 'caption muted small', 'text-anchor="middle"');
  } else {
    g += txt(W / 2, 392, hidePointer ? `Which number stops on remainder ${answer}?` : `Move ${n} steps clockwise from 0. Where do you land?`, 'caption muted', 'text-anchor="middle"');
  }
  return wrap(g, `Clock diagram with ${m} positions`);
}

function factorWallSVG(v, revealed) {
  const { n, mode, answer } = v;
  const fac = factorList(n);
  const isFactor = mode === 'factor';
  let g = txt(W / 2, 44, isFactor ? 'Prime factor wall' : 'Exponent counting wall', 'caption muted', 'text-anchor="middle"');
  // number badge
  g += rr(238, 66, 164, 62, 18, 'soft');
  g += txt(320, 98, String(n), 'mono ink', 'text-anchor="middle" dominant-baseline="central" font-size="32" font-weight="700"');
  // tiles
  const tile = 50, gap = 9, totalW = fac.length * tile + (fac.length - 1) * gap;
  const startX = (W - totalW) / 2;
  if (!isFactor || revealed) {
    fac.forEach((p, i) => {
      const x = startX + i * (tile + gap);
      g += `<rect x="${x}" y="166" width="${tile}" height="${tile}" rx="14" fill="${PRIME_COLORS[p] || '#64748B'}"/>`;
      g += `<text x="${x + tile / 2}" y="192" text-anchor="middle" dominant-baseline="central" style="font-family:var(--font-mono);font-weight:700;font-size:20px;fill:#fff">${p}</text>`;
    });
    // exponent groups brackets for divisors mode
    if (!isFactor) {
      let i = 0;
      while (i < fac.length) {
        let j = i;
        while (j + 1 < fac.length && fac[j + 1] === fac[i]) j++;
        const e = j - i + 1;
        const bx0 = startX + i * (tile + gap), bx1 = startX + j * (tile + gap) + tile;
        g += `<path d="M${bx0} 232 v8 h${bx1 - bx0} v-8" fill="none" stroke="#E29212" stroke-width="2.5" stroke-linecap="round"/>`;
        g += txt((bx0 + bx1) / 2, 250, `${fac[i]}${e > 1 ? ` repeated ${e}×` : ''}`, 'mono amber', 'text-anchor="middle" font-size="13"');
        i = j + 1;
      }
    }
  } else {
    // hidden placeholders
    const count = 4;
    const tw = 52, gp = 12, tw2 = count * tw + (count - 1) * gp;
    for (let i = 0; i < count; i++) {
      const x = (W - tw2) / 2 + i * (tw + gp);
      g += rr(x, 166, tw, tw, 14, '', 'fill="var(--paper)" style="stroke:var(--line-strong);stroke-width:2;stroke-dasharray:5 5"');
      g += txt(x + tw / 2, 192, '?', 'mono muted', 'text-anchor="middle" dominant-baseline="central" font-size="20"');
    }
  }

  if (revealed) {
    let formula;
    if (isFactor) formula = `${n} = ${answer}`;
    else {
      const counts = new Map();
      for (const p of fac) counts.set(p, (counts.get(p) || 0) + 1);
      formula = [...counts.values()].map((e) => `(${e} + 1)`).join(' × ') + ` = ${answer} divisors`;
    }
    g += rr(120, 298, 400, 62, 20, '', 'fill="var(--emerald-soft)" style="stroke:var(--emerald);stroke-width:1.6"');
    g += txt(320, 330, formula, 'mono green result-label', 'text-anchor="middle" dominant-baseline="central" font-size="17"');
    g += txt(W / 2, 400, isFactor ? 'Multiply the prime tiles back together to check.' : 'Each prime exponent e contributes e + 1 choices.', 'caption muted', 'text-anchor="middle"');
  } else {
    g += txt(W / 2, 352, isFactor ? `Split ${n} into prime tiles.` : `Each prime tile can be used 0, 1, …, up to its count.`, 'caption muted', 'text-anchor="middle"');
    g += txt(W / 2, 382, isFactor ? 'Choose the matching prime factorisation →' : 'How many combinations does that give?', 'caption muted small', 'text-anchor="middle"');
  }
  return wrap(g, `Factor wall for ${n}`);
}

function cardsSVG(v, revealed) {
  const { candidates, answer, mode } = v;
  const isPrime = mode === 'prime';
  const cw = 246, ch = 132, gx = 22, gy = 22;
  const startX = (W - (cw * 2 + gx)) / 2;
  const startY = 78;
  let g = txt(W / 2, 44, isPrime ? 'Which one cannot be split?' : `Divisible by ${v.divisor}?`, 'caption muted', 'text-anchor="middle"');
  candidates.forEach((cand, i) => {
    const col = i % 2, row = Math.floor(i / 2);
    const x = startX + col * (cw + gx), y = startY + row * (ch + gy);
    const isAns = cand === answer;
    const correct = revealed && isAns;
    const wrong = revealed && !isAns;
    let stroke = 'var(--line)';
    let fill = 'var(--panel)';
    let sw = 1.6;
    if (correct) { stroke = '#0E9E7B'; fill = 'var(--emerald-soft)'; sw = 2.6; }
    if (wrong) { stroke = 'var(--line)'; sw = 1.4; }
    g += `<rect x="${x}" y="${y}" width="${cw}" height="${ch}" rx="20" fill="${fill}" style="stroke:${stroke};stroke-width:${sw}" ${wrong ? 'opacity="0.72"' : ''}/>`;
    g += `<text x="${x + cw / 2}" y="${y + (revealed ? 52 : 68)}" text-anchor="middle" dominant-baseline="central" style="font-family:var(--font-mono);font-weight:700;font-size:34px;fill:${correct ? '#0E9E7B' : 'var(--ink)'}">${cand}</text>`;
    if (revealed) {
      let note = '';
      if (isPrime) {
        if (isAns) note = 'prime ✓';
        else {
          const p = factorList(cand)[0];
          note = `${cand} = ${p} × ${cand / p}`;
        }
      } else {
        if (isAns) note = `= ${v.divisor} × ${cand / v.divisor} ✓`;
        else note = `rem ${cand % v.divisor} when ÷ ${v.divisor}`;
      }
      g += txt(x + cw / 2, y + ch - 28, note, `mono ${correct ? 'green' : 'muted'}`, 'text-anchor="middle" font-size="14"');
    }
  });
  g += txt(W / 2, 404, revealed ? (isPrime ? 'A prime has exactly two divisors: 1 and itself.' : `A number is divisible by ${v.divisor} when division leaves remainder 0.`) : (isPrime ? 'Check small prime divisors: 2, 3, 5, 7…' : 'Test each candidate with the divisibility rule.'), 'caption muted', 'text-anchor="middle"');
  return wrap(g, `Four candidate number cards`);
}

void txt; void rr;
