# Lattice — visual math studio, procedural quizzes, calculus course, blitz arena, labs & exam hall

A browser-native math studio and trainer with a **Rust backend**. Graph any function, explore geometry and live systems, work through a complete **Calculus practice course** and Brilliant-style **guided paths**, generate endless **procedural auto quizzes** with mistake-specific feedback, and train with visual exercises, blitz marathons, seven interactive labs and seven mock exam papers.

No frontend build step and no runtime network dependencies. Fonts are self-hosted in `assets/fonts/`. A small native terminal/CLI app for headless debugging and engine checks lives separately in `tools/lattice-tui/`.

## Run

```bash
cd /opt/goinfre/julianal/math

# 1) easiest: launches the Rust binary (or compiles it once with cargo)
python3 serve.py            # http://127.0.0.1:4173
python3 serve.py 8080       # custom port

# 2) directly with cargo
cargo run --manifest-path server/Cargo.toml --release --offline
cargo run --manifest-path server/Cargo.toml --release --offline -- 8080
```

The Rust server hosts **both** the JSON API (`/api/*`) and the static frontend. Open `http://127.0.0.1:4173`. The prebuilt release binary lives at `server/target/release/lattice-server` (≈2.2 MB); if it is missing, `serve.py` falls back to `cargo run --release --offline`.

Run the tests any time:

```bash
cargo test --offline --manifest-path server/Cargo.toml   # Rust API + blitz + exams (13 tests)
node --test tests/quiz.test.mjs                          # procedural quiz engine + course store + aux/curated/lesson checks (20 tests)
node aux/polish/audit_content.mjs                       # full content audit across all generated families, curated items, lessons and exams
(cd tools/lattice-tui && cargo test --offline)            # debug TUI/CLI (25 unit + 8 CLI)
```

> The Marathons, Labs and Exam Hall drill engines need the Rust API in the browser UI. If you open the files with a plain static server (or `file://`), those screens show a clear "Rust backend offline" panel; the rest of the app remains usable.

## What's inside

### 1. Practice (home)
- Daily goal ring, day streak, XP and progress saved in `localStorage`. Blitzes, exams, labs, courses and quizzes all feed the same profile.
- Live **Elliptical orbit** hero graph and **Start daily mix / Auto Quiz / Calculus course** actions.
- **New procedural strip**: Auto Quiz Generator and the Calculus practice course.
- **Marathon Arena** strip: 9 blitzes with your best score per mode.
- **Interactive Labs** strip: seven visual math labs with drills-solved counts.
- **Exam Hall** strip: seven mock papers with your best score per paper.
- Six visual training grounds: **Function Forge**, **System Detective**, **Matrix Forge**, **Number Line**, **Mental Math**, **Number Theory** (all preserved).
- **Problem of the Day**: a deterministic daily curated “interesting problem” card (rendered with TeX, topic and time estimate) links straight into a one-question quiz with staged hints and mistake-specific feedback; another button opens all 36 curated gems.
- **Guided paths** (`#/practice/paths`): 7 Brilliant-style learning journeys (43 connected steps) across Calculus, Linear Algebra, Number Theory, Waves/Complex, Geometry/Graphs, Quaternions and Probability & Counting. Each path sequences existing deep lessons, interactive labs, trainers, Auto Quiz topics, curated problems, blitzes, unit tests and mock papers; progress is inferred live from real records and the next step is always highlighted.
- **Daily Mix** (`#/practice/daily`): 10 fresh, interleaved, non-trivial tasks — 8 procedural families drawn from the 10 rotating core domains and 2 curated “aha” problems, with no plain arithmetic tables. Each retry uses a new seed.

### 1b. Auto Quiz Generator (`#/practice/quiz`)
- Pick **Mixed Everything** or one topic — Calculus, Interesting Problems (36 curated gems), Linear Algebra, Probability & Counting, Number Theory, Trigonometry, Complex Numbers, Quaternions, Geometry, Graphs & Euler, Patterns & Tricks — plus level 1–3 and 5/10/15 tasks.
- **Most tasks are procedural**: **147** seeded, deterministic generator families across 10 domains — 75 calculus (46 original + 29 adapted from the aux/newversion pack), 7 linear algebra (2 aux + 5 new), 8 probability & counting (birthday matches, dice maxima, coupon collector, binomial counts, Catalan paths, derangements, complement probability, inclusion–exclusion), and expanded number theory, complex, quaternion, geometry and graph pools thanks to the 40 aux generators — build new numbers, equations, objects and contexts every run. The 36 curated gems are a fixed minority (capped at 25% of any non-curated quiz).
- Every task carries **question-specific hints** and a worked solution. Common wrong numeric values and every wrong choice map to a **specific named slip diagnosis** (with a targeted next step when available), shown without skipping the task. A second miss unlocks the worked answer; you still complete the task to advance.
- Numeric answers auto-check from integers, decimals, fractions or unicode minus on a first attempt; **after a miss auto-check pauses** — edit the answer and press `Enter` (or the Check button), so partial edits never submit themselves. Choices are bound to `A`–`D` / `1`–`4`; typed answers use field badge `A`. Seed field makes quizzes reproducible; “Generate fresh quiz” samples a new seed.
- Full summary: first-try accuracy, XP, time, per-topic breakdown, mistake review with every slip diagnosis and worked solution, plus fresh-quiz/back actions.

