/** Fourier synthesis: five harmonic sliders, waveform superposition and optional Web Audio. */
import { attachCanvas, slider, readoutRow, statusPill, btn, cleanupBag, C, withAlpha, line, label } from './util.js';
import { fmt } from '../ui.js';

const TARGETS = {
  square: [1, 0, 1 / 3, 0, 1 / 5],
  saw: [1, -0.5, 1 / 3, -0.25, 1 / 5],
  triangle: [1, 0, -1 / 9, 0, 1 / 25],
  pure: [1, 0, 0, 0, 0],
};

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || '#FB923C';
  const mode = cfg.mode || 'explore';
  const bag = cleanupBag();
  let solved = false;
  const solve = () => { if (solved) return; solved = true; status.set('● Ghost matched — keep exploring or continue', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);

  let amps = [1, 0, 0, 0, 0];
  const target = cfg.target || 'square';
  const targetAmps = TARGETS[target] || TARGETS.square;
  const tol = cfg.tolerance ?? 0.05;

  const cvs = attachCanvas(root, { aspect: 1.7, label: 'Sum of five sine harmonics and target ghost waveform' });
  bag.add(() => cvs.destroy());

  const controls = document.createElement('div');
  controls.className = 'sim-controls';
  const sliderGrid = document.createElement('div');
  sliderGrid.className = 'sim-controls-grid five';
  const sliders = [];
  for (let i = 0; i < 5; i++) {
    const n = i + 1;
    const s = slider({
      label: `harmonic ${n}`,
      min: -1, max: 1, step: 0.05, value: amps[i],
      display: (v) => v.toFixed(2),
      accent,
      onInput: (v) => { amps[i] = v; syncAudio(); draw(); },
    });
    sliders.push(s);
    sliderGrid.appendChild(s.el);
  }
  controls.appendChild(sliderGrid);
  const actions = document.createElement('div');
  actions.className = 'sim-actions';
  const setAmps = (vals) => {
    amps = vals.slice();
    sliders.forEach((s, i) => { s.value = amps[i]; });
    syncAudio(); draw();
  };
  if (mode === 'explore') {
    for (const [name, vals] of [['Pure', TARGETS.pure], ['Square', TARGETS.square], ['Saw', TARGETS.saw], ['Triangle', TARGETS.triangle]]) {
      actions.appendChild(btn(name, { onClick: () => setAmps(vals) }));
    }
  }
  actions.appendChild(btn('Reset', { iconName: 'reset', onClick: () => setAmps([1, 0, 0, 0, 0]) }));
  const hearBtn = btn('Hear it', { iconName: 'sound', onClick: () => toggleAudio() });
  actions.appendChild(hearBtn);
  controls.appendChild(actions);
  root.append(cvs.wrap, controls);

  const ro = readoutRow([
    { key: 'peak', label: 'peak value', value: '—' },
    { key: 'error', label: 'error vs ghost', value: '—' },
    { key: 'state', label: 'sound', value: 'off' },
  ]);
  const status = statusPill(mode === 'match' ? 'Match the dashed ghost waveform' : 'Slide the harmonics or try a preset', '');
  root.append(ro.el, status.el);

  // Web Audio
  let audio = null;
  function stopAudio() {
    if (audio) {
      try { audio.oscs.forEach((o) => { try { o.stop(); } catch { /* ignore */ } }); audio.ctx.close(); } catch { /* ignore */ }
      audio = null;
    }
    ro?.set('state', 'off');
    if (hearBtn) hearBtn.innerHTML = '<span>Hear it</span>';
  }
  function startAudio() {
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return;
    try {
      const ctx = new AC();
      const master = ctx.createGain();
      master.gain.value = 0.08;
      master.connect(ctx.destination);
      const oscs = [];
      amps.forEach((amp, i) => {
        if (Math.abs(amp) < 0.02) return;
        const osc = ctx.createOscillator();
        const g = ctx.createGain();
        osc.type = 'sine';
        osc.frequency.value = 196 * (i + 1);
        g.gain.value = Math.abs(amp) * 0.35;
        osc.connect(g).connect(master);
        osc.start();
        oscs.push(osc);
      });
      audio = { ctx, oscs };
      ro.set('state', 'playing');
      hearBtn.innerHTML = '<span>Mute</span>';
    } catch { /* ignore */ }
  }
  function syncAudio() {
    if (!audio) return;
    stopAudio();
    startAudio();
  }
  function toggleAudio() {
    if (audio) stopAudio();
    else startAudio();
  }
  bag.add(() => stopAudio());

  function sumAt(x, arr) {
    let y = 0;
    for (let n = 1; n <= 5; n++) y += arr[n - 1] * Math.sin(n * x);
    return y;
  }

  function draw() {
    const ctx = cvs.ctx, w = cvs.w, h = cvs.h;
    const pad = { l: 30, r: 24, t: 26, b: 32 };
    const x0 = pad.l, y0 = pad.t, plotW = w - pad.l - pad.r, plotH = h - pad.t - pad.b;
    const X = (x) => x0 + (x / (2 * Math.PI)) * plotW;
    const ymax = Math.max(2.2, Math.abs(sumAt(Math.PI / 2, targetAmps)) + 0.6, ...amps.map((v) => Math.abs(v) * 1.2));
    const Y = (v) => y0 + (1 - (v + ymax) / (2 * ymax)) * plotH;
    ctx.clearRect(0, 0, w, h); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, h);
    // grid
    for (let i = 0; i <= 4; i++) {
      const gy = y0 + plotH * i / 4;
      line(ctx, x0, gy, x0 + plotW, gy, C.grid, 1);
    }
    for (let i = 0; i <= 4; i++) {
      const gx = x0 + plotW * i / 4;
      line(ctx, gx, y0, gx, y0 + plotH, C.grid, 1);
    }
    line(ctx, x0, Y(0), x0 + plotW, Y(0), C.line, 1.2);
    label(ctx, '0', x0 - 4, Y(0), { align: 'right', color: C.muted, size: 9 });
    label(ctx, 'π', X(Math.PI), y0 + plotH + 16, { align: 'center', color: C.muted, size: 9 });
    label(ctx, '2π', X(2 * Math.PI), y0 + plotH + 16, { align: 'right', color: C.muted, size: 9 });
    label(ctx, 'SUPERPOSITION', x0, y0 - 12, { color: C.muted, size: 10 });

    // component waves faint
    for (let n = 1; n <= 5; n++) {
      const amp = amps[n - 1];
      if (Math.abs(amp) < 0.03) continue;
      ctx.beginPath();
      for (let i = 0; i <= 220; i++) {
        const x = 2 * Math.PI * i / 220;
        const px = X(x), py = Y(amp * Math.sin(n * x));
        i ? ctx.lineTo(px, py) : ctx.moveTo(px, py);
      }
      ctx.strokeStyle = withAlpha(accent, 0.22);
      ctx.lineWidth = 1.2; ctx.setLineDash([3, 4]); ctx.stroke(); ctx.setLineDash([]);
    }
    // ghost target
    let rms = 0;
    if (mode === 'match') {
      ctx.beginPath();
      for (let i = 0; i <= 220; i++) {
        const x = 2 * Math.PI * i / 220;
        const px = X(x), py = Y(sumAt(x, targetAmps));
        i ? ctx.lineTo(px, py) : ctx.moveTo(px, py);
      }
      ctx.strokeStyle = 'rgba(244,239,228,.55)'; ctx.lineWidth = 2; ctx.setLineDash([6, 5]); ctx.stroke(); ctx.setLineDash([]);
      for (let i = 0; i <= 160; i++) {
        const x = 2 * Math.PI * i / 160;
        rms += (sumAt(x, amps) - sumAt(x, targetAmps)) ** 2;
      }
      rms = Math.sqrt(rms / 161);
    }
    // resultant wave
    ctx.beginPath();
    let peak = 0;
    for (let i = 0; i <= 320; i++) {
      const x = 2 * Math.PI * i / 320;
      const v = sumAt(x, amps);
      peak = Math.max(peak, Math.abs(v));
      const px = X(x), py = Y(v);
      i ? ctx.lineTo(px, py) : ctx.moveTo(px, py);
    }
    ctx.strokeStyle = accent; ctx.lineWidth = 2.8; ctx.lineJoin = 'round'; ctx.stroke();
    label(ctx, 'synthesized', x0 + plotW, y0 - 12, { align: 'right', color: accent, size: 10 });
    if (mode === 'match') {
      label(ctx, 'dashed = ghost target', x0 + plotW, y0 + 6, { align: 'right', color: C.muted, size: 9 });
    }

    ro.set('peak', fmt(peak, 2));
    if (mode === 'match') {
      ro.set('error', `${fmt(rms, 3)} / tol ${fmt(tol, 2)}`);
      if (rms <= tol) {
        status.set(`● Ghost matched (error ${fmt(rms, 3)})`, 'is-ok');
        solve();
      } else {
        status.set(`Match the ghost — error ${fmt(rms, 3)} (need ≤ ${fmt(tol, 2)})`, '');
      }
    }
  }
  cvs.draw(draw);
  return { destroy() { bag.run(); } };
}
