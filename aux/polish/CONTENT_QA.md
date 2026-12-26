# Content quality audit — “keep only the best”

Automated audit: `aux/polish/audit_content.mjs` → `aux/polish/content_audit_report.json`.
Snapshot: 21:42 (commit `61c6995` + working tree). Scope: all registered procedural generators,
32 curated problems, 25 lessons (7 unit + 18 deep-dive), 56 exam questions, 14 animations.

## Automated result (accurate counts from direct generator sampling)

- **179 procedural generator families**; **3,222 generated questions** checked directly
  (each family × 6 seeds × levels 1–3) through the app's own `parseNumericAnswer`,
  `questionAnswerCorrect`, `diagnoseMistake` and `renderMathText`.
- **0 structural failures**: every canonical numeric answer accepted; every numeric mistake
  value distinct from the answer and diagnosed; every choice has ≥2 unique options, a valid
  correct index, and a reason per option; no family without any specific diagnosis.
- **15 content warnings**, all one issue: double-minus TeX in `la-det-3x3` solutions:
  `2\cdot0--1\cdot0`, `-1(1\cdot1--3\cdot1)`, etc. Cause:
  `js/quiz/linearalgebra.js:60` builds `solution` by interpolating raw signed integers into
  arithmetic without parentheses. **Fix:** wrap negative factors (`texNumWrap` style:
  `(${x})` or `\left(${x}\right)`) and render products as
  `a(ei − fh) − b(di − fg) + c(dh − eg)` with explicit `− (…)` terms, or substitute the numeric
  minor values directly (as the next part of the sentence already does). Add a test asserting
  no `--`, `+-`, `\cdot-` patterns in generated solutions.
- **32 curated problems**: all answers verified, 96 mistake diagnoses checked through the app's
  helpers; prompts 42–212 chars, solutions 102–475 chars, every problem 3 hints and 3 mistake
  values/option reasons. **Quality verdict: keep all 32** (no factual errors, no ambiguous
  answers, no unsupported TeX). They are clean and non-routine.
- **56 exam questions across 7 papers**: no unsupported TeX, no duplicate prompts, every numeric
  display agrees with its answer, every choice index valid, every question has hints and both
  suggestion strings. Two papers (`labs-checkpoint`, `math-level5-challenge`) are the aux
  additions; both validate through `server` tests.
- **25 lessons**: no unsupported TeX or broken markup found; word counts 675–846 for deep-dive
  lessons (5–6 sections, 3–4 examples). Content is solid but **too much is shown at once** in the
  unit lesson merge (see below).
- **14 animations**: all render non-blank, every control exercised with zero JS exceptions
  (earlier Chromium CDP smoke), all mapped to lessons/labs.

## Real quality-of-experience / material issues to fix

### 1. Double-sign TeX in `la-det-3x3` (P0 content bug)

- `js/quiz/linearalgebra.js:60` — 15+ double-sign patterns across random seeds
  (`a\cdot0--1\cdot0`, `2\cdot0--1\cdot0`, `\cdot1) + (-1)(1\cdot2--2\cdot1)`).
  In rendered math `0--1` reads as a confusing double minus; wrap negatives or use numeric minors.
- The `tag`/`reason` mistakes in the same function are fine.

### 2. Formula cards & pitfalls are overloaded after the deep-dive merge

`js/quiz/calc_lessons.js` merged our 12 deep lessons into the 7 `CALC_UNITS` on top of the
existing tight lessons, concatenating lists. This is the main content-clutter problem for the
course:

