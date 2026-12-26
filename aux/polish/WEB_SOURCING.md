# Web sourcing — parsed sources, selection criteria & what to keep

User brief: “parse the web immensely but keep only the best data for our course.” This pass
parsed / inspected the open sources below, extracted problem archetypes and quality signals, and
kept only **4 additions** that fill real gaps in the existing 32-problem curated bank.

## Sources parsed / inspected this pass

| Source | Access / parsed | Licence | What it gave us | Keep? |
| --- | --- | --- | --- | --- |
| **CLP-1 problem book** (UBC: Feldman, Rechnitzer, Yeager) | Downloaded `clp_1_dc_problems.pdf` (2.08 MB) from <https://personal.math.ubc.ca/~CLP/CLP1/>; `pdftotext -layout` → 29,905 lines of exercises across limits, derivatives, applications, integrals, ODEs. Each section has staged Stage 1/2/3 exercises with hints/answers/solutions in the full book. | CC BY-NC-SA 4.0 | Structure of a huge exercise bank (staged difficulty, conceptual Stage 1 → computational → challenge). Archetypes for related rates, optimization, volume washers, ODE modelling. | **Reference only** — do not bulk-copy. Curated 3 of 4 gold additions were checked against its topic coverage (shadow related rates, open-box optimization, washer volume). |
| **Active Calculus 2nd ed.** (Matt Boelkins) | Fetched `frontmatter.html` (150 KB) and section 1.1 page (302 KB HTML, PreTeXt; 51 exercise/activity nodes on one section page) from <https://activecalculus.org/single/>. | Open textbook (check current CC licence terms on site) | Activity-first sequencing: **Preview Activity → concept → examples → Exercises**; WebWork-backed exercise embeds; good “predict first” culture matching our animations. | **Pedagogical reference**; take the preview-activity pattern and polar-area coverage ideas (gold: polar petal). |
| **MIT OCW 18.01SC Single Variable Calculus** | Fetched course + Problem Set 1 pages (session map + PSET PDF resource links); problem sets with solutions authored by Jerison/Mattuck. | CC BY-NC-SA 4.0 | Session-by-session topic map (1A graphing … 1J trig, chain rule, implicit, higher derivatives); problem sets emphasize conceptual + mixed questions. | **Reference / Further Reading**; use to cross-check our unit ordering and calculus archetype coverage. |
| **MATH dataset** (Hendrycks et al.) | Previously parsed via Hugging Face datasets-server API; 12,500 competition problems, numeric answer filter. Already used for `math-level5-challenge` exam (8 rows, MIT licence). | MIT (dataset card) | Competition-level numeric gems across number theory/counting/geometry/precalc. | **Already in course**; don't add more bulk — 8 exam questions + 32 curated is enough. |
| **OpenStax Calculus / Algebra / Contemporary Math** | Previously inspected via GitHub CNXML repos (MathML/CNXML, exercises behind `#exercise` embeds). | CC BY-NC-SA 4.0 | Formula sheets/fact boxes; curriculum scope check. | Reference only; our formulas were re-authored concise. |
| **Khan `khan-exercises` / Perseus**, **WeBWorK OPL**, **IMathAS / MyOpenMath** | Inspected in earlier research pass (`aux/RESEARCH.md`). | MIT framework / CC BY-NC-SA content / mixed | Generator patterns, hint ladders, randomised templates. | Reference only (no runtime/engine import). |
| **Project Euler / AoPS / NRICH / Open Middle** | Reviewed in `aux/newversion/RESEARCH_LESSONS_ANIMATIONS.md`. | Mixed / check per site | Number theory & rich puzzle archetypes; multiple-solution prompts. | Use as Further Reading / future “Euler corner” only. |

Also checked locally: `js/math/tex.js` renderer capabilities (to avoid unsupported TeX),
`js/quiz/core.js` schema, and all 32 existing curated problems to avoid duplicates.

## Selection filter (why almost everything was rejected)

Only problems that satisfy **all** of these were kept:

1. **One clean numeric/choice answer** the app's grader can verify exactly (or with a stated
   small tolerance); no “prove/show/sketch/depends on diagram”.
2. **≤ ~220 characters** prompt, self-contained, no figure or external table needed.
3. **Real insight** not already covered by an existing curated problem, generator family, or
   canonical worked example in the unit lessons.
4. **Mistake-specific feedback possible**: at least 2 realistic wrong routes with computed values
   and named diagnosis.
5. **3 staged hints** that scaffold without giving the answer; concise worked solution ≤ ~400
   chars; one-sentence “why it works”.
6. **Renders cleanly** through `js/math/tex.js` (verified).

Rejected from web parsing:

- Diagram-dependent/Graph-reading CLP Stage 1 items (no canvas figure in task runner).
- Wordy modelling prompts (> 250 chars) and multi-part exercises.
- Pure drill arithmetic / textbook repetition that our procedural generators already cover with
  fresh numbers (better than static copies).
- Symbolic-answer problems outside the numeric/choice grader.
- Anything duplicating existing curated gems (ladder, river pen, snowball, xˣ, ln integral,
  telescoping, Taylor error, iⁱ, 13–14–15, Catalan, coupon, birthday, etc.).

## The 4 kept additions (`web_gold_problems.json`)

Original variants inspired by the canonical calculus canon (CLP-1/Active Calculus/MIT OCW
topic outlines), verified numerically in Python and structurally by `selftest_integrations.mjs`:

| id | Topic | Archetype / gap filled | Answer |
| --- | --- | --- | --- |
| `shadow-tip` | Related rates | Similar triangles shadow problem (our bank had ladder/snowball/ripple, no shadow) | `9/4 m/s = 2.25` |
| `open-box` | Optimization | Square sheet cut-corners box volume (complements river pen / x+2y=12) | `128 cm³` |
| `washer-volume` | Integration apps | Washer rotation between line & parabola (we had disk only) | `K = 2/15` |
| `polar-petal` | Parametric/polar | Area of one petal of r=2cos(3θ) (fills Unit 7 gap) | `K = 1/3` |

Each includes: 3 hints, full worked solution, insight, 3 computed misconception diagnoses with
targeted next steps, tags, minutes. `web_gold_problems.json` matches the curated-problem schema
and can be appended to `js/quiz/curated.js` (via `aux/newversion/integrations` style) or used as
featured replacements. Total curated would become 36.

## What not to do

- **Do not import** full CLP problems, WeBWorK OPL, MATH, or OpenStax exercise dumps: huge,
  inconsistent in difficulty/length, requires MathML/TeX cleanup, and adds no learner value over
  the 36 selected gems + 179 procedural families. “Parse immensely, keep selectively.”
- **Do not add more topics** to the Auto Quiz picker right now: 11 topics already creates option
  overload; group niche topics under “More”.
- **Do not add more full-length lessons** before trimming the unit lesson merge: 18 deep dives +
  7 tight units is already enough reading material; quality & flow matter more than volume.
- Keep sources/links in Further Reading cards (already present in deep lessons); they give
  unlimited extension without cluttering tasks.
