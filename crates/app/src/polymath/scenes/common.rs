//! Shared scene controls and pure-Rust SVG drawing helpers.

use dioxus::prelude::*;

// Figure/SVG helper implementations now live once in `mathnx-viz::figure`.
pub use mathnx_viz::figure::{
    circle, esc, label, label_w, line, num, polygon, polyline, rect, svg_text, svg_wrap,
    with_alpha, Plot, C_BG, C_BLUE, C_GOLD, C_GREEN, C_GRID, C_GRID_STRONG, C_INK, C_INK2, C_LINE,
    C_MUTED, C_ROSE, C_VIOLET, C_WARM,
};

// ---------------------------------------------------------------------------
// Scene control components
// ---------------------------------------------------------------------------

#[component]
pub fn SimSlider(
    label: String,
    min: f64,
    max: f64,
    step: f64,
    value: f64,
    display: String,
    #[props(default)] accent: String,
    #[props(default)] disabled: bool,
    on_input: EventHandler<f64>,
) -> Element {
    let cls = if disabled {
        "sim-slider is-disabled"
    } else {
        "sim-slider"
    };
    rsx! {
        label { class: "{cls}", style: "--accent:{accent};",
            span { class: "sim-slider-label", "{label}" }
            input {
                r#type: "range",
                min: "{min}",
                max: "{max}",
                step: "{step}",
                value: "{value}",
                disabled: disabled,
                aria_label: "{label}",
                oninput: move |e| {
                    if let Ok(v) = e.value().parse::<f64>() {
                        on_input.call(v);
                    }
                },
            }
            output { "{display}" }
        }
    }
}

#[component]
pub fn SimReadout(
    label: String,
    value: String,
    #[props(default)] wide: bool,
    #[props(default)] class: String,
) -> Element {
    let cls = if wide {
        format!("sim-readout is-wide {class}")
    } else if class.is_empty() {
        "sim-readout".to_string()
    } else {
        format!("sim-readout {class}")
    };
    rsx! {
        div { class: "{cls}",
            span { class: "sim-readout-label", "{label}" }
            strong { class: "sim-readout-value", "{value}" }
        }
    }
}

#[component]
pub fn SimStatus(#[props(default)] text: String, #[props(default)] kind: String) -> Element {
    let cls = if kind.is_empty() {
        "sim-status".to_string()
    } else {
        format!("sim-status {kind}")
    };
    rsx! {
        div { class: "{cls}", role: "status", aria_live: "polite", dangerous_inner_html: "{text}" }
    }
}

#[component]
pub fn SimButton(
    label: String,
    #[props(default)] primary: bool,
    #[props(default)] disabled: bool,
    on_click: EventHandler<()>,
) -> Element {
    let cls = if primary {
        "sim-btn sim-btn-primary"
    } else {
        "sim-btn"
    };
    rsx! {
        button {
            r#type: "button",
            class: "{cls}",
            disabled: disabled,
            onclick: move |_| on_click.call(()),
            "{label}"
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TabItem {
    pub id: String,
    pub label: String,
}

impl TabItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

#[component]
pub fn SimTabs(items: Vec<TabItem>, active: String, on_pick: EventHandler<String>) -> Element {
    rsx! {
        div { class: "sim-tabs", role: "group",
            for item in items.iter() {
                {
                    let id = item.id.clone();
                    let cls = if *item.id == active { "sim-tab is-active" } else { "sim-tab" };
                    let pick = on_pick;
                    rsx! {
                        button {
                            r#type: "button",
                            class: "{cls}",
                            onclick: move |_| pick.call(id.clone()),
                            "{item.label}"
                        }
                    }
                }
            }
        }
    }
}
