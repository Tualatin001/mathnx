# Lattice debug TUI/CLI

Optional Linux terminal/CLI companion for debugging and headless checks. The main Lattice app is the web stack in the repository root — see `../../README.md`.

**See the math. Then solve it.** A debloated Linux math trainer: one Rust binary with a full terminal app, a scriptable CLI, deterministic exercise engines, editable YAML exercise banks and a built-in selftest.

No browser, no JavaScript, no Python, no screenshots, no intermediaries. Everything you can click in the TUI you can also drive from a pipe or a test.

```
cargo build --release --offline
./target/release/lattice                 # opens the TUI on a TTY
./target/release/lattice --help
cargo test --offline                     # unit + end-to-end CLI tests
./target/release/lattice selftest        # audit every bank, generator and grader
```

Requirements: Rust (edition 2024) on Linux/Unix, a UTF-8 terminal of at least 72×20 for the TUI. The release binary is ~1.8 MB. Direct dependencies are only `serde`, `serde_json` and `libc` (for termios/poll/ioctl); the random generator, TeX renderer, terminal UI and test harness are in-tree.

---

## What is inside

| Area | Contents |
| --- | --- |
| **Blitz Arena** | 9 timed modes: Gauss, Determinants, Products, Operative Gauntlet, Trig, Complex, Quaternion, Geometry, Euler Graphs. 3 adaptive tiers, combo/XP scoring, instant checks, hints that keep the task open, worked answer on the second miss. Every mode has a 4-page playbook (Example · Formulas · Algorithm · Refs). |
| **Exam Hall** | 7 papers, 56 questions (canonical YAML bank shared with the root server and Dioxus edition). Hints, formula sheet, per-question checking with worked solutions, then a diagnostic report with topic stats, suggestions and full worked review. |
| **Labs & Drills** | 7 labs, 161 drills: Trig (23), Complex (24), Quaternion (20), Geometry (30), Graphs (21), Number Theory (21), Linear Algebra (22). Each lab has formulas and “beautiful facts” in a side reference panel. |
| **Reference** | All 9 playbooks and all lab formula/fact sheets in one pager. |
| **Data & Modding** | Canonical banks are versioned YAML in `../../lattice-rs/data/` (embedded by default). Override any file via `--data DIR` or `LATTICE_DATA` (YAML preferred; legacy JSON accepted). Inspect, validate, export and initialise banks from the CLI. |
| **Progress** | Local JSON profile: XP, daily goal, day streak, per-mode solved/attempts, recent blitz runs, recent exam attempts, personal bests. |

Blitz tasks are generated algorithmically and are reproducible from `(mode, level, seed)` — see `lattice blitz task ... --seed N`.

---

## Terminal app (TUI)

Run `lattice` with no arguments on an interactive terminal (or `lattice tui`).

### Home
- `↑`/`↓` or `j`/`k` select, `Enter` open, `1`–`6` jump directly, `q` quit.
- Sections: **Blitz Arena**, **Exam Hall**, **Labs & Drills**, **Reference**, **Data & Modding**, **Progress & Stats**.
- The header always shows XP, streak and daily XP/goal. `Ctrl-C` quits from anywhere and restores the terminal.

### Blitz Arena
- **Select screen:** `↑`/`↓` or `1`–`9` pick a mode; `←`/`→` cycle round length (3:00 / 5:00 / 10:00); `PgUp`/`PgDn` flip the playbook preview; `Enter` starts; `Esc` goes home.
- **Run screen:**
  - Type values in order for multi-field answers; separate with spaces or commas (`-10 11`, `(3, 3)`). `Tab` inserts a space, `Backspace` edits, `Ctrl-U` clears.
  - `Enter` checks. A **miss** resets combo, shows a vivid method hint and **keeps the same task open**. A **second miss** reveals the worked answer while the task still waits for you. A retry solve earns +5 XP; a first-try solve earns 10 + speed bonus + combo bonus.
  - Two consecutive first-try solves raise the tier (Foundation → Flow → Overdrive); a miss drops one tier.
  - Correct answers auto-advance after a short beat; press `Enter` to skip the wait.
  - `PgUp`/`PgDn` (or `←`/`→`, `[`/`]`) page the playbook side panel: Example, Formulas, Algorithm, Refs.
  - `S` finishes early and shows the summary with everything solved so far. `Esc` asks before leaving (unsaved).
