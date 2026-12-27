# Architecture — Lattice

Zero-build browser app + Rust API/static server. State lives in `localStorage` and in-memory Rust sessions.

---

## 1 · System map

```text
                    ┌──────────────────────────── index.html ───────────────────────────┐
                    │  #app  →  .topbar (nav · streak · XP · theme · help)              │
                    │          #view-root  +  #modal-root  +  #toast-root              │
                    └───────────────────────────────────┬──────────────────────────────┘
                                                        │ hashchange
                                      ┌─────────────────▼─────────────────┐
                                      │ js/app.js  router + field guide   │
                                      │ 8 routes · global keys 1–8, ?, Esc│
                                      └─────────────────┬─────────────────┘
        ┌─────────────┬─────────────┬─────────────┬─────┴───────┬─────────────┬─────────────┐
        ▼             ▼             ▼             ▼             ▼             ▼             ▼
   Practice       Calculus       Studio       Transform      Library     Marathons     Labs · Exams
   trainer.js     calculus.js    studio.js    transform.js   library.js  marathons.js   labs.js · exams.js
        │             │             │             │             │             │             │
        ├─ daily/quiz │             │             │             │             │             ├─ labs/*.js
        ├─ paths      ├─ runner ────┤             │             │             │             │  + DrillRunner
        ├─ trainers   ├─ inline     │             │             │             │             └─ /api/*
        └─ home       └─ animations │             │             │             └─ /api/blitz/*
                        │             ▼             ▼             ▼
                        │       math/world + graph/stage, graph-canvas, matrix-canvas, numberline-canvas
                        ▼
                 quiz engine + stores (below)
```

```text
 Engines                         Stores (browser)                 Backend (Rust axum)
 ───────                         ────────────────                 ───────────────────
 quiz/banks.js ──┐               store.js                         server/src/main.rs
 quiz/calculus.js├─ QuizRunner ─▶  lattice.progress.v2             ├─ /api/health
 quiz/core.js ───┘   (runner.js)   XP · streak · daily · modes   ├─ /api/blitz/* ─▶ blitz.rs
 quiz/inline.js ──▶ InlineCheck    │                              ├─ /api/exams/* ─▶ exams.rs
 quiz/paths.js ───▶ views/paths    ▼                              └─ static host ──▶ / (root)
 animations/* ────▶ mountAnimation  arena-store.js                   blocked: server, src, target, tools, aux
 labs/drill.js ───▶ DrillRunner     lattice.blitz.v1 · exams.v1
 labs/*.js ───────▶ lab views       course-store.js
                                    lattice.course.v1
                                    theme.js → lattice.theme
                                    daily attempt → lattice.daily.attempt.v1
```

---

## 2 · Modules

