//! Mind — completion prefix trees projected into 3D semantic PCA space.
//! Native port of the web experiment: orbitable PCA cube (drag/zoom/reset),
//! pan/zoom completion tree, linked hover selection, temperature sampling,
//! prompt switching, info panel and all eight embedded prompt datasets.
use crate::mathviz::gfx3d::{Cam3, Orbit, V3};
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use mathnx_math::config;
use mathnx_math::mind::MindTree;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct CompactMind {
    start: String,
    nodes: Vec<CompactNode>,
}
#[derive(Deserialize)]
struct CompactNode {
    t: String,
    p: [f64; 3],
}

struct TreeLayout {
    xs: Vec<f64>,
    depths: Vec<usize>,
    spacing_x: f64,
    row_h: f64,
    max_depth: usize,
    min_x: f64,
    max_x: f64,
}

fn compute_layout(tree: &MindTree) -> TreeLayout {
    let n = tree.nodes.len();
    if n == 0 {
        return TreeLayout { xs: Vec::new(), depths: Vec::new(), spacing_x: 48.0, row_h: 66.0, max_depth: 1, min_x: 0.0, max_x: 1.0 };
    }
    let mut xs = vec![0.0f64; n];
    let mut counter = 0.0;
    let root = tree.root().unwrap_or(0);
    let mut stack: Vec<(usize, bool)> = vec![(root, false)];
    while let Some((idx, visited)) = stack.pop() {
        if visited {
            let children = &tree.nodes[idx].children;
            if children.is_empty() {
                xs[idx] = counter;
                counter += 1.0;
            } else {
                xs[idx] = children.iter().map(|&c| xs[c]).sum::<f64>() / children.len() as f64;
            }
        } else {
            stack.push((idx, true));
            for &c in tree.nodes[idx].children.iter().rev() {
                stack.push((c, false));
            }
        }
    }
    let depths: Vec<usize> = tree.nodes.iter().map(|n| n.depth).collect();
    let max_depth = depths.iter().copied().max().unwrap_or(1).max(1);
    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    for &x in &xs {
        if x.is_finite() {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
        }
    }
    if !min_x.is_finite() {
        min_x = 0.0;
        max_x = 1.0;
    }
    TreeLayout { xs, depths, spacing_x: 48.0, row_h: 66.0, max_depth, min_x, max_x }
}

fn color_ramp(t: f64) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let stops: [(f64, [f64; 3]); 4] = [
        (0.0, [96.0, 165.0, 250.0]),
        (0.38, [129.0, 140.0, 248.0]),
        (0.68, [244.0, 114.0, 182.0]),
        (1.0, [251.0, 146.0, 60.0]),
    ];
    for i in 0..stops.len() - 1 {
        let (t0, c0) = stops[i];
        let (t1, c1) = stops[i + 1];
        if t <= t1 {
            let k = if (t1 - t0).abs() < 1e-9 { 0.0 } else { (t - t0) / (t1 - t0) };
            return Color32::from_rgb(
                (c0[0] + (c1[0] - c0[0]) * k).round() as u8,
                (c0[1] + (c1[1] - c0[1]) * k).round() as u8,
                (c0[2] + (c1[2] - c0[2]) * k).round() as u8,
            );
        }
    }
    Color32::from_rgb(251, 146, 60)
}
fn with_a(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}
fn light_text(alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(220, 230, 245, (alpha.clamp(0.0, 1.0) * 255.0) as u8)
}

