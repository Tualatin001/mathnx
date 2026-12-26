# Integration modules for the main Lattice app

Generated, schema-compatible bridges between `aux/newversion/` and the live app
(`js/quiz/*`, `js/labs/*`). Everything here is additive; no core files were edited.

## Files

| File | What it is | Verified with |
| --- | --- | --- |
| `curated_bank.js` | 32 curated “interesting problems” as generator definitions matching `js/quiz/core.js` (`numericQuestion`/`choiceQuestion`): prompts, 3 hints, worked solution, insight, per-mistake numeric values (`{value,tag,reason,hint}`) or per-choice reasons. 13 calculus, 4 number theory, 4 geometry, 2 graphs, 1 complex, 1 quaternion, 7 patterns (combinatorics/probability/linear algebra). | `node aux/newversion/integrations/selftest_integrations.mjs` → 96 mistake diagnoses + all canonical answers pass through the app's `parseNumericAnswer`, `questionAnswerCorrect`, `diagnoseMistake`, and `renderMathText`. |
| `lab_lessons.js` | `LAB_LESSONS` cards for `trig`, `complex`, `quaternion`, `geometry`, `graphs`, `numbertheory` in the same lesson shape as `CALC_UNITS[].lesson` (`intro`, `bigIdeas`, `formulas`, `example:{title,steps}`, `pitfalls`) plus `LAB_ANIMATIONS` mapping (`complex → phasor-euler`, `geometry → pythagoras-pieces`, `graphs → euler-characteristic`, `numbertheory → modular-clock`). | TeX formulas/steps rendered through `renderInlineMathText`. |
| `calc_lessons.js` | `CALC_UNIT_LESSON_ENHANCEMENTS`: enriched lesson objects for the 7 `CALC_UNITS` ids (`limits`, `derivatives`, `applications`, `integrals`, `techniques`, `series`, `odes`) built from the 12-lesson deep course: fuller hooks, 5 big ideas, 4–9 formulas, worked example steps, up to 6 pitfalls, animation ids, and deep-dive lesson ids. Shape-compatible with `js/quiz/calculus.js` unit.lesson. | TeX commands checked against `js/math/tex.js`. |
| `selftest_integrations.mjs` | Node self-test against the app's own quiz helpers and renderer. | passes. |

## How to merge (suggested, minimal diffs)

### 1. Curated interesting problems into Auto Quiz / Daily Mix

```sh
cp aux/newversion/integrations/curated_bank.js js/quiz/curated.js
# then change its first import line to:  import { numericQuestion, choiceQuestion } from './core.js';
```

In `js/quiz/banks.js`, after the `BANKS` map is built (after the calculus loop around line 1600):

```js
import { CURATED_BANK_DEFS } from './curated.js';
// ...
for (const def of CURATED_BANK_DEFS) {
  (BANKS[def.topic] ||= []).push(def);
}
```

That makes all 32 curated problems appear in `getTopicGenerators`, `allGenerators()`
and therefore in Auto Quiz pools automatically (they generate fresh IDs each time and
carry `meta.curated = true`). Two options for Daily Mix:

- **Gentle**: in `generateDailyMix`, replace 2 of the 10 procedural slots with
  `rng.sample(CURATED_BANK_DEFS, 2).map(d => d.gen(rng, 2))` so every daily mix has two
  non-routine gems. (Or filter by topic diversity.)
- **Explicit**: add a `curated` topic entry to `QUIZ_TOPICS` + `BANKS.curated = CURATED_BANK_DEFS`
  so users can choose “Interesting problems” as its own quiz topic.

Curated defs ignore the `level` argument (fixed difficulty from the source bank) — worth
mentioning in the builder UI; optionally add `meta.difficultyLabel`.

### 2. Lab lesson cards (lessons for the 6 labs)

```sh
cp aux/newversion/integrations/lab_lessons.js js/labs/lessons.js
```

Then in each lab view (`js/labs/trig.js`, `complex.js`, `quaternion.js`, `geometry.js`,
`graphs.js`, `numbertheory.js`) add a collapsible `<details>` card (similar to the existing
formula/fact cards) that renders:

