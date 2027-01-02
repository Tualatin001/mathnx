//! Interactive animated explanations — 14 pure Rust/SVG visualizations driven
//! by Dioxus signals (play/pause, sliders, live readouts, prediction prompts).

use dioxus::prelude::*;
use mathnx_content::data;

const W: f64 = 520.0;
const H: f64 = 260.0;

fn frame(inner: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    // Every animation SVG gets its own pattern id so multiple players on one
    // page never share/duplicate SVG ids.
    static NEXT_ANIM_ID: AtomicU64 = AtomicU64::new(1);
    let uid = NEXT_ANIM_ID.fetch_add(1, Ordering::Relaxed);
    let grid_id = format!("agrid-{uid}");
    format!(
        r#"<svg viewBox="0 0 {W} {H}" class="anim-svg" xmlns="http://www.w3.org/2000/svg">
<defs>
  <pattern id="{grid_id}" width="26" height="26" patternUnits="userSpaceOnUse">
    <path d="M 26 0 L 0 0 0 26" fill="none" stroke="var(--line)" stroke-width="1"/>
  </pattern>
</defs>
<rect width="{W}" height="{H}" rx="12" fill="var(--paper)"/>
<rect width="{W}" height="{H}" rx="12" fill="url(#{grid_id})"/>
{inner}
</svg>"#
    )
}

fn sx(x: f64, xmin: f64, xmax: f64, pad: f64) -> f64 {
    pad + (x - xmin) / (xmax - xmin) * (W - 2.0 * pad)
}
fn sy(y: f64, ymin: f64, ymax: f64, pad: f64) -> f64 {
    H - pad - (y - ymin) / (ymax - ymin) * (H - 2.0 * pad)
}
#[allow(clippy::too_many_arguments)]
fn poly(
    points: &[(f64, f64)],
    xmin: f64,
    xmax: f64,
    ymin: f64,
    ymax: f64,
    pad: f64,
    color: &str,
    width: f64,
    dash: &str,
) -> String {
    if points.len() < 2 {
        return String::new();
    }
    let mut d = String::new();
    for (i, (x, y)) in points.iter().enumerate() {
        if !x.is_finite() || !y.is_finite() {
            continue;
        }
        let px = sx(*x, xmin, xmax, pad);
        let py = sy(*y, ymin, ymax, pad);
        if !px.is_finite() || !py.is_finite() {
            continue;
        }
        if i == 0 {
            d.push_str(&format!("M {px:.1} {py:.1}"));
        } else {
            d.push_str(&format!(" L {px:.1} {py:.1}"));
        }
    }
    let dash_attr = if dash.is_empty() {
        String::new()
    } else {
        format!(" stroke-dasharray=\"{dash}\"")
    };
    format!("<path d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\"{dash_attr}/>")
}
fn axes(xmin: f64, xmax: f64, ymin: f64, ymax: f64, pad: f64) -> String {
    let (x0, x1) = (sx(xmin, xmin, xmax, pad), sx(xmax, xmin, xmax, pad));
    let (y0, y1) = (sy(0.0, ymin, ymax, pad), sy(ymax, ymin, ymax, pad));
    let y_axis = sy(0.0, ymin, ymax, pad);
    let x_axis = sx(0.0, xmin, xmax, pad);
    format!(
        "<line x1=\"{x0}\" y1=\"{y_axis}\" x2=\"{x1}\" y2=\"{y_axis}\" stroke=\"var(--line-strong)\" stroke-width=\"1.2\"/><line x1=\"{x_axis}\" y1=\"{y1}\" x2=\"{x_axis}\" y2=\"{y0}\" stroke=\"var(--line-strong)\" stroke-width=\"1.2\"/>"
    )
}
#[allow(clippy::too_many_arguments)]
fn dot(
    x: f64,
    y: f64,
    xmin: f64,
    xmax: f64,
    ymin: f64,
    ymax: f64,
    pad: f64,
    color: &str,
    r: f64,
) -> String {
    format!(
        "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{r}\" fill=\"{color}\"/>",
        sx(x, xmin, xmax, pad),
        sy(y, ymin, ymax, pad)
    )
}
fn label(px: f64, py: f64, text: &str, color: &str) -> String {
    format!("<text x=\"{px:.1}\" y=\"{py:.1}\" font-size=\"11\" font-family=\"ui-monospace, monospace\" fill=\"{color}\">{text}</text>")
}

#[component]
fn AnimControl(label: String, value: String, children: Element) -> Element {
    rsx! {
        div { class: "anim-control",
            span { class: "anim-ctl-label", "{label}" }
            {children}
            span { class: "anim-readout", "{value}" }
        }
    }
}

