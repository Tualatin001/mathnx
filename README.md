# Lattice

Visual math studio · procedural trainer · calculus course · labs · blitz · exams.
Zero-build ESM frontend + Rust `axum` API/static host. State and in-progress sessions persist in versioned `localStorage` snapshots.

---

## Run

```bash
cd /opt/goinfre/julianal/math
python3 serve.py                 # build-if-needed + serve → http://127.0.0.1:4173
python3 serve.py 8080            # custom port

cargo run --manifest-path server/Cargo.toml --release --locked             # direct
cargo run --manifest-path server/Cargo.toml --release --locked -- 8080
```

Backend offline → Marathons, Labs and Exam Hall show an offline panel; other routes work.

## Verify

```bash
cargo fmt --manifest-path server/Cargo.toml --all -- --check
cargo fmt --manifest-path tools/lattice-tui/Cargo.toml --all -- --check
cargo clippy --manifest-path server/Cargo.toml --all-targets --locked -- -D warnings
cargo clippy --manifest-path tools/lattice-tui/Cargo.toml --all-targets --locked -- -D warnings
node --test tests/*.test.mjs                                  # 23 tests: engine + session/SVG/copy
cargo test --manifest-path server/Cargo.toml --locked
cargo test --manifest-path tools/lattice-tui/Cargo.toml --locked
(cd lattice-rs && cargo xtask build && python3 scripts/check_drift.py)
node tests/e2e.mjs                                            # Chromium E2E (both editions)
# optional content audits
node aux/polish/audit_content.mjs
node aux/newversion/generators/selftest.mjs
node aux/newversion/integrations/selftest_integrations.mjs
```

---

## System map

```text
Browser                                    Rust server (server/)
┌───────────────────────────────┐          ┌──────────────────────────────┐
│ index.html                    │          │ main.rs  routes + static host│
│ js/app.js  hash router        │          │  ├─ /api/health              │
│  ├─ views/*  8 workspaces     │  fetch   │  ├─ /api/blitz/*  blitz.rs   │
│  ├─ quiz/*   banks + runner   │ ───────▶ │  ├─ /api/exams/*  exams      │
│  ├─ labs/*   workbench+drills │          │  └─ lattice-engine crate     │
│  ├─ animations/* (14)         │          │     blitz · exams · linalg ·  │
│  ├─ math/*   parser+TeX       │          │     tex  (shared Rust core)   │
│  └─ store.js · arena-store.js │          └──────────────────────────────┘
│  ├─ graph/*  canvas stages    │                        ▲
│  └─ store.js · arena-store.js │                        │ static files
│     course-store.js · theme   │          repo root: index.html · css/ · js/
└───────────────────────────────┘          assets/ · allow-listed static root
```

```text
QuizRunner / DrillRunner ─▶ feedback → store.recordAnswer() ─▶ XP · streak · daily · modes
Calculus views ─▶ course-store (units · tests · final · deep lessons)
Exams / Blitz ─▶ API grade ─▶ arena-store bests + store results
Focus shell (js/focus.js) ─▶ body.focus-mode during active sessions (hides topbar/aside)
```

---

## Routes

| Hash | Workspace | Core modules |
| --- | --- | --- |
| `#/practice` | Home · trainers · Daily · Quiz · Paths | `views/trainer.js`, `views/quiz.js`, `views/paths.js`, `trainer/*` |
| `#/calculus` | 7-unit course · tests · final · 18 deep lessons | `views/calculus.js`, `quiz/calculus.js`, `quiz/calc_course.js`, `quiz/extra_lessons.js` |
| `#/studio` | Graph Studio | `views/studio.js`, `math/*`, `graph/graph-canvas.js` |
| `#/transform` | 2×2 & 3×3 linear map lab (3D examples) | `views/transform.js`, `graph/matrix-canvas.js`, `graph/matrix3-canvas.js` |
| `#/library` | 11 editable recipes | `views/library.js`, `data/presets.js` |
| `#/marathons` | 9-mode timed blitz arena | `views/marathons.js`, `arena-store.js`, `/api/blitz/*` |
| `#/labs` | 7 interactive labs · 161 drills | `views/labs.js`, `labs/*` |
| `#/exams` | 7 mock papers · instant reports | `views/exams.js`, `/api/exams/*` |

Nested: `#/practice/quiz`, `#/practice/daily`, `#/practice/paths/:id`, `#/practice/:mode`,
`#/calculus/lessons/:id`, `#/calculus/:unit`, `#/calculus/:unit/practice|test`, `#/calculus/final`, `#/labs/:id`, `#/exams/:id`.

