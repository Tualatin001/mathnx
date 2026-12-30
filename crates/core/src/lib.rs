//! Lattice core (pure Rust): YAML assets, task/template engine, grading,
//! saves, labs, TeX-subset renderer, exact linalg kernels and expression eval.

pub mod data;
pub mod eval;
pub mod lab_math;
pub mod labs;
pub mod legacy;
pub use lattice_engine::{linalg, tex, tex_html};
pub mod api;
pub mod expr;
pub mod gfx3d;
pub mod model;
pub mod polymath;
pub mod quiz;
pub mod quiz_native;
pub mod rng;
pub mod save;
pub mod schema;
pub mod trainer_challenges;
