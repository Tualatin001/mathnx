# API & contracts — MathNX (Rust server)

Base URL: `http://127.0.0.1:4180` (defaults from `config/app.yaml`; override with `mathnx-server --port N`).
All API requests and responses use **YAML** (`Content-Type: application/yaml` / `Accept: application/yaml`). Non-YAML content type returns 415; malformed/unknown fields return structured YAML `error:` messages; general API bodies are limited to 64 KiB and save bodies to 256 KiB (413). Security headers (CSP, nosniff, X-Frame-Options DENY, Referrer-Policy, COOP/CORP, Permissions-Policy) are applied to every response.

## Endpoints

| Method · path | Input | Output |
| --- | --- | --- |
| `GET /api/health` | — | `{ok, service, version, edition, exams, blitz_modes, media_type, yaml}` |
| `GET /api/config` | — | app config + topics |
| `GET /api/topics` | — | topics + counts |
| `GET /api/openapi.yaml` | — | OpenAPI contract YAML |
| `POST /api/quiz/generate` | `{topic?, unit?, level?, count?, seed?}` | generated tasks YAML |
| `GET /api/save?profile=…` | — | versioned `mathnx.save` envelope |
| `POST /api/save?profile=…` | strict save envelope | `{ok, path, version, revision, updated_at, bytes}`; stale revision → 409 + current envelope |
| `GET /api/exams` · `GET /api/exams/{id}` | — | exam summaries / public paper (no answers) |
| `POST /api/exams/{id}/check` | `{question_id, answer}` | correctness + worked solution + suggestion |
| `POST /api/exams/{id}/submit` | `{answers:{qid:string}, elapsed_secs?}` | diagnostic report (topics, suggestions, review) |
| `POST /api/blitz/start` | `{mode, duration_secs?, seed?}` | session + first `PublicTask` (hint + answer_prefixes) |
| `POST /api/blitz/answer` | `{session_id, task_id, answer[], elapsed_ms?}` | grade, hint, solution on second miss, next task |
| `POST /api/blitz/finish` | `{session_id}` | rank, targets, by-kind split, coach notes |

Static host serves the built Dioxus/WASM `dist/` (index.html, bundled `app.css`, `/fonts/`, WASM + wasm-bindgen loader). It canonicalizes paths and enforces containment so traversal/symlink escapes return structured YAML 404s. `--dist` / `--saves` override defaults (`dist/`, `saves/`).

## Blitz

Modes: `gauss`, `det`, `products`, `gauntlet`, `trig`, `complex`, `quaternion`, `geometry`, `graphs`. Durations 180/300/600 s in UI; API accepts 10–1800 s (default 300). Deterministic seeded starts are supported for CLI/replay tests.

`PublicTask` flattens the task fields and adds `hint` plus per-field `answer_prefixes` so clients can wait while input is still a correct prefix. Empty answer cells grade as 0. First miss keeps the task open with a hint; second miss reveals the worked solution; correct answers return the next adaptive task.

## Exams

7 canonical papers / 56 questions from `data/exams.yaml` (`schema: mathnx.exams`, `version: 1`). Public exam hides answers. `check` grades numeric (tolerance aware) or choice; `submit` returns topic stats, rank, suggestions and reviewed questions.

## Saves

`mathnx.save` v1 envelope (see `schemas/`):

```yaml
schema: mathnx.save
version: 1
revision: 3
updated_at: 1767225600000
save:
  profile: { id: default, name: Learner, theme: paper }
  xp: 120
  day_streak: 4
  daily: { date: "2026-12-30", xp: 40, goal: 60, answered: 6 }
  modes: {}
  course: {}
```

Local keys use `mathnx.rs.save.v1.<profile>` with an offline outbox at `mathnx.rs.outbox.v1.<profile>`. The server accepts only strict envelopes (all five top-level fields, no unknown fields) and rejects stale revisions with HTTP 409 plus the current envelope so the client can merge monotonically.

## CLI equivalent

Every API-exercised capability is also available headlessly with `mathnx` (see `crates/native` (bin `mathnx`)): `verify`, `quiz generate`, `lab check`, `exam check`, `blitz task`, `sim list/run`, `polymath audit`. The CLI embeds the same canonical YAML and calls the same Rust engines as the server and browser.