#[component]
pub fn AnimationPlayer(id: String, #[props(default)] note: String) -> Element {
    let meta = data::animation(&id).cloned();
    let title = meta
        .as_ref()
        .map(|m| m.title.clone())
        .unwrap_or_else(|| id.clone());
    let topic = meta.as_ref().map(|m| m.topic.clone()).unwrap_or_default();
    let blurb = meta.as_ref().map(|m| m.blurb.clone()).unwrap_or_default();
    let prompt = meta.as_ref().map(|m| m.prompt.clone()).unwrap_or_default();
    rsx! {
        section { class: "nx-anim",
            div { class: "nx-anim-head",
                div {
                    div { class: "eyebrow", "{topic} · ANIMATED EXPLANATION" }
                    h3 { "{title}" }
                    p { "{blurb}" }
                }
                span { class: "nx-badge", "▶ interactive" }
            }
            if !prompt.is_empty() {
                div { class: "nx-prompt", strong { "Think first: " } span { dangerous_inner_html: "{crate::state::tex_inline_html(&prompt)}" } }
            }
            if !note.is_empty() { p { class: "anim-note", "{note}" } }
            { anim_body(&id) }
        }
    }
}

fn anim_body(id: &str) -> Element {
    match id {
        "limit-approach" => rsx! { LimitApproach {} },
        "secant-to-tangent" | "derivative-walk" => {
            rsx! { SecantTangent { variant: id.to_string() } }
        }
        "riemann-sums" => rsx! { RiemannSums {} },
        "ftc-sweep" => rsx! { FtcSweep {} },
        "taylor-sine" => rsx! { TaylorSine {} },
        "chain-reaction" => rsx! { ChainReaction {} },
        "slope-field" => rsx! { SlopeField {} },
        "related-rates-ripple" => rsx! { RelatedRates {} },
        "solid-revolution" => rsx! { SolidRevolution {} },
        "phasor-euler" => rsx! { PhasorEuler {} },
        "modular-clock" => rsx! { ModularClock {} },
        "euler-characteristic" => rsx! { EulerGraph {} },
        "pythagoras-pieces" => rsx! { Pythagoras {} },
        _ => rsx! { div { class: "anim-fallback", "Interactive visualization unavailable." } },
    }
}

#[component]
fn LimitApproach() -> Element {
    let mut eps = use_signal(|| 1.2f64);
    let e = eps();
    let (xmin, xmax, ymin, ymax, pad) = (-0.5, 2.8, -0.5, 3.8, 26.0);
    let mut inner = axes(xmin, xmax, ymin, ymax, pad);
    let f = |x: f64| {
        if (x - 1.0).abs() < 1e-9 {
            f64::NAN
        } else {
            (x * x - 1.0) / (x - 1.0)
        }
    };
    let pts: Vec<(f64, f64)> = (0..=260)
        .map(|i| {
            let x = xmin + (xmax - xmin) * i as f64 / 260.0;
            (x, f(x))
        })
        .collect();
    inner.push_str(&poly(
        &pts,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--accent)",
        2.6,
        "",
    ));
    let yv = 1.0 + e;
    let xl = 1.0 - e * 0.6;
    let xr = 1.0 + e * 0.6;
    inner.push_str(&dot(
        1.0,
        2.0,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--panel)",
        6.0,
    ));
    inner.push_str(&dot(
        1.0,
        2.0,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--coral)",
        3.6,
    ));
    inner.push_str(&dot(
        xl.min(1.0),
        if e > 0.05 { f(xl) } else { 2.0 },
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--emerald)",
        4.5,
    ));
    inner.push_str(&dot(
        xr.max(1.0),
        if e > 0.05 { f(xr) } else { 2.0 },
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--violet)",
        4.5,
    ));
    inner.push_str(&label(
        270.0,
        40.0,
        "hole at x = 1 → limit 2",
        "var(--coral)",
    ));
    let left_y = if e > 1.49 { 2.0 } else { 1.0 - e * 0.6 + 1.0 };
    let right_y = 1.0 + e * 0.6 + 1.0;
    let _ = yv;
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            AnimControl { label: "window ε", value: format!("{e:.2}"),
                input { r#type: "range", min: "0", max: "1.5", step: "0.01", value: "{e}", oninput: move |ev| eps.set(ev.value().parse().unwrap_or(1.0)) }
            }
            div { class: "anim-readouts",
                span { "left value ≈ {left_y:.3}" }
                span { "right value ≈ {right_y:.3}" }
                span { "destination = 2" }
            }
            p { class: "anim-caption", "Shrink ε: both sides of the hole converge to the same destination even though f(1) is undefined." }
        }
    }
}

