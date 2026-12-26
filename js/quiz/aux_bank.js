/**
 * Adapter for the 40 procedural generators from the aux/newversion pack
 * (copied into js/quiz/auxgen/). They are converted into the shared Lattice
 * question schema, keeping their hint ladders, worked solutions, insight and
 * mistake-specific feedback, and merged into the subject pools.
 */
import { numericQuestion, choiceQuestion, approx } from './core.js';
import { GENERATOR_LIST, generateTask } from './auxgen/index.js';
import { CALC_UNITS } from './calculus.js';

const UNIT_TITLE = Object.fromEntries(CALC_UNITS.map((u) => [u.id, u.title]));

const TOPIC_MAP = {
  'calc-limits': ['calculus', 'limits'],
  'calc-derivatives': ['calculus', 'derivatives'],
  'calc-rules': ['calculus', 'derivatives'],
  'calc-applications': ['calculus', 'applications'],
  'calc-curve-analysis': ['calculus', 'applications'],
  'calc-integrals': ['calculus', 'integrals'],
  'calc-ftc': ['calculus', 'integrals'],
  'calc-techniques': ['calculus', 'techniques'],
  'calc-integration-apps': ['calculus', 'techniques'],
  'calc-series': ['calculus', 'series'],
  'calc-diffeq': ['calculus', 'odes'],
  'nt-modular': ['numbertheory', null],
  'complex-euler': ['complex', null],
  'quaternion-rotation': ['quaternion', null],
  'la-eigen': ['linearalgebra', null],
  'graphs-euler': ['graphs', null],
  'geometry-pythagoras': ['geometry', null],
};

function cleanMistakes(list, answer) {
  const out = [];
  for (const m of list || []) {
    if (!m || !Number.isFinite(m.value) || !m.reason) continue;
    if (approx(m.value, answer, 1e-7)) continue;
    if (out.some((x) => approx(x.value, m.value, 1e-7))) continue;
    out.push(m);
  }
  return out;
}

function mapNumeric(task, info) {
  const mistakes = cleanMistakes((task.mistakes || []).map((m) => ({
    value: m.value,
    tag: m.label || m.tag || 'common slip',
    reason: m.feedback || m.reason || '',
    hint: m.hint || null,
  })), task.answer);
  return numericQuestion({
    topic: info.topic,
    unit: info.unit,
    subtopic: info.id,
    title: task.skill || info.g.skill || info.id,
    prompt: task.prompt,
    answer: task.answer,
    answerDisplay: task.display ?? String(task.answer),
    difficulty: task.level || 2,
    tolerance: task.tolerance ?? 1e-5,
    hints: task.hints || [],
    solution: task.solution || '',
    explain: task.insight || task.solution || '',
    mistakes,
    concept: task.insight ? { label: 'Key idea', formula: task.insight } : null,
    meta: { aux: true, generatorId: info.auxId, tags: info.g.tags || [] },
  });
}

function mapChoice(task, info, rng) {
  const feedback = task.optionFeedback || [];
  const byOption = new Map();
  for (const m of task.mistakes || []) {
    if (Number.isInteger(m.option) && m.option !== task.correctIndex) byOption.set(m.option, m);
  }
  const options = task.options.map((opt, idx) => {
    const mk = byOption.get(idx);
    const rawFb = feedback[idx];
    const fbText = typeof rawFb === 'string' ? rawFb : (rawFb?.feedback || rawFb?.reason);
    const reason = idx === task.correctIndex
      ? (task.insight || fbText || 'That is the correct choice.')
      : (mk?.feedback || fbText || 'That option does not match the condition.');
    return { text: opt, correct: idx === task.correctIndex, reason };
  });
  return choiceQuestion({
    topic: info.topic,
    unit: info.unit,
    subtopic: info.id,
    title: task.skill || info.g.skill || info.id,
    prompt: task.prompt,
    options,
    rng,
    difficulty: task.level || 2,
    hints: task.hints || [],
    solution: task.solution || '',
    explain: task.insight || task.solution || '',
    concept: task.insight ? { label: 'Key idea', formula: task.insight } : null,
    meta: { aux: true, generatorId: info.auxId, tags: info.g.tags || [] },
  });
}

export const AUX_BANK_GENERATORS = GENERATOR_LIST.map((g) => {
  const [topic, unit] = TOPIC_MAP[g.topic] || ['patterns', null];
  const auxId = `aux-${g.id}`;
  return {
    id: auxId,
    topic,
    unit,
    subtopic: auxId,
    auxiliary: true,
    gen: (rng, level) => {
      // Draw a deterministic seed from our quiz RNG, then let the aux engine
      // generate its task with the same deterministic RNG family.
      const seed = ((Math.floor(rng.next() * 0xffffffff) + 1) >>> 0) || 1;
      const task = generateTask(g.id, seed);
      const info = { topic, unit, id: auxId, auxId, g };
      const q = task.type === 'choice' ? mapChoice(task, info, rng) : mapNumeric(task, info);
      const out = {
        ...q,
        topic,
        unit,
        subtopic: auxId,
        generatorId: auxId,
        auxiliary: true,
        difficulty: level || q.difficulty || 2,
        topicLabel: unit ? (UNIT_TITLE[unit] || 'Calculus') : q.topicLabel,
      };
      return out;
    },
  };
});

export const AUX_GENERATOR_COUNT = AUX_BANK_GENERATORS.length;
