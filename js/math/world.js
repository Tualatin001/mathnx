/**
 * MathWorld — turns editable expression lines into drawable curves, regions,
 * sliders and interactive geometry objects.
 */
import {
  parse, compileAst, freeVars, normalizeMath, findTopLevelRelation,
  BUILTIN_CONSTANTS, MathError,
} from './parser.js';

export const PALETTE = [
  '#3B63F6', // cobalt
  '#FF6B4A', // coral
  '#0E9E7B', // emerald
  '#E29212', // amber
  '#855CF8', // violet
  '#E44C8C', // rose
  '#0D9FBD', // teal
  '#64748B', // slate
];

const GEO_NAMES = ['segment', 'line', 'ray', 'vector', 'circle', 'polygon', 'rotate', 'translate', 'reflect', 'scale', 'midpoint', 'intersection'];
const GEO_CANON = {
  segment: 'Segment', line: 'Line', ray: 'Ray', vector: 'Vector', circle: 'Circle',
  polygon: 'Polygon', rotate: 'Rotate', translate: 'Translate', reflect: 'Reflect',
  scale: 'Scale', midpoint: 'Midpoint', intersection: 'Intersection',
};

let uidCounter = 0;
export function nextId(prefix = 'e') {
  uidCounter += 1;
  return `${prefix}${uidCounter}`;
}

export function fmt(v, digits = 2) {
  if (Number.isNaN(v)) return 'undefined';
  if (!Number.isFinite(v)) return v > 0 ? '∞' : '-∞';
  const r = Number(v.toFixed(digits));
  return String(Object.is(r, -0) ? 0 : r);
}

export function fmtCoord(v) {
  if (!Number.isFinite(v)) return '?';
  let s = (Math.round(v * 100) / 100).toFixed(2).replace(/\.?0+$/, '');
  if (s === '-0') s = '0';
  return s;
}

export function makeSlider(opts = {}) {
  const min = Number.isFinite(opts.min) ? opts.min : -5;
  const max = Number.isFinite(opts.max) && opts.max > min ? opts.max : min + 10;
  let value = Number.isFinite(opts.value) ? opts.value : (Number.isFinite(opts.literal) ? opts.literal : 0);
  if (value < min) value = min;
  if (value > max) value = max;
  return {
    min, max,
    step: Number.isFinite(opts.step) && opts.step > 0 ? opts.step : 0.1,
    value,
    speed: Number.isFinite(opts.speed) ? opts.speed : 0.6,
    loop: opts.loop !== false,
    animate: Boolean(opts.animate),
    _dir: 1,
  };
}

/** Create a clean expression item. */
export function makeItem(text = '', opts = {}) {
  const item = {
    id: opts.id || nextId(),
    text: String(text ?? ''),
    color: opts.color || PALETTE[0],
    hidden: Boolean(opts.hidden),
    dash: opts.dash || null,
    lineWidth: opts.lineWidth || 2.6,
    pointRadius: opts.pointRadius || 5.5,
  };
  if (opts.slider) item.slider = makeSlider({ ...opts.slider, literal: opts.slider.value });
  return item;
}

function isGeoCall(ast) {
  return ast && ast.type === 'call' && GEO_NAMES.includes(ast.name.toLowerCase());
}

function assertFiniteNumber(v, message = 'This does not evaluate to a number.') {
  if (typeof v !== 'number' || Number.isNaN(v)) throw new MathError(message);
  if (!Number.isFinite(v)) throw new MathError('This value is not finite.');
}

/** Try to read a line like "a = 2" as a direct slider literal. */
export function readSliderLiteral(text) {
  try {
    const rel = findTopLevelRelation(text);
    if (!rel || rel.op !== '=') return null;
    const name = rel.left.trim();
    if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) return null;
    if (['x', 'y', 't', 'theta'].includes(name)) return null;
    if (['pi', 'tau', 'phi'].includes(name)) return null;
    const ast = parse(rel.right);
    if (ast.type === 'tuple' || isGeoCall(ast)) return null;
    const raw = [...freeVars(ast)];
    if (raw.some((v) => !(v in BUILTIN_CONSTANTS))) return null;
    const fn = compileAst(ast, { numbers: {} });
    const value = fn([]);
    if (!Number.isFinite(value)) return null;
    return { name, value };
  } catch {
    return null;
  }
}

function isPureConstant(ast, numericNames) {
  for (const v of freeVars(ast)) {
    if (numericNames.has(v)) return false;
    if (!(v in BUILTIN_CONSTANTS)) return false;
  }
  return true;
}

// ---------------------------------------------------------------------------
// Geometry value helpers
// ---------------------------------------------------------------------------
const P = (x, y) => ({ type: 'point', x, y });

function mapPoint(p, map) {
  const q = map(p.x, p.y);
  return P(q.x, q.y);
}

