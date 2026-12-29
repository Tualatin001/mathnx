//! Graph Studio (YAML presets → pure Rust expression engine → SVG),
//! Transform Lab (live 2×2 map + 3D 3×3 maps/examples) and Library (12 YAML recipes).

use crate::state::AppCtx;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use lattice_core::data;
use lattice_core::expr::{build_scene, parse_line, parse_preset, Draw, GraphLine};
use lattice_core::model::{Preset, PresetItem};
use std::collections::BTreeMap;

fn project(x: f64, y: f64, view: (f64, f64, f64, f64), w: f64, h: f64, pad: f64) -> (f64, f64) {
    let (xmin, xmax, ymin, ymax) = view;
    let px = pad + (x - xmin) / (xmax - xmin) * (w - 2.0 * pad);
    let py = h - pad - (y - ymin) / (ymax - ymin) * (h - 2.0 * pad);
    (px, py)
}

fn render_scene_svg(
    lines: &[GraphLine],
    sliders: &BTreeMap<String, f64>,
    view: (f64, f64, f64, f64),
    w: f64,
    h: f64,
    pad: f64,
) -> (String, Vec<String>) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT_SVG_ID: AtomicU64 = AtomicU64::new(1);
    let clip_id = format!(
        "studio-plotclip-{}",
        NEXT_SVG_ID.fetch_add(1, Ordering::Relaxed)
    );
    let scene = build_scene(lines, sliders, view);
    let (xmin, xmax, ymin, ymax) = view;
    let mut svg = format!("<svg viewBox=\"0 0 {w} {h}\" class=\"studio-svg\" xmlns=\"http://www.w3.org/2000/svg\"><defs><clipPath id=\"{clip_id}\"><rect x=\"{pad}\" y=\"{pad}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"10\"/></clipPath></defs>", w - 2.0 * pad, h - 2.0 * pad);
    svg.push_str(&format!("<rect x=\"{pad}\" y=\"{pad}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"10\" fill=\"var(--panel)\"/><g clip-path=\"url(#{clip_id})\">", w - 2.0 * pad, h - 2.0 * pad));
    // grid
    let step_x = nice_step((xmax - xmin) / 8.0);
    let step_y = nice_step((ymax - ymin) / 6.0);
    let mut x = (xmin / step_x).floor() * step_x;
    while x <= xmax + 1e-9 {
        if x.is_finite() {
            let (px, _) = project(x, 0.0, view, w, h, pad);
            if px >= pad && px <= w - pad {
                svg.push_str(&format!("<line x1=\"{px:.1}\" y1=\"{pad}\" x2=\"{px:.1}\" y2=\"{:.1}\" stroke=\"var(--line)\" stroke-width=\"1\"/>", h - pad));
                if x.abs() > step_x * 0.01 {
                    svg.push_str(&format!("<text x=\"{px:.1}\" y=\"{:.1}\" font-size=\"9\" fill=\"var(--muted)\" text-anchor=\"middle\">{}</text>", h - pad + 12.0, fmt_tick(x)));
                }
            }
        }
        x += step_x;
    }
    let mut y = (ymin / step_y).floor() * step_y;
    while y <= ymax + 1e-9 {
        if y.is_finite() {
            let (_, py) = project(0.0, y, view, w, h, pad);
            if py >= pad && py <= h - pad {
                svg.push_str(&format!("<line x1=\"{pad}\" y1=\"{py:.1}\" x2=\"{:.1}\" y2=\"{py:.1}\" stroke=\"var(--line)\" stroke-width=\"1\"/>", w - pad));
                if y.abs() > step_y * 0.01 {
                    svg.push_str(&format!("<text x=\"{:.1}\" y=\"{py:.1}\" font-size=\"9\" fill=\"var(--muted)\" text-anchor=\"end\">{}</text>", pad - 6.0, fmt_tick(y)));
                }
            }
        }
        y += step_y;
    }
    // axes
    if ymin <= 0.0 && ymax >= 0.0 {
        let (_, ay) = project(0.0, 0.0, view, w, h, pad);
        svg.push_str(&format!("<line x1=\"{pad}\" y1=\"{ay:.1}\" x2=\"{:.1}\" y2=\"{ay:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.4\"/>", w - pad));
    }
    if xmin <= 0.0 && xmax >= 0.0 {
        let (ax, _) = project(0.0, 0.0, view, w, h, pad);
        svg.push_str(&format!("<line x1=\"{ax:.1}\" y1=\"{pad}\" x2=\"{ax:.1}\" y2=\"{:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.4\"/>", h - pad));
    }
    // draws
    for d in scene.draws.iter() {
        match d {
            Draw::Polyline {
                points,
                color,
                width,
                dash,
                closed,
                fill,
            } => {
                if points.len() < 2 {
                    continue;
                }
                let mut path = String::new();
                let mut pen_down = false;
                for (i, (x, y)) in points.iter().enumerate() {
                    if !x.is_finite() || !y.is_finite() {
                        pen_down = false;
                        continue;
                    }
                    let (px, py) = project(*x, *y, view, w, h, pad);
                    if !px.is_finite()
                        || !py.is_finite()
                        || px < -2000.0
                        || px > w + 2000.0
                        || py < -2000.0
                        || py > h + 2000.0
                    {
                        pen_down = false;
                        continue;
                    }
                    if !pen_down {
                        path.push_str(&format!("M {px:.1} {py:.1}"));
                        pen_down = true;
                    } else {
                        path.push_str(&format!(" L {px:.1} {py:.1}"));
                    }
                    let _ = i;
                }
                if *closed {
                    path.push_str(" Z");
                }
                let dash_attr = match dash {
                    Some(d) if !d.is_empty() => format!(
                        " stroke-dasharray=\"{}\"",
                        d.iter()
                            .map(|v| v.to_string())
                            .collect::<Vec<_>>()
                            .join(" ")
                    ),
                    _ => String::new(),
                };
                let fill_attr = if *fill {
                    format!("fill=\"{color}\" fill-opacity=\"0.16\"")
                } else {
                    "fill=\"none\"".into()
                };
                svg.push_str(&format!("<path d=\"{path}\" {fill_attr} stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{dash_attr}/>"));
            }
            Draw::Dot {
                x,
                y,
                r,
                color,
                label,
            } => {
                if !x.is_finite() || !y.is_finite() {
                    continue;
                }
                let (px, py) = project(*x, *y, view, w, h, pad);
                if px < pad - 20.0 || px > w - pad + 20.0 || py < pad - 20.0 || py > h - pad + 20.0
                {
                    continue;
                }
                svg.push_str(&format!("<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"{r:.1}\" fill=\"{color}\" stroke=\"var(--panel)\" stroke-width=\"1.5\"/>"));
                if let Some(l) = label {
                    svg.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" font-weight=\"700\" fill=\"{color}\">{l}</text>", px + 8.0, py - 7.0));
                }
            }
        }
    }
    svg.push_str("</g></svg>");
    (svg, scene.errors)
}

