/** Tiny fetch wrapper for the Rust backend (Marathons + Exam Hall). */

export class ApiUnavailableError extends Error {
  constructor(message = 'The Rust backend is not reachable.') {
    super(message);
    this.name = 'ApiUnavailableError';
  }
}

async function parseResponse(res) {
  const text = await res.text();
  let data = null;
  try { data = text ? JSON.parse(text) : null; } catch { /* not JSON */ }
  if (!res.ok) {
    const msg = data?.error || data?.message || `Request failed (${res.status})`;
    const err = new Error(msg);
    err.status = res.status;
    throw err;
  }
  return data;
}

export async function apiGet(path) {
  let res;
  try {
    res = await fetch(path, { headers: { Accept: 'application/json' }, cache: 'no-store' });
  } catch {
    throw new ApiUnavailableError();
  }
  return parseResponse(res);
}

export async function apiPost(path, body) {
  let res;
  try {
    res = await fetch(path, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
      body: JSON.stringify(body ?? {}),
    });
  } catch {
    throw new ApiUnavailableError();
  }
  return parseResponse(res);
}

export function backendHintHTML() {
  return `
    <div class="backend-offline">
      <div class="eyebrow">RUST BACKEND OFFLINE</div>
      <h2>The arena needs the Rust API.</h2>
      <p>Marathons and the Exam Hall are generated and graded by the bundled Rust server. Start it from the project folder:</p>
      <pre><code>cargo run --manifest-path server/Cargo.toml --release</code></pre>
      <p>Then reload this page. The server hosts both the API and these static files on <code>http://127.0.0.1:4173</code>.</p>
    </div>
  `;
}