#[component]
fn SecantTangent(variant: String) -> Element {
    let curve_sin = variant == "derivative-walk";
    let mut h = use_signal(|| 1.2f64);
    let hv = h();
    let (xmin, xmax, ymin, ymax, pad) = (-2.2, 2.6, -1.4, 3.8, 26.0);
    let f = |x: f64| {
        if curve_sin {
            0.8 * x.sin() + 1.2
        } else {
            0.5 * x * x + 0.2
        }
    };
    let df = |x: f64| if curve_sin { 0.8 * x.cos() } else { x };
    let a = 0.8;
    let mut inner = axes(xmin, xmax, ymin, ymax, pad);
    let pts: Vec<(f64, f64)> = (0..=240)
        .map(|i| {
            let x = xmin + (xmax - xmin) * i as f64 / 240.0;
            (x, f(x))
        })
        .collect();
    inner.push_str(&poly(
        &pts,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--accent)",
        2.8,
        "",
    ));
    let b = a + hv.max(0.02);
    let slope_sec = (f(b) - f(a)) / hv.max(0.02);
    let sec1 = (xmin, f(a) + slope_sec * (xmin - a));
    let sec2 = (xmax, f(a) + slope_sec * (xmax - a));
    inner.push_str(&poly(
        &[sec1, sec2],
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--amber)",
        1.8,
        "5 5",
    ));
    let m = df(a);
    let tan1 = (xmin, f(a) + m * (xmin - a));
    let tan2 = (xmax, f(a) + m * (xmax - a));
    inner.push_str(&poly(
        &[tan1, tan2],
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--emerald)",
        2.2,
        "",
    ));
    inner.push_str(&dot(
        a,
        f(a),
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--emerald)",
        5.5,
    ));
    inner.push_str(&dot(
        b,
        f(b),
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--coral)",
        5.5,
    ));
    let formula = if curve_sin {
        format!("f(x) = 0.8 sin(x) + 1.2 · tangent slope ≈ {:.2}", df(a))
    } else {
        format!("f(x) = ½x² + 0.2 · tangent slope at a = {:.2}", df(a))
    };
    inner.push_str(&label(30.0, 24.0, &formula, "var(--ink-2)"));
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            AnimControl { label: "gap h", value: format!("{hv:.2}"),
                input { r#type: "range", min: "0.02", max: "2.2", step: "0.02", value: "{hv}", oninput: move |ev| h.set(ev.value().parse().unwrap_or(1.0)) }
            }
            div { class: "anim-readouts",
                span { "secant slope ≈ {slope_sec:.3}" }
                span { "tangent slope = {m:.3}" }
                span { "Δy/Δx → f′(a) as h → 0" }
            }
            p { class: "anim-caption", "Drag h toward zero: the dashed secant settles onto the green tangent. The limit of secant slopes is the derivative." }
        }
    }
}

#[component]
fn RiemannSums() -> Element {
    let mut n = use_signal(|| 8i32);
    let nn = n().clamp(1, 40);
    let (xmin, xmax, ymin, ymax, pad) = (-0.2, 2.3, -0.2, 4.4, 26.0);
    let f = |x: f64| 0.2 + 0.9 * x * x;
    let mut inner = axes(xmin, xmax, ymin, ymax, pad);
    let dx = 2.0 / nn as f64;
    let mut area = 0.0;
    for i in 0..nn {
        let x0 = i as f64 * dx;
        let y = f(x0);
        area += y * dx;
        let px = sx(x0, xmin, xmax, pad);
        let pw = (dx / (xmax - xmin)) * (W - 2.0 * pad);
        let py = sy(y, ymin, ymax, pad);
        let y0 = sy(0.0, ymin, ymax, pad);
        inner.push_str(&format!("<rect x=\"{px:.1}\" y=\"{py:.1}\" width=\"{pw:.1}\" height=\"{:.1}\" fill=\"color-mix(in srgb, var(--violet) 22%, transparent)\" stroke=\"var(--violet)\" stroke-width=\"1\"/>", y0 - py));
    }
    let pts: Vec<(f64, f64)> = (0..=160)
        .map(|i| {
            let x = 2.0 * i as f64 / 160.0;
            (x, f(x))
        })
        .collect();
    inner.push_str(&poly(
        &pts,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--accent)",
        2.6,
        "",
    ));
    let exact = 0.4 + 0.9 * 8.0 / 3.0;
    let exact_txt = format!("exact ∫₀² (0.2 + 0.9x²) dx = {exact:.3}");
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            AnimControl { label: "rectangles n", value: format!("{nn}"),
                input { r#type: "range", min: "1", max: "40", step: "1", value: "{nn}", oninput: move |ev| n.set(ev.value().parse().unwrap_or(8)) }
            }
            div { class: "anim-readouts",
                span { "left sum ≈ {area:.3}" }
                span { "{exact_txt}" }
                span { "as n → ∞ error → 0" }
            }
            p { class: "anim-caption", "Thin rectangles approximate the area; refining the partition converges to the definite integral." }
        }
    }
}

