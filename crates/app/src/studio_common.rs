//! Shared helpers for Graph Studio, Transform Lab and Recipe Library.

use dioxus::html::geometry::WheelDelta;
use dioxus::prelude::*;
use wasm_bindgen::JsCast;

pub const PALETTE: [&str; 8] = [
    "#3B63F6", "#FF6B4A", "#0E9E7B", "#E29212", "#855CF8", "#E44C8C", "#0D9FBD", "#64748B",
];

pub fn cat_color(cat: &str) -> &'static str {
    match cat {
        "Orbits & Motion" => "#3B63F6",
        "Geometry" => "#0E9E7B",
        "Curves" => "#855CF8",
        "Symmetry" => "#FF6B4A",
        "Functions" => "#0E9E7B",
        _ => "#64748B",
    }
}

pub fn cat_glyph(cat: &str) -> &'static str {
    match cat {
        "Orbits & Motion" => "◎",
        "Geometry" => "△",
        "Curves" => "∿",
        "Symmetry" => "✶",
        "Functions" => "ƒ",
        _ => "ƒ",
    }
}

/// Small inline SVG icon set (kept local to Studio to avoid dependencies).
pub fn icon_svg(name: &str, size: f64) -> String {
    let body = match name {
        "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "minus" => r#"<path d="M5 12h14"/>"#,
        "reset" => r#"<path d="M4 12a8 8 0 1 0 2.3-5.6"/><path d="M4 4v4h4"/>"#,
        "grid" => r#"<path d="M4 4h16v16H4zM4 10h16M4 15h16M10 4v16M15 4v16"/>"#,
        "eye" => {
            r#"<path d="M2 12s3.6-6 10-6 10 6 10 6-3.6 6-10 6-10-6-10-6z"/><circle cx="12" cy="12" r="2.5"/>"#
        }
        "eyeOff" => {
            r#"<path d="M3 3l18 18M10.6 6.2A11 11 0 0 1 12 6c6.4 0 10 6 10 6a18 18 0 0 1-3 3.6M6.2 7.1A17 17 0 0 0 2 12s3.6 6 10 6c1 0 1.9-.1 2.7-.4"/><path d="M9.9 9.9a3 3 0 0 0 4.2 4.2"/>"#
        }
        "trash" => r#"<path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v6M14 11v6"/>"#,
        "sliders" => {
            r#"<path d="M4 7h10M18 7h2M4 17h2M10 17h10"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="17" r="2"/>"#
        }
        "play" => r#"<path d="M8 5l11 7-11 7z" fill="currentColor" stroke="none"/>"#,
        "pause" => r#"<path d="M8 5v14M16 5v14"/>"#,
        "x" => r#"<path d="M6 6l12 12M18 6L6 18"/>"#,
        "close" => r#"<path d="M6 6l12 12M18 6L6 18"/>"#,
        "chevronDown" => r#"<path d="M6 9l6 6 6-6"/>"#,
        "arrowRight" => r#"<path d="M5 12h14M13 6l6 6-6 6"/>"#,
        "arrowUpRight" => r#"<path d="M7 17L17 7M9 7h8v8"/>"#,
        "keyboard" => {
            r#"<rect x="3" y="6" width="18" height="12" rx="2"/><path d="M7 10h.01M11 10h.01M15 10h.01M7 14h10"/>"#
        }
        "info" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>"#,
        "mouse" => r#"<rect x="7" y="3" width="10" height="18" rx="5"/><path d="M12 7v4"/>"#,
        "target" => {
            r#"<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3"/>"#
        }
        "spark" => r#"<path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/>"#,
        _ => r#"<circle cx="12" cy="12" r="8"/>"#,
    };
    format!(
        r#"<svg width="{size}" height="{size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{body}</svg>"#
    )
}

pub fn slider_decimals(step: f64) -> usize {
    if !(step > 0.0) {
        return 2;
    }
    if step >= 1.0 {
        0
    } else if step >= 0.1 {
        1
    } else if step >= 0.01 {
        2
    } else {
        3
    }
}

pub fn format_slider_value(v: f64, decimals: usize) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    format!("{v:.decimals$}")
}

pub fn fmt2(v: f64) -> String {
    mathnx_content::gfx3d::fmt_num(v, 2)
}

/// Element bounding rect via a tiny Reflect call (avoids extra web-sys features).
pub fn element_rect(id: &str) -> Option<(f64, f64, f64, f64)> {
    let doc = web_sys::window()?.document()?;
    let el = doc.get_element_by_id(id)?;
    let func = js_sys::Reflect::get(
        &el,
        &wasm_bindgen::JsValue::from_str("getBoundingClientRect"),
    )
    .ok()?;
    let func: js_sys::Function = func.dyn_into().ok()?;
    let rect = func.call0(&el).ok()?;
    let get = |key: &str| -> f64 {
        js_sys::Reflect::get(&rect, &wasm_bindgen::JsValue::from_str(key))
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0)
    };
    Some((get("left"), get("top"), get("width"), get("height")))
}

/// Convert a pointer/wheel event's client coordinates into SVG viewBox
/// coordinates for the element `id` rendered with preserveAspectRatio="xMidYMid meet".
pub fn local_view_coords<E: InteractionLocation>(
    evt: &E,
    id: &str,
    vb_w: f64,
    vb_h: f64,
) -> Option<(f64, f64)> {
    let (left, top, w, h) = element_rect(id)?;
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let c = evt.client_coordinates();
    let scale = (w / vb_w).min(h / vb_h);
    let ox = (w - vb_w * scale) / 2.0;
    let oy = (h - vb_h * scale) / 2.0;
    Some(((c.x - left - ox) / scale, (c.y - top - oy) / scale))
}

pub fn wheel_delta_y(evt: &WheelEvent) -> f64 {
    match evt.delta() {
        WheelDelta::Pixels(v) => v.y,
        WheelDelta::Lines(v) => v.y * 18.0,
        WheelDelta::Pages(v) => v.y * 180.0,
    }
}

pub fn focus_by_id(id: &str) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(el) = doc.get_element_by_id(id) {
            if let Some(el) = el.dyn_ref::<web_sys::HtmlElement>() {
                let _ = el.focus();
            }
        }
    }
}

/// Set an input's DOM `value` property directly (used to reformat matrix cells
/// on blur without needing extra web-sys input features).
pub fn set_dom_input_value(id: &str, value: &str) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(el) = doc.get_element_by_id(id) {
            let _ = js_sys::Reflect::set(
                &el,
                &wasm_bindgen::JsValue::from_str("value"),
                &wasm_bindgen::JsValue::from_str(value),
            );
        }
    }
}

pub fn active_element_is_interactive() -> bool {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    let Some(el) = doc.active_element() else {
        return false;
    };
    let tag = el.tag_name().to_ascii_uppercase();
    matches!(
        tag.as_str(),
        "BUTTON" | "A" | "SELECT" | "INPUT" | "TEXTAREA"
    )
}

pub fn blur_active_element() {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(el) = doc.active_element() {
            if let Some(el) = el.dyn_ref::<web_sys::HtmlElement>() {
                let _ = el.blur();
            }
        }
    }
}
