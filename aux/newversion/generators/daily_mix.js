/* Daily mix builder: interesting procedural tasks + curated "aha" problems.
 * Replaces basic arithmetic warm-ups with a varied, multi-topic set.
 */
import { makeRng, GENERATOR_IDS, generateTask } from './index.js';
import { INTERESTING_PROBLEMS } from '../problems/interesting_problems.js';

export { INTERESTING_PROBLEMS };

/** Convert a curated interesting problem into the same task shape as generators. */
export function normalizeProblem(problem) {
  if (!problem) return null;
  const base = {
    id: `curated-${problem.id}`,
    generator: 'curated',
    source: 'curated',
    type: problem.type || 'numeric',
    topic: problem.topic,
    skill: problem.skill,
    difficulty: (problem.difficulty || 'core').toLowerCase(),
    level: 3,
    tags: [...(problem.tags || []), 'interesting'],
    prompt: problem.prompt,
    hints: problem.hints || [],
    solution: problem.solution,
    insight: problem.insight || '',
    animation: problem.animation || null,
    minutes: problem.minutes || 4,
    mistakes: [],
    optionFeedback: [],
  };
  if (base.type === 'choice') {
    base.options = [...(problem.options || [])];
    base.correctIndex = Array.isArray(problem.options) ? problem.answer : problem.correctIndex;
    base.answer = base.correctIndex;
    base.optionFeedback = problem.optionFeedback ? [...problem.optionFeedback] : [];
    base.mistakes = (problem.mistakes || []).map((m) => ({ ...m }));
    base.display = base.options[base.correctIndex];
  } else {
    base.answer = Number(problem.answer);
    base.display = problem.display ?? String(problem.answer);
    base.tolerance = problem.tolerance ?? 1e-5;
    base.fields = [{ label: 'answer', placeholder: '' }];
    base.mistakes = (problem.mistakes || []).map((m) => ({ ...m }));
  }
  return base;
}

/**
 * Build an 8-question "interesting" daily practice.
 * Mixes non-routine curated problems with procedural tasks; never includes
 * plain arithmetic tables.
 */
export function buildDailyQuiz({
  seed = 1,
  count = 8,
  curatedCount = 2,
  allowedTopics = null,
} = {}) {
  const rng = makeRng(seed);
  const problems = INTERESTING_PROBLEMS.problems.filter((p) => !allowedTopics || allowedTopics.includes(p.topic));
  // Prefer core/challenge problems, avoid repeats; seeded Fisher-Yates.
  const pOrder = [...problems];
  for (let i = pOrder.length - 1; i > 0; i--) {
    const j = Math.floor(rng() * (i + 1));
    [pOrder[i], pOrder[j]] = [pOrder[j], pOrder[i]];
  }
  const curated = pOrder.slice(0, Math.min(curatedCount, count)).map(normalizeProblem);

  // Procedural pool: stratify across topics so a daily set feels broad.
  const pools = new Map();
  for (const id of GENERATOR_IDS) {
    const t = generateTask(id, 1);
    if (allowedTopics && !allowedTopics.includes(t.topic)) continue;
    if (!pools.has(t.topic)) pools.set(t.topic, []);
    pools.get(t.topic).push(id);
  }
  const topics = [...pools.keys()];
  for (let i = topics.length - 1; i > 0; i--) {
    const j = Math.floor(rng() * (i + 1));
    [topics[i], topics[j]] = [topics[j], topics[i]];
  }
  const remaining = Math.max(0, count - curated.length);
  const generatedIds = [];
  let round = 0;
  while (generatedIds.length < remaining && round < 8) {
    let added = false;
    for (const topic of topics) {
      if (generatedIds.length >= remaining) break;
      const pool = pools.get(topic) || [];
      const candidates = pool.filter((id) => !generatedIds.includes(id));
      if (!candidates.length) continue;
      // For round 0 prefer one per topic; later rounds allow any remaining.
      const idx = Math.floor(rng() * candidates.length);
      generatedIds.push(candidates[idx]);
      added = true;
    }
    if (!added) break;
    round++;
  }
  const generated = generatedIds.map((id, i) => {
    const taskSeed = (Number(seed) * 7919 + i * 104729 + 3) >>> 0;
    const t = generateTask(id, taskSeed);
    t.source = 'generated';
    return t;
  });
  const mixed = [...curated, ...generated].slice(0, Math.max(0, count));
  // Interleave curated problems through the set so they don't all sit at the front.
  for (let i = mixed.length - 1; i > 0; i--) {
    const j = Math.floor(rng() * (i + 1));
    [mixed[i], mixed[j]] = [mixed[j], mixed[i]];
  }
  return mixed;
}

export default buildDailyQuiz;
