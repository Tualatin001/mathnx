# Third-party content notices

## MATH Level 4–5 Challenge exam paper

Curated and adapted from the **MATH dataset**:

- Paper: *Measuring Mathematical Problem Solving With the MATH Dataset*, Dan Hendrycks,
  Collin Burns, Saurav Kadavath, Akul Arora, Steven Basart, Eric Tang, Dawn Song,
  Jacob Steinhardt (NeurIPS 2021).
- Repository: <https://github.com/hendrycks/math> (code MIT license).
- Dataset card: <https://huggingface.co/datasets/qwedsacf/competition_math> (license: MIT).

The paper is embedded in `data/exams.yaml` (`math-level5-challenge`). Prompts were lightly
edited for display; solutions were rewritten/shortened for the TeX-subset renderer; hints and
suggestion strings were authored for Lattice; all answers are verified by `lattice verify`.
The MIT license permits reuse/modification with attribution; the original dataset copyright
belongs to its authors.

## Other datasets

Polymath datasets (periodic table, NASA planets, NOAA Mauna Loa CO₂) are credited in
`data/polymath/sources.yaml` and `docs/CREDITS.md`.

## Reused code

KINETICA (MIT), MathViz (MIT), complex-systems-rs framework patterns, and other reused/adapted
code are credited in `docs/CREDITS.md`; the KINETICA license text is reproduced in
`crates/sim/LICENSE-KINETICA`.
