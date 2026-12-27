# API & contracts — Lattice

Base URL: `http://127.0.0.1:4173` (override: `python3 serve.py <port>` / `cargo run ... -- <port>`).
Errors: HTTP `4xx/5xx` + structured JSON `{"error":"message","code":"…","status":…}` (API errors always include `error`; `code`/`status` are included for extractor and static failures). Requests require `Content-Type: application/json`; bodies over 64 KiB return 413.
Frontend wrapper: `js/api.js` — `apiGet(path)`, `apiPost(path, body)`, `ApiUnavailableError`, `backendHintHTML()`.

---

## 1 · Endpoints

| Method · path | Input | Output |
| --- | --- | --- |
| `GET /api/health` | — | `{ok, service, version, exams, blitz_modes[]}` |
| `POST /api/blitz/start` | `{mode, duration_secs?}` | `{session_id, mode, duration_secs, task}` |
| `POST /api/blitz/answer` | `{session_id, task_id, answer:[string], elapsed_ms?}` | grade + feedback + next task |
| `POST /api/blitz/finish` | `{session_id}` | `BlitzSummary` |
| `GET /api/exams` | — | `{exams: ExamSummary[]}` |
| `GET /api/exams/{id}` | — | `PublicExam` |
| `POST /api/exams/{id}/check` | `{question_id, answer}` | `CheckResponse` |
| `POST /api/exams/{id}/submit` | `{answers:{[qid]:string}, elapsed_secs?}` | `ExamReport` |
| `GET /*` | — | static file from repo root; cache-control `no-store` |

Static host is an explicit allow-list: `index.html` plus `js/`, `css/`, `assets/` only. Everything else — including `lattice-rs/`, `server/`, `target/`, `tools/`, `aux/`, `tests/`, `docs/`, dotfiles, traversal segments and symlink escapes — returns a structured JSON 404 after canonicalization (`canonicalize` + root containment check). All responses carry CSP, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, COOP/CORP and a minimal Permissions-Policy. Root: `LATTICE_STATIC` env → cwd with `index.html` → parent of `server/`. Startup validates canonical YAML assets and requires `index.html`.

---

## 2 · Blitz

**Modes** (`blitz_modes`): `gauss`, `det`, `products`, `gauntlet`, `trig`, `complex`, `quaternion`, `geometry`, `graphs`.
**Duration**: UI 180 / 300 / 600 s; API accepts 10–1800 s (default 300).

### Task
```json
{
  "id": "…", "kind": "…", "level": 1,
  "title": "…", "instruction": "…",
  "data": {},
  "answer_shape": {"type": "scalar|vector|matrix|…", "labels": ["A","B"]},
  "fields": ["x", "y"]
}
```

### `POST /api/blitz/answer` response
```json
{
  "correct": false,
  "expected": [],
  "explanation": "…",
  "hint": "…",
  "show_solution": false,
  "attempts_on_task": 1,
  "xp_gained": 0, "xp_total": 0,
  "combo": 0, "best_combo": 0,
  "solved": 0, "first_try_solved": 0, "attempts": 1,
  "accuracy": 0.0,
  "level": 1, "level_streak": 0,
  "next_task": { "…Task": "null on miss (same task stays)" },
  "finished": false, "late": false, "time_left_ms": 299000
}
```
- First miss: `expected: []`, task stays open; hint + retry.
- Second miss: `show_solution: true` with expected + explanation; task still active.
- Correct: `next_task` provided; adaptive tier ± on combo/streak.

### `BlitzSummary`
`session_id, mode, duration_secs, elapsed_secs, solved, first_try_solved, attempts, accuracy, best_combo, xp, avg_time_ms, level, rank, rank_tier, targets{gold,silver,bronze}, by_kind[{kind,label,attempts,correct,accuracy,avg_time_ms}], coach[]`.

---

## 3 · Exams

### `ExamSummary`
`id, title, subtitle, description, source, duration_minutes, difficulty, accent?, topics[], question_count`.

### `PublicExam`
`ExamSummary` + `formula_sheet[{title, lines[]}]` + `questions[{id, topic, skill, difficulty, type, prompt, figure?, hints[], options?[]}]` (no answers).

### `POST /api/exams/{id}/check`
```json
{
  "question_id": "q1",
  "correct": true,
  "expected_display": "…",
  "expected_choice_index": null,
  "your_display": "…",
  "solution": "…",
  "suggestion": "…",
  "skill": "…",
  "topic": "…"
}
```