function mapObject(obj, map, radiusScale = 1) {
  switch (obj.type) {
    case 'point': return mapPoint(obj, map);
    case 'segment': case 'line': case 'ray':
      return { type: obj.type, a: mapPoint(obj.a, map), b: mapPoint(obj.b, map) };
    case 'vector':
      return { type: 'vector', a: mapPoint(obj.a, map), b: mapPoint(obj.b, map) };
    case 'circle': {
      const c = mapPoint(obj.c, map);
      return { type: 'circle', c, r: Math.abs(obj.r * radiusScale) };
    }
    case 'polygon':
      return { type: 'polygon', points: obj.points.map((pt) => mapPoint(pt, map)) };
    default:
      throw new MathError('This object cannot be transformed.');
  }
}

function polygonArea(pts) {
  let s = 0;
  for (let i = 0; i < pts.length; i++) {
    const a = pts[i];
    const b = pts[(i + 1) % pts.length];
    s += a.x * b.y - b.x * a.y;
  }
  return s / 2;
}

function polygonPerimeter(pts) {
  let s = 0;
  for (let i = 0; i < pts.length; i++) {
    const a = pts[i];
    const b = pts[(i + 1) % pts.length];
    s += Math.hypot(b.x - a.x, b.y - a.y);
  }
  return s;
}

function geometryMeta(obj) {
  switch (obj.type) {
    case 'point': return `(${fmt(obj.x)}, ${fmt(obj.y)})`;
    case 'circle': return `r = ${fmt(obj.r)} · area = ${fmt(Math.PI * obj.r * obj.r)}`;
    case 'polygon': return `area = ${fmt(Math.abs(polygonArea(obj.points)))} · perimeter = ${fmt(polygonPerimeter(obj.points))}`;
    case 'segment': return `length = ${fmt(Math.hypot(obj.b.x - obj.a.x, obj.b.y - obj.a.y))}`;
    case 'vector': return `⟨${fmt(obj.b.x - obj.a.x)}, ${fmt(obj.b.y - obj.a.y)}⟩ · length = ${fmt(Math.hypot(obj.b.x - obj.a.x, obj.b.y - obj.a.y))}`;
    case 'line': {
      const dx = obj.b.x - obj.a.x;
      const dy = obj.b.y - obj.a.y;
      if (Math.abs(dx) < 1e-10) return `x = ${fmt(obj.a.x)}`;
      const m = dy / dx;
      const c = obj.a.y - m * obj.a.x;
      return `y = ${fmt(m)}x ${c >= 0 ? '+' : '−'} ${fmt(Math.abs(c))}`;
    }
    case 'ray': return 'ray';
    default: return '';
  }
}

function cross2v(a, b) { return a.x * b.y - a.y * b.x; }
function lineParamAllowed(kind, t) {
  if (kind === 'segment') return t >= -1e-9 && t <= 1 + 1e-9;
  if (kind === 'ray') return t >= -1e-9;
  return true;
}
function intersectObjects(o1, o2) {
  const isLine = (o) => o && ['line', 'segment', 'ray'].includes(o.type);
  const isCircle = (o) => o && o.type === 'circle';
  if (isLine(o1) && isLine(o2)) {
    const p = o1.a, r = { x: o1.b.x - o1.a.x, y: o1.b.y - o1.a.y };
    const q = o2.a, sv = { x: o2.b.x - o2.a.x, y: o2.b.y - o2.a.y };
    const den = cross2v(r, sv);
    if (Math.abs(den) < 1e-10) throw new MathError('These lines are parallel — they do not intersect.');
    const qp = { x: q.x - p.x, y: q.y - p.y };
    const t = cross2v(qp, sv) / den;
    const u = cross2v(qp, r) / den;
    if (!lineParamAllowed(o1.type, t) || !lineParamAllowed(o2.type, u)) {
      throw new MathError('The segments/rays do not meet inside their allowed range.');
    }
    return P(p.x + r.x * t, p.y + r.y * t);
  }
  if ((isLine(o1) && isCircle(o2)) || (isCircle(o1) && isLine(o2))) {
    const line = isLine(o1) ? o1 : o2;
    const circ = isCircle(o1) ? o1 : o2;
    const p = line.a;
    const r = { x: line.b.x - line.a.x, y: line.b.y - line.a.y };
    const fx = p.x - circ.c.x, fy = p.y - circ.c.y;
    const A = r.x * r.x + r.y * r.y;
    if (A < 1e-12) throw new MathError('The line needs two different points.');
    const B = 2 * (fx * r.x + fy * r.y);
    const C = fx * fx + fy * fy - circ.r * circ.r;
    const disc = B * B - 4 * A * C;
    if (disc < -1e-9) throw new MathError('The line and circle do not intersect.');
    const sq = Math.sqrt(Math.max(0, disc));
    const ts = [(-B - sq) / (2 * A), (-B + sq) / (2 * A)].filter((t) => lineParamAllowed(line.type, t)).sort((a, b) => a - b);
    if (!ts.length) throw new MathError('The segment/ray does not meet the circle.');
    const t = ts[0];
    return P(p.x + r.x * t, p.y + r.y * t);
  }
  if (isCircle(o1) && isCircle(o2)) {
    const c1 = o1.c, c2 = o2.c, r1 = o1.r, r2 = o2.r;
    const dx = c2.x - c1.x, dy = c2.y - c1.y;
    const d = Math.hypot(dx, dy);
    if (d < 1e-9) throw new MathError('Concentric circles do not have isolated intersection points.');
    if (d > r1 + r2 + 1e-9 || d < Math.abs(r1 - r2) - 1e-9) throw new MathError('The circles do not intersect.');
    const a = (r1 * r1 - r2 * r2 + d * d) / (2 * d);
    const h2 = r1 * r1 - a * a;
    const mx = c1.x + (a * dx) / d, my = c1.y + (a * dy) / d;
    if (h2 <= 1e-12) return P(mx, my);
    const h = Math.sqrt(h2);
    const rx = (-dy * h) / d, ry = (dx * h) / d;
    const pA = P(mx + rx, my + ry), pB = P(mx - rx, my - ry);
    // Deterministic pick: leftmost, then lowest point.
    return (pA.x < pB.x - 1e-9 || (Math.abs(pA.x - pB.x) <= 1e-9 && pA.y <= pB.y)) ? pA : pB;
  }
  throw new MathError('Intersection() expects lines, segments, rays or circles.');
}

