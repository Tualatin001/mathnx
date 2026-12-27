/** Lazy registry for interactive scenes. */
const LOADERS = {
  curve: () => import('./curve.js'),
  matrix: () => import('./matrix.js'),
  projectile: () => import('./projectile.js'),
  orbit: () => import('./orbit.js'),
  periodic: () => import('./periodic.js'),
  titration: () => import('./titration.js'),
  sir: () => import('./sir.js'),
  genetics: () => import('./genetics.js'),
  logic: () => import('./logic.js'),
  sort: () => import('./sort.js'),
  bayes: () => import('./bayes.js'),
  regression: () => import('./regression.js'),
  waves: () => import('./waves.js'),
  feedback: () => import('./feedback.js'),
};

export async function mountScene(name, host, opts) {
  const loader = LOADERS[name];
  if (!loader) {
    host.innerHTML = `<div class="sim-loading">Scene “${name}” is not registered.</div>`;
    return { destroy() {} };
  }
  const mod = await loader();
  return mod.mount(host, opts);
}
