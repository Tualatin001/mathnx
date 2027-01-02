use super::common::*;
use crate::polymath::ui::fmt;
use dioxus::prelude::*;
use mathnx_content::polymath::{
    cfg_i64, cfg_string, cfg_string_vec, element_by_symbol, elements, Element as PolyElement,
};

const TARGET_SYMBOLS: [&str; 30] = [
    "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si", "P", "S", "Cl",
    "Ar", "K", "Ca", "Fe", "Cu", "Zn", "Br", "Ag", "I", "Au", "Hg", "Pb", "U",
];

fn cat_color(cat: &str) -> &'static str {
    match cat {
        "alkali metal" => "#FF8A65",
        "alkaline earth metal" => "#FFB454",
        "transition metal" => "#5CC8F5",
        "post-transition metal" => "#7DD3FC",
        "metalloid" => "#4ADE9C",
        "nonmetal" => "#A7F3D0",
        "noble gas" => "#A78BFA",
        "lanthanide" => "#F472B6",
        "actinide" => "#FB7185",
        _ => "#7E918B",
    }
}

fn prop_label(key: &str) -> &'static str {
    match key {
        "density" => "Density",
        "melt" => "Melting point",
        "mass" => "Atomic mass",
        "category" => "Category",
        _ => "Electronegativity",
    }
}

fn prop_unit(key: &str) -> &'static str {
    match key {
        "density" => "g/cm³",
        "melt" => "K",
        "mass" => "u",
        _ => "",
    }
}

fn prop_value(e: &PolyElement, key: &str) -> Option<f64> {
    match key {
        "density" => e.density,
        "melt" => e.melt,
        "mass" => Some(e.mass),
        "electronegativity" => e.electronegativity,
        _ => None,
    }
}

fn prop_display(key: &str, v: f64) -> String {
    match key {
        "density" => {
            if v < 0.01 {
                format!("{:.1e}", v)
            } else {
                fmt(v, 2)
            }
        }
        "melt" => format!("{} K", fmt(v, 0)),
        "mass" => fmt(v, 2),
        "electronegativity" => fmt(v, 2),
        _ => fmt(v, 2),
    }
}

fn prop_with_unit(key: &str, v: f64) -> String {
    let u = prop_unit(key);
    if u.is_empty() {
        prop_display(key, v)
    } else {
        format!("{} {}", prop_display(key, v), u)
    }
}

fn cell_color(e: &PolyElement, prop_key: &str, accent: &str) -> String {
    if prop_key == "category" {
        return with_alpha(cat_color(&e.category), 0.24);
    }
    let Some(v) = prop_value(e, prop_key) else {
        return "rgba(205,228,221,.055)".into();
    };
    let t = match prop_key {
        "density" => {
            let min = 0.00008f64.log10();
            let max = 23f64.log10();
            ((v.max(1e-9).log10() - min) / (max - min)).clamp(0.12, 1.0)
        }
        "melt" => ((v - 0.0) / 4000.0).clamp(0.12, 1.0),
        "mass" => ((v - 1.0) / 294.0).clamp(0.12, 1.0),
        _ => ((v - 0.7) / 3.3).clamp(0.12, 1.0),
    };
    with_alpha(accent, 0.1 + t * 0.78)
}

fn legend_html(prop_key: &str, accent: &str) -> String {
    if prop_key == "category" {
        let cats = [
            "alkali metal",
            "alkaline earth metal",
            "transition metal",
            "post-transition metal",
            "metalloid",
            "nonmetal",
            "noble gas",
            "lanthanide",
            "actinide",
            "unknown",
        ];
        return cats
            .iter()
            .map(|k| {
                format!(
                    "<span><i style=\"background:{}\"></i>{}</span>",
                    cat_color(k),
                    esc(k)
                )
            })
            .collect::<Vec<_>>()
            .join("");
    }
    let low = with_alpha(accent, 0.1);
    let label = prop_label(prop_key);
    let unit = prop_unit(prop_key);
    format!(
        "<span class=\"ptable-scale\"><b>low</b><i style=\"background:linear-gradient(90deg, {low}, {accent})\"></i><b>high</b></span><span class=\"ptable-unit\">{}{}</span>",
        esc(label),
        if unit.is_empty() {
            String::new()
        } else {
            format!(" · {}", esc(unit))
        }
    )
}