// ---------------------------------------------------------------------------
// MathWorld
// ---------------------------------------------------------------------------
export class MathWorld {
  constructor(items = []) {
    this.items = items.map((it) => {
      const copy = { ...it };
      if (it.slider) copy.slider = makeSlider({ ...it.slider, value: it.slider.value });
      return copy;
    });
    this.listeners = new Set();
    this.renderables = [];
    this.infos = new Map();
    this.numericValues = {};
    this.numericDefs = new Map();
    this.recompile();
  }

  subscribe(fn) { this.listeners.add(fn); return () => this.listeners.delete(fn); }
  emit(evt = { type: 'change' }) { for (const fn of this.listeners) fn(evt); }

  getItem(id) { return this.items.find((it) => it.id === id); }
  getInfo(id) { return this.infos.get(id); }
  getRenderable(id) { return this.renderables.find((r) => r.itemId === id); }

  setItems(items) {
    this.items = items;
    this.recompile();
    this.emit();
  }

  addItem(text = '', opts = {}) {
    const item = makeItem(text, { color: opts.color || PALETTE[this.items.length % PALETTE.length], ...opts });
    if (opts.slider) item.slider = makeSlider({ ...opts.slider, literal: opts.literal ?? opts.slider.value });
    this.items.push(item);
    this.syncSliderFromText(item);
    this.recompile();
    this.emit();
    return item;
  }

  removeItem(id) {
    const idx = this.items.findIndex((it) => it.id === id);
    if (idx >= 0) {
      this.items.splice(idx, 1);
      this.recompile();
      this.emit();
    }
  }

  /** Update text. Direct numeric literals resync their slider value. */
  setText(id, text) {
    const item = this.getItem(id);
    if (!item) return;
    item.text = text;
    this.syncSliderFromText(item);
    this.recompile();
    this.emit();
  }

  syncSliderFromText(item) {
    const lit = readSliderLiteral(item.text);
    if (lit) {
      if (!item.slider) {
        item.slider = makeSlider({ literal: lit.value });
        if (lit.value > item.slider.max || lit.value < item.slider.min) {
          item.slider.min = Math.min(item.slider.min, lit.value);
          item.slider.max = Math.max(item.slider.max, lit.value);
        }
      } else {
        item.slider.value = lit.value;
        if (lit.value < item.slider.min) item.slider.min = lit.value;
        if (lit.value > item.slider.max) item.slider.max = lit.value;
        item.slider._dir = 1;
      }
    } else if (item.slider) {
      delete item.slider;
    }
  }

  setColor(id, color) {
    const item = this.getItem(id);
    if (!item) return;
    item.color = color;
    this.recompile();
    this.emit();
  }

  toggleHidden(id) {
    const item = this.getItem(id);
    if (!item) return;
    item.hidden = !item.hidden;
    this.recompile();
    this.emit();
  }

  updateSliderValue(id, value) {
    const item = this.getItem(id);
    if (!item || !item.slider) return;
    const v = Math.max(item.slider.min, Math.min(item.slider.max, Number(value)));
    if (!Number.isFinite(v)) return;
    item.slider.value = v;
    item.slider._dir = 1;
    this.recompile();
    this.emit();
  }

  updateSliderMeta(id, patch) {
    const item = this.getItem(id);
    if (!item || !item.slider) return;
    const s = item.slider;
    if (patch.min !== undefined) s.min = Number(patch.min);
    if (patch.max !== undefined) s.max = Number(patch.max);
    if (!(s.max > s.min)) { s.max = s.min + 1; }
    if (patch.step !== undefined) s.step = Math.max(1e-4, Number(patch.step) || 0.1);
    if (patch.speed !== undefined) s.speed = Number(patch.speed) || 0;
    if (patch.loop !== undefined) s.loop = Boolean(patch.loop);
    if (patch.animate !== undefined) s.animate = Boolean(patch.animate);
    if (patch.value !== undefined) s.value = Number(patch.value);
    s.value = Math.max(s.min, Math.min(s.max, s.value));
    if (!Number.isFinite(s.value)) s.value = s.min;
    this.recompile();
    this.emit();
  }

