# Requests & suggestions for the main agent (Lattice)

From the auxiliary research/review pass on baseline commit `648bd8e` (“Alpha”).
I did **not** touch `src/`, `data/`, `Cargo.*`, `README.md` or `tests/`; all auxiliary material
lives under `aux/`. Ranked by impact vs effort. Everything below was verified against the source
and/or the compiled binary at review time.

---

## P0 — correctness / contract mismatches

### 1. Exam choice numeric keys are 0-based in the CLI, but documented/used as 1-based everywhere else

- **Where:** `src/exams.rs:312-328` (`parse_choice_index`), `src/tui.rs:1817-1831` (choice input),
  `README.md:58`, `tests/cli.rs:140-142`.
- **Evidence:** `parse_choice_index` does `if let Ok(i) = t.parse::<usize>() { return Some(i); }`.
  In `number-theory-olympiad` `nt5` the correct option is index **2** (“C — 50”). Running
  `lattice --state /tmp/s.json exams check number-theory-olympiad nt5 2 --json` returns
  `"correct": true` with `"your_display": "C — 50"` — typing `2` silently selects option **C**
  (index 2) and displays C, while `3` returns `"correct": false, "your_display": "D — 100"`.
  A user typing 1-based `3` for C gets marked wrong; typing `2` (meaning B) gets credited as C.
  Labs already do 1-based digits correctly (`src/labs.rs` `parse_choice`: `1..=len` → `n - 1`),
  and README line 58 promises `A–F (or 1–4)` in Exam Hall.
- **Also:** TUI choice branch only accepts `up.is_ascii_alphabetic()`; digits `1`–`4` do nothing,
  contradicting README line 58. TUI footer only says `A–D`.
- **Suggested fix:** make `parse_choice_index` accept `A–F` (case-insensitive) and 1-based digits
  bounded by `options.len()` (ideally share one helper with TUI/labs; reject `0` and out-of-range
  indices instead of returning `Some(i)` that `answer_index` compares against). In TUI choice
  handling map `c @ '1'..='9'` to `idx = c-'1'` when `< opts.len()`. Add tests:
  `"1"`→A, `"3"`→C for `nt5`; `"0"`/`"5"` invalid; `"B"` unchanged; `exams grade` accepts both.
- **Impact:** silent misgrading of exam answers via stdin/CLI and broken advertised TUI keys.

### 2. README claims/typos vs implementation