fn asset_for(file: &str) -> &'static str {
    match file {
        "intelligence_is.json" => include_str!("../../../../../assets/mathviz/mind/intelligence_is.json"),
        "when.json" => include_str!("../../../../../assets/mathviz/mind/when.json"),
        "chatgpt_is.json" => include_str!("../../../../../assets/mathviz/mind/chatgpt_is.json"),
        "best_thing_about_ai_is.json" => include_str!("../../../../../assets/mathviz/mind/best_thing_about_ai_is.json"),
        "santiago_ortiz_is.json" => include_str!("../../../../../assets/mathviz/mind/santiago_ortiz_is.json"),
        "my_dream.json" => include_str!("../../../../../assets/mathviz/mind/my_dream.json"),
        "tell_me_a_story.json" => include_str!("../../../../../assets/mathviz/mind/tell_me_a_story.json"),
        "erp.json" => include_str!("../../../../../assets/mathviz/mind/erp.json"),
        _ => include_str!("../../../../../assets/mathviz/mind/intelligence_is.json"),
    }
}
fn parse_asset(raw: &str) -> Option<MindTree> {
    let cm: CompactMind = serde_json::from_str(raw).ok()?;
    let entries: Vec<(String, [f32; 3])> = cm.nodes.into_iter().map(|n| (n.t, [n.p[0] as f32, n.p[1] as f32, n.p[2] as f32])).collect();
    Some(MindTree::build(&cm.start, &entries))
}

#[derive(Clone, Copy)]
struct CubePick {
    sx: f32,
    sy: f32,
    depth: f32,
    radius: f32,
}

pub struct MindApp {
    prompts: Vec<config::MindPromptDef>,
    prompt_idx: usize,
    cache: HashMap<usize, MindTree>,
    tree: MindTree,
    layout: TreeLayout,
    selected: Option<usize>,
    on_path: Vec<bool>,
    on_subtree: Vec<bool>,
    temperature: f64,
    completion: String,
    seed: u64,
    orbit: Orbit,
    tree_zoom: f64,
    tree_cam_x: f64,
    tree_cam_y: f64,
    tree_last_size: (f32, f32),
    show_help: bool,
}

