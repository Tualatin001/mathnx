# Lattice — pure Rust + Dioxus edition

Reconstruction of the full Lattice functional surface in **Rust only**:
Dioxus 0.6 (WASM) frontend · axum server · YAML for configs, saves, tasks, courses, labs, exams, requests, API & communication.  
No handwritten JavaScript; no JS/CSS/JSON runtime imports from the main app. Canonical content lives in versioned YAML (`schemas/`, `data/`), shared engines live in `crates/engine`, and the legacy zero-build JS app is drift-checked + explicitly scoped rather than silently duplicated.

```
lattice-rs/
├── config/app.yaml              app · theme · routes · server · save config
├── data/
│   ├── config/topics.yaml       12 topics + canonical counts
│   ├── tasks/curated.yaml       36 curated gems (full hints/diagnosis)
│   ├── tasks/templates.yaml     57 procedural YAML templates (variables → expressions → task)
│   ├── tasks/trainer_sets.yaml  16 hand-authored trainer tasks (forge/systems/matrix/numberline)
│   ├── tasks/scope.yaml         explicit YAML coverage + scoped-out JS families/trainers
│   ├── courses/calculus_units.yaml   7 units · tight sheets · animations · deep links
│   ├── courses/deep_lessons.yaml     18 full lessons + inline-check map
│   ├── paths.yaml · trainers.yaml · animations.yaml · presets.yaml
│   ├── marathons.yaml · playbooks.yaml
│   ├── labs.yaml                7 labs · 161 drills · formulas · facts
│   ├── lab_lessons.yaml         mini-lessons
│   ├── exams.yaml               7 papers · 56 questions
│   └── saves/default.yaml       default versioned save envelope
├── schemas/                     JSON Schema (YAML) + envelope/versioning notes
├── api/openapi.yaml             YAML API contract (incl. save revisions/conflicts)
├── api/examples/*.yaml          request/response YAML examples
├── crates/
│   ├── engine/                  lattice-engine: shared blitz · exams · linalg · tex
│   ├── core/                    lattice-core: model · data · schema · quiz · save · legacy · labs · expr · eval · rng · api
│   ├── server/                  lattice-server: axum YAML API + static host + save sync + shared engine
│   └── web/                     lattice-web: Dioxus/WASM UI (14 views/components, 14 SVG animations)
├── xtask/                       single build path (`cargo xtask build`): wasm → wasm-bindgen → dist/
├── scripts/build.sh             compatibility wrapper around `cargo xtask build`
├── scripts/check_drift.py + dump_js.mjs   schema, canonical↔legacy drift and scope check
├── assets/fonts/                self-hosted Fraunces · Manrope · JetBrains Mono
├── saves/                       runtime per-profile YAML saves (gitignored)
└── dist/                        built static frontend (gitignored)
```

---

## Build & run

The repository root pins the toolchain (`rust-toolchain.toml`: Rust **1.100.1**, rustfmt, clippy, wasm32 target). `wasm-bindgen-cli` must match the `wasm-bindgen` version in `Cargo.lock` (**0.2.130**) — xtask verifies this and has no harness-specific fallbacks.

```bash
# once (matches Cargo.lock)
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cd /opt/goinfre/julianal/math/lattice-rs
cargo xtask build                         # single build path: wasm release + bindgen + dist/ assets + boot.js
cargo run -p lattice-server --locked      # http://127.0.0.1:4180
cargo xtask check-bindgen                 # verify the CLI version matches Cargo.lock

# options
./target/debug/lattice-server --port 4180 --dist ./dist --saves ./saves
```

`lattice-server` validates all canonical YAML assets and required `dist/` files at startup, fails with an itemized diagnostic if anything is missing/corrupt, serves static files with canonicalized path/symlink containment, and sends CSP + hardening headers on every response. Request bodies go through strict typed YAML extractors: YAML `Content-Type` required (415 otherwise), unknown fields rejected, 64 KiB general / 256 KiB save limits (413), structured YAML errors for API and static failures. In-progress Auto Quiz, Daily Mix, Exam Hall and Blitz sessions persist to versioned YAML localStorage snapshots (`lattice.rs.session.*.v1`) and restore across reload.

