//! Recipe Library — browsable YAML recipe gallery with live SVG previews.

use crate::state::AppCtx;
use dioxus::prelude::*;
use mathnx_content::data;
use mathnx_content::expr::{parse_preset, GraphScene};
use std::collections::BTreeMap;

use super::common::*;
use super::graph::{render_scene_svg, Camera2, RenderOpts};

const PREVIEW_W: f64 = 320.0;
const PREVIEW_H: f64 = 200.0;

fn preview_camera(p: &mathnx_content::model::Preset) -> Camera2 {
    let (xmin, xmax, ymin, ymax) = (p.view.x_min, p.view.x_max, p.view.y_min, p.view.y_max);
    let pad = 14.0;
    let iw = (PREVIEW_W - pad * 2.0).max(1.0);
    let ih = (PREVIEW_H - pad * 2.0).max(1.0);
    let sx = iw / (xmax - xmin).max(1e-6);
    let sy = ih / (ymax - ymin).max(1e-6);
    Camera2 {
        cx: (xmin + xmax) / 2.0,
        cy: (ymin + ymax) / 2.0,
        scale: sx.min(sy).clamp(2.0, 5000.0),
    }
}

fn preview_svg(p: &mathnx_content::model::Preset) -> (String, GraphScene) {
    let lines = parse_preset(p);
    let sliders: BTreeMap<String, f64> = lines
        .iter()
        .filter_map(|l| l.slider.as_ref().map(|s| (s.name.clone(), s.value)))
        .collect();
    let opts = RenderOpts {
        show_grid: true,
        show_labels: false,
        show_axis_labels: false,
        target_px: 52.0,
        highlight_point: None,
        dragging_point: None,
    };
    render_scene_svg(
        &lines,
        &sliders,
        &preview_camera(p),
        PREVIEW_W,
        PREVIEW_H,
        &opts,
    )
}

fn categories() -> Vec<String> {
    let mut out = vec!["All".to_string()];
    for c in [
        "Orbits & Motion",
        "Geometry",
        "Curves",
        "Symmetry",
        "Functions",
    ] {
        if data::presets().iter().any(|p| p.category == c) {
            out.push(c.to_string());
        }
    }
    for p in data::presets() {
        if !out.contains(&p.category) {
            out.push(p.category.clone());
        }
    }
    out
}

#[component]
pub fn LibraryView() -> Element {
    let ctx = use_context::<AppCtx>();
    let mut category = use_signal(|| "All".to_string());
    let presets = data::presets().to_vec();
    let cats = categories();
    let active = category();
    let total = presets.len();
    let families = cats.len().saturating_sub(1);

    rsx! {
        div { class: "view library-view",
            header { class: "library-hero",
                div { class: "library-hero-copy",
                    div { class: "eyebrow", "RECIPE LIBRARY" }
                    h1 { "Start from something " em { "beautiful." } }
                    p { "Prebuilt curves, orbits and geometric systems — each one is just a handful of editable lines. Open a recipe, then reshape it by dragging points, moving sliders or rewriting any expression." }
                }
                div { class: "library-hero-side",
                    div { class: "library-stat", strong { "{total}" } span { "living recipes" } }
                    div { class: "library-stat", strong { "{families}" } span { "math families" } }
                    button {
                        id: "library-blank",
                        class: "btn btn-dark",
                        r#type: "button",
                        onclick: move |_| {
                            super::request_blank_studio();
                            ctx.navigate("#/studio");
                        },
                        span { dangerous_inner_html: "{icon_svg(\"plus\", 16.0)}" }
                        "Blank canvas"
                    }
                }
            }
            div { class: "library-bar",
                div { id: "filter-chips", class: "filter-chips", role: "tablist", aria_label: "Filter recipes",
                    for c in cats.iter() {
                        {
                            let cs = c.clone();
                            let is_active = *c == active;
                            let count = if c == "All" {
                                presets.len()
                            } else {
                                presets.iter().filter(|p| p.category == *c).count()
                            };
                            let cs_click = cs.clone();
                            rsx! {
                                button {
                                    class: if is_active { "filter-chip is-active" } else { "filter-chip" },
                                    r#type: "button",
                                    role: "tab",
                                    aria_selected: if is_active { "true" } else { "false" },
                                    onclick: move |_| category.set(cs_click.clone()),
                                    "{cs}"
                                    span { "{count}" }
                                }
                            }
                        }
                    }
                }
                div { class: "library-tip",
                    span { dangerous_inner_html: "{icon_svg(\"mouse\", 15.0)}" }
                    "Click a card to open it in Graph Studio"
                }
            }
            div { id: "recipe-grid", class: "recipe-grid",
                for (idx, p) in presets.iter().enumerate() {
                    if active == "All" || p.category == active {
                        {
                            let p = p.clone();
                            let meta_color = cat_color(&p.category);
                            let glyph = cat_glyph(&p.category);
                            let (svg, _) = preview_svg(&p);
                            let sliders = p.items.iter().filter(|it| it.slider.is_some()).count();
                            let kind = if matches!(
                                p.category.as_str(),
                                "Orbits & Motion" | "Symmetry" | "Geometry"
                            ) {
                                "drag & play"
                            } else {
                                "editable"
                            };
                            let pid = p.id.clone();
                            let nlines = p.items.len();
                            let title = p.title.clone();
                            let category_name = p.category.clone();
                            let blurb = p.blurb.clone();
                            let autoplay = p.autoplay;
                            let pl = if sliders == 1 { "slider" } else { "sliders" };
                            rsx! {
                                button {
                                    class: "recipe-card",
                                    r#type: "button",
                                    style: "--i:{idx}; --cat-color:{meta_color};",
                                    aria_label: "Open {title} in Graph Studio",
                                    onclick: move |_| ctx.navigate(&format!("#/studio/{}", pid)),
                                    div { class: "recipe-preview",
                                        div { class: "recipe-preview-svg", dangerous_inner_html: "{svg}" }
                                        span { class: "recipe-cat",
                                            span { class: "recipe-cat-glyph", style: "--cat-color:{meta_color};", "{glyph}" }
                                            " {category_name}"
                                        }
                                        if autoplay {
                                            span { class: "recipe-live", i {} " live" }
                                        }
                                    }
                                    div { class: "recipe-card-body",
                                        div { class: "recipe-card-title",
                                            h3 { "{title}" }
                                            span { class: "recipe-open", dangerous_inner_html: "{icon_svg(\"arrowUpRight\", 18.0)}" }
                                        }
                                        p { "{blurb}" }
                                        div { class: "recipe-card-foot",
                                            span { "{nlines} lines" }
                                            i { "·" }
                                            span { "{sliders} {pl}" }
                                            i { "·" }
                                            span { "{kind}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