#[component]
fn FtcSweep() -> Element {
    let mut b = use_signal(|| 1.4f64);
    let bv = b();
    let (xmin, xmax, ymin, ymax, pad) = (-0.2, 3.3, -0.4, 2.5, 26.0);
    let f = |x: f64| 0.5 + 0.5 * x.sin() + 0.2 * x;
    let mut inner = axes(xmin, xmax, ymin, ymax, pad);
    let steps = 120;
    let mut poly_area = String::new();
    let y0 = sy(0.0, ymin, ymax, pad);
    for i in 0..=steps {
        let x = bv * i as f64 / steps as f64;
        let px = sx(x, xmin, xmax, pad);
        let py = sy(f(x), ymin, ymax, pad);
        if i == 0 {
            poly_area.push_str(&format!("M {px:.1} {y0:.1} L {px:.1} {py:.1}"));
        } else {
            poly_area.push_str(&format!(" L {px:.1} {py:.1}"));
        }
    }
    let xb = sx(bv, xmin, xmax, pad);
    poly_area.push_str(&format!(" L {xb:.1} {y0:.1} Z"));
    inner.push_str(&format!("<path d=\"{poly_area}\" fill=\"color-mix(in srgb, var(--accent) 16%, transparent)\" stroke=\"none\"/>"));
    let pts: Vec<(f64, f64)> = (0..=220)
        .map(|i| {
            let x = xmin + (xmax - xmin) * i as f64 / 220.0;
            (x, f(x))
        })
        .collect();
    inner.push_str(&poly(
        &pts,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--accent)",
        2.6,
        "",
    ));
    inner.push_str(&format!("<line x1=\"{xb:.1}\" y1=\"{y0:.1}\" x2=\"{xb:.1}\" y2=\"{:.1}\" stroke=\"var(--coral)\" stroke-width=\"2\"/>", sy(f(bv), ymin, ymax, pad)));
    inner.push_str(&label(
        30.0,
        24.0,
        "A(b) = shaded accumulation · A′(b) = f(b)",
        "var(--ink-2)",
    ));
    let area = {
        let mut acc = 0.0;
        let n = 200;
        for i in 0..n {
            let x = bv * (i as f64 + 0.5) / n as f64;
            acc += f(x) * bv / n as f64;
        }
        acc
    };
    let fb = f(bv);
    let ftxt = format!("A′({bv:.2}) = f({bv:.2}) ≈ {fb:.3}");
    let areatxt = format!("A({bv:.2}) ≈ {area:.3}");
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            AnimControl { label: "upper limit b", value: format!("{bv:.2}"),
                input { r#type: "range", min: "0", max: "3", step: "0.02", value: "{bv}", oninput: move |ev| b.set(ev.value().parse().unwrap_or(1.0)) }
            }
            div { class: "anim-readouts",
                span { "{areatxt}" }
                span { "{ftxt}" }
            }
            p { class: "anim-caption", "Sweep b: area accumulates at the height of the curve. The Fundamental Theorem: dA/db = f(b)." }
        }
    }
}

#[component]
fn TaylorSine() -> Element {
    let mut degree = use_signal(|| 3i32);
    let d = degree();
    let (xmin, xmax, ymin, ymax, pad) = (-4.2, 4.2, -2.4, 2.4, 26.0);
    let mut inner = axes(xmin, xmax, ymin, ymax, pad);
    let sin_pts: Vec<(f64, f64)> = (0..=280)
        .map(|i| {
            let x = xmin + (xmax - xmin) * i as f64 / 280.0;
            (x, x.sin().clamp(-7.0, 7.0))
        })
        .collect();
    inner.push_str(&poly(
        &sin_pts,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--accent)",
        2.6,
        "",
    ));
    let taylor = |x: f64, deg: i32| -> f64 {
        match deg {
            1 => x,
            3 => x - x.powi(3) / 6.0,
            5 => x - x.powi(3) / 6.0 + x.powi(5) / 120.0,
            _ => {
                x - x.powi(3) / 6.0 + x.powi(5) / 120.0 - x.powi(7) / 5040.0 + x.powi(9) / 362880.0
            }
        }
    };
    let tp: Vec<(f64, f64)> = (0..=280)
        .map(|i| {
            let x = xmin + (xmax - xmin) * i as f64 / 280.0;
            (x, taylor(x, d))
        })
        .collect();
    inner.push_str(&poly(
        &tp,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--coral)",
        2.2,
        "5 4",
    ));
    let err1 = (1.0f64.sin() - taylor(1.0, d)).abs();
    let p1 = taylor(1.0, d);
    let pval = format!("P_{}(1) ≈ {p1:.4}", d);
    let err_txt = format!("error ≈ {err1:.5}");
    let ctl_val = format!("P_{}(x)", d);
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            AnimControl { label: "Taylor degree", value: ctl_val,
                input { r#type: "range", min: "1", max: "9", step: "2", value: "{d}", oninput: move |ev| degree.set(ev.value().parse().unwrap_or(3)) }
            }
            div { class: "anim-readouts",
                span { "sin(1) ≈ 0.841471" }
                span { "{pval}" }
                span { "{err_txt}" }
            }
            p { class: "anim-caption", "Adding odd-power terms makes the dashed polynomial hug the sine wave farther from zero." }
        }
    }
}