  /** Update a literal point by dragging. */
  updatePointLiteral(id, x, y) {
    const item = this.getItem(id);
    const info = this.getInfo(id);
    if (!item || !info || (info.kind !== 'geometry' && info.kind !== 'point') || !info.draggable) return;
    const rel = findTopLevelRelation(item.text);
    const nx = Math.round(x * 100) / 100;
    const ny = Math.round(y * 100) / 100;
    item.text = rel && rel.op === '='
      ? `${rel.left} = (${fmtCoord(nx)}, ${fmtCoord(ny)})`
      : `(${fmtCoord(nx)}, ${fmtCoord(ny)})`;
    this.syncSliderFromText(item);
    this.recompile();
    this.emit();
  }

  hasAnimated() {
    return this.items.some((it) => it.slider && this.getInfo(it.id)?.direct && it.slider.animate);
  }

  resetAnimated() {
    let changed = false;
    for (const it of this.items) {
      if (it.slider && it.slider.animate) {
        it.slider.value = it.slider.from !== undefined ? it.slider.from : it.slider.min;
        it.slider._dir = 1;
        changed = true;
      }
    }
    if (changed) { this.recompile(); this.emit(); }
  }

  /** Advance animated sliders. Returns true when something moved. */
  tick(dt) {
    let moved = false;
    const d = Math.min(Math.max(dt, 0), 0.08);
    for (const it of this.items) {
      const s = it.slider;
      if (!s || !s.animate) continue;
      const info = this.getInfo(it.id);
      if (!info || !info.direct) continue;
      const span = s.max - s.min;
      if (span <= 0 || s.speed === 0) continue;
      let v = s.value + s.speed * d * (s._dir || 1);
      if (s.loop) {
        if (v > s.max) v = s.min + ((v - s.min) % span);
        if (v < s.min) v = s.max - ((s.max - v) % span);
      } else {
        if (v >= s.max) { v = s.max; s._dir = -1; }
        else if (v <= s.min) { v = s.min; s._dir = 1; }
      }
      s.value = v;
      moved = true;
      this.emit({ type: 'tick', itemId: it.id, value: v });
    }
    if (moved) this.recompile(false);
    return moved;
  }

