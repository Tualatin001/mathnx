# Courses & content map — Lattice

## 1 · Inventory

| Area | Count | Entry point |
| --- | --- | --- |
| Workspaces | 8 | `#/practice` `#/calculus` `#/studio` `#/transform` `#/library` `#/marathons` `#/labs` `#/exams` |
| Quiz topics | 12 topics · 147 procedural + 36 curated = 183 families | `#/practice/quiz` |
| Calculus course | 7 units · 75 procedural families · 10 mapped animations | `#/calculus` |
| Deep-dive library | 18 lessons (12 calculus + 6 cross-topic) · 36 inline checks | `#/calculus/lessons` |
| Guided paths | 7 paths · 43 steps | `#/practice/paths` |
| Interactive labs | 7 labs · 161 drills · 6 mini-lessons · 4 embedded animation folds | `#/labs` |
| Marathon arena | 9 blitz modes | `#/marathons` |
| Exam hall | 7 papers · 56 questions | `#/exams` |
| Curated gems | 36 (32 pack + 4 calculus gold) | topic “Interesting Problems” / POTD |
| Animations | 14 canvas/SVG explanations | unit lessons / labs / deep lessons |
| Visual trainers | 6 | `#/practice/<mode>` |
| Studio recipes | 12 | `#/library` → `#/studio` |

---

## 2 · Calculus course (`#/calculus`)

Flow: **hub → unit sheet → animation + practice (20 Q) → unit test (24 Q · 40:00 · 70%) → final (32 Q · 80:00 · 70%)**.

| # | Unit id | Title | Ideas / formulas / pitfalls | Animations | Deep dives |
| --- | --- | --- | --- | --- | --- |
| 01 | `limits` | Limits & Continuity | 5 / 4 / 3 | `limit-approach` | `calc-limits` |
| 02 | `derivatives` | Derivatives & Rules | 5 / 5 / 3 | `secant-to-tangent`, `chain-reaction` | `calc-derivatives`, `calc-rules` |
| 03 | `applications` | Applications of Derivatives | 5 / 5 / 3 | `related-rates-ripple`, `derivative-walk` | `calc-applications`, `calc-curve-analysis` |
| 04 | `integrals` | Integrals | 5 / 5 / 3 | `riemann-sums`, `ftc-sweep` | `calc-integrals`, `calc-ftc` |
| 05 | `techniques` | Techniques & Applications of Integration | 5 / 4 / 4 | `chain-reaction`, `solid-revolution` | `calc-techniques`, `calc-integration-apps` |
| 06 | `series` | Sequences & Series | 5 / 5 / 3 | `taylor-sine` | `calc-series` |
| 07 | `odes` | Differential Equations & Parametric/Polar | 5 / 5 / 4 | `slope-field` | `calc-diffeq` |

- Unit sheets: `js/quiz/calculus.js` (`CALC_UNITS`) + `calc_lessons.js` (`CALC_UNIT_LESSON_ENHANCEMENTS`).
- Practice seeds adaptive levels; tests/final use fresh seeds every retake; first-try accuracy is the mark.
- Mastery, test bests, weak subtopics, final, deep-lesson completion → `lattice.course.v1`.
- Certificates: all 7 unit tests passed + final passed.

---

## 3 · Deep-dive library (`#/calculus/lessons`)

- Layout: objectives → sections → examples (1st open, rest folded) → 2-question inline check → mistakes → recap → practice → folded reading/tools
- Completion: auto-set when both checks solve; manual toggle available

### Calculus deep dives (12)
| id | Title | Animation |
| --- | --- | --- |
| `calc-limits` | Limits: the art of getting close | `limit-approach` |
| `calc-derivatives` | Derivatives: change you can see | `secant-to-tangent` |
| `calc-rules` | Rules that scale: product, quotient, chain | `chain-reaction` |
| `calc-applications` | Optimization, related rates & motion | `related-rates-ripple` |
| `calc-curve-analysis` | Reading a graph: signs, concavity, asymptotes | `derivative-walk` |
| `calc-integrals` | Integrals: accumulation from pieces | `riemann-sums` |
| `calc-ftc` | The Fundamental Theorem: the two calculuses meet | `ftc-sweep` |
| `calc-techniques` | Integration techniques: substitution & parts | `chain-reaction` |
| `calc-integration-apps` | Slicing the world: area, volume, averages | `solid-revolution` |
| `calc-series` | Taylor series: polynomials that impersonate functions | `taylor-sine` |
| `calc-diffeq` | Differential equations: equations about change | `slope-field` |
| `calc-capstone` | Calculus capstone: choose the right tool | `ftc-sweep` |

