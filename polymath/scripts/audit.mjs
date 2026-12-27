#!/usr/bin/env node
/**
 * Zero-dependency content + dataset audit for Polymath.
 * Run: node scripts/audit.mjs
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const problems = [];
const warnings = [];
const fail = (msg) => problems.push(msg);
const warn = (msg) => warnings.push(msg);
const readJson = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));
const exists = (rel) => fs.existsSync(path.join(root, rel));

const { WORLDS } = await import('../js/content/worlds.js');
const { LESSONS, LESSON_BY_ID, TOTAL_STEPS, ALL_CONCEPTS, lessonsOfWorld } = await import('../js/content/lessons.js');
const { PATHS } = await import('../js/content/paths.js');
const { SPARKS } = await import('../js/content/sparks.js');
const { SOURCES, LEARNING_NOTES } = await import('../js/content/sources.js');

// ── Worlds & lessons ────────────────────────────────────────────────────────
if (WORLDS.length !== 7) fail(`expected 7 worlds, found ${WORLDS.length}`);
const worldIds = new Set(WORLDS.map((w) => w.id));
if (worldIds.size !== WORLDS.length) fail('duplicate world ids');
for (const w of WORLDS) {
  for (const key of ['id', 'name', 'eyebrow', 'tagline', 'blurb', 'accent', 'accent2', 'glyph', 'icon', 'lessons', 'outcomes']) {
    if (!w[key]) fail(`world ${w.id || '?'} missing ${key}`);
  }
  if (!/^#[0-9A-Fa-f]{6}$/.test(w.accent) || !/^#[0-9A-Fa-f]{6}$/.test(w.accent2)) fail(`world ${w.id}: accent must be 6-digit hex`);
  if (!Array.isArray(w.lessons) || w.lessons.length !== 2) fail(`world ${w.id}: expected 2 lessons`);
  for (const id of w.lessons || []) {
    const l = LESSON_BY_ID[id];
    if (!l) fail(`world ${w.id}: unknown lesson ${id}`);
    else if (l.world !== w.id) fail(`lesson ${id} listed in world ${w.id} but has world ${l.world}`);
  }
  const wl = lessonsOfWorld(w.id);
  if (wl.length !== (w.lessons || []).length) fail(`world ${w.id}: lesson order/count mismatch`);
}

if (LESSONS.length !== 14) fail(`expected 14 lessons, found ${LESSONS.length}`);
const lessonIds = new Set();
const sceneNames = new Set();
const ALLOWED = new Set(['explore', 'challenge', 'choice', 'numeric', 'insight']);
let numericCount = 0;
let choiceCount = 0;
let challengeCount = 0;
for (const l of LESSONS) {
  if (lessonIds.has(l.id)) fail(`duplicate lesson id ${l.id}`);
  lessonIds.add(l.id);
  if (!worldIds.has(l.world)) fail(`lesson ${l.id}: unknown world`);
  for (const key of ['title', 'subtitle', 'hook', 'level']) if (!l[key]) fail(`lesson ${l.id}: missing ${key}`);
  if (!Number.isFinite(l.minutes) || l.minutes < 1) fail(`lesson ${l.id}: bad minutes`);
  if (!Array.isArray(l.outcomes) || l.outcomes.length < 2) fail(`lesson ${l.id}: needs at least 2 outcomes`);
  if (!Array.isArray(l.steps) || l.steps.length !== 5) fail(`lesson ${l.id}: expected 5 steps, found ${l.steps?.length}`);
  const insights = l.steps.filter((s) => s.type === 'insight');
  if (insights.length !== 1) fail(`lesson ${l.id}: expected exactly 1 insight step`);
  if (l.steps[l.steps.length - 1].type !== 'insight') warn(`lesson ${l.id}: insight is not the final step`);
  l.steps.forEach((s, i) => {
    const where = `${l.id}[${i}]`;
    if (!ALLOWED.has(s.type)) fail(`${where}: unknown step type ${s.type}`);
    if (!s.title) fail(`${where}: missing title`);
    if (!s.body && !s.question && !s.insight) fail(`${where}: missing body/question`);
    if (s.scene) {
      sceneNames.add(s.scene);
      if (!exists(`js/scenes/${s.scene}.js`)) fail(`${where}: scene file js/scenes/${s.scene}.js missing`);
      if (!s.config || typeof s.config !== 'object') fail(`${where}: scene ${s.scene} missing config`);
    }
    if (s.type === 'challenge') {
      challengeCount++;
      if (!s.scene) fail(`${where}: challenge without scene`);
      if (!s.goal) fail(`${where}: challenge missing goal`);
      if (!s.hint) fail(`${where}: challenge missing hint`);
      if (!s.success) fail(`${where}: challenge missing success copy`);
    }
    if (s.type === 'choice') {
      choiceCount++;
      if (!Array.isArray(s.options) || s.options.length !== 4) fail(`${where}: choice needs 4 options`);
      const correct = s.options.filter((o) => o.correct);
      if (correct.length !== 1) fail(`${where}: choice must have exactly 1 correct option (has ${correct.length})`);
      s.options.forEach((o, j) => {
        if (!o.text) fail(`${where}: option ${j} missing text`);
        if (o.correct && !o.feedback) fail(`${where}: correct option missing feedback`);
        if (!o.correct && !o.wrong) fail(`${where}: wrong option ${j} missing feedback`);
      });
      if (!s.question || !s.explain) fail(`${where}: choice missing question/explain`);
    }
    if (s.type === 'numeric') {
      numericCount++;
      if (typeof s.answer !== 'number') fail(`${where}: numeric answer must be number`);
      if (typeof s.tolerance !== 'number') fail(`${where}: numeric tolerance must be number`);
      if (!Array.isArray(s.hints) || s.hints.length < 1) fail(`${where}: numeric missing hints`);
      if (!s.solution) fail(`${where}: numeric missing solution`);
      if (!s.panel?.formula) warn(`${where}: numeric missing field-note panel formula`);
    }
    if (s.type === 'insight') {
      if (!s.insight?.formula || !s.insight?.text) fail(`${where}: insight missing formula/text`);
    }
  });
}
if (TOTAL_STEPS !== 70) fail(`expected 70 total steps, found ${TOTAL_STEPS}`);
if (ALL_CONCEPTS.length !== 14) fail(`expected 14 big ideas, found ${ALL_CONCEPTS.length}`);
if (challengeCount !== 21) fail(`expected 21 challenges, found ${challengeCount}`);
if (choiceCount !== 14) fail(`expected 14 choice checks, found ${choiceCount}`);
if (numericCount !== 7) fail(`expected 7 numeric checks, found ${numericCount}`);
for (const scene of ['curve', 'matrix', 'projectile', 'orbit', 'periodic', 'titration', 'sir', 'genetics', 'logic', 'sort', 'bayes', 'regression', 'waves', 'feedback']) {
  if (!sceneNames.has(scene)) fail(`scene ${scene} is never used by a lesson`);
}

// ── Paths, sparks, sources ──────────────────────────────────────────────────
if (PATHS.length !== 4) fail(`expected 4 paths, found ${PATHS.length}`);
const pathIds = new Set();
for (const p of PATHS) {
  if (pathIds.has(p.id)) fail(`duplicate path id ${p.id}`);
  pathIds.add(p.id);
  for (const key of ['title', 'eyebrow', 'blurb', 'outcome', 'color']) if (!p[key]) fail(`path ${p.id}: missing ${key}`);
  if (!Array.isArray(p.lessons) || p.lessons.length < 4) fail(`path ${p.id}: needs at least 4 lessons`);
  const worlds = new Set();
  for (const id of p.lessons) {
    if (!LESSON_BY_ID[id]) fail(`path ${p.id}: unknown lesson ${id}`);
    else worlds.add(LESSON_BY_ID[id].world);
  }
  if (worlds.size < 3) fail(`path ${p.id}: should cross at least 3 worlds (has ${worlds.size})`);
}

if (SPARKS.length !== 20) fail(`expected 20 daily sparks, found ${SPARKS.length}`);
const sparkIds = new Set();
for (const s of SPARKS) {
  if (sparkIds.has(s.id)) fail(`duplicate spark id ${s.id}`);
  sparkIds.add(s.id);
  const lesson = LESSON_BY_ID[s.lessonId];
  if (!lesson) fail(`spark ${s.id}: unknown lesson ${s.lessonId}`);
  else if (lesson.world !== s.world) fail(`spark ${s.id}: world ${s.world} does not match lesson world ${lesson.world}`);
  if (!s.prompt) fail(`spark ${s.id}: missing prompt`);
  if (!Array.isArray(s.options) || s.options.length !== 4) fail(`spark ${s.id}: needs 4 options`);
  if (s.options.filter((o) => o.correct).length !== 1) fail(`spark ${s.id}: needs exactly 1 correct option`);
  for (const o of s.options) {
    if (o.correct && !o.feedback) fail(`spark ${s.id}: correct option missing feedback`);
    if (!o.correct && !o.wrong) fail(`spark ${s.id}: wrong option missing feedback`);
  }
}
const sparkWorlds = new Set(SPARKS.map((s) => s.world));
for (const w of WORLDS) if (!sparkWorlds.has(w.id)) fail(`no daily spark for world ${w.id}`);

if (!SOURCES.length || !LEARNING_NOTES.length) fail('sources/learning notes empty');
for (const g of SOURCES) {
  for (const it of g.items) {
    if (!it.title || !it.url || !it.note) fail(`source item missing fields: ${it.title || '?'}`);
    if (/^https?:/.test(it.url)) {
      try { new URL(it.url); } catch { fail(`source ${it.title}: invalid URL ${it.url}`); }
    }
  }
}

// ── Datasets ────────────────────────────────────────────────────────────────
const elements = readJson('data/elements.json');
if (elements.elements?.length !== 118) fail(`elements.json: expected 118 elements, found ${elements.elements?.length}`);
const zs = new Set(elements.elements.map((e) => e.z));
const syms = new Set(elements.elements.map((e) => e.symbol));
if (zs.size !== 118 || syms.size !== 118) fail('elements.json: duplicate atomic numbers or symbols');
for (let z = 1; z <= 118; z++) if (!zs.has(z)) fail(`elements.json: missing atomic number ${z}`);
for (const e of elements.elements) {
  if (!e.name || !e.symbol || !(e.mass > 0)) fail(`elements.json: bad row Z=${e.z}`);
  if (!e.category) fail(`elements.json: missing category Z=${e.z}`);
}
if (!elements.meta?.source) fail('elements.json: missing meta.source');

const planets = readJson('data/planets.json');
if (planets.planets?.length !== 8) fail(`planets.json: expected 8 planets, found ${planets.planets?.length}`);
for (const p of planets.planets) {
  if (!p.name) fail('planets.json: unnamed planet');
  for (const key of ['distance_mkm', 'radius_km', 'mass_1e24', 'gravity', 'period_d', 'velocity_kms', 'eccentricity']) {
    if (!(p[key] > 0)) fail(`planets.json: ${p.name || '?'} bad ${key}`);
  }
  if (Math.abs(p.au - p.distance_mkm / 149.6) > 0.01) fail(`planets.json: ${p.name} au mismatch`);
  if (Math.abs(p.period_y - p.period_d / 365.25) > 0.01) fail(`planets.json: ${p.name} period_y mismatch`);
}
if (!planets.meta?.source || !/NASA/i.test(planets.meta.source)) fail('planets.json: missing NASA attribution');

const co2 = readJson('data/co2.json');
if (co2.observations?.length !== 67) fail(`co2.json: expected 67 annual rows, found ${co2.observations?.length}`);
let prevYear = -Infinity;
for (const o of co2.observations) {
  if (o.year <= prevYear) fail('co2.json: years not strictly increasing');
  prevYear = o.year;
  if (!(o.ppm > 250 && o.ppm < 500)) fail(`co2.json: suspicious ppm at ${o.year}`);
}
const first = co2.observations[0], last = co2.observations[co2.observations.length - 1];
if (first.year !== 1959 || last.year !== 2025) fail('co2.json: expected 1959..2025 coverage');
{
  const xs = co2.observations.map((o) => o.year - 1959);
  const ys = co2.observations.map((o) => o.ppm);
  const n = xs.length;
  const mx = xs.reduce((a, b) => a + b, 0) / n;
  const my = ys.reduce((a, b) => a + b, 0) / n;
  const slope = xs.reduce((s, x, i) => s + (x - mx) * (ys[i] - my), 0) / xs.reduce((s, x) => s + (x - mx) ** 2, 0);
  const intercept = my - slope * mx;
  const rmse = Math.sqrt(xs.reduce((s, x, i) => s + (ys[i] - (intercept + slope * x)) ** 2, 0) / n);
  if (!(slope > 1.6 && slope < 1.75)) fail(`co2.json: least-squares slope ${slope.toFixed(3)} outside expected range`);
  if (!(rmse > 4 && rmse < 5)) fail(`co2.json: least-squares RMSE ${rmse.toFixed(2)} outside expected range`);
  if (slope.toFixed(2) !== '1.67') warn(`co2.json: slope changed to ${slope.toFixed(2)} — check lesson copy`);
  if (rmse.toFixed(2) !== '4.56' && rmse.toFixed(2) !== '4.55') warn(`co2.json: RMSE is ${rmse.toFixed(2)} — check copy if quoted`);
}
if (!co2.meta?.source || !/NOAA/i.test(co2.meta.source)) fail('co2.json: missing NOAA attribution');

// ── Static assets ───────────────────────────────────────────────────────────
for (const f of ['index.html', 'css/polymath.css', 'css/base.css', 'js/tex.js', 'assets/fonts/fraunces.woff2', 'assets/fonts/fraunces-italic.woff2', 'assets/fonts/manrope.woff2', 'assets/fonts/jetbrains-mono.woff2']) {
  if (!exists(f)) fail(`missing asset ${f}`);
}
if (!exists('../js/math/tex.js')) warn('original Lattice tex.js not present at ../js/math/tex.js (adapted copy still bundled)');

// ── Report ──────────────────────────────────────────────────────────────────
console.log('Polymath content audit');
console.log(`  worlds: ${WORLDS.length}`);
console.log(`  lessons: ${LESSONS.length} · steps: ${TOTAL_STEPS} · challenges: ${challengeCount} · checks: ${numericCount} numeric + ${choiceCount} choice · sparks: ${SPARKS.length}`);
console.log(`  paths: ${PATHS.length} · big ideas: ${ALL_CONCEPTS.length}`);
console.log(`  datasets: ${elements.elements.length} elements · ${planets.planets.length} planets · ${co2.observations.length} CO₂ years (${first.year}–${last.year})`);
for (const w of warnings) console.log(`  WARN  ${w}`);
for (const p of problems) console.log(`  FAIL  ${p}`);
if (problems.length) {
  console.log(`\n${problems.length} problem(s), ${warnings.length} warning(s)`);
  process.exit(1);
}
console.log(`\nAUDIT OK — 0 problems, ${warnings.length} warning(s)`);
