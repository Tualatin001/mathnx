/** Lazy loader for the embedded web datasets (NASA planets, NOAA CO₂, periodic table). */
const cache = new Map();

export async function loadData(name) {
  if (cache.has(name)) return cache.get(name);
  const p = fetch(new URL(`../data/${name}.json`, import.meta.url))
    .then((r) => {
      if (!r.ok) throw new Error(`Could not load ${name}.json (${r.status})`);
      return r.json();
    })
    .catch((e) => { cache.delete(name); throw e; });
  cache.set(name, p);
  return p;
}
