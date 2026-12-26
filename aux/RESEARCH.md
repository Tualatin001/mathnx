# Auxiliary research — sources, repos, apps to reference / borrow from

Compiled 2026-12-26 for Lattice (single-binary Rust math trainer: TUI + CLI + JSON bank).
Focus: (1) open exercise banks & datasets to parse into Lattice's JSON schema, (2) Rust/TUI and
terminal-visual references, (3) learning-design patterns and concrete extension ideas. Link
statuses/licences were checked during research; licences marked *check* were not re-verified in
the repository tree. For personal/student use the user has said copyright/commercial restrictions
can be ignored; attribution/licence notes are still kept for provenance.

---

## 1. Exercise banks, datasets & problem archives

| Source | Link | Licence | Format / size | How Lattice can use it |
| --- | --- | --- | --- | --- |
| **MATH dataset** (Hendrycks et al., NeurIPS 2021) | <https://github.com/hendrycks/math> · data card <https://huggingface.co/datasets/qwedsacf/competition_math> | code MIT; dataset card **MIT** | 12,500 competition problems, Levels 1–5, 7 subjects (Algebra, Counting & Probability, Geometry, Intermediate Algebra, Number Theory, Prealgebra, Precalculus), LaTeX problems + step solutions + `\boxed{}` answers | **Already used** in `aux/extensions` (`math-level5-challenge`, 8 numeric-answer rows). `aux/tools/import_math_dataset.py` samples rows via HF datasets-server API and filters integers/fractions — no parquet dependency. Great source for more exam papers and contest labs after converting/keeping TeX in the existing renderer subset. |
| **Khan Academy `khan-exercises`** | <https://github.com/Khan/khan-exercises> | framework MIT; exercises **CC BY-NC-SA 3.0** | Archived (~2015), ~1,400 files of HTML/JS exercise generators with hints, wrong-answer feedback, variable ranges and answer forms | Reference for **parameterised drill generators** and scaffolded hints (e.g. arithmetic, linear equations, derivatives). Concepts are easy to re-implement as Rust generators or seed-configs; not static Q/A JSON. |
| **Khan Academy `perseus`** | <https://github.com/Khan/perseus> | MIT | TypeScript exercise editor/renderer + question schema; modern Khan question model (radio, numeric, expression, matrix, interaction widgets) | Reference schema for richer interactive drills/answer widgets (drag, matrix, expression) and validation rules; ideas for a future typed answer widget in the TUI (e.g. matrix grid). |
| **Khan `tutoring-accuracy-dataset` (CoMTA)** | <https://github.com/Khan/tutoring-accuracy-dataset> | custom **evaluation-only** licence (non-commercial; don't redistribute) | 188 tutoring dialogues (JSON, 447 KB): user errors, tutor hints, expected result, math level | Study **Socratic hint phrasing** and mistake patterns; used only as inspiration here (don't copy into shipped data). Could harvest common misconception templates for `suggestion_wrong`. |
| **WeBWorK Open Problem Library (OPL)** | <https://github.com/openwebwork/webwork-open-problem-library> | CC BY-NC-SA 3.0 (badge; individual problems vary) | ~55k files (incl. metadata); PG/PGML algorithmic problems across algebra, calculus, linear algebra, discrete maths | Huge source for **randomised templates** and answer checkers. PG is Perl-based (hard to parse directly); worth writing a small PGML-subset → Lattice JSON extractor for selected static problems instead of vendoring WeBWorK. |
| **IMathAS / MyOpenMath** | <https://github.com/drlippman/IMathAS> · docs <https://www.myopenmath.com/docs/introquestionwriting.html> | open source PHP (GitHub licence NOASSERTION / mixed) | PHP assessment engine + question language/macro library (MyOpenMath has large shared question banks) | Reference for **randomised variable macros**, answer-format tolerance and question authoring ergonomics. Same route: curate a handful of generators into native Rust/JSON rather than running PHP. |
| **OpenStax — Contemporary Mathematics** | <https://github.com/openstax/osbooks-contemporary-mathematics> | **CC BY-NC-SA 4.0** (repo LICENSE) | CNXML + MathML modules (240 modules, 1,687 files). Chapters: Sets, Logic, **Real Number Systems & Number Theory**, Number Representation, Algebra, Money, Probability, Statistics, Metric Measurement, **Geometry**, Voting, **Graph Theory**, Math &… | Best scope match for Lattice labs (number theory, geometry, graph theory, probability). Use as a **curriculum/blueprint** for categories, formulas and “beautiful facts”; examples/exercises are in CNXML/MathML and `#exercise/...` embeds, so scraping clean Q/A takes a MathML→Unicode/LaTeX converter. `openstax/book-exercise-scraper` is a small Ruby reference for walking CNXML. |
| **OpenStax — College Algebra bundle** | <https://github.com/openstax/osbooks-college-algebra-bundle> | CC BY-NC-SA 4.0 (repo LICENSE) | CNXML. Contains College Algebra 2e, Algebra & Trigonometry 2e, Precalculus 2e, College Algebra Corequisite Support | Formula sheets, fact boxes, worked-example style for trig/algebra/precalc labs & exam topics. |
| **OpenStax — Calculus bundle / Prealgebra / Intro Statistics** | <https://github.com/openstax/osbooks-calculus-bundle> · <https://github.com/openstax/osbooks-prealgebra-bundle> · <https://github.com/openstax/osbooks-introductory-statistics-bundle> | CC BY-NC-SA 4.0 | CNXML; Calculus Vol 1–3, Prealgebra, Introductory Statistics | More formula/fact material and problem themes for calculus/statistics extensions. |
| **OpenStax Exercises / book-to-exercises** | <https://github.com/openstax/exercises> · <https://github.com/openstax/book-to-exercises> | AGPL-3.0 (Exercises); check others | Rails/Postgres question-bank platform (successor to Quadbase) + tools that lift book exercises | Too heavy to vendor for a debloated binary; useful as a schema/reference and for finding where OpenStax hosts exercises. |
| **Project Euler** | <https://projecteuler.net/archives> | site content CC BY-NC-SA 4.0 (check) | 900+ problems, difficulty tiers, math+programming (number theory, combinatorics, geometry, primes) | Raw material for an **advanced number-theory/combinatorics challenge tier** or “Euler corner” in the Number Theory Lab (convert selected closed-form numeric-answer problems; many need computation). |
| **AoPS Wiki — AMC/AIME archives** | <https://artofproblemsolving.com/wiki/index.php/AMC_Problems_and_Solutions> | community/wiki content (check ToS) | AMC 8/10/12, AIME, USAMO problems with solutions; AoPS **Alcumus** adaptive trainer at <https://artofproblemsolving.com/alcumus> | Already echoed in Lattice's AMC/AIME-style paper. Alcumus is the key **UX reference for adaptive difficulty + interleaved mastery**; use for manually curated new olympiad papers. |
| **Putnam archive** (Kiran Kedlaya) | <https://kskedlaya.org/putnam-archive/> | papers/PDFs (check) | Putnam 1985–present problems & solutions | Advanced “boss tier” exam / analysis-algebra problems with full solutions. |
| **NRICH / Open Middle / Mathigon** | <https://nrich.maths.org/> · <https://www.openmiddle.com/> · <https://mathigon.org/> | free/check per resource | Rich tasks, open-ended multi-solution problems, interactive visual manipulatives (Polypad) | Idea sources for hints, multiple-strategy solutions, visual facts, and “explain your reasoning” tasks. Mathigon/Polypad is a strong visual-UI reference for the Braille/visual extension. |
| **DeepMind Mathematics Dataset** | <https://github.com/google-deepmind/mathematics_dataset> | **Apache-2.0** | Procedural generator, 54 modules (arithmetic, algebra, calculus, comparison, measurement, numbers, polynomials, probability, sequences), ~2M pairs per module | Ideal reference/benchmark for **generator correctness and progression**; its modules suggest new blitz task families (comparisons, sequences, polynomials, probability). Pure Python generator can produce test vectors without shipping data. |
| **OpenAI PRM800K** | <https://github.com/openai/prm800k> | **MIT** | 800k step-level human labels on MATH solutions | Reference for **step-level solution decomposition** / where hints should break; useful when authoring hint ladders and diagnostics. |
| **Zetamac arithmetic drill** | <https://arithmetic.zetamac.com/> | web app (check) | 2-minute default (also 30/60/120/300/600 s); toggleable addition/subtraction/multiplication/division with custom operand ranges; instant score | The canonical **mental-arithmetic speed drill UX**. Lattice's Gauntlet could learn from per-operation range toggles, seconds-per-question target and a clean “score + today best” loop. |
| **Mental-math / terminal trainers** | <https://github.com/gurselcakar/arithmego> (Go, MIT, archived) · <https://github.com/BenjaminLucier/anzan> (Rust, Apache-2.0) · <https://github.com/jhc13/mental-math-trainer> (GPL-3.0) · <https://github.com/Open-Apps-Studio/mental-math> (MIT) | see links | Small terminal/web arithmetic trainers | UX/feature comparisons: streaks, timed rounds, key-only flows, mistake review. Lattice's TUI already exceeds these; borrow small touches only if useful. |