### Beyond calculus (6)
| id | Title | Animation / lab link |
| --- | --- | --- |
| `nt-modular` | Modular arithmetic: clocks, cycles and inverses | `modular-clock` · Number Theory Lab |
| `complex-euler` | Euler's formula: where rotations become waves | `phasor-euler` · Complex Lab |
| `la-eigen` | Eigenvectors: directions that refuse to turn | Linear Algebra Lab |
| `quaternion-rotation` | Quaternions: 4D numbers that rotate 3D space | Quaternion Lab |
| `geometry-pythagoras` | Geometry: proofs, centres and the 3–4–5 triangle | `pythagoras-pieces` · Geometry Lab |
| `graphs-euler` | Planar graphs & Euler's formula | `euler-characteristic` · Graph Lab |

---

## 4 · Guided paths (`#/practice/paths`)

| id | Path | Steps | Core route |
| --- | --- | --- | --- |
| `calculus` | Calculus, Made Visible | 9 | deep → unit test → final |
| `linearalgebra` | Linear Algebra: See the Map | 5 | lab → deep → quiz → exam |
| `numbertheory` | Number Theory: Clocks & Cycles | 6 | lab → problems → deep → exam |
| `waves` | Waves, Angles & Complex Worlds | 6 | trig lab · complex lab · deep |
| `shape` | Geometry, Graphs & Proof | 6 | geometry lab · graph lab · deep |
| `quaternion` | Quaternions & 3D Rotation | 5 | lab · deep · quiz · trainer |
| `probability` | Probability & Counting | 6 | quiz · curated · trainer |

Progress = live inference from existing stores (`stepDone` in `views/paths.js`). Step kinds: `deep`, `unit-test`, `final`, `lab`, `trainer`, `blitz`, `quiz`, `exam`, `problem`.

---

## 5 · Interactive labs (`#/labs`)

| Lab | Workbench | Drills |
| --- | --- | --- |
| `trig` | Unit circle + wave plotter; draggable θ; amplitude/frequency/phase | 23: Identities · Equations · Applications |
| `complex` | Argand plane z/w product/quotient; maps z², z³, 1/z, z̄, z+1/z | 24: Multiply · Divide · Modulus & powers |
| `quaternion` | Orbitable 3D rotation stage `q v q*`; Hamilton table | 20: Add & subtract · Multiply · Rotation |
| `geometry` | Draggable triangle centres/cevians; section formula with draggable P; conics with draggable centre/foci/vertices/directrix and live equations; plane analyzer | 30: Triangle · Section · Curves · Plane |
| `graphs` | Planar graph editor, faces, dual graph, presets | 21: Euler formula · Platonic solids · Faces & duals |
| `numbertheory` | Modular multiplication clock; orbit/cycle/φ/gcd readouts | 21: Modular · Divisors · Congruences |
| `linearalgebra` | Live 2×2 map; grid/unit square/det/trace/eigen-directions | 22: Determinants · Eigenvectors · Systems & inverses |

Embedded animation folds: Complex (`phasor-euler`), Geometry (`pythagoras-pieces`), Graphs (`euler-characteristic`), Number Theory (`modular-clock`).  
Mini-lessons: `js/labs/lessons.js` (`LAB_LESSONS`, 6 labs); drill runtime: `js/labs/drill.js`.

---

## 6 · Exam hall (canonical `lattice-rs/data/exams.yaml`; legacy JS app is drift-checked)

| id | Paper | Time | Qs | Focus |
| --- | --- | --- | --- | --- |
| `linear-algebra-midterm` | Linear Algebra Midterm | 30 min | 8 | systems · determinants · matrices · rank · eigenvalues |
| `number-theory-olympiad` | Number Theory Olympiad Set | 35 min | 8 | modular cycles · totient · valuations · orders |
| `amc-aime-sprint` | AMC / AIME Sprint | 25 min | 8 | algebra · divisors · counting · geometry · probability |
| `calculus-analysis-qualifier` | Calculus & Analysis Qualifier | 30 min | 8 | limits · derivatives · integration · series |
| `discrete-combinatorics` | Discrete Math & Combinatorics | 30 min | 8 | subsets · pigeonhole · recurrences · trees |
| `labs-checkpoint` | Trig, Complex & Geometry Checkpoint | 30 min | 8 | trig · complex · quaternions · geometry · Euler |
| `math-level5-challenge` | MATH Level 4–5 Challenge | 35 min | 8 | competition NT/counting/trig/geometry |