### `POST /api/exams/{id}/submit`
```json
{
  "exam_id": "…", "title": "…", "subtitle": "…",
  "total": 8, "correct_count": 6, "answered_count": 8, "skipped_count": 0,
  "score_pct": 75.0, "elapsed_secs": 900, "duration_secs": 1800,
  "rank": "…", "rank_tier": "…",
  "by_topic": [{"topic": "…", "correct": 2, "total": 3, "pct": 66.7}],
  "suggestions": [{"title": "…", "body": "…", "action_kind": "…", "action_target": "…", "action_label": "…"}],
  "questions": [{"id": "…", "prompt": "…", "your_answer": "…", "correct": false, "answered": true,
                 "expected_display": "…", "solution": "…", "suggestion": "…", "…": "…"}]
}
```
Numeric answers accept integers, decimals, fractions (`2/9`), unicode minus. Choice answers accept option text or index string.

---

## 4 · Browser-side contracts

### Task schema (`js/quiz/core.js` → `QuizRunner`)
```js
numericQuestion({ subtopic, title, difficulty, prompt, answer, answerDisplay, tolerance?,
  hints[], solution, explain, concept?, mistakes[{value, tag, reason, hint?}], meta? })

choiceQuestion({ …, options[{text|source, correct, reason}], correctIndex, rng })
```
Runner fields: `type` (`numeric|choice`) · `prompt` · `hints[]` · `solution` · `explain` · `concept{label,formula}` · `answer` · `answerDisplay`.
Diagnosis: `mistakes[].value` → `diagnoseMistake`; choice `options[].reason`.
Curated defs: `gen(rng, level) → task`; `getCuratedProblem(id, seed)` wraps with id/topic/meta.

### Runner callbacks (`QuizRunner`)
```js
new QuizRunner(container, {
  questions, meta{mode,title,eyebrow,icon,color}, timerSeconds?,
  asideHTML?, xpFirst=10, xpRetry=5, backLabel?, retryLabel?,
  onAnswer?(question, result), onFinish?(result) → {headline?, subline?, extraHTML?, actions?, retryLabel?, reviewNote?},
  onBack?(), onRetry?()
})
```
`result`: `total, solvedCount, unanswered, firstTryCount, retryCount, attempts, xpEarned, timeSecs, timedOut, accuracy, bestStreak, results[{question, firstTry, attempts, mistakes, raw, xp, revealed, timeMs, hintsUsed}]`.

### TeX subset (`js/math/tex.js`)
- `renderMathText(src)` → paragraphs + `$…$` / `$$…$$`
- `renderInlineMathText(src)` → inline
- Support: fractions · roots · `^`/`_` · `\lim` · `\sum` · `\int` · matrices · cases · overlines · `\text` · `\mathbb` · `\vec` · `\bar`/`\overline` · `\mapsto` · Greek/symbols
- Guard: tests forbid double-sign artifacts (`--`, `+-`, `\cdot-`)

### Persistence keys
`lattice.progress.v2`, `lattice.course.v1`, `lattice.blitz.v1`, `lattice.exams.v1`, `lattice.theme`, `lattice.arena.duration`, `lattice.arena.playbook.*`, `lattice.daily.attempt.v1`.
See `docs/ARCHITECTURE.md` §4 for shapes. The Rust + Dioxus edition migrates these keys automatically into its versioned YAML save (`lattice.rs.save.v1.<profile>`); see `lattice-rs/README.md`.

---

## 5 · Rust modules

| File | Responsibility |
| --- | --- |
| `server/src/main.rs` | Router, JSON error envelope, static host, port/static-root resolution; loads canonical YAML exam bank via shared engine. |
| `lattice-rs/crates/engine/src/linalg.rs` | Shared exact `Frac`; Bareiss determinant; exact RREF/Gauss-Jordan unique solver; vector/matrix products; numeric parser; tests. |
| `lattice-rs/crates/engine/src/blitz.rs` | Shared 9-mode task generators; in-memory session store; timing; grading/hints/solution; adaptive tier/combo/XP; summaries; tests. |
| `lattice-rs/crates/engine/src/exams.rs` | Shared exam bank loaders (canonical YAML + legacy JSON), public projection, check/submit grading, topic stats, drill suggestion routing; tests. |
| `lattice-rs/data/exams.yaml` | Canonical 7 papers / 56 questions with hints, solutions, suggestions, formula sheets (`schema: lattice.exams`, `version: 1`). |

---

## 6 · Frontend API usage

| Caller | Endpoints |
| --- | --- |
| `views/marathons.js` | `POST /api/blitz/start`, `/answer`, `/finish` |
| `views/exams.js` | `GET /api/exams`, `GET /api/exams/{id}`, `POST /{id}/check`, `POST /{id}/submit` |
| `views/trainer.js` hub | no direct API; offline-safe cards |
| `api.js` | fetch wrapper; rejects `ApiUnavailableError` on network failure; UI renders `backendHintHTML()` |
