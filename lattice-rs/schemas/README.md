# Canonical content schemas

YAML in `lattice-rs/config/` and `lattice-rs/data/` is the canonical content source for the Rust + Dioxus edition.

Every canonical file starts with an explicit envelope:

```yaml
schema: lattice.tasks.templates
version: 1
```

- `schema` names the document kind (see `lattice-rs/crates/core/src/schema.rs` and `schemas/content.schema.yaml`).
- `version` is the schema version. Loaders reject a missing, wrong, or newer version instead of partially interpreting it.
- Task, course, lab, exam and config loaders validate the header before deserialising (`lattice_core::schema`, `lattice_engine::exams`).
- `python3 lattice-rs/scripts/check_drift.py` validates all headers, cross-references, topic counts, scope coverage and shared-content parity with the legacy JS app.

## Scope

`lattice-rs/data/tasks/scope.yaml` explicitly records:
- templates that map to legacy procedural JS families,
- the JS generator families intentionally scoped out of this edition,
- interactive trainer modes scoped out (static `trainer_sets.yaml` tasks remain as fallback).

`schemas/content.schema.yaml` documents the envelope, task, template, course and exam shapes in JSON Schema 2020-12 (YAML syntax).
