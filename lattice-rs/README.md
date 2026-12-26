# Lattice — pure Rust + Dioxus edition

Reconstruction of the full Lattice functional surface in **Rust only**:
Dioxus 0.6 (WASM) frontend · axum server · YAML for configs, saves, tasks, courses, labs, exams, requests, API & communication.  
No handwritten JavaScript; no JS/CSS/JSON runtime imports from the main app. Existing project assets were converted once into YAML (`scripts/convert.py`) and fonts copied verbatim.

```
lattice-rs/
├── config/app.yaml              app · theme · routes · server · save config
├── data/
│   ├── config/topics.yaml       12 topics + counts
│   ├── tasks/curated.yaml       36 curated gems (full hints/diagnosis)
│   ├── tasks/templates.yaml     57 procedural YAML templates (variables → expressions → task)
│   ├── tasks/trainer_sets.yaml  16 hand-authored trainer tasks (forge/systems/matrix/numberline)
│   ├── courses/calculus_units.yaml   7 units · tight sheets · animations · deep links
│   ├── courses/deep_lessons.yaml     18 full lessons + inline-check map
│   ├── paths.yaml · trainers.yaml · animations.yaml · presets.yaml
│   ├── marathons.yaml · playbooks.yaml
│   ├── labs.yaml                7 labs · 161 drills · formulas · facts
│   ├── lab_lessons.yaml         mini-lessons
│   ├── exams.yaml               7 papers · 56 questions
│   └── saves/default.yaml       example save document
├── api/openapi.yaml             YAML API contract
├── api/examples/*.yaml          request/response YAML examples
├── crates/
│   ├── core/                    lattice-core: model · data · quiz · save · labs · expr · eval · tex · linalg · rng · api
│   ├── server/                  lattice-server: axum YAML API + static host + blitz/exams engines
│   └── web/                     lattice-web: Dioxus/WASM UI (14 views/components, 14 SVG animations)
├── scripts/build.sh             cargo → wasm-bindgen → dist/ (CSS + fonts + index.html)
├── scripts/convert.py + dump_js.mjs   reproducible asset → YAML conversion
├── assets/fonts/                self-hosted Fraunces · Manrope · JetBrains Mono
├── saves/                       runtime YAML saves (gitignored)
└── dist/                        built static frontend (gitignored)
```

---

## Build & run

```bash
cd lattice-rs

# 1) wasm-bindgen-cli 0.2.130 must be available (cargo install wasm-bindgen-cli --version 0.2.130)
./scripts/build.sh                       # wasm release + bindgen + dist/
cargo run -p lattice-server --offline    # http://127.0.0.1:4180

# options
./target/debug/lattice-server --port 4180 --dist ./dist --saves ./saves
```

Tests / checks:

```bash
cargo test --offline -p lattice-core      # 28 tests: YAML assets, templates, curated, paths, saves, expr, TeX, linalg, labs
cargo test --offline -p lattice-server    # 8 tests: blitz + exams
cargo test --offline                      # whole workspace (36 tests)
python3 -c "import yaml,glob; [yaml.safe_load(open(f)) for f in glob.glob('data/**/*.yaml',recursive=True)]"
```

Convert existing main-project data to YAML again (optional; already committed under `data/`):

```bash
python3 scripts/convert.py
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
                    lattice.rs.save.v1 (YAML)      ┌──────────── lattice-server (axum) ────────────┐
                                                   │ main.rs   /api/* YAML + static dist/          │
                                                   │ engine:   linalg · blitz · exams (reused)     │
                                                   │ saves:    saves/profile.yaml (atomic write)   │
                                                   │ config:   data/*.yaml embedded or overridable │
                                                   └───────────────────────────────────────────────┘
```

```text
Task generation:  templates.yaml ─┐
                  curated.yaml   ─┼─▶ lattice_core::quiz ─▶ GenerateRequest ─▶ POST /api/quiz/generate (YAML)
                  trainer_sets   ─┘        │                                      │
                                           └──── local fallback ◀────────────────┘
Grading:          TaskRunner ─▶ core::quiz::{grade_numeric,grade_choice} ─▶ AnswerEvent ─▶ SaveData YAML
Exam / Blitz:     view ─▶ YAML POST ─▶ server engine ─▶ YAML response ─▶ view + SaveData YAML
```

---

## YAML everywhere

| Layer | Files | Format / use |
| --- | --- | --- |
| Config | `config/app.yaml`, `data/config/topics.yaml` | app name/tagline, server port/paths, theme palettes, routes, save key, topic registry |
| Save | `data/saves/default.yaml`, `saves/profile.yaml`, browser `localStorage` | one YAML document: XP, streak, daily, modes, course units/tests/final/deep lessons, blitz/exam bests |
| Tasks | `data/tasks/*.yaml` | curated fixed tasks · expression-evaluated procedural templates · trainer sets |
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

---

## API summary (all YAML)

