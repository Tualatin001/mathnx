//! KINETICA software 3D camera, ray casting and lighting helpers.
//!
//! The canonical implementation lives in `mathnx-gfx` (`camera3`) so models and
//! visualization widgets share one `Vec3`/`Camera3`/`Ray` definition. This
//! module is kept as the historical path for existing simulation imports.

pub use mathnx_gfx::camera3::*;
