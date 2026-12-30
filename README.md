# Lattice — pure Rust math studio + STEM simulations

A **Rust + Dioxus + YAML + WebAssembly** rebuild of Lattice, with no handwritten JavaScript application code, no Node/npm build, and no client-side runtime data fetch. Everything — math studio, adaptive quizzes, calculus course, labs, blitz arena, exams, guided paths, trainer challenges, Polymath STEM studio and 21 computational-physics simulations — is implemented in Rust and compiled to WebAssembly; content and configuration are canonical YAML embedded at compile time.

## Quick start

```bash
cd /opt/goinfre/julianal/math
cargo xtask build                    # wasm release + wasm-bindgen → dist/
cargo run -p lattice-server --locked # http://127.0.0.1:4180
```

Requirements: pinned Rust `1.100.1` (see `rust-toolchain.toml`), the `wasm32-unknown-unknown` target, and `wasm-bindgen-cli 0.2.130` matching `Cargo.lock`.

## Verify everything from the CLI

The browser is for people; exercises are verified headlessly and deterministically by Rust code:

```bash
cargo test --workspace --locked          # unit, integration, content & simulation tests
cargo run -p lattice-cli --locked -- verify --seeds 2
# or after building: ./target/debug/lattice verify -v
```

`lattice verify` audits every canonical YAML file and exercises:

- all **147 procedural quiz families** + **36 curated gems** across 12 topics, 3 levels and seeded runs (answers, mistakes, hints, worked solutions, grading);
- the **7-unit calculus course** (20-question practice, 24-question/40-minute tests, 32-question final), **18 deep lessons** and **36 inline checks**;
- **7 guided paths**, **7 interactive labs / 161 drills**, **56 exam questions**, **9 blitz modes** (generation, grading, sessions, summaries);
- **6 trainers** (interactive Forge / Systems / Matrix Forge / Number Line challenge banks + Mental/NT generators);
- **12 Studio recipes**, **14 animations**, **7 trainings metadata**, **9 playbooks**;
- **Polymath** (7 worlds, 14 lessons / 70 steps, 21 challenges, 14 checks, 14 numeric prompts, 4 paths, 20 Daily Sparks, 118 elements, 8 planets, 67 NOAA CO₂ years, dataset invariants, all scene/content wiring);
- all **21 STEM simulation models** from the KINETICA core (presets, actions, parameter extremes, fixed-step stability, finite telemetry, paint-list output, scene serialization).

Other CLI commands:

```bash
lattice list
lattice quiz generate --topic linearalgebra --count 5 --seed demo
lattice lab check linearalgebra la-det2d-1 5
lattice exam check linear-algebra-midterm la1 3
lattice blitz task gauss --level 2 --seed 7 --show-answer
lattice sim list
lattice sim run orrery --steps 240
lattice polymath audit
```

In-progress quiz, daily mix, exam and blitz sessions persist to versioned YAML snapshots in `localStorage` and restore after reload; progress uses versioned YAML save envelopes synced through the YAML API (`application/yaml`).

## Architecture

```text
math/
├── Cargo.toml                 workspace: engine · core · sim · cli · server · web · xtask
├── config/app.yaml            app, theme, routes, save & server config (YAML)
├── data/                      ALL canonical content (versioned YAML, embedded at compile time)
│   ├── tasks/                 curated gems, 57 procedural templates, trainer sets, scope
│   ├── courses/               7 calculus units + 18 deep lessons
│   ├── labs.yaml / lab_lessons.yaml / exams.yaml / marathons.yaml / playbooks.yaml
│   ├── presets.yaml / animations.yaml / paths.yaml / trainers.yaml
│   ├── trainer_challenges.yaml   Forge / Systems / Matrix / Number Line puzzle banks
│   └── polymath/              worlds, 14 lessons, paths, sparks, sources, 3 real datasets
├── schemas/ · api/            schema + openapi YAML assets
├── crates/
│   ├── engine/                shared Rust engines: blitz, exams, linalg, TeX/HTML renderer
│   ├── core/                  YAML loaders, quiz + native generators, labs, saves, expression/geometry
│   │                          engine, trainer challenge solvers, Polymath content/audit, math helpers
│   ├── sim/                   pure-Rust KINETICA core: 21 STEM models, fixed-step World runtime,
│   │                          catalog, paint-list/gfx, software 3D helpers
│   ├── cli/                   `lattice` headless verifier / exercise CLI + integration tests
│   ├── server/                axum YAML API + static host for dist/ + revisioned save sync
│   ├── web/                   Dioxus 0.6 WASM application (all views, SVG/Canvas drawn in Rust)
│   └── xtask/                 single build path: wasm → wasm-bindgen → dist/ (CSS bundle + fonts)
├── crates/web/assets/         CSS design system (tokens/components/app/views) bundled by xtask
├── assets/fonts/              self-hosted Fraunces · Manrope · JetBrains Mono
├── tests/                     Rust integration tests (no Node/browser runner required)
└── docs/                      ARCHITECTURE · API · COURSES · CREDITS
```

### Routes

`#/practice` (Home · Daily Mix · Auto Quiz · Guided Paths · 6 trainers) · `#/calculus` (units · deep lessons · tests · final) · `#/studio` (interactive Graph Studio) · `#/transform` (2D/3D Transform Lab) · `#/library` (recipes) · `#/marathons` (9 blitz modes) · `#/labs` (7 labs · 161 drills) · `#/exams` (7 papers) · `#/polymath` (STEM studio: explore/worlds/lessons/paths/atlas/notes) · `#/simulations` (21 live STEM simulations).

### Shared object contracts

Matrices are rendered as real bracket/grid value tables everywhere (`\begin{pmatrix}...\end{pmatrix}` and legacy `[[a,b],[c,d]]` notation both normalize to the same `.tex-matrix > .mat-bracket + .mat-grid > .mat-cell` DOM); editable matrices share one `.matrix-input` component (`Transform Lab`, `Matrix Forge`, `Linear Algebra Lab`, Blitz answer grids). Rust `tex_html` mirrors the legacy TeX-subset renderer and the CSS design tokens/components are a single source bundled into every page.

### Reuse & credits

See [`docs/CREDITS.md`](docs/CREDITS.md): KINETICA simulation core (MIT), MathViz 3D camera/matrix helpers (MIT), complex-systems-rs Dioxus/WASM/YAML framework patterns, plus the Polymath datasets (periodic table, NASA planets, NOAA CO₂). Reference folders `RE`, `CS`, `new` were not modified.

## YAML everywhere

All content and configuration is canonical YAML under `config/` and `data/`, validated at startup and by `lattice verify`. Saves are versioned YAML envelopes (`schema: lattice.save`, `version: 1`, `revision`, `updated_at`) persisted locally and synced to `saves/<profile>.yaml` through the strict `application/yaml` API. Request bodies require YAML content-type, reject unknown fields, and enforce size limits; responses carry CSP and hardening headers.
