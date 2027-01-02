//! Graph Lab — interactive planar graph editor with draggable vertices,
//! add/delete vertices, click-click edges, faces, dual graph and live Euler.

use super::{has_modal_open, pointer_client, svg_shell, view_point, LabAnimFold};
use dioxus::prelude::*;
use mathnx_content::lab_math::{analyze_graph, clamp};
use mathnx_content::labs::LabTask;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

const W: f64 = 720.0;
const H: f64 = 470.0;
const FACE_COLORS: [&str; 7] = [
    "#0E9E7B", "#3B63F6", "#D6820B", "#7A54E8", "#C0266D", "#0E8FA8", "#D9532B",
];

#[derive(Clone, Debug, PartialEq)]
struct GVertex {
    id: usize,
    x: f64,
    y: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct GraphState {
    vertices: Vec<GVertex>,
    edges: Vec<(usize, usize)>,
    next_id: usize,
    preset: String,
    show_faces: bool,
    show_dual: bool,
    selected: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct DragPtr {
    id: usize,
    start_x: f64,
    start_y: f64,
    off_x: f64,
    off_y: f64,
    moved: bool,
}

fn preset_label(key: &str) -> &'static str {
    match key {
        "cube" => "Cube",
        "cycle" => "C₅",
        "k4" => "K₄",
        "octahedron" => "Octahedron",
        "wheel" => "Wheel W₇",
        "tree" => "Tree",
        "single" => "Single vertex",
        _ => "Custom",
    }
}

fn preset_def(key: &str) -> (Vec<(f64, f64)>, Vec<(usize, usize)>) {
    match key {
        "cube" => (
            vec![
                (170.0, 85.0),
                (550.0, 85.0),
                (550.0, 385.0),
                (170.0, 385.0),
                (255.0, 150.0),
                (465.0, 150.0),
                (465.0, 320.0),
                (255.0, 320.0),
            ],
            vec![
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
            ],
        ),
        "cycle" => (
            vec![
                (360.0, 85.0),
                (498.0, 185.0),
                (450.0, 347.0),
                (270.0, 347.0),
                (222.0, 185.0),
            ],
            vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 0)],
        ),
        "k4" => (
            vec![
                (360.0, 75.0),
                (195.0, 385.0),
                (525.0, 385.0),
                (360.0, 265.0),
            ],
            vec![(0, 1), (1, 2), (2, 0), (0, 3), (1, 3), (2, 3)],
        ),
        "octahedron" => (
            vec![
                (360.0, 55.0),
                (155.0, 405.0),
                (565.0, 405.0),
                (360.0, 250.0),
                (305.0, 190.0),
                (415.0, 190.0),
            ],
            vec![
                (0, 1),
                (1, 2),
                (2, 0),
                (3, 4),
                (4, 5),
                (5, 3),
                (0, 4),
                (0, 5),
                (1, 4),
                (1, 3),
                (2, 5),
                (2, 3),
            ],
        ),
        "wheel" => (
            vec![
                (360.0, 230.0),
                (500.0, 230.0),
                (430.0, 351.0),
                (290.0, 351.0),
                (220.0, 230.0),
                (290.0, 109.0),
                (430.0, 109.0),
            ],
            vec![
                (0, 1),
                (0, 2),
                (0, 3),
                (0, 4),
                (0, 5),
                (0, 6),
                (1, 2),
                (2, 3),
                (3, 4),
                (4, 5),
                (5, 6),
                (6, 1),
            ],
        ),
        "tree" => (
            vec![
                (360.0, 75.0),
                (235.0, 190.0),
                (485.0, 190.0),
                (160.0, 350.0),
                (300.0, 350.0),
                (420.0, 350.0),
                (560.0, 350.0),
            ],
            vec![(0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (2, 6)],
        ),
        "single" => (vec![(360.0, 230.0)], vec![]),
        _ => preset_def("cube"),
    }
}

fn load_preset(key: &str, show_faces: bool, show_dual: bool) -> GraphState {
    let (pts, edges) = preset_def(key);
    let vertices: Vec<GVertex> = pts
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| GVertex { id: i + 1, x, y })
        .collect();
    let edges = edges.into_iter().map(|(a, b)| (a + 1, b + 1)).collect();
    let next_id = vertices.len() + 1;
    GraphState {
        vertices,
        edges,
        next_id,
        preset: key.to_string(),
        show_faces,
        show_dual,
        selected: None,
    }
}

