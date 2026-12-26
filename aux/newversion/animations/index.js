/* MathNX animated explanations — registry.
 *
 * Usage in the app:
 *   import { mountAnimation, ANIMATION_LIST } from './animations/index.js';
 *   const destroy = mountAnimation('secant-to-tangent', containerEl);
 *   // later: destroy();
 *
 * Every animation is a self-contained canvas/SVG interaction with play/pause,
 * sliders and live readouts; styles live in animations.css.
 */
import { CALCULUS_ANIMATIONS } from './calculus.js';
import { EXTRA_ANIMATIONS } from './extra.js';
import { formatMathText, clamp } from './core.js';

export const ANIMATIONS = {};
export const ANIMATION_LIST = [];
for (const anim of [...CALCULUS_ANIMATIONS, ...EXTRA_ANIMATIONS]) {
  ANIMATIONS[anim.id] = anim;
  ANIMATION_LIST.push(anim);
}

export function getAnimation(id) {
  return ANIMATIONS[id] || null;
}

export function animationsForLesson(lessonId) {
  return ANIMATION_LIST.filter((a) => a.lesson === lessonId);
}

/**
 * Mount an animated explanation into `root`.
 * Renders the shared header (topic, title, blurb, predict-first prompt) and
 * returns a cleanup function that stops RAF loops / observers / listeners.
 */
export function mountAnimation(id, root, { compact = false } = {}) {
  const anim = ANIMATIONS[id];
  if (!anim) throw new Error(`Unknown animation: ${id}`);
  if (!root) throw new Error('mountAnimation needs a container element');
  root.innerHTML = `
    <div class="nx-anim${compact ? ' is-compact' : ''}" data-animation="${anim.id}">
      <div class="nx-anim-head">
        <div class="nx-anim-titlewrap">
          <div class="nx-anim-eyebrow">${anim.topic} · animated explanation</div>
          <h3 class="nx-anim-title">${anim.title}</h3>
          <p class="nx-anim-blurb">${anim.blurb}</p>
        </div>
        <span class="nx-badge">▶ interactive</span>
      </div>
      ${anim.prompt ? `<div class="nx-prompt"><span aria-hidden="true">✦</span><div><b>Think first:</b> ${formatMathText(anim.prompt)}</div></div>` : ''}
      <div class="nx-anim-body"></div>
    </div>`;
  const body = root.querySelector('.nx-anim-body');
  body.style.display = 'flex';
  body.style.flexDirection = 'column';
  body.style.gap = '10px';
  const innerCleanup = anim.mount(body);
  return () => {
    try { if (typeof innerCleanup === 'function') innerCleanup(); } catch (err) { console.warn('animation cleanup failed', err); }
    root.innerHTML = '';
  };
}

export { clamp };
export default ANIMATIONS;
