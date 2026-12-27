//! Lattice core (pure Rust): YAML assets, task/template engine, grading,
//! saves, labs, TeX-subset renderer, exact linalg kernels and expression eval.

pub mod data;
pub mod eval;
pub mod labs;
pub mod legacy;
pub use lattice_engine::{linalg, tex};
pub mod api;
pub mod expr;
pub mod model;
pub mod quiz;
pub mod rng;
pub mod save;
pub mod schema;