---

## Shipped content

| Area | Numbers |
| --- | --- |
| Quiz engine | 147 procedural + 36 curated = 183 families · 12 topics · seeded · 3 levels · 5/10/15 tasks |
| Calculus course | 7 units · 75 procedural families · 10 mapped animations · 20-question practice · 24-question unit tests (40 min) · 32-question final (80 min) |
| Deep-dive library | 18 lessons (12 calculus + 6 beyond) · 36 inline checks · auto-completion |
| Guided paths | 7 paths · 43 linked steps |
| Labs | 7 labs · 161 drills · 6 mini-lessons · 4 embedded animation folds |
| Blitz arena | 9 modes · 3 durations · adaptive tiers · playbook + review |
| Exam hall | 7 papers · 56 questions · worked solutions · targeted next moves |
| Animations | 14 interactive canvas/SVG explanations |
| Studio | 12 recipes · functions/implicit/inequalities/parametric/polar/geometry/transforms |
| Trainers | 6 visual grounds: Forge · Systems · Matrix · Number Line · Mental · Number Theory |

Task engine: auto-check first try → miss pauses auto-check + one diagnosis/hint → 2nd miss unlocks worked answer (Continue or retype) → summary with mistake review.
Keyboard: `1–8` routes · `?` field guide · `Enter` check/next · `H` hint · `A–D/1–4` choices · `Esc` leave.

---

## Documentation

| Doc | Contents |
| --- | --- |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Module index · interaction maps · stores · focus/design layer · extension points |
| [`docs/API.md`](docs/API.md) | REST contracts · blitz/exam payloads · task schema · TeX subset · Rust modules |
| [`docs/COURSES.md`](docs/COURSES.md) | Course map · units · deep dives · paths · labs · exams · quiz banks · provenance |

Tertiary: `aux/` (research, content packs, audits, prototypes) · `tools/lattice-tui/README.md` (debug TUI).

Pure Rust + Dioxus + YAML edition: [`lattice-rs/README.md`](lattice-rs/README.md).
Shared Rust engines: `lattice-rs/crates/engine` (`blitz`, `exams`, `linalg`, `tex`) consumed by this server, the TUI and the Dioxus server. Canonical content YAML + schemas + explicit scope: `lattice-rs/data/`, `lattice-rs/schemas/`, drift check `python3 lattice-rs/scripts/check_drift.py`. The Rust edition can import legacy JS localStorage progress into its versioned YAML save.

---

## Persistence keys

`lattice.progress.v2` · `lattice.course.v1` · `lattice.blitz.v1` · `lattice.exams.v1` · `lattice.theme` · `lattice.arena.duration` · `lattice.arena.playbook.*` · `lattice.daily.attempt.v1` · in-progress sessions under `lattice.session.v1.*` (auto quiz, Daily Mix, exam papers, blitz runs).
Shapes: `docs/ARCHITECTURE.md` §4. Reset: clear site data.

## Layout

```text
index.html · css/{styles,animations}.css · assets/fonts/
js/{app,api,focus,icons,store,theme,ui,arena-store}.js
js/{views,quiz,quiz/auxgen,animations,labs,trainer,math,graph,data}/
server/{Cargo.toml,src/main.rs} · lattice-rs/crates/engine/ (shared engines)
tests/quiz.test.mjs · tools/lattice-tui/ · aux/ · docs/
```

## Quick cheats

- **Add quiz family** → generator `{id, gen(rng, level)}` in `js/quiz/{banks,calculus}.js`; register in `RAW_BANKS` / `CALC_GENERATORS`.
- **Add curated gem** → append def in `js/quiz/curated.js`.
- **Add lesson/animation/lab/path** → see `docs/ARCHITECTURE.md` §6.
- **Add exam paper** → edit canonical `lattice-rs/data/exams.yaml` (schema `lattice.exams`); restart server.
- **Expression syntax** → Studio `?` → *Graph syntax* tab (operators, implicit multiplication, functions, param/polar, transforms).

## Credits

Original content + curated variants styled after standard courses (Strang/Lay/OpenStax, AMC/AIME & olympiad NT, AP Calculus BC, Rosen/AoPS).
Reference-only: CLP-1 (UBC, CC BY-NC-SA 4.0), Active Calculus, MIT OCW 18.01SC. MATH Level 4–5 paper: MIT-licensed dataset — see `aux/extensions/NOTICE.md`.
Fonts: Fraunces, Manrope, JetBrains Mono (SIL OFL), self-hosted in `assets/fonts/`.
