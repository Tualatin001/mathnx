# Architecture — Lattice (pure Rust + Dioxus + YAML + WASM)

## Workspace

| Crate | Responsibility |
| --- | --- |
| `lattice-engine` | Shared pure-Rust kernels: adaptive blitz engine (`blitz`), exam bank grading/reports (`exams`), exact/numeric linear algebra (`linalg`), TeX-subset plain/HTML renderers (`tex`, `tex_html`). Consumed by server, CLI, web, tests. |
| `lattice-core` | Compile-time embedded YAML (`data.rs`, `schema.rs`), task model & YAML template expansion (`model.rs`, `quiz.rs`), native procedural generators (`quiz_native.rs`), lab banks (`labs.rs`, `lab_math.rs`), trainer challenge banks/solvers (`trainer_challenges.rs`), expression/geometry scene engine (`expr.rs`, `gfx3d.rs`), save/merge/outbox model (`save.rs`), legacy save migration (`legacy.rs`), Polymath content/audit (`polymath.rs`). |
| `lattice-sim` | KINETICA-derived pure-Rust STEM simulation core: 21 models (`models/`), catalog/params/presets/actions (`catalog.rs`), packed paint-list writer (`gfx.rs`), software 3D helpers (`engine3d.rs`), deterministic fixed-step `World` runtime (`runtime.rs`). |
| `lattice-cli` | `lattice` binary: `verify` automated exercise/simulation verifier, quiz/exam/lab/blitz/sim/polymath commands, inventory. Integration tests drive the binary headlessly. |
| `lattice-server` | axum server: strict YAML extractors for quiz/exam/blitz/save APIs, versioned YAML save persistence with optimistic revisions/conflicts, static host for built `dist/` with CSP/hardening headers and canonicalized path containment. |
| `lattice-web` | Dioxus 0.6 WASM application; all views, interactive labs, trainers, Studio, Transform Lab, Polymath studio and STEM simulation stage. SVG/Canvas graphs are drawn through Rust `web-sys`; no handwritten JS application modules. |
| `xtask` | Single build entry: `cargo build` wasm release, `wasm-bindgen`, CSS bundle (`tokens → components → app → views`), fonts, generated `index.html` + wasm loader. |

## Data flow

```text
config/*.yaml · data/**/*.yaml
        │ include_str! (compile time, schema/version checked)
        ▼
lattice-core loaders ──► quiz generators / labs / exams / Polymath / trainer challenges
        │                         │
        │                         ├─► lattice-server YAML API (quiz/exams/blitz/save)
        │                         ├─► lattice-cli `verify` + tests (every exercise)
        ▼                         ▼
lattice-web Dioxus/WASM UI ◄── localStorage versioned YAML saves ──► /api/save YAML sync
lattice-sim World ──► paint list ──► Rust Canvas2D paint renderer (#/simulations)
```

## Automated verification (CLI-first)

`lattice verify` is the single comprehensive gate for every exercise. It runs natively in Rust, deterministically seeded, without a browser or Node:

1. Canonical YAML parse + schema/version headers (all files under `config/`, `data/`, `api/`, `schemas/`).
2. Quiz templates (57) + native generators (all 147 procedural families) + 36 curated tasks, generated and graded across levels/seeds, including mistake-specific diagnoses.
3. Courses: unit practice (20), tests (24), final (32), deep lessons + 2 inline checks each, path references.
4. Labs: 7 labs / 161 drills, correct/incorrect answer grading, lessons/formulas/facts.
5. Exam Hall: 7 papers / 56 questions, check API + perfect-score report.
6. Blitz: 9 modes × levels × seeds task previews and full start/answer/finish sessions.
7. Trainers: interactive challenge banks validated and solved by reference solvers; metadata/animation/playbook wiring.
8. Studio: every YAML recipe parses and builds finite drawables.
9. Polymath: `polymath::audit` plus every challenge/choice/numeric check, sparks and dataset invariants (Kepler, NOAA regression, periodic trend).
10. STEM sims: all 21 KINETICA models created, every preset/action/parameter extreme exercised, fixed steps run, telemetry finite, paint list non-empty, scene JSON and reset verified.

`cargo test --workspace` runs the same verification plus engine/core/sim/server/axis unit tests and CLI integration tests.

## Persistence

| Storage | Writer | Shape |
| --- | --- | --- |
| `lattice.rs.save.v1.<profile>` | web `state`/`persist` | YAML `lattice.save` envelope (`revision`, `updated_at`, `save`) |
| `lattice.rs.outbox.v1.<profile>` | web `state` | YAML `lattice.outbox` pending revisions queue |
| `lattice.rs.session.*.v1` | web `persist` | YAML snapshots for in-progress quizzes, Daily Mix, exams, blitz runs |
| `saves/<profile>.yaml` | server `save` | same versioned YAML envelope, atomic writes, 409 conflict merge |
| legacy JS keys | `core::legacy` | one-time defensive migration into the versioned save |

## Reuse

See `docs/CREDITS.md`: KINETICA core in `crates/sim`, MathViz 3D camera/matrix helpers in `crates/core`, complex-systems-rs Dioxus/YAML/Canvas patterns, Polymath real datasets. No code in `RE`, `CS`, `new` is modified.
