# MathNX — unified Rust visual math + simulation workspace

**MathNX** is a single pure-Rust workspace for visual mathematics, STEM simulations, adaptive exercises and a headless verification/serving stack. The browser UI keeps the existing **MathNX** identity, routes and behavior; the workspace is organized into nine focused crates with strict dependency boundaries, exact pinned web/math dependencies and one `cargo xtask` build/release path.

Everything — math studio, adaptive quizzes, calculus course, labs, blitz arena, exams, guided paths, trainer challenges, Polymath STEM studio, 18 KINETICA computational-physics simulations, two MathViz world simulations (MathNX Explorer, Prisoner's Kaleidoscope) and every MathViz mathematical kernel — compiles to native Rust and WebAssembly (Dioxus 0.6 web). There is no handwritten JavaScript application code, no Node/npm build and no runtime data fetch; canonical YAML under `config/` and `data/` is embedded at compile time.

## Quick start

```bash
cd /opt/goinfre/julianal/math
cargo xtask check-bindgen                      # validates wasm-bindgen-cli == Cargo.lock (0.2.130)
cargo xtask build                              # wasm release -> wasm-bindgen --target web --no-typescript -> dist/ + assets
cargo run -p mathnx-native --bin mathnx-server --locked   # http://127.0.0.1:4180 (serves dist/)
cargo run -p mathnx-desktop --locked                       # native EGUI desktop app (vendored vendor/egui)
```

Requirements: pinned Rust `1.100.1` (`rust-toolchain.toml`), the `wasm32-unknown-unknown` target, and a `wasm-bindgen` CLI matching `Cargo.lock` (`0.2.130`; set `WASM_BINDGEN=/path/to/wasm-bindgen` if it is not on `PATH`).

### xtask commands (the only build path)

| Command | Purpose |
|---|---|
| `cargo xtask build` | Release WASM build of `mathnx-app` (`mathnx-web` bin) → `wasm-bindgen --target web --no-typescript` → `dist/`; bundles CSS from `assets/css` (single source) and fonts from `assets/fonts`; writes `index.html` + `boot.js`; verifies required dist artifacts |
| `cargo xtask test` | `cargo test --workspace --locked` plus `mathnx verify --seeds 2` headless verification |
| `cargo xtask check-bindgen` | Reads `wasm-bindgen` from `Cargo.lock` and verifies the CLI version matches exactly |
| `cargo xtask native` | Builds `mathnx-native` (CLI + server + `libmathnx_native.so` cdylib) and runs the C ABI integration tests |
| `cargo xtask desktop` | Builds the release EGUI desktop app (`mathnx-desktop`) into `dist/desktop/` and runs its headless all-model selftest |
| `cargo xtask check-boundaries` | Enforces web-stack isolation for pure crates, exact workspace pins, single asset source and no shell build scripts |
| `cargo xtask wasm-size` | Enforces the `dist/mathnx-web_bg.wasm` budget (≤ 9,000,000 bytes) |
| `cargo xtask doctor` | Prints workspace info and runs `check-bindgen` |

No shell build scripts exist in the repository; `.cargo/config.toml` aliases `xtask` to the Rust xtask binary.

## Workspace crates

| Crate | Dir | Dependencies | Responsibility |
|---|---|---|---|
| **`mathnx-math`** | `crates/math` | serde, serde_yaml_ng, rustfft, frfft1d, num-* | Pure math kernels: MathViz core (`fft`, `signal`, `gaussian`, `matrix`, `ellipse`, `sieve`, `astronomy`, `float_exposed`, `mind`/PCA, `lattices`, `prisoners`, YAML `config`) + exact/numeric `linalg` + deterministic `rng`. All existing MathViz unit tests live here. |
| **`mathnx-gfx`** | `crates/gfx` | none | Paint-list primitives (`Col`, `Painter`, glyph metrics, R8/RGBA8 field constants) — zero-dependency wire format. |
| **`mathnx-sim`** | `crates/sim` | `mathnx-gfx`, `mathnx-viz`, `mathnx-math`, serde, serde_json | The 18 KINETICA computational-physics models plus two MathViz world simulations (MathNX Explorer, Prisoner's Kaleidoscope), catalog metadata (params/presets/actions), `Input`, scope painter. Pure simulation logic. |
| **`mathnx-viz`** | `crates/viz` | `mathnx-gfx` | Visualization kernels: MathViz 3D camera/projection (`gfx3d`), KINETICA software 3D camera/raycast/lighting (`engine3d`), TeX-subset Unicode/HTML renderers (`tex`, `tex_html`). |
| **`mathnx-scene`** | `crates/scene` | serde, serde_yaml_ng | Versioned YAML save/outbox scene envelopes (`SaveFile`, `OutboxFile`, `SaveData`, profile/streak/course/blitz/exam state). |
| **`mathnx-runtime`** | `crates/runtime` | `mathnx-sim`, `mathnx-gfx`, serde, serde_json | Deterministic fixed-step `World` runtime: accumulator loop, pause/time-scale/tick-rate, input, telemetry, paint-list buffers, scene JSON. Pure Rust. |
| **`mathnx-content`** | `crates/content` | `mathnx-math`, `mathnx-viz`, `mathnx-scene`, serde, YAML/JSON | Canonical YAML loaders, quiz/native generators, labs, trainer challenges, expression engine, Polymath, legacy migration, save re-export, plus shared `blitz` and `exams` engines. |
| **`mathnx-app`** | `crates/app` | `mathnx-content`, `mathnx-runtime`, `mathnx-sim`, `mathnx-gfx`, Dioxus 0.6.3, wasm-bindgen/web-sys/js-sys/gloo (pinned) | Dioxus 0.6 WASM application (`mathnx-web` binary): all views, interactive labs, trainers, Studio, Transform Lab, Polymath, STEM simulation stage, YAML save modal/sync; pure-Rust Canvas/SVG drawing via `web-sys`. |
| **`mathnx-native`** | `crates/native` | `mathnx-content`, `mathnx-runtime`, `mathnx-sim`, axum, tokio, YAML/JSON | Native binaries `mathnx` (headless verifier/exercise/sim CLI) and `mathnx-server` (axum YAML API + static `dist/` host + revisioned saves), plus C ABI (`mathnx_*`) with host ABI tests. |
| **`mathnx-desktop`** | `crates/desktop` | `mathnx-runtime`, `mathnx-sim`, `mathnx-gfx`, `mathnx-math`, egui + eframe (vendored under `vendor/egui`), serde_yaml_ng | Native cross-platform (Linux/Windows/macOS) EGUI visual app mirroring the browser simulation suite: gallery, live paint-list canvas, transport, presets, actions, parameters, telemetry, scope, drag/drop, YAML scene editor and backend status audit. |
| `xtask` | `xtask` | serde_json | Single Rust build/release/CI entry point. |

### Dependency boundaries

- **Pure crates:** `mathnx-math`, `mathnx-gfx`, `mathnx-sim`, `mathnx-viz`, `mathnx-scene`, `mathnx-content`, `mathnx-native` must never depend (transitively, normal/build edges) on `wasm-bindgen`, `web-sys`, `js-sys`, `dioxus`, `gloo-net`, `gloo-timers` or their prefixed companions. `mathnx-native` also never depends on `mathnx-app`.
- **Web-capable crates:** only `mathnx-runtime` (permitted runtime glue) and `mathnx-app` (Dioxus UI) may depend on the web stack. In this bootstrap `mathnx-runtime` is intentionally still pure, so the browser stack is confined to `mathnx-app`.
- **Exact workspace pins:** `wasm-bindgen = "=0.2.130"`, `wasm-bindgen-futures = "=0.4.80"`, `web-sys = "=0.3.107"`, `js-sys = "=0.3.107"`, `dioxus = "=0.6.3"`, `rustfft = "=6.4.1"`, `frfft1d = "=0.4.0"`, `num-bigint = "=0.4.8"`, `num-integer = "=0.1.47"`, `num-traits = "=0.2.19"`, `serde_yaml_ng = "=0.10.0"`, plus pinned server deps (`axum`, `tokio`, `mime_guess`). `cargo xtask check-boundaries` and `cargo xtask check-bindgen` verify the manifest, resolution and CLI.
- **Single source assets:** CSS lives once in `assets/css/` and fonts once in `assets/fonts/`; `dist/` (generated, gitignored) is the only copy consumed by the server. There is no `crates/app/assets` duplicate.

## Verify everything from the CLI

The browser is for people; every exercise and simulation is verified headlessly and deterministically by Rust:

```bash
cargo xtask test                                  # workspace tests + mathnx verify --seeds 2
cargo test --workspace --locked                   # unit, integration, content, math, ABI & simulation tests
cargo run -p mathnx-native --bin mathnx --locked -- verify --seeds 2
```

`mathnx verify` audits every canonical YAML file and exercises:

- all **147 procedural quiz families** + **36 curated gems** across 12 topics, 3 levels and seeded runs;
- the **7-unit calculus course**, **18 deep lessons** and **36 inline checks**;
- **7 guided paths**, **7 interactive labs / 161 drills**, **56 exam questions**, **9 blitz modes**, **6 trainer** challenge banks;
- **12 Studio recipes**, **14 animations**, **7 trainings**, **9 playbooks**;
- **Polymath** (7 worlds, 14 lessons / 70 steps, 21 challenges, datasets, elements, planets, NOAA CO₂, scenes/content wiring);
- all **18 KINETICA STEM simulation models** plus the **2 MathViz world simulations** — MathNX Explorer and Prisoner's Kaleidoscope (presets, actions, parameter extremes, fixed-step stability, finite telemetry, paint-list output, scene serialization).

Other CLI commands (`-p mathnx-native --bin mathnx --locked --`):

```bash
mathnx list
mathnx quiz generate --topic linearalgebra --count 5 --seed demo
mathnx lab check linearalgebra la-det2d-1 5
mathnx exam check linear-algebra-midterm la1 3
mathnx blitz task gauss --level 2 --seed 7 --show-answer
mathnx sim list
mathnx sim run orrery --steps 240
mathnx polymath audit
```

In-progress quiz, daily mix, exam and blitz sessions persist to versioned YAML snapshots in `localStorage` and restore after reload; progress uses versioned YAML save envelopes synced through the YAML API (`application/yaml`).

## Repository layout

```text
math/
├── Cargo.toml                 MathNX workspace: 9 crates + xtask
├── config/app.yaml            app, theme, routes, save & server config (YAML)
├── data/                      canonical content (versioned YAML, embedded at compile time)
├── schemas/ · api/            schema + openapi YAML assets
├── assets/
│   ├── css/                   single source design system (tokens → components → app → views)
│   └── fonts/                 self-hosted Fraunces · Manrope · JetBrains Mono
├── crates/
│   ├── math/                  mathnx-math + MathViz YAML configs
│   ├── gfx/                   mathnx-gfx
│   ├── sim/                   mathnx-sim (18 KINETICA + 2 MathViz world models)
│   ├── viz/                   mathnx-viz
│   ├── scene/                 mathnx-scene
│   ├── runtime/               mathnx-runtime
│   ├── content/               mathnx-content
│   ├── app/                   mathnx-app (Dioxus UI, binary mathnx-web)
│   ├── native/                mathnx-native (mathnx, mathnx-server, C ABI)
│   └── desktop/               mathnx-desktop (native EGUI visual app)
├── xtask/                     single build/release entry point
├── dist/                      generated servable output (gitignored)
├── docs/                      ARCHITECTURE · API · COURSES · CREDITS · LIBRARY
└── .github/workflows/ci.yml   CI: fmt, clippy, boundaries, tests, wasm build/size, native ABI
```

### Routes (unchanged)

`#/practice` · `#/calculus` · `#/studio` · `#/transform` · `#/library` · `#/marathons` · `#/labs` · `#/exams` · `#/polymath` · `#/simulations` (20 live simulations: 18 KINETICA models + 2 MathViz world simulations).

### Reuse & credits

See [`docs/CREDITS.md`](docs/CREDITS.md): KINETICA simulation models/paint list/runtime (MIT) in `mathnx-sim`/`mathnx-gfx`/`mathnx-viz`/`mathnx-runtime`; MathViz math kernels, lattices and prisoner's-dilemma cores + tests (MIT / ISC / CC BY 4.0) in `mathnx-math`, plus two world simulations in `mathnx-sim`, 3D camera helpers in `mathnx-viz` and config YAMLs in `crates/math/config`; complex-systems-rs Dioxus/WASM/YAML framework patterns; Polymath real datasets. Reference folders were used as read-only sources.

Shared pure-Rust library module APIs, examples and recorded micro-benchmark numbers are documented in [`docs/LIBRARY.md`](docs/LIBRARY.md). Native desktop app build, release artifacts (`dist/desktop/mathnx-desktop` and `.exe`) and feature parity are documented in [`docs/DESKTOP.md`](docs/DESKTOP.md).

### World & lattice simulations (`mathnx-sim` + `mathnx-math`)

The unified STEM stage also hosts the three RE/MathViz simulations, implementing the
same `Sim` contract as the KINETICA models (catalog params, presets, actions,
telemetry, scope history, paint-list rendering, headless verification):

- **MathNX Explorer** (`lattice_explorer`): square `2M+1`, simple and hexagonal
  `1 + 3N(N+1)` lattices with periodic/Dirichlet boundaries, n4/n8 neighbourhoods,
  scaling, cell polygons, nearest neighbours, periodic ghost edges, deterministic
  interior points, node hover/pin inspection and live degree statistics.
- **The Prisoner's Kaleidoscope** (`prisoners_kaleidoscope`): exact synchronous
  imitation rule with 0.001 jitter, reference `square(100)` (40,401 agents) and
  `hex(50)` (7,651 agents) lattices, T/R/S/P sliders, transition colours,
  random/defector-seed starts, pause/step/reseed actions, hover/pin inspector and
  an RGBA field rasteriser (precomputed Voronoi cell lookup for the hex lattice).

## YAML everywhere

All content and configuration is canonical YAML under `config/` and `data/`, validated at startup and by `mathnx verify`. MathViz defaults/configs are canonical YAML under `crates/math/config/`. Saves are versioned YAML envelopes (`schema: mathnx.save`, `version: 1`, `revision`, `updated_at`) persisted locally and synced to `saves/<profile>.yaml` through the strict `application/yaml` API. Request bodies require YAML content-type, reject unknown fields, and enforce size limits; responses carry CSP and hardening headers.
