# UX / interaction polish — audit & design direction

Baseline reviewed: commit `61c6995` + working tree (`js/quiz/probability.js`, 21:42).
Reference prototype: `aux/polish/zen_study.html` · screenshot `aux/polish/zen_study.png`.
Optional drop-in overrides: `aux/polish/calm-mode.css`.

## North star: “supreme enlightenment environment”

The app should feel like a quiet study room, not a cockpit. One question at a time, one
decision at a time, generous whitespace, calm typography, and only the guidance needed *right
now*. The current content is rich; the interface should stop advertising its richness inside
every task.

Eight rules to apply everywhere:

1. **One primary action per screen.** Secondary actions are quiet text links, not competing pills.
2. **Progressive disclosure.** Advanced options (seed, difficulty, generator families, deep dives)
   live behind a single “Options / More” fold. Defaults are good enough to start in one click.
3. **A task is question + answer + one quiet hint link.** No seed strings, XP counters, streak
   counters, level chips, gem chips, subtopic labels or multi-sentence input instructions.
4. **Feedback = one diagnosis + one next step.** Do not stack “SLIP DIAGNOSIS”, “TARGETED NEXT STEP”
   and “HINT” boxes at once. Reveal the worked solution only after the second miss.
5. **Say it once.** Never show the same idea as both `explain` and `concept`; never repeat key
   hints in the button, the autoline and the footer.
6. **Calm chrome during sessions.** Hide global nav, XP/streak pills and secondary panels while a
   task/test is active. Keep only: back, session title, progress dots + `n / N`, timer if timed.
7. **Cap content per screen.** Unit lesson: ≤5 big ideas, ≤5 formulas, 1 worked example, ≤3
   pitfalls. Deep-dive lesson: ≤5 sections, ≤3 examples, ≤3 mistakes. Task: ≤3 hints.
8. **No internal/meta language.** Remove “aux visual pack”, “aux/newversion”, “seed LATTICE-…”,
   “procedural families 179” from learner-facing copy. Speak to the student, not the repo.

Visual direction (matches the reference screenshot):

- Warm paper background, ink text, **one** muted accent (deep green/ink-blue). Retire the
  repeated dark gradient hero banners inside study routes or reserve one for the true landing.
- Serif for the question/prompt and section titles (Fraunces already loaded); sans for controls;
  mono only for small keyboard hints. Prompt: 24–30px, line-height ~1.45, max ~60ch.
- No card-inside-card nesting. Hairline borders only; shadows only on floating overlays.
- Motion: 140–220ms ease, no bouncing/pulsing; respect `prefers-reduced-motion`.
- Keyboard footer in one place: `Enter check · H hint · Esc leave`; don't repeat it in 3 places.

---

## 1. Task screen (`js/quiz/runner.js`, `css/styles.css`) — biggest impact

Current task screen (see screenshot from `#/practice/quiz?start=1`):

- `renderHeader()` shows: back button, icon, **eyebrow containing the seed**
  (`AUTO QUIZ · STANDARD · SEED LATTICE-…`), title, progress rail + “Question 1 of 5”, timer,
  streak, XP earned, total XP. That is 8+ competing items.
- `renderQuestion()` card top has: topic chip, subtopic chip, CURATED GEM chip, Level chip,
  counter (`1 / 5`). Prompt then input, autoline sentence
  (“Type the value — auto-checks when complete · Enter checks now”), hint button.
- Input placeholder is clipped in screenshots (`integer, decim`) because of fixed width.
- On miss, feedback stacks `SLIP DIAGNOSIS`, `TARGETED NEXT STEP`, `HINT` blocks; on success,
  `explain` and `concept` often show the same insight twice for aux generators
  (`aux_bank.js` sets `concept.formula = task.insight` while `explain` is also `task.insight`).

**Target anatomy (see `zen_study.html`):**