| Area | Files | Role · key exports |
| --- | --- | --- |
| Shell | `index.html`, `css/styles.css`, `css/animations.css` | App mount points; tokens (`paper` / `midnight`), layout, components, calm focus layer, animation styles. |
| Router | `js/app.js` | Hash router (`practice`, `calculus`, `studio`, `transform`, `library`, `marathons`, `labs`, `exams`), nav, help modal, global keys, `navigate()`. |
| Focus | `js/focus.js` | Ref-counted `enterFocus()` / `leaveFocus()` → `body.focus-mode`; hides chrome during active sessions. |
| Stores | `js/store.js`, `js/arena-store.js`, `js/quiz/course-store.js` | `recordAnswer`, `recordSession`, `recordBlitzResult`, `recordExamResult`, `getState`, `dayProgress`; blitz/exam bests; unit mastery, test/final records, deep-lesson state. |
| UI kit | `js/ui.js`, `js/icons.js`, `js/theme.js`, `js/api.js` | `esc`, `toast`, `openModal`; SVG `icon`; theme tokens + canvas palette; `apiGet` / `apiPost` / `ApiUnavailableError`. |
| Math | `js/math/parser.js`, `world.js`, `tex.js` | Expression parser/compiler; `MathWorld` items, sliders, geometry; TeX-subset renderer (`renderMathText`, `renderInlineMathText`). |
| Graph | `js/graph/stage.js`, `graph-canvas.js`, `matrix-canvas.js`, `numberline-canvas.js` | DPR canvas stage, camera, pan/zoom; function/implicit/region/parametric/polar plots; matrix map; number-line drag stage. |
| Data | `js/data/presets.js` | 11 editable Library recipes. |
| Quiz core | `js/quiz/core.js` | Seeded RNG, fractions, `numericQuestion`, `choiceQuestion`, `diagnoseMistake`, `questionAnswerCorrect`, `parseNumericAnswer`. |
| Quiz banks | `js/quiz/banks.js`, `calculus.js`, `calc_lessons.js`, `curated.js`, `curated_gold.js`, `auxgen/*`, `aux_bank.js`, `linearalgebra.js`, `probability.js` | 147 procedural + 36 curated families; topic registry; `generateQuestions`, `generateDailyMix`, `generateQuestionById`, `getCuratedProblem`. |
| Quiz runtime | `js/quiz/runner.js`, `inline.js`, `inline_checks.js` | `QuizRunner`: auto-check → hint → second-miss worked answer → continue/typed solve → summary. `mountInlineCheck`: lesson-embedded 2-question check. |
| Content | `js/quiz/calc_course.js`, `extra_lessons.js`, `paths.js` | 12 calculus deep dives, 6 beyond-calculus lessons, 7 guided paths. |
| Animations | `js/animations/index.js` + `core.js`, `calculus.js`, `extra.js` | 14 interactive canvas/SVG explanations; `mountAnimation(id, root, opts)` returns disposer. |
| Views | `js/views/trainer.js`, `quiz.js`, `paths.js`, `calculus.js`, `labs.js`, `exams.js`, `marathons.js`, `studio.js`, `transform.js`, `library.js` | Route mount functions `mount*(root, ctx)`; return cleanup. |
| Trainers | `js/trainer/data.js` + `forge.js`, `systems.js`, `matrix.js`, `numberline.js`, `mental.js`, `numbertheory.js`, `common.js` | 6 visual training grounds; `TRACKS`, `MODES`, question generators. |
| Labs | `js/labs/shared.js`, `lessons.js`, `drill.js`, `trig.js`, `complex.js`, `quaternion.js`, `geometry.js`, `graphs.js`, `numbertheory.js`, `linearalgebra.js` | 7 lab workbenches; `LABS`, `labHeader`, mini-lesson folds, `DrillRunner`; 161 drills. |
| Server | `server/src/main.rs` → `lattice-rs/crates/engine` | Axum routes + static host; shared engine crate provides exact kernels, 9 blitz modes, exam grading/reports (canonical `lattice-rs/data/exams.yaml`: 7 papers / 56 questions). |
| Debug | `tools/lattice-tui/` | Standalone Rust TUI/CLI for headless engine checks; consumes the same `lattice-engine` crate and canonical YAML banks. |
| Tests | `tests/quiz.test.mjs` | 20 Node tests: generators, grading, lessons, paths, store, TeX, no double-sign. |
| Aux | `aux/` | Research, packs, audits, prototype previews. Additive; blocked from static serving. |

---

## 3 · Interaction maps

### 3.1 Active task (Auto Quiz / Daily Mix / Calculus / POTD)

```text
Builder / route
  └─▶ new QuizRunner(root, {questions, meta, timerSeconds?, asideHTML?, onAnswer?, onFinish?, onBack?, onRetry?})
        └─▶ start()
              ├─ body.focus-mode  (enterFocus)
              ├─ loadQuestion() ─▶ renderQuestion()
              │     input ─▶ handleInput → scheduleAuto (first try only, 340 ms)
              │     Enter / Check ─▶ submitNumeric()
              │     click / A–D / 1–4 ─▶ submitChoice()
              │        ├─ correct ─▶ finishCorrect()
              │        └─ miss ─▶ registerMiss() → specific diagnosis + one nudge
              │                     └─ 2nd miss ─▶ worked answer + Continue
              │                                    finishRevealed() ─▶ finishCorrect({revealed})
              ├─ next() ─▶ loadQuestion()
              └─ finish() ─▶ onFinish(result) → renderSummary() → onRetry / onBack
                    └─ destroy() → leaveFocus()
```

- `recordAnswer()` fires on every submission → XP, daily goal, streak, mode counters.
- Feedback precedence: specific slip diagnosis → targeted next step → hint fallback; never stacked.
- Focus shell: topbar hidden, aside hidden, single 720 px column; `H` hint, `Enter` check/continue, `Esc` confirm-leave.

