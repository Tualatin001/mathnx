//! Native MathViz visualization suite embedded in MathNX Desktop.
//!
//! All fourteen visualizations from the MathViz web interface are rendered as
//! bespoke EGUI screens backed by the shared `mathnx-math` kernels, the
//! embedded YAML configuration and the original MathViz assets.
#![allow(dead_code)]
pub mod apps;
pub mod gfx3d;
pub mod ui;

use eframe::egui::{self, Color32};
use mathnx_math::config;

#[derive(Clone, Debug)]
pub struct VizMeta {
    pub id: String,
    pub short: String,
    pub title: String,
    pub blurb: String,
    pub source: String,
    pub accent: Color32,
    pub group: &'static str,
}

fn parse_hex(s: &str) -> Color32 {
    let h = s.trim().trim_start_matches('#');
    if h.len() == 6 {
        if let Ok(v) = u32::from_str_radix(h, 16) {
            return Color32::from_rgb(((v >> 16) & 255) as u8, ((v >> 8) & 255) as u8, (v & 255) as u8);
        }
    }
    ui::TEAL
}

pub const APP_IDS: [&str; 14] = [
    "fft2d", "complex_exp", "gaussian", "matrix", "quad_ellipse", "sieve", "fft_cube",
    "sevensets", "float_exposed", "planisphere", "mind", "attention", "lattices",
    "prisoners_kaleidoscope",
];

/// The catalog is driven by `config/apps.yaml` (titles, descriptions, sources,
/// accents) while the id order is fixed to the visualization suite.
pub fn catalog() -> Vec<VizMeta> {
    let cfg = config::apps();
    APP_IDS
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let def = cfg.apps.iter().find(|a| a.id == *id);
            VizMeta {
                id: (*id).to_string(),
                short: def.map(|d| d.short.clone()).unwrap_or_else(|| (*id).to_string()),
                title: def.map(|d| d.title.clone()).unwrap_or_else(|| (*id).to_string()),
                blurb: def.map(|d| d.description.clone()).unwrap_or_default(),
                source: def.map(|d| d.source.clone()).unwrap_or_default(),
                accent: def.map(|d| parse_hex(&d.accent)).unwrap_or(ui::TEAL),
                group: if i < 9 { "Visual Math" } else { "Worlds & Simulations" },
            }
        })
        .collect()
}

pub fn index_of(id: &str) -> Option<usize> {
    APP_IDS.iter().position(|a| a.eq_ignore_ascii_case(id))
}

pub struct MathVizApps {
    fft2d: apps::fft2d::Fft2dApp,
    complex_exp: apps::complex_exp::ComplexExpApp,
    gaussian: apps::gaussian::GaussianApp,
    matrix: apps::matrix_mul::MatrixApp,
    quad_ellipse: apps::quad_ellipse::QuadEllipseApp,
    sieve: apps::quadratic_sieve::SieveApp,
    fft_cube: apps::fft_cube::FftCubeApp,
    sevensets: apps::sevensets::SevenSetsApp,
    float_exposed: apps::float_exposed::FloatExposedApp,
    planisphere: apps::planisphere::PlanisphereApp,
    mind: apps::mind::MindApp,
    attention: apps::attention::AttentionApp,
    lattices: apps::lattices::LatticesApp,
    prisoners: apps::prisoners_kaleidoscope::PrisonersApp,
}

impl MathVizApps {
    pub fn new() -> Self {
        Self {
            fft2d: apps::fft2d::Fft2dApp::new(),
            complex_exp: apps::complex_exp::ComplexExpApp::new(),
            gaussian: apps::gaussian::GaussianApp::new(),
            matrix: apps::matrix_mul::MatrixApp::new(),
            quad_ellipse: apps::quad_ellipse::QuadEllipseApp::new(),
            sieve: apps::quadratic_sieve::SieveApp::new(),
            fft_cube: apps::fft_cube::FftCubeApp::new(),
            sevensets: apps::sevensets::SevenSetsApp::new(),
            float_exposed: apps::float_exposed::FloatExposedApp::new(),
            planisphere: apps::planisphere::PlanisphereApp::new(),
            mind: apps::mind::MindApp::new(),
            attention: apps::attention::AttentionApp::new(),
            lattices: apps::lattices::LatticesApp::new(),
            prisoners: apps::prisoners_kaleidoscope::PrisonersApp::new(),
        }
    }

