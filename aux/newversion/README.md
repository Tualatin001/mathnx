# MathNX new-version content pack (`aux/newversion/`)

Additive material for the “new version” brief — **more lessons, tasks, interesting problems and
vivid animated explanations**, **procedural auto-quiz generation**, **mistake-specific hints &
feedback**, and a **full calculus practice course**. Nothing under `js/`, `server/`, `css/`,
`index.html` or `README.md` was modified. Everything here is standalone, dependency-free ESM /
JSON / CSS and can be copied or imported incrementally.

## What is inside

| Path | Contents | Status |
| --- | --- | --- |
| `course/calculus_course.{json,js}` | **Calculus, Made Visible** — a 12-lesson course in 4 modules (limits → derivatives → applications → integrals → techniques → series → differential equations → capstone). Each lesson: hook, objectives, 4–6 teaching sections (concept / formula / procedure / insight / caution / story), animated-explanation link, 3–4 worked examples with steps/takeaway, common mistakes + exact fixes, practice mapping (generator ids + curated problem ids), recap, further reading, links to existing app tools. | complete, validated |
| `course/extra_lessons.{json,js}` | 6 enrichment lessons mapped to existing labs: modular arithmetic, Euler's formula, eigenvectors, quaternions & 3D rotation, geometry/Pythagoras, planar graphs & Euler's formula. | complete, validated |
| `animations/` | **14 interactive canvas animated explanations** + shared CSS + registry (`mountAnimation(id, root)`); each has play/pause, sliders, live readouts, “think first” prediction prompt, theme-aware colours, reduced-motion respect, cleanup. Gallery: `animations/index.html` (served) or standalone `animations/preview.html` (double-click). | browser-verified (all cards render, controls exercised, no console errors) |
| `generators/` | **40 deterministic procedural generators**: 29 calculus (limits, derivatives/rules, implicit/log, FTC, tangent/motion, optimization, related rates, integrals, u-sub, area, Riemann, average, volume, geometric/Taylor/convergence series, differential equations, MVT) + 11 cross-topic (modular powers/inverses/CRT, complex powers/roots/modulus, quaternion rotation, 2×2 determinant/eigen trace, Euler faces, point–plane). Every task has a hint ladder, worked solution, insight, and **mistake-specific diagnosis** (numeric wrong-value matchers or per-option feedback). Deterministic from `(generator, seed)`. | selftest passes 1,000 generated tasks (25 seeds × 40) |
| `generators/index.js` | Registry + helpers: `generateTask(id, seed)`, `generateQuiz({seed,count})`, `gradeTask(task, raw)`, `canonicalAnswer(task)`, `listGenerators()`. | ready to import |
| `generators/daily_mix.js` | `buildDailyQuiz({seed, count:8, curatedCount:2})` — replaces basic arithmetic warm-ups with a multi-topic mix of procedural tasks + 2 curated “aha” problems; guarantees topic variety and no plain arithmetic tables. | selftest passes |
| `problems/interesting_problems.{json,js}` | **32 curated interesting problems** across calculus, number theory, combinatorics, probability, geometry, complex numbers, linear algebra, quaternions and graphs. Each: hooks, 3 staged hints, worked solution, “why it's interesting” insight, **per-mistake feedback values/options**, tags, animation link where relevant. | answers independently re-checked; selftest passes |
| `lesson_preview.{html,js,css}` | Reference integration UI: sidebar course/lesson navigation, progress, TeX-rendered lessons, embedded animations, worked examples, common mistakes, live procedural/curated task player (staged hints, mistake feedback, second-miss worked solution), interesting daily mix modal, theme toggle. | browser-verified end-to-end |
| `tools/build_preview.py` | Rebuilds self-contained `animations/preview.html`. | — |
| `integrations/` | Schema-compatible bridges for the live app: `curated_bank.js` (32 curated problems as Lattice quiz generators), `lab_lessons.js` (lesson cards for 6 labs + `LAB_ANIMATIONS`), `calc_lessons.js` (deep-dive lesson enrichments for the 7 CALC_UNITS), `selftest_integrations.mjs`, and `integrations/README.md` with merge instructions + QA notes. | integration selftest passes (96 mistake diagnoses) |
| `RESEARCH_LESSONS_ANIMATIONS.md` | Sources/repos/apps to borrow from for lessons, animations, interesting problems, procedural banks, and learning-design principles. | — |

## Try it now

From the repo root:

```sh
# 1) Full lesson + practice preview (served, because it imports js/math/tex.js and ESM modules)
python3 -m http.server 8765 --bind 127.0.0.1
# open http://127.0.0.1:8765/aux/newversion/lesson_preview.html
# deep links: #/calculus/calc-limits · #/extra-topics/nt-modular

# 2) Standalone animation gallery (no server needed)
xdg-open aux/newversion/animations/preview.html

# 3) Generator/problem/course self-test
node aux/newversion/generators/selftest.mjs

# 4) Rebuild the standalone animation gallery after edits
python3 aux/newversion/tools/build_preview.py
```

Screenshots/verification during the authoring pass: `lesson_preview.html` renders all lessons,
mounts the animation per lesson, runs generated + curated tasks, opens the daily mix modal, switches
theme, marks lessons complete, and shows zero JS exceptions; the animation gallery renders all 14
canvases and survives every button/slider interaction; the content selftest checks 1,000 generated
tasks, all 32 curated problems, all 18 lessons and all 14 animation references.

## Task schema (unified for generated + curated)