### 3.2 Calculus course

```text
#/calculus (hub)
  ├─ Continue ─▶ unit lesson
  │     ├─ animation mountAnimation(id, slot)
  │     ├─ Deep dive link ─▶ #/calculus/lessons/:lessonId
  │     ├─ Practice ─▶ QuizRunner (10 Q) ──▶ course-store.recordPractice()
  │     └─ Unit test ─▶ QuizRunner (12 Q · 20:00) ──▶ recordUnitTest() → pass ≥ 70%
  ├─ Lesson library ─▶ 18 deep lessons → InlineCheck → setDeepLessonComplete()
  └─ Final ─▶ QuizRunner (16 Q · 40:00) ──▶ recordFinalExam() → pass ≥ 70%

course-store ─▶ unitMastery / courseCompletion ─▶ hub rows, progress bars, certificate
store.js     ─▶ XP / daily goal / streak
```

Unit practice pools `getTopicGenerators('calculus')` filtered by `g.unit`. Tests/final reuse same runner with `timerSeconds`.

### 3.3 Deep lesson + quick check

```text
lesson page
  ├─ animation (if mapped)
  ├─ sections/examples (first open, rest folded)
  ├─ mountInlineCheck(host, {questions: LESSON_CHECK_IDS[id], onAllDone})
  │     miss → diagnosis → second miss worked answer → Continue / correct
  │     all done → setDeepLessonComplete(id) → progress badges
  └─ practice panel → unit / lab / Auto Quiz / curated problem
```

### 3.4 Guided paths

```text
PATHS[] step {kind, id, href}
  stepDone(step) reads stores directly:
    deep → course-store        lab / trainer / blitz / quiz / problem → store.modes
    unit-test / final → course-store   exam → arena-store
  pathProgressFor(path) → done[], %, next step → cards + detail view
```

No separate progress store; completing the linked experience advances the path.

### 3.5 Labs

```text
#/labs hub → lab card → mount*Lab(root, ctx, meta)
  labHeader(meta) → back · title · tagline · mini-lesson fold
  workbench (canvas/SVG + controls) ⇄ readouts
  DrillRunner(container, {mode, accent, onVisual})
    task → auto-check → hint/wrong → second miss worked answer → next
    answer → store.recordAnswer() + onVisual(task) updates workbench
  optional animation fold → mountAnimation()
```

### 3.6 Exam Hall

```text
Hub ──GET /api/exams──▶ cards (best score from arena-store)
Card ─▶ #/exams/:id ──GET /api/exams/:id──▶ player
  focus-mode on · timer · question map · formula sheet
  check answer ──POST /api/exams/:id/check──▶ solution + suggestion
  finish ──POST /api/exams/:id/submit──▶ report (topics, next moves, review)
        └─▶ saveExamAttempt() → arena-store + store.recordExamResult()
```

### 3.7 Marathon arena

```text
Hub (duration 180 / 300 / 600 s) ──POST /api/blitz/start──▶ task
  focus-mode on · playbook tabs (Example/Formulas/Algorithm/Refs) · tier ladder
  answer cells ──POST /api/blitz/answer──▶ grade · hint · next task
  finish/timeout ──POST /api/blitz/finish──▶ summary + review
        └─▶ saveBlitzRun() → arena-store + store.recordBlitzResult()
```

### 3.8 Home

```text
renderHome()
  hero (orbit canvas) ─▶ Daily Mix / Auto Quiz / Calculus
  today strip ─▶ deterministic POTD (CURATED_GEM_IDS[hash(day)]) ─▶ 1-question QuizRunner
  study cards ─▶ quiz builder · calculus hub · paths hub
  explore cards ─▶ labs · marathons · exams
  training grounds ─▶ six trainer mounts
  store subscription updates daily ring, start label, solved counts
```

---

## 4 · State & persistence

| Key | Writer | Shape / use |
| --- | --- | --- |
| `lattice.progress.v2` | `store.js` | `xp`, `solved`, `attempts`, `dayStreak`, `daily {date,xp,goal,answered}`, `modes {mode:{solved,attempts,best}}` |
| `lattice.course.v1` | `quiz/course-store.js` | `units{id:{solved,firstTry,bestTestPct,testPassed,subtopics}}`, `final`, `deepLessons`, `history` |
| `lattice.blitz.v1` | `arena-store.js` | blitz `bests`, `runs`, `totals` |
| `lattice.exams.v1` | `arena-store.js` | exam `bests`, attempts |
| `lattice.theme` | `theme.js` | `paper` / `midnight` |
| `lattice.arena.duration` | `views/marathons.js` | preferred blitz seconds |
| `lattice.arena.playbook.*` | `views/marathons.js` | last playbook tab per mode |
| `lattice.daily.attempt.v1` | `views/quiz.js` | Daily Mix retry counter |