  // -------------------------------------------------------------------------
  // Compilation
  // -------------------------------------------------------------------------
  recompile(shouldEmit = false) {
    const infos = new Map();
    const descs = [];
    const numericDefs = new Map();

    for (const item of this.items) {
      const desc = { item, kind: 'empty', error: null, name: null };
      infos.set(item.id, desc);
      descs.push(desc);
      this.classify(item, desc);
      if (desc.kind === 'number' && !desc.error) {
        numericDefs.set(desc.name, desc);
      }
    }
    this.numericDefs = numericDefs;
    this.infos = infos;

    // ----- Resolve numeric variables (sliders and derived values) -----
    const values = {};
    const resolving = new Set();
    const resolved = new Set();
    const resolveNumeric = (name) => {
      if (resolved.has(name)) return;
      if (resolving.has(name)) throw new MathError(`“${name}” depends on itself.`);
      const desc = numericDefs.get(name);
      if (!desc) throw new MathError(`Unknown symbol “${name}”.`);
      if (desc.error) throw new MathError(desc.error);
      const item = desc.item;
      resolving.add(name);
      try {
        const raw = [...freeVars(desc.ast)];
        const deps = raw.filter((v) => numericDefs.has(v));
        const unknown = raw.filter((v) => !numericDefs.has(v) && !(v in BUILTIN_CONSTANTS));
        if (unknown.length) {
          throw new MathError(`Unknown symbol “${unknown[0]}”. Define it first with ${unknown[0]} = 1.`);
        }
        for (const dep of deps) resolveNumeric(dep);
        const fn = compileAst(desc.ast, { numbers: values });
        const result = fn([]);
        desc.direct = deps.length === 0;
        if (!Number.isFinite(result) || Number.isNaN(result)) {
          throw new MathError('This does not evaluate to a finite number.');
        }
        if (desc.direct) {
          // Literal value of the expression, independent of slider state.
          const literal = compileAst(desc.ast, { numbers: {} })([]);
          desc.literal = literal;
          if (!item.slider) {
            item.slider = makeSlider({ literal });
            if (literal > item.slider.max || literal < item.slider.min) {
              item.slider.min = Math.min(item.slider.min, literal);
              item.slider.max = Math.max(item.slider.max, literal);
            }
          }
          const s = item.slider;
          if (!Number.isFinite(s.value)) s.value = literal;
          s.value = Math.max(s.min, Math.min(s.max, s.value));
          desc.value = s.value;
          desc.slider = s;
        } else {
          if (item.slider) delete item.slider;
          desc.value = result;
          desc.direct = false;
        }
        values[name] = desc.value;
        resolved.add(name);
      } catch (err) {
        desc.error = err instanceof MathError ? err.message : 'Invalid definition.';
      } finally {
        resolving.delete(name);
      }
    };
    for (const name of numericDefs.keys()) resolveNumeric(name);
    this.numericValues = values;

    // ----- Geometry registry -----
    const geoDefs = new Map();
    for (const desc of descs) {
      if ((desc.kind === 'geometry' || desc.kind === 'point') && desc.name && !desc.error) {
        geoDefs.set(desc.name, desc);
      }
    }
    const geoCache = new Map();
    const geoVisiting = new Set();
    const assertNumbers = (ast) => {
      for (const v of freeVars(ast)) {
        if (numericDefs.has(v) && !(v in values)) {
          throw new MathError(`“${v}” isn't defined correctly.`);
        }
      }
    };
    const scalarEval = (ast) => {
      assertNumbers(ast);
      const fn = compileAst(ast, { numbers: values });
      const v = fn([]);
      if (typeof v !== 'number') throw new MathError('Expected a number.');
      return v;
    };

    const buildPoint = (desc) => {
      assertNumbers(desc.ax); assertNumbers(desc.ay);
      const x = compileAst(desc.ax, { numbers: values })([]);
      const y = compileAst(desc.ay, { numbers: values })([]);
      if (!Number.isFinite(x) || !Number.isFinite(y)) throw new MathError('Point coordinates must be finite numbers.');
      return P(x, y);
    };

    const getGeo = (name) => {
      if (geoCache.has(name)) {
        const entry = geoCache.get(name);
        if (entry.error) throw entry.error;
        return entry.value;
      }
      if (geoVisiting.has(name)) throw new MathError(`“${name}” refers to itself.`);
      const desc = geoDefs.get(name);
      if (!desc) throw new MathError(`Unknown shape “${name}”.`);
      geoVisiting.add(name);
      try {
        const value = desc.kind === 'point' ? buildPoint(desc) : evalGeoCall(desc.ast);
        geoCache.set(name, { value });
        return value;
      } catch (err) {
        const e = err instanceof MathError ? err : new MathError(err.message || 'Invalid shape.');
        geoCache.set(name, { error: e });
        throw e;
      } finally {
        geoVisiting.delete(name);
      }
    };

    const evalGeoCall = (ast) => {
      const lower = ast.name.toLowerCase();
      if (!GEO_NAMES.includes(lower)) throw new MathError(`Unknown shape function “${ast.name}()”.`);
      const args = ast.args;
      const asPoint = (val, label) => {
        if (!val || val.type !== 'point') throw new MathError(`${GEO_CANON[lower]}() expected ${label || 'a point'}.`);
        return val;
      };
      const evalArg = (node) => {
        if (node.type === 'tuple') {
          if (node.items.length !== 2) throw new MathError('A coordinate pair needs exactly two numbers.');
          const x = scalarEval(node.items[0]);
          const y = scalarEval(node.items[1]);
          if (!Number.isFinite(x) || !Number.isFinite(y)) throw new MathError('Coordinates must be finite numbers.');
          return P(x, y);
        }
        if (node.type === 'var' && geoDefs.has(node.name)) return getGeo(node.name);
        if (node.type === 'call' && GEO_NAMES.includes(node.name.toLowerCase())) return evalGeoCall(node);
        // A single identifier known as a numeric variable or constant, or any arithmetic expression.
        return scalarEval(node);
      };
      const need = (min, max = min) => {
        if (args.length < min || args.length > max) {
          throw new MathError(max === min
            ? `${GEO_CANON[lower]}() takes ${min} argument${min === 1 ? '' : 's'}.`
            : `${GEO_CANON[lower]}() takes ${min}–${max} arguments.`);
        }
      };

      switch (lower) {
        case 'segment': case 'line': case 'ray': {
          need(2);
          const a = asPoint(evalArg(args[0]), 'two points');
          const b = asPoint(evalArg(args[1]), 'two points');
          return { type: lower, a, b };
        }
        case 'vector': {
          need(1, 2);
          if (args.length === 1) {
            const b = asPoint(evalArg(args[0]), 'a point');
            return { type: 'vector', a: P(0, 0), b };
          }
          const a = asPoint(evalArg(args[0]), 'two points');
          const b = asPoint(evalArg(args[1]), 'two points');
          return { type: 'vector', a, b };
        }
        case 'midpoint': {
          need(2);
          const a = asPoint(evalArg(args[0]), 'two points');
          const b = asPoint(evalArg(args[1]), 'two points');
          return P((a.x + b.x) / 2, (a.y + b.y) / 2);
        }
        case 'intersection': {
          need(2);
          return intersectObjects(evalArg(args[0]), evalArg(args[1]));
        }
        case 'circle': {
          need(2);
          const c = asPoint(evalArg(args[0]), 'a center point');
          const second = evalArg(args[1]);
          let r;
          if (second && second.type === 'point') r = Math.hypot(second.x - c.x, second.y - c.y);
          else if (typeof second === 'number') r = second;
          else throw new MathError('Circle() needs a radius or a point on the circle.');
          if (!Number.isFinite(r)) throw new MathError('Circle radius must be finite.');
          if (r <= 0) throw new MathError('Circle radius must be greater than 0.');
          return { type: 'circle', c, r };
        }
        case 'polygon': {
          need(3, 24);
          const points = args.map((a, i) => asPoint(evalArg(a), `point ${i + 1}`));
          return { type: 'polygon', points };
        }
        case 'rotate': {
          need(2, 3);
          const obj = evalArg(args[0]);
          if (!obj || typeof obj !== 'object' || !obj.type) throw new MathError('Rotate() needs a point, shape or curve first.');
          const angle = evalArg(args[1]);
          if (typeof angle !== 'number') throw new MathError('Rotation angle must be a number (use ° for degrees).');
          const center = args[2] !== undefined ? asPoint(evalArg(args[2]), 'a center point') : P(0, 0);
          const cs = Math.cos(angle), sn = Math.sin(angle);
          return mapObject(obj, (x, y) => {
            const dx = x - center.x, dy = y - center.y;
            return { x: center.x + dx * cs - dy * sn, y: center.y + dx * sn + dy * cs };
          });
        }
        case 'translate': {
          need(2, 3);
          const obj = evalArg(args[0]);
          if (!obj || typeof obj !== 'object' || !obj.type) throw new MathError('Translate() needs a point or shape first.');
          let dx, dy;
          if (args.length === 2) {
            const v = asPoint(evalArg(args[1]), 'a translation vector like (2, 1)');
            dx = v.x; dy = v.y;
          } else {
            const a = asPoint(evalArg(args[1]), 'two points');
            const b = asPoint(evalArg(args[2]), 'two points');
            dx = b.x - a.x; dy = b.y - a.y;
          }
          return mapObject(obj, (x, y) => ({ x: x + dx, y: y + dy }));
        }
        case 'reflect': {
          need(2, 3);
          const obj = evalArg(args[0]);
          if (!obj || typeof obj !== 'object' || !obj.type) throw new MathError('Reflect() needs a point or shape first.');
          let a, b;
          if (args.length === 3) {
            a = asPoint(evalArg(args[1]), 'two points on the mirror line');
            b = asPoint(evalArg(args[2]), 'two points on the mirror line');
          } else {
            const lineObj = evalArg(args[1]);
            if (!lineObj || !['line', 'segment', 'ray'].includes(lineObj.type)) {
              throw new MathError('Reflect() needs a line, or two points for the mirror line.');
            }
            a = lineObj.a; b = lineObj.b;
          }
          const dx = b.x - a.x, dy = b.y - a.y;
          const len2 = dx * dx + dy * dy;
          if (len2 < 1e-14) throw new MathError('The mirror line needs two different points.');
          return mapObject(obj, (x, y) => {
            const t = ((x - a.x) * dx + (y - a.y) * dy) / len2;
            const px = a.x + t * dx, py = a.y + t * dy;
            return { x: 2 * px - x, y: 2 * py - y };
          });
        }
        case 'scale': {
          need(2, 3);
          const obj = evalArg(args[0]);
          if (!obj || typeof obj !== 'object' || !obj.type) throw new MathError('Scale() needs a point or shape first.');
          const k = evalArg(args[1]);
          if (typeof k !== 'number' || !Number.isFinite(k)) throw new MathError('Scale factor must be a number.');
          const center = args[2] !== undefined ? asPoint(evalArg(args[2]), 'a center point') : P(0, 0);
          return mapObject(obj, (x, y) => ({ x: center.x + (x - center.x) * k, y: center.y + (y - center.y) * k }), Math.abs(k));
        }
        default:
          throw new MathError(`Unknown shape function “${ast.name}()”.`);
      }
    };

    // ----- Compile drawables -----
    const renderables = [];
    for (const desc of descs) {
      const item = desc.item;
      if (desc.error || desc.kind === 'empty' || desc.kind === 'number') continue;
      try {
        assertNumbersForDesc(desc, numericDefs, values);
        if (desc.kind === 'explicit') {
          const fn = compileAst(desc.ast, { vars: { x: 0 }, numbers: values });
          fn(0);
          renderables.push({
            itemId: item.id, kind: 'explicit', fn, color: item.color, name: desc.name,
            dash: item.dash, lineWidth: item.lineWidth, hidden: item.hidden,
          });
        } else if (desc.kind === 'explicitY') {
          const fn = compileAst(desc.ast, { vars: { y: 0 }, numbers: values });
          fn(0);
          renderables.push({
            itemId: item.id, kind: 'explicitY', fn, color: item.color, name: desc.name,
            dash: item.dash, lineWidth: item.lineWidth, hidden: item.hidden,
          });
        } else if (desc.kind === 'polar') {
          const fn = compileAst(desc.ast, { vars: { theta: 0 }, numbers: values });
          fn(0);
          renderables.push({
            itemId: item.id, kind: 'polar', fn, color: item.color, name: desc.name,
            dash: item.dash, lineWidth: item.lineWidth, hidden: item.hidden,
          });
        } else if (desc.kind === 'param') {
          const fx = compileAst(desc.ax, { vars: { t: 0 }, numbers: values });
          const fy = compileAst(desc.ay, { vars: { t: 0 }, numbers: values });
          const t0 = Number.isFinite(desc.t0) ? desc.t0 : 0;
          const t1 = Number.isFinite(desc.t1) ? desc.t1 : Math.PI * 2;
          fx(t0); fy(t1);
          renderables.push({
            itemId: item.id, kind: 'param', fx, fy, t0, t1, color: item.color, name: desc.name,
            dash: item.dash, lineWidth: item.lineWidth, hidden: item.hidden,
          });
        } else if (desc.kind === 'implicit' || desc.kind === 'region') {
          const fn = compileAst(desc.ast, { vars: { x: 0, y: 1 }, numbers: values });
          fn([0, 0]);
          renderables.push({
            itemId: item.id, kind: desc.kind, fn, op: desc.op, color: item.color,
            dash: item.dash, lineWidth: item.lineWidth, hidden: item.hidden,
          });
        } else if (desc.kind === 'point') {
          let object;
          if (desc.name) object = getGeo(desc.name);
          else {
            object = buildPoint(desc);
            geoCache.set(`__anon_${item.id}`, { value: object });
          }
          desc.object = object;
          desc.meta = geometryMeta(object);
          desc.draggable = Boolean(desc.literalPoint);
          renderables.push({
            itemId: item.id, kind: 'geometry', object, color: item.color, name: desc.name,
            hidden: item.hidden, pointRadius: item.pointRadius, dash: item.dash, lineWidth: item.lineWidth,
          });
        } else if (desc.kind === 'geometry') {
          const object = desc.name ? getGeo(desc.name) : evalGeoCall(desc.ast);
          desc.object = object;
          desc.meta = geometryMeta(object);
          renderables.push({
            itemId: item.id, kind: 'geometry', object, color: item.color, name: desc.name,
            hidden: item.hidden, pointRadius: item.pointRadius, dash: item.dash, lineWidth: item.lineWidth,
          });
        }
      } catch (err) {
        desc.error = err instanceof MathError ? err.message : (err.message || 'Could not draw this.');
      }
    }

    this.renderables = renderables;
    if (shouldEmit) this.emit();
  }