| Unit | Big ideas | Formulas (now) | Pitfalls (now) | Generator families in aside |
| --- | --- | --- | --- | --- |
| limits | 5 | 4 (good) | 3 | 11 |
| derivatives | 5 | **9** (includes prose “Leibniz: … suggests a ratio…”, “Prime: …”, “both terms matter”) | **6** | **17** |
| applications | 5 | **7** (prose: “Concave up when…”, “Rolle’s theorem is…”, etc.) | **6** | 11 |
| integrals | 5 | **7** (3 prose statements with no math/just rules) | **6** | 11 |
| techniques | 5 | 5 | **6** (last two are volume pitfalls from another lesson: “Forgetting π…”, “Reversing top and bottom”) | 9 |
| series | 5 | 6 (3 are prose statements) | 4 | 9 |
| odes | 5 | 5 | 4 | 7 |

**Fix:** keep the tight unit lesson as the visible default and move the deep-dive detail behind
the existing “Deep dive” link. Cap each unit at ≤5 formulas and ≤3 pitfalls; formulas should be
math, not sentences:

- derivatives (5): power, product, quotient, chain, `(sin, cos, exp, ln)` table in one line.
- applications (4): tangent/normal, `v=s′`, `a=s″`, MVT formula (move concavity/Rolle to big
  ideas).
- integrals (4): FTC parts, power/antiderivative, properties (linearity/bounds), u-substitution.
- techniques (4): u-substitution, integration by parts, improper `p>1` threshold, one identity.
- series (4): geometric sum, p-series threshold, Taylor/Maclaurin definition, alternating error.
- odes (4): `y= y0 e^{kt}`, cooling shift, logistic, separable/Euler.

Also hide the full generator-family list in the lesson aside (17 raw ids like
`aux-deriv-choice-rules` are implementation detail). Replace with a `What you'll practice` fold
or a 4–6 word summary.

### 3. Duplicate / overlapping generator families (reduce default pools, keep best)

179 families is more than a learner can benefit from; several pairs cover the same skill. The
aux pack and native banks both contribute (e.g. `calc-deriv-poly` + `aux-deriv-poly`,
`calc-lim-factor` + `aux-limit-factor`, `calc-deriv-product` + `aux-deriv-product`,
`calc-int-poly` + `aux-integral-poly`, `calc-ode-growth` + `aux-diffeq-growth`,
`calc-series-geom-infinite` + `aux-series-geometric`, `calc-series-convergence` +
`aux-series-convergence`, `nt-crt` + `aux-nt-crt`, `cx-roots-unity` + `aux-complex-roots-unity`,
`quat-rotation-angle` + `aux-quat-rotation-angle`, `graph-euler-faces` +
`aux-graph-euler-count`, …). In the calculus course this yields 75 families across 7 units
(derivatives alone has 17) and 11–17 generator names listed in every unit sidebar.

**Recommendation (“keep only the best”):**

- For each overlapping skill pick the family with the best mistake-specific coverage and
  cleanest prompt (usually the aux adapter has richer labelled hints/diagnoses; native families
  are also good). Keep the other in code if you want reproducibility, but remove it from
  default `BANKS` pools / course practice pools / sidebars.
- Target **~6–8 best families per unit** (≈45–55 total for calculus) and ~4–8 per other topic.
  Hide the raw family list from learners.
- Curated gems are a separate pool; keep them out of ordinary topic lists except capped (25%)
  or under “Interesting Problems”.

### 4. Internal / meta wording in learner-facing copy (remove)

Grep `aux` in UI source shows internal references still visible:

- `js/views/trainer.js:219` — “A curated, non-routine problem from the **auxiliary content pack**”
- `js/views/quiz.js:94` — “from the **aux/newversion bank**”
- `js/views/calculus.js:173` — “from the **aux visual pack**”; `:714` — “Built from the
  **aux/newversion course pack**”
- `js/labs/complex.js:137`, `js/labs/geometry.js:183`, `js/labs/graphs.js:256`,
  `js/labs/numbertheory.js:484` — fold summary “(aux visual pack)”

Replace with learner language: “hand-picked challenge”, “animated explanation”, nothing about
paths/packs in the UI. (README/developer comments can keep provenance.)

### 5. Seed string / internal ids exposed in task chrome

