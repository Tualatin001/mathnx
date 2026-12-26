/**
 * A compact TeX-subset renderer for exam prompts, hints and worked solutions.
 * Supports inline/display math, fractions, roots, binomials, matrices, cases
 * and the symbol/operator vocabulary used by the bundled Exam Hall.
 */

function esc(s) {
  return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

const SYMBOLS = {
  cdot: '·', times: '×', div: '÷', pm: '±', mp: '∓', le: '≤', leq: '≤', ge: '≥', geq: '≥',
  ne: '≠', neq: '≠', approx: '≈', equiv: '≡', sim: '∼', propto: '∝',
  to: '→', rightarrow: '→', leftarrow: '←', Rightarrow: '⇒', Leftarrow: '⇐', iff: '⇔', Leftrightarrow: '⇔',
  in: '∈', notin: '∉', ni: '∋', subset: '⊂', subseteq: '⊆', supset: '⊃', cup: '∪', cap: '∩', setminus: '∖', emptyset: '∅', varnothing: '∅',
  infty: '∞', partial: '∂', nabla: '∇', forall: '∀', exists: '∃', neg: '¬', land: '∧', lor: '∨',
  langle: '⟨', rangle: '⟩', lfloor: '⌊', rfloor: '⌋', lceil: '⌈', rceil: '⌉',
  ldots: '…', dots: '…', cdots: '⋯', vdots: '⋮', ddots: '⋱', therefore: '∴', because: '∵',
  alpha: 'α', beta: 'β', gamma: 'γ', delta: 'δ', epsilon: 'ε', varepsilon: 'ε', zeta: 'ζ', eta: 'η',
  theta: 'θ', vartheta: 'θ', iota: 'ι', kappa: 'κ', lambda: 'λ', mu: 'μ', nu: 'ν', xi: 'ξ',
  pi: 'π', rho: 'ρ', sigma: 'σ', tau: 'τ', upsilon: 'υ', phi: 'φ', varphi: 'φ', chi: 'χ', psi: 'ψ', omega: 'ω',
  Gamma: 'Γ', Delta: 'Δ', Theta: 'Θ', Lambda: 'Λ', Xi: 'Ξ', Pi: 'Π', Sigma: 'Σ', Phi: 'Φ', Psi: 'Ψ', Omega: 'Ω',
  int: '∫', iint: '∬', oint: '∮', sum: '∑', prod: '∏', infty: '∞',
  mid: ' | ', nmid: ' ∤ ', parallel: '∥', perp: '⊥', angle: '∠', triangle: '△', circ: '∘', bullet: '•',
  mapsto: '↦', longmapsto: '⟼', implies: '⇒', impliedby: '⇐',
  lbrace: '{', rbrace: '}', vert: '|', Vert: '‖',
};

const OPERATORS = new Set(['sin', 'cos', 'tan', 'cot', 'sec', 'csc', 'arcsin', 'arccos', 'arctan', 'sinh', 'cosh', 'tanh', 'ln', 'log', 'exp', 'lim', 'max', 'min', 'det', 'gcd', 'lcm', 'arg', 'deg', 'dim', 'ker', 'rank', 'tr']);
const BLACKBOARD = { Z: 'ℤ', R: 'ℝ', N: 'ℕ', Q: 'ℚ', C: 'ℂ', P: 'ℙ', F: '𝔽' };

function findMatchingBrace(s, open) {
  let depth = 0;
  for (let i = open; i < s.length; i++) {
    if (s[i] === '\\' && i + 1 < s.length) {
      // escaped brace doesn't affect nesting
      if (s[i + 1] === '{' || s[i + 1] === '}') { i++; continue; }
    }
    if (s[i] === '{') depth++;
    else if (s[i] === '}') {
      depth--;
      if (depth === 0) return i;
    }
  }
  return -1;
}

/** Read one argument: a {group} or a single token/command. Returns [content, nextIndex]. */
function readArg(s, i) {
  while (i < s.length && s[i] === ' ') i++;
  if (i >= s.length) return ['', i];
  if (s[i] === '{') {
    const end = findMatchingBrace(s, i);
    if (end < 0) return [s.slice(i + 1), s.length];
    return [s.slice(i + 1, end), end + 1];
  }
  if (s[i] === '\\') {
    let j = i + 1;
    if (j < s.length && /[A-Za-z]/.test(s[j])) {
      while (j < s.length && /[A-Za-z]/.test(s[j])) j++;
    } else if (j < s.length) {
      j++;
    }
    return [s.slice(i, j), j];
  }
  return [s[i], i + 1];
}

function splitTopLevel(s, sep) {
  const parts = [];
  let depth = 0;
  let start = 0;
  let i = 0;
  while (i < s.length) {
    if (s.startsWith('\\begin{', i)) { depth++; i += 7; continue; }
    if (s.startsWith('\\end{', i)) { depth = Math.max(0, depth - 1); i += 5; continue; }
    if (depth === 0 && s.startsWith(sep, i)) {
      parts.push(s.slice(start, i));
      i += sep.length;
      start = i;
      continue;
    }
    i++;
  }
  parts.push(s.slice(start));
  return parts;
}

function renderMatrix(env, body) {
  const rows = splitTopLevel(body, '\\\\').map((r) => splitTopLevel(r, '&').map((c) => c.trim())).filter((r) => r.length > 0 && !(r.length === 1 && r[0] === ''));
  const cols = Math.max(1, ...rows.map((r) => r.length));
  if (env === 'cases') {
    return `<span class="tex-cases"><span class="tex-cases-brace">{</span><span class="tex-cases-rows">${rows
      .map((r) => `<span class="tex-case-row">${r.map((c, idx) => idx === 0 ? renderMath(c) : `<span class="tex-case-cond">${renderMath(c)}</span>`).join('')}</span>`)
      .join('')}</span></span>`;
  }
  const isV = env === 'vmatrix' || env === 'Vmatrix';
  const cells = rows
    .map((r) => {
      const row = [...r];
      while (row.length < cols) row.push('');
      return row.map((c) => `<span class="mat-cell">${renderMath(c)}</span>`).join('');
    })
    .join('');
  return `<span class="tex-matrix ${isV ? 'is-vmatrix' : ''} ${env === 'bmatrix' ? 'is-bmatrix' : ''}"><span class="mat-bracket left"></span><span class="mat-grid" style="grid-template-columns:repeat(${cols},auto)">${cells}</span><span class="mat-bracket right"></span></span>`;
}

/** Recursively render a math-mode string into HTML. */
export function renderMath(src) {
  const s = String(src ?? '');
  let out = '';
  let i = 0;
  while (i < s.length) {
    const c = s[i];
    if (c === '\\') {
      if (i + 1 >= s.length) { i++; break; }
      const next = s[i + 1];
      if (next === '\\') {
        out += '<br>';
        i += 2;
        continue;
      }
      if (!/[A-Za-z]/.test(next)) {
        // escaped single character or spacing command
        const map = { '{': '{', '}': '}', '%': '%', '_': '_', '&': '&amp;', '#': '#', '$': '$', '|': '‖', ' ': '&nbsp;', ',': '<span class="msp thin"></span>', ':': '<span class="msp thin"></span>', ';': '<span class="msp med"></span>', '!': '', '>': '<span class="msp med"></span>' };
        out += map[next] ?? esc(next);
        i += 2;
        continue;
      }
      let j = i + 1;
      while (j < s.length && /[A-Za-z]/.test(s[j])) j++;
      const cmd = s.slice(i + 1, j);
      i = j;

      if (cmd === 'frac' || cmd === 'dfrac' || cmd === 'tfrac') {
        const [num, a] = readArg(s, i);
        const [den, b] = readArg(s, a);
        out += `<span class="tex-frac"><span class="tex-num">${renderMath(num)}</span><span class="tex-den">${renderMath(den)}</span></span>`;
        i = b;
      } else if (cmd === 'sqrt') {
        const [body, a] = readArg(s, i);
        out += `<span class="tex-sqrt"><span class="sqrt-sign">√</span><span class="sqrt-body">${renderMath(body)}</span></span>`;
        i = a;
      } else if (cmd === 'binom') {
        const [top, a] = readArg(s, i);
        const [bot, b] = readArg(s, a);
        out += `<span class="tex-binom"><span class="binom-paren">(</span><span class="binom-stack"><span>${renderMath(top)}</span><span>${renderMath(bot)}</span></span><span class="binom-paren">)</span></span>`;
        i = b;
      } else if (cmd === 'begin') {
        const [env, a] = readArg(s, i);
        i = a;
        const endTag = `\\end{${env}}`;
        // find matching \end{env} with nesting depth
        let depth = 1;
        let k = i;
        let endPos = -1;
        while (k < s.length) {
          if (s.startsWith('\\begin{', k)) { depth++; k += 7; continue; }
          if (s.startsWith(endTag, k)) {
            depth--;
            if (depth === 0) { endPos = k; break; }
            k += endTag.length;
            continue;
          }
          k++;
        }
        const body = endPos >= 0 ? s.slice(i, endPos) : s.slice(i);
        i = endPos >= 0 ? endPos + endTag.length : s.length;
        out += renderMatrix(env, body);
      } else if (cmd === 'text' || cmd === 'textrm' || cmd === 'textbf' || cmd === 'operatorname' || cmd === 'mathrm') {
        const [content, a] = readArg(s, i);
        const cls = cmd === 'operatorname' || cmd === 'mathrm' ? 'tex-opname' : cmd === 'textbf' ? 'tex-text strong' : 'tex-text';
        out += `<span class="${cls}">${esc(content)}</span>`;
        i = a;
      } else if (cmd === 'mathbb') {
        const [content, a] = readArg(s, i);
        out += `<span class="tex-bb">${[...content].map((ch) => BLACKBOARD[ch] || esc(ch)).join('')}</span>`;
        i = a;
      } else if (cmd === 'mathbf' || cmd === 'boldsymbol' || cmd === 'vec') {
        const [content, a] = readArg(s, i);
        out += `<span class="tex-bold">${renderMath(content)}</span>`;
        i = a;
      } else if (cmd === 'bar' || cmd === 'overline') {
        const [content, a] = readArg(s, i);
        out += `<span class="tex-overline">${renderMath(content)}</span>`;
        i = a;
      } else if (cmd === 'pmod') {
        const [content, a] = readArg(s, i);
        out += `<span class="tex-opname">&nbsp;(mod&nbsp;${renderMath(content)})</span>`;
        i = a;
      } else if (cmd === 'bmod') {
        out += '<span class="tex-opname">&nbsp;mod&nbsp;</span>';
      } else if (cmd === 'left' || cmd === 'right' || cmd === 'big' || cmd === 'Big' || cmd === 'bigg' || cmd === 'Bigg') {
        // sizing commands: drop, delimiter that follows is handled normally
      } else if (cmd === 'limits' || cmd === 'nolimits' || cmd === 'displaystyle' || cmd === 'textstyle') {
        // ignore
      } else if (cmd === 'quad') {
        out += '<span class="msp quad"></span>';
      } else if (cmd === 'qquad') {
        out += '<span class="msp qquad"></span>';
      } else if (cmd === 'space' || cmd === ';') {
        out += '<span class="msp med"></span>';
      } else if (SYMBOLS[cmd] !== undefined) {
        out += SYMBOLS[cmd];
      } else if (OPERATORS.has(cmd)) {
        out += `<span class="tex-op">${cmd}</span>`;
      } else if (cmd === 'not') {
        // \not combines with the following relation when possible: \not\equiv → ≢
        const rest = s.slice(i);
        const combo = [
          ['\\equiv', '≢'], ['\\approx', '≉'], ['\\sim', '≁'], ['\\mid', '∤'], ['\\subset', '⊄'],
          ['\\le', '≰'], ['\\leq', '≰'], ['\\ge', '≱'], ['\\geq', '≱'], ['\\in', '∉'],
        ];
        let matched = false;
        for (const [tok, sym] of combo) {
          if (rest.startsWith(tok) && !/[A-Za-z]/.test(rest[tok.length] || '')) {
            out += sym;
            i += tok.length;
            matched = true;
            break;
          }
        }
        if (!matched) out += '¬';
      } else {
        // Unknown command: show its name in upright text rather than failing.
        out += `<span class="tex-text">${esc(cmd)}</span>`;
      }
    } else if (c === '^' || c === '_') {
      const [arg, a] = readArg(s, i + 1);
      const tag = c === '^' ? 'sup' : 'sub';
      out += `<${tag}>${renderMath(arg)}</${tag}>`;
      i = a;
    } else if (c === '{') {
      const end = findMatchingBrace(s, i);
      if (end >= 0) {
        out += renderMath(s.slice(i + 1, end));
        i = end + 1;
      } else {
        i++;
      }
    } else if (c === '}') {
      i++;
    } else if (c === '~') {
      out += '&nbsp;';
      i++;
    } else if (c === '-') {
      out += '−';
      i++;
    } else if (c === '*') {
      out += '·';
      i++;
    } else if (c === '&') {
      out += '&amp;';
      i++;
    } else {
      out += esc(c);
      i++;
    }
  }
  return out;
}

function renderInlineText(text) {
  let html = esc(text).replace(/\s+/g, ' ');
  html = html.replace(/`([^`]+)`/g, '<code class="m-inline">$1</code>');
  html = html.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  html = html.replace(/\*([^*\n]+)\*/g, '<em>$1</em>');
  return html;
}

function renderInlineSegments(block) {
  // Split a block into text / inline-math / display-math tokens.
  const tokens = [];
  let i = 0;
  let buf = '';
  const flush = () => { if (buf) { tokens.push({ type: 'text', value: buf }); buf = ''; } };
  while (i < block.length) {
    if (block[i] === '\\' && block[i + 1] === '$') { buf += '$'; i += 2; continue; }
    if (block.startsWith('$$', i)) {
      flush();
      const end = block.indexOf('$$', i + 2);
      if (end < 0) { buf += block.slice(i); break; }
      tokens.push({ type: 'display', value: block.slice(i + 2, end).trim() });
      i = end + 2;
      continue;
    }
    if (block[i] === '$') {
      flush();
      // find the next unescaped $
      let j = i + 1;
      while (j < block.length) {
        if (block[j] === '\\') { j += 2; continue; }
        if (block[j] === '$') break;
        j++;
      }
      if (j >= block.length) { buf += block.slice(i); break; }
      tokens.push({ type: 'inline', value: block.slice(i + 1, j) });
      i = j + 1;
      continue;
    }
    buf += block[i];
    i++;
  }
  flush();
  return tokens;
}

/**
 * Render a block of exam text (paragraphs, inline math with $...$, display
 * math with $$...$$, backtick code and **bold**).
 */
export function renderMathText(source) {
  const src = String(source ?? '').replace(/\r\n?/g, '\n');
  const rawBlocks = src.split(/\n\s*\n/).map((b) => b.trim()).filter(Boolean);
  const htmlParts = [];
  for (const block of rawBlocks) {
    const tokens = renderInlineSegments(block);
    let paragraph = '';
    const flushParagraph = () => {
      const trimmed = paragraph.replace(/^\s+|\s+$/g, '').replace(/\s*\n\s*/g, ' ');
      if (trimmed) htmlParts.push(`<p>${trimmed}</p>`);
      paragraph = '';
    };
    for (const tok of tokens) {
      if (tok.type === 'display') {
        flushParagraph();
        htmlParts.push(`<div class="tex-display">${renderMath(tok.value)}</div>`);
      } else if (tok.type === 'inline') {
        paragraph += `<span class="tex">${renderMath(tok.value)}</span>`;
      } else {
        paragraph += renderInlineText(tok.value);
      }
    }
    flushParagraph();
  }
  return htmlParts.join('');
}

/** Render inline-only text (for hints and suggestions). */
export function renderInlineMathText(source) {
  const tokens = renderInlineSegments(String(source ?? ''));
  return tokens
    .map((tok) => (tok.type === 'inline' ? `<span class="tex">${renderMath(tok.value)}</span>` : tok.type === 'display' ? `<span class="tex">${renderMath(tok.value)}</span>` : renderInlineText(tok.value.replace(/\s*\n\s*/g, ' '))))
    .join('');
}