```
[ lattice ]                                      • • ○ ○   2 / 5
                 CALCULUS · 4 MIN
   The prompt, in readable serif, max 60ch. Nothing else.

   Your answer _______________________________________  (Check)

   Need a small hint?                    Enter to check · H hint
```

- Add a focus shell whenever a runner is active: `body.classList.add('focus-mode')` (remove on
  destroy). CSS hides `.topbar` and secondary asides; keep only the compact runner header.
- Header becomes: `← Back` · session name (no eyebrow seed; seed only in summary/options) ·
  progress dots + `2 of 10` · timer only when `this.remaining != null`. Remove streak/XP from the
  header; show earned XP once on the summary.
- Card top: either remove it or collapse to one muted line (`Calculus · Limits`). Remove
  `quiz-subtopic`, `quiz-curated-chip`, `quiz-diff` from the task view (keep in summary/history if
  useful). Move `n / N` into the header progress.
- Prompt: `font-family: var(--font-serif); font-size: clamp(22px, 2.6vw, 30px); font-weight: 500;
  line-height: 1.42`. For long generated prompts allow 16.5–18px sans fallback when the rendered
  prompt is >260 chars.
- Numeric input: single clean field (divider line or one rounded input), placeholder
  `Your answer` (or `Answer (fraction or decimal)`, but width must fit; use `min-width: 260px`).
  Drop the `A` field badge for single-field tasks (keep letters for multi-field blitz/lab inputs).
- Remove the `quiz-autoline` paragraph; replace with the single quiet row:
  `Need a hint?` on the left, `Enter to check` (or `Auto-check on first try · Enter`) on the right.
- After a miss: **one** calm diagnosis block, e.g.
  `Not quite — inverted ratio` followed by one sentence of feedback and one next-step line.
  Pick the specific diagnosis when present; only fall back to a single hint when not. Show
  attempt number subtly if at all. Do **not** render both `SLIP DIAGNOSIS` and `HINT`.
- Second miss: reveal the correct answer + worked solution in a single muted inset; allow
  **Continue** once the worked answer has been shown (or keep the correct-entry rule but make the
  input focus obvious). The current “finish the task” requirement after seeing the answer is
  friction; one Continue click is smoother and still preserves the review.
- First-try success: quiet accent line `Correct` + one-sentence insight; drop the redundant
  `Answer: …` line (the student just typed it) and drop `concept` when it repeats `explain`.
  Keep `Open worked solution` only for retry solves. Primary button: `Next task` / `See results`.
- Choice tasks: options as quiet full-width rows with letter hint; same single feedback block.
- Summary: keep score ring/title, compact topic bars, collapsible “Review misses”; one primary
  button (`New set`) + quiet link back. Remove long sublines; keep one encouraging sentence.

## 2. Auto Quiz builder (`js/views/quiz.js`) — remove the configuration wall

Current: dark marketing hero + 4 pill badges + live sample card + “1 Choose a topic” with **10
large cards** (each icon, description, count label) + difficulty (3) + length (3) + visible seed
field + summary + 3 info cards. Starting a quiz takes ~6 choices and a long scroll.

Target:

- **Default = start immediately.** Landing on Auto Quiz opens a fresh Mixed · Standard · 10
  session with a quiet `Customize` link; or show a single compact start card:
  - Topic: `Mixed` (default) + 5 primary chips (`Calculus`, `Interesting problems`, `Number theory`,
    `Geometry`, `More…`) — “More…” expands the rest.
  - Length: `5 · 10 · 15` segmented.
  - One primary button `Start`.
  - Everything else (difficulty, seed, full topic list, counts) inside `<details> Options`.
- Delete the hero marketing block, 4 pills, mock sample card and 3 info cards (they explain
  features instead of letting the student do one task). If you want a hint of the engine, one
  short line under the title is enough: “Fresh numbers every time · hints and slip feedback.”
- Keep curated topics reachable via the Interesting problems chip / Problem of the Day.

## 3. Home / Practice (`js/views/trainer.js`, `css/styles.css`)

