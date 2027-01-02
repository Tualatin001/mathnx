//! MathNX fixed-step simulation runtime: owns a KINETICA model, pointer input,
//! deterministic tick accumulator, scope history and paint-list buffers.
//! Pure Rust, platform independent.

pub mod world;

pub use world::*;
