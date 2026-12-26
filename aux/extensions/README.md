# Auxiliary extensions — Number Theory Lab + two exam papers

Additive content that plugs into Lattice's existing JSON banks without touching `src/` or core
`data/`. Everything is validated with Lattice's own loader and `selftest`.

## Contents

- `content/labs_extra.json` → **Number Theory Lab** (`numbertheory`), 3 categories × 7 drills:
  - `modular` — modular cycles, last digits, inverses, square residues mod 7
  - `divisibility` — gcd/lcm, divisor counting, primes, trailing zeros, σ(n)
  - `diophantine` — CRT, Fermat/Euler, inclusion–exclusion, φ(n), smallest n with 6 divisors
  - 12 formulas + 4 “beautiful facts” for the side panel
- `content/exams_extra.json` → two papers:
  - **`labs-checkpoint`** — Trig, Complex & Geometry Checkpoint (8 Q, 30 min): double-angle
    identities, sin 2θ, (1+i)⁸, roots of unity, quaternion half-angle, circumradius²,
    point–plane distance, Euler's formula with C components. Mirrors the five labs.
  - **`math-level5-challenge`** — MATH Level 4–5 Challenge (8 Q, 35 min): curated numeric-answer
    problems from the public MATH benchmark (MIT), covering modular arithmetic, divisor counting,
    unordered teams, binomial parity, roots of unity, inverse trig and a coordinate rotation.
- `build_data.py` — merges core `data/` + `content/` into `out/`; refuses duplicate ids; optional
  validation with the Lattice binary.
- `out/` — generated ready-to-use data directory:
  `lattice --data aux/extensions/out tui` (or CLI commands).
- `NOTICE.md` — provenance and per-row MATH dataset attribution.

Counts after merge: **7 papers / 56 questions**, **6 labs / 139 drills**, 9 playbooks.

## Use

```sh
# regenerate after core data changes
python3 aux/extensions/build_data.py --validate          # uses target/{release,debug}/lattice if present

# run the TUI with the augmented banks
./target/debug/lattice --data aux/extensions/out tui

# sample CLI checks
./target/debug/lattice --data aux/extensions/out data stats
./target/debug/lattice --data aux/extensions/out exams show math-level5-challenge --full
./target/debug/lattice --data aux/extensions/out labs show numbertheory --solutions
./target/debug/lattice --data aux/extensions/out labs play numbertheory --category modular --no-save
```

All base playbooks are copied unchanged, so every blitz mode still has its Example / Formulas /
Algorithm / Refs pages. The new lab is automatically listed in Labs & Drills, Reference and Data
& Modding (note: several TUI key hints/counts are currently hardcoded for the 5 default labs — see
`aux/REQUESTS.md`).

## Verification performed

- `lattice --data aux/extensions/out data validate` → OK (7 exams / 56 questions, 6 labs / 139
  drills, 9 playbooks).
- `lattice --data aux/extensions/out --state <tmp> selftest --seeds 5` → 374 checks, OK.
- CLI grading spot-checks: `labs check numbertheory nt-modular-1 4`, `labs play numbertheory
  --category modular --limit 2`, `exams check labs-checkpoint lc2 -24/25`,
  `exams check math-level5-challenge m5-2 47`, all correct.
- Every numeric answer independently checked with a Python verification script; rendered exam
  output inspected for stray LaTeX (no backslashes in `exams show` output).
- Full generated files live in `out/`; rerun `build_data.py` to incorporate later core edits.
