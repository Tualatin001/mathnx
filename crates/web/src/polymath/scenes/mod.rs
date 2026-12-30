//! Pure-Rust interactive instruments (14 scenes) rendered with SVG/DOM.

pub mod bayes;
pub mod common;
pub mod curve;
pub mod feedback;
pub mod genetics;
pub mod logic;
pub mod matrix;
pub mod orbit;
pub mod periodic;
pub mod projectile;
pub mod regression;
pub mod sir;
pub mod sort;
pub mod titration;
pub mod waves;

use dioxus::prelude::*;

#[component]
pub fn StepScene(
    scene: String,
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    match scene.as_str() {
        "curve" => rsx! { curve::CurveScene { config, accent, on_solve } },
        "matrix" => rsx! { matrix::MatrixScene { config, accent, on_solve } },
        "projectile" => rsx! { projectile::ProjectileScene { config, accent, on_solve } },
        "orbit" => rsx! { orbit::OrbitScene { config, accent, on_solve } },
        "periodic" => rsx! { periodic::PeriodicScene { config, accent, on_solve } },
        "titration" => rsx! { titration::TitrationScene { config, accent, on_solve } },
        "sir" => rsx! { sir::SirScene { config, accent, on_solve } },
        "genetics" => rsx! { genetics::GeneticsScene { config, accent, on_solve } },
        "logic" => rsx! { logic::LogicScene { config, accent, on_solve } },
        "sort" => rsx! { sort::SortScene { config, accent, on_solve } },
        "bayes" => rsx! { bayes::BayesScene { config, accent, on_solve } },
        "regression" => rsx! { regression::RegressionScene { config, accent, on_solve } },
        "waves" => rsx! { waves::WavesScene { config, accent, on_solve } },
        "feedback" => rsx! { feedback::FeedbackScene { config, accent, on_solve } },
        other => rsx! {
            div { class: "sim-status is-warn", "Unknown instrument: {other}" }
        },
    }
}