Pass: graded by percentage; XP = 10/correct + 20 perfect-paper bonus. Report routes weak topics to blitz/lab/calculus/studio/quiz.

---

## 7 · Quiz families (`#/practice/quiz`)

| Topic id | Name | Generators (curated included) |
| --- | --- | --- |
| `mixed` | Mixed Everything | 183 (147 procedural + 36 curated) |
| `calculus` | Calculus | 92 (75 procedural + 17 curated) |
| `curated` | Interesting Problems | 36 curated |
| `linearalgebra` | Linear Algebra | 7 procedural |
| `probability` | Probability & Counting | 8 procedural |
| `numbertheory` | Number Theory | 15 (11 procedural + 4 curated) |
| `trig` | Trigonometry | 6 procedural |
| `complex` | Complex Numbers | 10 (9 procedural + 1 curated) |
| `quaternion` | Quaternions | 8 (7 procedural + 1 curated) |
| `geometry` | Geometry | 14 (10 procedural + 4 curated) |
| `graphs` | Graphs & Euler | 11 (9 procedural + 2 curated) |
| `patterns` | Patterns & Tricks | 12 (5 procedural + 7 curated) |

- Levels 1 Guided · 2 Standard · 3 Challenge; lengths 5 / 10 / 15; seed reproducible in Options fold.
- **Daily Mix**: 10 interleaved tasks = 8 procedural across domains + 2 curated gems; seed `daily-YYYY-MM-DD-attempt`.
- **Problem of the Day**: `CURATED_GEM_IDS[hashSeed(date) % 36]`.
- Every task: 2–3 staged hints, worked solution, insight, mistake keys → named diagnosis + next step; choices carry per-option reasons.
- Curated gold additions: `shadow-tip`, `open-box`, `washer-volume`, `polar-petal`.

---

## 8 · Marathon arena (`#/marathons`)

9 modes: `gauss`, `det`, `products`, `gauntlet`, `trig`, `complex`, `quaternion`, `geometry`, `graphs`.  
3 durations: 3:00 Sprint · 5:00 Blitz · 10:00 Long haul.  
Adaptive: 2 first-try solves → tier up; miss → tier down, combo resets, hint keeps task open; 2nd miss → worked answer.  
Mechanics: auto-check on fresh task; pauses after miss; letter-bound fields; playbook side pages; momentum rail; tempo graph; summary with per-kind split + review.

---

## 9 · Visual trainers (`#/practice/<mode>`)

| Mode | Skill |
| --- | --- |
| `forge` | Function Forge — stack transformation blocks to match a curve |
| `systems` | System Detective — read orbits/ellipses and choose the property |
| `matrix` | Matrix Forge — write the 2×2 matrix for a transformed plane |
| `numberline` | Number Line — drag endpoints to match a transformation |
| `mental` | Mental Math — speed sprint with visual scratchpad |
| `numbertheory` | Number Theory — factors, primes, gcd/lcm, remainders |

---

## 10 · Animations (14)

Calculus: `secant-to-tangent`, `riemann-sums`, `ftc-sweep`, `chain-reaction`, `taylor-sine`, `derivative-walk`, `related-rates-ripple`, `limit-approach`, `slope-field`.  
Extra: `solid-revolution`, `phasor-euler`, `modular-clock`, `euler-characteristic`, `pythagoras-pieces`.

---

## 11 · Content provenance

- Original/curated variants in the style of standard courses: Strang · Lay · OpenStax (linear algebra), AMC/AIME & olympiad number theory, AP Calculus BC / first-year calculus, Rosen/AoPS discrete math.
- Reference sources (no bulk copies): CLP-1 (UBC, CC BY-NC-SA 4.0), Active Calculus 2nd ed., MIT OCW 18.01SC.
- `math-level5-challenge` paper: MATH dataset (Hendrycks et al., MIT); notice in `aux/extensions/NOTICE.md`.
- Fonts: Fraunces, Manrope, JetBrains Mono — SIL Open Font License.
- Auxiliary packs, research notes and prototypes: `aux/` (`aux/newversion/`, `aux/polish/`, `aux/extensions/`).