`runner.js` header eyebrow includes `SEED LATTICE-…`; card top shows slugified subtopic ids
(`aux deriv choice rules`). Hide both from the task face; show seed only in the summary or an
“Options” fold (useful for reproducibility but not while solving).

### 6. Missing coverage / additions — only 4 truly worthwhile additions

After parsing CLP-1, Active Calculus and MIT OCW (see `WEB_SOURCING.md`), only **four** archetypes
not already represented in the 32-problem curated bank earned a place in the gold set
(`web_gold_problems.json`, original variants, verified):

1. **shadow-tip** — related rates with similar triangles (answer 9/4 m/s = 2.25). Our bank has
   ladder/snowball/ripple but no shadow classic.
2. **open-box** — maximize volume from a 12×12 sheet (answer 128 cm³). Classic optimization;
   complements river-pen/x+2y=12.
3. **washer-volume** — revolve region between y=x and y=x² about x-axis (K = 2/15). Adds washers
   to our disk volume (`solid-revolution`).
4. **polar-petal** — area of one petal of `r = 2cos(3θ)` (K = 1/3). Fills the parametric/polar
   unit gap in curated problems.

Use them as featured/replacement gems (bring curated total to 36) or fold into unit 7 practice;
do **not** bulk-import CLP/MATH/WebWork — the existing 32 + 4 are stronger than a large noisy
bank. The rest of the web material belongs in Further Reading, not in the task pool.

### 7. Problem-of-the-Day rotation & curated surface

All 32 curated are good, but random rotation can surface an easier problem on day one
(`average-sin`, `optimize-x2y`, `heron-13-14-15`). Suggest an editorial rotation of the **16
crown-jewel problems** for Problem of the Day / featured cards, while keeping all 36 browsable:

`ladder-slide`, `river-pen`, `x-x-derivative`, `ln-integral`, `taylor-sin-degree`,
`frobenius-5-7`, `squares-mod-24`, `catalan-5`, `expected-max-two-dice`, `coupon-6`,
`golden-diagonal`, `circle-lens`, `reflection-path`, `i-to-i`, `quaternion-body-diagonal`,
`cooling-coffee`, `shadow-tip`, `open-box`, `washer-volume`, `polar-petal`.

### 8. Lesson depth vs. reading load

Deep-dive lessons are 675–846 words / 5–6 sections / 3–4 examples / 3–4 mistakes. The writing is
clean, but for “smooth elegant study-flow”:

- Keep deep dives as optional reading, not the default on every unit.
- On the deep-dive page, open only the first worked example; fold the rest.
- Collapse Further Reading and More Practice into `<details>`; keep one primary CTA at the end
  (`Practice this idea` → appropriate quiz/lab).
- Trim duplicate “pitfalls” both in the unit lesson and the deep dive (the unit lesson already
  has pitfalls).

### 9. Manual math checks passed

Spot-checked formulas/examples in all 7 unit lessons, 18 deep dives, 32 curated solutions, and
the 4 new gold additions (also numerically verified in Python: shadow 2.25, box 128, washer
2π/15, polar π/3). No mathematical errors found beyond the `la-det-3x3` formatting issue.

## Suggested “Golden Path” data set (keep prominent, hide the rest)

- **Course**: 7 units × tight lesson (4–6 formulas/3 pitfalls) → one animation → 8–10 adaptive
  practice → unit test; 12 calculus deep dives + 6 beyond-calculus lessons as optional library.
- **Daily**: 8–10 tasks from ~40 core generator families + 2 curated gems; no plain arithmetic.
- **Auto Quiz default**: Mixed / Standard / 10; topics collapsed to 5 primary + More; advanced
  options folded; curated gem cap 25%.
- **Labs**: 6 labs, workbench + Learn fold + drills; one flagship animation each.
- **Reference/Exam Hall**: as-is; 7 papers is already plenty — avoid adding more before the core
  flow is calm.
