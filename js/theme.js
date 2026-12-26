export const CANVAS_THEMES = {
  paper: {
    bg: '#FCFBF7',
    gridMinor: '#F0EDE5',
    gridMajor: '#E3DED3',
    axis: '#8B938D',
    axisText: '#7C857F',
    labelBg: '#FFFFFF',
    labelBorder: '#E1DCD1',
    labelText: '#1B2623',
    labelMuted: '#7C857F',
    ghost: '#B8B5AB',
    handle: '#FFFFFF',
    target: '#D99212',
    targetSoft: 'rgba(217, 146, 18, 0.16)',
  },
  midnight: {
    bg: '#11171D',
    gridMinor: '#18212A',
    gridMajor: '#212D38',
    axis: '#44515D',
    axisText: '#7E8D9B',
    labelBg: '#1A232C',
    labelBorder: '#2B3946',
    labelText: '#E9F0F6',
    labelMuted: '#8C9BA8',
    ghost: '#4A5663',
    handle: '#11171D',
    target: '#F0B23C',
    targetSoft: 'rgba(240, 178, 60, 0.16)',
  },
};

let current = 'paper';
try {
  const saved = localStorage.getItem('lattice.theme');
  if (saved && CANVAS_THEMES[saved]) current = saved;
} catch { /* ignore */ }

export function getThemeName() { return current; }

export function canvasColors() { return CANVAS_THEMES[current]; }

export function applyTheme(name = current) {
  if (!CANVAS_THEMES[name]) return;
  current = name;
  document.documentElement.dataset.theme = name;
  try { localStorage.setItem('lattice.theme', name); } catch { /* ignore */ }
  window.dispatchEvent(new CustomEvent('themechange', { detail: name }));
}

export function toggleTheme() {
  applyTheme(current === 'paper' ? 'midnight' : 'paper');
  return current;
}

export function initTheme() {
  applyTheme(current);
}

export function getCSSVar(name) {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}
