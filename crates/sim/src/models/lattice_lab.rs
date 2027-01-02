//! 22 · MATHNX EXPLORER — square, simple and hexagonal lattices
//! (semantics ported from Dirk Brockmann's ISC-licensed `lattices` algorithms).
use crate::models::Metric;
use crate::Input;
use mathnx_gfx::*;
use mathnx_math::lattices::{Boundary, Lattice, LatticeKind, Neighborhood};
use mathnx_math::rng::Mulberry32 as Rng;

const BG_TOP: u32 = 0x090D17;
const BG_BOT: u32 = 0x050810;
const ACCENT: u32 = 0x14B8A6;
const CELL_A: u32 = 0x38BDF8;
const CELL_B: u32 = 0x818CF8;
const NODE: u32 = 0x7DD3FC;
const NODE_BOUNDARY: u32 = 0xFB923C;
const POINT: u32 = 0xF472B6;
const HOVER: u32 = 0xFDE047;
const NEIGHBOR: u32 = 0x22D3EE;

pub struct LatticeLab {
    kind: i32,
    size: i32,
    boundary: i32,
    hood: i32,
    points_n: i32,
    scale: f64,
    lattice: Lattice,
    bounds: (f64, f64, f64, f64),
    points: Vec<(usize, f64, f64)>,
    seed: u32,
    hover: Option<usize>,
    pinned: Option<usize>,
}

impl LatticeLab {
    pub fn new() -> Self {
        let mut m = LatticeLab {
            kind: 0,
            size: 5,
            boundary: 0,
            hood: 0,
            points_n: 40,
            scale: 1.0,
            lattice: Lattice::square(1),
            bounds: (-0.5, 0.5, -0.5, 0.5),
            points: Vec::new(),
            seed: 7,
            hover: None,
            pinned: None,
        };
        m.rebuild();
        m
    }

    fn kind_enum(&self) -> LatticeKind {
        match self.kind {
            1 => LatticeKind::SquareSimple,
            2 => LatticeKind::Hex,
            _ => LatticeKind::Square,
        }
    }

