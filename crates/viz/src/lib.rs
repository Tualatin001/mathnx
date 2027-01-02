//! MathNX visualization kernels — pure Rust, platform independent.
//!
//! * `gfx3d` — 3D math/camera/projection helpers adapted from MathViz (MIT)
//! * `engine3d` — KINETICA software 3D camera, ray casting and lighting
//! * `tex` / `tex_html` — TeX-subset plain-Unicode and HTML renderers

pub mod axes;
pub mod engine3d;
pub mod figure;
pub mod gfx3d;
pub mod heatmap;
pub mod hud;
pub mod lattice;
pub mod network;
pub mod phase;
pub mod plot2d;
pub mod tex;
pub mod tex_html;

pub use axes::{Axes, PlotTheme, Rect};
pub use figure::Plot;
pub use heatmap::HeatmapView;
pub use hud::{ControlDescriptor, ControlKind, ControlPanel, Hud, Legend, LegendItem};
pub use lattice::{LatticeLayout, LatticeView};
pub use network::{NetworkEdge, NetworkNode, NetworkView};
pub use phase::{PhaseArrow, PhasePortrait, PhaseTrajectory};
pub use plot2d::{Plot2D, Series2D};