#[component]
fn ChainReaction() -> Element {
    let mut a = use_signal(|| 1.0f64);
    let av = a();
    let (xmin, xmax, ymin, ymax, pad) = (-2.4, 2.4, -1.6, 1.6, 26.0);
    let mut inner = axes(xmin, xmax, ymin, ymax, pad);
    let f = |x: f64| (av * x * x).sin();
    let pts: Vec<(f64, f64)> = (0..=260)
        .map(|i| {
            let x = xmin + (xmax - xmin) * i as f64 / 260.0;
            (x, f(x))
        })
        .collect();
    inner.push_str(&poly(
        &pts,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--accent)",
        2.6,
        "",
    ));
    let c = 0.9;
    let m = (av * c * c).cos() * 2.0 * av * c;
    inner.push_str(&dot(
        c,
        f(c),
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--coral)",
        5.5,
    ));
    let t1 = (xmin, f(c) + m * (xmin - c));
    let t2 = (xmax, f(c) + m * (xmax - c));
    inner.push_str(&poly(
        &[t1, t2],
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--emerald)",
        2.0,
        "4 4",
    ));
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            AnimControl { label: "inner frequency a", value: format!("{av:.2}"),
                input { r#type: "range", min: "0.2", max: "2.5", step: "0.05", value: "{av}", oninput: move |ev| a.set(ev.value().parse().unwrap_or(1.0)) }
            }
            div { class: "anim-readouts",
                span { "f(x) = sin(a x²)" }
                span { "f′(0.9) ≈ {m:.3}" }
                span { "chain rule: cos(a x²) · 2a x" }
            }
            p { class: "anim-caption", "Change the inner rate a: the wiggle tightens and the slope is multiplied by the inner derivative 2ax." }
        }
    }
}

#[component]
fn SlopeField() -> Element {
    let mut k = use_signal(|| 0.8f64);
    let kv = k();
    let (xmin, xmax, ymin, ymax, pad) = (-2.6, 2.6, -1.8, 1.8, 26.0);
    let sign_text = if kv >= 0.0 { "growth" } else { "decay" };
    let mut inner = axes(xmin, xmax, ymin, ymax, pad);
    let cols = 11;
    let rows = 7;
    for iy in 0..rows {
        for ix in 0..cols {
            let x = xmin + (xmax - xmin) * (ix as f64 + 0.5) / cols as f64;
            let y = ymin + (ymax - ymin) * (iy as f64 + 0.5) / rows as f64;
            let slope = kv * y;
            let dx = 0.22;
            let dy = slope * dx;
            let p1 = (sx(x - dx, xmin, xmax, pad), sy(y - dy, ymin, ymax, pad));
            let p2 = (sx(x + dx, xmin, xmax, pad), sy(y + dy, ymin, ymax, pad));
            if p1.0.is_finite() && p1.1.is_finite() && p2.0.is_finite() && p2.1.is_finite() {
                inner.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--accent)\" stroke-width=\"1.6\" opacity=\"0.75\"/>", p1.0, p1.1, p2.0, p2.1));
            }
        }
    }
    let sol: Vec<(f64, f64)> = (0..=140)
        .map(|i| {
            let x = xmin + (xmax - xmin) * i as f64 / 140.0;
            (x, 0.7 * (kv * x).exp().clamp(-20.0, 20.0))
        })
        .collect();
    inner.push_str(&poly(
        &sol,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--coral)",
        2.4,
        "4 3",
    ));
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            AnimControl { label: "growth rate k", value: format!("k = {kv:.2}"),
                input { r#type: "range", min: "-1.2", max: "1.5", step: "0.05", value: "{kv}", oninput: move |ev| k.set(ev.value().parse().unwrap_or(0.8)) }
            }
            div { class: "anim-readouts",
                span { "dy/dx = k y" }
                span { "solution y = y₀ e^{{kx}}" }
                span { "sign of k: {sign_text}" }
            }
            p { class: "anim-caption", "Every tangent segment follows the slope k·y; integral curves are exponentials." }
        }
    }
}

#[component]
fn RelatedRates() -> Element {
    let mut t = use_signal(|| 1.4f64);
    let tv = t();
    let r = 0.6 + 0.22 * tv;
    let area = std::f64::consts::PI * r * r;
    let dadt = 2.0 * std::f64::consts::PI * r * 0.22;
    let cx = 170.0;
    let cy = 130.0;
    let rpix = r * 62.0;
    let mut inner = String::new();
    inner.push_str(&format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{rpix:.1}\" fill=\"color-mix(in srgb, var(--accent) 14%, transparent)\" stroke=\"var(--accent)\" stroke-width=\"2.4\"/>"));
    inner.push_str(&format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{cy}\" stroke=\"var(--coral)\" stroke-width=\"2\"/>", cx + rpix));
    inner.push_str(&format!(
        "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"3.5\" fill=\"var(--ink)\"/>"
    ));
    inner.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"var(--ink-2)\" text-anchor=\"middle\">r = {r:.2} · A = {area:.2} · dA/dt ≈ {dadt:.2}</text>", cx, cy + 108.0));
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            AnimControl { label: "time t", value: format!("t = {tv:.2}s"),
                input { r#type: "range", min: "0", max: "4", step: "0.05", value: "{tv}", oninput: move |ev| t.set(ev.value().parse().unwrap_or(1.0)) }
            }
            div { class: "anim-readouts",
                span { "r(t) = 0.6 + 0.22t" }
                span { "A = π r²" }
                span { "dA/dt = 2π r · dr/dt ≈ {dadt:.2}" }
            }
            p { class: "anim-caption", "A ripple expands at constant dr/dt, yet its area grows faster as r increases because dA/dt = 2πr·dr/dt." }
        }
    }
}

