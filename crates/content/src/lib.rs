//! MathNX content core (pure Rust): canonical YAML assets, task/template engine,
//! grading, labs, TeX/linalg re-exports, expression evaluation, trainer
//! challenges, Polymath data, exam/blitz engines and save models.

pub mod api;
pub mod blitz;
pub mod data;
pub mod eval;
pub mod exams;
pub mod expr;
pub mod lab_math;
pub mod labs;
pub mod legacy;
pub mod model;
pub mod polymath;
pub mod quiz;
pub mod quiz_native;
pub mod schema;
pub mod trainer_challenges;

// Pure shared crates re-exported at the content root so existing module paths
// (`crate::linalg`, `crate::tex`, `crate::save`, …) stay stable.
pub use mathnx_math::{linalg, rng};
pub use mathnx_scene::save;
pub use mathnx_viz::{gfx3d, tex, tex_html};
