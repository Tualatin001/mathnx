//! Lattice Explorer - square, square-simple and hexagonal lattices with
//! periodic/Dirichlet boundaries, n4/n8 neighbourhoods, cells and interior
//! point samples (mathviz-core::lattices).
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, Layout, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use mathnx_math::rng::Mulberry32 as Rng;
use mathnx_math::lattices::{Boundary, Lattice, LatticeKind, Neighborhood};

pub struct LatticesApp {
    kind: usize,
    size_sq: usize,
    size_simple: usize,
    size_hex: usize,
    boundary: usize,
    hood: usize,
    scale: f64,
    point_count: usize,
    show_cells: bool,
    show_edges: bool,
    show_boundary: bool,
    show_points: bool,
    show_indices: bool,
    zoom: f64,
    pan_x: f64,
    pan_y: f64,
    dragging: bool,
    seed: u64,
    lattice: Lattice,
    bounds: (f64, f64, f64, f64),
    points: Vec<(usize, f64, f64)>,
    hover: Option<usize>,
    pinned: Option<usize>,
}

impl LatticesApp {
    pub fn new() -> Self {
        let mut s = Self {
            kind: 0,
            size_sq: 5,
            size_simple: 8,
            size_hex: 4,
            boundary: 0,
            hood: 0,
            scale: 1.0,
            point_count: 40,
            show_cells: true,
            show_edges: true,
            show_boundary: true,
            show_points: true,
            show_indices: false,
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            dragging: false,
            seed: 7,
            lattice: Lattice::square(1),
            bounds: (-0.5, 0.5, -0.5, 0.5),
            points: Vec::new(),
            hover: None,
            pinned: None,
        };
        s.rebuild();
        s
    }

