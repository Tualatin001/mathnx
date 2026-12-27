#!/usr/bin/env node
/**
 * Zero-dependency browser E2E for both Lattice editions.
 *
 * Spawns the root Rust server (API + JS app) and the Rust/Dioxus server
 * (YAML API + dist/ WASM app), drives a real Chromium via the DevTools
 * Protocol, and verifies:
 *   - static security headers, structured errors, path/symlink containment
 *   - strict typed YAML/JSON body parsing + body-size limits
 *   - Studio parse errors in both frontends
 *   - the worked-answer flow no longer advertises a dead “enter it above” path
 *   - in-progress Auto Quiz / Daily Mix / Exam sessions restore after reload
 *   - unique SVG ids in Rust animations/library/studio and JS labs
 *   - explicit real-mouse clicks on `.calc-row` action buttons (`.row-hit` must
 *     not intercept pointers)
 *
 * Requires: built server binaries, built lattice-rs/dist (cargo xtask build),
 * Google Chrome/Chromium, Node 22+.
 */
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { generateQuestions } from '../js/quiz/banks.js';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, '..');
const DIST = path.join(REPO, 'lattice-rs/dist');
const TMP = fs.mkdtempSync(path.join(os.tmpdir(), 'lattice-e2e-'));

const cleanups = [];
let failures = 0;
let passed = 0;
const log = (...args) => console.log(...args);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function binaryFromCandidates(candidates, envName, hint) {
  if (process.env[envName]) return process.env[envName];
  for (const c of candidates) {
    if (fs.existsSync(c)) return c;
  }
  throw new Error(`Missing binary (${candidates.join(', ')}). ${hint}`);
}

function freePort() {
  return new Promise((resolve, reject) => {
    const srv = net.createServer();
    srv.once('error', reject);
    srv.listen(0, '127.0.0.1', () => {
      const { port } = srv.address();
      srv.close(() => resolve(port));
    });
  });
}

async function waitHttp(url, timeoutMs = 8000) {
  const start = Date.now();
  let lastErr = null;
  while (Date.now() - start < timeoutMs) {
    try {
      const res = await fetch(url);
      if (res.status < 500) return res;
      lastErr = new Error(`HTTP ${res.status}`);
    } catch (err) {
      lastErr = err;
    }
    await sleep(80);
  }
  throw new Error(`Timed out waiting for ${url}: ${lastErr?.message || lastErr}`);
}

function spawnServer(cmd, args, env, name) {
  const child = spawn(cmd, args, { cwd: REPO, env: { ...process.env, ...env }, stdio: ['ignore', 'pipe', 'pipe'] });
  let out = '';
  child.stdout.on('data', (d) => { out += d.toString(); });
  child.stderr.on('data', (d) => { out += d.toString(); });
  cleanups.push(() => { try { child.kill('SIGTERM'); } catch { /* ignore */ } });
  child.getOutput = () => out;
  child.label = name;
  return child;
}

