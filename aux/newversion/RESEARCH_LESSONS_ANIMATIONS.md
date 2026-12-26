# Research — lessons, animated explanations & interesting problems

Companion to `aux/RESEARCH.md`. Focused on the new-version brief: more lessons, procedural tasks,
interesting problems, mistake-specific feedback, and vivid animated explanations.

## 1. Open calculus courses & problem sets (curriculum + exercise inspiration)

| Source | Link | Licence / notes | What to borrow |
| --- | --- | --- | --- |
| **OpenStax Calculus Vol. 1–3** | <https://openstax.org/subjects/math> · repo <https://github.com/openstax/osbooks-calculus-bundle> | CC BY-NC-SA 4.0; CNXML + MathML; exercises/labs in book | Chapter ordering for a full course, formula boxes, “try it” checks; we already use OpenStax-style structure in `calculus_course`. |
| **Active Calculus** (Boelkins et al.) | <https://activecalculus.org/> | Free/open textbook (CC BY-NC-SA, check current) | Activity-first lessons: preview activity → concept → examples → exercises. Great model for “predict first, then animate/derive.” |
| **CLP Calculus** (UBC: CLP-1/2/3 + problem books) | <https://personal.math.ubc.ca/~CLP/> | Free/open; problem books with solutions | Tons of worked problems and conceptual questions; good for expanding calculus generator/drill pools. |
| **MIT OCW 18.01 / 18.02** | <https://ocw.mit.edu/courses/18-01sc-single-variable-calculus-fall-2010/> | CC BY-NC-SA | Lecture sequence, problem sets, exam-style mixed questions, “related rates/optimization” classics. |
| **APEX Calculus** | <http://www.apexcalculus.com/> | Free/open textbook | Clean definitions/theorem/example formatting; exercises with answers; curve-sketching checklists. |
| **Paul's Online Math Notes** | <https://tutorial.math.lamar.edu/> | Free web notes | Practical step-by-step procedures and warnings — great for “common mistakes” wording and generator design. |
| **Calculus Made Easy** (Silvanus P. Thompson, 1910) | <https://www.gutenberg.org/ebooks/33283> | Public domain | Intuition-first prose (“what is a derivative really?”), metaphors for infinitesimals; useful for hooks and facts. |
| **3Blue1Brown — Essence of Calculus** | <https://www.3blue1brown.com/topics/calculus> · source <https://github.com/3b1b/videos> | Videos CC BY-NC-SA? code MIT (Manim); check per repo | The gold standard for **vivid animated explanations** (secant→tangent, area/derivative coupling, Taylor series). Our 14 animations follow its prediction-first, visual-limit style. |
| **BetterExplained — Calculus** | <https://betterexplained.com/articles/a-calculus-analogy-integrals-derivatives-and-periodic-functions/> | Free articles | Intuition analogies, “math as a language” framing; nice for insight boxes. |
| **Khan Academy** | <https://www.khanacademy.org/math/calculus-1> | CC BY-NC-SA (content) | Granular skill ladder + hint ladders; combined with our procedural generators this gives mastery-style pacing. |
| **Mathigon** | <https://mathigon.org/> | Free interactive courses | Polished step-by-step interactive storytelling; inspiration for layout and “one idea per screen.” |
| **Seeing Theory** (Brown) | <https://seeing-theory.brown.edu/> | Free visual probability textbook | Visual-first explanations, sliders and animated distributions (for future probability modules). |
| **Setosa.io / Explorable Explanations / Distill** | <https://setosa.io/ev/> · <https://explorabl.es/> · <https://distill.pub/> | Various open licences | Best practices for interactive explanations: one control per idea, live readout, immediate feedback, “explore then explain.” |

## 2. Animation & interactive-math repos to reference / reverse-engineer