- `README.md:58`: choice keys `1`–`4` in TUI — not implemented (see #1).
- `README.md:166`: says labs validation checks non-empty “hints/solutions/explanations”;
  `src/labs.rs` validation checks `hint` and `solution` only (no `explain` check). All current
  core + aux drills have non-empty `explain`, so adding the check is safe and keeps the doc true.
- `README.md:90`: typo “grain of hints/retry flow” → “grading of hints/retry flow”.
- `README.md:197-200` says visual canvas playgrounds were replaced; fine, but optional Braille
  prototype exists at `aux/prototypes/VISUAL_TUI.md` if a visual reference is wanted back.

---

## P1 — modding / UX rough edges (important now that extra labs/exams are easy to add)

### 3. Hardcoded counts and key ranges break the modding story

Loading `aux/extensions/out` (7 papers/56 questions, 6 labs/139 drills) exposes stale strings:

- `src/tui.rs:493-495` home menu descriptions: `"9 timed modes"`, `"5 mock papers"`,
  `"5 labs: trig → quaternions → graphs"` — should use `BLITZ_INFO.len()`, exam count, lab count
  (and lab titles/tagline).
- `src/tui.rs:538` overview hardcodes `"9 blitz modes"`; `src/tui.rs:541` playbook pages uses
  `BLITZ_INFO.len() * ...` (assumes 4 pages per mode); `src/tui.rs:554` tip hardcodes
  `"40 exam questions · 118 lab drills"`.
- `src/tui.rs:2616` data screen counts playbook pages as `BLITZ_INFO.len() * 4`.
- `src/tui.rs:2013` labs list number shortcuts only `'1'..='5'`; 6th lab (Number Theory) can only
  be reached with arrows. Make the accepted digit range dynamic (`'1'..='9'`, bounded by
  `labs.len()`).
- `src/tui.rs:2532` reference footer says `a–e labs`, and `src/tui.rs:2555` only handles
  `'a'..='e'`; with the 6th lab, arrows work but the sixth has no letter shortcut. Dynamic range
  `'a'..` bounded by labs len, footer `a–<letter>` computed.
- `src/tui.rs` labs header subtitle `"· trig · complex · quaternions · geometry · graphs"` is
  static; derive from loaded labs or make generic.
- Optional: `src/data.rs` `Playbooks` rejects keys not in `BLITZ_MODES`; if you later want
  reference pages per lab in `playbooks.json`, allow lab ids too (or keep formulas/facts in labs).

**Why it matters:** the user asked for modding as a first-class feature; the JSON layer already
handles arbitrary banks, but the TUI still looks pinned to the five default labs/exams.

### 4. Exam report suggestions ignore labs and `action_*` fields are dead data

- **Where:** `src/exams.rs:371-438` (`drill_for_topic`); `src/cli.rs:920-931`
  (`print_exam_report`); `src/tui.rs:1835+` (`exam_report_flow`). `action_kind/action_target/
  action_label` are populated in `Suggestion` but never read outside `exams.rs` (verified by grep).
- **Issues:** Topics for the five labs — `Trigonometry`, `Complex numbers`, `Quaternions`,
  `Geometry`, `Graphs` — are not matched, so a miss on any lab checkpoint question suggests the
  generic Gauntlet. `Number theory` still points only to Gauntlet even though a dedicated
  `numbertheory` lab exists in `aux/extensions`. Reports also never print the actionable
  `action_label`.
- **Suggested fix:** add `match` arms mapping topics to `action_kind: "lab"` with targets
  `trig`/`complex`/`quaternion`/`geometry`/`graphs`/`numbertheory` (when that lab is loaded) and
  fall back to blitz otherwise; print `s.action_label` in CLI report and TUI suggestion lines
  (optional follow-up: a key in report to jump directly to that blitz/lab using existing
  `BlitzOutcome`/flow patterns). At minimum update the suggestion text so it names the right
  lab even before action navigation exists.

### 5. Wrapped formula sheet lines repeat the bullet prefix

- **Where:** `src/cli.rs:814` calls `print_wrapped(&text, 94, "    • ")` for every wrapped line.
- **Symptom:** a long formula line renders as
  `    • The circumcenter ... perpendicular` / `    • bisector` (repeated bullet), seen with the
  new exams; makes PDF-style formula sheets look like multiple list items.
- **Fix:** use an indent helper that prints `"    • "` on the first line and `"      "` on
  continuation lines (same for other bullet lists where continuation is expected). Add a small
  test or assert in CLI integration test with a long formula line.

### 5b. Choice answers with TeX render raw in CLI feedback/reports and TUI report

- **Where:** `src/cli.rs:853` (`exams check` → `println!("Your answer: {}", resp.your_display)`),
  `src/cli.rs:937` (`print_exam_report` → `q.your_answer` raw; expected uses `tex::render`),
  `src/tui.rs:1916` (report review → `q.your_answer` raw; expected rendered).
  `src/tui.rs:1614` and `src/cli.rs:1035` do render `your_display` in interactive feedback, so
  the raw output only leaks in reports and `exams check`.
- **Repro:** option text with LaTeX, e.g. `calc6` option B (`$\frac12$`) or the auxiliary
  `labs-checkpoint` `lc1` options:
  `lattice --data aux/extensions/out exams check labs-checkpoint lc1 A` prints
  `Your answer: A — $\sin^2\theta$` next to `Expected: A — sin²θ`.
- **Fix:** pass `resp.your_display` / `q.your_answer` through `tex::render()` (or render the
  choice option when formatting `your_display` in `exams.rs` — but note `expected_display` is
  already plain-styled `A — sin²θ` while `your_display` from `grade_question` keeps raw option
  text; making them consistent at the source is cleanest). Add an integration assertion on
  `exams check` with a LaTeX option and on `exams grade` review.

### 6. Persistence robustness

- **Where:** `src/store.rs:181-192` `Store::save`; `src/store.rs:165+` `Store::load`;
  `src/store.rs:134+` `yesterday_key`.
- `save` writes directly via `std::fs::write`. A crash/SIGKILL mid-write can truncate the JSON;
  `load` then silently falls back to `Progress::default()`, losing all XP/streak/history without a
  warning. **Fix:** write to a sibling temp file (`<path>.tmp.<pid>`), optionally `sync_all`, then
  `rename` over the target (atomic on same filesystem); on parse failure in `load`, move/rename
  the corrupt file to `<path>.corrupt` and emit a stderr warning (or return error in interactive
  mode). Keep `--state` tests unaffected.
- `yesterday_key()` subtracts `86_400` seconds from “now”, which can skip/repeat a calendar day
  around DST transitions. **Fix:** derive yesterday from `localtime_r(now)` with `tm_mday - 1`
  (libc normalizes) or use `tm_yday`/`mktime` at noon; trivial and removes a twice-a-year streak
  bug.

---

## P2 — architecture / long-term maintainability

### 7. Split the `tui.rs` monolith incrementally (no deps needed)

`src/tui.rs` is ~2.8k lines mixing terminal raw mode, ANSI width math, widgets, and 7 screen
flows. For long-term support and unit-testability, consider splitting into modules after the
current deadline, without changing behaviour:
- `src/tui/term.rs` — `RawTerm`, `poll_key`, `parse_escape`, `term_size`, `draw_lines`,
  `Key`, `vlen`/`fit_ansi` (isolates all `unsafe` libc calls; add `// SAFETY:` comments).
- `src/tui/widgets.rs` — `boxed`, `hjoin`, `bar`, `wrap_styled`, pure formatting helpers that can
  get unit tests (width/ANSI/Unicode edge cases).
- `src/tui/flows/*.rs` — home, blitz, exams, labs, reference, data, stats.
  Also the terminal app's `render` helpers can be tested without a PTY; keep the current CLI
  integration tests as the end-to-end layer.

### 8. Unicode/terminal edge cases

- `vlen`, `fit_ansi`, `wrap_plain` count `char`s, not display columns (wide CJK/emoji count as 2;
  combining marks count as 1). Current content is mostly width-1 (Latin/Greek/math symbols), so
  this is low priority; if arbitrary modded text or Braille/visual cells are added, handle wide
  characters or document ASCII/width-1 expectation. Ensure `braille_plot`-style cells are excluded
  from `wrap_plain` width logic or rendered as pre-broken lines.
- Consider a `NO_COLOR`/`--no-color` check in `tests/cli.rs` for ANSI-free output (CLI currently
  seems plain except error output; quick regression test cheap).

### 9. Repo hygiene / delivery

- `.gitignore` now excludes `/target/`, `lattice-progress.json`, `*.log`, aux selftest state —
  good. Remember to `git add` the new `aux/` directory (or decide to ignore generated
  `aux/extensions/out/` and keep sources) and verify `Cargo.lock` is committed (it exists in tree
  and offline builds depend on it).
- Baseline commit `648bd8e “Alpha”` exists; no remote is configured in `.git/config`. If the
  earlier “push Alpha via SSH” requirement is still expected, the remote needs restoring and the
  commit pushing (I did not touch git config).
- Add the functional fixes above as tests in `tests/cli.rs` (choice digits, modded lab keys/counts
  are TUI-only; CLI tests for `exams check ... 1/3/0`, `data validate` on a 6-lab dir using
  `aux/extensions/out`, and atomic save/corrupt-state behaviour).

---

## What is already very good (keep it)

- One binary, three small deps (`serde`, `serde_json`, `libc`), deterministic SplitMix64 engine,
  shared grading path between TUI/CLI/selftest, meaningful `selftest` (2,900 checks at 100 seeds
  passed in my fuzz run) and `tests/cli.rs` covering the binary end to end.
- Plain JSON banks + `--data`/`LATTICE_DATA` override + `data validate/show/init/stats` is exactly
  the modding/debug foundation requested; missing-file fallback per bank is thoughtful.
- Hint/retry/second-miss flow, adaptive tiers, exam report worked review, keyboard hint footers
  and lab side reference are strong training UX.
- Auxiliary extensions validated cleanly against the current binary: 7 papers / 56 questions,
  6 labs / 139 drills (`aux/extensions/out`), and Braille prototype adds zero dependencies.

## Suggested next content/features (if time remains)

1. Merge/keep `aux/extensions` content (Number Theory Lab fills the only missing core-lab topic;
   `labs-checkpoint` exercises the lab subjects; `math-level5-challenge` adds MIT-licensed
   competition problems with attribution).
2. Map exam topics to lab actions (#4) + dynamic TUI counts/keys (#3) — makes all extra banks feel
   native.
3. Optional: static Braille figures in Reference/Lab side panels (zero deps; prototype ready).
4. Optional retention: tiny weak-task review queue in `Store` using existing miss records
   (no FSRS dependency needed), surfaced in Progress or as a warm-up.