| Method · path | Request → Response |
| --- | --- |
| `GET /api/health` | — → `{ok, service, version, edition, exams, blitz_modes, media_type, yaml}` |
| `GET /api/config` | — → app config + topics |
| `GET /api/topics` | — → topics + counts |
| `GET /api/openapi.yaml` | — → this API contract |
| `POST /api/quiz/generate` | `{topic?, unit?, level?, count?, seed?}` → `{ok, version, topic, level, count, seed, source, tasks[]}` |
| `GET /api/save` · `POST /api/save` | SaveFile YAML → atomic `saves/profile.yaml` write + `{ok, path, saved_at, version, bytes}` |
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
| `#/calculus/:unit/practice\|test` | Course runner | 10 adaptive practice / 12-question 20:00 test · 70% pass · saved mastery |
| `#/calculus/final(/test)` | Final overview/run | readiness checklist · 16 questions · 40:00 · 70% pass |
| `#/calculus/lessons(/:id)` | Deep library | 18 full lessons · sections · folded examples · inline 2-question check · mistakes · recap |
| `#/labs(/:id)` | Labs | 7 SVG workbenches (trig, complex, quaternion, geometry, graphs, number theory, linear algebra) + 161 drills + mini-lessons |
| `#/marathons(+/run/:mode)` | Arena | 9 YAML-configured blitzes · playbook tabs · timer · adaptive tier · summary |
| `#/exams(/:id)` | Exam Hall | 7 YAML papers · timer · map/formula sheet · check/submit YAML API · report |
| `#/studio(/:preset)` | Graph Studio | 11 YAML recipes · pure Rust expression engine · SVG plots/implicit contours/polar/parametric/shapes · sliders + play |
| `#/transform` | Transform Lab | live 2×2 map · transformed grid/unit square · det/trace/eigenvalues + presets |
| `#/library` | Recipe Library | 11 rendered recipe cards |

**Animations (14):** limit-approach · secant-to-tangent / derivative-walk · riemann-sums · ftc-sweep · taylor-sine · chain-reaction · slope-field · related-rates-ripple · solid-revolution · phasor-euler · modular-clock · euler-characteristic · pythagoras-pieces. Every one is an interactive Dioxus signal + SVG string built in Rust.

**Task UX:** `body.focus-mode` hides the topbar during Quiz / Daily / Course / Test / Final / Exam / Blitz sessions; one 720 px column; `Enter` checks/advances; hint ladder; one feedback block; second miss reveals worked answer with Continue; save YAML syncs on every answer.

---

## Rust modules

| Crate / file | Responsibility |
| --- | --- |
| `core/src/model.rs` | serde models for every YAML asset |
| `core/src/data.rs` | embedded YAML loading (`include_str!` + `OnceLock`), accessors, asset validation test |
| `core/src/quiz.rs` | template expansion, curated pool, seeded mixing, daily mix, POTD, unit/final/inline generation, grading + diagnosis, path progress |
| `core/src/save.rs` | `SaveData`/`SaveFile` YAML model, XP/streak/daily/modes, course mastery, blitz/exam bests, path step inference |
| `core/src/eval.rs` | expression parser/evaluator + `{{ }}` template renderer |
| `core/src/expr.rs` | Graph Studio engine: implicit multiplication normalizer, line parser, parametric/polar/functions/implicit marching-squares contours, polygons/circles/transforms, scene draws |
| `core/src/labs.rs` | lab YAML bank, validation, drill checking |
| `core/src/tex.rs` | TeX-subset → readable Unicode renderer (fractions, roots, matrices/cases, symbols) |
| `core/src/linalg.rs` | exact rational arithmetic, Bareiss determinant, RREF solver, vectors, numeric parser |
| `core/src/rng.rs` | deterministic SplitMix64 + FNV hash seed |
| `core/src/api.rs` | YAML API request/response schemas + helpers |
| `server/src/main.rs` | axum routes, YAML response/error envelope, atomic save writer, static host |
| `server/src/blitz.rs` | reused 9-mode adaptive blitz engine (sessions, grading, hints, summaries) |
| `server/src/exams.rs` | reused exam bank loader (now YAML), check/submit reports, topic suggestions |
| `web/src/main.rs` | AppCtx, hash router, topbar, YAML save modal, toast, theme/focus effects |
| `web/src/ui.rs` | `Tex`/`RichText`, `TaskRunner`, `InlineCheck`, answer/feedback/summary flow |
| `web/src/home.rs`, `quiz_view.rs`, `calculus.rs`, `labs.rs`, `exams.rs`, `marathons.rs`, `studio.rs`, `paths.rs`, `trainers.rs`, `animations.rs` | route views |
| `web/src/api.rs` | localStorage YAML + `gloo-net` YAML fetch wrappers + date/focus/theme DOM helpers |

---

## Reuse & provenance

- Data converted with `scripts/convert.py` from the main project's existing assets (JS/JSON data modules) into YAML; conversion script is reproducible and keeps source provenance comments.
- Rust logic reused/adapted from existing Rust modules: `linalg.rs`, `tex.rs`, `labs.rs` (from `tools/lattice-tui`), `blitz.rs`, `exams.rs` (from `server/`).
- Fonts copied from `assets/fonts/` (SIL OFL).
- Curated problems, exam papers, lab drills retain their original provenance notes (see main `aux/` and `docs/COURSES.md`).
