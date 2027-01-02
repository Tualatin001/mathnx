//! Graph Studio, Recipe Library and Transform Lab (pure Rust + Dioxus/SVG).
//!
//! The three views live in sibling `studio_*` modules; this file keeps the
//! public route components (`StudioView`, `TransformView`, `LibraryView`) at the
//! same path used by `main.rs`.

#[path = "studio_common.rs"]
mod common;

#[path = "studio_graph.rs"]
mod graph;

#[path = "studio_library.rs"]
mod library;

#[path = "studio_transform.rs"]
mod transform;

pub use graph::StudioView;
pub use library::LibraryView;
pub use transform::TransformView;

pub(crate) use graph::request_blank_studio;
