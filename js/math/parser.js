/**
 * A small, dependency-free math expression parser + compiler.
 * Supports implicit multiplication, degrees, constants, common functions and tuples.
 */

export class MathError extends Error {
  constructor(message) {
    super(message);
    this.name = 'MathError';
  }
}

export const BUILTIN_CONSTANTS = {
  pi: Math.PI,
  tau: Math.PI * 2,
  phi: (1 + Math.sqrt(5)) / 2,
  e: Math.E,
};

const NORMALIZE_CHARS = [
  [/[−–—]/g, '-'],
  [/[×·∙⋅]/g, '*'],
  [/[÷]/g, '/'],
  [/≤/g, '<='],
  [/≥/g, '>='],
  [/[θϑ]/g, 'theta'],
  [/π/g, 'pi'],
  [/²/g, '^2'],
  [/³/g, '^3'],
  [/⁴/g, '^4'],
  [/[“”]/g, '"'],
];

export function normalizeMath(source) {
  let s = String(source ?? '');
  for (const [re, rep] of NORMALIZE_CHARS) s = s.replace(re, rep);
  return s.trim();
}

/** Unicode pretty printer for generated formulas. */
export function prettyMath(source) {
  let s = String(source ?? '');
  s = s
    .replace(/\bpi\b/g, 'π')
    .replace(/\btheta\b/g, 'θ')
    .replace(/\bsqrt\(/g, '√(')
    .replace(/\babs\(/g, '|')
    .replace(/\s*\*\s*/g, ' · ')
    .replace(/\^2\b/g, '²')
    .replace(/\^3\b/g, '³')
    .replace(/ - /g, ' − ');
  // Close abs bars: |... ) is ambiguous, so only use |...| for simple generated abs.
  s = s.replace(/\|\(([^()|]+)\)/g, '|$1|').replace(/\|([^()|]+)\)/g, '|$1|');
  return s;
}

const FUNCTIONS = new Set([
  'sin', 'cos', 'tan', 'sec', 'csc', 'cot', 'asin', 'acos', 'atan', 'atan2',
  'sinh', 'cosh', 'tanh', 'asinh', 'acosh', 'atanh',
  'sqrt', 'cbrt', 'abs', 'exp', 'ln', 'log', 'log2', 'log10', 'floor', 'ceil',
  'round', 'sign', 'min', 'max', 'mod', 'gcd', 'lcm', 'pow', 'hypot',
]);

function tokenize(input) {
  const s = normalizeMath(input);
  const tokens = [];
  let i = 0;
  while (i < s.length) {
    const ch = s[i];
    if (/\s/.test(ch)) { i++; continue; }
    if (/[0-9.]/.test(ch)) {
      const start = i;
      let seenDot = false;
      while (i < s.length && /[0-9.]/.test(s[i])) {
        if (s[i] === '.') {
          if (seenDot) break;
          seenDot = true;
        }
        i++;
      }
      // scientific notation only when followed by digits (so 2e^x means 2*e^x)
      if (i < s.length && (s[i] === 'e' || s[i] === 'E')) {
        const m = /^[eE][+-]?\d+/.exec(s.slice(i));
        if (m) i += m[0].length;
      }
      const raw = s.slice(start, i);
      const value = Number(raw);
      if (!Number.isFinite(value)) throw new MathError(`I can't read the number “${raw}”.`);
      tokens.push({ type: 'num', value, pos: start });
      continue;
    }
    if (/[A-Za-z_]/.test(ch)) {
      const start = i;
      i++;
      while (i < s.length && /[A-Za-z0-9_]/.test(s[i])) i++;
      tokens.push({ type: 'ident', value: s.slice(start, i), pos: start });
      continue;
    }
    if (ch === '*' && s[i + 1] === '*') {
      tokens.push({ type: 'op', value: '^', pos: i });
      i += 2;
      continue;
    }
    if (ch === '<' || ch === '>') {
      if (s[i + 1] === '=') {
        tokens.push({ type: 'rel', value: ch + '=', pos: i });
        i += 2;
      } else {
        tokens.push({ type: 'rel', value: ch, pos: i });
        i++;
      }
      continue;
    }
    if (ch === '=') { tokens.push({ type: 'rel', value: '=', pos: i }); i++; continue; }
    if ('+-*/^!'.includes(ch)) { tokens.push({ type: 'op', value: ch, pos: i }); i++; continue; }
    if (ch === '°') { tokens.push({ type: 'deg', value: '°', pos: i }); i++; continue; }
    if (ch === '(') { tokens.push({ type: 'lparen', value: ch, pos: i }); i++; continue; }
    if (ch === ')') { tokens.push({ type: 'rparen', value: ch, pos: i }); i++; continue; }
    if (ch === ',') { tokens.push({ type: 'comma', value: ch, pos: i }); i++; continue; }
    if (ch === '|') { tokens.push({ type: 'bar', value: ch, pos: i }); i++; continue; }
    throw new MathError(`Unexpected character “${ch}”.`);
  }
  return tokens;
}

/** Recursive descent with precedence climbing. */
export function parse(source) {
  const text = normalizeMath(source);
  if (!text) throw new MathError('Empty expression.');
  const tokens = tokenize(text);
  let pos = 0;
  let barDepth = 0;

  const peek = (offset = 0) => tokens[pos + offset];
  const next = () => tokens[pos++];
  const describe = (t) => {
    if (!t) return 'the end';
    if (t.type === 'num') return `“${t.value}”`;
    return `“${t.value}”`;
  };

  function parseExpression(minPrec = 0) {
    let left = parsePrefix();
    left = parsePostfix(left);
    while (true) {
      const tok = peek();
      if (!tok) break;
      // explicit binary operator
      let op = null;
      let lbp = 0;
      let rbp = 0;
      let implicit = false;
      if (tok.type === 'op' && ['+', '-', '*', '/', '^'].includes(tok.value)) {
        op = tok.value;
        if (op === '+' || op === '-') { lbp = 10; rbp = 11; }
        else if (op === '*' || op === '/') { lbp = 20; rbp = 21; }
        else { lbp = 80; rbp = 79; } // right associative power
      } else if (tok.type === 'num' || tok.type === 'ident' || tok.type === 'lparen' || (tok.type === 'bar' && barDepth === 0)) {
        // implicit multiplication: 2x, 2(x+1), (x+1)(x-1), 2sin(x), 2|x|
        op = '*';
        implicit = true;
        lbp = 20;
        rbp = 21;
      }
      if (!op || lbp < minPrec) break;
      if (!implicit) next();
      const right = parseExpression(rbp);
      left = { type: 'binary', op, left, right };
      left = parsePostfix(left);
    }
    return left;
  }

  function parsePostfix(node) {
    let left = node;
    while (true) {
      const tok = peek();
      if (!tok) break;
      if (tok.type === 'op' && tok.value === '!') {
        next();
        left = { type: 'factorial', arg: left };
      } else if (tok.type === 'deg') {
        next();
        left = { type: 'binary', op: '*', left, right: { type: 'num', value: Math.PI / 180 } };
      } else break;
    }
    return left;
  }

  function parsePrefix() {
    const tok = peek();
    if (!tok) throw new MathError('The expression ends too soon.');
    if (tok.type === 'op' && (tok.value === '-' || tok.value === '+')) {
      next();
      const arg = parseExpression(60);
      return tok.value === '-' ? { type: 'unary', op: '-', arg } : arg;
    }
    return parsePrimary();
  }

  function parsePrimary() {
    const tok = next();
    if (!tok) throw new MathError('The expression ends too soon.');
    if (tok.type === 'num') return { type: 'num', value: tok.value };
    if (tok.type === 'ident') {
      const name = tok.value;
      if (peek()?.type === 'lparen') {
        next(); // (
        const args = [];
        if (peek()?.type !== 'rparen') {
          while (true) {
            args.push(parseExpression(0));
            if (peek()?.type === 'comma') { next(); continue; }
            break;
          }
        }
        const close = next();
        if (!close || close.type !== 'rparen') throw new MathError(`Missing “)” after ${name}(…).`);
        return { type: 'call', name, args };
      }
      return { type: 'var', name };
    }
    if (tok.type === 'lparen') {
      if (peek()?.type === 'rparen') throw new MathError('Empty parentheses “()”.');
      const first = parseExpression(0);
      if (peek()?.type === 'comma') {
        const items = [first];
        while (peek()?.type === 'comma') {
          next();
          items.push(parseExpression(0));
        }
        const close = next();
        if (!close || close.type !== 'rparen') throw new MathError('Missing “)” after coordinate pair.');
        return { type: 'tuple', items };
      }
      const close = next();
      if (!close || close.type !== 'rparen') throw new MathError('Missing closing “)”.');
      return first;
    }
    if (tok.type === 'bar') {
      barDepth += 1;
      let inner;
      try { inner = parseExpression(0); } finally { barDepth -= 1; }
      const close = next();
      if (!close || close.type !== 'bar') throw new MathError('Missing closing “|”.');
      return { type: 'call', name: 'abs', args: [inner] };
    }
    if (tok.type === 'rparen') throw new MathError('Unexpected “)”.');
    if (tok.type === 'comma') throw new MathError('Unexpected comma.');
    throw new MathError(`I didn't expect ${describe(tok)} here.`);
  }

  const ast = parseExpression(0);
  if (pos < tokens.length) {
    const tok = tokens[pos];
    if (tok.type === 'rel') throw new MathError('Unexpected relation symbol.');
    throw new MathError(`I didn't expect ${describe(tok)} here.`);
  }
  return ast;
}

/** Collect every identifier that is used as a variable (not as a function name). */
export function freeVars(ast, out = new Set()) {
  if (!ast) return out;
  switch (ast.type) {
    case 'var': out.add(ast.name); break;
    case 'unary': case 'factorial': freeVars(ast.arg, out); break;
    case 'binary': freeVars(ast.left, out); freeVars(ast.right, out); break;
    case 'call': for (const a of ast.args) freeVars(a, out); break;
    case 'tuple': for (const a of ast.items) freeVars(a, out); break;
    default: break;
  }
  return out;
}

export function hasVar(ast, name) {
  return freeVars(ast).has(name);
}

const BINARY = {
  '+': (a, b) => a + b,
  '-': (a, b) => a - b,
  '*': (a, b) => a * b,
  '/': (a, b) => a / b,
  '^': (a, b) => Math.pow(a, b),
};

function factorial(n) {
  if (!Number.isFinite(n) || n < 0 || Math.floor(n) !== n || n > 170) return NaN;
  let r = 1;
  for (let i = 2; i <= n; i++) r *= i;
  return r;
}

function gcd2(a, b) {
  a = Math.abs(a); b = Math.abs(b);
  while (b) [a, b] = [b, a % b];
  return a;
}

/**
 * Compile an AST into a fast closure.
 * @param {object} ast
 * @param {{vars?: Record<string, number>, numbers?: Record<string, number>}} ctx
 *   vars maps variable names to argument positions in the scope array.
 */
export function compileAst(ast, ctx = {}) {
  const vars = ctx.vars || {};
  const numbers = ctx.numbers || {};

  function build(node) {
    switch (node.type) {
      case 'num': {
        const v = node.value;
        return () => v;
      }
      case 'var': {
        const name = node.name;
        if (Object.prototype.hasOwnProperty.call(vars, name)) {
          const idx = vars[name];
          return (s) => s[idx];
        }
        if (Object.prototype.hasOwnProperty.call(numbers, name)) {
          const v = numbers[name];
          return () => v;
        }
        if (Object.prototype.hasOwnProperty.call(BUILTIN_CONSTANTS, name)) {
          const v = BUILTIN_CONSTANTS[name];
          return () => v;
        }
        if (FUNCTIONS.has(name.toLowerCase())) {
          throw new MathError(`“${name}” is a function — write ${name}(x).`);
        }
        if (['x', 'y', 't', 'theta'].includes(name)) {
          throw new MathError(`“${name}” isn't available in this expression.`);
        }
        throw new MathError(`Unknown symbol “${name}”. Define it with ${name} = 1 to make a slider.`);
      }
      case 'unary': {
        const a = build(node.arg);
        if (node.op === '-') return (s) => -a(s);
        return a;
      }
      case 'factorial': {
        const a = build(node.arg);
        return (s) => factorial(a(s));
      }
      case 'binary': {
        const a = build(node.left);
        const b = build(node.right);
        const f = BINARY[node.op];
        if (!f) throw new MathError(`Unsupported operator “${node.op}”.`);
        return (s) => f(a(s), b(s));
      }
      case 'tuple':
        throw new MathError('A coordinate pair can only be used as a point, vector or parametric curve.');
      case 'call': {
        const name = node.name.toLowerCase();
        const A = node.args.map(build);
        const need = (n) => {
          if (A.length !== n) throw new MathError(`${node.name}() takes ${n} argument${n === 1 ? '' : 's'}.`);
        };
        switch (name) {
          case 'sin': need(1); return (s) => Math.sin(A[0](s));
          case 'cos': need(1); return (s) => Math.cos(A[0](s));
          case 'tan': need(1); return (s) => Math.tan(A[0](s));
          case 'sec': need(1); return (s) => 1 / Math.cos(A[0](s));
          case 'csc': need(1); return (s) => 1 / Math.sin(A[0](s));
          case 'cot': need(1); return (s) => 1 / Math.tan(A[0](s));
          case 'asin': need(1); return (s) => Math.asin(A[0](s));
          case 'acos': need(1); return (s) => Math.acos(A[0](s));
          case 'atan': need(1); return (s) => Math.atan(A[0](s));
          case 'atan2': need(2); return (s) => Math.atan2(A[0](s), A[1](s));
          case 'sinh': need(1); return (s) => Math.sinh(A[0](s));
          case 'cosh': need(1); return (s) => Math.cosh(A[0](s));
          case 'tanh': need(1); return (s) => Math.tanh(A[0](s));
          case 'asinh': need(1); return (s) => Math.asinh(A[0](s));
          case 'acosh': need(1); return (s) => Math.acosh(A[0](s));
          case 'atanh': need(1); return (s) => Math.atanh(A[0](s));
          case 'sqrt': need(1); return (s) => Math.sqrt(A[0](s));
          case 'cbrt': need(1); return (s) => Math.cbrt(A[0](s));
          case 'abs': need(1); return (s) => Math.abs(A[0](s));
          case 'exp': need(1); return (s) => Math.exp(A[0](s));
          case 'ln': need(1); return (s) => Math.log(A[0](s));
          case 'log': case 'log10': need(1); return (s) => Math.log10(A[0](s));
          case 'log2': need(1); return (s) => Math.log2(A[0](s));
          case 'floor': need(1); return (s) => Math.floor(A[0](s));
          case 'ceil': need(1); return (s) => Math.ceil(A[0](s));
          case 'round': need(1); return (s) => Math.round(A[0](s));
          case 'sign': need(1); return (s) => Math.sign(A[0](s));
          case 'min': return (s) => Math.min(...A.map((f) => f(s)));
          case 'max': return (s) => Math.max(...A.map((f) => f(s)));
          case 'hypot': return (s) => Math.hypot(...A.map((f) => f(s)));
          case 'pow': need(2); return (s) => Math.pow(A[0](s), A[1](s));
          case 'mod': need(2); return (s) => { const b = A[1](s); return A[0](s) - b * Math.floor(A[0](s) / b); };
          case 'gcd': {
            if (!A.length) throw new MathError('gcd() needs at least one argument.');
            return (s) => A.map((f) => f(s)).reduce(gcd2);
          }
          case 'lcm': {
            if (!A.length) throw new MathError('lcm() needs at least one argument.');
            return (s) => A.map((f) => f(s)).reduce((x, y) => {
              x = Math.abs(x); y = Math.abs(y);
              return x === 0 || y === 0 ? 0 : (x / gcd2(x, y)) * y;
            });
          }
          default:
            throw new MathError(`Unknown function “${node.name}()”.`);
        }
      }
      default:
        throw new MathError('Unsupported expression.');
    }
  }
  return build(ast);
}

/** Find a top-level relation operator while ignoring nested brackets. */
export function findTopLevelRelation(source) {
  const s = normalizeMath(source);
  let depth = 0;
  for (let i = 0; i < s.length; i++) {
    const ch = s[i];
    if (ch === '(' || ch === '[' || ch === '{') { depth++; continue; }
    if (ch === ')' || ch === ']' || ch === '}') { depth = Math.max(0, depth - 1); continue; }
    if (depth !== 0) continue;
    if (ch === '<' || ch === '>') {
      if (s[i + 1] === '=') return { left: s.slice(0, i).trim(), op: ch + '=', right: s.slice(i + 2).trim(), index: i };
      return { left: s.slice(0, i).trim(), op: ch, right: s.slice(i + 1).trim(), index: i };
    }
    if (ch === '=') {
      return { left: s.slice(0, i).trim(), op: '=', right: s.slice(i + 1).trim(), index: i };
    }
  }
  return null;
}

/** Compile a plain numeric expression (with no free variables), used for slider literals. */
export function evaluateLiteral(source) {
  const ast = parse(source);
  const vars = [...freeVars(ast)].filter((v) => !(v in BUILTIN_CONSTANTS));
  if (vars.length) throw new MathError('Not a plain number.');
  const fn = compileAst(ast, { numbers: {} });
  return fn([]);
}

export function makeBin(op, left, right) {
  return { type: 'binary', op, left, right };
}

export { FUNCTIONS };