fn nice_step(raw: f64) -> f64 {
    if raw <= 0.0 || !raw.is_finite() {
        return 1.0;
    }
    let mag = 10f64.powf(raw.log10().floor());
    let norm = raw / mag;
    let step = if norm <= 1.0 {
        1.0
    } else if norm <= 2.0 {
        2.0
    } else if norm <= 5.0 {
        5.0
    } else {
        10.0
    };
    step * mag
}

fn fmt_tick(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    if (r - r.round()).abs() < 1e-9 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r}")
    }
}

#[component]
pub fn StudioView(preset: Option<String>) -> Element {
    let ctx = use_context::<AppCtx>();
    let Some(p) = preset
        .as_deref()
        .and_then(data::preset)
        .or_else(|| data::presets().first())
    else {
        return rsx! { div { class: "page", div { class: "empty-panel", "No YAML presets found." } } };
    };
    let p: Preset = p.clone();
    let view = (p.view.x_min, p.view.x_max, p.view.y_min, p.view.y_max);
    let lines0: Vec<GraphLine> = parse_preset(&p);
    let sliders0: BTreeMap<String, f64> = lines0
        .iter()
        .filter_map(|l| l.slider.as_ref().map(|s| (s.name.clone(), s.value)))
        .collect();
    let mut sliders = use_signal(|| sliders0.clone());
    let mut playing = use_signal(|| p.autoplay);
    let mut dirs = use_signal(BTreeMap::<String, f64>::new);
    let mut custom = use_signal(String::new);
    let mut clock = use_signal(|| 0.0f64);
    let lines_anim = lines0.clone();

    // Animation loop (paused automatically when the view unmounts).
    use_future(move || {
        let lines_anim = lines_anim.clone();
        async move {
            loop {
                TimeoutFuture::new(33).await;
                if !playing() {
                    continue;
                }
                clock.set(clock() + 0.033);
                let mut map = sliders.write();
                let mut ds = dirs.write();
                for line in lines_anim.iter() {
                    if let Some(s) = &line.slider {
                        if s.speed <= 0.0 || !(s.animate || true) {
                            continue;
                        }
                        let cur = map.get(&s.name).copied().unwrap_or(s.value);
                        let dir = ds.entry(s.name.clone()).or_insert(1.0);
                        let delta = s.speed * 0.033 * (s.max - s.min).max(0.1) * 0.45 * *dir;
                        let mut nv = cur + delta;
                        if nv > s.max {
                            if s.looping {
                                nv = s.min;
                            } else {
                                nv = s.max;
                                *dir = -1.0;
                            }
                        } else if nv < s.min {
                            if s.looping {
                                nv = s.max;
                            } else {
                                nv = s.min;
                                *dir = 1.0;
                            }
                        }
                        map.insert(s.name.clone(), nv);
                    }
                }
            }
        }
    });

    let slider_vals = sliders();
    let mut all_lines = lines0.clone();
    let custom_txt = custom().trim().to_string();
    if !custom_txt.is_empty() {
        let item = PresetItem {
            id: "custom".into(),
            text: custom_txt,
            color: "#E44C8C".into(),
            line_width: 2.6,
            point_radius: 5.5,
            ..Default::default()
        };
        let parsed = parse_line(&item);
        all_lines.push(parsed);
    }
    let (svg, scene_errors) = render_scene_svg(&all_lines, &slider_vals, view, 760.0, 500.0, 34.0);

    let preset_options = data::presets().to_vec();
    let playing_now = playing();
    rsx! {
        div { class: "page studio-page",
            header { class: "quiz-builder-top",
                button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/library"), "← Library" }
                div { class: "eyebrow", "GRAPH STUDIO · PURE RUST EXPRESSION ENGINE" }
            }
            div { class: "studio-layout",
                aside { class: "studio-side panel",
                    div { class: "eyebrow", "RECIPE · YAML" }
                    select {
                        class: "preset-select",
                        onchange: move |e| ctx.navigate(&format!("#/studio/{}", e.value())),
                        for pr in preset_options.iter() {
                            option { value: "{pr.id}", selected: pr.id == p.id, "{pr.title}" }
                        }
                    }
                    h2 { "{p.title}" }
                    p { class: "muted small", "{p.blurb}" }
                    div { class: "expr-list",
                        for line in lines0.iter() {
                            div { class: "expr-line",
                                span { class: "expr-dot", style: "background:{line.color};" }
                                code { "{line.text}" }
                            }
                        }
                    }
                    for line in lines0.iter() {
                        if let Some(s) = &line.slider {
                            {
                                let label = line.text.split('=').next().unwrap_or("slider").trim().to_string();
                                let val = slider_vals.get(&s.name).copied().unwrap_or(s.value);
                                let name = s.name.clone();
                                let min = s.min;
                                let max = s.max;
                                let step = s.step;
                                let val_fmt = format!("{val:.3}");
                                rsx! {
                                    label { class: "studio-slider",
                                        span { strong { "{label}" } span { "{val_fmt}" } }
                                        input {
                                            r#type: "range", min: "{min}", max: "{max}", step: "{step}", value: "{val}",
                                            oninput: move |e| {
                                                let v = e.value().parse::<f64>().unwrap_or(val);
                                                let mut map = sliders.read().clone();
                                                map.insert(name.clone(), v);
                                                sliders.set(map);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "studio-custom",
                        span { class: "field-label", "Add a curve (pure Rust parser)" }
                        input {
                            class: "seed-input",
                            r#type: "text",
                            placeholder: "y = sin(x)  or  r = 2 cos(3 theta)",
                            value: "{custom}",
                            aria_invalid: if scene_errors.is_empty() { "false" } else { "true" },
                            oninput: move |e| custom.set(e.value()),
                        }
                        if !scene_errors.is_empty() {
                            div { class: "inline-error studio-error", role: "alert",
                                strong { "Expression error" }
                                for err in scene_errors.iter() {
                                    div { class: "studio-error-line", "{err}" }
                                }
                            }
                        }
                    }
                    div { class: "anim-controls-row",
                        button { class: "btn btn-primary btn-sm", onclick: move |_| playing.set(!playing()), if playing_now { "⏸ Pause" } else { "▶ Play" } }
                        button { class: "btn btn-ghost btn-sm", onclick: move |_| { sliders.set(sliders0.clone()); dirs.set(BTreeMap::new()); custom.set(String::new()); }, "Reset" }
                    }
                    div { class: "muted small", "Preset items: {p.items.len()} · sliders: {sliders0.len()} · drag sliders to update live" }
                }
                main { class: "studio-main panel",
                    div { class: "studio-host", dangerous_inner_html: "{svg}" }
                    div { class: "anim-readouts",
                        for (k, v) in slider_vals.iter() {
                            span { "{k} = {v:.3}" }
                        }
                    }
                }
            }
            footer { class: "source-note", "Recipe: " code { "data/presets.yaml" } " · engine: " code { "lattice_core::expr" } }
        }
    }
}

#[component]
pub fn LibraryView() -> Element {
    let ctx = use_context::<AppCtx>();
    let mut cat = use_signal(|| "All".to_string());
    let selected = cat();
    let presets = data::presets().to_vec();
    let lib_lede = format!(
        "{} real, rendered recipes — open any one in Studio and tune its sliders.",
        presets.len()
    );
    let cats: Vec<String> = {
        let mut c = vec!["All".to_string()];
        for p in presets.iter() {
            if !c.contains(&p.category) {
                c.push(p.category.clone());
            }
        }
        c
    };
    rsx! {
        div { class: "page library-page",
            header { class: "quiet-head",
                div {
                    div { class: "eyebrow", "RECIPE LIBRARY · YAML" }
                    h1 { "Curated worlds, " em { "editable live." } }
                    p { "{lib_lede}" }
                }
                div { class: "quiet-head-actions",
                    button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/studio/orbit"), "Open Graph Studio →" }
                }
            }
            div { class: "filter-row",
                for c in cats.clone() {
                    {
                        let cv = c.clone();
                        let active = c == selected;
                        rsx! {
                            button { class: if active { "cat-tab is-active" } else { "cat-tab" }, onclick: move |_| cat.set(cv.clone()), "{c}" }
                        }
                    }
                }
            }
            div { class: "library-grid",
                for p in presets.iter().filter(|p| selected == "All" || p.category == selected) {
                    {
                        let href = format!("#/studio/{}", p.id);
                        let lines: Vec<GraphLine> = parse_preset(p);
                        let s0: BTreeMap<String, f64> = lines.iter().filter_map(|l| l.slider.as_ref().map(|s| (s.name.clone(), s.value))).collect();
                        let view = (p.view.x_min, p.view.x_max, p.view.y_min, p.view.y_max);
                        let (svg, _) = render_scene_svg(&lines, &s0, view, 300.0, 170.0, 18.0);
                        rsx! {
                            a { class: "recipe-card", href: "{href}",
                                div { class: "recipe-preview", dangerous_inner_html: "{svg}" }
                                div { class: "recipe-body",
                                    span { class: "recipe-cat", "{p.category.to_uppercase()}" }
                                    h3 { "{p.title}" }
                                    p { "{p.short}" }
                                    span { class: "recipe-open", "Open in Studio →" }
                                }
                            }
                        }
                    }
                }
            }
            footer { class: "source-note", "Source: " code { "data/presets.yaml" } " (12 recipes)" }
        }
    }
}

fn lin3_term(coef: f64, var: &str) -> Option<(bool, String)> {
    if coef.abs() < 1e-9 {
        return None;
    }
    let abs = coef.abs();
    let body = if (abs - 1.0).abs() < 1e-9 {
        var.to_string()
    } else {
        format!("{abs:.2}{var}")
    };
    Some((coef < 0.0, body))
}

fn lin3(a: f64, b: f64, c: f64) -> String {
    let mut out = String::new();
    for (coef, var) in [(a, "x"), (b, "y"), (c, "z")] {
        let Some((neg, body)) = lin3_term(coef, var) else {
            continue;
        };
        if out.is_empty() {
            if neg {
                out.push('−');
            }
            out.push_str(&body);
        } else if neg {
            out.push_str(" − ");
            out.push_str(&body);
        } else {
            out.push_str(" + ");
            out.push_str(&body);
        }
    }
    if out.is_empty() {
        "0".into()
    } else {
        out
    }
}

fn p3(p: [f64; 3], yaw: f64, pitch: f64) -> (f64, f64, f64) {
    let cy = yaw.cos();
    let sy = yaw.sin();
    let cp = pitch.cos();
    let sp = pitch.sin();
    let x1 = p[0] * cy - p[1] * sy;
    let y1 = p[0] * sy + p[1] * cy;
    (
        330.0 + x1 * 82.0,
        250.0 - (p[2] * cp + y1 * sp) * 82.0,
        y1 * cp - p[2] * sp,
    )
}

fn arrow3(svg: &mut String, from: (f64, f64, f64), to: (f64, f64, f64), color: &str, width: f64) {
    let (ax, ay, _) = from;
    let (bx, by, _) = to;
    let dx = bx - ax;
    let dy = by - ay;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1.5 {
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let head = (len * 0.24).clamp(8.0, 14.0);
    let bx2 = bx - ux * head;
    let by2 = by - uy * head;
    let wing = head * 0.46;
    let p1 = (bx - uy * wing, by + ux * wing);
    let p2 = (bx + uy * wing, by - ux * wing);
    svg.push_str(&format!(
        "<line x1=\"{ax:.1}\" y1=\"{ay:.1}\" x2=\"{bx2:.1}\" y2=\"{by2:.1}\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\"/>\
         <polygon points=\"{bx:.1},{by:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{color}\"/>",
        p1.0, p1.1, p2.0, p2.1
    ));
}

fn render_3d_svg(m: &[f64; 9], yaw: f64, pitch: f64) -> String {
    let mul = |v: [f64; 3]| -> [f64; 3] {
        [
            m[0] * v[0] + m[1] * v[1] + m[2] * v[2],
            m[3] * v[0] + m[4] * v[1] + m[5] * v[2],
            m[6] * v[0] + m[7] * v[1] + m[8] * v[2],
        ]
    };
    let proj = |v: [f64; 3]| p3(v, yaw, pitch);
    let mut svg = String::new();
    // Ground grid on z = 0.
    for k in -2..=2 {
        let kf = k as f64;
        let a = proj([kf, -2.0, 0.0]);
        let b = proj([kf, 3.0, 0.0]);
        svg.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--line)\" stroke-width=\"1\"/>",
            a.0, a.1, b.0, b.1
        ));
        let c = proj([-2.0, kf, 0.0]);
        let d = proj([3.0, kf, 0.0]);
        svg.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--line)\" stroke-width=\"1\"/>",
            c.0, c.1, d.0, d.1
        ));
    }
    let verts = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
        [0.0, 1.0, 1.0],
    ];
    let edges = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    let faces: [&[usize]; 6] = [
        &[0, 1, 2, 3],
        &[4, 5, 6, 7],
        &[0, 1, 5, 4],
        &[2, 3, 7, 6],
        &[1, 2, 6, 5],
        &[0, 3, 7, 4],
    ];
    // Original axes and ghost cube.
    for (end, color) in [
        ([2.2, 0.0, 0.0], "rgba(217,83,43,0.42)"),
        ([0.0, 2.2, 0.0], "rgba(14,158,123,0.42)"),
        ([0.0, 0.0, 2.2], "rgba(59,99,246,0.42)"),
    ] {
        let a = proj([0.0, 0.0, 0.0]);
        let b = proj(end);
        svg.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{color}\" stroke-width=\"1.2\" stroke-dasharray=\"4 5\"/>",
            a.0, a.1, b.0, b.1
        ));
    }
    for &(a, b) in &edges {
        let pa = proj(verts[a]);
        let pb = proj(verts[b]);
        svg.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.2\" stroke-dasharray=\"4 4\"/>",
            pa.0, pa.1, pb.0, pb.1
        ));
    }
    let tv: Vec<[f64; 3]> = verts.iter().map(|&v| mul(v)).collect();
    let tvp: Vec<(f64, f64, f64)> = tv.iter().map(|&v| proj(v)).collect();
    for face in faces {
        let pts = face
            .iter()
            .map(|&i| format!("{:.1},{:.1}", tvp[i].0, tvp[i].1))
            .collect::<Vec<_>>()
            .join(" ");
        svg.push_str(&format!(
            "<polygon points=\"{pts}\" fill=\"color-mix(in srgb, var(--accent) 15%, transparent)\" stroke=\"color-mix(in srgb, var(--accent) 36%, transparent)\" stroke-width=\"1\"/>"
        ));
    }
    for &(a, b) in &edges {
        let pa = tvp[a];
        let pb = tvp[b];
        svg.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--accent)\" stroke-width=\"1.8\" stroke-linecap=\"round\"/>",
            pa.0, pa.1, pb.0, pb.1
        ));
    }
    let o = proj([0.0, 0.0, 0.0]);
    let ex = proj(mul([1.0, 0.0, 0.0]));
    let ey = proj(mul([0.0, 1.0, 0.0]));
    let ez = proj(mul([0.0, 0.0, 1.0]));
    arrow3(&mut svg, o, ex, "var(--coral)", 3.0);
    arrow3(&mut svg, o, ey, "var(--emerald)", 3.0);
    arrow3(&mut svg, o, ez, "#3B63F6", 3.0);
    svg.push_str(&format!(
        "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"var(--ink)\"/>",
        o.0, o.1
    ));
    svg.push_str("<text x=\"20\" y=\"30\" font-size=\"11\" fill=\"var(--muted)\">3D linear map · drag orbit sliders · original cube dashed, transformed cube solid</text>");
    format!(
        "<svg viewBox=\"0 0 660 500\" class=\"anim-svg\" xmlns=\"http://www.w3.org/2000/svg\"><rect width=\"660\" height=\"500\" rx=\"14\" fill=\"var(--paper)\"/>{svg}</svg>"
    )
}

