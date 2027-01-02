# Courses & content map — MathNX (pure Rust + YAML)

All content is canonical YAML under `data/`, embedded into WASM/server/CLI at compile time and validated by `mathnx verify`.

| Area | Count | Entry point |
| --- | --- | --- |
| Workspaces | 10 routes | `#/practice` `#/calculus` `#/studio` `#/transform` `#/library` `#/marathons` `#/labs` `#/exams` `#/polymath` `#/simulations` |
| Quiz topics | 12 · 147 procedural families + 36 curated gems = 183 | `#/practice/quiz` |
| Calculus course | 7 units · 75 procedural families · mapped animations | `#/calculus` |
| Deep-dive library | 18 lessons (12 calculus + 6 beyond) · 36 inline checks | `#/calculus/lessons` |
| Guided paths | 7 paths · 43 steps | `#/practice/paths` |
| Interactive labs | 7 labs · 161 drills · 7 mini-lessons · embedded animation folds | `#/labs` |
| Marathon arena | 9 blitz modes · 3 durations | `#/marathons` |
| Exam hall | 7 papers · 56 questions | `#/exams` |
| Visual trainers | 6 (Forge, Systems, Matrix Forge, Number Line, Mental, Number Theory) | `#/practice/<mode>` |
| Studio recipes | 12 | `#/library` → `#/studio` |
| Animations | 14 interactive SVG explanations | unit/lab/deep lessons |
| Polymath | 7 worlds · 14 lessons / 70 steps · 21 challenges · 4 paths · 20 Daily Sparks · 3 datasets | `#/polymath` |
| STEM simulations | 20 models: 18 KINETICA (orbits, mechanics, engineering, fluids, emergent, frontier) + 2 MathViz world simulations (lattices, prisoner's dilemma) | `#/simulations` |

## Calculus course

Flow: hub → unit sheet → animation + practice (20 Q) → unit test (24 Q · 40:00 · pass 70%) → final (32 Q · 80:00 · pass 70%). Units: `limits`, `derivatives`, `applications`, `integrals`, `techniques`, `series`, `odes`. Unit sheets, formulas, pitfalls and deep-dive links come from `data/courses/calculus_units.yaml`; deep lessons from `data/courses/deep_lessons.yaml`.

## Deep-dive library

18 lessons with objectives, sections, folded examples, worked answers, common mistakes, recap, practice links and 2 inline checks each. Completion is stored in the versioned save; inline checks use the shared calm task runner.

## Guided paths

7 paths thread existing experiences (deep lessons, labs, trainers, quizzes, curated gems, unit tests, final, exams). Progress is inferred live from the saved records; no separate progress store.

## Labs

| Lab | Workbench (pure Rust Dioxus/SVG/Canvas) | Drills |
| --- | --- | --- |
| `trig` | Unit circle + wave plotter; draggable θ; amplitude/frequency | 23 |
| `complex` | Argand plane with draggable z/w; product/quotient/maps | 24 |
| `quaternion` | Orbitable 3D rotation stage `q v q*`; Hamilton rules | 20 |
| `geometry` | Draggable triangle centres; section segment; conics (centre/foci/vertices/directrix); plane | 30 |
| `graphs` | Planar graph editor: drag/add/delete vertices & edges, faces, dual graph, presets | 21 |
| `numbertheory` | Modular multiplication clock, orbit/cycle/totient, formulas | 21 |
| `linearalgebra` | Editable 2×2 matrix grid, transformed grid, eigenlines, determinant/trace readout | 22 |

## Trainer challenges

Canonical banks in `data/trainer_challenges.yaml`: 8 Forge curve puzzles, 5 Systems visual cases, 5 Matrix Forge maps, 5 Number Line drag challenges; Mental Math and Number Theory use the quiz generators. All are validated and solved by Rust helpers in `mathnx-content` and verified from CLI.

## Polymath STEM studio

Migrated from the original Polymath studio into `data/polymath/*.yaml` and pure Rust Dioxus/Canvas scenes. 7 worlds × 2 explorations = 14 lessons / 70 interactive steps, with explore/challenge/check/numeric/Big Idea steps, 4 cross-disciplinary paths, 20 Daily Sparks, Atlas/Field Notes, provenance, and embedded real datasets (118 elements, 8 NASA planets, 67 NOAA Mauna Loa CO₂ annual means). `mathnx polymath audit` validates all wiring and scientific invariants.

## STEM simulations

20 simulations run in Rust via `mathnx-runtime::World` (models in `mathnx-sim`): the 18 KINETICA models — Celestial Orrery, Three-Body Ballet, Gravity Assist, Galaxy Collision, Double Pendulum, Pendulum Wave, Galton Board, Seismic Damper, Piston Engine, Aerofoil Wind Tunnel, Wave Interference, Ising Ferromagnet, Reaction Diffusion, Draped Cloth 3D, Spatiotemporal FLIP, Mixwell Marbling, River Geomorph, MPM Lite Jelly — plus the MathViz world simulations MathNX Explorer and Prisoner's Kaleidoscope. Each exposes catalog parameters, presets, actions, telemetry, scope history, paint-list rendering and deterministic fixed-step physics; all are exercised by `mathnx verify` and `cargo test -p mathnx-runtime -p mathnx-sim`.