- `intro` via `renderMathText`, `bigIdeas` as a list, `formulas` via `renderInlineMathText`,
  `example.steps` as an ordered list, `pitfalls` as a short list.
- The existing animated-explanation fold already mounts `phasor-euler`, `pythagoras-pieces`,
  `euler-characteristic`, `modular-clock`; `LAB_ANIMATIONS` is the canonical mapping if you
  want a single source for those ids.

This gives every lab a short “Learn” section to complement its workbench and drills (and the
Trig card is authored here since the aux pack had no trig lesson).

### 3. Deep-dive calculus lessons (optional enrichment)

```sh
cp aux/newversion/integrations/calc_lessons.js js/quiz/calc_lessons.js
```

Merge per unit, e.g. in `js/quiz/calculus.js` after `CALC_UNITS`:

```js
import { CALC_UNIT_LESSON_ENHANCEMENTS as ENH } from './calc_lessons.js';
for (const unit of CALC_UNITS) {
  if (ENH[unit.id]) unit.lesson = { ...unit.lesson, ...ENH[unit.id] };
}
```

or show them as a “Deep dive” tab under each unit lesson instead of replacing the current
tight lessons. Fields match the existing lesson renderer; extra fields
(`animations`, `deepDiveLessons`) can be ignored or used to render links to the full 12-lesson
course in `aux/newversion/course/calculus_course.js` / `lesson_preview.html`.

### 4. Sync the latest animation fixes (tiny)

`js/animations/` was copied from the pack at 15:58; three small fixes landed afterwards in
`aux/newversion/animations/`:

- `calculus.js` — `limit-approach` arrows now point/have arrowheads along the secant line
  toward the hole (old version drew odd horizontal segments).
- `extra.js` — `modular-clock` cycle list no longer appends a stray ellipsis to short cycles;
  `phasor-euler` shows `e^(iθ)` instead of raw `e^{iθ}` in canvas/readout text.
- `animations.css` unchanged (identical to `css/animations.css`).

```sh
cp aux/newversion/animations/calculus.js js/animations/calculus.js
cp aux/newversion/animations/extra.js js/animations/extra.js
```

Optional: also copy `aux/newversion/animations/index.html` + `tools/build_preview.py` if you
want the standalone gallery; not needed for the app.

## QA findings in the live app's new quiz code (for the main agent)

Fuzzing 9,600 generated questions across all 9 topics × 3 levels × 40 seeds through
`generateQuestions` + `parseNumericAnswer` / `questionAnswerCorrect` / `diagnoseMistake` /
`renderMathText` found everything structurally sound except two unsupported TeX commands in
`js/quiz/banks.js` (js/math/tex.js renders unknown commands as literal upright text):

- `js/quiz/banks.js:621,625` — `\bar w` renders as “barw” because `\bar` is not in the
  renderer. Replace with `w^*` (or define `\bar` in `js/math/tex.js`).
- `js/quiz/banks.js:935` — `\mapsto` renders as “mapsto”; replace with `\to` (or add
  `mapsto: '↦'` to `SYMBOLS` in `js/math/tex.js`).

Suggested quick fix: add `bar`, `overline`, `mapsto` support in `js/math/tex.js` (or patch
the two strings). An earlier `ode-stability` double-sign solution (`y--3`) was already fixed
by the time of the latest check.

## Rebuild these integration files after editing aux content

```sh
python3 aux/newversion/tools/build_lattice_integrations.py
node aux/newversion/integrations/selftest_integrations.mjs
```

## Status snapshot (16:04)

- Main app already adopted: 14 animations into `js/animations/` (3 fixes to sync above),
  `modular-clock` in Number Theory Lab, `phasor-euler` in Complex Lab,
  `pythagoras-pieces` in Geometry Lab, `euler-characteristic` in Graph Lab, and the Number
  Theory Lab drill bank from `aux/extensions`.
- Still additive/uncopied: `curated_bank.js` (32 curated interesting problems),
  `lab_lessons.js` (6 lab lesson cards), `calc_lessons.js` (deep-dive lesson enrichments),
  and the 12-lesson + 6-lesson preview/course JSON in `aux/newversion/course/`.