    fn kind_enum(&self) -> LatticeKind {
        match self.kind { 1 => LatticeKind::SquareSimple, 2 => LatticeKind::Hex, _ => LatticeKind::Square }
    }
    fn kind_name(&self) -> &'static str {
        match self.kind { 1 => "square simple", 2 => "hexagonal", _ => "square" }
    }
    fn current_size(&self) -> usize {
        match self.kind { 1 => self.size_simple, 2 => self.size_hex, _ => self.size_sq }
    }

    fn rebuild(&mut self) {
        let kind = self.kind_enum();
        let size = match kind {
            LatticeKind::Square => self.size_sq.clamp(1, 20),
            LatticeKind::SquareSimple => self.size_simple.clamp(2, 30),
            LatticeKind::Hex => self.size_hex.clamp(1, 14),
        };
        let mut lat = match kind {
            LatticeKind::Square => Lattice::square(size),
            LatticeKind::SquareSimple => Lattice::square_simple(size),
            LatticeKind::Hex => Lattice::hex(size),
        };
        lat.set_boundary(if self.boundary == 0 { Boundary::Periodic } else { Boundary::Dirichlet });
        if kind != LatticeKind::Hex {
            lat.set_hood(if self.hood == 0 { Neighborhood::N8 } else { Neighborhood::N4 });
        }
        if kind != LatticeKind::SquareSimple {
            lat.set_scale(self.scale);
        }
        let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for i in 0..lat.node_count {
            for (x, y) in lat.cell(i) {
                min_x = min_x.min(x); max_x = max_x.max(x); min_y = min_y.min(y); max_y = max_y.max(y);
            }
        }
        if !min_x.is_finite() { (min_x, max_x, min_y, max_y) = (-0.5, 0.5, -0.5, 0.5); }
        let px = (max_x - min_x) * 0.03 + 1e-6;
        let py = (max_y - min_y) * 0.03 + 1e-6;
        self.bounds = (min_x - px, max_x + px, min_y - py, max_y + py);
        self.lattice = lat;
        if self.hover.map(|h| h >= self.lattice.node_count).unwrap_or(false) { self.hover = None; }
        if self.pinned.map(|h| h >= self.lattice.node_count).unwrap_or(false) { self.pinned = None; }
        self.resample();
    }

    fn resample(&mut self) {
        self.points.clear();
        let n = self.lattice.node_count;
        let count = self.point_count.min(n).min(200);
        if count == 0 || n == 0 { return; }
        let mut rng = Rng::new(self.seed as u32 ^ (n as u32).rotate_left(13));
        let stride = pick_stride(n);
        let start = self.seed as usize % n;
        for k in 0..count {
            let idx = (start + k * stride) % n;
            let (x, y) = { let mut f = || rng.next_f64(); self.lattice.random_interior_point(idx, &mut f) };
            self.points.push((idx, x, y));
        }
    }

    fn map(&self, plot: Rect) -> (f64, f64, f64) {
        let (min_x, max_x, min_y, max_y) = self.bounds;
        let ww = (max_x - min_x).max(1e-9);
        let wh = (max_y - min_y).max(1e-9);
        let side = plot.width().min(plot.height()) as f64 * 0.92;
        let s = side / ww.max(wh);
        let ox = plot.center().x as f64 + ((plot.width() as f64 - ww * s) * 0.5).min(0.0) - min_x * s;
        let oy = plot.center().y as f64 + ((plot.height() as f64 - wh * s) * 0.5).min(0.0) - min_y * s;
        (s, ox, oy)
    }

    fn to_screen(&self, x: f64, y: f64, plot: Rect) -> Pos2 {
        let (s, ox, oy) = self.map(plot);
        let bx = (ox + x * s) as f32;
        let by = (oy + y * s) as f32;
        let c = plot.center();
        Pos2::new(c.x + (bx - c.x) * self.zoom as f32 + self.pan_x as f32, c.y + (by - c.y) * self.zoom as f32 + self.pan_y as f32)
    }

    fn from_screen(&self, pos: Pos2, plot: Rect) -> (f64, f64, f64) {
        let c = plot.center();
        let bx = c.x as f64 + ((pos.x - c.x) as f64 - self.pan_x) / self.zoom;
        let by = c.y as f64 + ((pos.y - c.y) as f64 - self.pan_y) / self.zoom;
        let (s, ox, oy) = self.map(plot);
        ((bx - ox) / s, (by - oy) / s, s * self.zoom)
    }

    fn reset_view(&mut self) {
        self.zoom = 1.0;
        self.pan_x = 0.0;
        self.pan_y = 0.0;
    }

    fn ghost(&self, node: &mathnx_math::lattices::LatticeNode, nb: &mathnx_math::lattices::LatticeNode, max_jump: f64) -> (f64, f64) {
        let dist = ((nb.x - node.x).powi(2) + (nb.y - node.y).powi(2)).sqrt();
        if dist <= max_jump { return (nb.x, nb.y); }
        match self.kind {
            2 => {
                let dl = (nb.m - node.m) as f64;
                let dm = (nb.n - node.n) as f64;
                let by = self.lattice.dx * 3.0f64.sqrt() / 2.0;
                (node.x + dl * self.lattice.dx + dm * self.lattice.dx * 0.5, node.y + dm * by)
            }
            _ => (
                node.x + (nb.m - node.m) as f64 * self.lattice.dx,
                node.y + (nb.n - node.n) as f64 * self.lattice.dx,
            ),
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        let cfg = mathnx_math::config::lattices();
        ui::app_header(ui, &cfg.title, &cfg.subtitle, ui::TEAL);
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(300.0, body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(284.0);
                    ui::section_title(ui, "Lattice");
                    ui.horizontal(|ui| {
                        for (i, name) in ["Square", "Simple", "Hex"].iter().enumerate() {
                            if ui.selectable_label(self.kind == i, *name).clicked() && self.kind != i {
                                self.kind = i; self.hover = None; self.pinned = None; self.rebuild();
                            }
                        }
                    });
                    let max_size = match self.kind { 1 => 30, 2 => 14, _ => 20 };
                    ui.horizontal(|ui| {
                        ui.label("Size");
                        let mut sz = self.current_size();
                        if ui.add(egui::Slider::new(&mut sz, 1..=max_size)).changed() {
                            match self.kind { 0 => self.size_sq = sz, 1 => self.size_simple = sz, _ => self.size_hex = sz }
                            self.hover = None; self.pinned = None; self.rebuild();
                        }
                    });
                    ui.label(egui::RichText::new(match self.kind {
                        0 => format!("Square · M = {} · side 2M+1 = {}", self.size_sq, 2 * self.size_sq + 1),
                        1 => format!("Square simple · N × N = {} × {}", self.size_simple, self.size_simple),
                        _ => format!("Hexagonal · 1 + 3N(N+1) = {}", 1 + 3 * self.size_hex * (self.size_hex + 1)),
                    }).size(10.5).color(ui::MUTED));
                    ui::section_title(ui, "Boundary & neighbourhood");
                    ui.horizontal(|ui| {
                        for (i, name) in ["Periodic", "Dirichlet"].iter().enumerate() {
                            if ui.selectable_label(self.boundary == i, *name).clicked() && self.boundary != i {
                                self.boundary = i; self.rebuild();
                            }
                        }
                    });
                    if self.kind != 2 {
                        ui.horizontal(|ui| {
                            for (i, name) in ["n8 (Moore)", "n4 (von Neumann)"].iter().enumerate() {
                                if ui.selectable_label(self.hood == i, *name).clicked() && self.hood != i {
                                    self.hood = i; self.rebuild();
                                }
                            }
                        });
                    }
                    if self.kind != 1 {
                        ui.horizontal(|ui| {
                            ui.label("Scale L");
                            let mut sc = self.scale;
                            if ui.add(egui::Slider::new(&mut sc, 0.4..=2.4)).changed() { self.scale = sc; self.rebuild(); }
                        });
                    }
                    ui::section_title(ui, "Display");
                    let mut rebuild = false;
                    ui.checkbox(&mut self.show_cells, &cfg.labels.show_cells);
                    ui.checkbox(&mut self.show_edges, &cfg.labels.show_edges);
                    ui.checkbox(&mut self.show_boundary, &cfg.labels.show_boundary);
                    ui.checkbox(&mut self.show_indices, &cfg.labels.show_indices);
                    ui.checkbox(&mut self.show_points, &cfg.labels.show_points);
                    ui.horizontal(|ui| {
                        ui.label(&cfg.labels.point_count_label);
                        let mut pc = self.point_count;
                        if ui.add(egui::Slider::new(&mut pc, 0..=200)).changed() { self.point_count = pc; rebuild = true; }
                    });
                    ui.horizontal(|ui| {
                        if ui.button(&cfg.labels.resample).clicked() { self.seed = self.seed.wrapping_add(1); rebuild = true; }
                        if ui.button(&cfg.labels.reset_view).clicked() { self.reset_view(); }
                    });
                    if ui.button("Pin centre node").clicked() {
                        let n = self.lattice.node_count;
                        if n > 0 {
                            let center = (0..n).min_by(|&a, &b| {
                                let da = self.lattice.nodes[a].x.abs() + self.lattice.nodes[a].y.abs();
                                let db = self.lattice.nodes[b].x.abs() + self.lattice.nodes[b].y.abs();
                                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                            }).unwrap_or(0);
                            self.pinned = if self.pinned == Some(center) { None } else { Some(center) };
                        }
                    }
                    if rebuild { self.resample(); }
                    ui::section_title(ui, &cfg.labels.inspector_title);
                    let focus = self.hover.or(self.pinned);
                    if let Some(id) = focus {
                        if let Some(node) = self.lattice.nodes.get(id) {
                            ui.label(egui::RichText::new(format!("#{id}  ({:.4}, {:.4})", node.x, node.y)).monospace().color(ui::GOLD));
                            let idx = match self.kind_enum() {
                                LatticeKind::Hex => format!("l={} m={} n={}", node.m, node.n, node.n3),
                                _ => format!("m={} n={}", node.m, node.n),
                            };
                            ui.label(format!("{}: {idx} · {}: {}", cfg.inspector.indices, cfg.inspector.degree, node.neighbors.len()));
                            if node.is_boundary { ui.colored_label(ui::ORANGE, &cfg.inspector.boundary); }
                            ui.label(egui::RichText::new(format!("{}: {:?}", cfg.inspector.neighbors, node.neighbors)).monospace().size(10.0).color(ui::MUTED));
                            ui.label(format!("{}: {} pts", cfg.inspector.cell, self.lattice.cell(id).len()));
                            if let Some((_, x, y)) = self.points.iter().find(|(i, _, _)| *i == id) {
                                ui.label(format!("{}: ({x:.4}, {y:.4})", cfg.inspector.point));
                            }
                        }
                    } else {
                        ui.label(egui::RichText::new(&cfg.labels.no_selection).size(10.5).color(ui::MUTED));
                    }
                    ui.add_space(6.0);
                    ui::section_title(ui, &cfg.labels.stats_title);
                    let lat = &self.lattice;
                    ui.label(egui::RichText::new(format!("{}: {} · {}: {} · {}: {} · {}: {:.3} · {}: {:.4}", cfg.inspector.kind, self.kind_name(), cfg.inspector.n_param, lat.n_param, cfg.inspector.node_count, lat.node_count, cfg.inspector.scale_l, lat.l, cfg.inspector.dx, lat.dx)).size(10.0).color(ui::MUTED));
                    ui.label(egui::RichText::new(format!("{}: {:.2} · {}: {}", cfg.inspector.mean_degree, lat.mean_degree(), cfg.inspector.boundary_cells, lat.boundary_cells().len())).size(10.0).color(ui::MUTED));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(&cfg.labels.hover_hint).size(9.8).color(ui::MUTED));
                    ui.label(egui::RichText::new(format!("{} {} · {}", cfg.credits_prefix, cfg.credit_name, cfg.credit_url)).size(9.2).color(ui::MUTED));
                });
            });
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                let size = Vec2::new(ui.available_width().max(300.0), ui.available_height().max(300.0));
                let (resp, p, rect) = ui::canvas(ui, size, Sense::click_and_drag());
                p.rect_filled(rect, 8.0, ui::c(0x090D17));
                p.rect_stroke(rect, 8.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
                let plot = rect;
                if resp.double_clicked() {
                    self.reset_view();
                }
                if resp.dragged() {
                    let d = resp.drag_delta();
                    self.pan_x += d.x as f64;
                    self.pan_y += d.y as f64;
                    self.dragging = true;
                }
                if resp.drag_stopped() { self.dragging = false; }
                let pointer = resp.hover_pos();
                if let Some(pos) = pointer {
                    if !self.dragging && plot.contains(pos) {
                        let (wx, wy, zoom_scale) = self.from_screen(pos, plot);
                        let hit_r = 12.0 / zoom_scale.max(1e-9);
                        let mut best = hit_r;
                        let mut found = None;
                        for node in &self.lattice.nodes {
                            let d = ((node.x - wx).powi(2) + (node.y - wy).powi(2)).sqrt();
                            if d <= best { best = d; found = Some(node.id); }
                        }
                        self.hover = found;
                    }
                    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                    if resp.hovered() && scroll.abs() > 0.01 {
                        let old = self.zoom;
                        let new = (old * (scroll as f64 * 0.0012).exp()).clamp(0.4, 8.0);
                        let c = plot.center();
                        let bx = c.x as f64 + ((pos.x - c.x) as f64 - self.pan_x) / old;
                        let by = c.y as f64 + ((pos.y - c.y) as f64 - self.pan_y) / old;
                        self.pan_x = pos.x as f64 - c.x as f64 - (bx - c.x as f64) * new;
                        self.pan_y = pos.y as f64 - c.y as f64 - (by - c.y as f64) * new;
                        self.zoom = new;
                    }
                } else {
                    self.hover = None;
                }
                let (scale_px, _) = { let (s, _, _) = self.map(plot); (s * self.zoom, 0.0) };
                if resp.clicked() {
                    self.pinned = if self.hover.is_some() && self.pinned != self.hover { self.hover } else { None };
                }
                let lat = &self.lattice;
                // cells
                if self.show_cells {
                    for (i, node) in lat.nodes.iter().enumerate() {
                        let cell = lat.cell(i);
                        if cell.len() < 3 { continue; }
                        let pts: Vec<Pos2> = cell.iter().map(|&(x, y)| self.to_screen(x, y, plot)).collect();
                        let checker = (node.m + node.n).rem_euclid(2);
                        let boundary_hi = self.boundary == 1 && node.is_boundary && self.show_boundary;
                        let fill = if boundary_hi {
                            ui::ca(0xFB923C, 42)
                        } else if checker == 0 {
                            ui::ca(0x38BDF8, 22)
                        } else {
                            ui::ca(0x818CF8, 22)
                        };
                        p.add(Shape::convex_polygon(pts.clone(), fill, Stroke::new(0.8, if boundary_hi { ui::ca(0xFB923C, 150) } else { ui::ca(0x94A3B8, 40) })));
                    }
                }
                // edges
                let max_jump = lat.dx * 2.25;
                if self.show_edges {
                    for (a, b) in lat.edges() {
                        let na = &lat.nodes[a];
                        let nb = &lat.nodes[b];
                        let dist = ((na.x - nb.x).powi(2) + (na.y - nb.y).powi(2)).sqrt();
                        if dist > max_jump { continue; }
                        p.line_segment([self.to_screen(na.x, na.y, plot), self.to_screen(nb.x, nb.y, plot)], Stroke::new(0.9, ui::ca(0x94A3B8, 80)));
                    }
                }
                // active neighbourhood + ghost image
                let active = self.hover.or(self.pinned);
                if let Some(id) = active {
                    if let Some(node) = lat.nodes.get(id) {
                        let c = self.to_screen(node.x, node.y, plot);
                        for &nbi in &node.neighbors {
                            let nb = &lat.nodes[nbi];
                            let (gx, gy) = self.ghost(node, nb, max_jump);
                            let gp = self.to_screen(gx, gy, plot);
                            p.line_segment([c, gp], Stroke::new(1.8, ui::ca(0x22D3EE, 220)));
                            let dist = ((nb.x - node.x).powi(2) + (nb.y - node.y).powi(2)).sqrt();
                            if dist > max_jump { p.circle_filled(gp, 3.2, ui::ca(0x22D3EE, 110)); }
                        }
                    }
                }
                // interior points
                if self.show_points {
                    for &(_, x, y) in &self.points {
                        p.circle_filled(self.to_screen(x, y, plot), 2.5, ui::ca(0xF472B6, 230));
                    }
                }
                // nodes
                let nr = (3.2 * (scale_px / 320.0).sqrt()).clamp(2.2, 4.5) as f32;
                for node in &lat.nodes {
                    let sp = self.to_screen(node.x, node.y, plot);
                    let is_active = self.hover == Some(node.id) || self.pinned == Some(node.id);
                    if is_active {
                        p.circle_filled(sp, nr * 2.5, if self.pinned == Some(node.id) { ui::ca(0xFFFFFF, 60) } else { ui::ca(0xFDE047, 70) });
                    }
                    let col = if node.is_boundary && self.show_boundary && self.boundary == 1 { ui::c(0xFB923C) } else { ui::c(0x7DD3FC) };
                    p.circle_filled(sp, if is_active { nr * 1.35 } else { nr }, col);
                    if self.pinned == Some(node.id) {
                        p.circle_stroke(sp, nr * 2.0, Stroke::new(1.5, Color32::WHITE));
                    }
                    if self.show_indices && lat.node_count <= 600 {
                        ui::mono(&p, sp.x, sp.y - nr - 2.0, Align2::CENTER_BOTTOM, node.id.to_string(), 8.5, ui::ca(0xCBD5E1, 200));
                    }
                }
                // active cell outline
                if let Some(id) = active {
                    if lat.nodes.get(id).is_some() {
                        let cell = lat.cell(id);
                        if cell.len() >= 3 {
                            let pts: Vec<Pos2> = cell.iter().map(|&(x, y)| self.to_screen(x, y, plot)).collect();
                            p.add(Shape::closed_line(pts, Stroke::new(2.2, ui::GOLD)));
                        }
                    }
                }
                ui::text(&p, plot.left() + 12.0, plot.top() + 10.0, Align2::LEFT_TOP, format!("{} · N {} · {} · {}", self.kind_name(), lat.n_param, if self.boundary == 0 { "periodic" } else { "Dirichlet" }, if self.kind == 2 { "6 neighbours" } else if self.hood == 0 { "n8" } else { "n4" }), 11.0, ui::TEXT);
                ui::text(&p, plot.left() + 12.0, plot.bottom() - 10.0, Align2::LEFT_BOTTOM, "drag to pan · wheel to zoom · click a node to pin · double-click resets view", 9.8, ui::MUTED);
            });
        });
    }
}

fn pick_stride(n: usize) -> usize {
    if n <= 1 { return 1; }
    let mut s = ((n as f64) * 0.61803398875).round() as usize;
    s = s.max(1).min(n - 1);
    let mut guard = 0;
    while gcd(s, n) != 1 && guard < 64 { s = (s % (n - 1)) + 1; guard += 1; }
    s
}
fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 { let t = a % b; a = b; b = t; }
    a
}