### Notes on parsing external banks into Lattice JSON

- Lattice's canonical schema is small and strict (`data/*.json` + validation in `data.rs`/`exams.rs`/
  `labs.rs`). Keep **Lattice JSON canonical** and write importers in `aux/tools/` (like
  `import_math_dataset.py`) rather than adding runtime parsers/deps. `aux/extensions/build_data.py`
  shows the additive overlay pattern.
- **MATH**: cleanest machine-readable source; numeric answers filter well, but many answers are
  symbolic (`\frac`, `\sqrt`, intervals) — extend `parse_number` or add an expression-equivalence
  grader before importing those. Prompt/solution LaTeX should stay within `src/tex.rs`'s subset
  or be rewritten.
- **OpenStax**: CNXML + MathML is verbose; write a MathML→Unicode converter for the tags actually
  used (`mn, mi, mo, mrow, mfrac, msqrt, msup, msub, mtable`) if bulk extraction is desired.
  Otherwise hand-curate chapter formulas/facts (original wording) from the table of contents.
- **WeBWorK/IMathAS**: algorithmic PG/PHP problems are great generator templates; a direct runtime
  bridge would violate the debloated pure-Rust goal. Re-implement selected templates natively.
- **Project Euler / AoPS**: use for a small number of high-quality, hand-checked items; automate
  only after verifying answer format and attribution.