#[component]
fn SolidRevolution() -> Element {
    let mut slices = use_signal(|| 8i32);
    let n = slices().clamp(3, 24);
    let (xmin, xmax, ymin, ymax, pad) = (-0.2, 2.4, -1.7, 1.7, 26.0);
    let mut inner = axes(xmin, xmax, ymin, ymax, pad);
    let r = |x: f64| 0.45 * (0.3 + 0.85 * x).sqrt();
    let dx = 2.0 / n as f64;
    for i in 0..n {
        let x0 = i as f64 * dx + dx * 0.5;
        let rad = r(x0);
        let px = sx(x0, xmin, xmax, pad);
        let py = sy(rad, ymin, ymax, pad);
        let pw = (dx / (xmax - xmin)) * (W - 2.0 * pad);
        let ph = sy(-rad, ymin, ymax, pad) - py;
        inner.push_str(&format!("<rect x=\"{px:.1}\" y=\"{py:.1}\" width=\"{pw:.1}\" height=\"{ph:.1}\" rx=\"3\" fill=\"color-mix(in srgb, var(--violet) 22%, transparent)\" stroke=\"var(--violet)\" stroke-width=\"1\"/>"));
    }
    let upper: Vec<(f64, f64)> = (0..=160)
        .map(|i| {
            let x = 2.0 * i as f64 / 160.0;
            (x, r(x))
        })
        .collect();
    let lower: Vec<(f64, f64)> = (0..=160)
        .map(|i| {
            let x = 2.0 * i as f64 / 160.0;
            (x, -r(x))
        })
        .collect();
    inner.push_str(&poly(
        &upper,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--accent)",
        2.4,
        "",
    ));
    inner.push_str(&poly(
        &lower,
        xmin,
        xmax,
        ymin,
        ymax,
        pad,
        "var(--accent)",
        2.4,
        "",
    ));
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            AnimControl { label: "slices n", value: format!("{n}"),
                input { r#type: "range", min: "3", max: "24", step: "1", value: "{n}", oninput: move |ev| slices.set(ev.value().parse().unwrap_or(8)) }
            }
            div { class: "anim-readouts",
                span { "V = π ∫ R(x)² dx" }
                span { "each slice is a disk of radius R(x)" }
                span { "more slices → smoother solid" }
            }
            p { class: "anim-caption", "Revolving y = R(x) about the x-axis stacks thin disks; the integral sums their volumes." }
        }
    }
}

#[component]
fn PhasorEuler() -> Element {
    let mut deg = use_signal(|| 35.0f64);
    let d = deg();
    let th = d.to_radians();
    let (cx, cy, rad) = (130.0, 130.0, 86.0);
    let px = cx + rad * th.cos();
    let py = cy - rad * th.sin();
    let cos_v = th.cos();
    let sin_v = th.sin();
    let ctl_val = format!("{d:.0}°");
    let cos_txt = format!("cos θ ≈ {cos_v:.3}");
    let sin_txt = format!("sin θ ≈ {sin_v:.3}");
    let mut inner = String::new();
    inner.push_str(&format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{rad}\" fill=\"none\" stroke=\"var(--line-strong)\" stroke-width=\"1.5\"/>"));
    inner.push_str(&format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{px:.1}\" y2=\"{py:.1}\" stroke=\"var(--accent)\" stroke-width=\"3\"/>"));
    inner.push_str(&format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{px:.1}\" y2=\"{cy}\" stroke=\"var(--coral)\" stroke-width=\"2\"/>"));
    inner.push_str(&format!("<line x1=\"{px:.1}\" y1=\"{cy}\" x2=\"{px:.1}\" y2=\"{py:.1}\" stroke=\"var(--emerald)\" stroke-width=\"2\"/>"));
    inner.push_str(&format!(
        "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"4.5\" fill=\"var(--accent)\"/>"
    ));
    // wave strip
    let x0 = 260.0;
    let wave_w = 230.0;
    let mid = 130.0;
    inner.push_str(&format!("<line x1=\"{x0}\" y1=\"{mid}\" x2=\"{}\" y2=\"{mid}\" stroke=\"var(--line-strong)\" stroke-width=\"1\"/>", x0 + wave_w));
    let pts: Vec<(f64, f64)> = (0..=220)
        .map(|i| {
            let t = (i as f64 / 220.0) * std::f64::consts::TAU * 1.5;
            (x0 + wave_w * i as f64 / 220.0, mid - 80.0 * t.sin())
        })
        .collect();
    // draw wave in pixel space via custom path
    let mut dw = String::new();
    for (i, (x, y)) in pts.iter().enumerate() {
        if i == 0 {
            dw.push_str(&format!("M {x:.1} {y:.1}"));
        } else {
            dw.push_str(&format!(" L {x:.1} {y:.1}"));
        }
    }
    inner.push_str(&format!(
        "<path d=\"{dw}\" fill=\"none\" stroke=\"var(--accent)\" stroke-width=\"2.4\"/>"
    ));
    inner.push_str(&format!("<line x1=\"{:.1}\" y1=\"20\" x2=\"{:.1}\" y2=\"240\" stroke=\"var(--amber)\" stroke-width=\"1.6\" stroke-dasharray=\"3 4\"/>", x0 + (d / 360.0) * wave_w * 1.5, x0 + (d / 360.0) * wave_w * 1.5));
    inner.push_str(&format!(
        "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.5\" fill=\"var(--amber)\"/>",
        x0 + (d / 360.0) * wave_w * 1.5,
        mid - 80.0 * (d.to_radians() * 1.5).sin()
    ));
    inner.push_str("<text x=\"105\" y=\"244\" font-size=\"11\" fill=\"var(--ink-2)\" text-anchor=\"middle\">e^{iθ} = cos θ + i sin θ</text>");
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            AnimControl { label: "angle θ", value: ctl_val,
                input { r#type: "range", min: "0", max: "360", step: "1", value: "{d}", oninput: move |ev| deg.set(ev.value().parse().unwrap_or(0.0)) }
            }
            div { class: "anim-readouts",
                span { "{cos_txt}" }
                span { "{sin_txt}" }
                span { "e^iθ traces the unit circle" }
            }
            p { class: "anim-caption", "Euler's formula: a point rotating on the unit circle is a complex exponential; its height traces the sine wave." }
        }
    }
}