Data flow: **event → engine → store writer → `emit()` → subscribed views**. No backend database; clearing site data resets progress.

---

## 5 · Design & focus

- **Palette**: CSS variables in `:root` (`paper`) and `[data-theme="midnight"]`; graph palettes in `theme.js`; `color-mix()` for tints.
- **Type**: Fraunces (display/serif prompts), Manrope (UI), JetBrains Mono (inputs/math meta); self-hosted in `assets/fonts/`.
- **Calm layer** (appended in `css/styles.css`, `js/focus.js`):
  - Active sessions add `body.focus-mode` → hides `.topbar`; `.quiz-aside` hidden; quiz column ≤ 720 px.
  - Task anatomy: quiet header (back · title · rail · `n of m` · timer) → kicker → serif prompt → inline answer + Check → hint/tip row → one feedback block → Next/Continue.
  - Feedback: one border-left block; diagnosis or hint; worked answer opens only on 2nd miss; Continue solves as retry (+5 XP).
  - Home: compact hero + Today strip + 3 study cards + 3 explore cards + trainer grid.
  - Calculus hub: quiet header + path rows; lesson: intro → ideas → example → animation → pitfalls; formulas/weak spots in aside.
  - Deep library: content kept; 2nd+ examples folded; further reading/tools folded.
  - Labs hub: compact cards; drill card uses same feedback/hint grammar.
  - `prefers-reduced-motion` disables animation/transition durations.
- **Themes**: `toggleTheme()` sets `data-theme` + `<meta theme-color>`, emits `themechange`; canvases read `canvasColors()`.

---

## 6 · Extension points

| Want to add… | Touch… |
| --- | --- |
| Route/view | `ROUTES`, `ROUTE_TITLES`, nav in `js/app.js`; new `js/views/<view>.js`; import in router. |
| Procedural quiz family | Add `{id, gen(rng, level)}` using `numericQuestion`/`choiceQuestion`; register in `RAW_BANKS` (`banks.js`) or `CALC_GENERATORS` (`calculus.js` with `unit`). |
| Curated problem | Append def in `js/quiz/curated.js` (`gen()` returns live task schema); 36 count auto-updates. |
| Lesson | Unit sheet → `js/quiz/calc_lessons.js`; full deep dive → `calc_course.js` / `extra_lessons.js`; inline check map → `inline_checks.js`. |
| Animation | Object in `js/animations/{calculus,extra}.js` `{id,topic,title,blurb,prompt,mount(root)}`; style in `css/animations.css`. |
| Lab | Card in `labs/shared.js`; mount in `views/labs.js`; workbench + tasks in `labs/<id>.js`; mini-lesson in `labs/lessons.js`. |
| Guided path | Append steps to `PATHS` in `quiz/paths.js`; kinds map to stores automatically. |
| Exam paper/question | Edit canonical `lattice-rs/data/exams.yaml` (`schema: lattice.exams`, `version: 1`); rebuild/restart Rust server. |
| Blitz mode | Shared engine `lattice-rs/crates/engine/src/blitz.rs`; UI meta in `arena-store.js`; playbook/UI in `views/marathons.js`. |
| Trainer | Metadata/generator in `trainer/data.js`; view in `trainer/*.js`; map in `views/trainer.js`. |
| Recipe | `PRESETS` in `js/data/presets.js`. |

---

## 7 · Quality gates

```bash
node --test tests/quiz.test.mjs                              # 20 tests
cargo test --offline --manifest-path lattice-rs/Cargo.toml   # shared engine + core + server tests
node aux/polish/audit_content.mjs                            # content audit (generators, curated, lessons, exams)
node aux/newversion/generators/selftest.mjs                  # pack selftest
node aux/newversion/integrations/selftest_integrations.mjs   # integration selftest
```

See `docs/API.md` for HTTP contracts and `docs/COURSES.md` for content map.