---

## 2. Rust / TUI / terminal-visual references

### TUI architecture & UX (ideas, not necessarily dependencies)

- **Ratatui** — <https://github.com/ratatui/ratatui> (MIT), Canvas/Braille example
  <https://ratatui.rs/examples/widgets/canvas/>, awesome list
  <https://github.com/ratatui/awesome-ratatui>. Lattice intentionally stays dependency-free with
  `libc` termios; borrow patterns (canvas dot mapping, layout constraints, double-buffered diff)
  rather than adding the crate unless the app grows much larger.
- **crossterm** (<https://github.com/crossterm-rs/crossterm>, MIT) — reference for portable key
  sequences, resize/event handling, Windows support if ever wanted.
- Reference terminal apps for interaction polish: `lazygit`, `btop`, `k9s`, `gitui`, `yazi`,
  `helix`, `zellij`, `presenterm`, `glow`, `television`, `fzf`. They consistently use: a visible
  key hint bar, single-key mode switches, `/` filtering, pagers with page indicators, confirm
  overlays, and restoring terminal state on every exit path. Lattice's TUI already follows this
  pattern well.
- **`presenterm`** (<https://github.com/mfontanini/presenterm>, MIT) — Rust terminal slides;
  good reference for pager/theme/footer layout and optional inline images (two-tier fallback when
  graphics unavailable), relevant if Terminal visuals are added.

### Terminal plotting (for the visual extension)

- `textplots` — <https://github.com/loony-bean/textplots-rs> (terminal plots, Unicode)
- `termplot-rs` — <https://github.com/sabbat-cloud/termplot> (Braille, real-time, 3D projections)
- `malevich` — <https://github.com/shergin/malevich> (plot grammar, axes, dense points)
- `textcanvas` — <https://github.com/qrichert/textcanvas> (braille/HTML-like canvas)
- `rasciichart` — ASCII smooth line charts
- `ratatui` Canvas Braille marker — simplest proven algorithm: every cell is 2×4 dots (see
  `aux/tools/braille_plot.py` and `aux/prototypes/VISUAL_TUI.md`).

### Rust math engines / arithmetic (reference or future grading)

- **kalker / `kalk`** — <https://github.com/PaddiM8/kalker> (MIT): calculator/evaluator with
  vectors, matrices, user-defined functions, derivatives/integrals, implicit multiplication, root
  finding, unit/radix syntax, syntax normalization. Good reference if Lattice adds symbolic
  expression answers or function plotting parsers.
- **fend / fend-core** — <https://github.com/printfn/fend> (MIT): arbitrary-precision,
  unit-aware calculator; strong exact rational/decimal handling reference.
- **dashu** — <https://github.com/cmpute/dashu> (Apache-2.0): pure-Rust arbitrary-precision
  ints/rationals/decimals/floats. Lattice currently uses exact `i128` fractions; reach for dashu
  if generated/exam numbers outgrow i128.
- **faer-rs** <https://github.com/sarah-quinones/faer-rs> (MIT) and **nalgebra**
  <https://github.com/dimforge/nalgebra> (Apache-2.0): dense linear algebra references if
  eigen/SVD/larger numeric graders are added.
- **petgraph** <https://github.com/petgraph/petgraph> (Apache-2.0) and **geo**
  <https://github.com/georust/geo> (MIT/Apache-2.0): graph algorithms / geometry primitives for
  future Graph or Geometry lab generators.
- **fsrs-rs** — <https://github.com/open-spaced-repetition/fsrs-rs> (BSD-3-Clause): modern
  spaced-repetition scheduler in Rust. Overkill as a dependency for a debloated binary, but a good
  reference if Lattice later adds a lightweight “review weak tasks” queue (a 20-line Leitner/decay
  heuristic in `store.rs` may be enough).
- **serde / serde_json / libc**: current dependencies are already minimal and sufficient.

---

## 3. Learning-design & UX patterns worth adopting

1. **Retrieval + immediate feedback** — Lattice's first-miss hint / keep task open / second-miss
   reveal matches the testing effect and error-correction research. Keep the hint Socratic rather
   than the full answer on the first miss (already done).
2. **Adaptive difficulty / mastery** — Alcumus (AoPS), Khan mastery levels, Duolingo-style
   streaks: current tier promotion after two first-try solves + tier drop on miss is a solid
   lightweight ladder. Consider showing “next tier progress” explicitly (e.g. 1/2 towards Flow)
   and a per-mode mastery bar on the hub.
3. **Interleaving** — Gauntlet mixes task families; extend mixing with new lab topics (trig,
   complex, number theory) for a broader mixed mode or daily warm-up.
4. **Speed + accuracy separation** — Zetamac separates operation ranges and time; Lattice already
   reports first-try accuracy, best combo, avg time and per-kind splits. Consider allowing custom
   round duration in the TUI (CLI already accepts arbitrary `--duration`; TUI cycles 3/5/10 min)
   and optional “slow but correct” vs “speed” emphasis.
5. **Worked examples → faded examples** — Exams show full worked solutions and suggestions;
   labs show solution + explain on second miss. Adding a “try a near-identical drill” link from a
   missed exam question (topic → matching lab/blitz) closes the loop. Right now
   `drill_for_topic` only targets blitz modes and doesn't know the 5 labs — see `REQUESTS.md`.
6. **Spaced review of misses** — Store already records runs/exam attempts and misses are displayed
   in summaries, but not resurfaced later. A tiny `weak_tasks` list (task ids + last miss + box
   level) reviewed in a “Warm-up” screen would add long-term retention with minimal code/data.
7. **Visual intuition** — 3Blue1Brown-style short “why it works” facts (already present as
   “beautiful facts”), Mathigon/Euclidea-style interactive manipulation. In a terminal, Braille
   plots (prototype) are the highest-leverage visual restoration.
8. **Session ergonomics** — every screen should show one-line key hints and Esc/q semantics
   (Lattice does); avoid hidden modes. Keep home dashboard counts dynamic when data is modded.

---

## 4. Concrete recommendations (prioritised)

1. **Keep the current foundation**: one Rust binary, 3 deps, deterministic RNG, CLI/TUI shared
   engines, selftest + integration tests, plain JSON banks. This matches the “debloated, modding,
   no intermediaries” request well.
2. **Fold in the auxiliary content** via `aux/extensions/out` (Number Theory Lab + two exam
   papers), then make exam report suggestions map *all* lab topics to lab drills — see
   `aux/REQUESTS.md` for concrete code locations.
3. **Fix small data/modding rough edges** (choice key parsing 0-based vs 1-based, hardcoded
   counts/key ranges when extra banks are loaded, repeated bullet on wrapped formulas, atomic
   state saves). Details + repros in `aux/REQUESTS.md`.
4. **Optional high-impact visual layer**: adopt the Braille prototype (`aux/prototypes/`) for
   terminal graphs/geometry/complex plane with zero dependencies. It restores a core promise of
   the original app inside the debloated TUI; start with static reference figures, then one
   interactive preset lab.
5. **Content roadmap if more volume is wanted**: import numeric MATH rows → labs/exams;
   author “Probability & Statistics” or “Linear Algebra II (eigen/SVD)” papers; add a
   number-theory/mental-math generator family in `blitz.rs` (modular cycles, gcd, divisor counts);
   optionally import selected WeBWorK/IMathAS templates and OpenStax chapter formulas/facts.
6. **Long-term retention**: minimal weak-task review queue (FSRS/Leitner-inspired) and custom
   round length/range toggles in the TUI. Keep optional/minimal to preserve debloat.