  // -------------------------------------------------------------------------
  // Classification
  // -------------------------------------------------------------------------
  classify(item, desc) {
    const rawText = String(item.text ?? '').trim();
    if (!rawText) { desc.kind = 'empty'; return; }
    const text = normalizeMath(rawText);
    const rel = findTopLevelRelation(text);

    const parseSafe = (src, label) => {
      if (!src) throw new MathError(`Add something on the ${label} side of the expression.`);
      return parse(src);
    };

    try {
      if (rel) {
        if (rel.op === '=') {
          const lhs = rel.left;
          const rhs = rel.right;

          // y = f(x)  |  x = f(y)  |  r = f(θ)
          if (/^[A-Za-z_][A-Za-z0-9_]*$/.test(lhs)) {
            const name = lhs;
            const ast = parseSafe(rhs, 'right');
            if (name === 'y') {
              desc.kind = 'explicit'; desc.ast = ast; desc.name = null; return;
            }
            if (name === 'x') {
              desc.kind = 'explicitY'; desc.ast = ast; desc.name = null; return;
            }
            const vars = freeVars(ast);
            if (name === 'r' && vars.has('theta') && !vars.has('t')) {
              desc.kind = 'polar'; desc.ast = ast; desc.name = null; return;
            }
            if (name === 't' || name === 'theta') {
              throw new MathError(`“${name}” is reserved. Try “y = …” or “r = …”.`);
            }
            if (ast.type === 'tuple') {
              if (ast.items.length !== 2) throw new MathError('Points and parametric curves need exactly two coordinates: (x, y).');
              if (vars.has('t')) {
                desc.kind = 'param'; desc.ax = ast.items[0]; desc.ay = ast.items[1]; desc.name = name;
                desc.t0 = item.t0; desc.t1 = item.t1;
              } else {
                desc.kind = 'point'; desc.ax = ast.items[0]; desc.ay = ast.items[1]; desc.name = name;
                desc.literalPoint = isPureConstant(desc.ax, new Set([name])) && isPureConstant(desc.ay, new Set([name]));
                // literalPoint will be refined after numeric defs are known (see below).
                desc._rawVars = [...vars];
              }
              return;
            }
            if (isGeoCall(ast)) {
              desc.kind = 'geometry'; desc.ast = ast; desc.name = name; return;
            }
            if (vars.has('t') || vars.has('theta')) {
              throw new MathError('“t” and “θ” only work in parametric curves like Orbit = (cos(t), sin(t)) or in r = f(θ).');
            }
            if (vars.has('y')) {
              throw new MathError(vars.has('x')
                ? 'Use “y = …” for a function of x, or write the full equation like x^2 + y^2 = 25.'
                : 'Use “x = …” for x written in terms of y.');
            }
            if (vars.has('x')) {
              desc.kind = 'explicit'; desc.ast = ast; desc.name = name; return;
            }
            // numeric variable (slider or derived constant)
            desc.kind = 'number'; desc.ast = ast; desc.name = name;
            return;
          }

          // f(x) = expression
          const fnMatch = /^([A-Za-z_][A-Za-z0-9_]*)\s*\(\s*([A-Za-z_][A-Za-z0-9_]*)\s*\)$/.exec(lhs);
          if (fnMatch && fnMatch[2] === 'x') {
            const ast = parseSafe(rhs, 'right');
            desc.kind = 'explicit'; desc.ast = ast; desc.name = fnMatch[1]; return;
          }
          if (fnMatch) {
            throw new MathError('Function definitions look like f(x) = x^2.');
          }

          // General equation → implicit curve
          const left = parseSafe(lhs, 'left');
          const right = parseSafe(rhs, 'right');
          desc.kind = 'implicit';
          desc.ast = { type: 'binary', op: '-', left, right };
          desc.op = '=';
          const vars = new Set([...freeVars(left), ...freeVars(right)]);
          if (vars.has('t') || vars.has('theta')) {
            throw new MathError('Equations can only use x and y (plus sliders).');
          }
          if (!vars.has('x') && !vars.has('y')) {
            // Could be a bare true/false relation such as 2 + 2 = 4.
            desc.kind = 'empty';
            throw new MathError('This has no x or y to graph. Try “y = …” or “a = 2” for a slider.');
          }
          return;
        }

        // Inequality → shaded region
        const left = parseSafe(rel.left, 'left');
        const right = parseSafe(rel.right, 'right');
        desc.kind = 'region';
        desc.ast = { type: 'binary', op: '-', left, right };
        desc.op = rel.op;
        const vars = new Set([...freeVars(left), ...freeVars(right)]);
        if (vars.has('t') || vars.has('theta')) throw new MathError('Inequalities can only use x and y (plus sliders).');
        if (!vars.has('x') && !vars.has('y')) throw new MathError('Inequalities need x or y to shade a region.');
        return;
      }

      // No relation
      const ast = parse(text);
      const vars = freeVars(ast);
      if (ast.type === 'tuple') {
        if (ast.items.length !== 2) throw new MathError('Points and parametric curves need exactly two coordinates: (x, y).');
        if (vars.has('t')) {
          desc.kind = 'param'; desc.ax = ast.items[0]; desc.ay = ast.items[1]; desc.name = null;
          desc.t0 = item.t0; desc.t1 = item.t1;
        } else {
          desc.kind = 'point'; desc.ax = ast.items[0]; desc.ay = ast.items[1]; desc.name = null;
          desc._rawVars = [...vars];
          desc.literalPoint = true;
        }
        return;
      }
      if (isGeoCall(ast)) {
        desc.kind = 'geometry'; desc.ast = ast; desc.name = null; return;
      }
      if (vars.has('t')) throw new MathError('Parametric curves look like (cos(t), sin(t)) or Orbit = (cos(t), sin(t)).');
      if (vars.has('theta')) throw new MathError('Polar curves look like r = 3 cos(4θ).');
      if (vars.has('x') && vars.has('y')) throw new MathError('Write an equation, like x^2 + y^2 = 25.');
      if (vars.has('y')) throw new MathError('Did you mean x = … (for x in terms of y) or an equation like y^2 = x?');
      if (vars.has('x')) {
        desc.kind = 'explicit'; desc.ast = ast; desc.name = null; return;
      }
      throw new MathError('Bare constants don’t draw. Try “y = 2” for a horizontal line, or “a = 2” for a slider.');
    } catch (err) {
      desc.error = err instanceof MathError ? err.message : (err.message || 'Invalid expression.');
    }
  }
}

/** Validate numeric references before compiling closures. */
function assertNumbersForDesc(desc, numericDefs, values) {
  const asts = [];
  if (desc.ast) asts.push(desc.ast);
  if (desc.ax) asts.push(desc.ax);
  if (desc.ay) asts.push(desc.ay);
  // Geometry calls are validated lazily inside geometry evaluation.
  if (desc.kind === 'geometry') return;
  for (const ast of asts) {
    for (const v of freeVars(ast)) {
      if (numericDefs.has(v) && !(v in values)) {
        throw new MathError(`“${v}” isn't defined correctly.`);
      }
    }
  }
  // Points defined with a tuple: refine literal draggability now that numeric names are known.
  if (desc.kind === 'point' && !desc.name) {
    // unnamed points have no named numeric collision, keep as set during classify
  }
  if (desc.kind === 'point' && desc._rawVars) {
    desc.literalPoint = desc._rawVars.every((v) => !numericDefs.has(v) && (v in BUILTIN_CONSTANTS));
  }
}