    fn kind_name(&self) -> &'static str {
        match self.kind {
            1 => "square simple",
            2 => "hexagonal",
            _ => "square",
        }
    }

    fn rebuild(&mut self) {
        let kind = self.kind_enum();
        let size = self.size.clamp(2, 10) as usize;
        let mut lat = match kind {
            LatticeKind::Square => Lattice::square(size),
            LatticeKind::SquareSimple => Lattice::square_simple(size),
            LatticeKind::Hex => Lattice::hex(size),
        };
        lat.set_boundary(if self.boundary == 1 {
            Boundary::Dirichlet
        } else {
            Boundary::Periodic
        });
        if kind != LatticeKind::Hex {
            lat.set_hood(if self.hood == 1 {
                Neighborhood::N4
            } else {
                Neighborhood::N8
            });
        }
        if kind != LatticeKind::SquareSimple {
            lat.set_scale(self.scale);
        }
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for i in 0..lat.node_count {
            for (x, y) in lat.cell(i) {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
        if !min_x.is_finite() {
            (min_x, max_x, min_y, max_y) = (-0.5, 0.5, -0.5, 0.5);
        }
        let px = (max_x - min_x) * 0.035 + 1e-6;
        let py = (max_y - min_y) * 0.035 + 1e-6;
        self.bounds = (min_x - px, max_x + px, min_y - py, max_y + py);
        self.lattice = lat;
        if let Some(id) = self.hover {
            if id >= self.lattice.node_count {
                self.hover = None;
            }
        }
        if let Some(id) = self.pinned {
            if id >= self.lattice.node_count {
                self.pinned = None;
            }
        }
        self.resample();
    }

    fn resample(&mut self) {
        self.points.clear();
        let n = self.lattice.node_count;
        let count = (self.points_n.max(0) as usize).min(n);
        if count == 0 || n == 0 {
            return;
        }
        let mut rng = Rng::new(self.seed ^ (n as u32).rotate_left(13));
        let stride = pick_stride(n);
        let start = (self.seed as usize) % n;
        for k in 0..count {
            let idx = (start + k * stride) % n;
            let (x, y) = {
                let mut f = || rng.next_f64();
                self.lattice.random_interior_point(idx, &mut f)
            };
            self.points.push((idx, x, y));
        }
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.seed = 7;
        self.hover = None;
        self.pinned = None;
        self.rebuild();
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "kind" => {
                let v = value.round().clamp(0.0, 2.0) as i32;
                if v != self.kind {
                    self.kind = v;
                    self.hover = None;
                    self.pinned = None;
                    self.rebuild();
                }
            }
            "size" => {
                let v = value.round().clamp(2.0, 10.0) as i32;
                if v != self.size {
                    self.size = v;
                    self.hover = None;
                    self.pinned = None;
                    self.rebuild();
                }
            }
            "boundary" => {
                let v = value.round().clamp(0.0, 1.0) as i32;
                if v != self.boundary {
                    self.boundary = v;
                    self.rebuild();
                }
            }
            "hood" => {
                let v = value.round().clamp(0.0, 1.0) as i32;
                if v != self.hood {
                    self.hood = v;
                    self.rebuild();
                }
            }
            "scale" => {
                let v = value.clamp(0.4, 2.0);
                if (v - self.scale).abs() > 1e-9 {
                    self.scale = v;
                    self.rebuild();
                }
            }
            "points" => {
                let v = value.round().clamp(0.0, 120.0) as i32;
                if v != self.points_n {
                    self.points_n = v;
                    self.resample();
                }
            }
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "resample" => {
                self.seed = self.seed.wrapping_add(1);
                self.resample();
            }
            "pin_center" => {
                let n = self.lattice.node_count;
                if n > 0 {
                    let center = (0..n)
                        .min_by(|&a, &b| {
                            let da = self.lattice.nodes[a].x.abs() + self.lattice.nodes[a].y.abs();
                            let db = self.lattice.nodes[b].x.abs() + self.lattice.nodes[b].y.abs();
                            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .unwrap_or(0);
                    self.pinned = if self.pinned == Some(center) {
                        None
                    } else {
                        Some(center)
                    };
                }
            }
            _ => {}
        }
    }

    fn board_rect(w: f64, h: f64) -> (f64, f64, f64) {
        let left = 30.0;
        let top = 82.0;
        let avail_w = (w - 60.0).max(120.0);
        let avail_h = (h - 82.0 - 42.0).max(96.0);
        let side = avail_w.min(avail_h).min(w * 0.68).max(110.0);
        let left = left + (avail_w - side) * 0.5;
        let top = top + (avail_h - side) * 0.5;
        (left, top, side)
    }

    fn map(&self, left: f64, top: f64, side: f64) -> (f64, f64, f64) {
        let (min_x, max_x, min_y, max_y) = self.bounds;
        let ww = (max_x - min_x).max(1e-9);
        let wh = (max_y - min_y).max(1e-9);
        let s = side / ww.max(wh);
        let ox = left + (side - ww * s) * 0.5 - min_x * s;
        let oy = top + (side - wh * s) * 0.5 - min_y * s;
        (s, ox, oy)
    }

    fn to_screen(&self, x: f64, y: f64, left: f64, top: f64, side: f64) -> (f64, f64) {
        let (s, ox, oy) = self.map(left, top, side);
        (ox + x * s, oy + y * s)
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        self.step(0.0, input, w, h);
    }

    pub fn step(&mut self, _dt: f64, input: &Input, w: f64, h: f64) {
        let (left, top, side) = Self::board_rect(w, h);
        let mut found = None;
        if input.inside
            && input.x >= left - 20.0
            && input.x <= left + side + 20.0
            && input.y >= top - 20.0
            && input.y <= top + side + 20.0
        {
            let (s, ox, oy) = self.map(left, top, side);
            let wx = (input.x - ox) / s;
            let wy = (input.y - oy) / s;
            let hit_r = 12.0 / s.max(1e-6);
            let mut best = hit_r;
            for node in &self.lattice.nodes {
                let d = ((node.x - wx).powi(2) + (node.y - wy).powi(2)).sqrt();
                if d <= best {
                    best = d;
                    found = Some(node.id);
                }
            }
        }
        self.hover = found;
        if input.pressed {
            if let Some(id) = found {
                self.pinned = if self.pinned == Some(id) {
                    None
                } else {
                    Some(id)
                };
            } else {
                self.pinned = None;
            }
        }
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, _time: f64, _input: &Input) {
        p.scene_bg(
            w,
            h,
            c(BG_TOP),
            c(BG_BOT),
            &[(
                w * 0.5,
                h * 0.45,
                w * 0.62,
                h * 0.7,
                rgba(20.0, 184.0, 166.0, 0.055),
            )],
            0.45,
        );
        let (left, top, side) = Self::board_rect(w, h);
        let narrow = w < 520.0;
        p.text_tracked(
            "MATHNX EXPLORER",
            26.0,
            56.0,
            Face::Mono,
            if narrow { 8.0 } else { 9.5 },
            rgba(153.0, 246.0, 228.0, 0.72),
            "left",
            1.6,
        );
        p.text(
            &format!(
                "{} · N {} · {} · {}",
                self.kind_name(),
                self.lattice.n_param,
                if self.boundary == 1 {
                    "Dirichlet"
                } else {
                    "Periodic"
                },
                if self.kind == 2 {
                    "6-neighbour".to_string()
                } else if self.hood == 1 {
                    "n4".to_string()
                } else {
                    "n8".to_string()
                }
            ),
            w - 26.0,
            56.0,
            Face::Mono,
            9.0,
            rgba(215.0, 228.0, 255.0, 0.62),
            "right",
        );

        // board card
        p.fill_rrect_solid(
            left - 10.0,
            top - 10.0,
            side + 20.0,
            side + 20.0,
            18.0,
            ca(0x0D1424, 0.94),
        );
        p.stroke_rrect(
            left - 10.0,
            top - 10.0,
            side + 20.0,
            side + 20.0,
            18.0,
            ca(ACCENT, 0.20),
            1.2,
        );

        let lat = &self.lattice;
        let (scale, _, _) = self.map(left, top, side);

        // cells
        for (i, node) in lat.nodes.iter().enumerate() {
            let cell = lat.cell(i);
            if cell.len() < 3 {
                continue;
            }
            let pts: Vec<(f64, f64)> = cell
                .iter()
                .map(|&(x, y)| self.to_screen(x, y, left, top, side))
                .collect();
            let checker = (node.m + node.n).rem_euclid(2);
            let fill = if checker == 0 {
                ca(CELL_A, 0.085)
            } else {
                ca(CELL_B, 0.085)
            };
            p.fill_poly(&pts, fill);
            let boundary = self.boundary == 1 && node.is_boundary;
            let stroke = if boundary {
                ca(NODE_BOUNDARY, 0.55)
            } else {
                rgba(148.0, 163.0, 184.0, 0.18)
            };
            p.polyline_closed(&pts, stroke, if boundary { 1.4 } else { 0.9 });
            if boundary {
                p.fill_poly(&pts, ca(NODE_BOUNDARY, 0.16));
            }
        }

        // undirected neighbour edges (skip wrap-around seams)
        let max_jump = lat.dx * 2.25;
        let edges = lat.edges();
        for (a, b) in edges {
            let na = &lat.nodes[a];
            let nb = &lat.nodes[b];
            let dist = ((na.x - nb.x).powi(2) + (na.y - nb.y).powi(2)).sqrt();
            if dist > max_jump {
                continue;
            }
            let (x0, y0) = self.to_screen(na.x, na.y, left, top, side);
            let (x1, y1) = self.to_screen(nb.x, nb.y, left, top, side);
            p.line(x0, y0, x1, y1, rgba(148.0, 163.0, 184.0, 0.30), 0.9);
        }

        // hovered / pinned neighbourhood with periodic ghost images
        let active = self.hover.or(self.pinned);
        if let Some(id) = active {
            if let Some(node) = lat.nodes.get(id) {
                let (nx0, ny0) = self.to_screen(node.x, node.y, left, top, side);
                for &nb_id in &node.neighbors {
                    let nb = &lat.nodes[nb_id];
                    let mut gx = nb.x;
                    let mut gy = nb.y;
                    let dist = ((nb.x - node.x).powi(2) + (nb.y - node.y).powi(2)).sqrt();
                    if dist > max_jump {
                        match self.kind {
                            2 => {
                                let dl = (nb.m - node.m) as f64;
                                let dm = (nb.n - node.n) as f64;
                                let by = lat.dx * 3.0f64.sqrt() / 2.0;
                                gx = node.x + dl * lat.dx + dm * lat.dx * 0.5;
                                gy = node.y + dm * by;
                            }
                            _ => {
                                gx = node.x + (nb.m - node.m) as f64 * lat.dx;
                                gy = node.y + (nb.n - node.n) as f64 * lat.dx;
                            }
                        }
                    }
                    let (gx0, gy0) = self.to_screen(gx, gy, left, top, side);
                    p.line(nx0, ny0, gx0, gy0, ca(NEIGHBOR, 0.85), 1.8);
                    if dist > max_jump {
                        p.fill_circle(gx0, gy0, 3.0, ca(NEIGHBOR, 0.45));
                    }
                }
            }
        }

        // deterministic interior points
        for &(_idx, x, y) in &self.points {
            let (sx, sy) = self.to_screen(x, y, left, top, side);
            p.fill_circle(sx, sy, 2.8, ca(POINT, 0.90));
        }

        // nodes
        let node_r = (3.3 * (scale / 320.0).sqrt()).clamp(2.2, 4.6);
        for node in &lat.nodes {
            let (sx, sy) = self.to_screen(node.x, node.y, left, top, side);
            let is_active = self.hover == Some(node.id) || self.pinned == Some(node.id);
            if is_active {
                let col = if self.pinned == Some(node.id) {
                    rgba(255.0, 255.0, 255.0, 0.22)
                } else {
                    rgba(253.0, 224.0, 71.0, 0.28)
                };
                p.fill_circle(sx, sy, node_r * 2.5, col);
            }
            let base = if node.is_boundary {
                NODE_BOUNDARY
            } else {
                NODE
            };
            p.fill_circle(
                sx,
                sy,
                if is_active { node_r * 1.35 } else { node_r },
                c(base),
            );
            if self.pinned == Some(node.id) {
                p.stroke_circle(sx, sy, node_r * 1.95, c(0xFFFFFF), 1.5);
            }
        }

        // active cell outline + ghost neighbour ring
        if let Some(id) = active {
            if let Some(node) = lat.nodes.get(id) {
                let cell = lat.cell(id);
                if cell.len() >= 3 {
                    let pts: Vec<(f64, f64)> = cell
                        .iter()
                        .map(|&(x, y)| self.to_screen(x, y, left, top, side))
                        .collect();
                    p.polyline_closed(&pts, c(HOVER), 2.2);
                }
                for &nb_id in &node.neighbors {
                    let nb = &lat.nodes[nb_id];
                    let dist = ((nb.x - node.x).powi(2) + (nb.y - node.y).powi(2)).sqrt();
                    if dist > max_jump {
                        let (gx, gy) = match self.kind {
                            2 => {
                                let dl = (nb.m - node.m) as f64;
                                let dm = (nb.n - node.n) as f64;
                                let by = lat.dx * 3.0f64.sqrt() / 2.0;
                                (node.x + dl * lat.dx + dm * lat.dx * 0.5, node.y + dm * by)
                            }
                            _ => (
                                node.x + (nb.m - node.m) as f64 * lat.dx,
                                node.y + (nb.n - node.n) as f64 * lat.dx,
                            ),
                        };
                        let (sx, sy) = self.to_screen(gx, gy, left, top, side);
                        p.stroke_circle(sx, sy, 4.0, ca(NEIGHBOR, 0.75), 1.2);
                    }
                }
            }
        }

        // footer stats / inspector
        let mean_deg = lat.mean_degree();
        let bc = lat.boundary_cells().len();
        let footer = format!(
            "nodes {}  ·  mean degree {:.2}  ·  boundary cells {}  ·  dx {:.4}  ·  L {:.3}",
            lat.node_count, mean_deg, bc, lat.dx, lat.l
        );
        if !narrow {
            p.text(
                &footer,
                left,
                h - 22.0,
                Face::Mono,
                8.6,
                rgba(185.0, 200.0, 222.0, 0.70),
                "left",
            );
        }
        if let Some(id) = active {
            if let Some(node) = lat.nodes.get(id) {
                let indices = match self.kind_enum() {
                    LatticeKind::Hex => format!("l={} m={} n={}", node.m, node.n, node.n3),
                    _ => format!("m={} n={}", node.m, node.n),
                };
                let pt = self
                    .points
                    .iter()
                    .find(|(i, _, _)| *i == id)
                    .map(|(_, x, y)| format!("  ·  interior point ({:.3}, {:.3})", x, y))
                    .unwrap_or_default();
                let line = format!(
                    "#{}  ({:.3}, {:.3})  {}  deg {}{}",
                    id,
                    node.x,
                    node.y,
                    indices,
                    node.neighbors.len(),
                    pt
                );
                p.fill_rrect_solid(
                    left - 6.0,
                    h - 40.0,
                    8.0 + p.measure_text(&line, Face::Mono, 8.8) + 14.0,
                    24.0,
                    7.0,
                    ca(0x0B1220, 0.92),
                );
                p.text(
                    &line,
                    left + 8.0,
                    h - 24.0,
                    Face::Mono,
                    8.8,
                    c(0xE2E8F0),
                    "left",
                );
            }
        }
        let _ = NODE;
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        let lat = &self.lattice;
        let mut out = vec![
            Metric::new("Kind", format!("{} · {}", self.kind_name(), self.kind), ""),
            Metric::new("Nodes", format!("{}", lat.node_count), ""),
            Metric::new("Mean degree", format!("{:.2}", lat.mean_degree()), ""),
            Metric::new(
                "Boundary cells",
                format!("{}", lat.boundary_cells().len()),
                "",
            ),
            Metric::new("Scale L", format!("{:.3}", lat.l), ""),
            Metric::new("Cell size dx", format!("{:.4}", lat.dx), ""),
        ];
        if let Some(id) = self.hover.or(self.pinned) {
            if let Some(node) = lat.nodes.get(id) {
                out.push(Metric::new(
                    "Selected node",
                    format!("#{} · degree {}", id, node.neighbors.len()),
                    "",
                ));
                out.push(Metric::new(
                    "Coordinates",
                    format!("({:.3}, {:.3})", node.x, node.y),
                    "",
                ));
            }
        }
        out
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.lattice.node_count as f64, self.lattice.mean_degree()]
    }
}

fn pick_stride(n: usize) -> usize {
    if n <= 1 {
        return 1;
    }
    let mut s = ((n as f64) * 0.61803398875).round() as usize;
    s = s.max(1).min(n - 1);
    let mut guard = 0;
    while gcd(s, n) != 1 && guard < 64 {
        s = (s % (n - 1)) + 1;
        guard += 1;
    }
    s
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lattice_lab_switches_kinds_and_params() {
        let mut m = LatticeLab::new();
        assert_eq!(m.lattice.node_count, 121);
        m.set_param("kind", 2.0, 800.0, 600.0);
        assert_eq!(m.lattice.kind, LatticeKind::Hex);
        assert_eq!(m.lattice.node_count, 91);
        m.set_param("boundary", 1.0, 800.0, 600.0);
        assert_eq!(m.lattice.boundary_cells().len(), 30);
        m.set_param("kind", 1.0, 800.0, 600.0);
        assert_eq!(m.lattice.kind, LatticeKind::SquareSimple);
        m.set_param("size", 6.0, 800.0, 600.0);
        assert_eq!(m.lattice.node_count, 36);
        m.action("resample");
        m.action("pin_center");
        assert!(m.pinned.is_some());
        let tel = m.telemetry();
        assert!(tel
            .iter()
            .all(|t| t.value.chars().any(|c| c.is_ascii_digit())));
    }
}
