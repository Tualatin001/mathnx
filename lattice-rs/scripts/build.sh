#!/usr/bin/env bash
# Build the Dioxus/WASM frontend + glue + static assets into lattice-rs/dist.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
echo "[1/4] cargo build lattice-web → wasm32-unknown-unknown"
cargo build -p lattice-web --bin lattice-web --target wasm32-unknown-unknown --release --offline

echo "[2/4] locate wasm-bindgen (0.2.130)"
WB="${WASM_BINDGEN:-}"
if [ -z "$WB" ]; then
  if command -v wasm-bindgen >/dev/null 2>&1; then WB="$(command -v wasm-bindgen)";
  elif [ -x "$HOME/.cargo/bin/wasm-bindgen" ]; then WB="$HOME/.cargo/bin/wasm-bindgen";
  elif [ -x "/tmp/opencode/bin/wasm-bindgen" ]; then WB="/tmp/opencode/bin/wasm-bindgen";
  else
    echo "wasm-bindgen not found. Install wasm-bindgen-cli 0.2.130 or set WASM_BINDGEN=/path/to/wasm-bindgen" >&2
    exit 1
  fi
fi
echo "  using $WB ($($WB --version))"

echo "[3/4] wasm-bindgen → dist/"
rm -rf dist && mkdir -p dist/fonts
"$WB" --target web --out-dir dist target/wasm32-unknown-unknown/release/lattice-web.wasm >/dev/null

echo "[4/4] copy assets + index.html"
cp crates/web/assets/app.css dist/app.css
cp assets/fonts/* dist/fonts/
cat > dist/index.html <<'HTML'
<!doctype html>
<html lang="en" data-theme="paper">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="color-scheme" content="light dark">
  <title>Lattice · Rust + Dioxus</title>
  <link rel="stylesheet" href="/app.css">
</head>
<body>
  <div id="main"></div>
  <noscript>Lattice needs JavaScript/WASM enabled for the Dioxus interface.</noscript>
  <script type="module">
    import init from '/lattice-web.js';
    init().catch((err) => {
      console.error(err);
      document.getElementById('main').textContent = 'Failed to load WASM: ' + err;
    });
  </script>
</body>
</html>
HTML
echo "built: $ROOT/dist"
