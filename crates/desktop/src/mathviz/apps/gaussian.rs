//! Gaussian Estimator — click-to-sample 2D statistics view (plane, covariance
//! ellipse, eigenvectors, marginal projections and density curves) plus
//! orbitable 3D PDF / CDF surfaces rendered from the exact core kernels.
use crate::mathviz::gfx3d::{Cam3, Orbit, V3};
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, Layout, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use mathnx_math::config;
use mathnx_math::gaussian::{cdf_surface, marginal_pdf, pdf_surface, Sample, Stats};
use mathnx_math::rng::Mulberry32 as Rng;

fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

fn height_color(t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let stops: [(f32, [f32; 3]); 5] = [
        (0.0, [0.04, 0.03, 0.30]),
        (0.32, [0.30, 0.07, 0.52]),
        (0.62, [0.76, 0.18, 0.42]),
        (0.84, [0.98, 0.52, 0.20]),
        (1.0, [1.0, 0.90, 0.62]),
    ];
    for i in 0..stops.len() - 1 {
        let (t0, c0) = stops[i];
        let (t1, c1) = stops[i + 1];
        if t <= t1 {
            let k = if (t1 - t0).abs() < 1e-6 { 0.0 } else { (t - t0) / (t1 - t0) };
            let r = (c0[0] + (c1[0] - c0[0]) * k) * 255.0;
            let g = (c0[1] + (c1[1] - c0[1]) * k) * 255.0;
            let b = (c0[2] + (c1[2] - c0[2]) * k) * 255.0;
            return Color32::from_rgb(r as u8, g as u8, b as u8);
        }
    }
    Color32::from_rgb(255, 230, 158)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GaussView {
    Plane,
    Pdf,
    Cdf,
}

pub struct GaussianApp {
    samples: Vec<Sample>,
    history: usize,
    view: GaussView,
    show_ellipse: bool,
    show_marginals: bool,
    show_density: bool,
    orbit: Orbit,
    seed: u32,
    tex: Option<egui::TextureHandle>,
    tex_dirty: bool,
}

impl GaussianApp {
    pub fn new() -> Self {
        let mut s = Self {
            samples: Vec::new(),
            history: usize::MAX,
            view: GaussView::Pdf,
            show_ellipse: true,
            show_marginals: true,
            show_density: true,
            orbit: Orbit::new(0.55, 0.46, 3.15, 40.0),
            seed: 11,
            tex: None,
            tex_dirty: true,
        };
        s.random_cluster();
        s
    }
    fn active(&self) -> &[Sample] {
        &self.samples[..self.history.min(self.samples.len())]
    }
    fn push(&mut self, s: Sample) {
        if self.history < self.samples.len() {
            self.samples.truncate(self.history);
        }
        if self.samples.len() < 2500 {
            self.samples.push(s);
        }
        self.history = self.samples.len();
        self.tex_dirty = true;
    }
    fn random_cluster(&mut self) {
        self.seed = self.seed.wrapping_add(1);
        let mut rng = Rng::new(self.seed.wrapping_mul(2654435761));
        self.samples.clear();
        for _ in 0..42 {
            let u1: f64 = rng.next_f64().max(1e-9);
            let u2: f64 = rng.next_f64();
            let z0 = (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos();
            let u3: f64 = rng.next_f64().max(1e-9);
            let u4: f64 = rng.next_f64();
            let z1 = (-2.0 * u3.ln()).sqrt() * (std::f64::consts::TAU * u4).sin();
            let x = 0.52 + 0.13 * z0;
            let y = 0.50 + 0.09 * (0.72 * z0 + 0.69 * z1);
            self.samples.push(Sample { x: x.clamp(0.02, 0.98), y: y.clamp(0.02, 0.98) });
        }
        self.history = self.samples.len();
        self.tex_dirty = true;
    }
    fn rebuild_texture(&mut self, ctx: &egui::Context, stats: &Stats) {
        let n = 112usize;
        let grid = pdf_surface(stats, n, 1.0);
        let mut rgba = Vec::with_capacity(n * n * 4);
        let side = n + 1;
        for py in 0..n {
            for px in 0..n {
                let h = grid.heights[px * side + py];
                let t = if grid.max_height > 0.0 { (h / grid.max_height).clamp(0.0, 1.0) } else { 0.0 };
                let c = height_color(t.powf(0.8));
                rgba.extend_from_slice(&[c.r(), c.g(), c.b(), 255]);
            }
        }
        let img = egui::ColorImage::from_rgba_unmultiplied([n, n], &rgba);
        match &mut self.tex {
            Some(t) => t.set(img, egui::TextureOptions::LINEAR),
            None => self.tex = Some(ctx.load_texture("gauss-pdf-tex", img, egui::TextureOptions::LINEAR)),
        }
        self.tex_dirty = false;
    }

    fn draw_plane(&mut self, ui: &mut egui::Ui, stats: &Stats, active: &[Sample]) {
        let size = Vec2::new(ui.available_width().max(420.0), ui.available_height().max(420.0));
        let (resp, p) = ui.allocate_painter(size, Sense::click_and_drag());
        let rect = resp.rect;
        p.rect_filled(rect, 8.0, ui::c(0x0B1120));
        p.rect_stroke(rect, 8.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
        let pad = 34.0;
        let side = (rect.width().min(rect.height()) - pad * 2.0 - 12.0).max(120.0);
        let plot = Rect::from_min_size(Pos2::new(rect.left() + pad + 8.0, rect.top() + pad + 8.0), Vec2::splat(side));
        p.rect_filled(plot, 4.0, ui::c(0x0A1120));
        if self.show_density && stats.surface_valid() {
            if let Some(t) = &self.tex {
                p.image(t.id(), plot, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::from_rgba_unmultiplied(255, 255, 255, 205));
            }
        }
        for k in 0..=8 {
            let t = k as f32 / 8.0;
            let x = plot.left() + t * side;
            let y = plot.top() + t * side;
            let col = if k == 4 { ui::ca(0x94A3B8, 55) } else { ui::ca(0x94A3B8, 24) };
            p.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, col));
            p.line_segment([Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)], Stroke::new(1.0, col));
            if k % 2 == 0 {
                ui::text(&p, x, plot.bottom() + 4.0, Align2::CENTER_TOP, format!("{:.2}", k as f32 / 8.0), 9.0, ui::MUTED);
                ui::text(&p, plot.left() - 6.0, y, Align2::RIGHT_CENTER, format!("{:.2}", 1.0 - k as f32 / 8.0), 9.0, ui::MUTED);
            }
        }
        p.rect_stroke(plot, 0.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
        let map = |x: f64, y: f64| Pos2::new(plot.left() + x as f32 * side, plot.bottom() - y as f32 * side);
        // Marginal projections on the top and left strips.
        if self.show_marginals {
            for s in active {
                p.circle_filled(Pos2::new(plot.left() + s.x as f32 * side, plot.top() - 9.0), 2.6, ui::ca(0x4ADE80, 190));
                p.circle_filled(Pos2::new(plot.left() - 9.0, plot.bottom() - s.y as f32 * side), 2.6, ui::ca(0xF87171, 190));
            }
            if stats.n > 0 && stats.var[0] > 1e-12 && stats.var[1] > 1e-12 {
                let mx = map(stats.mean[0], stats.mean[1]).x;
                let my = map(stats.mean[0], stats.mean[1]).y;
                let sx = stats.var[0].sqrt() as f32 * side;
                let sy = stats.var[1].sqrt() as f32 * side;
                p.line_segment([Pos2::new(mx - sx, plot.top() - 18.0), Pos2::new(mx + sx, plot.top() - 18.0)], Stroke::new(2.0, ui::ca(0x4ADE80, 220)));
                p.circle_filled(Pos2::new(mx - sx, plot.top() - 18.0), 3.0, ui::c(0x4ADE80));
                p.circle_filled(Pos2::new(mx + sx, plot.top() - 18.0), 3.0, ui::c(0x4ADE80));
                p.line_segment([Pos2::new(plot.left() - 18.0, my - sy), Pos2::new(plot.left() - 18.0, my + sy)], Stroke::new(2.0, ui::ca(0xF87171, 220)));
                p.circle_filled(Pos2::new(plot.left() - 18.0, my - sy), 3.0, ui::c(0xF87171));
                p.circle_filled(Pos2::new(plot.left() - 18.0, my + sy), 3.0, ui::c(0xF87171));
                ui::text(&p, plot.left() - 24.0, plot.top() - 52.0, Align2::LEFT_CENTER, format!("muX={:.3}  sdX={:.3}", stats.mean[0], stats.var[0].sqrt()), 9.2, ui::ca(0x86EFAC, 230));
                ui::text(&p, plot.left() + 4.0, plot.bottom() + 18.0, Align2::LEFT_CENTER, format!("muY={:.3}  sdY={:.3}", stats.mean[1], stats.var[1].sqrt()), 9.2, ui::ca(0xFCA5A5, 230));
                // Marginal density curves along bottom and left.
                let mx_pdf = marginal_pdf(stats, true, 120, 1.0);
                let my_pdf = marginal_pdf(stats, false, 120, 1.0);
                let max_x = mx_pdf.iter().copied().fold(1e-9f32, f32::max);
                let max_y = my_pdf.iter().copied().fold(1e-9f32, f32::max);
                let pts_x: Vec<Pos2> = mx_pdf.iter().enumerate().map(|(i, v)| Pos2::new(plot.left() + (i as f32 / 120.0) * side, plot.bottom() - 2.0 - (*v / max_x) * 24.0)).collect();
                p.add(Shape::line(pts_x, Stroke::new(1.4, ui::ca(0x4ADE80, 170))));
                let pts_y: Vec<Pos2> = my_pdf.iter().enumerate().map(|(i, v)| Pos2::new(plot.left() + 2.0 + (*v / max_y) * 24.0, plot.bottom() - (i as f32 / 120.0) * side)).collect();
                p.add(Shape::line(pts_y, Stroke::new(1.4, ui::ca(0xF87171, 170))));
            }
        }
        if stats.n > 1 && stats.surface_valid() {
            let mp = map(stats.mean[0], stats.mean[1]);
            if self.show_ellipse {
                for (k, al, width) in [(1.0f64, 235u8, 2.4f32), (2.0, 150, 1.5), (3.0, 80, 1.0)] {
                    let a = (stats.eigvals[0].max(0.0).sqrt() * k) as f32 * side;
                    let b = (stats.eigvals[1].max(0.0).sqrt() * k) as f32 * side;
                    let (u0, u1) = (stats.eigvecs_unit[0], stats.eigvecs_unit[1]);
                    let pts: Vec<Pos2> = (0..=96)
                        .map(|i| {
                            let t = i as f32 / 96.0 * std::f32::consts::TAU;
                            let lx = a as f64 * t.cos() as f64;
                            let ly = b as f64 * t.sin() as f64;
                            map(stats.mean[0] + u0[0] * lx + u1[0] * ly, stats.mean[1] + u0[1] * lx + u1[1] * ly)
                        })
                        .collect();
                    p.add(Shape::closed_line(pts, Stroke::new(width, Color32::from_rgba_unmultiplied(94, 234, 212, al))));
                }
            }
            for (idx, col, _) in [(0, ui::c(0xFDE047), "v1"), (1, ui::c(0x60A5FA), "v2")] {
                let u = stats.eigvecs_unit[idx];
                let len = stats.eigvals[idx].max(0.0).sqrt().max(0.02) as f32 * side * 1.45;
                let e = Pos2::new(mp.x + u[0] as f32 * len, mp.y - u[1] as f32 * len);
                p.line_segment([mp, e], Stroke::new(2.2, col));
                p.circle_filled(e, 4.0, col);
                ui::text(&p, e.x + 6.0, e.y - 6.0, Align2::LEFT_CENTER, format!("lambda{} = {:.4}", idx + 1, stats.eigvals[idx]), 9.5, col);
            }
            p.circle_filled(mp, 4.0, ui::GOLD);
            p.line_segment([Pos2::new(mp.x - 10.0, mp.y), Pos2::new(mp.x + 10.0, mp.y)], Stroke::new(1.6, ui::GOLD));
            p.line_segment([Pos2::new(mp.x, mp.y - 10.0), Pos2::new(mp.x, mp.y + 10.0)], Stroke::new(1.6, ui::GOLD));
        }
        for s in active.iter().rev() {
            let sp = map(s.x, s.y);
            p.circle_filled(sp, 3.4, ui::ca(0x7DD3FC, 225));
            p.circle_stroke(sp, 3.4, Stroke::new(0.8, Color32::from_rgba_unmultiplied(8, 15, 24, 160)));
        }
        ui::text(&p, rect.left() + 12.0, rect.top() + 10.0, Align2::LEFT_TOP, "Plane view · click / drag to add samples · 1σ / 2σ / 3σ ellipse", 11.0, ui::TEXT);
        ui::text(&p, rect.right() - 12.0, rect.top() + 10.0, Align2::RIGHT_TOP, format!("{} / {} samples", stats.n, self.samples.len()), 10.0, ui::MUTED);
        ui::text(&p, plot.right() - 8.0, plot.bottom() - 8.0, Align2::RIGHT_BOTTOM, "X", 10.5, ui::ca(0x86EFAC, 230));
        ui::text(&p, plot.left() + 8.0, plot.top() + 8.0, Align2::LEFT_TOP, "Y", 10.5, ui::ca(0xFCA5A5, 230));
        if resp.clicked() || (resp.dragged() && resp.drag_started()) {
            if let Some(pos) = resp.interact_pointer_pos() {
                let x = ((pos.x - plot.left()) / side) as f64;
                let y = ((plot.bottom() - pos.y) / side) as f64;
                if (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y) {
                    let last = self.active().last().map(|s| map(s.x, s.y));
                    if last.map(|q| q.distance(pos) > 7.0).unwrap_or(true) {
                        self.push(Sample { x, y });
                    }
                }
            }
        }
    }

    fn draw_surface(&mut self, ui: &mut egui::Ui, stats: &Stats, active: &[Sample], cdf: bool) {
        let size = Vec2::new(ui.available_width().max(420.0), ui.available_height().max(420.0));
        let (resp, p) = ui.allocate_painter(size, Sense::click_and_drag());
        let rect = resp.rect;
        if resp.double_clicked() {
            self.orbit = Orbit::new(0.55, 0.46, 3.15, 40.0);
        }
        self.orbit.handle(ui, &resp);
        p.rect_filled(rect, 8.0, ui::c(0x0B1120));
        p.rect_stroke(rect, 8.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
        let cam = Cam3::from_orbit(&self.orbit, rect);
        // Floor grid at y = -0.55.
        for k in -5..=5 {
            let c = k as f64 * 0.2;
            for line in [
                [V3::new(-1.0, -0.55, c), V3::new(1.0, -0.55, c)],
                [V3::new(c, -0.55, -1.0), V3::new(c, -0.55, 1.0)],
            ] {
                if let (Some((x0, y0, _)), Some((x1, y1, _))) = (cam.project(line[0]), cam.project(line[1])) {
                    p.line_segment([Pos2::new(x0, y0), Pos2::new(x1, y1)], Stroke::new(1.0, ui::ca(0x94A3B8, 32)));
                }
            }
        }
        let grid = if cdf { cdf_surface(stats, 30, 1.0) } else { pdf_surface(stats, 30, 1.0) };
        let side = grid.n + 1;
        let valid = stats.surface_valid() && grid.max_height > 0.0;
        let hmax = grid.max_height.max(1e-9) as f64;
        let vertex = |ix: usize, iy: usize| -> V3 {
            let h = if valid { grid.heights[ix * side + iy] as f64 } else { 0.0 };
            V3::new(
                (ix as f64 / grid.n as f64 - 0.5) * 2.0,
                (h / hmax) * 1.1 - 0.55,
                (iy as f64 / grid.n as f64 - 0.5) * 2.0,
            )
        };
        let mut quads: Vec<(f32, Vec<Pos2>, Color32)> = Vec::new();
        if valid {
            for ix in 0..grid.n {
                for iy in 0..grid.n {
                    let pts3 = [vertex(ix, iy), vertex(ix + 1, iy), vertex(ix + 1, iy + 1), vertex(ix, iy + 1)];
                    let h = (grid.heights[ix * side + iy] / grid.max_height).clamp(0.0, 1.0);
                    // Directional shading from the quad surface normal.
                    let n = (pts3[1].sub(pts3[0])).cross(pts3[3].sub(pts3[0])).norm();
                    let light = (0.45 + 0.55 * (n.x * 0.4 + n.y * 0.8 + n.z * 0.35).abs()).clamp(0.35, 1.15) as f32;
                    let base = height_color(h);
                    let col = Color32::from_rgb(
                        ((base.r() as f32 * light).min(255.0)) as u8,
                        ((base.g() as f32 * light).min(255.0)) as u8,
                        ((base.b() as f32 * light).min(255.0)) as u8,
                    );
                    let mut sp = Vec::with_capacity(4);
                    let mut dep = 0.0f32;
                    let mut ok = true;
                    for q in pts3 {
                        match cam.project(q) {
                            Some((x, y, d)) => {
                                sp.push(Pos2::new(x, y));
                                dep += d;
                            }
                            None => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok {
                        quads.push((dep * 0.25, sp, col));
                    }
                }
            }
        }
        quads.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, pts, col) in &quads {
            p.add(Shape::convex_polygon(pts.clone(), *col, Stroke::new(0.35, alpha(*col, 0.55))));
        }
        if !valid {
            if let Some((cx, cy, _)) = cam.project(V3::new(0.0, -0.55, 0.0)) {
                ui::text(&p, cx, cy - 20.0, Align2::CENTER_CENTER, "Add at least 3 non-collinear samples", 12.0, ui::MUTED);
            }
        }
        // Sample markers: on the surface for PDF, on the floor for CDF.
        for s in active {
            let h = if valid && !cdf {
                let d = stats.pdf(s.x, s.y) / hmax;
                d * 1.1 - 0.55
            } else {
                -0.55
            };
            let pt = V3::new((s.x - 0.5) * 2.0, h + 0.035, (s.y - 0.5) * 2.0);
            if let Some((px, py, _)) = cam.project(pt) {
                p.circle_filled(Pos2::new(px, py), 3.0, ui::ca(0x7DD3FC, 235));
                p.circle_stroke(Pos2::new(px, py), 3.0, Stroke::new(0.8, ui::ca(0x0B1120, 180)));
            }
        }
        // Bounding box / axes of the floor.
        let box_pts = [
            V3::new(-1.0, -0.55, -1.0),
            V3::new(1.0, -0.55, -1.0),
            V3::new(1.0, -0.55, 1.0),
            V3::new(-1.0, -0.55, 1.0),
            V3::new(-1.0, 0.55, -1.0),
            V3::new(1.0, 0.55, -1.0),
            V3::new(1.0, 0.55, 1.0),
            V3::new(-1.0, 0.55, 1.0),
        ];
        let edges = [(0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 7), (7, 4), (0, 4), (1, 5), (2, 6), (3, 7)];
        for (i, j) in edges {
            if let (Some((x0, y0, _)), Some((x1, y1, _))) = (cam.project(box_pts[i]), cam.project(box_pts[j])) {
                p.line_segment([Pos2::new(x0, y0), Pos2::new(x1, y1)], Stroke::new(1.0, ui::ca(0x94A3B8, 55)));
            }
        }
        // Click on the floor to add a sample.
        if resp.clicked() && !resp.dragged() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let nx = (pos.x - cam.center.x) / cam.focal as f32;
                let ny = (cam.center.y - pos.y) / cam.focal as f32;
                let dir = cam.fwd.add(cam.right.mul(nx as f64)).add(cam.up.mul(ny as f64)).norm();
                if dir.y.abs() > 1e-6 {
                    let t = (-0.55 - cam.eye.y) / dir.y;
                    let hit = cam.eye.add(dir.mul(t));
                    let sx = hit.x * 0.5 + 0.5;
                    let sy = hit.z * 0.5 + 0.5;
                    if (0.0..=1.0).contains(&sx) && (0.0..=1.0).contains(&sy) && t > 0.0 {
                        self.push(Sample { x: sx, y: sy });
                    }
                }
            }
        }
        let title = if cdf { "3D Gaussian CDF surface · click floor to add a sample" } else { "3D Gaussian PDF surface · click floor to add a sample" };
        ui::text(&p, rect.left() + 14.0, rect.top() + 12.0, Align2::LEFT_TOP, title, 11.0, ui::TEXT);
        ui::text(&p, rect.left() + 14.0, rect.top() + 28.0, Align2::LEFT_TOP, "Drag to orbit · scroll to zoom · double-click resets the camera", 10.0, ui::MUTED);
        ui::text(&p, rect.left() + 14.0, rect.bottom() - 18.0, Align2::LEFT_CENTER, format!("n = {} · lambda1 = {:.5} · lambda2 = {:.5} · rho = {:.3}", stats.n, stats.eigvals[0], stats.eigvals[1], stats.corr), 10.5, ui::MUTED);
        // Height colour bar.
        let bar = Rect::from_min_size(Pos2::new(rect.right() - 26.0, rect.top() + 52.0), Vec2::new(10.0, 120.0));
        for k in 0..24 {
            let t = 1.0 - k as f32 / 23.0;
            let y = bar.top() + k as f32 / 24.0 * bar.height();
            p.rect_filled(Rect::from_min_size(Pos2::new(bar.left(), y), Vec2::new(bar.width(), bar.height() / 24.0 + 0.5)), 0.0, height_color(t));
        }
        ui::text(&p, bar.left() - 4.0, bar.top() - 8.0, Align2::RIGHT_BOTTOM, if cdf { "1.0" } else { "max" }, 9.0, ui::MUTED);
        ui::text(&p, bar.left() - 4.0, bar.bottom() + 8.0, Align2::RIGHT_TOP, "0", 9.0, ui::MUTED);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let cfg = config::gaussian();
        let active = self.active().to_vec();
        let stats = Stats::from_samples(&active);
        if self.tex_dirty {
            self.rebuild_texture(ctx, &stats);
        }
        ui::app_header(ui, "Gaussian Estimator", "Parameters of a Gaussian distribution will be estimated", ui::PURPLE);
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(322.0, body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("gauss-mathnx-controls").auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(306.0);
                    ui.label(egui::RichText::new(&cfg.intro).size(11.0).color(ui::TEXT));
                    ui.label(egui::RichText::new(&cfg.subtitle).size(10.5).color(ui::MUTED));
                    ui::section_title(ui, "Samples");
                    ui.horizontal(|ui| {
                        if ui.add_enabled(self.history > 0, egui::Button::new("Undo")).clicked() {
                            self.samples.truncate(self.history.min(self.samples.len()).saturating_sub(1));
                            self.history = self.samples.len();
                            self.tex_dirty = true;
                        }
                        if ui.add_enabled(self.history < self.samples.len(), egui::Button::new("Redo")).clicked() {
                            self.history = (self.history + 1).min(self.samples.len());
                            self.tex_dirty = true;
                        }
                        if ui.add_enabled(self.history > 0, egui::Button::new(&cfg.texts.clear)).clicked() {
                            self.samples.clear();
                            self.history = 0;
                            self.tex_dirty = true;
                        }
                        if ui.button("Random").clicked() { self.random_cluster(); }
                    });
                    let mut h = self.history.min(self.samples.len());
                    let hist_label = format!("{} ({}/{})", cfg.texts.history, h, self.samples.len());
                    if ui.add(egui::Slider::new(&mut h, 0..=self.samples.len()).text(hist_label)).changed() {
                        self.history = h;
                        self.tex_dirty = true;
                    }
                    ui::section_title(ui, &cfg.texts.view_3d);
                    ui.horizontal(|ui| {
                        for (v, label) in [(GaussView::Plane, cfg.texts.view_none.as_str()), (GaussView::Pdf, cfg.texts.view_pdf.as_str()), (GaussView::Cdf, cfg.texts.view_cdf.as_str())] {
                            if ui.selectable_label(self.view == v, label).clicked() { self.view = v; }
                        }
                    });
                    if self.view == GaussView::Plane {
                        ui.checkbox(&mut self.show_density, "Density colour map");
                        ui.checkbox(&mut self.show_ellipse, "Covariance ellipse + eigenvectors");
                        ui.checkbox(&mut self.show_marginals, "Marginal projections + density");
                    } else {
                        ui.label(egui::RichText::new(&cfg.texts.drag_hint).size(10.3).color(ui::MUTED));
                    }
                    ui::section_title(ui, &cfg.texts.estimations);
                    ui.label(format!("Number of samples: {}", stats.n));
                    if stats.n > 0 {
                        let f = |v: f64| format!("{:.5}", v);
                        ui.label(format!("{} = {}", cfg.axis_labels.mean_x, f(stats.mean[0])));
                        ui.label(format!("{} = {}", cfg.axis_labels.mean_y, f(stats.mean[1])));
                        ui.label(format!("σX = {}   σY = {}", f(stats.var[0]), f(stats.var[1])));
                        ui.label(format!("{} = {}   {} = {}", cfg.axis_labels.std_x, f(stats.var[0].sqrt()), cfg.axis_labels.std_y, f(stats.var[1].sqrt())));
                        ui.label(format!("KXY = KYX = {}", f(stats.cov)));
                        ui.label(format!("ρXY = {:.5}", stats.corr));
                        ui.label(format!("ΣXY = [{}, {}; {}, {}]", f(stats.cov_matrix[0]), f(stats.cov_matrix[1]), f(stats.cov_matrix[2]), f(stats.cov_matrix[3])));
                        ui.label(format!("{} = {:.5}   {} = {:.5}", cfg.axis_labels.eigenvalue_1, stats.eigvals[0], cfg.axis_labels.eigenvalue_2, stats.eigvals[1]));
                        ui.label(format!("v1 = ({:+.4}, {:+.4})   v2 = ({:+.4}, {:+.4})", stats.eigvecs_unit[0][0], stats.eigvecs_unit[0][1], stats.eigvecs_unit[1][0], stats.eigvecs_unit[1][1]));
                        if stats.surface_valid() {
                            ui.colored_label(ui::TEAL, "Gaussian fit valid");
                        } else {
                            ui.colored_label(ui::ORANGE, "Need at least 3 non-collinear samples with positive variance.");
                        }
                    }
                    ui::section_title(ui, &cfg.texts.calculation);
                    for formula in &cfg.formulas {
                        ui.label(egui::RichText::new(formula).monospace().size(9.8).color(ui::MUTED));
                    }
                });
            });
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                match self.view {
                    GaussView::Plane => self.draw_plane(ui, &stats, &active),
                    GaussView::Pdf => self.draw_surface(ui, &stats, &active, false),
                    GaussView::Cdf => self.draw_surface(ui, &stats, &active, true),
                }
            });
        });
    }
}