    pub fn ui(&mut self, idx: usize, ui: &mut egui::Ui, ctx: &egui::Context) {
        match idx {
            0 => self.fft2d.ui(ui, ctx),
            1 => self.complex_exp.ui(ui, ctx),
            2 => self.gaussian.ui(ui, ctx),
            3 => self.matrix.ui(ui, ctx),
            4 => self.quad_ellipse.ui(ui, ctx),
            5 => self.sieve.ui(ui, ctx),
            6 => self.fft_cube.ui(ui, ctx),
            7 => self.sevensets.ui(ui, ctx),
            8 => self.float_exposed.ui(ui, ctx),
            9 => self.planisphere.ui(ui, ctx),
            10 => self.mind.ui(ui, ctx),
            11 => self.attention.ui(ui, ctx),
            12 => self.lattices.ui(ui, ctx),
            _ => self.prisoners.ui(ui, ctx),
        }
    }
}

pub struct MathVizState {
    pub apps: MathVizApps,
}

impl MathVizState {
    pub fn new() -> Self { Self { apps: MathVizApps::new() } }
    pub fn ui(&mut self, idx: usize, ui: &mut egui::Ui, ctx: &egui::Context) { self.apps.ui(idx, ui, ctx); }
}

pub fn install_style(ctx: &egui::Context) {
    ui::install_style(ctx);
}

/// Headless audit for the MathViz suite: every screen is painted through a real
/// offscreen EGUI pass and the shared kernels are checked against known values.
pub fn selftest() -> Result<(usize, usize), String> {
    let screens = APP_IDS.len();
    let mut total_shapes = 0usize;
    for idx in 0..screens {
        let ctx = egui::Context::default();
        let mut state = MathVizState::new();
        let mut shapes_last = 0usize;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    egui::vec2(1500.0, 900.0),
                )),
                ..Default::default()
            };
            let ctx2 = ctx.clone();
            let mut out = ctx.run_ui(raw, |ui| state.ui(idx, ui, &ctx2));
            shapes_last = out.shapes.len();
            out.textures_delta.clear();
        }
        if shapes_last < 12 {
            return Err(format!(
                "mathviz screen {} rendered only {} shapes",
                APP_IDS[idx], shapes_last
            ));
        }
        total_shapes += shapes_last;
    }

    // Shared kernel + configuration audits.
    let cfg = config::apps();
    if cfg.apps.len() != screens {
        return Err(format!(
            "apps.yaml has {} entries, expected {screens}",
            cfg.apps.len()
        ));
    }
    let mut lat = mathnx_math::lattices::Lattice::square(3);
    if lat.node_count != 49 || lat.edges().is_empty() {
        return Err("lattice core audit failed".into());
    }
    lat.set_boundary(mathnx_math::lattices::Boundary::Dirichlet);
    if lat.boundary_cells().is_empty() {
        return Err("lattice boundary audit failed".into());
    }
    let prisoners = mathnx_math::prisoners::PrisonersModel::new(Default::default(), 7);
    if prisoners.nodes() != 40401 {
        return Err("prisoners core audit failed".into());
    }
    let e = mathnx_math::ellipse::quad_ellipse(&mathnx_math::ellipse::Quad {
        a: mathnx_math::ellipse::Point::new(-200.0, -200.0),
        b: mathnx_math::ellipse::Point::new(200.0, -200.0),
        c: mathnx_math::ellipse::Point::new(200.0, 200.0),
        d: mathnx_math::ellipse::Point::new(-200.0, 200.0),
    });
    if e.is_none() {
        return Err("ellipse core audit failed".into());
    }
    let fft = mathnx_math::fft::Fft2d::new(8);
    let mut data = vec![mathnx_math::Complex32::new(0.0, 0.0); 64];
    data[0] = mathnx_math::Complex32::new(1.0, 0.0);
    fft.forward(&mut data);
    if (data[0].re - 1.0).abs() > 1e-4 {
        return Err("fft core audit failed".into());
    }
    let stats = mathnx_math::gaussian::Stats::from_samples(&[
        mathnx_math::gaussian::Sample { x: 0.2, y: 0.3 },
        mathnx_math::gaussian::Sample { x: 0.5, y: 0.4 },
        mathnx_math::gaussian::Sample { x: 0.8, y: 0.9 },
    ]);
    if !stats.surface_valid() {
        return Err("gaussian core audit failed".into());
    }
    apps::quadratic_sieve::audit()?;
    Ok((screens, total_shapes))
}