fn det3_arr(m: &[f64; 9]) -> f64 {
    m[0] * (m[4] * m[8] - m[5] * m[7]) - m[1] * (m[3] * m[8] - m[5] * m[6])
        + m[2] * (m[3] * m[7] - m[4] * m[6])
}

const PRESETS_3D: [(&str, [f64; 9]); 9] = [
    (
        "Rotate 90° z",
        [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
    ),
    (
        "Rotate 90° x",
        [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0],
    ),
    (
        "Rotate 90° y",
        [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
    ),
    (
        "Rotate 45° z",
        [
            std::f64::consts::FRAC_1_SQRT_2,
            -std::f64::consts::FRAC_1_SQRT_2,
            0.0,
            std::f64::consts::FRAC_1_SQRT_2,
            std::f64::consts::FRAC_1_SQRT_2,
            0.0,
            0.0,
            0.0,
            1.0,
        ],
    ),
    (
        "Shear x by y,z",
        [1.0, 1.0, 0.5, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
    ),
    (
        "Stretch 2×1.5×0.5",
        [2.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 0.5],
    ),
    ("Reflect xy", [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0]),
    (
        "Project onto xy",
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
    ),
    (
        "Stretch z ×2",
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 2.0],
    ),
];

#[component]
pub fn TransformView() -> Element {
    let ctx = use_context::<AppCtx>();
    let mut space3d = use_signal(|| false);
    let mut a_s = use_signal(|| 1.5f64);
    let mut b_s = use_signal(|| 0.5f64);
    let mut c_s = use_signal(|| 0.25f64);
    let mut d_s = use_signal(|| 1.25f64);
    let mut m3_s = use_signal(|| [1.15f64, 0.35, 0.15, 0.0, 0.95, 0.35, 0.25, 0.0, 1.25]);
    let mut yaw_s = use_signal(|| -0.68f64);
    let mut pitch_s = use_signal(|| 0.48f64);
    let (a, b, c, d) = (a_s(), b_s(), c_s(), d_s());
    let det = a * d - b * c;
    let tr = a + d;
    let disc = tr * tr - 4.0 * det;
    let (eig, kind): (String, String) = if det.abs() < 1e-9 {
        (
            "one zero eigenvalue".to_string(),
            "Collapses area to a line (singular)".to_string(),
        )
    } else if disc >= 0.0 {
        (
            format!(
                "λ = {:.2}, {:.2}",
                (tr + disc.sqrt()) / 2.0,
                (tr - disc.sqrt()) / 2.0
            ),
            if det < 0.0 {
                "Reflection-like orientation flip".to_string()
            } else {
                "Real stretch / shear".to_string()
            },
        )
    } else {
        (
            format!("{:.2} ± {:.2}i", tr / 2.0, (-disc).sqrt() / 2.0),
            "Rotation + scaling".to_string(),
        )
    };
    let area_scale = format!("{:.2}", det.abs());
    let formula = format!("T(x, y) = ({:.2}x {:+.2}y, {:.2}x {:+.2}y)", a, b, c, d);
    let cx = 330.0;
    let cy = 250.0;
    let sc = 46.0;
    let mut svg = String::new();
    for i in -3..=3 {
        let t = i as f64;
        let p1 = (cx + (a * t + b * -3.0) * sc, cy - (c * t + d * -3.0) * sc);
        let p2 = (cx + (a * t + b * 3.0) * sc, cy - (c * t + d * 3.0) * sc);
        svg.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--line)\" stroke-width=\"1\"/>", p1.0, p1.1, p2.0, p2.1));
        let q1 = (cx + (a * -3.0 + b * t) * sc, cy - (c * -3.0 + d * t) * sc);
        let q2 = (cx + (a * 3.0 + b * t) * sc, cy - (c * 3.0 + d * t) * sc);
        svg.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--line)\" stroke-width=\"1\"/>", q1.0, q1.1, q2.0, q2.1));
    }
    svg.push_str(&format!("<line x1=\"20\" y1=\"{cy}\" x2=\"640\" y2=\"{cy}\" stroke=\"var(--line-strong)\" stroke-width=\"1.2\"/><line x1=\"{cx}\" y1=\"20\" x2=\"{cx}\" y2=\"480\" stroke=\"var(--line-strong)\" stroke-width=\"1.2\"/>"));
    let orig = [(cx, cy), (cx + sc, cy), (cx + sc, cy - sc), (cx, cy - sc)];
    let ostr = orig
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    svg.push_str(&format!("<polygon points=\"{ostr}\" fill=\"none\" stroke=\"var(--line-strong)\" stroke-width=\"1.4\" stroke-dasharray=\"4 4\"/>"));
    let pts = [
        (cx, cy),
        (cx + a * sc, cy - c * sc),
        (cx + (a + b) * sc, cy - (c + d) * sc),
        (cx + b * sc, cy - d * sc),
    ];
    let pstr = pts
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    svg.push_str(&format!("<polygon points=\"{pstr}\" fill=\"color-mix(in srgb, var(--accent) 20%, transparent)\" stroke=\"var(--accent)\" stroke-width=\"2.4\"/>"));
    svg.push_str(&format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--coral)\" stroke-width=\"3.2\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"var(--coral)\"/>", cx + a * sc, cy - c * sc, cx + a * sc, cy - c * sc));
    svg.push_str(&format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--emerald)\" stroke-width=\"3.2\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"var(--emerald)\"/>", cx + b * sc, cy - d * sc, cx + b * sc, cy - d * sc));
    let svg2 = format!("<svg viewBox=\"0 0 660 500\" class=\"anim-svg\" xmlns=\"http://www.w3.org/2000/svg\"><rect width=\"660\" height=\"500\" rx=\"14\" fill=\"var(--paper)\"/>{svg}</svg>");

    let m3 = m3_s();
    let dem = det3_arr(&m3);
    let trm = m3[0] + m3[4] + m3[8];
    let orient3 = if dem > 1e-9 {
        "preserved"
    } else if dem < -1e-9 {
        "flipped"
    } else {
        "collapsed"
    };
    let orient3_note = if dem < -1e-9 {
        "mirror image in 3D"
    } else if dem > 1e-9 {
        "right-handed"
    } else {
        "squashed to a plane/line"
    };
    let vol3 = format!("{:.2}", dem.abs());
    let det3_txt = format!("{dem:.2}");
    let tr3_txt = format!("{trm:.2}");
    let formula3 = format!(
        "T(x, y, z) = ({}, {}, {})",
        lin3(m3[0], m3[1], m3[2]),
        lin3(m3[3], m3[4], m3[5]),
        lin3(m3[6], m3[7], m3[8])
    );
    let svg_doc = if space3d() {
        render_3d_svg(&m3, yaw_s(), pitch_s())
    } else {
        svg2
    };

    rsx! {
        div { class: "page transform-page",
            header { class: "quiet-head",
                div {
                    div { class: "eyebrow", "TRANSFORM LAB · LIVE 2×2 & 3×3 LINEAR MAPS" }
                    h1 { "See the matrix " em { "move the plane — or space." } }
                    p { "Edit 2×2 entries for the plane, or switch to 3D space for examples with a cube, basis vectors and determinant/volume readouts." }
                }
                div { class: "quiet-head-actions",
                    button { class: "btn btn-ghost", onclick: move |_| ctx.navigate("#/studio/orbit"), "Graph Studio →" }
                }
            }
            div { class: "transform-layout",
                div { class: "panel transform-stage",
                    div { class: "studio-host", dangerous_inner_html: "{svg_doc}" }
                }
                aside { class: "panel transform-side",
                    div { class: "space-switch-rs",
                        button { class: if space3d() { "btn btn-ghost btn-sm" } else { "btn btn-primary btn-sm" }, onclick: move |_| space3d.set(false), "2D plane" }
                        button { class: if space3d() { "btn btn-primary btn-sm" } else { "btn btn-ghost btn-sm" }, onclick: move |_| space3d.set(true), "3D space" }
                    }
                    if !space3d() {
                        div { class: "eyebrow", "MATRIX A · 2 × 2" }
                        div { class: "matrix-edit",
                            input { r#type: "number", step: "0.1", value: "{a}", oninput: move |e| a_s.set(e.value().parse().unwrap_or(0.0)) }
                            input { r#type: "number", step: "0.1", value: "{b}", oninput: move |e| b_s.set(e.value().parse().unwrap_or(0.0)) }
                            input { r#type: "number", step: "0.1", value: "{c}", oninput: move |e| c_s.set(e.value().parse().unwrap_or(0.0)) }
                            input { r#type: "number", step: "0.1", value: "{d}", oninput: move |e| d_s.set(e.value().parse().unwrap_or(0.0)) }
                        }
                        div { class: "preset-buttons",
                            button { class: "btn btn-ghost btn-sm", onclick: move |_| { a_s.set(0.0); b_s.set(-1.0); c_s.set(1.0); d_s.set(0.0); }, "Rotate 90°" }
                            button { class: "btn btn-ghost btn-sm", onclick: move |_| { a_s.set(1.0); b_s.set(1.0); c_s.set(0.0); d_s.set(1.0); }, "Shear x" }
                            button { class: "btn btn-ghost btn-sm", onclick: move |_| { a_s.set(1.0); b_s.set(0.0); c_s.set(1.0); d_s.set(1.0); }, "Shear y" }
                            button { class: "btn btn-ghost btn-sm", onclick: move |_| { a_s.set(2.0); b_s.set(0.0); c_s.set(0.0); d_s.set(0.5); }, "Stretch" }
                            button { class: "btn btn-ghost btn-sm", onclick: move |_| { a_s.set(0.0); b_s.set(1.0); c_s.set(1.0); d_s.set(0.0); }, "Reflect y=x" }
                            button { class: "btn btn-ghost btn-sm", onclick: move |_| { a_s.set(0.5); b_s.set(0.5); c_s.set(0.5); d_s.set(0.5); }, "Projection" }
                        }
                        div { class: "readout-list",
                            div { span { "determinant" } strong { "{det:.2}" } }
                            div { span { "trace" } strong { "{tr:.2}" } }
                            div { span { "eigenvalues" } strong { "{eig}" } }
                            div { span { "area scale" } strong { "{area_scale}" } }
                            div { span { "classification" } strong { "{kind}" } }
                        }
                        div { class: "muted small", "Formula: {formula}" }
                    } else {
                        div { class: "eyebrow", "MATRIX A · 3 × 3" }
                        div { class: "matrix-edit matrix-edit3",
                            for (ci, label) in ["a11", "a12", "a13", "a21", "a22", "a23", "a31", "a32", "a33"].iter().enumerate() {
                                input {
                                    r#type: "number",
                                    step: "0.1",
                                    aria_label: "{label}",
                                    value: format!("{:.2}", m3[ci]),
                                    oninput: move |e| {
                                        let mut next = m3_s();
                                        next[ci] = e.value().parse().unwrap_or(0.0);
                                        m3_s.set(next);
                                    },
                                }
                            }
                        }
                        div { class: "eyebrow", "3D MAPS & EXAMPLES" }
                        div { class: "preset-buttons",
                            for (name, preset) in PRESETS_3D.iter() {
                                button {
                                    class: "btn btn-ghost btn-sm",
                                    onclick: move |_| m3_s.set(*preset),
                                    "{name}"
                                }
                            }
                        }
                        div { class: "readout-list",
                            div { span { "determinant" } strong { "{det3_txt}" } }
                            div { span { "trace" } strong { "{tr3_txt}" } }
                            div { span { "orientation" } strong { "{orient3} · {orient3_note}" } }
                            div { span { "volume scale" } strong { "{vol3}" } }
                        }
                        div { class: "muted small", "{formula3}" }
                        label { class: "muted small", "Orbit yaw "
                            input { r#type: "range", min: "-3.14", max: "3.14", step: "0.02", value: "{yaw_s()}", oninput: move |e| yaw_s.set(e.value().parse().unwrap_or(-0.68)) }
                        }
                        label { class: "muted small", "Orbit pitch "
                            input { r#type: "range", min: "-0.12", max: "1.25", step: "0.02", value: "{pitch_s()}", oninput: move |e| pitch_s.set(e.value().parse().unwrap_or(0.48)) }
                        }
                        div { class: "muted small", "Examples: rotate, shear, stretch, reflect (det < 0 flips orientation) and project (det = 0 collapses the cube's volume). Drag via orbit sliders to inspect the 3D cube." }
                    }
                }
            }
        }
    }
}