- **3b1b/manim** & **ManimCommunity/manim** — <https://github.com/3b1b/manim> · <https://github.com/ManimCommunity/manim> (MIT): programmatic math animation; rich scene ideas and easing choices. Overkill as a runtime dependency for Lattice, but scene scripts in `3b1b/videos` are a goldmine for what to visualize and how to stage it.
- **Motion Canvas** — <https://github.com/motion-canvas/motion-canvas> (MIT): TypeScript animation framework with timeline/live preview; useful patterns for generator-based animation and time scrubbing.
- **Mafs** — <https://mafs.dev/> (MIT, React): interactive math graphs with draggable points/sliders; clean UX reference for live coordinates/slopes/areas.
- **Function Plot** — <https://github.com/mauriciopoppe/function-plot> (MIT): declarative function plotting (derivatives, secants, integrals) — good for comparing our Canvas primitives.
- **JSXGraph** — <https://jsxgraph.org/> (LGPL/AGPL dual? check) and **MathBox** — <https://github.com/unconed/mathbox> (MIT): dynamic geometry/3D math visuals; reference for geometry & 3D rotation scenes.
- **D3** — <https://d3js.org/> (ISC): scales/shapes/interpolation; we avoid the dependency but borrow the idea of explicit scales + data joins.
- **GeoGebra / Desmos** (apps, not open source): UX references for graph/geometry manipulation; the existing Lattice Studio/Transform/Labs already cover their core interactions.
- **Euclidea** — <https://euclidea.app/>: gamified compass-and-straightedge construction; inspiration for geometry puzzle progression.
- **Zetamac / Alcumus / Brilliant** UX lessons for training loops:
  - **Zetamac** (<https://arithmetic.zetamac.com/>): 2-minute configurable drills, immediate score, next-problem flow.
  - **AoPS Alcumus** (<https://artofproblemsolving.com/alcumus>): adaptive difficulty + interleaved review; difficulty adjusts from accuracy.
  - **Brilliant** (<https://brilliant.org/courses/>): one-concept-per-screen, visual intuition before formula, frequent retrieval checks.

## 3. Procedural problem generation & mistake-specific feedback

- Our `aux/newversion/generators/` is inspired by **MATH** (curated interesting problems) and procedural-template traditions. Additional sources for generator families:
  - **DeepMind Mathematics Dataset** — <https://github.com/google-deepmind/mathematics_dataset> (Apache-2.0): 54 procedural modules; great taxonomy for scaling generator coverage (arithmetic, algebra, calculus, comparison, measurement, numbers, polynomials, probability, sequences).
  - **Khan `khan-exercises`** — <https://github.com/Khan/khan-exercises> (framework MIT, exercises CC BY-NC-SA): HTML/JS generators with hints and wrong-answer feedback; study how each exercise defines a problem-type, variable ranges, and answer forms.
  - **WeBWorK OPL** — <https://github.com/openwebwork/webwork-open-problem-library> (CC BY-NC-SA 3.0 badge): algorithmic PG problems with answer checkers and hints.
  - **IMathAS / MyOpenMath** — <https://github.com/drlippman/IMathAS> · <https://www.myopenmath.com/docs/introquestionwriting.html>: randomised variables, answer formats, per-question feedback patterns.
- **Mistake-specific feedback design**:
  - A numeric task should carry a small set of *computed wrong values* (e.g. forgot chain factor, product-rule “f′g′”, sign flip) and a matching misconception label, feedback and next-step hint — implemented in `gradeTask` (`mistakes: [{value,label,feedback,hint}]`).
  - Choice tasks are even richer: every distractor is authored as a specific misconception (`deriv-choice-rules`, `series-convergence` in this pack) with its own explanation. This is the closest analogue of a human tutor diagnosing *why* an answer is wrong.
  - Keep feedback actionable: name the slip, explain why, give the smallest next step; reveal the worked solution only after the second miss (matches Lattice's existing hint/keep-open/second-miss flow).

## 4. Learning-design principles applied in the pack

1. **Predict → observe → explain**: each animation has a “Think first” prompt before Play; learners commit to a prediction before manipulating. (Mayer's multimedia principles: generative activity, segmenting, learner control.)
2. **One idea per screen / lesson section**: lessons alternate concept → formula → procedure → insight → caution → story, with 2–3 worked examples.
3. **Worked examples + fading**: examples show explicit steps; practice immediately follows with fresh numbers, then interspersed curated non-routine problems (interleaving).
4. **Mastery & retrieval**: daily mix cuts trivial arithmetic and blends topics; per-miss misconceptions feed the next hint/review.
5. **Learner control for animations**: every animation exposes Play/Pause + scrubbing/sliders + live numeric readouts (not passive video); interactions survive resize and theme changes.
6. **Dual coding**: visuals, formulas, and concise captions reinforce each other; captions update live with current values.
7. **Desirable difficulty**: interesting problems (e.g. ladder, river fence, 13–14–15 circumradius, i^i, 120° quaternion) are non-routine but solvable with the lesson toolkit.
8. **Immediate, specific feedback**: misconception labels + targeted hints > generic “wrong”; second miss reveals full solution while keeping the task open.

## 5. Sources for interesting problem curation

- **MATH dataset** (MIT; already used in `aux/extensions`): levels 4–5 numeric-answer subsets.
- **AoPS Wiki / AMC / AIME / Putnam archive** (<https://kskedlaya.org/putnam-archive/>): classic competition style; our 32-problem bank includes original variants inspired by these traditions (ladder, fence, telescoping series, Monte Carlo-style expectation, Catalan paths, etc.).
- **Project Euler** (<https://projecteuler.net/archives>): number theory/combinatorics gems for an “Euler corner”.
- **NRICH** (<https://nrich.maths.org/>) and **Open Middle** (<https://www.openmiddle.com/>): rich, multiple-approach problems; good for future “explain your reasoning” prompts.
- **OpenStax / Active Calculus / CLP problem sets**: standard calculus applications and mixed review.

## 6. Quick copy/reference checklist for the main agent

- Animations: copy `aux/newversion/animations/` modules + CSS; mount via `mountAnimation`; ids are stable and map to lessons.
- Lessons: copy `course/*.js` (or load copied JSON) and render with `js/math/tex.js`; reuse `lesson_preview.js` layout/interaction patterns if helpful.
- Generators: copy `generators/*.js`; call `generateTask` / `gradeTask`; run `selftest.mjs` after any edit.
- Problems: copy `problems/interesting_problems.js`; mix into daily/lab/problem-of-day.
- Daily practice: replace basic arithmetic mix with `buildDailyQuiz` (8 tasks, 2 curated + 6 procedural across topics).
- Keep existing labs/marathons/exams/studio intact; link lessons to them via the `tools` arrays.