- **Summary:** rank, first-try count, accuracy, best combo, average time, XP, skill split bars, pace targets, coach notes and a worked review of every task that needed a hint (your answers, correct answer, hint, worked steps). Scroll with `↑`/`↓`/`PgUp`/`PgDn`; `r` reruns the mode, `e` opens Exam Hall, `Enter` returns to the arena.

### Exam Hall
- **List:** `↑`/`↓` or `1`–`5` select, `Enter` sit the paper, `Esc` home.
- **Paper screen:**
  - Numeric questions: type a number/fraction/decimal and press `Enter` to check. An empty `Enter` skips to the next question.
  - Choice questions: press `A`–`F` (or `1`–`4`) to check immediately. Press another option to change a checked answer.
  - `h` reveals the next hint (cycles off after all); `f` opens the scrollable formula sheet (`↑`/`↓`, `PgUp`/`PgDn`, `f`/`Esc` closes).
  - After checking: `Enter` moves on (or grades the paper on the last question); `e` edits a numeric answer; `PgUp`/`PgDn`/`Tab`/`Shift-Tab` move between questions; `↑`/`↓` scroll long content.
  - `q` grades immediately; `Esc` leaves with confirmation (answers discarded).
- **Report:** score/rank, per-topic bars, personalised suggestions, and the full worked review. `↑`/`↓` scroll, `r` retakes, `Enter` goes back. XP is saved automatically (`correct × 10`, +20 for a perfect paper).

### Labs & Drills
- Choose a lab, then a category. Numeric answers accept integers, decimals, fractions (`3/5`) and multi-field tuples (`-10 11`, `(3, 3)`). Choice drills are answered with `A`–`F` or `1`–`8`.
- First-try solves give +10 XP; a solve after a hint gives +5 XP. On a miss the task stays open with a hint; the second miss reveals the full worked answer.
- `PgUp`/`PgDn` flip the right-hand reference between formulas and each fact. `Esc` returns to the categories. After the last task a completion card offers `r` restart or `Enter` back.
- Below 100 columns the reference side panel is hidden; the keys still work.

### Reference, Data, Stats
- **Reference:** `↑`/`↓` choose one of 9 playbooks or 7 lab references (`1`–`9`, `a`–`g` also jump); `Enter` opens a pager (`PgUp`/`PgDn`/`←`/`→` page, `↑`/`↓` scroll, `Esc` back).
- **Data & Modding:** active data directory, per-file sources, audit status, modding workflow and CLI cheat-sheet (scrollable).
- **Progress & Stats:** totals, daily goal bar, per-mode stats, recent blitzes and exam attempts (scrollable).

---

## Command-line tools

```
lattice [GLOBAL OPTIONS] <COMMAND>
```

**Global options** (accepted anywhere): `--data DIR`, `--state FILE`, `--json`, `--no-color`, `-h`/`--help`, `-V`/`--version`.

**Exit codes:** `0` success/correct, `1` wrong answer or failed validation/selftest, `2` usage/runtime error.