#[component]
pub fn PeriodicScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let init_prop = cfg_string(cfg, "prop").unwrap_or_else(|| "electronegativity".into());
    let pair = {
        let p = cfg_string_vec(cfg, "pair");
        if p.len() == 2 {
            p
        } else {
            vec!["O".to_string(), "Cl".to_string()]
        }
    };
    let find_period = cfg_i64(cfg, "period", 3);
    let find_target = cfg_string(cfg, "target").unwrap_or_else(|| "Cl".into());
    let accent_c = if accent.is_empty() {
        "#FF6B4A".to_string()
    } else {
        accent.clone()
    };

    let mut prop = use_signal(|| init_prop.clone());
    let mut selected_z = use_signal(|| 26u32);
    let mut wrong_sym = use_signal(|| Option::<String>::None);
    let mut solved = use_signal(|| false);
    let init_status = match mode.as_str() {
        "compare" => "Click the element with the stronger pull on electrons".to_string(),
        "find" => format!("Only period-{} elements can be selected", find_period),
        _ => "Click any element to inspect its real properties".to_string(),
    };
    let mut status_text = use_signal(|| init_status);
    let mut status_kind = use_signal(String::new);
    let prop_now = prop();
    let selected_now = selected_z();
    let els = elements();

    let mut inspector_html = String::new();
    if let Some(e) = els
        .iter()
        .find(|e| e.z == selected_now)
        .or_else(|| els.first())
    {
        let p_label = prop_label(&prop_now);
        let prop_line = if prop_now == "category" {
            e.category.clone()
        } else {
            prop_value(e, &prop_now)
                .map(|v| prop_with_unit(&prop_now, v))
                .unwrap_or_else(|| "not defined".into())
        };
        let density = e
            .density
            .map(|v| {
                if v < 0.01 {
                    format!("{:.1e} g/cm³", v)
                } else {
                    format!("{} g/cm³", fmt(v, 2))
                }
            })
            .unwrap_or_else(|| "—".into());
        let eneg = e
            .electronegativity
            .map(|v| fmt(v, 2))
            .unwrap_or_else(|| "—".into());
        inspector_html = format!(
            "<div class=\"pt-insp-symbol\" style=\"--c:{}\">{}<small>{}</small></div><div class=\"pt-insp-main\"><div><strong>{}</strong> <span class=\"pt-insp-cat\">{}</span></div><div class=\"pt-insp-grid\"><span><b>{}</b> {}</span><span><b>Mass</b> {} u</span><span><b>Group / period</b> {} · {}</span><span><b>Phase</b> {}</span><span><b>Density</b> {}</span><span><b>Electronegativity</b> {}</span></div><code class=\"pt-config\">{}</code></div>",
            cat_color(&e.category),
            esc(&e.symbol),
            e.z,
            esc(&e.name),
            esc(&e.category),
            esc(p_label),
            esc(&prop_line),
            fmt(e.mass, 2),
            e.group.map(|g| g.to_string()).unwrap_or_else(|| "—".into()),
            e.period,
            esc(if e.phase.is_empty() { "—" } else { &e.phase }),
            esc(&density),
            esc(&eneg),
            esc(&e.config)
        );
    }

    let legend = legend_html(&prop_now, &accent_c);
    let prop_name = prop_label(&prop_now).to_string();
    let pair_line = format!("{}  vs  {}", pair[0], pair[1]);
    let prop_tabs: Vec<TabItem> = [
        ("electronegativity", "Electronegativity"),
        ("density", "Density"),
        ("melt", "Melting point"),
        ("mass", "Atomic mass"),
        ("category", "Category"),
    ]
    .iter()
    .map(|(id, label)| TabItem::new(*id, *label))
    .collect();

    rsx! {
        div { class: "sim sim-periodic", style: "--accent:{accent_c};",
            div { class: "ptable-top",
                div { class: "ptable-controls",
                    if mode == "explore" {
                        SimTabs {
                            items: prop_tabs,
                            active: prop_now.clone(),
                            on_pick: move |id: String| prop.set(id),
                        }
                    } else if mode == "compare" {
                        div { class: "ptable-prompt",
                            span { class: "eyebrow", "COMPARE" }
                            strong { "{pair_line}" }
                            " · property: {prop_name}"
                        }
                    } else {
                        div { class: "ptable-prompt",
                            span { class: "eyebrow", "PERIOD {find_period} · FIND THE EXTREME" }
                            strong { "{prop_name}" }
                        }
                    }
                }
                div { class: "ptable-legend", dangerous_inner_html: "{legend}" }
            }
            div { class: "ptable-swipe-hint", "Swipe sideways to explore all 18 columns →" }
            div { class: "ptable-scroll",
                div { class: "ptable", role: "grid", aria_label: "Periodic table of elements",
                    for e in els.iter() {
                        {
                            let mut row = e.period;
                            let mut col = e.group.unwrap_or(0);
                            if e.z >= 57 && e.z <= 71 {
                                row = 9;
                                col = 4 + (e.z - 57);
                            } else if e.z >= 89 && e.z <= 103 {
                                row = 10;
                                col = 4 + (e.z - 89);
                            }
                            let color = cell_color(e, &prop_now, &accent_c);
                            let show_label = TARGET_SYMBOLS.contains(&e.symbol.as_str())
                                || color != "rgba(205,228,221,.055)";
                            let mut cls = String::from("pt-cell");
                            if mode == "compare" {
                                if pair.iter().any(|p| p == &e.symbol) {
                                    cls.push_str(" is-candidate");
                                } else {
                                    cls.push_str(" is-dim");
                                }
                            }
                            if mode == "find" && e.period as i64 != find_period {
                                cls.push_str(" is-dim");
                            }
                            if mode != "explore" && wrong_sym().as_deref() == Some(e.symbol.as_str()) {
                                cls.push_str(" is-wrong");
                            }
                            if e.z == selected_now {
                                cls.push_str(" is-selected");
                            }
                            let sym = e.symbol.clone();
                            let name = e.name.clone();
                            let z = e.z;
                            let period_e = e.period;
                            let current_val = prop_value(e, &init_prop);
                            let mode_c = mode.clone();
                            let pair_c = pair.clone();
                            let prop_c = init_prop.clone();
                            let target_sym = find_target.clone();
                            let accent_click = accent_c.clone();
                            rsx! {
                                button {
                                    r#type: "button",
                                    class: "{cls}",
                                    style: "grid-column:{col};grid-row:{row};background:{color};",
                                    aria_label: "{name}, atomic number {z}",
                                    onclick: move |_| {
                                        if mode_c == "explore" {
                                            selected_z.set(z);
                                            return;
                                        }
                                        if mode_c == "compare" {
                                            if !pair_c.iter().any(|p| p == &sym) {
                                                return;
                                            }
                                            let prop_click = prop_c.as_str();
                                            let e1 = element_by_symbol(&pair_c[0]);
                                            let e2 = element_by_symbol(&pair_c[1]);
                                            let (Some(e1), Some(e2)) = (e1, e2) else { return; };
                                            let (Some(v1), Some(v2)) = (
                                                prop_value(e1, prop_click),
                                                prop_value(e2, prop_click),
                                            ) else { return; };
                                            let correct_idx = if v1 >= v2 { 0 } else { 1 };
                                            let chosen_idx = if sym == pair_c[0] { 0 } else { 1 };
                                            selected_z.set(z);
                                            if chosen_idx == correct_idx {
                                                wrong_sym.set(None);
                                                let winner = if correct_idx == 0 { e1 } else { e2 };
                                                let (wv, lv) = if correct_idx == 0 { (v1, v2) } else { (v2, v1) };
                                                status_text.set(format!(
                                                    "● {} wins: {} vs {}",
                                                    winner.name,
                                                    prop_with_unit(prop_click, wv),
                                                    prop_with_unit(prop_click, lv)
                                                ));
                                                status_kind.set("is-ok".into());
                                                if !solved() {
                                                    solved.set(true);
                                                    on_solve.call(());
                                                }
                                            } else {
                                                let chosen = if chosen_idx == 0 { e1 } else { e2 };
                                                let val = if chosen_idx == 0 { v1 } else { v2 };
                                                wrong_sym.set(Some(sym.clone()));
                                                status_kind.set("is-warn".into());
                                                status_text.set(format!(
                                                    "Not {}: {}. Compare the group and period trend and try the other element.",
                                                    chosen.name,
                                                    prop_with_unit(prop_click, val)
                                                ));
                                            }
                                            return;
                                        }
                                        if mode_c == "find" {
                                            if period_e as i64 != find_period {
                                                status_kind.set("is-warn".into());
                                                status_text.set(format!(
                                                    "That is in period {}. Focus on the highlighted period {} row.",
                                                    period_e, find_period
                                                ));
                                                return;
                                            }
                                            let prop_click = prop_c.as_str();
                                            selected_z.set(z);
                                            if sym == target_sym {
                                                wrong_sym.set(None);
                                                status_kind.set("is-ok".into());
                                                status_text.set(format!(
                                                    "● {} is the period-{} maximum",
                                                    name, find_period
                                                ));
                                                if !solved() {
                                                    solved.set(true);
                                                    on_solve.call(());
                                                }
                                            } else {
                                                wrong_sym.set(Some(sym.clone()));
                                                status_kind.set("is-warn".into());
                                                status_text.set(format!(
                                                    "{} = {}. Move toward the upper right of the period and try again.",
                                                    name,
                                                    current_val
                                                        .map(|v| prop_with_unit(prop_click, v))
                                                        .unwrap_or_else(|| "no value".into())
                                                ));
                                            }
                                        }
                                        let _ = &accent_click;
                                    },
                                    span { class: "pt-z", "{z}" }
                                    strong { class: "pt-sym", "{sym}" }
                                    if show_label {
                                        span { class: "pt-name", "{name}" }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "pt-placeholder", style: "grid-column:3;grid-row:6;", "57–71" }
                    div { class: "pt-placeholder", style: "grid-column:3;grid-row:7;", "89–103" }
                }
            }
            div { class: "ptable-bottom",
                div { class: "ptable-inspector", dangerous_inner_html: "{inspector_html}" }
                SimStatus { text: status_text(), kind: status_kind() }
            }
        }
    }
}
