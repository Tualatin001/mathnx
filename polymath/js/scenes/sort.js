/** Sorting algorithm visualiser: bubble, insertion, selection and merge sort with frames. */
import { toggleBtns, slider, btn, readoutRow, statusPill, cleanupBag, C } from './util.js';
import { fmt } from '../ui.js';

const COMPLEXITY = { bubble: 'O(n²)', insertion: 'O(n²)', selection: 'O(n²)', merge: 'O(n log n)' };

function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6D2B79F5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function shuffled(n, seed) {
  const arr = Array.from({ length: n }, (_, i) => i + 1);
  const r = rng(seed);
  for (let i = n - 1; i > 0; i--) { const j = Math.floor(r() * (i + 1)); [arr[i], arr[j]] = [arr[j], arr[i]]; }
  return arr;
}

function buildFrames(alg, initial) {
  const frames = [];
  const push = (arr, compare = [], swap = [], sorted = [], comps, swaps) => {
    frames.push({ arr: arr.slice(), compare: compare.slice(), swap: swap.slice(), sorted: sorted.slice(), comparisons: comps, swaps });
  };
  let a = initial.slice();
  let comps = 0, swaps = 0;
  const n = a.length;
  if (alg === 'bubble') {
    push(a, [], [], [], 0, 0);
    for (let i = 0; i < n - 1; i++) {
      for (let j = 0; j < n - 1 - i; j++) {
        comps++;
        const swapped = a[j] > a[j + 1];
        if (swapped) { [a[j], a[j + 1]] = [a[j + 1], a[j]]; swaps++; }
        const sorted = Array.from({ length: i + 1 }, (_, k) => n - 1 - k);
        push(a, [j, j + 1], swapped ? [j, j + 1] : [], sorted, comps, swaps);
      }
    }
    push(a, [], [], Array.from({ length: n }, (_, k) => k), comps, swaps);
  } else if (alg === 'insertion') {
    push(a, [], [], [0], 0, 0);
    for (let i = 1; i < n; i++) {
      let j = i;
      while (j > 0) {
        comps++;
        if (a[j - 1] > a[j]) {
          [a[j - 1], a[j]] = [a[j], a[j - 1]]; swaps++;
          push(a, [j - 1, j], [j - 1, j], Array.from({ length: i + 1 }, (_, k) => k), comps, swaps);
          j--;
        } else {
          push(a, [j - 1, j], [], Array.from({ length: i + 1 }, (_, k) => k), comps, swaps);
          break;
        }
      }
    }
    push(a, [], [], Array.from({ length: n }, (_, k) => k), comps, swaps);
  } else if (alg === 'selection') {
    push(a, [], [], [], 0, 0);
    for (let i = 0; i < n - 1; i++) {
      let min = i;
      for (let j = i + 1; j < n; j++) {
        comps++;
        if (a[j] < a[min]) min = j;
        push(a, [min, j], [], Array.from({ length: i }, (_, k) => k), comps, swaps);
      }
      if (min !== i) { [a[i], a[min]] = [a[min], a[i]]; swaps++; push(a, [i, min], [i, min], Array.from({ length: i + 1 }, (_, k) => k), comps, swaps); }
    }
    push(a, [], [], Array.from({ length: n }, (_, k) => k), comps, swaps);
  } else {
    // merge sort
    push(a, [], [], [], 0, 0);
    const mergeSort = (lo, hi) => {
      if (hi - lo <= 1) return;
      const mid = (lo + hi) >> 1;
      mergeSort(lo, mid);
      mergeSort(mid, hi);
      const left = a.slice(lo, mid), right = a.slice(mid, hi);
      let i = 0, j = 0, k = lo;
      while (i < left.length && j < right.length) {
        comps++;
        if (left[i] <= right[j]) { a[k] = left[i++]; } else { a[k] = right[j++]; }
        swaps++;
        push(a, [lo + Math.min(i, left.length - 1), mid + Math.min(j, right.length - 1)], [k], [], comps, swaps);
        k++;
      }
      while (i < left.length) { a[k++] = left[i++]; swaps++; push(a, [], [k - 1], [], comps, swaps); }
      while (j < right.length) { a[k++] = right[j++]; swaps++; push(a, [], [k - 1], [], comps, swaps); }
      push(a, [], [], Array.from({ length: hi - lo }, (_, q) => lo + q), comps, swaps);
    };
    mergeSort(0, n);
    push(a, [], [], Array.from({ length: n }, (_, k) => k), comps, swaps);
  }
  return frames;
}

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || '#A78BFA';
  const mode = cfg.mode || 'explore';
  const bag = cleanupBag();
  let solved = false;
  const solve = () => { if (solved) return; solved = true; status.set('● Sorted! Keep exploring or continue', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);

  let size = cfg.size ?? (mode === 'solve' ? 8 : 9);
  let seed = cfg.seed ?? 17;
  let arr = shuffled(size, seed);
  let alg = mode === 'solve' ? 'bubble' : 'bubble';
  let frames = buildFrames(alg, arr);
  let fi = 0;
  let playing = false;
  let timer = 0;
  let delay = 220;

  const stage = document.createElement('div');
  stage.className = 'sort-stage';
  const bars = document.createElement('div');
  bars.className = 'sort-bars';
  stage.appendChild(bars);
  root.appendChild(stage);

  const controls = document.createElement('div');
  controls.className = 'sim-controls';
  const tabs = toggleBtns([
    { id: 'bubble', label: 'Bubble' },
    { id: 'insertion', label: 'Insertion' },
    { id: 'selection', label: 'Selection' },
    { id: 'merge', label: 'Merge' },
  ], { active: alg, onPick: (id) => { stop(); alg = id; rebuild(arr); } });
  controls.appendChild(tabs.el);
  const actions = document.createElement('div');
  actions.className = 'sim-actions';
  const playBtn = btn('Play', { kind: 'primary', iconName: 'play', onClick: () => togglePlay() });
  const stepBtn = btn('Step', { iconName: 'chevron', onClick: () => { stop(); advance(); } });
  const shuffleBtn = btn('Shuffle', { iconName: 'refresh', onClick: () => { stop(); seed = (seed * 7 + 13) % 997; arr = shuffled(size, seed); rebuild(arr); } });
  actions.append(playBtn, stepBtn, shuffleBtn);
  controls.appendChild(actions);
  const speedS = slider({ label: 'speed', min: 1, max: 5, step: 1, value: 3, display: (v) => ['Slow', 'Calm', 'Steady', 'Quick', 'Fast'][v - 1] || String(v), accent, onInput: (v) => { delay = [520, 380, 260, 160, 90][v - 1] || 220; } });
  controls.appendChild(speedS.el);
  root.append(controls);

  const ro = readoutRow([
    { key: 'algorithm', label: 'algorithm', value: 'Bubble' },
    { key: 'comparisons', label: 'comparisons', value: '0' },
    { key: 'swaps', label: 'writes / swaps', value: '0' },
    { key: 'complexity', label: 'worst-case', value: COMPLEXITY[alg] },
  ]);
  const status = statusPill(mode === 'solve' ? 'Goal: sort the bars from shortest to tallest' : 'Choose an algorithm, then press Play or Step', '');
  root.append(ro.el, status.el);

  function renderFrame() {
    const f = frames[fi];
    const max = Math.max(...f.arr);
    bars.innerHTML = '';
    f.arr.forEach((v, i) => {
      const b = document.createElement('div');
      b.className = 'sort-bar';
      if (f.sorted.includes(i)) b.classList.add('is-sorted');
      if (f.compare.includes(i)) b.classList.add('is-compare');
      if (f.swap.includes(i)) b.classList.add('is-swap');
      b.style.height = `${Math.max(8, (v / max) * 88)}%`;
      b.innerHTML = `<span>${v}</span>`;
      bars.appendChild(b);
    });
    ro.set('comparisons', String(f.comparisons));
    ro.set('swaps', String(f.swaps));
    ro.set('complexity', COMPLEXITY[alg]);
    ro.set('algorithm', { bubble: 'Bubble', insertion: 'Insertion', selection: 'Selection', merge: 'Merge' }[alg]);
    const done = fi >= frames.length - 1;
    if (done) {
      stop();
      if (status && mode === 'solve') { status.set('● All bars sorted', 'is-ok'); solve(); }
      else if (status) status.set(`Sorted · ${f.comparisons} comparisons · ${f.swaps} writes/swaps`, 'is-ok');
      playBtn.innerHTML = '<span>Play</span>';
    } else if (mode === 'solve' && status && !solved) {
      status.set(`Goal: sort the bars · ${fi} / ${frames.length - 1} steps`, '');
    }
  }
  function advance() {
    if (fi < frames.length - 1) { fi++; renderFrame(); }
  }
  function stop() {
    playing = false;
    clearTimeout(timer);
    timer = 0;
    playBtn.innerHTML = '<span>Play</span>';
  }
  function togglePlay() {
    if (fi >= frames.length - 1) { fi = 0; renderFrame(); }
    playing = !playing;
    if (playing) {
      playBtn.innerHTML = '<span>Pause</span>';
      const tick = () => {
        if (!playing) return;
        if (fi < frames.length - 1) { fi++; renderFrame(); timer = setTimeout(tick, delay); }
        else stop();
      };
      timer = setTimeout(tick, delay);
    } else stop();
  }
  function rebuild(newArr) {
    arr = newArr.slice();
    frames = buildFrames(alg, arr);
    fi = 0;
    solved = false;
    renderFrame();
  }
  renderFrame();
  // initialize status properly for solve/explore
  if (mode === 'solve') status.set(`Goal: sort the bars · choose any algorithm`, '');
  else status.set('Choose an algorithm, then press Play or Step', '');
  return { destroy() { clearTimeout(timer); playing = false; bag.run(); } };
}