| Command | What it does |
| --- | --- |
| `tui` | Launch the terminal app (default when no command is given on a TTY). |
| `selftest [--seeds N] [--json]` | Audit data + engines: all modes × tiers × seeds, grain of hints/retry flow, every exam answer/perfect/blank paper, every lab drill answer, playbooks. |
| `data path` | Print active data directory or `embedded defaults`. |
| `data list` | Show each bank file and whether it is external or embedded. |
| `data stats [--json]` | Counts per exam, lab category, playbook. |
| `data validate [--json]` | Parse and validate all banks + cross-references. |
| `data show <exams\|labs\|playbooks> [--id ID]` | Print pretty JSON (parsed from canonical YAML); `--id` selects one exam, lab or playbook mode. |
| `data init [DIR] [--force]` | Write editable YAML copies of the three embedded banks. |
| `blitz list [--json]` | List the 9 blitz modes. |
| `blitz task <mode> [--level 1-3] [--seed N] [--show-answer] [--json]` | Echo a deterministic generated task. Without `--show-answer` no answer leaks (JSON is the public task only). |
| `blitz check <mode> --level N --seed N --answer "..." [--json]` | Grade an answer against the seeded task; prints hint on a miss. |
| `blitz play <mode> [--duration S] [--seed N] [--json] [--no-save]` | Line-oriented REPL on stdin/stdout. Same hint/retry/second-miss rules as the TUI; saves the result unless `--no-save`. `--seed` makes the task stream reproducible. `--json` emits JSON Lines events (`start`, `task`, `answer`, `summary`). |
| `blitz sim <mode> [--runs N] [--tasks N] [--seed N] [--with-miss] [--json]` | Headless engine simulation (solves tasks with deterministic seeds, optionally injects a miss/retry) for regression and timing-free checks. |
| `exams list [--json]` | List papers. |
| `exams show <id> [--raw] [--full] [--json]` | Render a paper (TeX converted to Unicode unless `--raw`). Default output/public JSON hides answers; `--full` exposes answers/solutions for modding. |
| `exams check <id> <qid> [answer...] [--json]` | Check one question. Answer may be positional, `--answer`, or piped on stdin. |
| `exams grade <id> --answers <file\|-> [--elapsed S] [--save] [--json]` | Grade a whole paper from a JSON object `{qid: answer}` or `qid=answer` lines. Prints the full report; `--save` adds it to the profile. |
| `labs list [--json]` | List labs, categories, drill counts. |
| `labs show <lab> [--solutions] [--json]` | Show all drills; `--solutions` adds answers, hints and worked steps (plain `--json` always has full data). |
| `labs check <lab> <task-id> [answer...] [--json]` | Grade one drill headlessly. |
| `labs play <lab> [--category ID] [--limit N] [--seed N] [--json] [--no-save]` | Line-oriented drill REPL; same hint/solution flow; saves XP/attempts unless `--no-save`. |
| `stats [--json]` | Show the local profile. |
| `reset --yes` | Clear the active profile. |

### Examples

```sh
# Inspect any generated task and its worked answer (great for authoring/tests)
lattice blitz task quaternion --level 2 --seed 7 --show-answer

# Grade the same task from a script
lattice blitz check quaternion --level 2 --seed 7 --answer "0 1 0"

# Simulate a whole mode with a deliberate miss/retry
lattice blitz sim geometry --runs 3 --tasks 10 --seed 42 --with-miss --json

# Pipe an exam answer without touching a browser
printf '3\n' | lattice exams check linear-algebra-midterm la1

# Grade a full paper from a file and save the result
lattice exams grade linear-algebra-midterm --answers answers.json --elapsed 900 --save

# Play two Trig choices via stdin and inspect the recorded progress
printf 'b\nA\nB\n' | lattice --state /tmp/me.json labs play trig --category identity --limit 2
lattice --state /tmp/me.json stats --json

# Audit everything
lattice selftest --seeds 25
```

---

## Exercise data & modding

```
lattice-rs/data/     canonical YAML (embedded; schema + version headers)
  exams.yaml       7 papers / 56 questions (prompts in TeX subset, hints, answers, solutions, suggestions, formula sheets)
  labs.yaml        7 labs / 161 drills (prompt, hint, solution, explanation, numeric answers or options) + formulas + facts
  playbooks.yaml   9 blitz playbooks × 4 pages (Example, Formulas, Algorithm, Refs)
```

**Resolution order for the data directory:**
1. `--data DIR` (must exist)
2. `LATTICE_DATA=DIR`
3. `./data` if it contains any bank file
4. directories next to the binary (`data`, `../share/lattice/data`, `../../data`)
5. embedded copies compiled into the binary

Missing files fall back to embedded defaults per file, so a partial override is safe. Invalid files produce readable errors instead of panicking:

```sh
lattice data init ./my-data        # write editable copies
$EDITOR ./my-data/labs.yaml
lattice --data ./my-data data validate
lattice --data ./my-data tui
```