### 1c. Calculus — one complete practice course (`#/calculus`)
- **7 units**: Limits & Continuity → Derivatives & Rules → Applications of Derivatives → Integrals → Techniques & Applications → Sequences & Series → Differential Equations & Parametric/Polar, with deep-dive lesson content merged from the aux 12-lesson course pack (hooks, 5 big ideas, 4–9 formulas, worked examples, pitfalls).
- Every unit lesson has an interactive **animated explanation** (10 unique Calculus animations embedded across lessons, from the aux visual pack), formula sheet, worked example, pitfalls and procedural family list.
- **Deep-dive lesson library** (`#/calculus/lessons`, linked from the course hub, every unit sheet and the lab mini-lessons): all **18 full lessons** from the aux/newversion course pack — 12 calculus deep dives across 4 modules plus 6 beyond-calculus lessons (modular arithmetic, Euler's formula, eigenvectors, quaternions, Pythagoras/geometry, planar graphs). Each lesson has objectives, 4–9 teaching sections, worked examples, common mistakes + exact fixes, recap, further reading, tool links, a linked animation where available, and practice CTAs; units link directly to their matching deep dives. Every lesson also embeds a **two-question interactive quick check** (procedural, hint/slip-diagnosis/second-miss support, XP feeding the main progress store); solving both marks the lesson complete automatically, and linked curated problems in the practice panel open as one-question quizzes. Manual mark-complete and completion progress (x/18, bars, done badges, continue button) persist in `lattice.course.v1`.
- **Practice** draws 10 fresh tasks from that unit's procedural families — **75 total across the 7 units** (46 original + 29 aux/newversion families; e.g. limits 11, derivatives 17) — adaptive level; tracks weak subtopics. **Unit test** is a timed 20-minute, 12-question fresh-seed paper (70% first-try to pass). **Final** is a timed 40-minute, 16-question mixed paper across all seven units (70% to pass).
- Per-unit mastery, test bests/passes, weak subtopics, final bests and completion are persisted separately in `lattice.course.v1`; every solved task also feeds main XP/daily/streak via `store.js`, and the hub awards a complete-course badge when all unit tests and the final are passed.

### 2. Graph Studio (Desmos/GeoGebra-flavoured)
- **Functions**: `y = 2 sin(x) + 1`, `f(x) = x^2/3`, `x = y^2 - 2`, implicit multiplication (`2x`, `2|x|`, `2sin(x)`), powers, factorials, degrees (`60°`).
- **Implicit curves**: marching-squares contours for `x^2 + y^2 = 25`, heart curve, conics, etc.
- **Inequalities & regions**: `x^2 + y^2 <= 9`, `y > 2x - 1` (shaded with boundary).
- **Parametric & polar**: `Orbit = (4 cos(t), …)`, `r = 3 cos(4θ)`.
- **Geometry**: `A = (2, 1)`, `Segment`, `Line`, `Ray`, `Vector`, `Circle`, `Polygon`, `Midpoint`.
- **Transforms**: `Rotate`, `Translate`, `Reflect`, `Scale` — applied to points, segments, lines, vectors, polygons and circles.
- **Sliders & animation**: any plain numeric line (`a = 2`) becomes a slider with range/step/speed/loop/animate settings; derived constants (`b = 2a + 1`).
- **Drag literal points** on the canvas; dependent shapes, labels and algebra read-outs update live.
- Hover plotted functions for coordinates, pan, zoom, reset (`R`), grid toggle (`G`), live cursor read-out.

### 3. Transform Lab
- Editable 2×2 matrix, six quick maps (rotate 90°, shear x/y, stretch, reflect `y = x`, projection).
- Morph slider + animated play control; transformed grid, unit square, original ghost, basis arrows with coordinates, determinant, trace, eigenvalues, orientation, area scale and live formula `T(x, y)`.

### 4. Recipe Library
- 11 real, rendered, editable recipes: Elliptical Orbit, Dancing Circles, Kaleidoscope, Polar Rose, Lissajous Harmonics, Conic Sections, Heart Curve, Butterfly Curve, Tangent Explorer, Damped Harmonics, Sine & Taylor.
- Filter by family; open any card in Graph Studio; "Blank canvas" starts from scratch.

### 5. Marathon Arena — streamlined algorithm blitzes
Nine modes, generated, adapted, timed and graded by the Rust engine:

| Blitz | What you solve | Tiers |
| --- | --- | --- |
| **Gauss Blitz** | 2×2 → 3×3 linear systems by Gaussian elimination | Warm-up 2×2 → 3×3 → larger coefficients |
| **Determinant Rush** | Determinants | 2×2 → 3×3 cofactor expansion → sparse 4×4 |
| **Product Blitz** | Scalar × vector, dot, cross, matrix × vector, matrix × matrix | Small basics → 2×2 products, 3×3 matvec, cross → 2×3 × 3×2 products |
| **Operative Gauntlet** | Mixed arithmetic, remainders, GCD, percentages, determinants, systems, products | Task type and size adapt with your streak |
| **Trig Blitz** | Identities, equations (reference angles / quadrants), wave applications | Tier 1–3 pools, from `sin²θ + cos²θ` to `2cos²θ−1=0` and `h²` ladders |
| **Complex Blitz** | Products, quotients (Re/Im fields), powers of i and squares, modulus | FOIL/conjugate sizes grow; modulus uses Pythagorean triples |
| **Quaternion Blitz** | Component sums/differences, Hamilton products (1, i, j, k fields), rotation action `q v q*` | 4-field arithmetic and basis-rule rotations |
| **Geometry Blitz** | Section formula, centroid, distances, right-triangle radii, circle centre/radius, ellipse focus, plane distance | Larger ratios, triples and normals at higher tiers |
| **Euler Graph Blitz** | `V − E + F = 2` for planar graphs, Platonic solids, trees, triangulations | Missing V/E/F, Platonic counts, triangulation formulas |

**Run mechanics**
- Default round is **5:00**; choose **3:00 Sprint**, **5:00 Blitz** or **10:00 Long haul** on the hub. Custom durations 10–1800 s are accepted by the API and by `#/marathons?mode=gauss&duration=300`.
- **Auto-check**: every answer field is bound to a letter badge (`A`, `B`, `C`, …). Press the letter to jump to that cell, `Tab`/`↑`/`↓` move between cells, `Enter` checks immediately — or on a fresh task the answer checks automatically 0.3 s after every cell holds a complete number/fraction/dot-minus value. **After a miss, auto-check pauses**: edit the answer and press `Enter` to check.
- **A miss is a hint, not a skip**: a wrong answer resets the combo, drops one tier (first miss), shows a vivid method hint and keeps the task open. A second miss reveals the worked answer and explanation while the task still waits for you. Retry solves earn +5 XP; first-try solves earn `10 + speed bonus (≤ +5) + combo bonus (0–3)`.
- **Adaptive tiers**: two first-try correct answers in a row promote you a tier; a miss drops one tier and resets the streak.
- **Playbook side panel**: every mode has four pages — **Example · Formulas · Algorithm · Refs** — flipped with `PageUp`/`PageDown` (or `[` / `]`, clickable tabs) and remembered per mode.
- **Momentum rail, tempo & accuracy**: each solved task lights a rail step (star milestones every 5); the side panel shows accuracy, average seconds per solved task, best combo and recent attempt bars.
- **Run report**: rank, first-try count, accuracy, best combo, average time, XP, tier targets, per-task-type skill split, task-by-task solved timeline, coach notes and a **worked review of every hinted task** with your answers, correct answer, hint and explanation.
- Personal bests, recent runs and aggregate totals persist in `localStorage`; XP feeds the main header and daily goal.

### 6. Exam Hall — timed mock papers with instant solutions & suggestions
Seven compact papers (8 questions each, 56 questions total), authored in classic exam styles and bundled as `server/data/exams.json` (including two additive papers merged from the aux pack):

| Paper | Time | Focus |
| --- | --- | --- |
| **Linear Algebra Midterm** | 30 min | Systems, 3×3 elimination, determinants, matrix products, rank, vectors, eigenvalues |
| **Number Theory Olympiad Set** | 35 min | Modular cycles, totient, Egyptian-fraction factoring, Legendre valuation, orders, factorials, digit bounds |
| **AMC / AIME Sprint** | 25 min | Symmetric algebra, divisor counting, counting, right-triangle inradius, primes, dice probability, triangle enumeration, mod-7 residues |
| **Calculus & Analysis Qualifier** | 30 min | Limits, product rule, definite integrals, closed-interval extrema, geometric series, limits, integration by parts, Maclaurin coefficient |
| **Discrete Math & Combinatorics** | 30 min | Subsets, pigeonhole, permutations, recurrences, trees, pairings, binomial probability, Fibonacci-style binary strings |
| **Trig, Complex & Geometry Checkpoint** | 25 min | Double-angle identities, quadrant signs, powers of complex numbers, quaternions/rotation, triangle & circle geometry, planar Euler counts |
| **MATH Level 4–5 Challenge** | 35 min | Competition number theory, combinatorics, trig identities, geometry and counting (MIT-licensed source attribution in `aux/extensions/NOTICE.md`) |

**How a paper works**
- Countdown timer with auto-submit at zero; finish early any time. Unchecked typed answers are still graded; blanks score 0.
- Question map shows current / correct / review / in-progress states.
- **Hint** button reveals one or two Socratic hints before you answer.
- **Check answer** calls the Rust grader: numeric answers accept integers, decimals, fractions (`2/9`) and unicode minus; multiple-choice accepts clicks or `A`–`D`/`1`–`4`. You immediately get:
  - correct/incorrect status with your answer vs. the correct answer,
  - a full **worked solution** (typeset fractions, matrices, determinants, cases, roots, integrals, sums…),
  - a **skill-specific suggestion** (what to check or what you did well).
- **Formula sheet** in the sidebar (collapsible sections per paper).
- **Final report**: score ring and rank, correct/answered/blank/time stats, topic-by-topic bars, personalised next moves (review skills + an actionable button that launches the matching blitz, interactive lab, calculus unit, visual recipe or auto quiz), and an expandable full review of every question with your answer, correct answer, worked solution and suggestion.
- Best score and attempts per paper persist in `localStorage`; XP = 10 per correct answer + 20 bonus for a perfect paper.

### 7. Interactive Labs — see it, drag it, drill it
Seven hands-on labs (`#/labs`, or `#/labs/{trig|complex|quaternion|geometry|graphs|numbertheory|linearalgebra}`) combine a live workbench with a drill room and a collapsible **mini-lesson** (big ideas, formulas, worked example, pitfalls) beneath each lab header:

- **Trig Lab** — unit circle + wave plotter with draggable θ, amplitude/frequency/phase sliders and auto-orbit. Drills: **Identities**, **Equations**, **Applications** (23 tasks). Formula card includes Pythagorean, sum/difference, double-angle and reciprocal identities.
- **Complex Lab** — Argand plane where dragging `z` and `w` shows `z·w` or `z÷w` (auto-fitting scale, angle arcs, polar readouts), plus function-map view (`z²`, `z³`, `1/z`, `z̄`, `z+1/z`). Drills: **Multiply**, **Divide**, **Modulus & powers** (24 tasks). Features Euler/De Moivre formulas and beautiful facts.
- **Quaternion Lab** — orbitable 3D sphere showing `q v q*` with rotation arc, angle/axis/vector controls, and a live Hamilton algebra table for two editable quaternions (sum, difference, `q·r`, `r·q`, conjugate, norms). Drills: **Add & subtract**, **Multiply**, **Rotation** (20 tasks). Fact cards cover `ℝ ⊂ ℂ ⊂ ℍ ⊂ 𝕆`, rotation relation, use-cases (graphics, robotics, Apollo, GPS/INS) and the S³ double cover / Hopf fibration.
- **Geometry Lab** — drag a triangle to reveal centroid, circumcentre + circumcircle, orthocentre + altitudes, incentre + incircle, medians, angle bisectors and Euler line with live side/angle/area/ratio metrics; segment-division plot with ratio presets; conic analyser (circle / ellipse / parabola / hyperbola with equation, centre, foci, eccentricity, asymptotes); plane workbench (normal, foot from origin, distance, orthonormal basis and new coordinates). Drills: **Triangle**, **Section**, **Curves**, **Plane** (30 tasks).
- **Graph Lab** — planar graph editor with presets (cycle, K4, cube, octahedron, wheel, tree), draggable vertices, click-to-toggle edges, live face colouring, dual graph and Euler readout `V − E + F = 2`; explains why the formula holds. Drills: **Euler formula**, **Platonic solids**, **Faces & duals** (21 tasks).
- **Number Theory Lab** — interactive modular-multiplication clock (change modulus/multiplier; follow the orbit of 1, cycle length, φ(m), gcd diagnostics) with presets, formula sheet, four beautiful facts, and **21 drills** merged from the aux pack across **Modular arithmetic**, **Divisors & primes**, and **Congruences & applications**.
- **Linear Algebra Lab** — live 2×2 linear-map workbench: drag four entries or pick presets (symmetric stretch, rotation, shear, stretch, reflection, Fibonacci matrix, area collapse) and watch the transformed grid, unit square, signed area/determinant, trace, eigenvalues and eigen-direction lines respond; real, repeated and complex eigenvalues/classification are reported live. **22 drills** cover **Determinants**, **Eigenvectors** and **Systems & inverses**, each updating the workbench where relevant.
- Four labs embed **aux animated explanations** in collapsible folds: Complex (`phasor-euler`), Geometry (`pythagoras-pieces`), Graphs (`euler-characteristic`) and Number Theory (`modular-clock`).

Every drill uses the shared runner: answers auto-check on the first attempt, a first miss shows a task-specific hint and keeps the task open (edit then press `Enter` to re-check; auto-check pauses after a miss), a second miss reveals the worked answer; first-try solves earn +10 XP and retry solves +5 XP. Lab drill XP feeds the main profile. Total lab content: **161 drills** across seven labs.

## Keyboard shortcuts

| Keys | Action |
| --- | --- |
| `1`–`8` | Practice · Calculus · Studio · Transform · Library · Marathons · Labs · Exams (outside active sessions) |
| `?` | Field guide: shortcuts + graph syntax |
| `Esc` | Close menus/modals · leave a blitz/quiz run · back to Labs hub |
| `A` / `Enter` | Quiz fields: focus the answer cell / check now; `Enter` advances after success; on a miss task stays open (`A`–`D` or `1`–`4` for choices) |
| `Space` | Play/pause animated sliders in Graph Studio; play/pause morph in Transform Lab |
| `N` / `/` | New expression line / focus the expression input (Studio) |
| `Enter` | Studio: add next expression line · Trainers: submit/continue · Blitz/Labs: check or advance · Exam Hall: check / next question |
| `A`, `B`, `C`… | Blitz: jump to the answer cell bound to that letter; Labs: pick a drill choice or field |
| `Tab` / `↑` `↓` | Move between answer cells in blitz vectors/matrices |
| `PageUp` / `PageDown` | Blitz side panel: Example · Formulas · Algorithm · Refs; Labs: reference formulas/facts |
| `A`–`D` or `1`–`4` | Pick a multiple-choice option in auto quizzes, daily mix, course tests, labs and exams |
| `H` | Toggle hint in Forge / Matrix Forge / Number Line |
| `R` / `G` / `+` `−` | Reset view / toggle grid / zoom where relevant |

**Blitz URL parameters**: `#/marathons?mode=gauss|det|products|gauntlet|trig|complex|quaternion|geometry|graphs` auto-starts a run; optional `&duration=300` sets the length. From the hub or UI the choices are 180 / 300 / 600 seconds.

## Rust backend API

The Rust crate (`server/`) uses **axum 0.8**, **tokio**, **serde/serde_json**, **rand 0.8** and **mime_guess** (all available in the local cargo cache; builds offline).

| Method & path | Purpose |
| --- | --- |
| `GET /api/health` | service info, exam count, available blitz modes |
| `POST /api/blitz/start` | `{mode, duration_secs?}` → `{session_id, mode, duration_secs, task}` |
| `POST /api/blitz/answer` | `{session_id, task_id, answer:[..], elapsed_ms?}` → grading (`correct`, `expected`, `explanation`), `hint`, `show_solution`, `attempts_on_task`, XP/combo, adaptive `next_task`; a miss keeps the same task active |
| `POST /api/blitz/finish` | `{session_id}` → summary (solved, first-try solved, accuracy, best combo, XP, per-kind split, targets, rank, coach) |
| `GET /api/exams` | list of exam summaries |
| `GET /api/exams/{id}` | public paper: metadata, formula sheet, questions (without answers) |
| `POST /api/exams/{id}/check` | `{question_id, answer}` → correctness, expected display, worked solution, suggestion |
| `POST /api/exams/{id}/submit` | `{answers:{qid: string}, elapsed_secs?}` → full diagnostic report + suggestions (routing to blitz, lab, calculus course or auto quiz) |

Server internals:
- `server/src/linalg.rs` — exact `Frac` arithmetic, **Bareiss fraction-free determinant**, exact **RREF / Gauss-Jordan unique solver**, matrix/vector/dot/cross products, numeric answer parser, unit tests.
- `server/src/blitz.rs` — adaptive task generators for all 9 modes and task kinds, session store (`Mutex<HashMap<…>>`), server-side timing, grading + hints + retry/solution flow, XP/combo, tier progression, summaries, quaternion-identity tests and generator consistency tests.
- `server/src/exams.rs` — bundled exam bank validation, question grading, report aggregation, topic drill mapping and suggestion synthesis, tests.
- `server/src/main.rs` — axum routes, API error handling, safe static file host with no-cache headers, CLI/env port configuration.
- `server/data/exams.json` — human-editable exam bank (7 papers / 56 questions: prompts, hints, solutions, suggestions, formula sheets, source context; merged from core + aux extras).

Static files are served from the project root. `/server/*`, `/src/*`, `/target/*`, `/tools/*` and `/aux/*` are blocked from static access. Web exercise content for labs/lessons/animations lives in `js/labs/*.js`, `js/animations/`, `js/quiz/`, `js/views/` and `js/views/marathons.js` (`PLAYBOOK`).

## Debug desktop app (`tools/lattice-tui/`) — addition for debugging
A separate, self-contained Rust terminal app + CLI + JSON data/tooling bundle for fast headless checks of the exercise engines. It is **not** part of the web stack (and is blocked from static serving) and does not replace anything in the browser UI.

```bash
cd tools/lattice-tui
cargo test --offline                 # 25 unit + 8 end-to-end CLI tests
cargo build --release --offline
./target/release/lattice             # TUI on a TTY
./target/release/lattice selftest    # audit data, generators, graders
./target/release/lattice blitz task quaternion --level 2 --seed 7 --show-answer
./target/release/lattice labs play trig --category identity
```

- From the repo root a convenience symlink `target -> tools/lattice-tui/target` lets you run `./target/release/lattice ...` (also used by `aux/extensions/build_data.py --validate`).
- It ships deterministic seeded blitz generators, CLI inspection/play commands (`blitz`, `exams`, `labs`, `data`), and its own JSON banks under `tools/lattice-tui/data/` (exported from the web banks/playbooks). See `tools/lattice-tui/README.md` for the full command reference.
- `aux/` contains auxiliary research, extra exam/lab JSON banks (`aux/extensions/`), the `aux/newversion/` content pack (14 animated explanations, 32 curated problems, lesson deep-dives, original previews), the `aux/polish/` content-quality audit + research pass (`audit_content.mjs`, `web_gold_problems.json`, `zen_study.html`) and helper scripts. The web app adopted the pack's animations (`js/animations/`), curated bank (`js/quiz/curated.js` + 4 gold problems in `curated_gold.js`), all 40 generators (`js/quiz/auxgen/` + `aux_bank.js`), 18 full lessons (`calc_course.js`/`extra_lessons.js` + `calc_lessons.js`/`lab_lessons.js`), the Number Theory Lab and two extra exam papers; `aux/` itself remains additive and optional.

## Expression syntax cheat-sheet

```text
y = 2 sin(x) + 1              f(x) = x^2 / 3              x = y^2 - 2
x^2/16 + y^2/9 <= 1           (x^2 + y^2 - 1)^3 - x^2 y^3 = 0
Orbit = (4 cos(t), 3 sin(t))  r = 3 cos(4θ)               P = (cos(3t), sin(2t))
A = (2, 1)                    Circle(A, 1.5)              Polygon(A, B, C)
Vector((0,0), (2,1))          Reflect(tri, Line(A, B))    Rotate(Petal, 60°, O)
a = 2                         b = 2a + 1
```

Operators: `+ - * / ^ !`, comparisons `= < > <= >=`, degrees `°`, implicit multiplication, absolute bars `|x|`. Constants: `pi`, `e` (unless redefined as a slider), `tau`, `phi`. Functions: `sin cos tan sec csc cot asin acos atan atan2 sinh cosh tanh asinh acosh atanh sqrt cbrt abs exp ln log log2 floor ceil round sign min max hypot pow mod gcd lcm`. Unicode `π`, `θ`, `²`, `³`, `×`, `÷`, `−`, `≤`, `≥` are normalized.

Reserved curve variables: `x`, `y`, `t` (parametric curves, `0 ≤ t ≤ 2π`), `theta`/`θ` (polar). Any other identifier can be defined as a numeric slider/constant.

## Project layout

```text
index.html                     app shell
css/styles.css                 design tokens (paper + midnight), layout, components (incl. Arena, Labs, workbench)
assets/fonts/                  self-hosted Manrope, Fraunces, JetBrains Mono
serve.py                       convenience launcher for the Rust web server
README.md

server/
  Cargo.toml / Cargo.lock      Rust crate (axum 0.8, tokio, serde, rand, mime_guess)
  src/main.rs                  axum routes + safe static host
  src/linalg.rs                exact algebra kernels + tests
  src/blitz.rs                 9-mode marathon engine + hints/retries + tests
  src/exams.rs                 exam bank, grading, reports + tests
  data/exams.json              7 exam papers, 56 questions with solutions/suggestions
  target/release/lattice-server  built binary (if compiled)

js/app.js                      header, hash router (8 routes), field guide, global keys
js/api.js                      fetch wrapper + offline guidance
js/store.js                    localStorage progress (XP, daily goal, streak, exam/blitz records)
js/arena-store.js              blitz mode metadata (9 modes), blitz/exam local records, totals
js/theme.js / icons.js / ui.js shared theming, icons, modals/toasts/color popovers
js/math/parser.js              tokenizer, parser, AST compiler, pretty-printer
js/math/world.js               MathWorld: expression classification, sliders, geometry engine
js/math/tex.js                 compact TeX-subset renderer (fractions, roots, matrices, cases, overlines, symbols)
js/graph/stage.js              shared DPR canvas stage, camera, pan/zoom, cartesian grid
js/graph/graph-canvas.js       functions, implicit, regions, param/polar, geometry, labels
js/graph/matrix-canvas.js      linear map stage with transformed grid + target ghost
js/graph/numberline-canvas.js  draggable number-line stage
js/data/presets.js             11 library recipes
js/quiz/core.js                seeded RNG, fraction/format helpers, grading, mistake diagnosis
js/quiz/calculus.js            7-unit course metadata + 46 core procedural calculus generator families
js/quiz/banks.js               all subject pools, registry, Daily Mix, curated helpers, Problem of the Day support
js/quiz/probability.js         8 procedural probability & counting families
js/quiz/inline.js              interactive inline Quick check widget (deep-dive lessons)
js/quiz/inline_checks.js       mapping of 18 deep lessons → 2 generated check questions each
js/quiz/paths.js               7 guided learning paths / 43 connected steps
js/quiz/curated.js             32 curated “interesting problems” from aux/newversion
js/quiz/curated_gold.js        4 additional curated calculus archetypes from the aux/polish research pass
js/quiz/auxgen/                40 procedural generators copied from aux/newversion
js/quiz/aux_bank.js            adapter: aux tasks → shared schema, mapped into subject pools + Linear Algebra
js/quiz/linearalgebra.js       5 new procedural LA families (det 3×3, inverse entry, reciprocal eigen sum, matvec, 2×2 system)
js/quiz/calc_lessons.js        deep-dive calculus lesson enrichments merged into CALC_UNITS
js/quiz/calc_course.js         12 full calculus deep-dive lessons (aux/newversion course pack)
js/quiz/extra_lessons.js       6 full beyond-calculus lessons (aux/newversion course pack)
js/quiz/course-store.js        calculus course progress (lattice.course.v1)
js/quiz/runner.js              shared quiz runner (auto-check, hints, slip diagnosis, worked reveal, timed summary)
js/animations/                 14 interactive animated explanations (copied from aux/newversion)
js/views/{trainer,quiz,paths,calculus,studio,transform,library,marathons,exams,labs}.js  (calculus.js also renders the 18-lesson deep-dive library)
js/trainer/                    six visual trainers + session helpers (legacy daily.js kept unused)
js/labs/{drill,shared,lessons,trig,complex,quaternion,geometry,graphs,numbertheory,linearalgebra}.js  lab workbenches, mini-lessons + drill banks
css/animations.css             scoped animated-explanation styles (linked after styles.css)
tests/quiz.test.mjs            Node test suite for generators, grading, curriculum + course store

tools/lattice-tui/             standalone debug TUI/CLI (see its README.md)
aux/                           optional research, extra JSON banks, aux/newversion content pack and helper scripts
```

## Making it your own

- **New recipes**: add an entry to `PRESETS` in `js/data/presets.js` (title, blurb, category, `view`, `autoplay`, `items`). It appears automatically in Library, Studio recipes and home.
- **New exam questions / papers**: edit `server/data/exams.json` (or regenerate through your own script) and rebuild the server. The server validates unique ids, question types and answer indices at startup. Topics automatically map to drill suggestions in `drill_for_topic` (`server/src/exams.rs`).
- **New blitz tasks / modes**: add a generator in `server/src/blitz.rs`, return an `InternalTask` with `data`, `answer_shape`, `fields`, `expected` and `explanation`, then add it to the mode pools and `kind_label`; add meta to `js/arena-store.js`, playbook + preview + task display to `js/views/marathons.js`, and optional CSS. The debug TUI shares the same engine conventions and can be extended in `tools/lattice-tui/src/blitz.rs`.
- **New lab drills / mini-lessons**: add tasks to `TASKS`/`TRIG_TASKS` in `js/labs/{trig,complex,quaternion,geometry,graphs,numbertheory,linearalgebra}.js` (choice or numeric with hint/solution/explain); add a lab card in `js/labs/shared.js` + `js/views/labs.js`; edit lesson cards in `js/labs/lessons.js`.
- **New guided paths / quick checks**: edit `PATHS` in `js/quiz/paths.js` (step kinds `deep`, `unit-test`, `final`, `lab`, `trainer`, `blitz`, `quiz`, `exam`, `problem` map automatically to existing progress records); map a deep lesson to two generator ids in `js/quiz/inline_checks.js`.
- **New procedural quiz generators**: add `{id, gen(rng, level)}` functions in `js/quiz/banks.js` (or `js/quiz/calculus.js` for course units) using `numericQuestion`/`choiceQuestion` from `core.js`, with `topic`, `subtopic`, `hints`, `solution`, `explain` and `mistakes` values/reasons; add to `RAW_BANKS`/`CALC_GENERATORS`. Curated gems live in `js/quiz/curated.js`.
- **New trainers or visual trainers**: add entries to `js/trainer/data.js` and views similar to `js/trainer/mental.js` / `forge.js`.
- **Calculus units/tests**: edit `CALC_UNITS`, `CALC_GENERATORS` and `CALC_FINAL` in `js/quiz/calculus.js` plus the animation/lesson mapping in `js/views/calculus.js`; unit tests and the final pick up the new families automatically.
- **Theme**: colours live in CSS custom properties (`:root` / `[data-theme="midnight"]`) and `CANVAS_THEMES` in `js/theme.js`.

## Verification notes

- `cargo test --offline --manifest-path server/Cargo.toml`: **13 tests** covering exact determinants (2×2–4×4, row swaps), exact unique-solution Gauss-Jordan, products, numeric/fraction parsing, generated task consistency across all 9 modes and tiers, quaternion basis identities, grading, hint/retry/second-miss session flow, adaptive combo/tier behaviour, exam bank validation (7 papers / 56 questions), exam checking/reports and fraction answers.
- `node --test tests/quiz.test.mjs`: **20 tests** fuzzing every procedural (including all 40 adapted aux families, new linear algebra and 8 probability/counting families) and curated family across levels/seeds (valid schema, no duplicate/answer-equal mistakes, hints/solutions/reasons, no double-sign TeX artifacts such as `--`, `+-` or `\cdot-`), seed determinism/variation, mixed-quiz procedural majority + curated cap, Daily Mix (10 tasks, 8–10 rotating domains, 2 curated gems, no plain arithmetic), probability/linear-algebra exact answers, mistake-specific diagnosis (including targeted hints), TeX renderer additions, 18-lesson deep-dive integrity/animation links, 18 lessons × 2 inline-check generator links, 7 guided-path validity, Problem-of-the-Day determinism and deep-lesson completion persistence + course-store mastery/test/final persistence.
- `aux/newversion` pack selftests: `node aux/newversion/generators/selftest.mjs` (1,000 generated tasks + 32 curated + 18 lessons + 14 animations OK) and `node aux/newversion/integrations/selftest_integrations.mjs` (96 mistake diagnoses OK).
- Auto-check pause verified in Chromium across all three engines: **Auto Quiz** (first-try auto-check works; after a miss, pressing Enter without an edit does not resubmit, editing to a complete correct answer waits indefinitely for Enter/Check, then Enter solves with retry XP), **Lab drills** (edited answer waits 750 ms+ with no auto-check; Enter solves), and **Blitz** (post-miss form submit without edit is blocked; edited complete cells do not auto-submit after 750 ms; text says auto-check is paused).
- Deep-dive library verified in Chromium: hub strip + 18 lesson cards in 2 groups/10 modules; calculus deep dive mounts its animation and renders 6 sections/3 worked examples/3 mistakes; extra lesson renders with tools/practice CTAs; unit sheets link to their matching deep dives; lab mini-lessons link to the full deep dives for all 6 mapped labs; embedded quick checks work (wrong → diagnosis/hint → second miss worked answer → edit + Enter) and solving both auto-marks the lesson complete and persists.
- Chromium verification: home (8 nav links, 7 guided-path cards, 7 lab cards, 9 blitz cards, 7 exam cards, 6 trainers, procedural strip + Problem-of-the-Day card; no topbar overflow at 1000 px), Auto Quiz builder (12 topics incl. curated, Linear Algebra, Probability & Counting; 147 procedural + 36 curated; seeded generation; aux-adapter, LA, probability and gold-problem quiz rendering; wrong answer → slip diagnosis + hint kept open → auto-check pauses → edit + Enter → summary → fresh-seed retry with no duplicate listeners), Daily Mix, all seven Calculus unit lessons with animations (1–2 canvases each, merged deep-dive formulas/ideas, 75 generator families), calculus practice (10 tasks), unit test (12 tasks, 20:00 timer, failed-attempt summary + weak-family report persisted), final (16 tasks, 40:00 timer, unit-title topic breakdown, review, persisted final store), 18-lesson deep-dive library with mark-complete persistence/progress badges, inline quick checks (XP recorded) and lab full-lesson links, progressive-disclosure practice-family folds and curated-problem links, Guided Paths hub/detail with live inferred progress and next-step highlighting, all seven labs including Number Theory Lab (clock orbit, tab switch, drill solve, aux animation), Linear Algebra Lab (live workbench presets updating determinant/eigenvalues/classification, drill solve, mini-lesson + full-lesson link) and animation folds in Complex/Geometry/Graphs, plus Graph Studio, Transform, Library, Marathons, Exam Hall (7 cards) and preserved trainers — zero console errors.
- Debug TUI/CLI (`tools/lattice-tui/`): **25 unit + 8 end-to-end CLI tests** pass; `selftest` green over 9 blitz modes × 3 tiers, 5 exam papers / 40 questions, 5 labs / 118 drills and 36 playbook pages (merged aux banks remain available through `--data aux/extensions/out` → 7 papers / 56 questions, 6 labs / 139 drills).

LocalStorage keys: `lattice.progress.v2`, `lattice.theme`, `lattice.arena.duration`, `lattice.arena.playbook.*`, `lattice.blitz.v1`, `lattice.exams.v1`, `lattice.course.v1` (includes deep-lesson completion), `lattice.daily.attempt.v1`. Clear site data to reset everything.

### Content & source notes

- Exam problems are original/curated variants written in the style of widely studied public exam traditions and textbooks (Strang/Lay/OpenStax linear algebra, classic AMC/AIME/olympiad number theory techniques, AP Calculus BC/first-year calculus, Rosen/AoPS discrete mathematics), plus two additive papers (`labs-checkpoint`, `math-level5-challenge`) and the Number Theory Lab drill bank merged from **`aux/`** (see `aux/extensions/NOTICE.md` for MATH dataset provenance/licence).
- The 36 curated “interesting problems” (32 from the pack + 4 gold archetypes), 40 procedural generators, 18 full lessons, 6 lab mini-lessons, deep-dive calculus lesson content and 14 interactive animated explanations come from the **`aux/newversion/`** auxiliary content pack (with additional original Lattice material: Linear Algebra Lab, Probability & Counting banks, guided paths and inline checks); the live copies are `js/quiz/curated.js`, `js/quiz/auxgen/` (+ `aux_bank.js` adapter), `js/quiz/calc_course.js`, `js/quiz/extra_lessons.js`, `js/labs/lessons.js`, `js/quiz/calc_lessons.js`, `js/animations/` and `css/animations.css`.
- Prompts, hints, solutions and curated content are rendered by the bundled TeX-subset renderer (`js/math/tex.js`). Fonts are self-hosted under the SIL Open Font License (Fraunces, Manrope, JetBrains Mono).
