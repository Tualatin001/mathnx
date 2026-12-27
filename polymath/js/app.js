/** Polymath shell: topbar, hash router, store bindings, about/help modal. */
import { $, el, esc, icon, logoMark, toast, openModal, closeModal } from './ui.js';
import * as store from './store.js';
import { WORLD_BY_ID } from './content/worlds.js';
import { LESSON_BY_ID } from './content/lessons.js';
import { renderHome, renderExplore, renderWorld, renderPaths, renderAtlas, renderNotes, openSourcesModal } from './views.js';
import { mountLesson } from './lesson.js';

const app = $('#app');
app.innerHTML = `
  <div class="shell">
    <header class="topbar" id="topbar">
      <a class="brand" href="#/" aria-label="Polymath home">
        <span class="brand-mark">${logoMark(30)}</span>
        <span class="brand-text"><span class="brand-word">polymath</span><span class="brand-tag">interactive STEM</span></span>
      </a>
      <nav class="main-nav" aria-label="Primary">
        <a class="nav-link" href="#/explore" data-nav="explore">Explore</a>
        <a class="nav-link" href="#/paths" data-nav="paths">Paths</a>
        <a class="nav-link" href="#/atlas" data-nav="atlas">Atlas</a>
        <a class="nav-link" href="#/notes" data-nav="notes">Field notes</a>
      </nav>
      <div class="top-actions">
        <button class="top-spark" id="spark-shortcut" title="Today's Spark">${icon('spark', 15)}<span>Daily Spark</span></button>
        <span class="stat-pill streak" title="Day streak">${icon('flame', 14)}<span id="streak-num">0</span></span>
        <span class="stat-pill xp" title="Total XP">${icon('bolt', 13)}<span id="xp-num">0 XP</span></span>
        <button class="icon-btn" id="info-btn" title="About, sources & shortcuts (?)" aria-label="About, sources and shortcuts">?</button>
      </div>
    </header>
    <main id="view-root" tabindex="-1"></main>
  </div>`;

const viewRoot = $('#view-root');
let cleanup = null;
let current = { name: 'home', param: null };

const ctx = {
  navigate(hash) {
    const target = hash.startsWith('#') ? hash : `#${hash}`;
    if (location.hash === target) render();
    else location.hash = target;
  },
  notify(msg, kind = 'info') { toast(msg, kind); },
  openSources() { openSourcesModal(ctx); },
  refreshHeader() { refreshTopbar(); },
  goSpark() {
    if (current.name === 'home') {
      document.getElementById('spark')?.scrollIntoView({ behavior: 'smooth', block: 'start' });
    } else {
      location.hash = '#/';
      setTimeout(() => document.getElementById('spark')?.scrollIntoView({ behavior: 'smooth', block: 'start' }), 180);
    }
  },
};

function refreshTopbar() {
  const s = store.getState();
  const streak = store.currentStreak();
  const st = $('#streak-num');
  const xp = $('#xp-num');
  if (st) st.textContent = String(streak);
  if (xp) xp.textContent = `${s.xp} XP`;
  const sp = $('.stat-pill.streak');
  if (sp) sp.classList.toggle('is-lit', streak > 0);
}

function parseHash() {
  const raw = location.hash.replace(/^#\/?/, '');
  const parts = raw.split('?')[0].split('/').filter(Boolean);
  if (!parts.length) return { name: 'home', param: null };
  if (parts[0] === 'explore') return { name: 'explore', param: null };
  if (parts[0] === 'paths') return { name: 'paths', param: null };
  if (parts[0] === 'atlas') return { name: 'atlas', param: null };
  if (parts[0] === 'notes') return { name: 'notes', param: null };
  if (parts[0] === 'world' && parts[1]) return { name: 'world', param: decodeURIComponent(parts[1]) };
  if (parts[0] === 'lesson' && parts[1]) return { name: 'lesson', param: decodeURIComponent(parts[1]) };
  return { name: 'home', param: null };
}

function render() {
  if (typeof cleanup === 'function') { try { cleanup(); } catch { /* ignore */ } }
  cleanup = null;
  document.body.classList.remove('lesson-mode');
  document.body.style.removeProperty('--lesson-accent');
  const route = parseHash();
  current = route;
  const w = document.querySelector('#view-root');
  w.innerHTML = '';
  let title = 'Polymath — interactive STEM studio';
  let activeNav = '';
  switch (route.name) {
    case 'home': cleanup = renderHome(w, ctx); activeNav = ''; break;
    case 'explore': cleanup = renderExplore(w, ctx); activeNav = 'explore'; break;
    case 'world': {
      const world = WORLD_BY_ID[route.param];
      title = `${world ? world.name : 'World'} · Polymath`;
      cleanup = renderWorld(w, ctx, route.param);
      activeNav = 'explore';
      break;
    }
    case 'lesson': {
      const lesson = LESSON_BY_ID[route.param];
      title = `${lesson ? lesson.title : 'Exploration'} · Polymath`;
      cleanup = mountLesson(w, ctx, route.param);
      activeNav = 'explore';
      break;
    }
    case 'paths': cleanup = renderPaths(w, ctx); activeNav = 'paths'; title = 'Paths · Polymath'; break;
    case 'atlas': cleanup = renderAtlas(w, ctx); activeNav = 'atlas'; title = 'Atlas · Polymath'; break;
    case 'notes': cleanup = renderNotes(w, ctx); activeNav = 'notes'; title = 'Field notes · Polymath'; break;
    default: cleanup = renderHome(w, ctx);
  }
  document.title = title;
  document.querySelectorAll('[data-nav]').forEach((a) => {
    const on = a.dataset.nav === activeNav;
    a.classList.toggle('is-active', on);
    if (on) a.setAttribute('aria-current', 'page'); else a.removeAttribute('aria-current');
  });
  refreshTopbar();
  window.scrollTo({ top: 0, behavior: 'auto' });
}

$('#spark-shortcut')?.addEventListener('click', () => ctx.goSpark());
$('#info-btn')?.addEventListener('click', () => ctx.openSources());
window.addEventListener('hashchange', render);
store.subscribe(refreshTopbar);

window.addEventListener('keydown', (e) => {
  if (e.target?.matches?.('input, textarea, select')) return;
  if (e.key === '?' && !$('.pm-overlay')) { e.preventDefault(); ctx.openSources(); }
  if (e.key === '/' && !$('.pm-overlay')) {
    const firstNav = $('.nav-link'); // no-op focus helper kept simple
  }
});

render();
