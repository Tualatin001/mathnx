# Canonical content schemas

YAML in `config/` and `data/` is the canonical content source for the pure Rust + Dioxus + WASM edition.

Every canonical file starts with an explicit envelope:

```yaml
schema: lattice.tasks.templates
version: 1
```

- `schema` names the document kind (see `crates/core/src/schema.rs` and `schemas/content.schema.yaml`).
- `version` is the schema version. Loaders reject a missing, wrong, or newer version instead of partially interpreting it.
- Task, course, lab, exam and config loaders validate the header before deserialising (`lattice_core::schema`, `lattice_engine::exams`).
- `lattice verify` (and `cargo test --workspace`) validates all headers, cross-references, topic counts, scope coverage, exercises and datasets in pure Rust.

## Scope

`data/tasks/scope.yaml` explicitly records:
- templates that map to migrated procedural families,
- the 95 families ported as native Rust generators in `crates/core/src/quiz_native.rs`,
- interactive trainer modes validated through `data/trainer_challenges.yaml`.

`schemas/content.schema.yaml` documents the envelope, task, template, course and exam shapes in JSON Schema 2020-12 (YAML syntax).
