/* MathNX procedural quiz registry + deterministic generation helpers. */
import { makeRng, gradeTask, parseNumeric, canonicalAnswer, numericTask, choiceTask } from './core.js';
import { CALCULUS_A } from './calculus_a.js';
import { CALCULUS_B } from './calculus_b.js';
import { MIXED } from './mixed.js';

export const GENERATOR_LIST = [...CALCULUS_A, ...CALCULUS_B, ...MIXED];
export const GENERATORS = Object.fromEntries(GENERATOR_LIST.map((g) => [g.id, g]));
export const GENERATOR_IDS = GENERATOR_LIST.map((g) => g.id);

export {
  makeRng, gradeTask, parseNumeric, canonicalAnswer, numericTask, choiceTask,
};

/** Generate a deterministic task: same (id, seed) → identical task. */
export function generateTask(id, seed = 1) {
  const gen = GENERATORS[id];
  if (!gen) throw new Error(`Unknown generator '${id}'`);
  const rng = makeRng(seed);
  const task = gen.make(rng);
  task.generator = id;
  task.id = `${id}:${seed}`;
  task.seed = seed;
  task.source = 'generated';
  return task;
}

/** Pick `count` distinct generators and produce a mixed quiz. */
export function generateQuiz({ seed = 1, count = 8, ids = null, includeChoice = true } = {}) {
  const rng = makeRng(seed);
  const pool = ids ? ids.filter((id) => GENERATORS[id]) : GENERATOR_IDS;
  if (!pool.length) throw new Error('generateQuiz: no valid generators');
  const order = [...pool];
  // Fisher-Yates with seeded rng
  for (let i = order.length - 1; i > 0; i--) {
    const j = Math.floor(rng() * (i + 1));
    [order[i], order[j]] = [order[j], order[i]];
  }
  const chosen = [];
  if (includeChoice) {
    const ch = order.find((id) => {
      const t = generateTask(id, Math.floor(rng() * 1e9));
      return t.type === 'choice';
    });
    if (ch) chosen.push(ch);
  }
  for (const id of order) {
    if (chosen.length >= count) break;
    if (!chosen.includes(id)) chosen.push(id);
  }
  return chosen.slice(0, count).map((id, i) => {
    const taskSeed = (Number(seed) * 1009 + i * 9176 + 17) >>> 0;
    return generateTask(id, taskSeed);
  });
}

export function diagnose(task, raw) {
  return gradeTask(task, raw);
}

export function listGenerators() {
  return GENERATOR_LIST.map((g) => ({
    id: g.id, topic: g.topic, skill: g.skill, difficulty: g.difficulty,
    level: g.level, tags: g.tags || [],
  }));
}

export default GENERATORS;