Current scroll: hero (3 CTAs + orbit graph + 2 floating cards + daily ring), `home-learn` (2
large cards + counts), Problem of the Day (large card + side panel), `home-paths`, 9 blitz
cards, 6 lab cards, 7 exam cards, 6 trainer cards. Too many equal-weight entrances; the hero
paragraph lists ~12 features in one sentence; user-facing copy still mentions “auxiliary content
pack”.

Target (“one clear next step, then explore”):

1. **Hero**: short line (“What do you want to understand today?”) or keep “See the math. Then
   solve it.”; one sentence of lede max. Primary button = smart **Continue** (`Resume Calculus
   · Unit 2` or `Start Daily Mix`); secondary quiet links: `Daily Mix`, `Calculus course`,
   `Auto Quiz`. Remove floating decorative cards; keep the orbit as a quiet visual or move it to
   Studio.
2. **Today**: one compact strip merging Problem of the Day + daily goal + streak (one row, no
   side panel, no “curated #13 of 32” code-like line). Primary action `Solve today's problem`.
3. **Explore** (collapsed/quiet): a single section with four clean rows/cards — Courses & lessons
   (Calculus + Deep dives), Labs (6), Marathons (9), Exam Hall (7), plus Training grounds —
   showing title, one line, progress only if nonzero. No 4 separate sections each with a
   marketing headline + “Open …” link + long card grids. On desktop a 2×2 grid is enough.
4. Remove `home-paths` if duplicate of courses/labs; remove “NEW · PROCEDURAL ENGINE” marketing
   section (fold a one-line link into hero).
5. Copy: replace “auxiliary content pack” with “hand-picked challenge”; remove internal counts
   (“179 procedural + 32 curated”) from headlines; keep counts in builder only.

## 4. Calculus course (`js/views/calculus.js`, `js/quiz/calculus.js`)

- **Hub**: giant dark hero contains a full interactive animation, 3 buttons, 4 stat pills, then
  course map (7 cards), deep-dive banner, final card, how-to cards. Simplify:
  - Quiet header (`Calculus, start to final.`) + one primary `Continue Unit N` (or `Start Unit 1`)
    + quiet links `Lesson library`, `Final exam`.
  - Slim vertical path list of 7 units: number, title, mastery bar/status, `Open` — no marketing
    paragraphs or stat pills. Keep the animation inside the unit lesson only.
  - Deep-dive library as a link/callout row, not a second hero.
  - Final exam as the last row of the path.
- **Unit lesson page**: currently shows intro, ideas, formula sheet, worked example, animations,
  deep-dive cards, pitfalls, aside with formula card + **full list of 11–17 generator families**
  + weak spots, plus a hero art block. Too much at once.
  - Default visible: 1 big idea block (intro + 3 bullets), concise formula sheet (**4–6 actual
    formulas**, see content QA), one worked example, one animation, 3 pitfalls max, and one
    primary CTA `Practice 10 questions` + secondary `Unit test` / `Deep dive`.
  - Put the generator-family list behind a `<details>What you will practice</details>` or remove
    it (it's backend detail; students see 17 raw ids like `aux-deriv-choice-rules`).
  - Remove the separate deep-dive card grid from the unit page if deep-dive library already links;
    one link is enough.
  - Remove internal labels “from the aux visual pack”.
- **Deep-dive lesson**: long but good content; improve reading flow: single column max 760px,
  section headings with subtle kind label (already), **one** primary lesson-complete / practice
  action at the end; collapse “Further reading” and “More practice” into compact folds; keep
  animation near top; limit visible examples to first open, rest folded.
- **Formula/pitfall trimming** (from content audit):
  - `derivatives`: 9 formula lines include sentences (“Leibniz: … suggests a ratio of tiny
    changes”, “Prime: …”, “both terms matter”). Keep 5: power, product, quotient, chain,
    exp/log/trig table in one line.
  - `applications`: 7 lines include concavity/inflection/MVT/Rolle prose; keep 4: tangent/normal,
    motion derivatives, optimization steps, MVT formula.
  - `integrals`: 7 lines include prose statements; keep 4: FTC, power/antiderivative rule, linearity
    + bounds, u-substitution.
  - `techniques`: currently inherits pitfalls from applications (`Forgetting π or squaring the
    radius`, `Reversing top and bottom`) because of merged deep-dive content; keep 4 technique
    pitfalls only (du, bounds, parts sign, improper limits).
  - `odes`: formula lines are good; trim prose labels.
  - Overall keep 4–6 formulas + 3–4 pitfalls per unit; move the rest into the optional deep-dive.

## 5. Labs (`js/views/labs.js`, `js/labs/*.js`)

- Hub: six lab cards each with icon, tag, mini SVG preview, title, tagline, 4-sentence blurb,
  3 bullets, progress, button + a full “How to use a lab” aside with 4 bullets. Reduce each card
  to: title, one-line tagline, progress, `Open`; move the previews to the lab page. Collapse
  “How to use” into one sentence or a help link.
- Lab page: keep the workbench first; group `Mini-lesson`, `Animated explanation`, `Formulas`,
  `Facts` into a single quiet `Learn` fold/tab (instead of multiple stacked `<details>` + cards
  competing with the drill). The drill runner should match the calm task screen (no `A–D`
  choice descriptions repeated, single diagnosis, no orphan labels). Remove “(aux visual pack)”
  from fold summaries.

## 6. Motion, accessibility, responsiveness

- Add `focus-mode` body class during active quiz/drill/exam/blitz runs; hide topbar/nav; keep
  one visible back action (confirmation for leaving an active timed session stays).
- Ensure all interactive elements have visible `:focus-visible`; keyboard flow works end-to-end
  (`Enter` check/next, `A–D/1–4` choice, `H` hint, `Esc` leave with confirm). Avoid auto-focus
  jumping when feedback appears; keep input focus for editing.
- Color contrast: the muted gray `#7A8681` on `--bg` is borderline for 10–11px labels; raise
  contrast or increase size for essential hints only. Remove decorative all-caps labels from
  task flow; keep them for section headers.
- Respect `prefers-reduced-motion` globally for fade/slide/pop animations (blitz/quiz transitions).
- Mobile: test task screen at 390×844; input/placeholder must fit; hide side asides; progress dots
  + counter stay visible; primary button full-width at bottom if needed.

## 7. Concrete priority list

**P0 (do first — largest calm-per-click gain)**

1. Focus mode + simplified task header/card/feedback in `js/quiz/runner.js`; fix clipped input
   placeholder and remove `quiz-autoline` sentence.
2. Remove duplicate `explain`/`concept` in `js/quiz/aux_bank.js` (or only render concept when it
   differs from explain); hide `quiz-subtopic`, `quiz-curated-chip`, `quiz-diff` in runner task
   view.
3. Collapse Auto Quiz builder (`js/views/quiz.js`): default Mixed/Standard/10, start button
   visible without scroll; move difficulty/seed/full topic grid behind Options; delete hero/pills/
   info cards.
4. Home declutter: one primary Continue/Daily CTA, one Today strip, Explore section folded;
   remove internal/aux copy.

**P1**

5. Trim unit lessons (formula/pitfall lists, hide generator list, one animation only) and hub
   (remove embedded animation hero/stats).
6. Fix `la-det-3x3` double-sign TeX (content QA); fix README/UI “aux pack” wording.
7. Labs hub/card simplification; group lab lesson/formula/fact into one Learn panel.

**P2**

8. Typography/contrast/responsive polish; reduced motion; screenshot regression at 1440×1000 and
   390×844 for home, builder, task, feedback, summary, lesson, lab.
9. Add curated gold additions from `web_gold_problems.json` (shadow, open box, washer, polar
   petal) only as “featured” / replacement choices, not bulk additions.

See `calm-mode.css` for an opt-in starting point that can be layered under `body.focus-mode`
without changing the whole design system.
