//! YAML configuration loading.
//!
//! All user-facing defaults, presets, explanatory texts and gallery metadata live in
//! `config/*.yaml` and are embedded into the binary at compile time.

use serde::Deserialize;
use std::collections::BTreeMap;

fn parse<T: for<'de> Deserialize<'de>>(source: &str, name: &str) -> T {
    serde_yaml_ng::from_str(source)
        .unwrap_or_else(|e| panic!("invalid YAML configuration '{name}': {e}"))
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppsConfig {
    pub title: String,
    pub tagline: String,
    pub apps: Vec<AppInfo>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppInfo {
    pub id: String,
    pub short: String,
    pub title: String,
    pub source: String,
    pub icon: String,
    pub accent: String,
    pub description: String,
}

pub fn apps() -> AppsConfig {
    parse(include_str!("../config/apps.yaml"), "apps.yaml")
}

// ---------------------------------------------------------------------------
// 2D FFT
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct BrushConfig {
    pub min: i32,
    pub initial: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Fft2dHeadings {
    pub original: String,
    pub original_sub: String,
    pub spectral: String,
    pub spectral_sub: String,
    pub masked: String,
    pub result: String,
    pub result_sub: String,
    pub mask: String,
    pub basis: String,
    pub basis_sub: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Fft2dReference {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Fft2dConfig {
    pub title: String,
    pub description: String,
    pub size: usize,
    pub display_size: u32,
    pub default_image: String,
    pub default_mask: Option<String>,
    pub images: Vec<String>,
    pub masks: Vec<String>,
    pub brush: BrushConfig,
    pub headings: Fft2dHeadings,
    pub usage: Vec<String>,
    pub features: Vec<String>,
    pub references: Vec<Fft2dReference>,
}

pub fn fft2d() -> Fft2dConfig {
    parse(include_str!("../config/fft2d.yaml"), "fft2d.yaml")
}

// ---------------------------------------------------------------------------
// Complex exponential sum
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct ComplexExpColors {
    pub a: String,
    pub b: String,
    pub sum: String,
    pub grid: String,
    pub background_top: String,
    pub background_bottom: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ComplexExpDefaults {
    pub freq_a: i32,
    pub amp_a: f64,
    pub phase_a: f64,
    pub freq_b: i32,
    pub amp_b: f64,
    pub phase_b: f64,
    pub show_b: bool,
    pub show_sum: bool,
    pub playback_speed: f64,
    pub speed_a: f64,
    pub speed_b: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LinkConfig {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ComplexExpControls {
    pub oscillation_a: String,
    pub oscillation_b: String,
    pub enable: String,
    pub conjugate: String,
    pub same_as_a: String,
    pub sum: String,
    pub show_sum: String,
    pub hide_parts: String,
    pub periodicity: String,
    pub single_period: String,
    pub wrap_axis: String,
    pub play: String,
    pub animate_phase: String,
    pub playback_speed: String,
    pub speed_a: String,
    pub speed_b: String,
    pub more: String,
    pub show_grid: String,
    pub explanation: String,
    pub frequency: String,
    pub amplitude: String,
    pub phase: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ComplexExpConfig {
    pub title: String,
    pub colors: ComplexExpColors,
    pub defaults: ComplexExpDefaults,
    pub samples: usize,
    pub periodicity_note: String,
    pub controls: ComplexExpControls,
    pub explanation: Vec<String>,
    pub footer: LinkConfig,
}

pub fn complex_exp() -> ComplexExpConfig {
    parse(
        include_str!("../config/complex_exp.yaml"),
        "complex_exp.yaml",
    )
}

// ---------------------------------------------------------------------------
// Gaussian estimator
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct GaussianAxisLabels {
    pub x: String,
    pub y: String,
    pub mean_x: String,
    pub mean_y: String,
    pub std_x: String,
    pub std_y: String,
    pub eigenvalue_1: String,
    pub eigenvalue_2: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GaussianTexts {
    pub clear: String,
    pub undo: String,
    pub history: String,
    pub view_3d: String,
    pub view_none: String,
    pub view_pdf: String,
    pub view_cdf: String,
    pub estimations: String,
    pub calculation: String,
    pub drag_hint: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GaussianConfig {
    pub grid_size: usize,
    pub surface_extent: f64,
    pub intro: String,
    pub subtitle: String,
    pub default_view: String,
    pub axis_labels: GaussianAxisLabels,
    pub texts: GaussianTexts,
    pub formulas: Vec<String>,
}

pub fn gaussian() -> GaussianConfig {
    parse(include_str!("../config/gaussian.yaml"), "gaussian.yaml")
}

// ---------------------------------------------------------------------------
// Matrix multiplication
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct MatrixDefaults {
    pub rows_a: usize,
    pub columns_a: usize,
    pub columns_b: usize,
    pub grid_align: bool,
    pub complex: bool,
    pub complex_as_matrix: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MatrixConfig {
    pub row_limit: usize,
    pub defaults: MatrixDefaults,
    pub intro: String,
    pub align_help: String,
    pub transpose_help: String,
    pub complex_help: Vec<String>,
}

pub fn matrix() -> MatrixConfig {
    parse(include_str!("../config/matrix.yaml"), "matrix.yaml")
}

// ---------------------------------------------------------------------------
// Quadrilateral -> ellipse
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InitialQuad {
    pub a: Point2,
    pub b: Point2,
    pub c: Point2,
    pub d: Point2,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QuadEllipseConfig {
    pub initial_quad: InitialQuad,
    pub clamp: f64,
    pub view_box: String,
    pub title: String,
    pub hint: String,
    pub error: String,
    pub context: Vec<String>,
    pub reference: LinkConfig,
}

pub fn quad_ellipse() -> QuadEllipseConfig {
    parse(
        include_str!("../config/quad_ellipse.yaml"),
        "quad_ellipse.yaml",
    )
}

// ---------------------------------------------------------------------------
// Quadratic sieve
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct SieveHelp {
    pub title: String,
    pub intro: String,
    pub bullets: Vec<String>,
    pub outro: String,
    pub close: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SieveLinalgText {
    pub working: String,
    pub failed_message: String,
    pub failed_hint: String,
    pub too_many_bad_prefix: String,
    pub too_many_bad_suffix: String,
    pub small_cell_hint: String,
    pub close: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SieveConfig {
    pub default_n: String,
    pub default_cell_size: usize,
    pub cell_size_min: usize,
    pub cell_size_max: usize,
    pub prime_limit: usize,
    pub safety_margin: usize,
    pub title: String,
    pub subtitle: String,
    pub credit: String,
    pub placeholder: String,
    pub invalid_number: String,
    pub large_number: String,
    pub cell_size_label: String,
    pub sieve_button: String,
    pub auto_sieve: String,
    pub relations_needed: String,
    pub relations_found: String,
    pub complete_factorization: String,
    pub not_enough_relations: String,
    pub tooltip_x: String,
    pub tooltip_y: String,
    pub help: SieveHelp,
    pub linalg: SieveLinalgText,
}

pub fn sieve() -> SieveConfig {
    parse(
        include_str!("../config/quadratic_sieve.yaml"),
        "quadratic_sieve.yaml",
    )
}

// ---------------------------------------------------------------------------
// Fractional FFT cube
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct ShapeDef {
    pub id: String,
    pub kind: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FftCubeDefaults {
    pub amplitude: f64,
    pub time_stretch: f64,
    pub time_shift: f64,
    pub phase: f64,
    pub freq: f64,
    pub fraction: f64,
    pub short_time_ratio: f64,
    pub circular: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FftCubeFaces {
    pub front: String,
    pub right: String,
    pub back: String,
    pub left: String,
    pub top: String,
    pub bottom: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FftCubeCurveColors {
    pub time: String,
    pub spectrum: String,
    pub time_neg: String,
    pub spectrum_neg: String,
    pub fractional: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FftCubeSideLabels {
    pub front: String,
    pub right: String,
    pub back: String,
    pub left: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FftCubeTheme {
    pub background_top: String,
    pub background_bottom: String,
    pub faces: FftCubeFaces,
    pub curves: FftCubeCurveColors,
    pub side_labels: FftCubeSideLabels,
}

#[derive(Debug, Clone, Deserialize)]
pub struct IntroSection {
    pub heading: String,
    pub paragraphs: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FftCubeConfig {
    pub samples_log: usize,
    pub default_shape: String,
    pub shapes: Vec<ShapeDef>,
    pub transform_pairs: BTreeMap<String, String>,
    pub defaults: FftCubeDefaults,
    pub color_theme: FftCubeTheme,
    pub title: String,
    pub demo_note: String,
    pub intro: Vec<IntroSection>,
}

pub fn fft_cube() -> FftCubeConfig {
    parse(include_str!("../config/fft_cube.yaml"), "fft_cube.yaml")
}

// ---------------------------------------------------------------------------
// 7 sets Venn (sevensets)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct SevenSetsInspector {
    pub color: String,
    pub region: String,
    pub sets: String,
    pub outside: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SevenSetsConfig {
    pub title: String,
    pub subtitle: String,
    pub categories: Vec<String>,
    pub protowords: Vec<String>,
    pub description: Vec<String>,
    pub hint: String,
    pub side_a: String,
    pub side_b: String,
    pub spin_hint: String,
    pub credit_prefix: String,
    pub credit_name: String,
    pub credit_url: String,
    pub source_url: String,
    pub inspector: SevenSetsInspector,
}

pub fn sevensets() -> SevenSetsConfig {
    parse(include_str!("../config/sevensets.yaml"), "sevensets.yaml")
}

// ---------------------------------------------------------------------------
// Float Exposed
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct FloatFormatDef {
    pub name: String,
    pub label: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FloatExposedConfig {
    pub title: String,
    pub description: String,
    pub default_format: String,
    pub default_hex: String,
    pub formats: Vec<FloatFormatDef>,
    pub field_titles: Vec<String>,
    pub value_label: String,
    pub bit_pattern_label: String,
    pub position_label: String,
    pub base2_label: String,
    pub base10_label: String,
    pub exact_label: String,
    pub delta_prev_next_label: String,
    pub delta_next_label: String,
    pub delta_prev_label: String,
    pub credit_prefix: String,
    pub credit_name: String,
    pub credit_url: String,
    pub hint: String,
}

pub fn float_exposed() -> FloatExposedConfig {
    parse(
        include_str!("../config/float_exposed.yaml"),
        "float_exposed.yaml",
    )
}

// ---------------------------------------------------------------------------
// Planisphere
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct PlanispherePdfDialog {
    pub title: String,
    pub included_label: String,
    pub included_items: Vec<String>,
    pub add_day_title: String,
    pub add_day_pill: String,
    pub add_day_desc: String,
    pub date_label: String,
    pub time_label: String,
    pub latitude_label: String,
    pub message_label: String,
    pub download_button: String,
    pub cancel_button: String,
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlanisphereInspectorText {
    pub hover_hint: String,
    pub constellation: String,
    pub star: String,
    pub deep_sky: String,
    pub planet: String,
    pub moon: String,
    pub sun: String,
    pub lunar_node: String,
    pub magnitude: String,
    pub distance: String,
    pub phase: String,
    pub illumination: String,
    pub retrograde: String,
    pub story: String,
    pub year: String,
    pub relations: String,
    pub ra_dec: String,
    pub lst: String,
    pub stories_hint: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlanisphereCompass {
    #[serde(rename = "N")]
    pub north: String,
    #[serde(rename = "E")]
    pub east: String,
    #[serde(rename = "S")]
    pub south: String,
    #[serde(rename = "W")]
    pub west: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlanisphereConfig {
    pub title: String,
    pub observer_heading: String,
    pub display_heading: String,
    pub date_time_label: String,
    pub now_button: String,
    pub locale_prefix: String,
    pub latitude_label: String,
    pub locate_button: String,
    pub interactive_disk_label: String,
    pub sky_chart_tab: String,
    pub stories_tab: String,
    pub magnitude_label: String,
    pub night_vision_label: String,
    pub download_pdf_button: String,
    pub pdf_note: String,
    pub recommendations_note: String,
    pub footer_prefix: String,
    pub step_hour_minus: String,
    pub step_hour_plus: String,
    pub step_day_plus: String,
    pub play: String,
    pub pause: String,
    pub reset_view: String,
    pub default_latitude: f64,
    pub default_longitude: f64,
    pub default_magnitude_limit: f64,
    pub min_zoom: f64,
    pub max_zoom: f64,
    pub latitude_min: f64,
    pub latitude_max: f64,
    pub pdf_dialog: PlanispherePdfDialog,
    pub inspector: PlanisphereInspectorText,
    pub stories: PlanisphereCompass,
}

pub fn planisphere() -> PlanisphereConfig {
    parse(
        include_str!("../config/planisphere.yaml"),
        "planisphere.yaml",
    )
}

// ---------------------------------------------------------------------------
// Mind
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct MindPromptDef {
    pub id: String,
    pub label: String,
    pub start: String,
    pub file: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MindLabels {
    pub semantic_space: String,
    pub tree_view: String,
    pub temperature: String,
    pub info: String,
    pub close: String,
    pub hover_hint: String,
    pub cube_hint: String,
    pub tree_hint: String,
    pub sample_label: String,
    pub help_title: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MindHelpSection {
    pub heading: String,
    pub paragraphs: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MindConfig {
    pub title: String,
    pub default_prompt: String,
    pub prompts: Vec<MindPromptDef>,
    pub labels: MindLabels,
    pub help: Vec<MindHelpSection>,
}

pub fn mind() -> MindConfig {
    parse(include_str!("../config/mind.yaml"), "mind.yaml")
}

// ---------------------------------------------------------------------------
// Attention
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct AttentionTextDef {
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub file: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AttentionViewDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub instructions: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AttentionCategoryDef {
    pub key: String,
    pub label: String,
    pub color: String,
    pub meaning: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AttentionLabels {
    pub text_label: String,
    pub view_label: String,
    pub categories_label: String,
    pub hide_panel: String,
    pub show_panel: String,
    pub documentation: String,
    pub doc_title: String,
    pub doc_intro: String,
    pub doc_modes: Vec<String>,
    pub doc_categories: String,
    pub close: String,
    pub help_hint: String,
    pub relation: String,
    pub score: String,
    pub confidence: String,
    pub category: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AttentionConfig {
    pub title: String,
    pub default_text: String,
    pub texts: Vec<AttentionTextDef>,
    pub views: Vec<AttentionViewDef>,
    pub categories: Vec<AttentionCategoryDef>,
    pub labels: AttentionLabels,
    pub footer_note: String,
    pub footer_url: String,
}

pub fn attention() -> AttentionConfig {
    parse(include_str!("../config/attention.yaml"), "attention.yaml")
}

// ---------------------------------------------------------------------------
// Lattices
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct LatticeKindDef {
    pub id: String,
    pub label: String,
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LatticeOptionDef {
    pub id: String,
    pub label: String,
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LatticeLabels {
    pub kind_label: String,
    pub size_label: String,
    pub size_square_suffix: String,
    pub size_simple_suffix: String,
    pub size_hex_suffix: String,
    pub scale_label: String,
    pub scale_simple_note: String,
    pub boundary_label: String,
    pub neighborhood_label: String,
    pub show_cells: String,
    pub show_edges: String,
    pub show_boundary: String,
    pub show_points: String,
    pub point_count_label: String,
    pub show_indices: String,
    pub resample: String,
    pub reset_view: String,
    pub inspector_title: String,
    pub hover_hint: String,
    pub no_selection: String,
    pub stats_title: String,
    pub points_action_hint: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LatticeInspectorLabels {
    pub id: String,
    pub coords: String,
    pub indices: String,
    pub degree: String,
    pub boundary: String,
    pub neighbors: String,
    pub cell: String,
    pub point: String,
    pub kind: String,
    pub n_param: String,
    pub node_count: String,
    #[serde(rename = "scale_L")]
    pub scale_l: String,
    pub dx: String,
    pub mean_degree: String,
    pub boundary_cells: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LatticesConfig {
    pub title: String,
    pub subtitle: String,
    pub description: Vec<String>,
    pub labels: LatticeLabels,
    pub kinds: Vec<LatticeKindDef>,
    pub boundaries: Vec<LatticeOptionDef>,
    pub hoods: Vec<LatticeOptionDef>,
    pub inspector: LatticeInspectorLabels,
    pub credits_prefix: String,
    pub credit_name: String,
    pub credit_url: String,
}

pub fn lattices() -> LatticesConfig {
    parse(include_str!("../config/lattices.yaml"), "lattices.yaml")
}

// ---------------------------------------------------------------------------
// Prisoner's Kaleidoscope
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct PayoffDef {
    pub key: String,
    pub label: String,
    pub name: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrisonersDefaults {
    pub t: f64,
    pub r: f64,
    pub s: f64,
    pub p: f64,
    pub defector_concentration: f64,
    pub speed: f64,
    pub lattice: String,
    pub initial_condition: String,
    pub show_transition_states: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrisonersLegendLabels {
    #[serde(rename = "C")]
    pub c: String,
    #[serde(rename = "D")]
    pub d: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrisonersTransitionLabels {
    #[serde(rename = "DD")]
    pub dd: String,
    #[serde(rename = "CC")]
    pub cc: String,
    #[serde(rename = "CD")]
    pub cd: String,
    #[serde(rename = "DC")]
    pub dc: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrisonersLabels {
    pub play: String,
    pub pause: String,
    pub step: String,
    pub reset: String,
    pub reset_params: String,
    pub speed: String,
    pub payoffs: String,
    pub initial_condition: String,
    pub defector_concentration: String,
    pub lattice: String,
    pub show_transitions: String,
    pub legend: String,
    pub legend_states: String,
    pub legend_transitions: String,
    pub states: PrisonersLegendLabels,
    pub transitions: PrisonersTransitionLabels,
    pub generation: String,
    pub cooperators: String,
    pub defectors: String,
    pub mean_score: String,
    pub nodes: String,
    pub hover_hint: String,
    pub inspector: String,
    pub state: String,
    pub previous_state: String,
    pub score: String,
    pub neighbors: String,
    pub lattice_square: String,
    pub lattice_hex: String,
    pub initial_random: String,
    pub initial_seed: String,
    pub lattice_square_option: String,
    pub lattice_hex_option: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrisonersColors {
    #[serde(rename = "D")]
    pub d: String,
    #[serde(rename = "C")]
    pub c: String,
    #[serde(rename = "CD")]
    pub cd: String,
    #[serde(rename = "DC")]
    pub dc: String,
    #[serde(rename = "DD")]
    pub dd: String,
    #[serde(rename = "CC")]
    pub cc: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrisonersConfig {
    pub title: String,
    pub subtitle: String,
    pub description: Vec<String>,
    pub defaults: PrisonersDefaults,
    pub payoffs: Vec<PayoffDef>,
    pub labels: PrisonersLabels,
    pub colors: PrisonersColors,
    pub credits_prefix: String,
    pub credit_name: String,
    pub credit_url: String,
    pub license_note: String,
}

pub fn prisoners_kaleidoscope() -> PrisonersConfig {
    parse(
        include_str!("../config/prisoners_kaleidoscope.yaml"),
        "prisoners_kaleidoscope.yaml",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_configs_parse() {
        let apps = apps();
        assert_eq!(apps.apps.len(), 14);
        assert_eq!(fft2d().size, 256);
        assert_eq!(fft2d().title, "2D Inverse Fourier Transform Playground");
        assert_eq!(complex_exp().defaults.freq_a, 5);
        assert_eq!(gaussian().grid_size, 160);
        assert_eq!(matrix().row_limit, 7);
        assert_eq!(quad_ellipse().clamp, 400.0);
        assert_eq!(sieve().default_n, "853972440679");
        assert_eq!(fft_cube().shapes.len(), 14);
        assert_eq!(sevensets().categories.len(), 7);
        assert_eq!(float_exposed().formats.len(), 4);
        assert_eq!(planisphere().pdf_dialog.included_items.len(), 3);
        assert_eq!(mind().prompts.len(), 8);
        assert_eq!(attention().texts.len(), 4);
        assert_eq!(attention().views.len(), 3);
        assert_eq!(
            fft_cube().transform_pairs.get("exp").map(|s| s.as_str()),
            Some("couchy")
        );
        assert_eq!(lattices().kinds.len(), 3);
        assert_eq!(prisoners_kaleidoscope().payoffs.len(), 4);
    }
}
