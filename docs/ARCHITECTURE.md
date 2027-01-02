# Architecture — MathNX

MathNX is the unified Rust workspace behind the MathNX visual-math UI and the KINETICA simulation suite. Pure crates never depend on `web-sys`, `wasm-bindgen` or Dioxus; only the web layer (`mathnx-app`, and optionally `mathnx-runtime` runtime glue) may.

## Workspace

| Crate | Dir | Responsibility |
| --- | --- | --- |
| `mathnx-math` | `crates/math` | Pure math kernels: MathViz core (`fft`, `signal`, `gaussian`, `matrix`, `ellipse`, `sieve`, `astronomy`, `float_exposed`, `mind` PCA, `lattices`, `prisoners`, YAML `config`) + exact/numeric `linalg` + deterministic `rng`. Owns all MathViz unit tests and `crates/math/config/*.yaml`. |
| `mathnx-gfx` | `crates/gfx` | KINETICA packed paint-list primitives (`Painter`, `Col`, field formats, font metrics). Zero dependencies. |
| `mathnx-viz` | `crates/viz` | Visualization helpers: `gfx3d` (MathViz camera/projection), `engine3d` (KINETICA software 3D camera/lighting), `tex`/`tex_html` (TeX-subset plain/HTML renderers). |
| `mathnx-sim` | `crates/sim` | 20-model STEM simulation core: 18 KINETICA physics/emergent models plus MathNX Explorer and Prisoner's Kaleidoscope (`models/`), metadata `catalog`, `Input`, scope painter. |
| `mathnx-scene` | `crates/scene` | Versioned YAML save/outbox envelopes (`SaveFile`, `OutboxFile`, `SaveData`, profiles, progress, streaks, blitz/exam state). |
| `mathnx-runtime` | `crates/runtime` | Deterministic fixed-step `World` runtime: accumulator, pause/time-scale/tick-rate, input, scope history, paint-list buffers, scene JSON, telemetry. |
| `mathnx-content` | `crates/content` | Compile-time embedded YAML loaders/schema, task model & quiz/template/native generators, labs, trainer challenges, expression engine, Polymath audit/data, legacy migration, shared `blitz`/`exams` engines. Re-exports `mathnx_math::{linalg,rng}`, `mathnx_viz::{gfx3d,tex,tex_html}`, `mathnx_scene::save` so content module paths stay stable. |
| `mathnx-app` | `crates/app` | Dioxus 0.6 WASM application (`mathnx-web` bin): all views, labs, trainers, Studio, Transform Lab, Polymath, simulation stage, YAML save modal/sync. Pure-Rust Canvas/SVG via `web-sys`. |
| `mathnx-native` | `crates/native` | `mathnx` headless CLI/verifier, `mathnx-server` axum YAML API + static `dist/` host + revisioned saves, and the `mathnx_*` C ABI (cdylib) with host ABI tests. |
| `mathnx-desktop` | `crates/desktop` | Cross-platform native EGUI desktop visual app over `mathnx-runtime`; uses the vendored `vendor/egui` workspace via local path dependencies and shares the same pure-Rust backend as the browser app/server/CLI. |
| `xtask` | `xtask` | Single build/release path: `build`, `test`, `native`, `check-bindgen`, `check-boundaries`, `wasm-size`, `doctor`. |

## Dependency DAG

```
mathnx-math ──┬───────────────────┐
mathnx-gfx ──┼─► mathnx-viz ─┐   │
            └─► mathnx-sim ──┴───┴─► mathnx-runtime ─┐
mathnx-scene ────────────────────────────────────┼─► mathnx-content ─► mathnx-app (web)
                                                └─────────────────► mathnx-native (native CLI/server/cdylib)
```

`mathnx-runtime` is intentionally pure in this bootstrap; only `mathnx-app` currently links the browser stack. `cargo xtask check-boundaries` enforces this by traversing the resolved Cargo metadata graph for normal/build dependencies and checking exact workspace pins.

## Data flow

```text
config/*.yaml · data/**/*.yaml          crates/math/config/*.yaml
        │ include_str! (compile time)           │
        ▼                                       ▼
mathnx-content loaders ──► quiz / labs / exams / Polymath / trainers
        │                         ├─► mathnx-native server YAML API
        │                         ├─► mathnx-native `mathnx verify` + tests
        ▼                         ▼
mathnx-app Dioxus/WASM UI ◄── localStorage YAML saves ──► /api/save YAML sync
mathnx-sim models ─► mathnx-runtime World ─► mathnx-gfx paint list ─► Rust Canvas2D renderer
mathnx-math kernels ─► pure numeric library exercised by `cargo test -p mathnx-math`
```

## Build & assets

- `cargo xtask build`: `cargo build -p mathnx-app --bin mathnx-web --target wasm32-unknown-unknown --release --locked` → `wasm-bindgen --target web --no-typescript --out-name mathnx-web` → `dist/`; bundles CSS from `assets/css/` in `tokens → components → app → views` order; copies `assets/fonts/`; writes `dist/index.html` and `dist/boot.js`.
- Source assets live only under `assets/css/` and `assets/fonts/`; `dist/` is generated and gitignored.
- `cargo xtask check-bindgen` validates the CLI version against `wasm-bindgen` in `Cargo.lock` (`0.2.130`).
- `cargo xtask wasm-size` enforces `dist/mathnx-web_bg.wasm ≤ 9,000,000` bytes.

## Automated verification

1. `cargo fmt --all -- --check`
2. `cargo xtask check-boundaries` (web isolation, layer edges, exact pins, single asset source, no shell build scripts)
3. `cargo clippy --workspace --all-targets --locked -- -D warnings`
4. `cargo test --workspace --locked` — content, MathViz math kernel tests, KINETICA model/runtime/legacy tests, app test, native CLI/server/ABI tests, xtask tests.
5. `cargo xtask test` — workspace tests + `mathnx verify --seeds 2` (46k+ checks across quizzes, courses, labs, exams, blitz, trainers, Polymath and all 20 simulations).
6. `cargo xtask build` + `cargo xtask wasm-size` + dist artifact checks.
7. `cargo xtask native` — CLI/server/cdylib build + `tests/abi.rs`.

## Persistence

| Storage | Writer | Shape |
| --- | --- | --- |
| `mathnx.rs.save.v1.<profile>` | app `state`/`persist` | YAML `mathnx.save` envelope (`revision`, `updated_at`, `save`) |
| `mathnx.rs.outbox.v1.<profile>` | app `state` | YAML `mathnx.outbox` pending revision queue |
| `mathnx.rs.session.*.v1` | app `persist` | YAML snapshots for in-progress quizzes, Daily Mix, exams, blitz runs |
| `saves/<profile>.yaml` | native server `save` | same versioned YAML envelope, atomic writes, 409 conflict merge |
| legacy JS keys | `mathnx-content::legacy` | one-time defensive migration into the versioned save |

## Reuse

See `docs/CREDITS.md`. KINETICA (`/opt/goinfre/julianal/new`, MIT) → `mathnx-sim`, `mathnx-gfx`, `mathnx-viz::engine3d`, `mathnx-runtime`, runtime tests. MathViz (`/opt/goinfre/julianal/RE/mathviz`, MIT) → `mathnx-math` modules + tests + configs and `mathnx-viz::gfx3d`; `lattices` (ISC) and Prisoner's Kaleidoscope (CC BY 4.0) → `mathnx-math::{lattices,prisoners}` and `mathnx-sim` models `lattice_explorer`, `prisoners_kaleidoscope`. complex-systems-rs patterns inform the Dioxus/YAML/Canvas structure. Reference folders are read-only and untouched.
