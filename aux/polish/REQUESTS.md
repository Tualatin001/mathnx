# Requests for the main agent — polish & quality pass

From aux review of commit `61c6995` + working tree (`probability.js`, 21:42). Everything is
additive under `aux/polish/`; no core edits. Full rationale: `UX_AUDIT.md`, `CONTENT_QA.md`,
`WEB_SOURCING.md`. Reference UI: `zen_study.html` + `zen_study.png`; optional CSS:
`calm-mode.css`; additions: `web_gold_problems.json`.

## P0 — task experience straight & calm

1. **Focus shell for active tasks** (`js/quiz/runner.js`, `js/labs/drill.js`, `js/views/marathons.js`,
   `js/views/exams.js`): add `body.focus-mode` while a runner is mounted; hide `.topbar`/nav.
   In `js/quiz/runner.js`:
   - `renderHeader()` (around line 229): drop seed from eyebrow; remove streak + total-XP + XP
     from task header (XP only in summary); keep back, short title, progress dots + `n of N`,
     timer only when timed. Hide `.eyebrow` seed text.
   - `renderQuestion()` (~line 250–360): remove `quiz-subtopic`, `quiz-curated-chip`, `quiz-diff`
     from the task card; move counter to header; prompt in serif 24–30px; remove `quiz-autoline`
     multi-sentence instruction; replace with one quiet row `Need a hint?` / `Enter to check`.
   - Numeric input: remove single-field `A` badge (keep for multi-field blitz/labs); fix clipped
     placeholder (`integer, decim` in screenshot) by widening field or placeholder “Your answer”.
   - Feedback (~line 296–340): render **one** calm block: specific diagnosis (title + reason +
     one next-step line) OR a single hint when no diagnosis matches. Do not stack
     `SLIP DIAGNOSIS` + `TARGETED NEXT STEP` + `HINT` labels. On second miss show answer +
     worked solution in one muted inset and allow **Continue** (or keep entry rule but make it
     explicit) so learners aren’t trapped retyping a revealed answer.
   - Success: drop duplicate `concept` when identical to `explain` (see #2); optionally drop the
     `Answer: …` line for numeric (student just entered it); keep one insight sentence; `Next`.
   - Optional shortcut: implement as CSS layer `aux/polish/calm-mode.css` if you want a fast
     pass, then trim DOM.

2. **Remove duplicate explanation/concept** — `js/quiz/aux_bank.js` sets
   `concept: { label: 'Key idea', formula: task.insight }` while `explain` is also `task.insight`.
   Result: success box shows the same sentence twice. Only set `concept` if it carries distinct
   content, or hide concept in runner when equal to explain.

3. **Auto Quiz builder declutter** (`js/views/quiz.js` ~121–205):
   - Delete/compact dark marketing hero, 4 pills, sample card, 3 info cards.
   - Default to Mixed · Standard · 10 with the **Start** button visible immediately (no scroll).
   - Collapse topic grid to 5 primary chips + “More topics”; put difficulty, seed and full topic
     list inside `<details>Options</details>`. Keep counts out of headings.
   - Goal: one screen, one primary button.

4. **Home declutter** (`js/views/trainer.js` ~130–330):
   - One primary CTA (`Continue` / `Daily Mix`), two quiet secondary links; shorten lede to 1–2
     sentences; remove floating decorative cards around hero graph (or move graph to Studio).
   - Merge POTD + daily goal into one compact `Today` strip; drop “curated #x of 32” code-like
     text and side panel.
   - Fold Arena/Labs/Exams/Trainers into a single quiet `Explore` section (2×2 cards or rows,
     progress only when >0); remove duplicated `home-learn`/`home-paths` marketing sections.
   - Replace “auxiliary content pack” (line 219) with “hand-picked challenge”.

## P1 — content & lesson flow

5. **Fix `la-det-3x3` double-minus TeX** (`js/quiz/linearalgebra.js:60`): replace raw
   interpolations like `2\cdot0--1\cdot0` / `-1(1\cdot1--3\cdot1)` with parenthesised negatives
   (`(-1)`) or numeric minors. Add test regex forbidding `--`, `+-` in generated solutions.
   (15 seed instances found by `audit_content.mjs`; everything else passed 3,222 checks.)

6. **Trim merged unit lessons** (`js/quiz/calc_lessons.js` / `js/quiz/calculus.js` ~50–270):
   - Cap formula cards at 4–6 pure formulas; move prose statements out. Current counts:
     derivatives 9 (prose “Leibniz:…”, “Prime:…”), applications 7 (concavity/MVT/Rolle sentences),
     integrals 7 (3 prose lines), series 6 (3 prose), etc. See `CONTENT_QA.md` §2 for exact
     replacement lists.
   - Cap pitfalls at 3–4; techniques currently inherits 2 volume pitfalls from applications
     (“Forgetting π…”, “Reversing top and bottom”) — remove from techniques.
   - Hide the raw generator-family list in the lesson aside (11–17 ids like
     `aux-deriv-choice-rules`); replace with a short “What you’ll practice” fold or remove.
   - Keep tight unit lesson visible; deep dives remain behind `Deep-dive library`.
   - Remove internal “aux visual pack” / “aux/newversion course pack” user-facing copy
     (`js/views/calculus.js:173,714`; labs fold summaries `complex.js:137`, `geometry.js:183`,
     `graphs.js:256`, `numbertheory.js:484`; `js/views/quiz.js:94`).
   - Deep-dive page: open first worked example only; fold Further reading / More practice;
     keep one primary CTA at end.

7. **Reduce generator pool duplication / display** (optional data cleanup, “keep only best”):
   179 families include overlapping aux+native pairs (list in `CONTENT_QA.md` §3). For default
   course practice/auto-quiz pools prefer one family per skill (~6–8/unit, ~4–8/topic) and hide
   the rest from default selection. Keep ids for reproducibility. Curated pool stays capped.

8. **Add/promote 4 web-gold gems** (`web_gold_problems.json`, verified): `shadow-tip` (9/4 m/s),
   `open-box` (128 cm³), `washer-volume` (K=2/15), `polar-petal` (K=1/3). They fill real gaps
   (shadow related rates, open-box optimization, washer, polar area). Suggest adding to curated
   (32→36) and using an editorial 16–20-problem rotation for Problem of the Day instead of uniform
   random over all (avoid low-novelty days). Don’t bulk-import web banks.

## P2 — visual/motion polish

9. Consistent visual system: reduce dark hero/gradient count in study routes; keep one accent
   per screen; verify contrast of muted micro-labels; respect `prefers-reduced-motion`; test task
   screen at 390×844 and 1440×1000.
10. Labs hub: card = title + tagline + progress + Open (move previews into lab page); group lab
    mini-lesson + animation + formulas + facts into one `Learn` fold/tab.
11. Consider adding a `Start quietly`/Focus toggle in top bar persistence (`localStorage`) so
    students can enable the calm shell for any screen, not only during runners.

## Already verified / good — keep

- Content correctness: 3,222 generated tasks pass answer/diagnosis/render checks (except the
  la-det-3x3 TeX formatting above); 32 curated all pass; 56 exam questions pass; 16 tests green.
- Animations: 14 interactive canvases verified; now synced in `js/animations/`.
- The reference `aux/polish/zen_study.html` demonstrates the target task feel; screenshot in
  `zen_study.png`. Use it as a visual north star, not a required template.