#[component]
fn ModularClock() -> Element {
    let mut m = use_signal(|| 7i32);
    let mut a = use_signal(|| 3i32);
    let mv = m().clamp(3, 12);
    let av = a().rem_euclid(mv).max(1);
    let (cx, cy, rad) = (160.0, 130.0, 88.0);
    let mut inner = String::new();
    inner.push_str(&format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{rad}\" fill=\"none\" stroke=\"var(--line-strong)\" stroke-width=\"1.6\"/>"));
    let mut orbit = Vec::new();
    let mut cur = 1i32;
    for _ in 0..=mv {
        if orbit.contains(&cur) {
            break;
        }
        orbit.push(cur);
        cur = (cur * av).rem_euclid(mv);
    }
    for i in 0..mv {
        let ang = (i as f64 / mv as f64) * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
        let x = cx + rad * ang.cos();
        let y = cy + rad * ang.sin();
        inner.push_str(&format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"12\" fill=\"var(--panel)\" stroke=\"var(--line-strong)\" stroke-width=\"1.2\"/>"));
        inner.push_str(&format!("<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"11\" fill=\"var(--ink)\">{i}</text>", y + 4.0));
    }
    for w in orbit.windows(2) {
        let n1 = w[0] as f64 / mv as f64 * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
        let n2 = w[1] as f64 / mv as f64 * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
        inner.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--accent)\" stroke-width=\"2.2\"/>", cx + rad * n1.cos(), cy + rad * n1.sin(), cx + rad * n2.cos(), cy + rad * n2.sin()));
    }
    inner.push_str(&format!("<text x=\"{cx}\" y=\"{cy}\" text-anchor=\"middle\" font-size=\"15\" font-weight=\"700\" fill=\"var(--ink)\">×{av} mod {mv}</text>"));
    inner.push_str(&format!(
        "<text x=\"350\" y=\"90\" font-size=\"12\" fill=\"var(--ink-2)\">orbit: {orbit:?}</text>"
    ));
    inner.push_str(&format!(
        "<text x=\"350\" y=\"116\" font-size=\"12\" fill=\"var(--muted)\">cycle length = {}</text>",
        orbit.len()
    ));
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            div { class: "anim-controls-row",
                AnimControl { label: "modulus m", value: format!("{mv}"),
                    input { r#type: "range", min: "3", max: "12", step: "1", value: "{mv}", oninput: move |ev| m.set(ev.value().parse().unwrap_or(7)) }
                }
                AnimControl { label: "multiplier a", value: format!("{av}"),
                    input { r#type: "range", min: "1", max: "12", step: "1", value: "{av}", oninput: move |ev| a.set(ev.value().parse().unwrap_or(3)) }
                }
            }
            p { class: "anim-caption", "Multiplying repeatedly by a on a clock of size m visits a cycle — the heart of modular exponentiation and inverses." }
        }
    }
}