impl MindApp {
    pub fn new() -> Self {
        let cfg = config::mind();
        let prompt_idx = cfg.prompts.iter().position(|p| p.id == cfg.default_prompt).unwrap_or(0);
        let tree = MindTree::build("", &[]);
        let layout = compute_layout(&tree);
        let mut s = Self {
            prompts: cfg.prompts,
            prompt_idx,
            cache: HashMap::new(),
            tree,
            layout,
            selected: None,
            on_path: Vec::new(),
            on_subtree: Vec::new(),
            temperature: 1.6,
            completion: String::new(),
            seed: 0x9E37_79B9_7F4A_7C15,
            orbit: Orbit::new(0.62, 0.32, 1500.0, 52.0),
            tree_zoom: 0.55,
            tree_cam_x: 0.0,
            tree_cam_y: 0.0,
            tree_last_size: (0.0, 0.0),
            show_help: false,
        };
        s.load_prompt();
        s
    }
    fn load_prompt(&mut self) {
        let idx = self.prompt_idx.min(self.prompts.len().saturating_sub(1));
        if !self.cache.contains_key(&idx) {
            let def = &self.prompts[idx];
            if let Some(t) = parse_asset(asset_for(&def.file)) {
                self.cache.insert(idx, t);
            }
        }
        if let Some(t) = self.cache.get(&idx) {
            self.tree = t.clone();
        }
        self.layout = compute_layout(&self.tree);
        self.selected = self.tree.root().and_then(|r| self.tree.nodes[r].children.first().copied()).or_else(|| self.tree.root());
        self.compute_highlight();
        self.resample();
        self.focus_initial(700.0, 600.0);
    }
    fn compute_highlight(&mut self) {
        let n = self.tree.nodes.len();
        self.on_path = vec![false; n];
        self.on_subtree = vec![false; n];
        let Some(idx) = self.selected else { return };
        for p in self.tree.path_to_root(idx) {
            if p < n {
                self.on_path[p] = true;
            }
        }
        self.on_subtree[idx] = true;
        for d in self.tree.descendants(idx) {
            if d < n {
                self.on_subtree[d] = true;
            }
        }
    }
    fn select_node(&mut self, idx: usize) {
        if self.selected == Some(idx) {
            return;
        }
        self.selected = Some(idx);
        self.compute_highlight();
        self.seed = 0x1234567u64 ^ (idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.resample();
    }
    fn clear_selection(&mut self) {
        self.selected = None;
        self.completion.clear();
        self.compute_highlight();
    }
    fn resample(&mut self) {
        let Some(sel) = self.selected else {
            self.completion.clear();
            return;
        };
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.completion = self.tree.sample_completion(sel, self.temperature, &mut self.seed);
    }
    fn focus_initial(&mut self, w: f32, h: f32) {
        let _ = h;
        let Some(root) = self.tree.root() else { return };
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        for (i, node) in self.tree.nodes.iter().enumerate() {
            if node.depth <= 3 {
                min_x = min_x.min(self.layout.xs[i]);
                max_x = max_x.max(self.layout.xs[i]);
            }
        }
        if !min_x.is_finite() {
            min_x = self.layout.min_x;
            max_x = self.layout.max_x;
        }
        let span = ((max_x - min_x).max(1.0)) * self.layout.spacing_x;
        let fit_zoom = ((w as f64 * 0.86 / span).clamp(0.30, 0.95)).min(0.55);
        self.tree_zoom = fit_zoom;
        self.tree_cam_x = self.layout.xs.get(root).copied().unwrap_or(0.0) * self.layout.spacing_x;
        let root_world_y = self.tree.nodes.get(root).map(|n| n.depth as f64).unwrap_or(1.0) * self.layout.row_h;
        self.tree_cam_y = root_world_y - 18.0 / fit_zoom;
    }
    fn fit_all(&mut self, h: f32) {
        let Some(root) = self.tree.root() else { return };
        let span_y = (self.layout.max_depth as f64).max(1.0) * self.layout.row_h;
        let zoom = ((h as f64 - 96.0) / span_y).clamp(0.05, 0.95);
        self.tree_zoom = zoom;
        self.tree_cam_x = self.layout.xs.get(root).copied().unwrap_or(0.0) * self.layout.spacing_x;
        self.tree_cam_y = -8.0 / zoom;
    }
    fn tree_world_to_screen(&self, rect: Rect, wx: f64, wy: f64) -> Pos2 {
        Pos2::new(
            rect.center().x + ((wx - self.tree_cam_x) * self.tree_zoom) as f32,
            rect.top() + 44.0 + ((wy - self.tree_cam_y) * self.tree_zoom) as f32,
        )
    }

    fn draw_cube(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let cfg = config::mind();
        let sz = Vec2::new(ui.available_width().max(300.0), ui.available_height().max(320.0));
        let (resp, p) = ui.allocate_painter(sz, Sense::click_and_drag());
        let rect = resp.rect;
        if resp.double_clicked() {
            self.orbit = Orbit::new(0.62, 0.32, 1500.0, 52.0);
            self.focus_initial(rect.width().max(300.0) as f32, rect.height().max(300.0) as f32);
        }
        self.orbit.handle(ui, &resp);
        self.orbit.distance = self.orbit.distance.clamp(420.0, 4200.0);
        p.rect_filled(rect, 8.0, ui::c(0x0B1120));
        p.rect_stroke(rect, 8.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
        let cam = Cam3::from_orbit(&self.orbit, rect);
        let n = self.tree.nodes.len();
        let mut entries: Vec<Option<CubePick>> = vec![None; n];
        let mut projected: Vec<(usize, f32, f32, f32, f32, f64)> = Vec::new();
        let mut picked: Option<usize> = None;
        {
            let tree = &self.tree;
            let max_len = tree.max_len.max(1) as f64;
            for (i, node) in tree.nodes.iter().enumerate() {
                let pt = V3::new(node.pca[0] as f64, node.pca[1] as f64, node.pca[2] as f64);
                if let Some((sx, sy, depth)) = cam.project(pt) {
                    let child_factor = if node.children.len() == 1 { 1.0 } else { 1.2 };
                    let radius = ((420.0 / depth.max(60.0)) * 2.6 * child_factor).clamp(1.5, 9.0);
                    entries[i] = Some(CubePick { sx, sy, depth, radius });
                    projected.push((i, sx, sy, depth, radius, node.text.chars().count() as f64 / max_len));
                }
            }
            if let Some(pos) = resp.hover_pos() {
                if !resp.dragged() {
                    let mut best: Option<(usize, f32)> = None;
                    for (i, ent) in entries.iter().enumerate() {
                        let Some(e) = ent else { continue };
                        let d = Pos2::new(e.sx, e.sy).distance(pos);
                        if d <= e.radius.max(7.0) * 1.5 {
                            let cf = if tree.nodes[i].children.len() == 1 { 1.0 } else { 2.0 } as f32;
                            let score = d / (e.depth / 100.0 * cf + 1.0);
                            if best.map(|(_, bs)| score < bs).unwrap_or(true) {
                                best = Some((i, score));
                            }
                        }
                    }
                    picked = best.map(|(i, _)| i);
                }
            }
        }
        if let Some(idx) = picked {
            self.select_node(idx);
        }
        let tree = &self.tree;
        // Cube wireframe.
        let c = 400.0;
        let corners = [
            V3::new(-c, -c, -c), V3::new(c, -c, -c), V3::new(c, c, -c), V3::new(-c, c, -c),
            V3::new(-c, -c, c), V3::new(c, -c, c), V3::new(c, c, c), V3::new(-c, c, c),
        ];
        let edges = [(0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 7), (7, 4), (0, 4), (1, 5), (2, 6), (3, 7)];
        for (a, b) in edges {
            if let (Some((x0, y0, _)), Some((x1, y1, _))) = (cam.project(corners[a]), cam.project(corners[b])) {
                p.line_segment([Pos2::new(x0, y0), Pos2::new(x1, y1)], Stroke::new(1.0, rgba(255, 255, 255, 70)));
            }
        }
        let has_sel = self.selected.is_some();
        projected.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap_or(std::cmp::Ordering::Equal));
        // Edges.
        for &(i, sx, sy, _depth, _r, len_t) in &projected {
            let node = &tree.nodes[i];
            let Some(parent) = node.parent else { continue };
            let Some(pe) = entries.get(parent).copied().flatten() else { continue };
            let on_path = has_sel && self.on_path.get(i).copied().unwrap_or(false) && self.on_path.get(parent).copied().unwrap_or(false);
            let on_sub = has_sel && self.on_subtree.get(i).copied().unwrap_or(false) && self.on_subtree.get(parent).copied().unwrap_or(false);
            let col = color_ramp(len_t);
            let alpha = if has_sel {
                if on_path { 0.95 } else if on_sub { 0.45 } else { 0.06 }
            } else {
                0.30
            };
            let width = if on_path { 2.0 } else if on_sub { 1.2 } else { 0.8 };
            p.line_segment([Pos2::new(pe.sx, pe.sy), Pos2::new(sx, sy)], Stroke::new(width, with_a(col, alpha)));
        }
        // Nodes.
        for &(i, sx, sy, _depth, radius, len_t) in &projected {
            let col = color_ramp(len_t);
            let is_sel = self.selected == Some(i);
            let on_path = self.on_path.get(i).copied().unwrap_or(false);
            let on_sub = self.on_subtree.get(i).copied().unwrap_or(false);
            let highlighted = is_sel || on_path || on_sub;
            let alpha = if has_sel {
                if is_sel { 1.0 } else if on_path { 0.95 } else if on_sub { 0.65 } else { 0.12 }
            } else {
                0.86
            };
            let pos = Pos2::new(sx, sy);
            if highlighted || !has_sel {
                p.circle_filled(pos, radius * if is_sel { 2.2 } else { 1.7 }, with_a(col, alpha * 0.18));
            }
            p.circle_filled(pos, if is_sel { radius * 1.35 } else { radius }, with_a(col, alpha));
            if is_sel {
                p.circle_stroke(pos, radius * 1.8, Stroke::new(1.4, Color32::WHITE));
            }
        }
        // Labels.
        ui::text(&p, rect.left() + 12.0, rect.top() + 10.0, Align2::LEFT_TOP, &cfg.labels.semantic_space, 12.0, ui::TEXT);
        ui::text(&p, rect.left() + 12.0, rect.top() + 27.0, Align2::LEFT_TOP, &cfg.labels.cube_hint, 9.8, ui::MUTED);
        let stats = format!("{} nodes · {} leaves · max {} words", tree.nodes.len(), tree.nodes.iter().filter(|n| n.children.is_empty()).count(), self.layout.max_depth);
        ui::text(&p, rect.right() - 12.0, rect.top() + 10.0, Align2::RIGHT_TOP, stats, 9.8, ui::MUTED);
        // Prompt + sampled continuation overlay.
        if let Some(idx) = self.selected {
            if let Some(node) = tree.nodes.get(idx) {
                let prefix = node.text.clone();
                let cont = self.completion.clone();
                let max_width = (rect.width() - 40.0).max(120.0);
                let font_size = if rect.width() > 560.0 { 21.0 } else { 16.0 };
                let font = FontId::proportional(font_size);
                let prefix_words: Vec<&str> = prefix.split_whitespace().collect();
                let start_idx = prefix_words.len().saturating_sub(10);
                let mut words: Vec<(String, bool)> = Vec::new();
                if start_idx > 0 {
                    words.push(("...".to_string(), true));
                }
                for w in prefix_words.iter().skip(start_idx) {
                    words.push(((*w).to_string(), true));
                }
                for w in cont.split_whitespace().take(14) {
                    words.push((w.to_string(), false));
                }
                // Measure and wrap words.
                let space_w = ctx.fonts_mut(|f| f.layout_no_wrap(" ".into(), font.clone(), ui::TEXT).size().x);
                let mut lines: Vec<Vec<(String, bool, f32)>> = Vec::new();
                let mut cur: Vec<(String, bool, f32)> = Vec::new();
                let mut cur_w = 0.0f32;
                for (w, is_prefix) in words {
                    let ww = ctx.fonts_mut(|f| f.layout_no_wrap(w.clone(), font.clone(), ui::TEXT).size().x);
                    let add = if cur.is_empty() { ww } else { space_w + ww };
                    if cur_w + add > max_width && !cur.is_empty() {
                        lines.push(std::mem::take(&mut cur));
                        cur_w = 0.0;
                    }
                    let add2 = if cur.is_empty() { ww } else { space_w + ww };
                    cur.push((w, is_prefix, ww));
                    cur_w += add2;
                }
                if !cur.is_empty() {
                    lines.push(cur);
                }
                let line_h = font_size * 1.24;
                let total_h = lines.len() as f32 * line_h;
                let mut y = rect.bottom() - 22.0 - total_h;
                let nlines = lines.len();
                for (li, line) in lines.into_iter().enumerate() {
                    let total_w: f32 = line.iter().map(|l| l.2).sum::<f32>() + space_w * (line.len().saturating_sub(1)) as f32;
                    let mut x = rect.center().x - total_w * 0.5;
                    for (w, is_prefix, ww) in line {
                        let col = if is_prefix {
                            Color32::from_rgba_unmultiplied(255, 255, 255, if li == nlines - 1 { 150 } else { 200 })
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 110)
                        };
                        p.text(Pos2::new(x, y), Align2::LEFT_TOP, w, font.clone(), col);
                        x += ww + space_w;
                    }
                    y += line_h;
                }
            }
        }
        if self.selected.is_none() {
            ui::text(&p, rect.center().x, rect.bottom() - 24.0, Align2::CENTER_CENTER, &cfg.labels.hover_hint, 10.5, ui::MUTED);
        }
    }

