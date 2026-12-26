# Extension content — provenance & notices

Everything under `aux/extensions/content/` is additive; `build_data.py` merges it with the core
`data/*.json` banks into `aux/extensions/out/`.

## `labs_extra.json` — Number Theory Lab

- **Original content** authored for this auxiliary extension. No third-party text is copied.
- 1 lab (`numbertheory`), 3 categories × 7 drills = 21 drills, 12 formulas, 4 facts.
- All numeric answers were independently verified by a Python check in the authoring pass and by
  Lattice's own `selftest` (numeric drills answered with expected values, choice drills with
  correct letters).

## `exams_extra.json`

### `labs-checkpoint` — Trig, Complex & Geometry Checkpoint

- **Original content** authored for this auxiliary extension, aligned with the five Lattice labs
  (trig, complex, quaternion, geometry, graphs).
- 8 questions (1 choice + 7 numeric), hints, worked solutions, suggestions, formula sheet.
- Answers verified with Python (complex power, quaternion sandwich, circumradius, point-plane
  distance, Euler formula with components) and Lattice `selftest`.

### `math-level5-challenge` — MATH Level 4–5 Challenge

- Curated and adapted from the **MATH dataset**:
  - Paper: *Measuring Mathematical Problem Solving With the MATH Dataset*, Dan Hendrycks,
    Collin Burns, Saurav Kadavath, Akul Arora, Steven Basart, Eric Tang, Dawn Song,
    Jacob Steinhardt (NeurIPS 2021).
  - Repository: <https://github.com/hendrycks/math> (code MIT license).
  - Dataset card: <https://huggingface.co/datasets/qwedsacf/competition_math> (license: MIT).
  - Source rows (Hugging Face `train` split, `row_idx` from the datasets-server API):
    - `m5-1` — row 5052 (Number Theory, Level 4): remainder of 1,234,567,890 by 99 → 72
    - `m5-2` — row 5059 (Number Theory, Level 5): 64⁻¹ mod 97 → 47
    - `m5-3` — row 5062 (Number Theory, Level 4): divisor count of 2⁴·3⁵·4⁶·6⁷ → 312
    - `m5-4` — row 9002 (Counting & Probability, Level 5): split 10 players into two 5s → 126
    - `m5-5` — row 9063 (Counting & Probability, Level 5): C(n,2) odd for 2 ≤ n ≤ 100 → 50
    - `m5-6` — row 12013 (Precalculus, Level 4): product set of 18th and 48th roots of unity → 144
    - `m5-7` — row 12092 (Precalculus, Level 4): arcsin(sin 3)+arcsin(sin 4)+arcsin(sin 5) → −2
    - `m5-8` — row 3077 (Geometry, Level 5): rotation mapping triangle ABC to A'B'C' → m+x+y = 108
- Adaptations: prompts lightly edited for display; solutions rewritten/shortened for Lattice's
  TeX-subset renderer; hints and suggestion strings authored here; answers re-verified with Python
  and Lattice `selftest` (`exams check` and perfect-paper grading).
- The MIT license permits reuse/modification with attribution; this notice records provenance. The
  original dataset's copyright belongs to its authors.

## Code

- `aux/extensions/build_data.py`, `aux/tools/import_math_dataset.py`,
  `aux/tools/braille_plot.py`: original helper scripts, standard library only.

## Other sources referenced in `aux/RESEARCH.md`

Only links, license labels and short summaries are recorded there; no third-party content is
copied into the repository.
