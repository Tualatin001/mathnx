/** Projectile motion: live parabola, target challenges, animated launches. */
import { attachCanvas, slider, readoutRow, statusPill, btn, cleanupBag, C, withAlpha, axis, line, dot, label } from './util.js';
import { fmt } from '../ui.js';

const G = 9.8;

export function mount(host, opts) {
  const cfg = opts.config || {};
  const accent = opts.accent || C.blue;
  const mode = cfg.mode || 'explore';
  const bag = cleanupBag();
  let solved = false;
  const solve = () => { if (solved) return; solved = true; status.set('● Target hit — keep exploring or continue', 'is-ok'); opts.onSolve?.(); };

  host.innerHTML = '';
  const root = document.createElement('div');
  root.className = 'sim';
  root.style.setProperty('--accent', accent);
  host.appendChild(root);

  let angle = cfg.angle ?? (mode === 'explore' ? 45 : 40);
  let speed = cfg.speed ?? 22;
  const isTarget = mode === 'target';
  const target = cfg.target ?? 45;
  const tol = cfg.tol ?? 1.5;
  const minAngle = cfg.minAngle ?? null;
  let anim = null;
  let raf = 0;
  let landed = null;

  const cvs = attachCanvas(root, { aspect: 1.65, label: 'Projectile trajectory on a range plot' });
  bag.add(() => { cancelAnimationFrame(raf); cvs.destroy(); });
  const controls = document.createElement('div');
  controls.className = 'sim-controls';
  const angleS = slider({ label: 'angle θ', min: 5, max: 85, step: 1, value: angle, display: (v) => `${v}°`, accent, onInput: (v) => { angle = v; landed = null; update(); } });
  controls.append(angleS.el);
  let speedS = null;
  if (!isTarget) {
    speedS = slider({ label: 'speed v', min: 10, max: 35, step: 1, value: speed, display: (v) => `${v} m/s`, accent, onInput: (v) => { speed = v; landed = null; update(); } });
    controls.append(speedS.el);
  }
  const actions = document.createElement('div');
  actions.className = 'sim-actions';
  const launchBtn = btn('Launch', { kind: 'primary', iconName: 'play', onClick: () => launch() });
  actions.appendChild(launchBtn);
  controls.appendChild(actions);
  root.append(cvs.wrap, controls);

  const ro = readoutRow([
    { key: 'range', label: isTarget ? 'last landing' : 'range', value: isTarget ? '—' : '—' },
    { key: 'height', label: 'max height', value: '—' },
    { key: 'time', label: 'flight time', value: '—' },
  ]);
  const status = statusPill(isTarget ? 'Aim, then press Launch to fire' : 'Adjust angle and speed — the parabola updates live', '');
  root.append(ro.el, status.el);

  const flight = () => {
    const rad = angle * Math.PI / 180;
    const vx = speed * Math.cos(rad), vy = speed * Math.sin(rad);
    const T = 2 * vy / G;
    return { vx, vy, T, R: vx * T, H: vy * vy / (2 * G) };
  };

  function launch() {
    if (anim) return;
    anim = { start: performance.now(), duration: 1000 };
    landed = null;
    status.set('Projectile in flight…', '');
    const tick = (now) => {
      if (!anim) return;
      const u = Math.min(1, (now - anim.start) / anim.duration);
      draw(u);
      if (u < 1) raf = requestAnimationFrame(tick);
      else finishLaunch();
    };
    raf = requestAnimationFrame(tick);
  }

  function finishLaunch() {
    const f = flight();
    anim = null;
    landed = f.R;
    if (isTarget) {
      const diff = f.R - target;
      ro.set('range', `${fmt(f.R, 1)} m`);
      if (minAngle != null && angle < minAngle && Math.abs(diff) <= tol) {
        status.set(`That's the low arc (${fmt(f.R, 1)} m). Now find the twin angle above ${minAngle}°.`, 'is-warn');
      } else if (Math.abs(diff) <= tol) {
        status.set(`● Flag hit at ${fmt(f.R, 1)} m`, 'is-ok');
        solve();
      } else {
        status.set(`Landed at ${fmt(f.R, 1)} m — ${diff < 0 ? 'short by ' + fmt(-diff, 1) : 'long by ' + fmt(diff, 1)} m. Adjust θ and launch again.`, 'is-warn');
      }
    } else {
      status.set('Nice arc — try another angle or speed', '');
    }
    draw();
  }

  function draw(progress = null) {
    const f = flight();
    const ctx = cvs.ctx, w = cvs.w, h = cvs.h;
    const pad = { l: 46, r: 22, t: 22, b: 38 };
    ctx.clearRect(0, 0, w, h); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, w, h);
    const maxX = Math.max(50, Math.ceil(Math.max(target * 1.35, mode === 'explore' ? 75 : target * 1.4) / 10) * 10);
    const maxY = Math.max(20, Math.ceil((speed * speed / (2 * G)) * 1.35 / 5) * 5);
    const ax = axis(ctx, w, h, pad, 0, maxX, 0, maxY, {
      xTicks: 5, yTicks: 4, xFmt: (v) => fmt(v, 0), yFmt: (v) => fmt(v, 0), accent,
    });
    const { X, Y } = ax;

    // ground
    line(ctx, pad.l, Y(0), w - pad.r, Y(0), withAlpha(accent, .55), 1.6);
    // velocity vectors at launch (decorative)
    const ox = X(0), oy = Y(0);
    const rad = angle * Math.PI / 180;
    const scale = Math.min(ax.plotW / maxX, ax.plotH / maxY);
    const vscale = 0.45;
    const vxPx = Math.cos(rad) * speed * vscale * (ax.plotW / maxX);
    const vyPx = Math.sin(rad) * speed * vscale * (ax.plotH / maxY);
    line(ctx, ox, oy, ox + vxPx, oy, withAlpha(C.green, .65), 1.8);
    line(ctx, ox, oy, ox, oy - vyPx, withAlpha(C.warm, .65), 1.8);
    label(ctx, 'vx', ox + vxPx + 5, oy + 10, { color: C.green, size: 10 });
    label(ctx, 'vy', ox - 20, oy - vyPx, { color: C.warm, size: 10 });

    if (isTarget) {
      // flag target
      const tx = X(target), ty = Y(0);
      line(ctx, tx, ty, tx, ty - 42, withAlpha(accent, .9), 2);
      ctx.beginPath(); ctx.moveTo(tx, ty - 42); ctx.lineTo(tx + 22, ty - 34); ctx.lineTo(tx, ty - 26); ctx.closePath();
      ctx.fillStyle = withAlpha(accent, .9); ctx.fill();
      label(ctx, `${target} m`, tx, ty + 16, { color: withAlpha(accent, .95), align: 'center', size: 10 });
    }

    // trajectory path
    const steps = 90;
    ctx.beginPath();
    for (let i = 0; i <= steps; i++) {
      const u = i / steps;
      const t = u * f.T;
      const x = f.vx * t, y = f.vy * t - 0.5 * G * t * t;
      const px = X(x), py = Y(Math.max(0, y));
      i ? ctx.lineTo(px, py) : ctx.moveTo(px, py);
    }
    const pathEnd = progress == null ? 1 : progress;
    if (isTarget) {
      ctx.save(); ctx.setLineDash([3, 5]); ctx.strokeStyle = withAlpha(accent, .35); ctx.lineWidth = 1.5; ctx.stroke(); ctx.restore();
    } else {
      ctx.strokeStyle = withAlpha(accent, .9); ctx.lineWidth = 2.4; ctx.stroke();
    }
    // launch point
    ctx.beginPath(); ctx.arc(ox, oy, 7, Math.PI, 0); ctx.fillStyle = withAlpha(C.ink2, .4); ctx.fill();
    dot(ctx, ox, oy, 4, C.ink, C.bg, 1.5);

    // animated / landed projectile
    const u = progress == null ? (landed != null ? 1 : 0) : progress;
    if (progress != null || landed != null) {
      const t = u * f.T;
      const x = f.vx * t;
      const y = Math.max(0, f.vy * t - 0.5 * G * t * t);
      // trail during animation
      if (progress != null) {
        ctx.beginPath();
        for (let i = 0; i <= 34; i++) {
          const uu = (u * i) / 34;
          const tt = uu * f.T;
          const xx = f.vx * tt, yy = Math.max(0, f.vy * tt - 0.5 * G * tt * tt);
          i ? ctx.lineTo(X(xx), Y(yy)) : ctx.moveTo(X(xx), Y(yy));
        }
        ctx.strokeStyle = accent; ctx.lineWidth = 2.8; ctx.stroke();
      }
      dot(ctx, X(x), Y(y), 6, accent, C.bg, 1.6);
      if (landed != null && progress == null) dot(ctx, X(landed), Y(0), 4.5, '#F5F0E6', C.bg, 1.5);
    }

    // readouts
    if (!isTarget) {
      ro.set('range', `${fmt(f.R, 1)} m`);
    } else if (!anim && landed == null) {
      ro.set('range', '—');
    }
    ro.set('height', `${fmt(f.H, 1)} m`);
    ro.set('time', `${fmt(f.T, 2)} s`);
  }

  cvs.draw(draw);
  update();
  function update() {
    if (anim) { cancelAnimationFrame(raf); anim = null; }
    draw();
    if (!isTarget) status.set(`θ = ${angle}° · v = ${speed} m/s — press Launch to watch it fly`, '');
  }

  return { destroy() { bag.run(); } };
}
