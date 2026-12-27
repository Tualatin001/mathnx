import { WORLDS, WORLD_BY_ID } from './worlds.js';
import { MATH_LESSONS } from './lessons_math.js';
import { PHYSICS_LESSONS } from './lessons_physics.js';
import { CHEMISTRY_LESSONS } from './lessons_chemistry.js';
import { BIOLOGY_LESSONS } from './lessons_biology.js';
import { CS_LESSONS } from './lessons_cs.js';
import { DATA_LESSONS } from './lessons_data.js';
import { ENGINEERING_LESSONS } from './lessons_engineering.js';

const BY_WORLD = {
  math: MATH_LESSONS,
  physics: PHYSICS_LESSONS,
  chemistry: CHEMISTRY_LESSONS,
  biology: BIOLOGY_LESSONS,
  cs: CS_LESSONS,
  data: DATA_LESSONS,
  engineering: ENGINEERING_LESSONS,
};

export const LESSONS = WORLDS.flatMap((w) => {
  const list = (BY_WORLD[w.id] || []).slice().sort((a, b) => a.order - b.order);
  return list.map((l, i) => ({ ...l, order: i + 1, worldOrder: w.order }));
});
export const LESSON_BY_ID = Object.fromEntries(LESSONS.map((l) => [l.id, l]));
export const LESSON_IDS = LESSONS.map((l) => l.id);

export function lessonsOfWorld(worldId) {
  return LESSONS.filter((l) => l.world === worldId);
}
export function nextLesson(id) {
  const i = LESSONS.findIndex((l) => l.id === id);
  return i >= 0 && i + 1 < LESSONS.length ? LESSONS[i + 1] : null;
}
export function prevLesson(id) {
  const i = LESSONS.findIndex((l) => l.id === id);
  return i > 0 ? LESSONS[i - 1] : null;
}
export function worldOf(lesson) {
  return WORLD_BY_ID[lesson.world];
}
export function conceptsOfLesson(lesson) {
  return lesson.steps
    .filter((s) => s.type === 'insight' && s.insight)
    .map((s, idx) => ({
      id: `${lesson.id}-idea-${idx + 1}`,
      lessonId: lesson.id,
      world: lesson.world,
      label: s.insight.label || 'Big idea',
      formula: s.insight.formula || '',
      text: s.insight.text || '',
      remember: s.insight.remember || '',
      title: s.title,
    }));
}
export const ALL_CONCEPTS = LESSONS.flatMap((l) => conceptsOfLesson(l));
export const TOTAL_STEPS = LESSONS.reduce((n, l) => n + l.steps.length, 0);