Useful inspection commands: `data stats`, `data show exams --id …`, `data show labs --id trig`, `data show playbooks --id quaternion`, `exams show … --full`, `labs show trig --solutions`. Both `exams.yaml` and `labs.yaml` are validated for unique ids, answer shapes, choice ranges, numeric consistency and non-empty hints/solutions/explanations; `playbooks.yaml` must cover every blitz mode and all three enforce their `schema`/`version` headers. Legacy `.json` files in a custom `--data` directory are still accepted.

**Progress file:** `--state FILE` › `LATTICE_STATE` › `$XDG_DATA_HOME/lattice/progress.json` › `$HOME/.local/share/lattice/progress.json` › `./lattice-progress.json`. It is plain JSON; use `--state` to isolate experiments or tests.

### Extension bundle provenance
The optional extension pack (Trig/Complex/Geometry Checkpoint, MATH Level 4–5 Challenge, Number Theory Lab and Linear Algebra Lab) is now merged into the canonical `lattice-rs/data/*.yaml` banks. Historical build artifacts remain under `../../aux/extensions/out/` for provenance:

```sh
python3 ../../aux/extensions/build_data.py --validate --bin ./target/release/lattice
./target/release/lattice --data ../../aux/extensions/out data stats
./target/release/lattice --data ../../aux/extensions/out tui
```

---

## Engine and architecture

```
src/
  main.rs      entry point, global flags, SIGPIPE handling, TTY autodetect
  labs.rs      lab bank validation and drill grading (canonical YAML + legacy JSON)
  data.rs      embedded/external YAML loading, playbook validation, audit, init
  render.rs    plain-text rendering of blitz tasks (systems, determinants, vectors, quaternion pairs, expressions)
  store.rs     progress JSON, XP/streak/daily goal, recent runs/attempts
  cli.rs       argument parsing and every command (incl. selftest and line REPLs)
  tui.rs       terminal primitives (raw mode, ANSI frame buffer, keys) and all TUI flows
  util.rs      word wrapping / centering
tests/cli.rs   end-to-end binary tests: blitz determinism/checks/sim, exams, labs play/state, data modding, selftest, TTY guard
```

- **Shared engines.** `blitz`, `exams`, `linalg` and `tex` live in the workspace crate `../../lattice-rs/crates/engine` (`lattice-engine`) and are consumed unchanged by this TUI, the root JSON server and the Dioxus server.
- **Deterministic by construction.** All blitz tasks come from a seeded SplitMix64 RNG in-tree, so `blitz task --seed`, `blitz check --seed`, `blitz sim`, `selftest` and unit tests are reproducible. No `rand` dependency.
- **One grading path.** TUI, CLI and selftest share `blitz::grade_expected`, `exams::check_question`/`build_report`, `labs::check_lab_task` and `store::Store`.
- **Selftest as foundation.** `lattice selftest --seeds 25` runs thousands of assertions across every bank and generator; `tests/cli.rs` exercises the compiled binary end-to-end. Use these before/after editing data or generators.
- **Simple terminal layer.** ANSI SGR + alternate screen, a whole-frame string buffer, `libc` for raw mode/poll/termios/winsize only. No curses/TUI crates.
- **Release profile:** `opt-level = 3`, thin LTO, single codegen unit, stripped binary (~1.8 MB).

### Notes on debloating
- The earlier web frontend (JS/CSS/HTML/fonts/Python launcher/package.json) and the axum/tokio/rand/mime_guess server stack were removed; the project is one Rust crate, one language, three small dependencies.
- The web app in the repository root (`index.html`, `js/`, `css/`, `server/`) is the primary GUI and keeps the visual canvas playgrounds (Graph Studio, Transform Lab, drag-and-drop labs). This folder is only the terminal/CLI debug companion: the exam/lab/playbook content is mirrored in `data/` for fast headless checks.
- Blitz task generation, exam checking, lab grading, XP/streak logic and progress tracking remain fully functional offline.

### Development loop
1. Edit code or canonical `../../lattice-rs/data/*.yaml`.
2. `cargo test --offline` — unit tests plus binary-level integration tests.
3. `lattice selftest --seeds 25` — data and engine audit.
4. `lattice blitz task … --show-answer` / `lattice data show …` — inspect any exercise without launching anything.
5. `lattice` — play in the TUI; `Ctrl-C` exits cleanly.