```js
{
  id, generator, source: 'generated' | 'curated',
  type: 'numeric' | 'choice',
  topic, skill, difficulty, level, tags: [..],
  prompt,                 // TeX subset compatible with js/math/tex.js renderMathText
  expression,             // optional plain monospace line
  answer,                 // numeric value (number) or correct index for choice
  display,                // pretty answer string
  tolerance,              // numeric tolerance (default 1e-5; curated irrationals set explicitly)
  fields: [{label}],      // numeric input label(s)
  options, correctIndex, optionFeedback, // choice tasks
  hints: [..],            // staged hints (2–4)
  solution,               // worked solution (renderMathText)
  insight,                // why it works / durable takeaway
  mistakes: [             // mistake-specific feedback
    { value, label, feedback, hint },   // numeric: matches a common wrong number
    { option, label, feedback, hint }   // choice: index of wrong option
  ],
  animation, minutes      // curated problems only (optional)
}
```

`gradeTask(task, raw)` returns `{ correct, value, chosenIndex, expected, feedback, hint, label }`.
The intended UI loop (implemented in `lesson_preview.js`, matching Lattice's existing drill UX):
first miss → show the specific `feedback` + `hint`, keep task open; second miss → reveal worked
`solution` while keeping the task open; solve → +XP / next.

## Recommended integration into the app (incremental, no core rewrite)

1. **Lessons route** (`#/lessons` or integrate into Practice homepage):
   copy `course/*.js` into e.g. `js/lessons/data/` (or load the JSON through the existing server
   static host), and borrow the rendering structure from `lesson_preview.js` / CSS tokens from
   `lesson_preview.css` + `css/styles.css` TeX rules. Render text with the existing
   `renderMathText` / `renderInlineMathText` from `js/math/tex.js` — no new math renderer needed.
2. **Animations**: copy `animations/{core,calculus,extra,index}.js` into `js/lessons/animations/`
   and append `animations/animations.css` to the stylesheet (or link it). Mount with
   `mountAnimation(animationId, el)`; it reads the app's `--ink/--paper/--accent/…` CSS variables
   and reacts to `data-theme` changes automatically. Start with the 12 calculus lessons; the 6
   extra lessons link to existing labs/workbenches. The 14 ids map 1:1 to lesson `animation.id`s.
3. **Procedural auto-quiz**: import `generators/index.js`. For lesson practice and adaptive daily
   practice, use `generateTask(id, seed)` with `gradeTask` — no server round-trip is needed, and
   same seed reproduces the task (matching the deterministic ethos of the existing engines).
   The existing `js/trainer/daily.js` can be switched to `buildDailyQuiz()` (or have
   `generateDailyQuestions` return `buildDailyQuiz(...)` with adapted field names) to cut basic
   arithmetic and start every daily session with a multi-topic interesting mix. If you want
   server-side generation/XP accounting too, the pure generator formulas are straightforward to
   port to `server/src/blitz.rs`; but the JS modules are complete and already tested.
4. **Mistake-specific feedback**: render `gradeTask(...).feedback` and `.hint` in the existing
   drill feedback card; `result.label` gives a compact misconception title (“Forgot the factor 2”,
   “Used f′·g′”, “Reversed numerator order”, …). `gradeTask` first checks correctness with
   tolerance, then matches common wrong answers/options so slightly mis-rounded correct answers
   are still accepted.
5. **Interesting problems / daily**: curated problems are normalised by
   `buildDailyQuiz`/`normalizeProblem`; expose them as a “problem of the day” card or mix 2 per
   daily session. Their `mistakes` entries give per-question feedback just like generators.
6. **Progress/XP suggestion**: store `lesson:<id>:complete`, per-generator solved/attempted counts
   and daily mix history; award e.g. +20 XP on lesson completion, +10 first-try procedural,
   +15 curated problem. Existing `store.js` can keep the same profile shape by namespacing modes
   (`lesson:calc-limits`, `gen:limit-factor`, `daily:mix`).
7. **Keep preserved features**: existing Studio, Transform, Library, Marathons, Exam Hall, Labs
   and trainers stay untouched; this pack adds content alongside them and links to their routes
   from lesson cards (`tools` arrays in the course JSON). The auxiliary Number Theory Lab in
   `aux/extensions` is TUI-oriented; for the web app, the modular lesson + generators already
   cover that ground without touching `server/` or `data/`.

## Verification commands

```sh
node aux/newversion/generators/selftest.mjs
# MathNX content selftest: OK ✓
# 40 generators · 1000 generated tasks checked (25 seeds each)
# 32 curated interesting problems
# 12 calculus lessons + 6 extra lessons
# 14 animated explanations

python3 aux/newversion/tools/build_preview.py
# standalone aux/newversion/animations/preview.html
```

Browser smoke tests used Chromium CDP against `animations/preview.html` and
`lesson_preview.html` (all 14 canvases non-blank, every control exercised, zero exceptions).

## Notes / non-goals

- No external dependencies, network calls, fonts, images or video files; animations are Canvas/SVG
  drawn live with `requestAnimationFrame` and `ResizeObserver`.
- `lesson_preview.js` imports the app's `js/math/tex.js` by relative path for the preview only; for
  shipping, copy the lesson modules into the app tree so imports resolve to `../math/tex.js`.
- The preview is a reference integration, not a replacement for the main app's router; the main
  agent should decide route names, XP rules and how much of the UI to adopt.
- Content is written in the TeX subset supported by `js/math/tex.js` (verified by rendering every
  lesson/problem string and checking for unknown commands).
