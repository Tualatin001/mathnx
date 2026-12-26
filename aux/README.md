# Auxiliary work (`aux/`)

Helper/auxiliary material for the Lattice project. **Nothing here modifies the core app** —
`src/`, `data/`, `Cargo.*`, `README.md` and `tests/` are untouched. Everything is additive content,
research, tooling or proposals that the main agent can merge or ignore.

## Index

| Path | What it is |
| --- | --- |
| `aux/RESEARCH.md` | Curated open exercise banks, datasets, Rust/TUI/terminal-visual references, learning-design patterns and prioritised ideas — with links, licences and integration notes. |
| `aux/REQUESTS.md` | Concrete, verified improvement requests for the main agent (P0 bugs, P1 modding/UX edge cases, P2 architecture/cleanup), each with file/line evidence, repro and suggested fix. |
| `aux/extensions/` | Ready-to-use additive JSON banks + merge/validate script: **Number Theory Lab** (21 drills, 12 formulas, 4 facts) and **2 exam papers** (`labs-checkpoint`, `math-level5-challenge`). Output in `aux/extensions/out/` works with `lattice --data aux/extensions/out ...`. See `aux/extensions/README.md`. |
| `aux/extensions/NOTICE.md` | Provenance/licence attribution (MATH dataset rows, original content). |
| `aux/tools/import_math_dataset.py` | Stdlib-only importer sampling numeric-answer rows from the public MATH dataset via Hugging Face API. |
| `aux/tools/braille_plot.py` | Dependency-free Unicode Braille plotting prototype (functions, implicit curves, complex roots, geometry). |
| `aux/prototypes/VISUAL_TUI.md` | Design note + Rust integration sketch for restoring terminal visuals inside the debloated TUI. |
| `aux/newversion/` | **New-version content pack** for the “more lessons, tasks, interesting problems, vivid animated explanations” brief: 12-lesson calculus course + 6 extra lessons, 14 interactive animated canvas explanations (gallery + preview), 40 procedural generators with mistake-specific feedback + daily interesting mix, 32 curated interesting problems, a reference lesson/practice preview UI, and schema-compatible integration modules (`integrations/`) for the live app. Start with `aux/newversion/README.md` and `aux/newversion/integrations/README.md`. |
| `aux/polish/` | **Calm UX + content-quality pass** for the new version: `UX_AUDIT.md` (prioritized interaction/UI polish, “supreme enlightenment” rules), `zen_study.html`/`.png` (standalone calm task-flow reference prototype), `calm-mode.css` (optional focus-mode overrides), `CONTENT_QA.md` (automated audit of 179 generators / 3,222 tasks, 32 curated, 25 lessons, 56 exams), `WEB_SOURCING.md` (parsed CLP-1 / Active Calculus / MIT OCW; selective gold additions), `web_gold_problems.json`, `audit_content.mjs`, `REQUESTS.md`. |
| `aux/prototypes/samples/` | Rendered Braille sample figures (damped sine, fifth roots of unity, triangle+circumcircle, ellipse). |

## Quick start with the extensions

```sh
# rebuild merged banks from current core data + aux content
python3 aux/extensions/build_data.py --validate

# TUI with 7 papers / 56 questions and 6 labs / 139 drills
./target/debug/lattice --data aux/extensions/out tui

# or without touching core data
./target/debug/lattice --data aux/extensions/out data stats
./target/debug/lattice --data aux/extensions/out exams show labs-checkpoint --full
./target/debug/lattice --data aux/extensions/out labs show numbertheory --solutions
```

## What was verified

- `data validate` + `selftest --seeds 5` on `aux/extensions/out`: OK (7 exams / 56 questions,
  6 labs / 139 drills, 9 playbooks; 374 checks).
- Core selftest snapshot with `--seeds 100`: 2,900 checks OK (no generator failures found).
- New numeric answers independently re-checked in Python; rendered exam output inspected for
  TeX/renderer artefacts.
- Concrete bugs found in the current core (choice index base mismatch, TUI choice digits vs docs,
  repeated formula bullets, hardcoded modding counts/keys, non-atomic progress save, DST streak
  edge) are documented in `aux/REQUESTS.md`.