#[component]
fn EulerGraph() -> Element {
    let mut mode = use_signal(|| 0i32);
    let m = mode();
    // K4 has V=4, E=6, F=4; cube has V=8, E=12, F=6.
    let (v, e, faces, pts): (i32, i32, i32, Vec<(f64, f64, &str)>) = if m == 0 {
        (
            4,
            6,
            4,
            vec![
                (140.0, 50.0, "A"),
                (330.0, 70.0, "B"),
                (300.0, 205.0, "C"),
                (120.0, 195.0, "D"),
            ],
        )
    } else {
        (
            8,
            12,
            6,
            vec![
                (120.0, 50.0, "A"),
                (270.0, 50.0, "B"),
                (330.0, 95.0, "C"),
                (180.0, 105.0, "D"),
                (160.0, 175.0, "E"),
                (310.0, 175.0, "F"),
                (370.0, 215.0, "G"),
                (220.0, 225.0, "H"),
            ],
        )
    };
    let edges: Vec<(usize, usize)> = if m == 0 {
        vec![(0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (1, 3)]
    } else {
        vec![
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4),
        ]
    };
    let mut inner = String::new();
    for (a, b) in edges {
        let (x1, y1, _) = pts[a];
        let (x2, y2, _) = pts[b];
        inner.push_str(&format!("<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"var(--accent)\" stroke-width=\"2.2\"/>"));
    }
    for (x, y, n) in &pts {
        inner.push_str(&format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"12\" fill=\"var(--panel)\" stroke=\"var(--accent)\" stroke-width=\"2\"/><text x=\"{x}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"11\" fill=\"var(--ink)\">{n}</text>", y + 4.0));
    }
    inner.push_str("<text x=\"440\" y=\"120\" text-anchor=\"middle\" font-size=\"22\" font-family=\"ui-monospace, monospace\" fill=\"var(--ink)\">V − E + F = 2</text>");
    inner.push_str(&format!("<text x=\"440\" y=\"150\" text-anchor=\"middle\" font-size=\"13\" fill=\"var(--ink-2)\">{v} − {e} + {faces} = 2</text>"));
    let fig_label = if m == 0 {
        "K₄ tetrahedron (6 edges)"
    } else {
        "Cube graph (12 edges)"
    };
    inner.push_str(&format!("<text x=\"440\" y=\"180\" text-anchor=\"middle\" font-size=\"11\" fill=\"var(--muted)\">{fig_label}</text>"));
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            div { class: "anim-controls-row",
                button { class: if m == 0 { "btn btn-primary btn-sm" } else { "btn btn-ghost btn-sm" }, onclick: move |_| mode.set(0), "K₄" }
                button { class: if m == 1 { "btn btn-primary btn-sm" } else { "btn btn-ghost btn-sm" }, onclick: move |_| mode.set(1), "Cube" }
            }
            p { class: "anim-caption", "Every connected planar map satisfies V − E + F = 2, including the outer face." }
        }
    }
}

#[component]
fn Pythagoras() -> Element {
    let mut a = use_signal(|| 3.0f64);
    let mut b = use_signal(|| 4.0f64);
    let av = a().clamp(1.0, 6.0);
    let bv = b().clamp(1.0, 6.0);
    let c = (av * av + bv * bv).sqrt();
    let scale = 30.0;
    let ox = 60.0;
    let oy = 240.0;
    let ax = ox + av * scale;
    let ay = oy;
    let bx = ox;
    let by = oy - bv * scale;
    let mut inner = String::new();
    inner.push_str(&format!("<polygon points=\"{ox},{oy} {ax:.1},{ay} {bx},{by:.1}\" fill=\"color-mix(in srgb, var(--accent) 10%, transparent)\" stroke=\"var(--accent)\" stroke-width=\"2.4\"/>"));
    // square on vertical leg (left)
    inner.push_str(&format!("<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"color-mix(in srgb, var(--coral) 16%, transparent)\" stroke=\"var(--coral)\" stroke-width=\"1.8\"/>", ox - bv * scale, by, bv * scale, bv * scale));
    // square on horizontal leg (below)
    inner.push_str(&format!("<rect x=\"{ox}\" y=\"{oy}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"color-mix(in srgb, var(--emerald) 16%, transparent)\" stroke=\"var(--emerald)\" stroke-width=\"1.8\"/>", av * scale, av * scale));
    inner.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"12\" fill=\"var(--coral)\">b² = {:.1}</text>",
        ox - bv * scale + 10.0,
        by + 18.0,
        bv * bv
    ));
    inner.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"12\" fill=\"var(--emerald)\">a² = {:.1}</text>",
        ox + 10.0,
        oy + 18.0,
        av * av
    ));
    inner.push_str("<text x=\"400\" y=\"70\" text-anchor=\"middle\" font-size=\"18\" font-family=\"ui-monospace, monospace\" fill=\"var(--ink)\">a² + b² = c²</text>");
    inner.push_str(&format!("<text x=\"400\" y=\"98\" text-anchor=\"middle\" font-size=\"13\" fill=\"var(--ink-2)\">{:.1} + {:.1} = {:.1}</text>", av * av, bv * bv, c * c));
    inner.push_str(&format!("<text x=\"400\" y=\"124\" text-anchor=\"middle\" font-size=\"13\" fill=\"var(--muted)\">c = √(a² + b²) = {c:.3}</text>"));
    rsx! {
        div { class: "anim-body",
            div { class: "anim-host", dangerous_inner_html: "{frame(&inner)}" }
            div { class: "anim-controls-row",
                AnimControl { label: "leg a", value: format!("{av:.1}"),
                    input { r#type: "range", min: "1", max: "6", step: "0.5", value: "{av}", oninput: move |ev| a.set(ev.value().parse().unwrap_or(3.0)) }
                }
                AnimControl { label: "leg b", value: format!("{bv:.1}"),
                    input { r#type: "range", min: "1", max: "6", step: "0.5", value: "{bv}", oninput: move |ev| b.set(ev.value().parse().unwrap_or(4.0)) }
                }
            }
            p { class: "anim-caption", "The squares on the legs always tile the square on the hypotenuse: a² + b² = c²." }
        }
    }
}