fn toggle_edge(state: &mut GraphState, a: usize, b: usize) {
    if let Some(pos) = state
        .edges
        .iter()
        .position(|&(x, y)| (x == a && y == b) || (x == b && y == a))
    {
        state.edges.remove(pos);
    } else {
        state.edges.push((a, b));
    }
}

fn remove_selected(state: &mut GraphState) {
    if let Some(sel) = state.selected.take() {
        state.vertices.retain(|v| v.id != sel);
        state.edges.retain(|&(a, b)| a != sel && b != sel);
        state.preset = "custom".into();
    }
}

fn preset_for_task(id: &str) -> Option<&'static str> {
    match id {
        "graphs-euler-1" | "graphs-platonic-1" => Some("cube"),
        "graphs-euler-4" | "graphs-faces-2" => Some("tree"),
        "graphs-euler-5" | "graphs-platonic-3" | "graphs-platonic-6" | "graphs-faces-5" => {
            Some("octahedron")
        }
        "graphs-platonic-2" | "graphs-faces-1" => Some("k4"),
        "graphs-faces-6" => Some("wheel"),
        _ => None,
    }
}

#[component]
pub fn GraphsWorkbench(active_task: Signal<Option<LabTask>>) -> Element {
    let mut gs = use_signal(|| load_preset("cube", true, false));
    let mut ptr = use_signal(|| Option::<DragPtr>::None);

    let mut gs_eff = gs;
    let mut ptr_eff = ptr;
    use_effect(move || {
        let id_opt = active_task.read().as_ref().map(|t| t.id.clone());
        if let Some(id) = id_opt {
            if let Some(key) = preset_for_task(&id) {
                let cur = gs_eff.peek().clone();
                gs_eff.set(load_preset(key, cur.show_faces, cur.show_dual));
                ptr_eff.set(None);
            }
        }
    });

    // Delete/Backspace removes the selected vertex.
    let key_guard = use_hook(move || {
        Rc::new(crate::api::listen_keydown(
            move |ev: web_sys::KeyboardEvent| {
                if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                    return;
                }
                let key = ev.key();
                if key != "Delete" && key != "Backspace" {
                    return;
                }
                if has_modal_open() || super::active_text_input() {
                    return;
                }
                let state = gs();
                if state.selected.is_none() {
                    return;
                }
                ev.prevent_default();
                let mut next = state;
                remove_selected(&mut next);
                gs.set(next);
            },
        ))
    });
    use_drop({
        let guard = key_guard.clone();
        move || drop(guard)
    });

    let st = gs();
    let id_to_idx: HashMap<usize, usize> = st
        .vertices
        .iter()
        .enumerate()
        .map(|(i, v)| (v.id, i))
        .collect();
    let pts: Vec<(f64, f64)> = st.vertices.iter().map(|v| (v.x, v.y)).collect();
    let idx_edges: Vec<(usize, usize)> = st
        .edges
        .iter()
        .filter_map(|&(a, b)| Some((*id_to_idx.get(&a)?, *id_to_idx.get(&b)?)))
        .collect();
    let analysis = analyze_graph(&pts, &idx_edges);
    let has_crossings = analysis.has_crossings();
    let bounded = analysis.bounded_faces();

    let mut g = String::new();
    let _ = write!(
        g,
        "<rect x=\"0\" y=\"0\" width=\"{W}\" height=\"{H}\" fill=\"var(--paper)\"/>"
    );
    let mut dx = 40.0;
    while dx < W {
        let mut dy = 40.0;
        while dy < H {
            let _ = write!(
                g,
                "<circle cx=\"{dx}\" cy=\"{dy}\" r=\"1.1\" fill=\"var(--line-strong)\" opacity=\".45\"/>"
            );
            dy += 40.0;
        }
        dx += 40.0;
    }
    // faces
    if st.show_faces {
        for (i, f) in bounded.iter().enumerate() {
            let color = FACE_COLORS[i % FACE_COLORS.len()];
            let poly: Vec<String> = f
                .cycle
                .iter()
                .filter_map(|&vi| st.vertices.get(vi))
                .map(|p| format!("{:.1},{:.1}", p.x, p.y))
                .collect();
            let num = f.num.unwrap_or(i + 1);
            let _ = write!(
                g,
                "<polygon points=\"{}\" fill=\"{color}\" fill-opacity=\".17\" stroke=\"{color}\" stroke-opacity=\".38\" stroke-width=\"1.4\" stroke-linejoin=\"round\"/>",
                poly.join(" ")
            );
            let _ = write!(
                g,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"12\" fill=\"var(--paper)\" fill-opacity=\".86\" stroke=\"{color}\" stroke-width=\"1.4\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"gr-face-label\" style=\"fill:{color}\">F{num}</text>",
                f.centroid.0,
                f.centroid.1,
                f.centroid.0,
                f.centroid.1 + 4.0
            );
        }
    }
    // dual graph
    if st.show_dual {
        for &(f1, f2) in &analysis.dual_edges {
            if let (Some(a), Some(b)) = (analysis.faces.get(f1), analysis.faces.get(f2)) {
                if a.bounded && b.bounded {
                    let _ = write!(
                        g,
                        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#0E9E7B\" stroke-width=\"2\" stroke-dasharray=\"4 4\" opacity=\".85\"/>",
                        a.centroid.0, a.centroid.1, b.centroid.0, b.centroid.1
                    );
                }
            }
        }
        for f in bounded.iter() {
            let _ = write!(
                g,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"#0E9E7B\" stroke=\"var(--paper)\" stroke-width=\"1.8\"/>",
                f.centroid.0, f.centroid.1
            );
        }
    }
    // edges
    for &(ai, bi) in &analysis.edge_ends {
        if let (Some(va), Some(vb)) = (st.vertices.get(ai), st.vertices.get(bi)) {
            let incident = st
                .selected
                .map(|sel| va.id == sel || vb.id == sel)
                .unwrap_or(false);
            let _ = write!(
                g,
                "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\"/>",
                va.x,
                va.y,
                vb.x,
                vb.y,
                if incident { "#C0266D" } else { "var(--ink)" },
                if incident { 3.4 } else { 2.8 }
            );
        }
    }
    // vertices
    for (i, v) in st.vertices.iter().enumerate() {
        let sel = st.selected == Some(v.id);
        if sel {
            let _ = write!(
                g,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"19\" fill=\"none\" stroke=\"#C0266D\" stroke-width=\"2\" stroke-dasharray=\"4 4\" opacity=\".7\"/>",
                v.x, v.y
            );
        }
        let _ = write!(
            g,
            "<g class=\"gr-vertex\" data-id=\"{}\" style=\"cursor:grab\"><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"13.5\" fill=\"{}\" stroke=\"{}\" stroke-width=\"2.8\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"gr-v-label\" style=\"fill:{}\">{}</text></g>",
            v.id,
            v.x,
            v.y,
            if sel { "#C0266D" } else { "var(--panel)" },
            if sel { "#C0266D" } else { "var(--ink)" },
            v.x,
            v.y + 4.2,
            if sel { "#fff" } else { "var(--ink)" },
            i + 1
        );
    }
    if analysis.n > 0 {
        g.push_str("<g transform=\"translate(18, 16)\"><rect width=\"132\" height=\"28\" rx=\"14\" fill=\"var(--panel)\" stroke=\"var(--line-strong)\"/><text x=\"66\" y=\"18.5\" text-anchor=\"middle\" class=\"gr-badge\">outer face F₀ counts 1</text></g>");
    }
    if analysis.n == 0 {
        let _ = write!(
            g,
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" class=\"lab-svg-title\">Empty canvas — add a vertex or choose a preset.</text>",
            W / 2.0,
            H / 2.0
        );
    }
    if has_crossings {
        let _ = write!(
            g,
            "<g transform=\"translate({}, 14)\"><rect width=\"370\" height=\"32\" rx=\"12\" fill=\"var(--coral-soft)\" stroke=\"var(--coral)\"/><text x=\"185\" y=\"21\" text-anchor=\"middle\" class=\"gr-warn\">Edges cross — drag vertices apart to redraw the planar map.</text></g>",
            W / 2.0 - 185.0
        );
    }
    if let Some(sel_id) = st.selected {
        if let Some((vi, v)) = st.vertices.iter().enumerate().find(|(_, v)| v.id == sel_id) {
            let bx = clamp(v.x - 105.0, 12.0, W - 220.0);
            let by = clamp(v.y + 24.0, 20.0, H - 34.0);
            let _ = write!(
                g,
                "<g transform=\"translate({bx:.1}, {by:.1})\"><rect width=\"212\" height=\"26\" rx=\"9\" fill=\"var(--panel)\" stroke=\"var(--line-strong)\"/><text x=\"106\" y=\"17\" text-anchor=\"middle\" class=\"gr-badge\">vertex {} selected · click another to link</text></g>",
                vi + 1
            );
        }
    }
    let svg_doc = svg_shell("gr-svg", 720, 470, &g);

    let euler_line = if analysis.n == 0 {
        "Add at least one vertex to start.".to_string()
    } else if analysis.is_connected {
        format!(
            "V − E + F = {} − {} + {} = {}{}",
            analysis.n,
            analysis.edge_count,
            analysis.face_count,
            analysis.euler,
            if !has_crossings && analysis.euler == 2 {
                " ✓"
            } else {
                ""
            }
        )
    } else {
        format!(
            "V − E + F = {} − {} + {} = {} = 1 + C = {} (C = {} components)",
            analysis.n,
            analysis.edge_count,
            analysis.face_count,
            analysis.euler,
            1 + analysis.comp_count,
            analysis.comp_count
        )
    };
    let ok = analysis.n > 0 && !has_crossings && analysis.is_connected && analysis.euler == 2;
    let warn = has_crossings || (analysis.n > 0 && !analysis.is_connected);
    let euler_class = if ok {
        "gr-euler is-ok"
    } else if warn {
        "gr-euler is-warn"
    } else {
        "gr-euler"
    };
    let euler_note = if ok {
        format!(
            "Connected planar drawing — Euler holds · 0 crossings · {} face(s) bounded",
            analysis.bounded_count()
        )
    } else if has_crossings {
        format!("{} crossing pair(s) — crossing edges are not a planar drawing; V − E + F may not equal 2 until you uncross them.", analysis.crossings.len())
    } else if analysis.n == 0 {
        String::new()
    } else {
        "Euler’s formula generalises to 1 + C for C components — connect the pieces to get 2."
            .into()
    };
    let face_list = bounded
        .iter()
        .map(|f| format!("F{}: {} sides", f.num.unwrap_or(0), f.cycle.len()))
        .collect::<Vec<_>>()
        .join(" · ");
    let face_list = if face_list.is_empty() {
        "none".into()
    } else {
        face_list
    };
    let face_fact = format!(
        "{} total = {} bounded + 1 outer",
        analysis.face_count,
        analysis.bounded_count()
    );
    let degs: Vec<String> = analysis.adj.iter().map(|l| l.len().to_string()).collect();
    let deg_text = if analysis.n > 0 {
        format!("{} = 2E = 2·{} ✓", analysis.degree_sum, analysis.edge_count)
    } else {
        "—".into()
    };
    let deg_small = if analysis.n > 0 {
        format!(
            "degrees: {} · max {} · min {}",
            degs.join(", "),
            analysis.adj.iter().map(|l| l.len()).max().unwrap_or(0),
            analysis.adj.iter().map(|l| l.len()).min().unwrap_or(0)
        )
    } else {
        "no vertices yet".into()
    };
    let dual_fact = format!(
        "V* = F = {} · E* = E = {} · F* = V = {}",
        analysis.face_count, analysis.edge_count, analysis.n
    );
    let dual_small = if st.show_dual {
        "dual edges drawn between adjacent bounded faces"
    } else {
        "turn on “Dual” to see dashed dual edges"
    };
    let preset_fact = preset_label(&st.preset).to_string();
    let preset_small = if analysis.is_connected && !has_crossings {
        format!(
            "planar connected · {} faces · {} crossings",
            analysis.bounded_count() + 1,
            analysis.crossings.len()
        )
    } else {
        "drag, link and reshape freely".into()
    };
    let chip_extra = if has_crossings {
        Some(("chip coral".to_string(), "crossings!".to_string()))
    } else if analysis.n > 0 && !analysis.is_connected {
        Some((
            "chip coral".to_string(),
            format!("{} components", analysis.comp_count),
        ))
    } else {
        None
    };
    let presets = [
        "cube",
        "cycle",
        "k4",
        "octahedron",
        "wheel",
        "tree",
        "single",
    ];

    let find_vertex = |state: &GraphState, px: f64, py: f64| -> Option<usize> {
        let mut best: Option<usize> = None;
        let mut bd = 24.0f64;
        for v in &state.vertices {
            let d = ((v.x - px).powi(2) + (v.y - py).powi(2)).sqrt();
            if d < bd {
                bd = d;
                best = Some(v.id);
            }
        }
        best
    };

    rsx! {
        section { class: "lab-stage graph-lab-stage",
            div { class: "lab-stage-head",
                div { div { class: "eyebrow", "PLANAR GRAPH STUDIO · LIVE" } h3 { "Build a planar graph — watch " em { "V − E + F = 2" } } }
                div { class: "stage-chips", id: "gr-chips",
                    span { class: "chip green", "V = {analysis.n}" }
                    span { class: "chip blue", "E = {analysis.edge_count}" }
                    span { class: "chip amber", "F = {analysis.face_count}" }
                    if let Some((cls, txt)) = &chip_extra {
                        span { class: "{cls}", "{txt}" }
                    }
                }
            }
            div {
                class: "lab-canvas-wrap graph-canvas",
                id: "gr-stage",
                onpointerdown: move |evt: PointerEvent| {
                    let (cxp, cyp) = pointer_client(&evt);
                    let Some((px, py)) = view_point(cxp, cyp, "gr-svg", W, H) else { return };
                    let state = gs();
                    if let Some(id) = find_vertex(&state, px, py) {
                        let v = state.vertices.iter().find(|v| v.id == id).unwrap();
                        evt.prevent_default();
                        ptr.set(Some(DragPtr { id, start_x: px, start_y: py, off_x: px - v.x, off_y: py - v.y, moved: false }));
                    } else if state.selected.is_some() {
                        let mut next = state;
                        next.selected = None;
                        gs.set(next);
                    }
                },
                onpointermove: move |evt: PointerEvent| {
                    if let Some(p) = ptr() {
                        let (cxp, cyp) = pointer_client(&evt);
                        let Some((px, py)) = view_point(cxp, cyp, "gr-svg", W, H) else { return };
                        let mut np = p;
                        if !np.moved && ((px - p.start_x).powi(2) + (py - p.start_y).powi(2)).sqrt() > 4.0 {
                            np.moved = true;
                        }
                        if np.moved {
                            evt.prevent_default();
                            let mut state = gs();
                            if let Some(v) = state.vertices.iter_mut().find(|v| v.id == p.id) {
                                v.x = clamp(px - p.off_x, 34.0, W - 34.0);
                                v.y = clamp(py - p.off_y, 48.0, H - 34.0);
                            }
                            state.preset = "custom".into();
                            gs.set(state);
                            ptr.set(Some(np));
                        } else {
                            ptr.set(Some(np));
                        }
                    }
                },
                onpointerup: move |evt: PointerEvent| {
                    if let Some(p) = ptr.take() {
                        if !p.moved {
                            let _ = evt;
                            let mut state = gs();
                            if let Some(sel) = state.selected {
                                if sel == p.id {
                                    state.selected = None;
                                } else {
                                    toggle_edge(&mut state, sel, p.id);
                                    state.selected = Some(p.id);
                                    state.preset = "custom".into();
                                }
                            } else {
                                state.selected = Some(p.id);
                            }
                            gs.set(state);
                        }
                    }
                },
                onpointercancel: move |_| ptr.set(None),
                dangerous_inner_html: "{svg_doc}"
            }
            div { class: "lab-controls",
                div { class: "lab-control-row wrap",
                    span { class: "lab-control-label", "presets" }
                    div { class: "stage-presets", id: "gr-presets",
                        for key in presets {
                            button {
                                class: if st.preset == key { "chip-btn is-active" } else { "chip-btn" },
                                "data-preset": key,
                                onclick: move |_| {
                                    let cur = gs();
                                    gs.set(load_preset(key, cur.show_faces, cur.show_dual));
                                    ptr.set(None);
                                },
                                "{preset_label(key)}"
                            }
                        }
                    }
                }
                div { class: "lab-control-row wrap",
                    span { class: "lab-control-label", "tools" }
                    button {
                        class: "chip-btn",
                        "data-act": "add",
                        onclick: move |_| {
                            let mut state = gs();
                            let gold = 2.399963229728653_f64;
                            let mut best = (360.0, 230.0);
                            let mut best_score = -1.0f64;
                            for k in 0..24 {
                                let ang = state.next_id as f64 * 1.7 + k as f64 * gold;
                                let rad = 90.0 + ((k * 47) % 120) as f64;
                                let x = clamp(360.0 + ang.cos() * rad, 50.0, W - 50.0);
                                let y = clamp(230.0 + ang.sin() * rad * 0.85, 50.0, H - 60.0);
                                let dmin = if state.vertices.is_empty() {
                                    999.0
                                } else {
                                    state
                                        .vertices
                                        .iter()
                                        .map(|v| ((v.x - x).powi(2) + (v.y - y).powi(2)).sqrt())
                                        .fold(f64::INFINITY, f64::min)
                                };
                                if dmin > best_score {
                                    best_score = dmin;
                                    best = (x, y);
                                }
                                if dmin > 95.0 {
                                    break;
                                }
                            }
                            let id = state.next_id;
                            state.next_id += 1;
                            state.vertices.push(GVertex { id, x: best.0.round(), y: best.1.round() });
                            state.selected = None;
                            state.preset = "custom".into();
                            gs.set(state);
                        },
                        "＋ Add vertex"
                    }
                    button {
                        class: "chip-btn",
                        id: "gr-remove",
                        disabled: st.selected.is_none(),
                        onclick: move |_| {
                            let mut state = gs();
                            remove_selected(&mut state);
                            gs.set(state);
                            ptr.set(None);
                        },
                        "🗑 Remove selected"
                    }
                    button {
                        class: "chip-btn",
                        id: "gr-reset",
                        onclick: move |_| {
                            let cur = gs();
                            let key = if cur.preset == "custom" { "cube" } else { cur.preset.as_str() };
                            gs.set(load_preset(key, cur.show_faces, cur.show_dual));
                            ptr.set(None);
                        },
                        "↺ Reset graph"
                    }
                    span { class: "gr-divider" }
                    button {
                        class: if st.show_faces { "chip-btn is-on" } else { "chip-btn" },
                        id: "gr-faces",
                        onclick: move |_| {
                            let mut state = gs();
                            state.show_faces = !state.show_faces;
                            gs.set(state);
                        },
                        "◉ Faces"
                    }
                    button {
                        class: if st.show_dual { "chip-btn is-on" } else { "chip-btn" },
                        id: "gr-dual",
                        onclick: move |_| {
                            let mut state = gs();
                            state.show_dual = !state.show_dual;
                            gs.set(state);
                        },
                        "▤ Dual"
                    }
                }
                div { class: "gr-status", id: "gr-status",
                    div { class: "{euler_class}",
                        span { class: "gr-euler-eq", "{euler_line}" }
                        span { class: "gr-euler-note", "{euler_note}" }
                    }
                }
            }
            div { class: "lab-facts-row gr-facts-row", id: "gr-facts",
                div { class: "lab-fact", span { class: "fact-k", "Faces" } strong { "{face_fact}" } small { "{face_list}" } }
                div { class: "lab-fact", span { class: "fact-k", "Degree handshake" } strong { "Σ deg = {deg_text}" } small { "{deg_small}" } }
                div { class: "lab-fact", span { class: "fact-k", "Dual graph" } strong { "{dual_fact}" } small { "{dual_small}" } }
                div { class: "lab-fact", span { class: "fact-k", "Preset" } strong { "{preset_fact}" } small { "{preset_small}" } }
            }
            LabAnimFold { title: "Why V − E + F = 2: each edge closes one face".to_string(), anim_id: "euler-characteristic".to_string() }
            div { class: "gr-why",
                div { class: "eyebrow", "WHY V − E + F = 2?" }
                p {
                    dangerous_inner_html: "<b>Euler’s polyhedron formula.</b> Build a connected planar map face by face: each time you add an edge that closes a cycle you create exactly one new face, while a spanning tree keeps F = 1. Induction on edges gives V − E + F = 2 for every connected planar graph. The outer unbounded region is a face too; that is why a tree (V − E = 1) has exactly F = 1. In 3D this is the same formula for convex polyhedra — the cube gives 8 − 12 + 6 = 2. The dual graph swaps vertices and faces; 3-connected planar graphs are exactly the graphs of convex polyhedra (Steinitz)."
                }
            }
        }
    }
}