Tests / checks:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked           # core + engine + server + web + xtask
python3 scripts/check_drift.py            # schema headers + API/schema YAML + canonical↔legacy drift + scope
# from repo root:
node --test tests/*.test.mjs              # Node engine + session/SVG/copy regressions
node tests/e2e.mjs                        # real Chromium E2E for both editions
```

Shared-engine consumers (all three use `lattice-engine` and canonical `data/exams.yaml`):

```text
lattice-rs/crates/engine  ◀── lattice-rs/crates/server   (YAML API)
                          ◀── server/                    (legacy JSON API; static host)
                          ◀── tools/lattice-tui/         (terminal + CLI; canonical YAML banks)
```

---

## System map

```text
                    ┌──────────────────────── Dioxus WASM (crates/web) ───────────────────────┐
                    │ main.rs  AppCtx · hash router (15 routes) · topbar · YAML save modal   │
                    │  ├─ home        practice home · POTD · study/explore/trainers           │
                    │  ├─ quiz_view   builder · TaskRunner play · Daily Mix                   │
                    │  ├─ calculus    hub · unit sheets · 18 deep lessons · practice/test/final│
                    │  ├─ labs        hub · 7 interactive SVG workbenches · LabDrill           │
                    │  ├─ exams       hub · timed player · check/submit · report              │
                    │  ├─ marathons   9-mode arena · playbook · timed blitz · summary         │
                    │  ├─ studio      Library (11 presets) · SVG graph · custom curve · Transform │
                    │  ├─ paths       guided paths (progress inferred from save)              │
                    │  ├─ trainers    6 grounds (YAML templates/sets)                         │
                    │  ├─ animations  14 interactive SVG explanations                         │
                    │  └─ ui.rs       RichText/TeX · TaskRunner · InlineCheck                 │
                    └───────────────┬───────────────────────────────┬─────────────────────────┘
                                    │ localStorage YAML save         │ YAML over HTTP (gloo-net)
                                    ▼                               ▼
      per-profile YAML key + outbox              ┌──────────── lattice-server (axum) ────────────┐
      lattice.rs.save.v1.<profile>               │ main.rs   /api/* YAML + static dist/          │
      lattice.rs.outbox.v1.<profile>             │ engine:   lattice-engine (shared Rust crate)  │
                                                 │ saves:    saves/<profile>.yaml (revisioned,   │
                                                 │           async atomic write, 409 conflicts)  │
                                                 │ config:   data/*.yaml embedded + schema-check │
                                                 └───────────────────────────────────────────────┘
```

```text
Task generation:  templates.yaml ─┐
                  curated.yaml   ─┼─▶ lattice_core::quiz ─▶ GenerateRequest ─▶ POST /api/quiz/generate (YAML)
                  trainer_sets   ─┘        │                                      │
                                           └──── local fallback ◀────────────────┘
Grading:          TaskRunner ─▶ core::quiz::{grade_numeric,grade_choice} ─▶ AnswerEvent ─▶ SaveData
Exam / Blitz:     view ─▶ YAML POST ─▶ server (lattice-engine) ─▶ YAML response ─▶ view + SaveData
Save lifecycle:   commit ─▶ local YAML key (immediate) + outbox ─▶ debounce save.autosave_ms
                  ─▶ POST /api/save?profile=… ─▶ 200 ack | 409 merge + retry | offline backoff
                  ◀─ storage event (another tab) / GET reconcile on startup / legacy JS migration
```

---

## YAML everywhere

| Layer | Files | Format / use |
| --- | --- | --- |
| Schemas | `schemas/content.schema.yaml`, `schemas/README.md`, headers in every file | canonical files start with `schema: lattice.<kind>` + `version: 1`; loaders reject wrong/future versions; drift checker validates all 18 assets |
| Config | `config/app.yaml`, `data/config/topics.yaml` | app name/tagline, server port/paths, theme palettes, routes, save key, topic registry |
| Save | `data/saves/default.yaml`, `saves/<profile>.yaml`, browser `localStorage` | `schema: lattice.save` v1 envelope (`revision`, `updated_at`, `save:`) + per-profile keys + outbox YAML: XP, streak, daily, modes, course units/tests/final/deep lessons, blitz/exam bests |
| Tasks | `data/tasks/*.yaml` | curated fixed tasks · expression-evaluated procedural templates · trainer sets · explicit scope manifest |
| Courses | `data/courses/*.yaml` | 7 unit sheets + 18 full lessons + inline-check mapping |
| Labs | `data/labs.yaml`, `data/lab_lessons.yaml` | 7 labs · 161 drills · formulas · facts · mini-lessons |
| Reference | `data/paths.yaml`, `presets.yaml`, `trainers.yaml`, `animations.yaml`, `marathons.yaml`, `playbooks.yaml`, `exams.yaml` | paths · Studio recipes · trainers · animation registry · blitz modes · playbook pages · exam bank |
| API | `api/openapi.yaml`, `api/examples/*.yaml` | contract + example YAML requests/responses for every endpoint |
| Communication | every `/api/*` route | `Content-Type: application/yaml` / `Accept: application/yaml`; errors `{error: ...}` |

### Procedural template engine (`templates.yaml` + `lattice_core::eval`)

```yaml
- id: calc-lim-factor
  topic: calculus
  unit: limits
  variables:
    - { name: r, kind: int, min: 1, max: 5 }
    - { name: d, kind: int, min: 1, max: 5 }
  derived:
    - { name: s, expr: "r + d" }
  prompt: 'Evaluate $\lim_{x\to {{s}}} \frac{x^2 - {{r+s}}x + {{r*s}}}{x - {{s}}}$.'
  answer: "s - r"
  hints: [...]
  solution: '...'
  mistakes:
    - { value: "0", tag: "Accepted 0/0", reason: "..." }
```

- Variables: `int` (with optional `step`) · `float` · `choice`; derived expressions in order.
- Placeholders `{{ expr }}` use a pure-Rust expression parser (`+ - * / % ^`, functions `sqrt exp ln sin cos tan sec csc cot gcd lcm comb modpow totient divisors modinv`).
- Each generated task keeps numeric tolerance, staged hints, worked solution, concept and mistake-specific diagnosis.
- 57 templates cover all 7 calculus units + linear algebra, probability, number theory, trig, complex, quaternion, geometry, graphs, patterns, mental.
- **Canonical scope:** YAML is authoritative for this edition. `data/tasks/scope.yaml` maps 52 legacy JS procedural families to YAML templates and explicitly scopes out the remaining 95 JS generator families + 4 interactive trainer stages (`forge`, `systems`, `matrix`, `numberline`; static YAML trainer sets remain). `scripts/check_drift.py` fails if a legacy family is neither mapped nor explicitly scoped out, and checks shared canonical↔legacy sets (curated, lessons, paths, presets, animations, trainers, labs, topic counts).

---

## API summary (all YAML)

| Method · path | Request → Response |
| --- | --- |
| `GET /api/health` | — → `{ok, service, version, edition, exams, blitz_modes, media_type, yaml}` |
| `GET /api/config` | — → app config + topics |
| `GET /api/topics` | — → topics + counts |
| `GET /api/openapi.yaml` | — → this API contract |
| `POST /api/quiz/generate` | `{topic?, unit?, level?, count?, seed?}` → `{ok, version, topic, level, count, seed, source, tasks[]}` |
| `GET /api/save?profile=…` | versioned SaveFile envelope for profile (legacy `profile.yaml` read for default) |
| `POST /api/save?profile=…` | explicit `SaveFile` envelope (schema/version/revision/updated_at) → async atomic `saves/<profile>.yaml` write + `{ok, path, version, revision, updated_at, bytes}`; stale revision → **409** + current envelope; bare SaveData → 400 |
| `GET /api/exams` · `GET /api/exams/{id}` | summaries / public paper |
| `POST /api/exams/{id}/check` | `{question_id, answer}` → correctness + worked solution + suggestion |
| `POST /api/exams/{id}/submit` | `{answers:{qid:string}, elapsed_secs?}` → diagnostic report (topics, suggestions, review) |
| `POST /api/blitz/start` | `{mode, duration_secs?}` → session + first task |
| `POST /api/blitz/answer` | `{session_id, task_id, answer[], elapsed_ms?}` → grade/hint/solution + next task |
| `POST /api/blitz/finish` | `{session_id}` → rank, targets, by-kind split, coach notes |

See `api/openapi.yaml` and `api/examples/`.

---

## Views & content

| Route | View | Content / flow |
| --- | --- | --- |
| `#/practice` | Home | hero orbit SVG · Today POTD · 3 study cards · 3 explore cards · 6 trainer cards |
| `#/practice/quiz` | Auto Quiz builder | topics + more fold · options fold (level/count/seed) → YAML API generate |
| `#/practice/quiz/play` | Focused task runner | quiet header · serif prompt · single diagnosis · 2nd-miss worked answer + Continue · summary/review |
| `#/practice/daily` | Daily Mix | 8 procedural + 2 curated gems · fresh-seed retry |
| `#/practice/paths(/:id)` | Guided paths | 7 paths · 43 steps · progress inferred live from save |
| `#/practice/:mode` | Trainers | mental/numbertheory via templates; forge/systems/matrix/numberline via YAML sets |
| `#/calculus` | Course hub | 7-unit path · progress bars · final row · deep library strip |
| `#/calculus/:unit` | Unit sheet | intro · 5 ideas · worked example · interactive SVG animation · deep links · pitfalls · formula sheet |
| `#/calculus/:unit/practice\|test` | Course runner | 20 adaptive practice / 24-question 40:00 test · 70% pass · saved mastery |
| `#/calculus/final(/test)` | Final overview/run | readiness checklist · 16 questions · 40:00 · 70% pass |
| `#/calculus/lessons(/:id)` | Deep library | 18 full lessons · sections · folded examples · inline 2-question check · mistakes · recap |
| `#/labs(/:id)` | Labs | 7 SVG workbenches (trig, complex, quaternion, geometry, graphs, number theory, linear algebra) + 161 drills + mini-lessons |
| `#/marathons(+/run/:mode)` | Arena | 9 YAML-configured blitzes · playbook tabs · timer · adaptive tier · summary |
| `#/exams(/:id)` | Exam Hall | 7 YAML papers · timer · map/formula sheet · check/submit YAML API · report |
| `#/studio(/:preset)` | Graph Studio | 12 YAML recipes · pure Rust expression engine · SVG plots/implicit contours/polar/parametric/shapes · sliders + play |
| `#/transform` | Transform Lab | live 2×2 map + 3D 3×3 maps/examples · transformed cube, basis vectors, det/trace/volume |
| `#/library` | Recipe Library | 11 rendered recipe cards |

**Animations (14):** limit-approach · secant-to-tangent / derivative-walk · riemann-sums · ftc-sweep · taylor-sine · chain-reaction · slope-field · related-rates-ripple · solid-revolution · phasor-euler · modular-clock · euler-characteristic · pythagoras-pieces. Every one is an interactive Dioxus signal + SVG string built in Rust.

**Task UX:** `body.focus-mode` hides the topbar during Quiz / Daily / Course / Test / Final / Exam / Blitz sessions; one 720 px column; `Enter` checks/advances; hint ladder; one feedback block; second miss reveals worked answer with Continue.

**Save sync UX:** commits write the per-profile YAML envelope locally + queue it in a persisted outbox; server sync is debounced by `save.autosave_ms` (config), uses optimistic revisions with monotonic merge on 409, retries with exponential backoff when offline, supports cross-tab `storage` events and initial GET reconcile, and auto-migrates legacy JS localStorage keys (`lattice.progress.v2`, `lattice.course.v1`, `lattice.blitz.v1`, `lattice.exams.v1`, theme, daily attempt) into `lattice.rs.save.v1.default`.

---

## Rust modules

| Crate / file | Responsibility |
| --- | --- |
| `core/src/model.rs` | serde models for every YAML asset |
| `engine/src/linalg.rs`, `tex.rs`, `blitz.rs`, `exams.rs` | shared `lattice-engine` crate: exact math kernels, TeX subset renderer, 9-mode deterministic blitz engine, exam bank validation/grading (also consumed by root `server/` and `tools/lattice-tui/`) |
| `core/src/model.rs` | serde models for every YAML asset |
| `core/src/schema.rs` | canonical schema/version header registry + validation; `data::raw_assets()` covers all 18 assets |
| `core/src/data.rs` | embedded YAML loading (`include_str!` + `OnceLock`) + strict schema header validation, accessors |
| `core/src/quiz.rs` | template expansion, curated pool, seeded mixing, daily mix, POTD, unit/final/inline generation, grading + diagnosis, path progress |
| `core/src/save.rs` | versioned `SaveFile` envelope (`schema`, `revision`, `updated_at`), per-profile slug/key helpers, monotonic `merge_progress`, `OutboxFile`, XP/streak/daily/modes, course mastery, blitz/exam bests, path inference |
| `core/src/legacy.rs` | defensive legacy JS localStorage JSON → `SaveData` migration (progress, course, blitz, exams, theme, daily attempt) |
| `core/src/eval.rs` | expression parser/evaluator + `{{ }}` template renderer |
| `core/src/expr.rs` | Graph Studio engine: implicit multiplication normalizer, line parser, parametric/polar/functions/implicit marching-squares contours, polygons/circles/transforms, scene draws |
| `core/src/labs.rs` | lab YAML bank, validation, drill checking |
| `core/src/rng.rs` | deterministic SplitMix64 + FNV hash seed |
| `core/src/api.rs` | YAML API request/response schemas + helpers |
| `server/src/main.rs` | axum routes, YAML response/error envelope, static host, save endpoints |
| `server/src/save.rs` | explicit SaveFile envelope parser, profile validation, revision conflict + monotonic merge protocol, async atomic writes |
| `web/src/main.rs` | AppCtx, hash router, topbar, YAML save modal, toast, theme/focus effects, initial sync, storage listener, 50 ms debounced worker |
| `web/src/state.rs` | per-profile/outbox keys, commit (local + outbox + debounce), `initial_sync`, `flush_sync` (200/409/offline), Apply/Load/reset helpers |
| `web/src/ui.rs` | `Tex`/`RichText`, `TaskRunner`, `InlineCheck`, answer/feedback/summary flow |
| `web/src/home.rs`, `quiz_view.rs`, `calculus.rs`, `labs.rs`, `exams.rs`, `marathons.rs`, `studio.rs`, `paths.rs`, `trainers.rs`, `animations.rs` | route views |
| `web/src/api.rs` | raw YAML HTTP responses (status + body for 409), per-profile localStorage, storage events, date/focus/theme DOM helpers |

---

## Reuse & provenance

- Canonical YAML was converted from the main project's existing assets and is now the maintained source for this edition; `scripts/check_drift.py` enforces parity with the legacy JS app's shared content sets and explicit scope records what remains legacy-only. Legacy JSON exam/lab/playbook duplicates were removed from the root server and TUI, which now embed the canonical YAML.
- Shared engines were extracted into `crates/engine` from the existing Rust modules (`linalg`, `tex`, `blitz`, `exams`) and are consumed by the root server, TUI and Dioxus server — no per-consumer copies remain.
- Fonts copied from `assets/fonts/` (SIL OFL).
- Curated problems, exam papers, lab drills retain their original provenance notes (see main `aux/` and `docs/COURSES.md`).
