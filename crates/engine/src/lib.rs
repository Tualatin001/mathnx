//! Shared Lattice engines — pure Rust, consumed by the root server, the
//! terminal/CLI app, and the Rust + Dioxus edition.
//!
//! One source of truth for:
//! - `linalg`: exact rational/numeric linear-algebra kernels + number parsing
//! - `tex`: TeX-subset → readable Unicode renderer
//! - `tex_html`: browser HTML renderer (shared math/matrix DOM contract)
//! - `blitz`: 9-mode adaptive timed marathon engine (deterministic RNG)
//! - `exams`: exam bank validation, answer checking and diagnostic reports

pub mod blitz;
pub mod exams;
pub mod linalg;
pub mod tex;
pub mod tex_html;