    fn draw_tree(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let cfg = config::mind();
        let sz = Vec2::new(ui.available_width().max(300.0), ui.available_height().max(320.0));
        let (resp, p) = ui.allocate_painter(sz, Sense::click_and_drag());
        let rect = resp.rect;
        if self.tree_last_size != (rect.width(), rect.height()) {
            let old = self.tree_last_size;
            self.tree_last_size = (rect.width(), rect.height());
            if old.0 < 1.0 {
                self.focus_initial(rect.width().max(300.0) as f32, rect.height().max(300.0) as f32);
            }
        }
        p.rect_filled(rect, 8.0, ui::c(0x0B1120));
        p.rect_stroke(rect, 8.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
        let n = self.tree.nodes.len();
        // Compute screen positions first for picking.
        let mut screen: Vec<Option<(Pos2, f32)>> = vec![None; n];
        for i in 0..n {
            let wx = self.layout.xs[i] * self.layout.spacing_x;
            let wy = self.layout.depths[i] as f64 * self.layout.row_h;
            let sp = self.tree_world_to_screen(rect, wx, wy);
            let radius = (3.2 * self.tree_zoom.sqrt()).clamp(1.2, 7.5) as f32;
            let visible = sp.x > rect.left() - 80.0 && sp.x < rect.right() + 80.0 && sp.y > rect.top() - 80.0 && sp.y < rect.bottom() + 80.0;
            if visible {
                screen[i] = Some((sp, radius));
            }
        }
        // Pan & zoom.
        if resp.double_clicked() {
            self.fit_all(rect.height());
        }
        if resp.dragged() {
            let d = ctx.input(|i| i.pointer.delta());
            self.tree_cam_x -= d.x as f64 / self.tree_zoom;
            self.tree_cam_y -= d.y as f64 / self.tree_zoom;
        }
        let mut tree_wheel = 0.0f32;
        if resp.hovered() {
            tree_wheel = ctx.input(|i| i.smooth_scroll_delta.y);
        }
        if tree_wheel.abs() > 0.01 {
            let factor = (-(tree_wheel as f64) * 0.0014).exp();
            let new_zoom = (self.tree_zoom * factor).clamp(0.015, 2.5);
            if let Some(pos) = resp.hover_pos() {
                let mx = (pos.x - rect.left()) as f64;
                let my = (pos.y - rect.top()) as f64;
                let wx = self.tree_cam_x + (mx - rect.width() as f64 * 0.5) / self.tree_zoom;
                let wy = self.tree_cam_y + (my - 44.0) / self.tree_zoom;
                self.tree_cam_x = wx - (mx - rect.width() as f64 * 0.5) / new_zoom;
                self.tree_cam_y = wy - (my - 44.0) / new_zoom;
            }
            self.tree_zoom = new_zoom;
            // recompute positions after zoom for drawing
            for i in 0..n {
                let wx = self.layout.xs[i] * self.layout.spacing_x;
                let wy = self.layout.depths[i] as f64 * self.layout.row_h;
                let sp = self.tree_world_to_screen(rect, wx, wy);
                let radius = (3.2 * self.tree_zoom.sqrt()).clamp(1.2, 7.5) as f32;
                let visible = sp.x > rect.left() - 80.0 && sp.x < rect.right() + 80.0 && sp.y > rect.top() - 80.0 && sp.y < rect.bottom() + 80.0;
                screen[i] = if visible { Some((sp, radius)) } else { None };
            }
        }
        // Hover picking / click selection (only when not dragging).
        if let Some(pos) = resp.hover_pos() {
            if !resp.dragged() {
                let mut best: Option<(usize, f32)> = None;
                for (i, ent) in screen.iter().enumerate() {
                    let Some((sp, r)) = ent else { continue };
                    let d = sp.distance(pos);
                    let hit = r.max(5.0) * 1.8;
                    if d <= hit && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                        best = Some((i, d));
                    }
                }
                if let Some((idx, _)) = best {
                    self.select_node(idx);
                } else if resp.clicked() {
                    self.clear_selection();
                }
            }
        }
        let tree = &self.tree;
        let n = tree.nodes.len();
        let has_sel = self.selected.is_some();
        let max_len = tree.max_len.max(1) as f64;
        let zoom = self.tree_zoom;
        // Edges.
        for i in 0..n {
            let node = &tree.nodes[i];
            let Some(parent) = node.parent else { continue };
            let (Some((pp, _)), Some((cp, cr))) = (screen.get(parent).copied().flatten(), screen.get(i).copied().flatten()) else { continue };
            let on_path = has_sel && self.on_path.get(i).copied().unwrap_or(false) && self.on_path.get(parent).copied().unwrap_or(false);
            let on_sub = has_sel && self.on_subtree.get(i).copied().unwrap_or(false) && self.on_subtree.get(parent).copied().unwrap_or(false);
            let (col, width) = if has_sel && !(on_path || on_sub) {
                (rgba(96, 130, 180, 18), 0.7)
            } else if on_path {
                (rgba(255, 255, 255, 235), 2.2)
            } else if on_sub {
                (rgba(94, 234, 212, 140), 1.5)
            } else {
                (rgba(96, 165, 250, 92), 1.0)
            };
            let dy = (cp.y - pp.y).abs().max(1.0) * 0.45;
            let pts: Vec<Pos2> = (0..=10)
                .map(|k| {
                    let t = k as f32 / 10.0;
                    let u = 1.0 - t;
                    let c1 = Pos2::new(pp.x, pp.y + dy);
                    let c2 = Pos2::new(cp.x, cp.y - dy);
                    Pos2::new(
                        u * u * u * pp.x + 3.0 * u * u * t * c1.x + 3.0 * u * t * t * c2.x + t * t * t * cp.x,
                        u * u * u * pp.y + 3.0 * u * u * t * c1.y + 3.0 * u * t * t * c2.y + t * t * t * cp.y,
                    )
                })
                .collect();
            p.add(Shape::line(pts, Stroke::new(width, col)));
            let _ = cr;
        }
        // Nodes + labels.
        for i in 0..n {
            let Some((sp, radius)) = screen[i] else { continue };
            let node = &tree.nodes[i];
            let len_t = node.text.chars().count() as f64 / max_len;
            let col = color_ramp(len_t);
            let is_sel = self.selected == Some(i);
            let on_path = self.on_path.get(i).copied().unwrap_or(false);
            let on_sub = self.on_subtree.get(i).copied().unwrap_or(false);
            let alpha = if has_sel {
                if is_sel { 1.0 } else if on_path { 0.95 } else if on_sub { 0.7 } else { 0.15 }
            } else {
                0.9
            };
            p.circle_filled(sp, if is_sel { radius * 1.6 } else { radius }, with_a(col, alpha as f32));
            let show_label = node.depth <= 3 || is_sel || on_path || (zoom >= 0.55 && node.depth <= 6);
            if show_label && sp.x > rect.left() - 40.0 && sp.x < rect.right() + 40.0 && sp.y > rect.top() + 10.0 && sp.y < rect.bottom() - 8.0 {
                let base_font = if node.depth <= 2 {
                    (11.5 * zoom.sqrt()).clamp(8.5, 15.0)
                } else {
                    (9.0 * zoom.sqrt()).clamp(7.2, 11.5)
                };
                let font = base_font * if is_sel { 1.25 } else { 1.0 };
                let alpha_txt = if has_sel && !(is_sel || on_path || on_sub) { 0.12 } else { 0.85 };
                let col = if is_sel { Color32::WHITE } else { light_text(alpha_txt as f32) };
                let max_chars = if node.depth <= 2 { 24 } else { 14 };
                let label = if node.word.chars().count() > max_chars {
                    format!("{}...", node.word.chars().take(max_chars - 1).collect::<String>())
                } else {
                    node.word.clone()
                };
                p.text(Pos2::new(sp.x, sp.y + radius + 2.0), Align2::CENTER_TOP, label, FontId::proportional(font as f32), col);
            }
        }
        // Header labels & footers.
        ui::text(&p, rect.left() + 12.0, rect.top() + 10.0, Align2::LEFT_TOP, &cfg.labels.tree_view, 12.0, ui::TEXT);
        ui::text(&p, rect.left() + 12.0, rect.bottom() - 12.0, Align2::LEFT_BOTTOM, &cfg.labels.tree_hint, 9.8, ui::MUTED);
        ui::text(&p, rect.right() - 12.0, rect.bottom() - 12.0, Align2::RIGHT_BOTTOM, format!("zoom {:.2}", zoom), 9.5, ui::MUTED);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let cfg = config::mind();
        ui::app_header(ui, &cfg.title, "Completion prefix trees projected into semantic PCA space", ui::TEAL);
        // Top control bar.
        let labels = &cfg.labels;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Prompt").size(11.0).color(ui::MUTED));
            let cur_label = self.prompts.get(self.prompt_idx).map(|p| p.label.clone()).unwrap_or_default();
            let mut picked: Option<usize> = None;
            egui::ComboBox::from_id_salt("mind-prompt-select").selected_text(cur_label).width(300.0).show_ui(ui, |ui| {
                for (i, p) in self.prompts.iter().enumerate() {
                    if ui.selectable_label(self.prompt_idx == i, &p.label).clicked() {
                        picked = Some(i);
                    }
                }
            });
            if let Some(i) = picked {
                if self.prompt_idx != i {
                    self.prompt_idx = i;
                    self.load_prompt();
                }
            }
            if ui.button(format!("? {}", labels.info)).clicked() {
                self.show_help = true;
            }
            if ui.button("Reset view").clicked() {
                self.orbit = Orbit::new(0.62, 0.32, 1500.0, 52.0);
                self.focus_initial(self.tree_last_size.0.max(400.0), self.tree_last_size.1.max(400.0));
            }
            if ui.button("Fit tree").clicked() {
                self.fit_all(self.tree_last_size.1.max(400.0));
            }
            if ui.button("Sample again").clicked() {
                self.resample();
            }
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(format!("{}: {:.2}", labels.temperature, self.temperature)).size(11.0).color(ui::MUTED));
            if ui.add(egui::Slider::new(&mut self.temperature, 0.05..=1.6).step_by(0.01).show_value(false)).changed() {
                self.resample();
            }
            let tag = if (self.temperature - 1.6).abs() < 0.01 { "hot · diverse" } else { "cool · focused" };
            ui.label(egui::RichText::new(tag).size(10.0).color(ui::ORANGE));
            ui.separator();
            if let Some(sel) = self.selected {
                if let Some(node) = self.tree.nodes.get(sel) {
                    ui.label(egui::RichText::new(format!("prefix: \"{}\" · depth {} · subtree {} nodes", node.text, node.depth, node.n_down)).size(10.5).color(ui::GOLD));
                }
            }
        });
        ui.add_space(4.0);
        let gap = 10.0;
        let avail_w = ui.available_width();
        let pane_w = ((avail_w - gap) * 0.5).max(300.0);
        let pane_h = ui.available_height().max(320.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(pane_w, pane_h), Layout::top_down(Align::Min), |ui| {
                self.draw_cube(ui, ctx);
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(Vec2::new(pane_w, pane_h), Layout::top_down(Align::Min), |ui| {
                self.draw_tree(ui, ctx);
            });
        });
        // Help window.
        if self.show_help {
            let mut open = true;
            let mut close = false;
            egui::Window::new(&labels.help_title).collapsible(false).resizable(true).default_width(520.0).open(&mut open).show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(540.0).show(ui, |ui| {
                    for sec in &cfg.help {
                        ui.label(egui::RichText::new(&sec.heading).strong().size(13.0).color(ui::TEXT));
                        for para in &sec.paragraphs {
                            ui.label(egui::RichText::new(para).size(11.3).color(ui::MUTED));
                        }
                        ui.add_space(5.0);
                    }
                    ui.label(egui::RichText::new("After Santiago Ortiz's \"mind\" experiment at moebio.com").size(10.0).color(ui::MUTED));
                });
                if ui.button(&labels.close).clicked() {
                    close = true;
                }
            });
            self.show_help = open && !close;
        }
    }
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}