async function startChrome() {
  const chrome = process.env.CHROME_BIN
    || ['/usr/bin/google-chrome', '/usr/bin/google-chrome-stable', '/usr/bin/chromium', '/usr/bin/chromium-browser', '/snap/bin/chromium']
      .find((p) => fs.existsSync(p));
  if (!chrome) throw new Error('Chrome/Chromium not found; set CHROME_BIN');
  const cdpPort = await freePort();
  const profile = path.join(TMP, 'chrome-profile');
  const child = spawn(chrome, [
    '--headless=new', '--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage',
    '--no-first-run', '--no-default-browser-check', '--hide-scrollbars',
    `--window-size=1440,1000`, `--remote-debugging-port=${cdpPort}`, `--user-data-dir=${profile}`,
    'about:blank',
  ], { stdio: ['ignore', 'ignore', 'pipe'] });
  let stderr = '';
  child.stderr.on('data', (d) => { stderr += d.toString(); });
  cleanups.push(() => { try { child.kill('SIGKILL'); } catch { /* ignore */ } });
  let page = null;
  for (let i = 0; i < 100; i++) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${cdpPort}/json/list`)).json();
      page = list.find((t) => t.type === 'page' && t.url === 'about:blank') || list.find((t) => t.type === 'page');
      if (page?.webSocketDebuggerUrl) break;
    } catch { /* retry */ }
    await sleep(80);
  }
  if (!page) throw new Error(`Chrome DevTools endpoint did not start: ${stderr.slice(-400)}`);
  return page.webSocketDebuggerUrl;
}

class Cdp {
  constructor(wsUrl) {
    this.ws = new WebSocket(wsUrl);
    this.nextId = 0;
    this.pending = new Map();
    this.errors = [];
    this.loadResolvers = [];
    this.ws.onmessage = (ev) => {
      const msg = JSON.parse(ev.data);
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) reject(new Error(msg.error.message || JSON.stringify(msg.error)));
        else resolve(msg.result);
        return;
      }
      this.handleEvent(msg);
    };
    this.ws.onclose = () => {
      for (const { reject } of this.pending.values()) reject(new Error('CDP socket closed'));
      this.pending.clear();
    };
  }

  async open() {
    if (this.ws.readyState === WebSocket.OPEN) return;
    await new Promise((resolve, reject) => {
      this.ws.onopen = resolve;
      this.ws.onerror = () => reject(new Error('CDP socket failed to open'));
    });
  }

  handleEvent(msg) {
    if (msg.method === 'Runtime.exceptionThrown') {
      const d = msg.params.exceptionDetails;
      this.errors.push(`exception: ${d.exception?.description || d.text || 'unknown'}`);
    } else if (msg.method === 'Runtime.consoleAPICalled' && msg.params.type === 'error') {
      const text = (msg.params.args || []).map((a) => a.value ?? a.description ?? '').join(' ');
      this.errors.push(`console.error: ${text}`);
    } else if (msg.method === 'Log.entryAdded' && msg.params.entry.level === 'error') {
      this.errors.push(`log: ${msg.params.entry.text}`);
    } else if (msg.method === 'Page.loadEventFired') {
      const rs = this.loadResolvers.splice(0);
      for (const r of rs) r();
    }
  }

  send(method, params = {}) {
    return new Promise((resolve, reject) => {
      const id = ++this.nextId;
      this.pending.set(id, { resolve, reject });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }

  clearErrors() { this.errors = []; }
  takeErrors() { const e = this.errors.slice(); this.errors = []; return e; }

  async setup() {
    await this.open();
    await this.send('Page.enable');
    await this.send('Runtime.enable');
    await this.send('Log.enable');
    await this.send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false });
  }

  async evaluate(expression) {
    const res = await this.send('Runtime.evaluate', {
      expression, returnByValue: true, awaitPromise: true, userGesture: true,
    });
    if (res.exceptionDetails) {
      const d = res.exceptionDetails;
      throw new Error(`page eval failed: ${d.exception?.description || d.text}`);
    }
    return res.result?.value;
  }

  async waitFor(expression, description, timeoutMs = 8000) {
    const start = Date.now();
    let lastErr = null;
    while (Date.now() - start < timeoutMs) {
      try {
        const v = await this.evaluate(`Boolean(${expression})`);
        if (v) return;
      } catch (err) { lastErr = err; }
      await sleep(60);
    }
    throw new Error(`Timed out waiting for ${description}${lastErr ? ` (${lastErr.message})` : ''}`);
  }

  async waitText(selector, text, timeoutMs = 8000) {
    await this.waitFor(`[...document.querySelectorAll(${JSON.stringify(selector)})].some(e => (e.innerText||'').includes(${JSON.stringify(text)}))`, `${selector} contains ${text}`, timeoutMs);
  }

  async goto(url, { reload = false } = {}) {
    if (reload) {
      const loaded = new Promise((resolve) => this.loadResolvers.push(resolve));
      await this.send('Page.reload', { ignoreCache: true });
      await Promise.race([loaded, sleep(5000)]);
    } else {
      const loaded = new Promise((resolve) => this.loadResolvers.push(resolve));
      await this.send('Page.navigate', { url });
      await Promise.race([loaded, sleep(5000)]);
    }
    await this.waitFor(`document.readyState === 'complete'`, 'document ready');
  }

  async hash() { return this.evaluate('location.hash'); }
  async bodyText() { return this.evaluate('document.body.innerText'); }

  async rect(selector, index = 0) {
    const r = await this.evaluate(`(() => {
      const els = [...document.querySelectorAll(${JSON.stringify(selector)})];
      const el = els[${index}];
      if (!el) return null;
      el.scrollIntoView({ block: 'center', inline: 'center' });
      const r = el.getBoundingClientRect();
      return { x: r.left + r.width / 2, y: r.top + r.height / 2, w: r.width, h: r.height };
    })()`);
    if (!r) throw new Error(`No element for selector ${selector}[${index}]`);
    return r;
  }

  async mouseClick(selector, index = 0) {
    const r = await this.rect(selector, index);
    await sleep(30);
    const r2 = await this.rect(selector, index);
    await this.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: r2.x, y: r2.y });
    await this.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: r2.x, y: r2.y, button: 'left', buttons: 1, clickCount: 1 });
    await this.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: r2.x, y: r2.y, button: 'left', buttons: 0, clickCount: 1 });
  }

  async click(selector, index = 0) {
    const ok = await this.evaluate(`(() => {
      const els = [...document.querySelectorAll(${JSON.stringify(selector)})];
      const el = els[${index}];
      if (!el) return false;
      el.click();
      return true;
    })()`);
    if (!ok) throw new Error(`No element to click: ${selector}[${index}]`);
  }

  async setValue(selector, value, index = 0) {
    const ok = await this.evaluate(`(() => {
      const el = [...document.querySelectorAll(${JSON.stringify(selector)})][${index}];
      if (!el) return false;
      const proto = el.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
      const setter = Object.getOwnPropertyDescriptor(proto, 'value').set;
      setter.call(el, ${JSON.stringify(String(value))});
      el.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
      el.dispatchEvent(new Event('change', { bubbles: true, composed: true }));
      return true;
    })()`);
    if (!ok) throw new Error(`No input to fill: ${selector}[${index}]`);
  }

  async pressEnter() {
    for (const type of ['keyDown', 'char', 'keyUp']) {
      await this.send('Input.dispatchKeyEvent', {
        type, key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, nativeVirtualKeyCode: 13, text: type === 'char' ? '\r' : undefined,
      });
    }
  }

  async screenshot(name) {
    try {
      const res = await this.send('Page.captureScreenshot', { format: 'png' });
      const file = path.join(TMP, `${name}.png`);
      fs.writeFileSync(file, Buffer.from(res.data, 'base64'));
      return file;
    } catch { return null; }
  }
}

async function test(name, fn) {
  try {
    await fn();
    passed += 1;
    log(`  ✓ ${name}`);
  } catch (err) {
    failures += 1;
    log(`  ✗ ${name}\n    ${err?.stack || err}`);
  }
}

function assert(cond, msg) {
  if (!cond) throw new Error(typeof msg === 'function' ? msg() : msg);
}

function assertNoErrors(cdp, context) {
  const errs = cdp.takeErrors();
  assert(errs.length === 0, `${context} produced browser errors:\n      ${errs.join('\n      ')}`);
}

function uniqueSvgIdsScript() {
  return `(() => {
    const ids = [...document.querySelectorAll('[id]')].map(e => e.id);
    const dupes = ids.filter((id, i) => ids.indexOf(id) !== i);
    const svgIds = [...document.querySelectorAll('svg [id]')].map(e => e.id);
    const svgDupes = svgIds.filter((id, i) => svgIds.indexOf(id) !== i);
    const refs = [];
    for (const el of document.querySelectorAll('svg *')) {
      for (const attr of ['fill', 'clip-path', 'marker-end', 'stroke', 'filter']) {
        const v = el.getAttribute(attr) || '';
        const m = v.match(/url\\(#([^)]+)\\)/);
        if (m) refs.push(m[1]);
      }
    }
    const missingRefs = refs.filter(id => !document.getElementById(id));
    return { idCount: ids.length, dupes, svgCount: svgIds.length, svgDupes, missingRefs };
  })()`;
}

async function findJsNumericSeed() {
  for (let i = 0; i < 80; i++) {
    const seed = `e2e-num-${i}`;
    const qs = generateQuestions({ topic: 'mixed', count: 5, level: 2, seed });
    if (qs[0]?.type === 'numeric') return { seed, q: qs[0] };
  }
  throw new Error('Could not find a JS seed with a numeric first question');
}

async function findRustNumericSeed(rs) {
  for (let i = 0; i < 80; i++) {
    const seed = `e2e-rs-${i}`;
    const res = await fetch(`${rs}/api/quiz/generate`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/yaml', Accept: 'application/yaml' },
      body: `topic: mixed\nlevel: 2\ncount: 10\nseed: ${seed}\n`,
    });
    assert(res.status === 200, `quiz/generate status ${res.status}`);
    const text = await res.text();
    const m = text.match(/tasks:\n- [\s\S]*?\n  type: numeric/);
    if (m) return seed;
  }
  throw new Error('Could not find a Rust seed with a numeric first task');
}

async function checkSvgIds(cdp, label) {
  const info = await cdp.evaluate(uniqueSvgIdsScript());
  assert(info.dupes.length === 0, `${label}: duplicate DOM ids: ${info.dupes.join(', ')}`);
  assert(info.svgDupes.length === 0, `${label}: duplicate SVG ids: ${info.svgDupes.join(', ')}`);
  assert(info.missingRefs.length === 0, `${label}: unresolved url(#id) refs: ${info.missingRefs.join(', ')}`);
  assert(info.svgCount > 0, `${label}: expected at least one SVG id`);
  return info;
}

function checkHeaders(res, label, { wasm = false } = {}) {
  const h = res.headers;
  const csp = h.get('content-security-policy') || '';
  assert(csp.includes("default-src 'self'"), `${label}: missing CSP default-src`);
  assert(csp.includes("object-src 'none'"), `${label}: CSP should block objects`);
  assert(csp.includes("frame-ancestors 'none'"), `${label}: CSP should block framing`);
  if (wasm) assert(csp.includes("'wasm-unsafe-eval'"), `${label}: CSP must allow wasm-unsafe-eval`);
  assert(h.get('x-content-type-options') === 'nosniff', `${label}: missing nosniff`);
  assert(h.get('x-frame-options') === 'DENY', `${label}: missing X-Frame-Options`);
  assert(h.get('referrer-policy') === 'no-referrer', `${label}: missing Referrer-Policy`);
}

async function run() {
  if (!fs.existsSync(path.join(DIST, 'lattice-web_bg.wasm'))) {
    throw new Error('lattice-rs/dist missing. Run `cd lattice-rs && cargo xtask build` first.');
  }
  const rootBin = binaryFromCandidates(
    [path.join(REPO, 'server/target/debug/lattice-server'), path.join(REPO, 'server/target/release/lattice-server')],
    'LATTICE_ROOT_BIN',
    'Build it with `cargo build --manifest-path server/Cargo.toml`.',
  );
  const rsBin = binaryFromCandidates(
    [path.join(REPO, 'lattice-rs/target/debug/lattice-server'), path.join(REPO, 'lattice-rs/target/release/lattice-server')],
    'LATTICE_RS_BIN',
    'Build it with `cargo build --manifest-path lattice-rs/Cargo.toml -p lattice-server`.',
  );

  const rootPort = await freePort();
  const rsPort = await freePort();
  const savesDir = path.join(TMP, 'saves');
  const rootServer = spawnServer(rootBin, [String(rootPort)], { LATTICE_STATIC: REPO }, 'root-server');
  const rsServer = spawnServer(rsBin, ['--port', String(rsPort), '--dist', DIST, '--saves', savesDir], { LATTICE_HOST: '127.0.0.1' }, 'rust-server');
  const root = `http://127.0.0.1:${rootPort}`;
  const rs = `http://127.0.0.1:${rsPort}`;
  try {
    await waitHttp(`${root}/api/health`);
    await waitHttp(`${rs}/api/health`);
  } catch (err) {
    throw new Error(`${err.message}\nroot server output:\n${rootServer.getOutput()}\nrust server output:\n${rsServer.getOutput()}`);
  }

  const wsUrl = await startChrome();
  const cdp = new Cdp(wsUrl);
  await cdp.setup();

  try {
    // =====================================================================
    // Root server: security headers, allow-listed static, structured errors
    // =====================================================================
    log('\nRoot server (JSON API + JS static host)');
    await test('serves index/css/js with CSP + hardening headers', async () => {
      for (const p of ['/', '/index.html', '/css/styles.css', '/js/app.js']) {
        const res = await fetch(root + p);
        assert(res.status === 200, `${p} -> ${res.status}`);
        checkHeaders(res, p);
        await res.arrayBuffer();
      }
    });

    await test('blocks lattice-rs/, private dirs, dotfiles, traversal and returns structured 404', async () => {
      for (const p of ['/lattice-rs/Cargo.toml', '/lattice-rs/dist/index.html', '/server/src/main.rs', '/tools/lattice-tui/Cargo.toml', '/target/debug/lattice-server', '/README.md', '/serve.py', '/package.json', '/.git/config', '/polymath/index.html', '/js/../lattice-rs/Cargo.toml', '/js/%2e%2e/lattice-rs/Cargo.toml', '/%6cattice-rs/Cargo.toml']) {
        const res = await fetch(root + p);
        assert(res.status === 404, `${p}: expected 404, got ${res.status}`);
        checkHeaders(res, p);
        assert((res.headers.get('content-type') || '').includes('application/json'), `${p}: error should be JSON`);
        const body = await res.json();
        assert(body && typeof body.error === 'string' && body.code === 'not_found', `${p}: structured error mismatch: ${JSON.stringify(body)}`);
      }
      const post = await fetch(`${root}/`, { method: 'POST' });
      assert(post.status === 405, `POST / -> ${post.status}`);
      assert((post.headers.get('allow') || '').includes('GET'), '405 should include Allow header');
      const body = await post.json();
      assert(body.code === 'method_not_allowed', `405 structured error mismatch: ${JSON.stringify(body)}`);
      // Symlink escape inside an allow-listed directory must be contained by canonicalize().
      const escape = path.join(REPO, 'js', 'e2e-escape.js');
      let linked = false;
      try {
        try { fs.symlinkSync(path.join(REPO, 'README.md'), escape); linked = true; } catch { /* ignore */ }
        if (linked) {
          const res = await fetch(`${root}/js/e2e-escape.js`);
          assert(res.status === 404, `root symlink escape should be 404, got ${res.status}`);
        }
      } finally {
        if (linked) { try { fs.unlinkSync(escape); } catch { /* ignore */ } }
      }
    });

    await test('root JSON API rejects wrong media type / oversized / unknown fields with structured errors', async () => {
      const wrong = await fetch(`${root}/api/blitz/start`, { method: 'POST', headers: { 'Content-Type': 'text/plain' }, body: '{}' });
      assert(wrong.status === 415, `wrong content-type -> ${wrong.status}`);
      assert((await wrong.json()).code === 'unsupported_media_type', 'structured 415 error');
      const malformed = await fetch(`${root}/api/blitz/start`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{"mode":' });
      assert(malformed.status === 400 && (await malformed.json()).code === 'invalid_json', 'malformed json should be structured 400');
      const unknown = await fetch(`${root}/api/blitz/start`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ mode: 'gauss', extra: 1 }) });
      assert(unknown.status === 400, `unknown field -> ${unknown.status}`);
      const big = await fetch(`${root}/api/blitz/start`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ mode: 'gauss', pad: 'x'.repeat(70 * 1024) }) });
      assert(big.status === 413, `oversized body -> ${big.status}`);
      const bigBody = await big.json();
      assert(bigBody.code === 'payload_too_large', `413 structured error mismatch: ${JSON.stringify(bigBody)}`);
    });

    // =====================================================================
    // Root JS app browser tests
    // =====================================================================
    log('\nRoot JS app (Chromium)');

    async function resetRoot() {
      await cdp.goto(`${root}/?e2e=reset`);
      await cdp.waitFor(`!!document.querySelector('#view-root')`, 'root app shell');
      await cdp.evaluate('localStorage.clear()');
      cdp.takeErrors();
    }

    await test('home loads under CSP with no browser errors', async () => {
      await resetRoot();
      await cdp.waitFor(`document.querySelector('#view-root')?.innerText.length > 100`, 'home view text');
      const title = await cdp.evaluate('document.title');
      assert(/Lattice/.test(title), `unexpected title ${title}`);
      assertNoErrors(cdp, 'root home');
    });

    await test('Studio surfaces parse errors and clears them on a valid expression', async () => {
      await resetRoot();
      await cdp.goto(`${root}/#/studio`);
      await cdp.waitFor(`!!document.querySelector('.studio-view .expr-input')`, 'Studio mounted');
      await cdp.click('#add-btn');
      await cdp.waitFor(`document.querySelectorAll('.studio-view .expr-input').length >= 2`, 'new expression row');
      const newRow = await cdp.evaluate(`document.querySelectorAll('.studio-view .expr-input').length - 1`);
      await cdp.setValue('.studio-view .expr-input', 'y = sin(', newRow);
      await cdp.waitFor(`!!document.querySelector('.expr-item.has-error .expr-msg:not([hidden])')`, 'Studio parse error message');
      const msg = await cdp.evaluate(`document.querySelector('.expr-item.has-error .expr-msg').innerText.trim()`);
      assert(msg.length > 3, 'error message should not be empty');
      await cdp.setValue('.studio-view .expr-input', 'y = sin(x)', newRow);
      await cdp.waitFor(`!document.querySelector('.expr-item.has-error .expr-msg:not([hidden])')`, 'Studio error cleared');
      assertNoErrors(cdp, 'root Studio');
    });

    const { seed: jsSeed, q: jsQ } = await findJsNumericSeed();

    await test('quiz worked-answer flow has no dead “enter it above” path and locks inputs', async () => {
      await resetRoot();
      await cdp.goto(`${root}/#/practice/quiz?start=1&topic=mixed&level=2&count=5&seed=${encodeURIComponent(jsSeed)}`);
      await cdp.waitFor(`!!document.querySelector('.quiz-view .quiz-input')`, 'quiz question 1');
      await cdp.setValue('.quiz-input', String(jsQ.answer + 12345));
      await cdp.click('[data-quiz-action="check"]');
      await cdp.waitFor(`!!document.querySelector('.quiz-feedback.is-hint:not(.is-solution)')`, 'first miss hint');
      await cdp.setValue('.quiz-input', String(jsQ.answer + 54321));
      await cdp.click('[data-quiz-action="check"]');
      await cdp.waitFor(`!!document.querySelector('.quiz-feedback.is-solution')`, 'worked answer after second miss');
      const body = await cdp.bodyText();
      assert(!body.includes('enter it above'), 'dead “or enter it above” copy should be removed');
      assert(!body.includes('or choose the correct option'), 'dead “or choose the correct option” copy should be removed');
      const locked = await cdp.evaluate(`({ inputDisabled: document.querySelector('.quiz-input')?.disabled === true, checkGone: !document.querySelector('[data-quiz-action="check"]'), next: !!document.querySelector('#quiz-reveal-next') })`);
      assert(locked.inputDisabled && locked.checkGone && locked.next, `revealed state should lock input and expose Continue: ${JSON.stringify(locked)}`);
      await cdp.click('#quiz-reveal-next');
      await cdp.waitFor(`!!document.querySelector('.quiz-feedback.is-ok') && !!document.querySelector('#quiz-next')`, 'solution reviewed state');
      assertNoErrors(cdp, 'root quiz reveal');
    });

    await test('Auto Quiz restores in-progress session after reload', async () => {
      await resetRoot();
      await cdp.goto(`${root}/#/practice/quiz?start=1&topic=mixed&level=2&count=5&seed=${encodeURIComponent(jsSeed)}`);
      await cdp.waitFor(`!!document.querySelector('.quiz-view .quiz-input')`, 'quiz question 1');
      await cdp.setValue('.quiz-input', String(jsQ.answer));
      await cdp.click('[data-quiz-action="check"]');
      await cdp.waitFor(`!!document.querySelector('.quiz-feedback.is-ok') && !!document.querySelector('#quiz-next')`, 'first answer correct');
      await cdp.click('#quiz-next');
      await cdp.waitFor(`document.querySelector('.progress-label')?.innerText.includes('2 of 5')`, 'progress 2 of 5');
      const before = await cdp.evaluate(`({ prompt: document.querySelector('.quiz-prompt').innerText, label: document.querySelector('.progress-label').innerText })`);
      const saved = await cdp.evaluate(`localStorage.getItem('lattice.session.v1.autoquiz')`);
      assert(saved && saved.includes('"v":1'), 'quiz snapshot should be stored');
      await cdp.goto(`${root}/#/practice/quiz?start=1&topic=mixed&level=2&count=5&seed=${encodeURIComponent(jsSeed)}`, { reload: true });
      await cdp.waitFor(`!!document.querySelector('.quiz-view .quiz-prompt')`, 'quiz restored');
      const after = await cdp.evaluate(`({ prompt: document.querySelector('.quiz-prompt').innerText, label: document.querySelector('.progress-label').innerText, input: !!document.querySelector('.quiz-input') })`);
      assert(after.label.includes('2 of 5'), `restored progress mismatch: ${after.label}`);
      assert(after.prompt === before.prompt, 'restored question prompt should match');
      assert(after.input, 'restored second question should render input');
      assertNoErrors(cdp, 'root quiz restore');
    });

    await test('Daily Mix restores after reload without bumping the attempt/seed', async () => {
      await resetRoot();
      await cdp.goto(`${root}/#/practice/daily`);
      await cdp.waitFor(`!!document.querySelector('.quiz-view .quiz-prompt')`, 'Daily Mix mounted');
      const before = await cdp.evaluate(`({ prompt: document.querySelector('.quiz-prompt').innerText, label: document.querySelector('.progress-label').innerText })`);
      await cdp.goto(`${root}/#/practice/daily`, { reload: true });
      await cdp.waitFor(`!!document.querySelector('.quiz-view .quiz-prompt')`, 'Daily Mix restored');
      const after = await cdp.evaluate(`({ prompt: document.querySelector('.quiz-prompt').innerText, label: document.querySelector('.progress-label').innerText })`);
      assert(after.label.includes('1 of 10'), `daily progress label: ${after.label}`);
      assert(after.prompt === before.prompt, 'Daily Mix prompt should be identical after reload');
      assertNoErrors(cdp, 'root daily restore');
    });

    await test('Exam Hall restores in-progress paper (index + answers) after reload', async () => {
      await resetRoot();
      const list = await (await fetch(`${root}/api/exams`)).json();
      assert(list.exams?.length > 0, 'expected exams');
      const examId = list.exams[0].id;
      const exam = await (await fetch(`${root}/api/exams/${encodeURIComponent(examId)}`)).json();
      assert(exam.questions?.length >= 2, 'exam needs >=2 questions');
      await cdp.goto(`${root}/#/exams/${encodeURIComponent(examId)}`);
      await cdp.waitFor(`!!document.querySelector('.exam-player-view .exam-question')`, 'exam player mounted');
      const firstChoice = await cdp.evaluate(`!!document.querySelector('.exam-choice')`);
      if (firstChoice) {
        await cdp.click('.exam-choice', 0);
      } else {
        await cdp.setValue('#exam-input', '1');
      }
      await cdp.click('#exam-next-ghost');
      await cdp.waitFor(`document.querySelector('.exam-q-number')?.innerText.includes('Question 2')`, 'moved to question 2');
      const before = await cdp.evaluate(`({ num: document.querySelector('.exam-q-number').innerText, touched: document.querySelectorAll('.exam-map-btn.is-touched').length })`);
      const saved = await cdp.evaluate(`localStorage.getItem('lattice.session.v1.exam.${examId}')`);
      assert(saved && saved.includes('"examId"'), 'exam snapshot should be stored');
      await cdp.goto(`${root}/#/exams/${encodeURIComponent(examId)}`, { reload: true });
      await cdp.waitFor(`!!document.querySelector('.exam-player-view .exam-q-number')`, 'exam restored');
      const after = await cdp.evaluate(`({ num: document.querySelector('.exam-q-number').innerText, touched: document.querySelectorAll('.exam-map-btn.is-touched').length })`);
      assert(after.num.includes('Question 2'), `restored index wrong: ${after.num}`);
      assert(after.touched >= 1, 'restored answer should remain marked touched on the map');
      await cdp.click('#exam-map [data-goto="0"]');
      await cdp.waitFor(`document.querySelector('.exam-q-number')?.innerText.includes('Question 1')`, 'back to question 1');
      const restored = await cdp.evaluate(`({ choiceSelected: !!document.querySelector('.exam-choice.is-selected'), inputValue: document.querySelector('#exam-input')?.value || null })`);
      assert(restored.choiceSelected || restored.inputValue === '1', `restored answer missing: ${JSON.stringify(restored)}`);
      assertNoErrors(cdp, 'root exam restore');
    });

    await test('Marathon Blitz restores in-progress run after reload', async () => {
      await resetRoot();
      await cdp.goto(`${root}/#/marathons`);
      await cdp.waitFor(`!!document.querySelector('.arena-hero')`, 'arena hub');
      await cdp.mouseClick('[data-start="gauss"]', 0);
      await cdp.waitFor(`!!document.querySelector('.blitz-run .blitz-card .task-instruction')`, 'blitz run started');
      const before = await cdp.evaluate(`({ prompt: document.querySelector('.blitz-card .task-instruction').innerText, hud: document.querySelector('.blitz-id h1')?.innerText || '' })`);
      const saved = await cdp.evaluate(`localStorage.getItem('lattice.session.v1.blitz')`);
      assert(saved && saved.includes('"sessionId"'), 'blitz snapshot should be stored');
      await cdp.goto(`${root}/#/marathons`, { reload: true });
      await cdp.waitFor(`!!document.querySelector('.blitz-run .blitz-card .task-instruction')`, 'blitz restored after reload');
      const after = await cdp.evaluate(`({ prompt: document.querySelector('.blitz-card .task-instruction').innerText, hud: document.querySelector('.blitz-id h1')?.innerText || '', hub: !!document.querySelector('.arena-hero') })`);
      assert(!after.hub, 'reload should resume the run instead of showing the hub');
      assert(after.prompt === before.prompt && after.hud === before.hud, `restored blitz mismatch: ${JSON.stringify({ before, after })}`);
      assertNoErrors(cdp, 'root blitz restore');
    });

    await test('JS labs generate unique SVG ids and valid url(#id) references', async () => {
      await resetRoot();
      for (const lab of ['linearalgebra', 'numbertheory']) {
        await cdp.goto(`${root}/#/labs/${lab}`);
        await cdp.waitFor(`!!document.querySelector('#${lab === 'linearalgebra' ? 'la-svg' : 'nt-clock'}')`, `${lab} lab mounted`);
        // Re-render once to ensure repeated render passes still use fresh ids.
        const svgSel = lab === 'linearalgebra' ? '#la-svg' : '#nt-clock';
        if (lab === 'linearalgebra') {
          const r = await cdp.evaluate(`(() => { const s = document.querySelector('#la-svg input[type=range]') || document.querySelector('input[type=range]'); if (s) { s.value = String(Number(s.value) + 0.1); s.dispatchEvent(new Event('input',{bubbles:true})); return true; } return false; })()`);
          void r;
          await sleep(80);
        }
        await checkSvgIds(cdp, `${lab} lab (${svgSel})`);
      }
      assertNoErrors(cdp, 'root labs');
    });

    // =====================================================================
    // Rust server: security headers, strict YAML API, symlink containment
    // =====================================================================
    log('\nRust server (YAML API + Dioxus/WASM dist)');

    await test('serves YAML API + dist with CSP (wasm), hardening headers and structured errors', async () => {
      const health = await fetch(`${rs}/api/health`);
      assert(health.status === 200, `health ${health.status}`);
      checkHeaders(health, '/api/health', { wasm: true });
      assert((health.headers.get('content-type') || '').includes('application/yaml'), 'health content type YAML');
      const h = await health.text();
      assert(h.includes('service: lattice-server'), 'health YAML body');

      const index = await fetch(`${rs}/`);
      assert(index.status === 200, `index ${index.status}`);
      checkHeaders(index, '/', { wasm: true });
      const html = await index.text();
      assert(html.includes('/boot.js') && !html.includes('<script type="module">'), 'dist index should use external boot.js for strict CSP');

      const missing = await fetch(`${rs}/no-such-file.js`);
      assert(missing.status === 404, `missing -> ${missing.status}`);
      checkHeaders(missing, '404', { wasm: true });
      assert((missing.headers.get('content-type') || '').includes('application/yaml'), 'static 404 should be structured YAML');
      const mb = await missing.text();
      assert(mb.includes('error:'), `structured YAML error expected: ${mb}`);

      const post = await fetch(`${rs}/`, { method: 'POST' });
      assert(post.status === 405, `POST / -> ${post.status}`);
      assert((post.headers.get('allow') || '').includes('GET'), '405 should include Allow');
    });

    await test('strict typed YAML extractor enforces content-type, unknown fields, bounds and body-size limits', async () => {
      const wrong = await fetch(`${rs}/api/quiz/generate`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{}' });
      assert(wrong.status === 415, `wrong content-type -> ${wrong.status}`);
      assert((await wrong.text()).includes('Content-Type must be application/yaml'), 'structured 415 YAML');

      const unknown = await fetch(`${rs}/api/quiz/generate`, { method: 'POST', headers: { 'Content-Type': 'application/yaml' }, body: 'topic: mixed\nbogus: 1\n' });
      assert(unknown.status === 400, `unknown field -> ${unknown.status}`);
      assert((await unknown.text()).includes('unknown field'), 'unknown field error');

      const bounds = await fetch(`${rs}/api/quiz/generate`, { method: 'POST', headers: { 'Content-Type': 'application/yaml' }, body: 'topic: mixed\ncount: 999\n' });
      assert(bounds.status === 400, `out-of-range count -> ${bounds.status}`);
      assert((await bounds.text()).includes('count must be 1..=40'), 'bounds error');

      const big = await fetch(`${rs}/api/quiz/generate`, { method: 'POST', headers: { 'Content-Type': 'application/yaml' }, body: `topic: mixed\nseed: ${'x'.repeat(70 * 1024)}\n` });
      assert(big.status === 413, `oversized YAML -> ${big.status}`);
      const bigBody = await big.text();
      assert(bigBody.includes('byte limit'), `413 error text: ${bigBody.slice(0, 100)}`);

      const empty = await fetch(`${rs}/api/quiz/generate`, { method: 'POST', headers: { 'Content-Type': 'application/yaml' }, body: '' });
      assert(empty.status === 400, `empty body -> ${empty.status}`);

      const ok = await fetch(`${rs}/api/quiz/generate`, { method: 'POST', headers: { 'Content-Type': 'application/yaml' }, body: 'topic: mixed\nlevel: 2\ncount: 5\nseed: e2e\n' });
      assert(ok.status === 200, `valid request -> ${ok.status}`);
      const okYaml = await ok.text();
      assert(okYaml.includes('ok: true') && okYaml.includes('tasks:'), 'valid YAML response');
    });

    await test('lattice-rs server static handler canonicalizes symlinks and blocks escapes', async () => {
      const linkName = 'e2e-escape-link.txt';
      const linkPath = path.join(DIST, linkName);
      let linked = false;
      try {
        try {
          fs.symlinkSync(path.join(REPO, 'README.md'), linkPath);
          linked = true;
        } catch { /* platform may forbid symlinks */ }
        if (linked) {
          const res = await fetch(`${rs}/${linkName}`);
          assert(res.status === 404, `symlink escape should be 404, got ${res.status}`);
        }
        const trav = await fetch(`${rs}/%2e%2e/Cargo.toml`);
        assert(trav.status === 404, `encoded traversal -> ${trav.status}`);
        const trav2 = await fetch(`${rs}/../lattice-rs/Cargo.toml`);
        assert(trav2.status === 404, `traversal -> ${trav2.status}`);
      } finally {
        if (linked) { try { fs.unlinkSync(linkPath); } catch { /* ignore */ } }
      }
    });

    // =====================================================================
    // Rust Dioxus/WASM app browser tests
    // =====================================================================
    async function resetRust() {
      await cdp.goto(`${rs}/?e2e=reset`);
      await cdp.waitFor(`!!document.querySelector('.shell')`, 'Rust shell');
      await cdp.evaluate('localStorage.clear()');
      cdp.takeErrors();
    }

    await test('Rust home boots under strict CSP with no browser errors', async () => {
      await resetRust();
      await cdp.waitFor(`document.querySelector('#view-root')?.innerText.length > 80`, 'Rust home content');
      const title = await cdp.evaluate('document.title');
      assert(/Dioxus/.test(title), `unexpected Rust title: ${title}`);
      const svg = await cdp.evaluate(`document.querySelectorAll('svg').length`);
      assert(svg > 0, 'expected SVG iconography on home');
      assertNoErrors(cdp, 'Rust home (CSP)');
    });

    await test('Rust animation, library and Studio SVGs have unique ids and valid url(#id) refs', async () => {
      await resetRust();
      await cdp.goto(`${rs}/#/library`);
      await cdp.waitFor(`document.querySelectorAll('.library-grid .recipe-card svg').length >= 5`, 'Rust library cards');
      const lib = await checkSvgIds(cdp, 'Rust library');
      assert(lib.svgCount >= 10, `expected many preview SVG ids, got ${lib.svgCount}`);

      await cdp.goto(`${rs}/#/calculus/derivatives`);
      await cdp.waitFor(`document.querySelectorAll('.anim-svg').length >= 2`, 'derivatives unit animations');
      const anim = await checkSvgIds(cdp, 'Rust derivatives animations');
      assert(anim.svgCount >= 2, 'expected ids from both animations');
      const patternOwners = await cdp.evaluate(`(() => {
        const svgs = [...document.querySelectorAll('.anim-svg')];
        return svgs.map(svg => {
          const pat = svg.querySelector('pattern[id]');
          const use = svg.querySelector('rect[fill^="url(#"]');
          return { id: pat?.id || null, ref: use?.getAttribute('fill') || null, ok: pat && use && use.getAttribute('fill') === 'url(#' + pat.id + ')' };
        });
      })()`);
      assert(patternOwners.length >= 2 && patternOwners.every((p) => p.ok), `each animation should reference its own pattern: ${JSON.stringify(patternOwners)}`);
      assert(new Set(patternOwners.map((p) => p.id)).size === patternOwners.length, 'animation pattern ids must be distinct');

      await cdp.goto(`${rs}/#/studio/orbit`);
      await cdp.waitFor(`!!document.querySelector('.studio-svg')`, 'Rust Studio SVG');
      await checkSvgIds(cdp, 'Rust Studio');
      assertNoErrors(cdp, 'Rust SVG ids');
    });

    await test('Rust calculus row action buttons receive real pointer events and route correctly (row-hit fix)', async () => {
      await resetRust();
      await cdp.goto(`${rs}/#/calculus`);
      await cdp.waitFor(`document.querySelectorAll('.calc-row').length >= 7`, 'calculus rows');
      const hitReport = await cdp.evaluate(`(() => {
        const rows = [...document.querySelectorAll('.calc-row')].slice(0, 7);
        return rows.map((row, ri) => {
          const buttons = [...row.querySelectorAll('.calc-row-actions .btn')];
          return { row: ri, title: row.querySelector('.calc-row-copy strong')?.innerText || '', buttons: buttons.map((b) => {
            const r = b.getBoundingClientRect();
            const cx = r.left + r.width / 2, cy = r.top + r.height / 2;
            const top = document.elementFromPoint(cx, cy);
            return { text: b.innerText.trim(), w: r.width, h: r.height, topIsButton: top === b || b.contains(top), topClass: top?.className || '', hit: top?.classList?.contains('row-hit') || false };
          }) };
        });
      })()`);
      for (const row of hitReport) {
        assert(row.buttons.length === 2, `row ${row.title} should expose Start/Open + Practice`);
        for (const b of row.buttons) {
          assert(b.w > 0 && b.h > 0, `row button has zero rect: ${JSON.stringify(b)}`);
          assert(b.topIsButton && !b.hit, `row "${row.title}" button "${b.text}" is intercepted by ${b.topClass || 'unknown'}`);
        }
      }
      // Real mouse click: Practice on row 0 -> /practice
      await cdp.mouseClick('.calc-row .calc-row-actions .btn-ghost', 0);
      await cdp.waitFor(`location.hash.endsWith('/practice')`, 'Practice button routes to unit practice');
      assert((await cdp.hash()).includes('#/calculus/'), `practice hash: ${await cdp.hash()}`);
      // Real mouse click: Start/Open on row 0 -> unit page
      await cdp.goto(`${rs}/#/calculus`);
      await cdp.waitFor(`document.querySelectorAll('.calc-row').length >= 7`, 'calculus rows again');
      await cdp.mouseClick('.calc-row .calc-row-actions .btn-primary', 0);
      await cdp.waitFor(`/^#\\/calculus\\/[^/]+$/.test(location.hash)`, 'Start button routes to unit lesson');
      const unitHash = await cdp.hash();
      assert(unitHash === '#/calculus/limits', `Start button hash mismatch: ${unitHash}`);
      // Row surface (row-hit overlay) still opens the unit.
      await cdp.goto(`${rs}/#/calculus`);
      await cdp.waitFor(`document.querySelectorAll('.calc-row').length >= 7`, 'calculus rows for row-hit');
      await cdp.mouseClick('.calc-row .calc-row-copy', 0);
      await cdp.waitFor(`location.hash === '#/calculus/limits'`, 'row-hit overlay opens the unit');
      assertNoErrors(cdp, 'Rust calculus rows');
    });

    await test('Rust Studio surfaces pure-Rust parser errors for invalid custom expressions', async () => {
      await resetRust();
      await cdp.goto(`${rs}/#/studio/orbit`);
      await cdp.waitFor(`!!document.querySelector('.studio-custom .seed-input')`, 'Rust Studio custom input');
      await cdp.setValue('.studio-custom .seed-input', 'y = sin(');
      await cdp.waitFor(`!!document.querySelector('.studio-error') && document.querySelector('.studio-error').innerText.trim().length > 0`, 'Rust Studio parse error');
      const errText = await cdp.evaluate(`document.querySelector('.studio-error').innerText.trim()`);
      assert(/error|unexpected|expected|sin/i.test(errText), `unexpected Studio error copy: ${errText}`);
      assert(await cdp.evaluate(`!!document.querySelector('.studio-svg')`), 'Studio SVG should still render preset curves');
      assert(await cdp.evaluate(`document.querySelector('.studio-custom .seed-input')?.getAttribute('aria-invalid') === 'true'`), 'custom input should be aria-invalid');
      await cdp.setValue('.studio-custom .seed-input', 'y = sin(x)');
      await cdp.waitFor(`!document.querySelector('.studio-error')`, 'Rust Studio error cleared');
      assertNoErrors(cdp, 'Rust Studio');
    });

    const rsSeed = await findRustNumericSeed(rs);

    await test('Rust Auto Quiz persists and restores in-progress session after reload', async () => {
      await resetRust();
      await cdp.goto(`${rs}/#/practice/quiz`);
      await cdp.waitFor(`!!document.querySelector('.builder-sheet')`, 'Rust quiz builder');
      await cdp.click('.options-summary');
      await cdp.waitFor(`!!document.querySelector('.options-grid .seed-input')`, 'Rust builder seed input');
      await cdp.setValue('.options-grid .seed-input', rsSeed);
      await cdp.click('.builder-head .btn-primary');
      await cdp.waitFor(`!!document.querySelector('.task-card .task-prompt')`, 'Rust quiz runner');
      await cdp.waitFor(`!!document.querySelector('.task-card .answer-input')`, 'numeric first task');
      assert((await cdp.evaluate(`document.querySelector('.progress-label').innerText`)).includes('1 of 10'), 'should start at 1 of 10');
      // Two misses -> worked answer; the dead “enter it above” flow must be gone and input locked.
      await cdp.setValue('.task-card .answer-input', '999991');
      await cdp.click('.task-card .check-btn');
      await cdp.waitFor(`!!document.querySelector('.feedback.is-hint:not(.is-solution)')`, 'Rust first-miss hint');
      await cdp.setValue('.task-card .answer-input', '999992');
      await cdp.click('.task-card .check-btn');
      await cdp.waitFor(`!!document.querySelector('.feedback.is-hint.is-solution')`, 'Rust worked answer');
      const body = await cdp.bodyText();
      assert(!body.includes('enter it above'), 'Rust worked-answer flow should not advertise “enter it above”');
      const locked = await cdp.evaluate(`({ inputDisabled: document.querySelector('.task-card .answer-input')?.disabled === true, checkGone: !document.querySelector('.task-card .check-btn'), next: !!document.querySelector('.reveal-actions .btn-primary') })`);
      assert(locked.inputDisabled && locked.checkGone && locked.next, `Rust revealed state should lock input: ${JSON.stringify(locked)}`);
      await cdp.mouseClick('.reveal-actions .btn-primary');
      await cdp.waitFor(`!!document.querySelector('.feedback.is-ok') && !!document.querySelector('.next-btn')`, 'Rust solution reviewed');
      await cdp.mouseClick('.next-btn');
      await cdp.waitFor(`document.querySelector('.progress-label')?.innerText.includes('2 of 10')`, 'Rust progress 2 of 10');
      const before = await cdp.evaluate(`({ prompt: document.querySelector('.task-prompt').innerText, label: document.querySelector('.progress-label').innerText })`);
      const saved = await cdp.evaluate(`localStorage.getItem('lattice.rs.session.quiz.v1')`);
      assert(saved && saved.includes('lattice.session') && saved.includes('progress'), 'Rust quiz snapshot should be in localStorage YAML');
      await cdp.goto(`${rs}/#/practice/quiz/play`, { reload: true });
      await cdp.waitFor(`!!document.querySelector('.task-card .task-prompt')`, 'Rust quiz restored after reload');
      const after = await cdp.evaluate(`({ prompt: document.querySelector('.task-prompt').innerText, label: document.querySelector('.progress-label').innerText, empty: document.body.innerText.includes('No active YAML session') })`);
      assert(!after.empty, 'restored quiz should not show empty-session state');
      assert(after.label.includes('2 of 10'), `restored Rust progress mismatch: ${after.label}`);
      assert(after.prompt === before.prompt, 'restored Rust prompt should match task 2');
      assertNoErrors(cdp, 'Rust quiz restore');
    });

    await test('Rust Exam Hall restores in-progress paper (index + selected answer) after reload', async () => {
      await resetRust();
      await cdp.goto(`${rs}/#/exams`);
      await cdp.waitFor(`!!document.querySelector('.exam-grid .exam-card a.btn-primary')`, 'Rust exam grid');
      await cdp.mouseClick('.exam-grid .exam-card a.btn-primary', 0);
      await cdp.waitFor(`!!document.querySelector('.exam-player-view .exam-question')`, 'Rust exam player');
      const first = await cdp.evaluate(`({ hasChoice: !!document.querySelector('.exam-player-view .choices .choice'), hasInput: !!document.querySelector('.exam-player-view .answer-input'), prompt: document.querySelector('.exam-question .card-kicker .topic-chip')?.innerText || '' })`);
      if (first.hasChoice) {
        await cdp.click('.exam-player-view .choices .choice', 0);
      } else {
        assert(first.hasInput, 'exam question should have choices or an input');
        await cdp.setValue('.exam-player-view .answer-input', '1');
      }
      await cdp.click('.exam-map button', 1);
      await cdp.waitFor(`document.querySelector('.exam-question .topic-chip')?.innerText.includes('QUESTION 2')`, 'Rust exam moved to question 2');
      const before = await cdp.evaluate(`({ kicker: document.querySelector('.exam-question .topic-chip').innerText, touched: document.querySelectorAll('.exam-map button.is-touched').length, url: location.href })`);
      const keys = await cdp.evaluate(`Object.keys(localStorage).filter(k => k.startsWith('lattice.rs.session.exam.v1.'))`);
      assert(keys.length >= 1, 'Rust exam snapshot should be stored');
      await sleep(120);
      await cdp.goto(before.url, { reload: true });
      await cdp.waitFor(`!!document.querySelector('.exam-player-view .exam-question')`, 'Rust exam restored');
      const after = await cdp.evaluate(`({ kicker: document.querySelector('.exam-question .topic-chip').innerText, touched: document.querySelectorAll('.exam-map button.is-touched').length })`);
      assert(after.kicker.includes('QUESTION 2'), `restored exam index wrong: ${after.kicker}`);
      assert(after.touched >= 1, 'restored exam answer should remain marked touched on the map');
      await cdp.click('.exam-map button', 0);
      await cdp.waitFor(`document.querySelector('.exam-question .topic-chip')?.innerText.includes('QUESTION 1')`, 'Rust exam back to question 1');
      const restored = await cdp.evaluate(`({ selected: !!document.querySelector('.exam-player-view .choices .choice.is-selected'), value: document.querySelector('.exam-player-view .answer-input')?.value || null })`);
      assert(restored.selected || restored.value === '1', `restored exam answer missing: ${JSON.stringify(restored)}`);
      assertNoErrors(cdp, 'Rust exam restore');
    });

    await test('Rust Blitz restores in-progress run after reload', async () => {
      await resetRust();
      await cdp.goto(`${rs}/#/marathons`);
      await cdp.waitFor(`!!document.querySelector('.arena-grid .arena-card .btn-mode')`, 'Rust arena hub');
      await cdp.mouseClick('.arena-grid .arena-card .btn-mode', 0);
      await cdp.waitFor(`!!document.querySelector('.blitz-run .blitz-card .task-prompt')`, 'Rust blitz started');
      const before = await cdp.evaluate(`({ prompt: document.querySelector('.blitz-card .task-prompt').innerText, url: location.href })`);
      const keys = await cdp.evaluate(`Object.keys(localStorage).filter(k => k.startsWith('lattice.rs.session.blitz.v1.'))`);
      assert(keys.length >= 1, 'Rust blitz snapshot should be stored');
      await sleep(120);
      await cdp.goto(before.url, { reload: true });
      await cdp.waitFor(`!!document.querySelector('.blitz-run .blitz-card .task-prompt')`, 'Rust blitz restored');
      const after = await cdp.evaluate(`({ prompt: document.querySelector('.blitz-card .task-prompt').innerText, hub: !!document.querySelector('.arena-hero') })`);
      assert(!after.hub, 'reload should resume the Rust blitz instead of showing the hub');
      assert(after.prompt === before.prompt, 'Rust blitz task should match after reload');
      assertNoErrors(cdp, 'Rust blitz restore');
    });

    await test('Rust Daily Mix restores deterministic session after reload', async () => {
      await resetRust();
      await cdp.goto(`${rs}/#/practice/daily`);
      await cdp.waitFor(`!!document.querySelector('.task-card .task-prompt')`, 'Rust Daily Mix');
      const before = await cdp.evaluate(`({ prompt: document.querySelector('.task-prompt').innerText, label: document.querySelector('.progress-label').innerText })`);
      await cdp.goto(`${rs}/#/practice/daily`, { reload: true });
      await cdp.waitFor(`!!document.querySelector('.task-card .task-prompt')`, 'Rust Daily Mix restored');
      const after = await cdp.evaluate(`({ prompt: document.querySelector('.task-prompt').innerText, label: document.querySelector('.progress-label').innerText })`);
      assert(after.label.includes('1 of 10'), `Rust daily progress label: ${after.label}`);
      assert(after.prompt === before.prompt, 'Rust Daily Mix prompt should match after reload');
      const saved = await cdp.evaluate(`localStorage.getItem('lattice.rs.session.daily.v1')`);
      assert(saved && saved.includes('lattice.session'), 'Rust daily snapshot should be stored');
      assertNoErrors(cdp, 'Rust daily restore');
    });

    assertNoErrors(cdp, 'end of suite');
  } finally {
    try { cdp.ws.close(); } catch { /* ignore */ }
  }
}

try {
  await run();
} catch (err) {
  failures += 1;
  console.error(`\nE2E run failed:\n${err?.stack || err}`);
} finally {
  for (const fn of cleanups.reverse()) {
    try { fn(); } catch { /* ignore */ }
  }
  try { fs.rmSync(TMP, { recursive: true, force: true }); } catch { /* ignore */ }
}

console.log(`\nE2E summary: ${passed} passed, ${failures} failed`);
process.exit(failures ? 1 : 0);
