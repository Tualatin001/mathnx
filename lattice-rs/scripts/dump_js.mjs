// Drift-check helper — dumps legacy JS data to plain JSON for check_drift.py.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
const ROOT = new URL('../../', import.meta.url).pathname;
const out = {};
const { CURATED_BANK_DEFS } = await import(ROOT + 'js/quiz/curated.js');
const { CURATED_GOLD_DEFS } = await import(ROOT + 'js/quiz/curated_gold.js');
const { createRng } = await import(ROOT + 'js/quiz/core.js');
const { QUIZ_TOPICS, topicGeneratorCount, PROCEDURAL_GENERATOR_COUNT, CURATED_GENERATOR_COUNT, getTopicGenerators, TOPIC_IDS } = await import(ROOT + 'js/quiz/banks.js');
const { CALC_UNITS, CALC_FINAL } = await import(ROOT + 'js/quiz/calculus.js');
const { CALCULUS_COURSE } = await import(ROOT + 'js/quiz/calc_course.js');
const { EXTRA_LESSONS } = await import(ROOT + 'js/quiz/extra_lessons.js');
const { PATHS } = await import(ROOT + 'js/quiz/paths.js');
const { PRESETS } = await import(ROOT + 'js/data/presets.js');
const { TRACKS } = await import(ROOT + 'js/trainer/data.js');
const { ANIMATION_LIST } = await import(ROOT + 'js/animations/index.js');
const { LESSON_CHECK_IDS } = await import(ROOT + 'js/quiz/inline_checks.js');

function curatedTask(def) {
  const q = def.gen(createRng('curated:' + def.id), 2);
  const t = {
    id: def.id,
    type: q.type || (q.options ? 'choice' : 'numeric'),
    topic: q.topic || def.topic || 'mixed',
    unit: q.unit || def.unit || null,
    subtopic: q.subtopic || def.subtopic || def.id,
    title: q.title || def.title || def.id,
    prompt: q.prompt || '',
    difficulty: q.difficulty || 2,
    hints: q.hints || [],
    solution: q.solution || '',
    explain: q.explain || q.solution || '',
    tolerance: q.tolerance ?? 1e-6,
    meta: q.meta || {},
  };
  if (t.type === 'choice') {
    t.options = (q.options || []).map((o) => ({ text: o.source ?? o.html ?? '', reason: o.reason || '' }));
    t.correct_index = q.correctIndex ?? 0;
    t.answer_display = (q.options || [])[q.correctIndex]?.source ?? '';
  } else {
    t.answer = q.answer;
    t.answer_display = q.answerDisplay ?? String(q.answer);
    t.mistakes = (q.mistakes || []).filter((m) => m && Number.isFinite(m.value) && m.reason).map((m) => ({ value: m.value, tag: m.tag || '', reason: m.reason, hint: m.hint || '' }));
  }
  if (q.concept) t.concept = { label: q.concept.label || 'Key idea', formula: q.concept.formula || '' };
  if (q.meta?.animation) t.meta.animation = q.meta.animation;
  return t;
}
out.curated = [...CURATED_BANK_DEFS, ...CURATED_GOLD_DEFS].map(curatedTask);
out.curated_count = out.curated.length;
out.topics = QUIZ_TOPICS.map((t) => ({
  id: t.id, name: t.name, icon: t.icon || 'spark', color: t.color || '#3B63F6', desc: t.desc || '',
  count: t.id === 'curated' ? CURATED_GENERATOR_COUNT : topicGeneratorCount(t.id),
  is_procedural: !['mixed', 'curated'].includes(t.id),
}));
out.counts = { procedural: PROCEDURAL_GENERATOR_COUNT, curated: CURATED_GENERATOR_COUNT, all: PROCEDURAL_GENERATOR_COUNT + CURATED_GENERATOR_COUNT };
out.calculus = { units: CALC_UNITS, final: CALC_FINAL };
out.deep_groups = [
  { id: 'calc', short: 'Calculus deep dives', ...CALCULUS_COURSE },
  { id: 'extra', short: 'Beyond-calculus lessons', ...EXTRA_LESSONS },
];
out.inline_checks = LESSON_CHECK_IDS;
out.paths = PATHS;
out.presets = PRESETS;
out.tracks = TRACKS;
out.animations = ANIMATION_LIST.map((a) => ({ id: a.id, topic: a.topic, title: a.title, blurb: a.blurb, prompt: a.prompt || '', lesson: a.lesson || null }));
// Extract LA_TASKS object literal from js/labs/linearalgebra.js
{
  const src = fs.readFileSync(ROOT + 'js/labs/linearalgebra.js', 'utf8');
  const marker = 'const LA_TASKS = ';
  const i = src.indexOf(marker);
  let j = i + marker.length, depth = 0, inStr = null, esc = false, lineCom = false;
  const start = j;
  while (j < src.length) {
    const c = src[j];
    if (lineCom) { if (c === '\n') lineCom = false; }
    else if (inStr) { if (esc) esc = false; else if (c === '\\') esc = true; else if (c === inStr) inStr = null; }
    else {
      if (c === '/' && src[j+1] === '/') { lineCom = true; j += 2; continue; }
      if (c === "'" || c === '"' || c === '`') inStr = c;
      else if (c === '{') depth++;
      else if (c === '}') { depth--; if (depth === 0) break; }
    }
    j++;
  }
  out.la_tasks = (0, eval)('(' + src.slice(start, j + 1) + ')');
}
const { LABS } = await import(ROOT + 'js/labs/shared.js');
out.labs_meta = LABS;
out.lab_lessons = (await import(ROOT + 'js/labs/lessons.js')).LAB_LESSONS;
out.tui_labs = JSON.parse(fs.readFileSync(ROOT + 'aux/extensions/out/labs.json', 'utf8'));
out.procedural_ids = [];
for (const t of TOPIC_IDS) {
  for (const g of getTopicGenerators(t).filter((g) => !g.curated)) out.procedural_ids.push(g.id);
}
out.trainer_modes = TRACKS.map((t) => t.mode);
const outPath = process.argv[2] || path.join(os.tmpdir(), 'lattice_data.json');
fs.writeFileSync(outPath, JSON.stringify(out, null, 1));
console.log('dumped', Object.keys(out));
