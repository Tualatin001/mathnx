//! Engineering: a stiffness-solved Warren truss, a twin-tower seismic damper
//! comparison, and a cutaway four-stroke piston engine with a live P–V diagram.
use crate::gfx::*;
use crate::models::Metric;
use crate::Input;
use std::collections::VecDeque;

// ═══════════════════════════════════════════════════════════════════════
//  07 · TRUSS BRIDGE
// ═══════════════════════════════════════════════════════════════════════

const TRUSS_PANELS: usize = 8;
const TRUSS_L: f64 = 10.0;
const TRUSS_EA0: f64 = 380_000.0;
const TENSION_CAP: f64 = 240.0;
const COMPRESSION_CAP: f64 = 200.0;

pub struct TrussBridge {
    load: f64,
    position: f64,
    depth: f64,
    stiffness: f64,
    nodes: Vec<(f64, f64)>,
    members: Vec<(usize, usize)>,
    disp: Vec<[f64; 2]>,
    forces: Vec<f64>,
    peak_tension: f64,
    peak_compression: f64,
    deflection_mm: f64,
    max_disp_m: f64,
    utilization: f64,
    r_left: f64,
    r_right: f64,
    scope_v: f64,
}

fn gauss_solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for col in 0..n {
        let mut piv = col;
        let mut best = a[col][col].abs();
        for r in (col + 1)..n {
            let v = a[r][col].abs();
            if v > best {
                best = v;
                piv = r;
            }
        }
        if piv != col {
            a.swap(col, piv);
            b.swap(col, piv);
        }
        let d = a[col][col];
        if d.abs() < 1e-12 {
            continue;
        }
        for r in (col + 1)..n {
            let f = a[r][col] / d;
            if f.abs() < 1e-18 {
                continue;
            }
            for c in col..n {
                a[r][c] -= f * a[col][c];
            }
            b[r] -= f * b[col];
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut s = b[i];
        for c in (i + 1)..n {
            s -= a[i][c] * x[c];
        }
        x[i] = s / if a[i][i].abs() < 1e-12 {
            1e-12
        } else {
            a[i][i]
        };
    }
    x
}

impl TrussBridge {
    pub fn new() -> Self {
        let mut t = TrussBridge {
            load: 80.0,
            position: 0.5,
            depth: 1.5,
            stiffness: 1.0,
            nodes: Vec::new(),
            members: Vec::new(),
            disp: Vec::new(),
            forces: Vec::new(),
            peak_tension: 0.0,
            peak_compression: 0.0,
            deflection_mm: 0.0,
            max_disp_m: 0.0,
            utilization: 0.0,
            r_left: 0.0,
            r_right: 0.0,
            scope_v: 0.0,
        };
        t.solve();
        t
    }

    fn geometry(&self) -> (Vec<(f64, f64)>, Vec<(usize, usize)>) {
        let n = TRUSS_PANELS;
        let dx = TRUSS_L / n as f64;
        let mut nodes = Vec::with_capacity(2 * n + 1);
        for i in 0..=n {
            nodes.push((i as f64 * dx, 0.0));
        }
        for j in 0..n {
            nodes.push(((j as f64 + 0.5) * dx, self.depth));
        }
        let mut members = Vec::with_capacity(4 * n);
        for i in 0..n {
            members.push((i, i + 1));
        }
        for j in 0..(n - 1) {
            members.push((n + 1 + j, n + 1 + j + 1));
        }
        for j in 0..n {
            let top = n + 1 + j;
            members.push((top, j));
            members.push((top, j + 1));
        }
        (nodes, members)
    }

    fn solve(&mut self) {
        let (nodes, members) = self.geometry();
        let nn = nodes.len();
        let ndof = 2 * nn;
        let constrained = [0usize, 1, 2 * TRUSS_PANELS + 1];
        let mut map = vec![usize::MAX; ndof];
        let mut free_count = 0;
        for d in 0..ndof {
            if !constrained.contains(&d) {
                map[d] = free_count;
                free_count += 1;
            }
        }
        let mut k = vec![vec![0.0; free_count]; free_count];
        let mut f = vec![0.0; free_count];
        let ea = TRUSS_EA0 * self.stiffness;
        for &(a, b) in &members {
            let (xa, ya) = nodes[a];
            let (xb, yb) = nodes[b];
            let dx = xb - xa;
            let dy = yb - ya;
            let len = (dx * dx + dy * dy).sqrt();
            let c = dx / len;
            let s = dy / len;
            let kk = ea / len;
            let v = [-c, -s, c, s];
            let dofs = [2 * a, 2 * a + 1, 2 * b, 2 * b + 1];
            for i in 0..4 {
                if map[dofs[i]] == usize::MAX {
                    continue;
                }
                for j in 0..4 {
                    if map[dofs[j]] == usize::MAX {
                        continue;
                    }
                    k[map[dofs[i]]][map[dofs[j]]] += kk * v[i] * v[j];
                }
            }
        }
        let x_load = self.position.clamp(0.02, 0.98) * TRUSS_L;
        let dx = TRUSS_L / TRUSS_PANELS as f64;
        let t = x_load / dx;
        let mut i = t.floor() as usize;
        if i >= TRUSS_PANELS {
            i = TRUSS_PANELS - 1;
        }
        let frac = (t - i as f64).clamp(0.0, 1.0);
        let load = self.load;
        if map[2 * i + 1] != usize::MAX {
            f[map[2 * i + 1]] -= load * (1.0 - frac);
        }
        if map[2 * (i + 1) + 1] != usize::MAX {
            f[map[2 * (i + 1) + 1]] -= load * frac;
        }
        let uf = gauss_solve(k, f);
        let mut u = vec![0.0; ndof];
        for d in 0..ndof {
            if map[d] != usize::MAX {
                u[d] = uf[map[d]];
            }
        }
        let mut forces = Vec::with_capacity(members.len());
        let mut peak_t = 0.0_f64;
        let mut peak_c = 0.0_f64;
        let mut util = 0.0_f64;
        for &(a, b) in &members {
            let (xa, ya) = nodes[a];
            let (xb, yb) = nodes[b];
            let dxm = xb - xa;
            let dym = yb - ya;
            let len = (dxm * dxm + dym * dym).sqrt();
            let c = dxm / len;
            let s = dym / len;
            let force = ea / len * (c * (u[2 * b] - u[2 * a]) + s * (u[2 * b + 1] - u[2 * a + 1]));
            forces.push(force);
            if force >= 0.0 {
                peak_t = peak_t.max(force);
                util = util.max(force / TENSION_CAP);
            } else {
                peak_c = peak_c.max(-force);
                util = util.max(-force / COMPRESSION_CAP);
            }
        }
        let disp: Vec<[f64; 2]> = (0..nn).map(|i| [u[2 * i], u[2 * i + 1]]).collect();
        let defl = -((1.0 - frac) * u[2 * i + 1] + frac * u[2 * (i + 1) + 1]) * 1000.0;
        let max_disp = disp
            .iter()
            .map(|d| (d[0] * d[0] + d[1] * d[1]).sqrt())
            .fold(0.0_f64, f64::max);
        self.r_right = load * self.position.clamp(0.0, 1.0);
        self.r_left = load - self.r_right;
        self.nodes = nodes;
        self.members = members;
        self.disp = disp;
        self.forces = forces;
        self.peak_tension = peak_t;
        self.peak_compression = peak_c;
        self.deflection_mm = defl;
        self.max_disp_m = max_disp;
        self.utilization = util;
        self.scope_v = defl;
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.solve();
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "load" => self.load = value.clamp(0.0, 180.0),
            "position" => self.position = value.clamp(0.03, 0.97),
            "depth" => self.depth = value.clamp(0.8, 2.6),
            "stiffness" => self.stiffness = value.clamp(0.4, 2.0),
            _ => return,
        }
        self.solve();
    }

    pub fn action(&mut self, _key: &str) {}

    pub fn step(&mut self, _dt: f64, input: &Input, w: f64, h: f64) {
        // dragging across the truss repositions the rolling load
        let lay = self.view(w, h);
        let (x0, pxm) = (lay.0, lay.1);
        if input.down {
            let on_span = input.x > x0 - 40.0 && input.x < x0 + TRUSS_L * pxm + 40.0;
            let near_truss = input.y > lay.5 - 80.0 && input.y < lay.4 + 150.0;
            if on_span && near_truss {
                let np = ((input.x - x0) / (TRUSS_L * pxm)).clamp(0.04, 0.96);
                if (np - self.position).abs() > 0.002 {
                    self.position = np;
                    self.solve();
                }
            }
        }
    }

    /// (x0, px_per_m_x, cy_struct, exag, deck_y, top_y, px_per_m_y)
    fn view(&self, w: f64, h: f64) -> (f64, f64, f64, f64, f64, f64, f64) {
        let span_px = w * 0.75;
        let pxm = span_px / TRUSS_L;
        let pxmy = pxm * 1.85;
        let cy_struct = h * 0.435;
        let disp_d = self.depth * pxmy;
        let deck_y = cy_struct + disp_d * 0.5;
        let top_y = cy_struct - disp_d * 0.5;
        let exag = if self.max_disp_m > 1e-7 {
            (0.030 * TRUSS_L / (self.max_disp_m * 1.35)).clamp(12.0, 190.0)
        } else {
            40.0
        };
        (w * 0.125, pxm, cy_struct, exag, deck_y, top_y, pxmy)
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, _input: &Input) {
        let (x0, pxm, _cy_struct, exag, deck_y, top_y, pxmy) = self.view(w, h);
        let overloaded = self.utilization > 1.0 && self.load > 0.0;
        let over = (self.utilization - 1.0).max(0.0);

        p.scene_bg(
            w,
            h,
            c(0x07111B),
            c(0x04080E),
            &[
                (
                    w * 0.5,
                    h * 0.44,
                    w.max(h) * 0.58,
                    w.max(h) * 0.58,
                    rgba(70.0, 190.0, 200.0, 0.07),
                ),
                (
                    w * 0.14,
                    h * 0.2,
                    w * 0.36,
                    w * 0.36,
                    rgba(80.0, 130.0, 240.0, 0.04),
                ),
            ],
            0.55,
        );
        grid_lines(
            p,
            26.0,
            0.0,
            w - 52.0,
            h - 36.0,
            30.0,
            30.0,
            rgba(160.0, 205.0, 235.0, 0.045),
            1.0,
        );
        dot_grid(
            p,
            26.0,
            0.0,
            w - 52.0,
            h - 36.0,
            30.0,
            rgba(190.0, 230.0, 255.0, 0.10),
            0.8,
        );

        let sx_shake = if overloaded {
            (time * 47.0).sin() * (1.6 + 2.4 * over.min(1.0))
        } else {
            0.0
        };
        let sy_shake = if overloaded {
            (time * 61.0).cos() * (0.8 + 1.2 * over.min(1.0))
        } else {
            0.0
        };

        let map_orig = |x: f64, y: f64| -> (f64, f64) { (x0 + x * pxm, deck_y - y * pxmy) };
        let map_def = |i: usize| -> (f64, f64) {
            let (nx, ny) = self.nodes[i];
            let ux = self.disp[i][0];
            let uy = self.disp[i][1];
            (
                x0 + nx * pxm + ux * exag * pxm + sx_shake,
                deck_y - ny * pxmy + uy * exag * pxm * 1.35 + sy_shake,
            )
        };

        // undeformed ghost frame
        for &(a, b) in &self.members {
            let (xa, ya) = map_orig(self.nodes[a].0, self.nodes[a].1);
            let (xb, yb) = map_orig(self.nodes[b].0, self.nodes[b].1);
            p.dashed_line(
                xa,
                ya,
                xb,
                yb,
                rgba(190.0, 220.0, 250.0, 0.15),
                1.0,
                4.0,
                5.0,
            );
        }

        // support symbols (pin left, roller right)
        let supports = [(0usize, true), (TRUSS_PANELS, false)];
        for &(idx, is_pin) in &supports {
            let (sx, sy) = map_def(idx);
            let base = sy + 9.0;
            p.line(
                sx - 44.0,
                base + 26.0,
                sx + 44.0,
                base + 26.0,
                rgba(205.0, 235.0, 250.0, 0.45),
                1.4,
            );
            for k in 0..7 {
                let hx = sx - 36.0 + k as f64 * 12.0;
                p.line(
                    hx,
                    base + 26.0,
                    hx - 7.0,
                    base + 34.0,
                    rgba(205.0, 235.0, 250.0, 0.25),
                    1.0,
                );
            }
            let tri = [
                (sx, base),
                (sx - 17.0, base + 24.0),
                (sx + 17.0, base + 24.0),
            ];
            p.fill_poly(&tri, rgba(98.0, 227.0, 196.0, 0.15));
            p.polyline_closed(&tri, rgba(130.0, 240.0, 220.0, 0.85), 1.5);
            if is_pin {
                p.fill_circle(sx, base + 5.0, 2.4, c(0xE9F4F7));
                p.text_tracked(
                    "PIN",
                    sx,
                    base + 48.0,
                    Face::Mono,
                    7.6,
                    ca(IVORY, 0.45),
                    "center",
                    1.6,
                );
            } else {
                for k in 0..2 {
                    let cx = sx - 10.0 + k as f64 * 20.0;
                    p.fill_circle(cx, base + 20.5, 3.4, c(0x0B141D));
                    p.stroke_circle(cx, base + 20.5, 3.4, rgba(130.0, 240.0, 220.0, 0.85), 1.3);
                }
                p.text_tracked(
                    "ROLLER",
                    sx,
                    base + 48.0,
                    Face::Mono,
                    7.6,
                    ca(IVORY, 0.45),
                    "center",
                    1.6,
                );
            }
            let reac = if is_pin { self.r_left } else { self.r_right };
            p.text(
                &format!("R {:.1} kN", reac),
                sx,
                base + 64.0,
                Face::Mono,
                8.4,
                rgba(160.0, 235.0, 220.0, 0.65),
                "center",
            );
        }

        // members coloured by axial force: soft bloom pass first, crisp pass second
        let m = self.members.len();
        let mut order = [0usize; 64];
        for i in 0..m {
            order[i] = i;
        }
        order[..m].sort_by(|&a, &b| {
            self.forces[a]
                .abs()
                .partial_cmp(&self.forces[b].abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for &mi in &order[..m] {
            let (a, b) = self.members[mi];
            let (xa, ya) = map_def(a);
            let (xb, yb) = map_def(b);
            let force = self.forces[mi];
            let util_m = if force >= 0.0 {
                force / TENSION_CAP
            } else {
                -force / COMPRESSION_CAP
            };
            let inten = (util_m * 1.15).clamp(0.0, 1.0);
            let wd = 2.0 + 6.8 * inten.powf(0.8);
            if force >= 0.0 {
                if inten > 0.08 {
                    p.soft_line(
                        xa,
                        ya,
                        xb,
                        yb,
                        rgba(98.0, 227.0, 196.0, 0.10 + 0.12 * inten),
                        wd + 9.0,
                    );
                }
            } else if inten > 0.08 {
                p.soft_line(
                    xa,
                    ya,
                    xb,
                    yb,
                    rgba(255.0, 132.0, 96.0, 0.10 + 0.12 * inten),
                    wd + 9.0,
                );
            }
            if util_m > 1.0 {
                let pulse = 0.55 + 0.45 * (time * 9.0 + mi as f64).sin();
                p.line_add(
                    xa,
                    ya,
                    xb,
                    yb,
                    rgba(255.0, 92.0, 72.0, 0.45 + 0.5 * pulse),
                    wd + 7.0,
                );
                let mx = (xa + xb) * 0.5;
                let my = (ya + yb) * 0.5;
                let f = (time * 11.0 + mi as f64 * 1.7).sin() * 0.5 + 0.5;
                p.glow(
                    xa + (xb - xa) * f,
                    ya + (yb - ya) * f,
                    18.0,
                    rgba(255.0, 120.0, 90.0, 0.5 * pulse),
                );
                p.glow(mx, my, 30.0, rgba(255.0, 100.0, 80.0, 0.18 * pulse));
            }
        }
        for &mi in &order[..m] {
            let (a, b) = self.members[mi];
            let (xa, ya) = map_def(a);
            let (xb, yb) = map_def(b);
            let force = self.forces[mi];
            let util_m = if force >= 0.0 {
                force / TENSION_CAP
            } else {
                -force / COMPRESSION_CAP
            };
            let inten = (util_m * 1.15).clamp(0.0, 1.0);
            let wd = 2.0 + 6.8 * inten.powf(0.8);
            if inten < 0.06 {
                p.line(xa, ya, xb, yb, rgba(132.0, 150.0, 176.0, 0.72), wd);
            } else if force >= 0.0 {
                p.line(
                    xa,
                    ya,
                    xb,
                    yb,
                    rgba(98.0, 227.0, 196.0, 0.42 + 0.58 * inten),
                    wd,
                );
            } else {
                p.line(
                    xa,
                    ya,
                    xb,
                    yb,
                    rgba(255.0, 132.0, 96.0, 0.42 + 0.58 * inten),
                    wd,
                );
            }
            if inten > 0.02 {
                if force >= 0.0 {
                    p.line(
                        xa,
                        ya,
                        xb,
                        yb,
                        rgba(225.0, 255.0, 248.0, 0.55),
                        (wd * 0.26).max(0.8),
                    );
                } else {
                    p.line(
                        xa,
                        ya,
                        xb,
                        yb,
                        rgba(255.0, 228.0, 205.0, 0.55),
                        (wd * 0.26).max(0.8),
                    );
                }
            }
        }

        // joints
        for i in 0..self.nodes.len() {
            let (sx, sy) = map_def(i);
            let is_deck = i <= TRUSS_PANELS;
            let r = if is_deck { 4.6 } else { 4.2 };
            p.fill_circle(sx, sy, r, c(0x0A141E));
            p.stroke_circle(
                sx,
                sy,
                r,
                if is_deck {
                    rgba(222.0, 242.0, 250.0, 0.82)
                } else {
                    rgba(222.0, 242.0, 250.0, 0.62)
                },
                1.5,
            );
            p.fill_circle(sx, sy, 1.2, ca(0xFFFFFF, 0.55));
        }

        // deck line connecting bottom joints
        let mut deck = [(0.0, 0.0); TRUSS_PANELS + 1];
        for (i, d) in deck.iter_mut().enumerate() {
            *d = map_def(i);
        }
        p.polyline(&deck, rgba(222.0, 242.0, 250.0, 0.35), 1.2);

        // rolling load marker + arrow
        let t = self.position.clamp(0.0, 1.0) * TRUSS_PANELS as f64;
        let mut i = t.floor() as usize;
        if i >= TRUSS_PANELS {
            i = TRUSS_PANELS - 1;
        }
        let frac = (t - i as f64).clamp(0.0, 1.0);
        let (la, lb) = (map_def(i), map_def(i + 1));
        let lx = lerp(la.0, lb.0, frac);
        let ly = lerp(la.1, lb.1, frac);
        if self.load > 0.5 {
            let pulse = 0.5 + 0.5 * (time * 3.0).sin();
            p.glow(lx, ly, 36.0 + 5.0 * pulse, ca(ORANGE, 0.36));
            p.fill_rrect(lx - 23.0, ly - 12.0, 46.0, 11.0, 4.0, c(0x161D28));
            p.stroke_rrect(lx - 23.0, ly - 12.0, 46.0, 11.0, 4.0, ca(ORANGE, 0.8), 1.4);
            for sxr in [-13.0, 13.0] {
                p.fill_circle(lx + sxr, ly - 0.5, 3.6, c(0x0A1119));
                p.stroke_circle(lx + sxr, ly - 0.5, 3.6, ca(ORANGE, 0.8), 1.2);
            }
            p.fill_circle(lx, ly - 7.0, 3.0, rgba(255.0, 222.0, 160.0, 0.95));
            let alen = 42.0 + 34.0 * (self.load / 180.0);
            p.arrow(
                lx,
                ly + 12.0,
                lx,
                ly + 12.0 + alen,
                rgba(255.0, 193.0, 94.0, 0.92),
                2.4,
                10.0,
            );
            p.text(
                &format!("{:.0} kN", self.load),
                lx + 12.0,
                ly + 28.0 + alen,
                Face::MonoMed,
                13.0,
                rgba(255.0, 212.0, 140.0, 0.96),
                "left",
            );
            p.text_tracked(
                "ROLLING LOAD",
                lx - 12.0,
                ly + 28.0 + alen,
                Face::Mono,
                7.4,
                ca(IVORY, 0.4),
                "right",
                1.4,
            );
        } else {
            p.stroke_circle(lx, ly, 8.0, ca(IVORY, 0.25), 1.2);
            p.text_tracked(
                "NO LOAD",
                lx,
                ly + 28.0,
                Face::Mono,
                8.0,
                ca(IVORY, 0.35),
                "center",
                1.5,
            );
        }

        // dimension lines
        let dim_y = top_y - 34.0 - (if overloaded { 30.0 } else { 0.0 });
        let x_right = x0 + TRUSS_L * pxm;
        let (_, top_y_l) = map_orig(0.0, self.depth);
        p.line(
            x0,
            dim_y,
            x_right,
            dim_y,
            rgba(190.0, 225.0, 245.0, 0.32),
            1.0,
        );
        p.line(
            x0,
            dim_y - 5.0,
            x0,
            dim_y + 5.0,
            rgba(190.0, 225.0, 245.0, 0.32),
            1.0,
        );
        p.line(
            x_right,
            dim_y - 5.0,
            x_right,
            dim_y + 5.0,
            rgba(190.0, 225.0, 245.0, 0.32),
            1.0,
        );
        let dim_label = format!("L = 10.00 m   ·   d = {:.2} m", self.depth);
        let lw = p.measure_tracked(&dim_label, Face::Mono, 8.2, 1.4) + 18.0;
        p.fill_rrect(
            (x0 + x_right) * 0.5 - lw * 0.5,
            dim_y - 9.0,
            lw,
            18.0,
            5.0,
            rgba(6.0, 12.0, 19.0, 0.92),
        );
        p.text_tracked(
            &dim_label,
            (x0 + x_right) * 0.5,
            dim_y + 3.0,
            Face::Mono,
            8.2,
            rgba(200.0, 225.0, 240.0, 0.62),
            "center",
            1.4,
        );
        let dxdim = x0 - 28.0;
        p.line(
            dxdim,
            top_y_l,
            dxdim,
            deck_y,
            rgba(190.0, 225.0, 245.0, 0.25),
            1.0,
        );
        p.line(
            dxdim - 4.0,
            top_y_l,
            dxdim + 4.0,
            top_y_l,
            rgba(190.0, 225.0, 245.0, 0.25),
            1.0,
        );
        p.line(
            dxdim - 4.0,
            deck_y,
            dxdim + 4.0,
            deck_y,
            rgba(190.0, 225.0, 245.0, 0.25),
            1.0,
        );

        // capacity meter (top-right, beneath HTML chips)
        let util_pct = self.utilization * 100.0;
        let meter_w = 176.0;
        let mx = w - 36.0 - meter_w;
        let my = 72.0;
        let (ucol, uhex) = if self.utilization > 1.0 {
            (rgba(255.0, 108.0, 88.0, 0.95), 0xFF6C58u32)
        } else if self.utilization > 0.75 {
            (rgba(255.0, 193.0, 94.0, 0.95), 0xFFC15Eu32)
        } else {
            (rgba(98.0, 227.0, 196.0, 0.95), 0x62E3C4u32)
        };
        p.text_tracked(
            "CAPACITY USED",
            mx,
            my,
            Face::Mono,
            8.0,
            ca(IVORY, 0.48),
            "left",
            1.6,
        );
        p.text(
            &format!("{:.0}%", util_pct.min(999.0)),
            mx + meter_w,
            my,
            Face::MonoMed,
            11.0,
            ucol,
            "right",
        );
        p.fill_rrect(mx, my + 8.0, meter_w, 6.0, 3.0, ca(0xFFFFFF, 0.08));
        let fillw = meter_w * self.utilization.min(1.0);
        if fillw > 0.5 {
            p.fill_rrect(mx, my + 8.0, fillw, 6.0, 3.0, ca(uhex, 0.9));
        }
        if self.utilization > 1.0 {
            let over_x = mx + meter_w * (1.0 / self.utilization);
            p.fill_circle(over_x, my + 11.0, 3.2, rgba(255.0, 108.0, 88.0, 0.95));
        }

        // overload banner
        if overloaded {
            let pulse = 0.62 + 0.38 * (time * 8.0).sin();
            let bw = 330.0;
            let bx = w * 0.5 - bw * 0.5;
            let by = 70.0;
            p.fill_rrect(
                bx,
                by,
                bw,
                32.0,
                10.0,
                rgba(80.0, 16.0, 14.0, 0.55 + 0.25 * pulse),
            );
            p.stroke_rrect(
                bx,
                by,
                bw,
                32.0,
                10.0,
                rgba(255.0, 108.0, 88.0, 0.55 + 0.4 * pulse),
                1.4,
            );
            p.fill_circle(
                bx + 20.0,
                by + 16.0,
                4.0,
                rgba(255.0, 108.0, 88.0, 0.6 + 0.4 * pulse),
            );
            p.text_tracked(
                "STRUCTURAL OVERLOAD  ·  MEMBER CAPACITY EXCEEDED",
                bx + 34.0,
                by + 20.0,
                Face::Mono,
                8.2,
                rgba(255.0, 214.0, 204.0, 0.95),
                "left",
                1.3,
            );
        }

        // legend bottom-centre
        let ly_leg = h - 74.0;
        let items = [
            ("TENSION", 98.0, 227.0, 196.0),
            ("COMPRESSION", 255.0, 132.0, 96.0),
            ("UNLOADED", 132.0, 150.0, 176.0),
        ];
        let mut lx = x0;
        for (name, r, g, b) in items {
            p.line(lx, ly_leg, lx + 24.0, ly_leg, rgba(r, g, b, 0.92), 3.6);
            p.text_tracked(
                name,
                lx + 32.0,
                ly_leg + 3.0,
                Face::Mono,
                7.8,
                ca(IVORY, 0.5),
                "left",
                1.5,
            );
            lx += 32.0 + p.measure_tracked(name, Face::Mono, 7.8, 1.5) + 26.0;
        }
        if w >= 600.0 {
            p.text_tracked(
                "WARREN TRUSS  ·  31 MEMBERS  ·  K u = f",
                w - 36.0,
                h - 38.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.36),
                "right",
                1.4,
            );
        }
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Peak tension", format!("{:.1}", self.peak_tension), "kN"),
            Metric::new(
                "Peak compression",
                format!("{:.1}", self.peak_compression),
                "kN",
            ),
            Metric::new(
                "Max deflection",
                format!("{:.2}", self.deflection_mm.abs()),
                "mm",
            ),
            Metric::new(
                "Capacity used",
                format!("{:.1}", self.utilization * 100.0),
                "%",
            ),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v]
    }
}

// ═══════════════════════════════════════════════════════════════════════
//  08 · SEISMIC DAMPER
// ═══════════════════════════════════════════════════════════════════════

const DAMPER_N: usize = 8;
const W1: f64 = 5.835563437423711; // fundamental rad/s of the 8-storey shear frame
const SHEAR_ZETA: f64 = 0.045;
const SX_PER_M: f64 = 190.0;

type Mat9 = [[f64; 9]; 9];

fn shear_params() -> (f64, f64) {
    let w2 = 2.0 * 1000.0_f64.sqrt() * (3.0 * std::f64::consts::PI / 34.0).sin();
    let a1 = 2.0 * SHEAR_ZETA / (W1 + w2);
    let a0 = 2.0 * SHEAR_ZETA * W1 - a1 * W1 * W1;
    (a0, a1)
}

fn zero9() -> Mat9 {
    [[0.0; 9]; 9]
}

pub struct SeismicDamper {
    intensity: f64,
    frequency: f64,
    mass_ratio: f64,
    tuning: f64,
    // controlled: floors 0..8 + tmd at 8
    xc: [f64; 9],
    vc: [f64; 9],
    // uncontrolled: floors 0..8 (8 unused)
    xu: [f64; 9],
    vu: [f64; 9],
    // matrices
    mc: Mat9,
    cc: Mat9,
    kc: Mat9,
    mu: Mat9,
    cu: Mat9,
    ku: Mat9,
    sim_t: f64,
    burst: f64,
    burst_t: f64,
    wave_hist: VecDeque<f64>,
    hist_ctrl: VecDeque<f64>,
    hist_bare: VecDeque<f64>,
    scope_v: [f64; 2],
    tmd_mass_kg: f64,
}

impl SeismicDamper {
    pub fn new() -> Self {
        let mut s = SeismicDamper {
            intensity: 0.60,
            frequency: 0.93,
            mass_ratio: 12.0,
            tuning: 1.0,
            xc: [0.0; 9],
            vc: [0.0; 9],
            xu: [0.0; 9],
            vu: [0.0; 9],
            mc: zero9(),
            cc: zero9(),
            kc: zero9(),
            mu: zero9(),
            cu: zero9(),
            ku: zero9(),
            sim_t: 0.0,
            burst: 0.0,
            burst_t: 0.0,
            wave_hist: VecDeque::with_capacity(230),
            hist_ctrl: VecDeque::with_capacity(180),
            hist_bare: VecDeque::with_capacity(180),
            scope_v: [0.0, 0.0],
            tmd_mass_kg: 0.0,
        };
        s.rebuild();
        s.reset(800.0, 700.0);
        s
    }

    fn rebuild(&mut self) {
        let (a0, a1) = shear_params();
        let mut mc = zero9();
        let mut kc = zero9();
        let mut cc = zero9();
        let mut mu = zero9();
        let mut ku = zero9();
        let mut cu = zero9();
        for i in 0..DAMPER_N {
            mc[i][i] = 1.0;
            mu[i][i] = 1.0;
        }
        for i in 0..DAMPER_N {
            if i == 0 {
                ku[0][0] += 1000.0;
            } else {
                ku[i][i] += 1000.0;
                ku[i - 1][i - 1] += 1000.0;
                ku[i][i - 1] -= 1000.0;
                ku[i - 1][i] -= 1000.0;
            }
        }
        for i in 0..DAMPER_N {
            for j in 0..DAMPER_N {
                kc[i][j] = ku[i][j];
            }
        }
        for i in 0..DAMPER_N {
            for j in 0..DAMPER_N {
                cu[i][j] = a0 * mu[i][j] + a1 * ku[i][j];
                cc[i][j] = a0 * mc[i][j] + a1 * kc[i][j];
            }
        }
        // tuned mass damper
        let m_total: f64 = (0..DAMPER_N).map(|i| mc[i][i]).sum();
        let md = (self.mass_ratio / 100.0).clamp(0.005, 0.4) * m_total;
        let wd = self.tuning.clamp(0.5, 1.6) * W1;
        let kd = md * wd * wd;
        let zeta_d = 0.16;
        let cd = 2.0 * zeta_d * md * wd;
        self.tmd_mass_kg = md;
        mc[8][8] = md;
        kc[7][7] += kd;
        kc[8][8] += kd;
        kc[7][8] -= kd;
        kc[8][7] -= kd;
        cc[7][7] += cd;
        cc[8][8] += cd;
        cc[7][8] -= cd;
        cc[8][7] -= cd;
        self.mc = mc;
        self.cc = cc;
        self.kc = kc;
        self.mu = mu;
        self.cu = cu;
        self.ku = ku;
    }

    fn ground_accel(&self, t: f64, env_mul: f64) -> f64 {
        let om = std::f64::consts::TAU * self.frequency;
        let a = 2.4 * self.intensity;
        let env = if self.burst > 0.0 {
            1.0 + 1.7 * self.burst * (-self.burst_t / 2.3).exp()
        } else {
            1.0
        };
        a * env
            * env_mul
            * (0.55 * (om * t).sin()
                + 0.25 * (2.03 * om * t + 1.1).sin()
                + 0.13 * (0.52 * om * t + 0.4).sin()
                + 0.07 * (3.11 * om * t + 2.0).sin())
    }

    fn deriv(
        m: &Mat9,
        c: &Mat9,
        k: &Mat9,
        x: &[f64; 9],
        v: &[f64; 9],
        ag: f64,
    ) -> ([f64; 9], [f64; 9]) {
        let mut dx = [0.0; 9];
        let mut dv = [0.0; 9];
        for i in 0..9 {
            dx[i] = v[i];
            if m[i][i] <= 0.0 {
                continue;
            }
            let mut s = -m[i][i] * ag;
            for j in 0..9 {
                s -= c[i][j] * v[j] + k[i][j] * x[j];
            }
            dv[i] = s / m[i][i];
        }
        (dx, dv)
    }

    fn rk4(
        m: &Mat9,
        c: &Mat9,
        k: &Mat9,
        x: &mut [f64; 9],
        v: &mut [f64; 9],
        t: f64,
        h: f64,
        ag0: f64,
        ag1: f64,
    ) {
        let agm = 0.5 * (ag0 + ag1);
        let (dx1, dv1) = Self::deriv(m, c, k, x, v, ag0);
        let mut x2 = [0.0; 9];
        let mut v2 = [0.0; 9];
        for i in 0..9 {
            x2[i] = x[i] + 0.5 * h * dx1[i];
            v2[i] = v[i] + 0.5 * h * dv1[i];
        }
        let (dx2, dv2) = Self::deriv(m, c, k, &x2, &v2, agm);
        let mut x3 = [0.0; 9];
        let mut v3 = [0.0; 9];
        for i in 0..9 {
            x3[i] = x[i] + 0.5 * h * dx2[i];
            v3[i] = v[i] + 0.5 * h * dv2[i];
        }
        let (dx3, dv3) = Self::deriv(m, c, k, &x3, &v3, agm);
        let mut x4 = [0.0; 9];
        let mut v4 = [0.0; 9];
        for i in 0..9 {
            x4[i] = x[i] + h * dx3[i];
            v4[i] = v[i] + h * dv3[i];
        }
        let (dx4, dv4) = Self::deriv(m, c, k, &x4, &v4, ag1);
        for i in 0..9 {
            x[i] += h / 6.0 * (dx1[i] + 2.0 * dx2[i] + 2.0 * dx3[i] + dx4[i]);
            v[i] += h / 6.0 * (dv1[i] + 2.0 * dv2[i] + 2.0 * dv3[i] + dv4[i]);
        }
        let _ = t;
    }

    fn advance(&mut self, dt: f64, record: bool) {
        let sub = 2;
        let h = dt / sub as f64;
        for _ in 0..sub {
            let t0 = self.sim_t;
            let t1 = self.sim_t + h;
            let ag0 = self.ground_accel(t0, 1.0);
            let ag1 = self.ground_accel(t1, 1.0);
            let mc = self.mc;
            let cc = self.cc;
            let kc = self.kc;
            let mu = self.mu;
            let cu = self.cu;
            let ku = self.ku;
            Self::rk4(&mc, &cc, &kc, &mut self.xc, &mut self.vc, t0, h, ag0, ag1);
            Self::rk4(&mu, &cu, &ku, &mut self.xu, &mut self.vu, t0, h, ag0, ag1);
            self.sim_t = t1;
            if self.burst > 0.0 {
                self.burst_t += h;
                if self.burst_t > 9.0 {
                    self.burst = 0.0;
                }
            }
            if record {
                self.wave_hist.push_back(ag0);
                if self.wave_hist.len() > 230 {
                    self.wave_hist.pop_front();
                }
            }
        }
        // hard safety clamp against numerical blow-up
        for i in 0..9 {
            if !self.xc[i].is_finite() || self.xc[i].abs() > 3.0 {
                self.xc[i] = self.xc[i].clamp(-3.0, 3.0);
                self.vc[i] = 0.0;
            }
            if !self.xu[i].is_finite() || self.xu[i].abs() > 3.0 {
                self.xu[i] = self.xu[i].clamp(-3.0, 3.0);
                self.vu[i] = 0.0;
            }
        }
        let c_ctrl = self.xc[7] * 100.0;
        let c_bare = self.xu[7] * 100.0;
        self.scope_v = [c_ctrl, c_bare];
        if record {
            self.hist_ctrl.push_back(c_ctrl);
            self.hist_bare.push_back(c_bare);
            if self.hist_ctrl.len() > 180 {
                self.hist_ctrl.pop_front();
            }
            if self.hist_bare.len() > 180 {
                self.hist_bare.pop_front();
            }
        }
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.xc = [0.0; 9];
        self.vc = [0.0; 9];
        self.xu = [0.0; 9];
        self.vu = [0.0; 9];
        self.sim_t = 0.0;
        self.burst = 0.0;
        self.burst_t = 0.0;
        self.wave_hist.clear();
        self.hist_ctrl.clear();
        self.hist_bare.clear();
        // pre-roll into steady-state resonance so both towers are already alive
        let warm = (12.5 * 60.0) as usize;
        for k in 0..warm {
            self.advance(1.0 / 60.0, k >= warm - 220);
        }
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "intensity" => self.intensity = value.clamp(0.05, 1.4),
            "frequency" => self.frequency = value.clamp(0.3, 2.0),
            "mass_ratio" => self.mass_ratio = value.clamp(1.0, 30.0),
            "tuning" => self.tuning = value.clamp(0.5, 1.6),
            _ => return,
        }
        self.rebuild();
    }

    pub fn action(&mut self, key: &str) {
        if key == "kick" {
            self.burst = 1.0;
            self.burst_t = 0.0;
        }
    }

    pub fn step(&mut self, dt: f64, _input: &Input, _w: f64, _h: f64) {
        self.advance(dt.clamp(0.0, 0.04), true);
    }

    fn rms(v: &VecDeque<f64>) -> f64 {
        if v.is_empty() {
            return 0.0;
        }
        (v.iter().map(|x| x * x).sum::<f64>() / v.len() as f64).sqrt()
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, _input: &Input) {
        p.scene_bg(
            w,
            h,
            c(0x07111B),
            c(0x04080D),
            &[
                (
                    w * 0.26,
                    h * 0.5,
                    w * 0.42,
                    w * 0.42,
                    rgba(255.0, 120.0, 95.0, 0.065),
                ),
                (
                    w * 0.74,
                    h * 0.5,
                    w * 0.42,
                    w * 0.42,
                    rgba(80.0, 225.0, 200.0, 0.07),
                ),
            ],
            0.52,
        );
        dot_grid(
            p,
            18.0,
            16.0,
            w - 36.0,
            h - 32.0,
            28.0,
            rgba(200.0, 225.0, 245.0, 0.045),
            1.0,
        );

        let ground_y = h * 0.80;
        let floor_h = (ground_y - h * 0.19) / DAMPER_N as f64;
        let roof_y = ground_y - floor_h * DAMPER_N as f64;
        let half = (w * 0.061).clamp(34.0, 52.0);
        let cx_bare = w * 0.29;
        let cx_ctrl = w * 0.71;

        for k in 0..=6 {
            let y = roof_y - 70.0 + k as f64 * (ground_y - roof_y + 70.0) / 6.0;
            p.line(
                w * 0.06,
                y,
                w * 0.94,
                y,
                rgba(190.0, 225.0, 245.0, 0.07),
                1.0,
            );
        }

        // reference centre lines
        for (cx, r, g, b) in [
            (cx_bare, 255.0, 130.0, 110.0),
            (cx_ctrl, 98.0, 227.0, 196.0),
        ] {
            p.dashed_line(
                cx,
                roof_y - 78.0,
                cx,
                ground_y + 6.0,
                rgba(r, g, b, 0.18),
                1.0,
                3.0,
                7.0,
            );
        }

        let tmd_rel = self.xc[8] - self.xc[7];
        draw_shear_tower(
            p,
            cx_bare,
            half,
            ground_y,
            floor_h,
            &self.xu,
            (255.0, 128.0, 108.0),
            false,
            None,
        );
        draw_shear_tower(
            p,
            cx_ctrl,
            half,
            ground_y,
            floor_h,
            &self.xc,
            (98.0, 227.0, 196.0),
            true,
            Some((tmd_rel, self.mass_ratio)),
        );

        // tower labels
        let label_bare_y = roof_y - 34.0;
        let roof_ctrl_y = roof_y - 74.0;
        p.text_tracked(
            "UNCONTROLLED",
            cx_bare,
            label_bare_y,
            Face::Mono,
            8.5,
            rgba(255.0, 164.0, 146.0, 0.86),
            "center",
            1.8,
        );
        p.text(
            "no damper",
            cx_bare,
            label_bare_y + 15.0,
            Face::SerifItalic,
            15.0,
            rgba(255.0, 170.0, 150.0, 0.62),
            "center",
        );
        p.text_tracked(
            "TUNED MASS DAMPER",
            cx_ctrl,
            roof_ctrl_y,
            Face::Mono,
            8.5,
            rgba(130.0, 240.0, 218.0, 0.88),
            "center",
            1.8,
        );
        p.text(
            "live protection",
            cx_ctrl,
            roof_ctrl_y + 15.0,
            Face::SerifItalic,
            15.0,
            rgba(150.0, 238.0, 220.0, 0.62),
            "center",
        );

        // ground line + hatching
        p.fill_rrect_grad(0.0, ground_y, w, 7.0, 0.0, c(0x3C4A5E), c(0x131A24));
        p.line(
            0.0,
            ground_y,
            w,
            ground_y,
            rgba(202.0, 228.0, 245.0, 0.42),
            1.2,
        );
        for k in 0..40 {
            let hx = 12.0 + k as f64 * (w / 40.0);
            p.line(
                hx,
                ground_y + 8.0,
                hx - 10.0,
                ground_y + 20.0,
                rgba(202.0, 228.0, 245.0, 0.13),
                1.0,
            );
        }

        // shake arrow near ground centre
        let jitter = (self.ground_accel(self.sim_t, 1.0) / (2.4 * self.intensity.max(0.1) * 2.0))
            .clamp(-1.0, 1.0);
        let gx = w * 0.5;
        let dir = if jitter >= 0.0 { 1.0 } else { -1.0 };
        p.arrow(
            gx - dir * 22.0,
            ground_y + 16.0,
            gx + dir * (16.0 + 24.0 * jitter.abs()),
            ground_y + 16.0,
            ca(ORANGE, 0.75),
            1.6,
            7.0,
        );
        p.text_tracked(
            "GROUND MOTION",
            gx,
            ground_y - 6.0,
            Face::Mono,
            7.4,
            ca(IVORY, 0.35),
            "center",
            1.6,
        );

        // seismograph strip
        let sx0 = w * 0.075;
        let sx1 = w * 0.925;
        let sy0 = ground_y + 32.0;
        let sy1 = (sy0 + 76.0).min(h - 56.0);
        p.fill_rrect(
            sx0,
            sy0,
            sx1 - sx0,
            sy1 - sy0,
            12.0,
            rgba(8.0, 15.0, 24.0, 0.78),
        );
        p.stroke_rrect(
            sx0,
            sy0,
            sx1 - sx0,
            sy1 - sy0,
            12.0,
            rgba(190.0, 225.0, 245.0, 0.10),
            1.0,
        );
        p.text_tracked(
            "GROUND ACCELERATION  ·  SEISMOGRAPH",
            sx0 + 14.0,
            sy0 + 17.0,
            Face::Mono,
            7.6,
            ca(IVORY, 0.42),
            "left",
            1.5,
        );
        let midy = (sy0 + sy1) * 0.5 + 7.0;
        p.line(
            sx0 + 14.0,
            midy,
            sx1 - 14.0,
            midy,
            rgba(190.0, 225.0, 245.0, 0.09),
            1.0,
        );
        let n = self.wave_hist.len();
        if n > 2 {
            let max_a = (2.4 * self.intensity * 1.8).max(0.8);
            let amp_px = (sy1 - midy - 8.0).max(12.0);
            let mut px = 0.0;
            let mut py = 0.0;
            for (i, &a) in self.wave_hist.iter().enumerate() {
                let x = sx0 + 16.0 + (sx1 - sx0 - 32.0) * i as f64 / (n - 1) as f64;
                let y = midy - (a / max_a).clamp(-1.15, 1.15) * amp_px;
                if i > 0 {
                    p.soft_line(px, py, x, y, rgba(255.0, 193.0, 94.0, 0.16), 5.0);
                    p.line(px, py, x, y, rgba(255.0, 208.0, 132.0, 0.8), 1.5);
                }
                px = x;
                py = y;
            }
            let last = *self.wave_hist.back().unwrap_or(&0.0);
            let hx = sx1 - 16.0;
            let hy = midy - (last / max_a).clamp(-1.15, 1.15) * amp_px;
            p.glow(hx, hy, 16.0, ca(ORANGE, 0.5));
            p.fill_circle(hx, hy, 2.8, c(0xFFE9C2));
        }

        if w >= 600.0 {
            p.text_tracked(
                "8-STOREY SHEAR FRAME  ·  8 DOF + TMD  ·  RK4",
                w - 36.0,
                h - 38.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.36),
                "right",
                1.4,
            );
        }
        let _ = time;
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        let rms_b = Self::rms(&self.hist_bare);
        let rms_c = Self::rms(&self.hist_ctrl);
        let red = if rms_b > 1e-6 {
            (1.0 - rms_c / rms_b) * 100.0
        } else {
            0.0
        };
        let stroke_cm = (self.xc[8] - self.xc[7]).abs() * 100.0;
        vec![
            Metric::new("Roof RMS · TMD", format!("{:.1}", rms_c), "cm"),
            Metric::new("Roof RMS · bare", format!("{:.1}", rms_b), "cm"),
            Metric::new(
                "Motion reduced",
                format!("{:.0}", red.clamp(-99.0, 100.0)),
                "%",
            ),
            Metric::new("TMD stroke", format!("{:.1}", stroke_cm), "cm"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v[0], self.scope_v[1]]
    }
}

fn rail_x_clamp(x: f64, a: f64, b: f64) -> f64 {
    x.max(a).min(b)
}

fn draw_shear_tower(
    p: &mut Painter,
    cx: f64,
    half_local: f64,
    ground_y: f64,
    floor_h: f64,
    disp: &[f64; 9],
    tint: (f64, f64, f64),
    controlled: bool,
    tmd: Option<(f64, f64)>,
) {
    let tr = tint.0 / 255.0;
    let tg = tint.1 / 255.0;
    let tb = tint.2 / 255.0;
    // pass 1 — glass panes + windows (all POLY, single batch)
    for level in 1..=DAMPER_N {
        let i = level - 1;
        let x0l = cx + if i == 0 { 0.0 } else { disp[i - 1] * SX_PER_M };
        let x1l = cx + disp[i] * SX_PER_M;
        let y0 = ground_y - (level as f64 - 1.0) * floor_h;
        let y1 = y0 - floor_h;
        p.fill_poly(
            &[
                (x0l - half_local, y0),
                (x1l - half_local, y1),
                (x1l + half_local, y1),
                (x0l + half_local, y0),
            ],
            Col::new(tr as f32, tg as f32, tb as f32, 0.04),
        );
        let cols = 3;
        for c in 0..cols {
            for row in 0..2 {
                let lit =
                    ((level * 7 + c * 5 + row * 11 + (if controlled { 0 } else { 3 })) % 5) != 0;
                let u0 = (c as f64 + 0.18) / cols as f64 * 2.0 - 1.0;
                let u1 = (c as f64 + 0.82) / cols as f64 * 2.0 - 1.0;
                let wy0 = y0 - floor_h * (0.24 + row as f64 * 0.36);
                let wy1 = wy0 - floor_h * 0.24;
                let a0 = x0l + u0 * (half_local - 8.0);
                let a1 = x0l + u1 * (half_local - 8.0);
                let b0 = x1l + u0 * (half_local - 8.0);
                let b1 = x1l + u1 * (half_local - 8.0);
                let alpha = if lit {
                    if controlled {
                        0.30 + 0.16 * ((level + c + row) % 3) as f64
                    } else {
                        0.22
                    }
                } else {
                    0.05
                };
                p.fill_poly(
                    &[(a0, wy0), (a1, wy0), (b1, wy1), (b0, wy1)],
                    rgba(255.0, 220.0, 160.0, alpha),
                );
            }
        }
    }
    // pass 2 — columns + floor slabs (all LINE, single batch)
    let col_a = if controlled { 0.72 } else { 0.42 };
    let col_w = if controlled { 2.6 } else { 2.0 };
    for level in 1..=DAMPER_N {
        let i = level - 1;
        let x0l = cx + if i == 0 { 0.0 } else { disp[i - 1] * SX_PER_M };
        let x1l = cx + disp[i] * SX_PER_M;
        let y0 = ground_y - (level as f64 - 1.0) * floor_h;
        let y1 = y0 - floor_h;
        for &edge in &[-half_local, half_local] {
            p.line(
                x0l + edge,
                y0,
                x1l + edge,
                y1,
                Col::new(tr as f32, tg as f32, tb as f32, col_a),
                col_w,
            );
        }
        if controlled {
            p.line(
                x1l - half_local - 5.0,
                y1,
                x1l + half_local + 5.0,
                y1,
                rgba(224.0, 250.0, 243.0, 0.92),
                4.2,
            );
        } else {
            p.line(
                x1l - half_local - 5.0,
                y1,
                x1l + half_local + 5.0,
                y1,
                rgba(255.0, 160.0, 140.0, 0.62),
                3.4,
            );
        }
    }
    // foundation pad
    p.fill_rrect(
        cx - half_local - 14.0,
        ground_y - 6.0,
        2.0 * half_local + 28.0,
        14.0,
        3.0,
        rgba(24.0, 32.0, 44.0, 0.95),
    );
    p.stroke_rrect(
        cx - half_local - 14.0,
        ground_y - 6.0,
        2.0 * half_local + 28.0,
        14.0,
        3.0,
        Col::new(tr as f32, tg as f32, tb as f32, 0.45),
        1.2,
    );

    let roof_x = cx + disp[DAMPER_N - 1] * SX_PER_M;
    let roof_y = ground_y - floor_h * DAMPER_N as f64;
    if controlled {
        let rail_y = roof_y - 16.0;
        let rail_l = roof_x - half_local - 30.0;
        let rail_r = roof_x + half_local + 30.0;
        p.fill_rrect(
            roof_x - half_local - 6.0,
            roof_y - 8.0,
            2.0 * half_local + 12.0,
            8.0,
            2.5,
            rgba(26.0, 38.0, 46.0, 0.95),
        );
        p.line(
            rail_l,
            rail_y,
            rail_r,
            rail_y,
            rgba(215.0, 240.0, 238.0, 0.38),
            1.8,
        );
        for &rx in &[rail_l + 4.0, rail_r - 4.0] {
            p.line(
                rx,
                roof_y - 1.0,
                rx,
                rail_y,
                rgba(215.0, 240.0, 238.0, 0.35),
                1.5,
            );
        }
        if let Some((tmd_rel, mass_ratio)) = tmd {
            let mass_w = (20.0 + mass_ratio * 0.95).clamp(20.0, 44.0);
            let max_shift = half_local + 18.0;
            let mass_x = roof_x + (tmd_rel * SX_PER_M).clamp(-max_shift, max_shift);
            let mass_y = rail_y - 10.0;
            let left_anchor = rail_x_clamp(roof_x - max_shift, rail_l, rail_r);
            let right_anchor = rail_x_clamp(roof_x + max_shift, rail_l, rail_r);
            p.zigzag(
                left_anchor,
                mass_y,
                mass_x - mass_w * 0.5,
                mass_y,
                5,
                4.2,
                rgba(98.0, 227.0, 196.0, 0.62),
                1.5,
            );
            p.zigzag(
                mass_x + mass_w * 0.5,
                mass_y,
                right_anchor,
                mass_y,
                5,
                4.2,
                rgba(98.0, 227.0, 196.0, 0.62),
                1.5,
            );
            for &dxm in &[-mass_w * 0.28, mass_w * 0.28] {
                p.fill_circle(mass_x + dxm, rail_y - 2.0, 2.6, c(0x0A1218));
                p.stroke_circle(
                    mass_x + dxm,
                    rail_y - 2.0,
                    2.6,
                    rgba(98.0, 227.0, 196.0, 0.8),
                    1.0,
                );
            }
            p.glow(mass_x, mass_y, 34.0, ca(ORANGE, 0.28));
            p.fill_rrect_grad3_v(
                mass_x - mass_w * 0.5,
                mass_y - 11.0,
                mass_w,
                22.0,
                6.0,
                c(0xFFE1A6),
                c(0xFFB44D),
                c(0xD86D36),
            );
            p.stroke_rrect(
                mass_x - mass_w * 0.5,
                mass_y - 11.0,
                mass_w,
                22.0,
                6.0,
                rgba(255.0, 244.0, 215.0, 0.6),
                1.0,
            );
            if mass_w >= 26.0 {
                p.text(
                    "TMD",
                    mass_x,
                    mass_y + 3.3,
                    Face::SansBold,
                    8.0,
                    rgba(36.0, 22.0, 8.0, 0.85),
                    "center",
                );
            }
        }
    } else {
        let bx = roof_x;
        p.fill_rrect(
            bx - 16.0,
            roof_y - 13.0,
            32.0,
            12.0,
            3.0,
            rgba(34.0, 26.0, 32.0, 0.95),
        );
        p.stroke_rrect(
            bx - 16.0,
            roof_y - 13.0,
            32.0,
            12.0,
            3.0,
            rgba(255.0, 150.0, 130.0, 0.4),
            1.0,
        );
    }
}

fn quad_curve(p0: (f64, f64), q: (f64, f64), p1: (f64, f64)) -> Vec<(f64, f64)> {
    let mut pts = Vec::with_capacity(21);
    for i in 0..=20 {
        let t = i as f64 / 20.0;
        let u = 1.0 - t;
        pts.push((
            u * u * p0.0 + 2.0 * u * t * q.0 + t * t * p1.0,
            u * u * p0.1 + 2.0 * u * t * q.1 + t * t * p1.1,
        ));
    }
    pts
}

// ═══════════════════════════════════════════════════════════════════════
//  09 · PISTON ENGINE
// ═══════════════════════════════════════════════════════════════════════

const BORE_R_M: f64 = 0.035; // 70 mm bore
const UNIT_M: f64 = 0.035; // one geometry unit = 35 mm
const GAMMA: f64 = 1.35;

pub struct PistonEngine {
    rpm: f64,
    crank_r: f64,
    rod_l: f64,
    compression: f64,
    theta: f64,
    pv: Vec<(f64, f64)>,
    p_max: f64,
    work_j: f64,
    imep_bar: f64,
    power_kw: f64,
    scope_v: f64,
}

impl PistonEngine {
    pub fn new() -> Self {
        let mut e = PistonEngine {
            rpm: 180.0,
            crank_r: 1.05,
            rod_l: 4.20,
            compression: 10.0,
            theta: 0.0,
            pv: Vec::new(),
            p_max: 1.0,
            work_j: 0.0,
            imep_bar: 0.0,
            power_kw: 0.0,
            scope_v: 1.0,
        };
        e.recompute();
        e.theta = std::f64::consts::TAU + 0.22;
        e.scope_v = e.pressure(e.theta);
        e
    }

    fn pin_s(theta: f64, r: f64, l: f64) -> f64 {
        r * theta.cos() + (l * l - r * r * theta.sin().powi(2)).max(1e-9).sqrt()
    }

    fn pressure(&self, theta: f64) -> f64 {
        let r = self.crank_r;
        let l = self.rod_l;
        let cr = self.compression;
        let th = theta.rem_euclid(4.0 * std::f64::consts::PI);
        let pi = std::f64::consts::PI;
        let stroke = (th / pi).floor() as i32;
        let s_max = r + l;
        let s = Self::pin_s(th, r, l);
        let vd = 2.0 * r;
        let vc = vd / (cr - 1.0);
        let v_bdc = vc + vd;
        let v = vc + (s_max - s);
        let p_int = 0.92;
        let p_exh = 1.15;
        let p_c = p_int * (v_bdc / vc).powf(GAMMA);
        match stroke {
            0 => p_int + 0.025 * (0.5 - 0.5 * (th / pi * 2.0).cos()),
            1 => p_int * (v_bdc / v).powf(GAMMA),
            2 => {
                let phi = th - 2.0 * pi;
                let base = p_int * (v_bdc / v).powf(GAMMA);
                base + p_c * 1.85 * (-(phi / 0.58).powf(1.45)).exp()
            }
            _ => {
                let phi = th - 3.0 * pi;
                p_exh + (p_int - p_exh) * (-phi / 0.16).exp()
            }
        }
    }

    fn recompute(&mut self) {
        let pi = std::f64::consts::PI;
        let r = self.crank_r;
        let l = self.rod_l;
        let area = pi * BORE_R_M * BORE_R_M;
        let vd_m3 = area * UNIT_M * 2.0 * r;
        let vc_m3 = vd_m3 / (self.compression - 1.0).max(0.5);
        let s_max = r + l;
        let n_samples = 720usize;
        let mut pts = Vec::with_capacity(n_samples + 1);
        let mut p_max = 0.0_f64;
        let mut work = 0.0;
        let mut prev_v = 0.0;
        let mut prev_p = 0.0;
        for k in 0..=n_samples {
            let th = k as f64 / n_samples as f64 * 4.0 * pi;
            let vnorm = ((s_max - Self::pin_s(th, r, l)) / (2.0 * r)).clamp(0.0, 1.0);
            let p = self.pressure(th);
            p_max = p_max.max(p);
            let v_m3 = vc_m3 + vnorm * vd_m3;
            if k > 0 {
                work += 0.5 * (p + prev_p) * 1e5 * (v_m3 - prev_v);
            }
            prev_v = v_m3;
            prev_p = p;
            pts.push((vnorm, p));
        }
        self.pv = pts;
        self.p_max = p_max.max(1.0);
        self.work_j = work;
        self.imep_bar = (work / vd_m3 / 1e5).max(0.0);
        self.power_kw = work * (self.rpm / 120.0) / 1000.0;
        self.scope_v = self.pressure(self.theta);
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.recompute();
        self.theta = std::f64::consts::TAU + 0.22;
        self.scope_v = self.pressure(self.theta);
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "rpm" => self.rpm = value.clamp(20.0, 900.0),
            "crank_r" => self.crank_r = value.clamp(0.5, 2.0),
            "rod_l" => self.rod_l = value.clamp(2.0, 6.5),
            "compression" => self.compression = value.clamp(5.0, 15.0),
            _ => return,
        }
        self.recompute();
    }

    pub fn action(&mut self, _key: &str) {}

    pub fn step(&mut self, dt: f64, _input: &Input, _w: f64, _h: f64) {
        let omega = std::f64::consts::TAU * self.rpm / 60.0;
        self.theta =
            (self.theta + omega * dt.clamp(0.0, 0.04)).rem_euclid(4.0 * std::f64::consts::PI);
        self.scope_v = self.pressure(self.theta);
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, _input: &Input) {
        let pi = std::f64::consts::PI;
        let th = self.theta.rem_euclid(4.0 * pi);
        let cycle = (th / pi).floor() as i32;
        let stroke_frac = (th / pi).fract();
        let p_cur = self.pressure(th);

        p.scene_bg(
            w,
            h,
            c(0x07121A),
            c(0x04080D),
            &[
                (
                    w * 0.3,
                    h * 0.52,
                    w * 0.5,
                    w * 0.5,
                    rgba(70.0, 200.0, 200.0, 0.075),
                ),
                (
                    w * 0.7,
                    h * 0.35,
                    w * 0.42,
                    w * 0.42,
                    rgba(255.0, 150.0, 80.0, 0.04),
                ),
            ],
            0.52,
        );
        dot_grid(
            p,
            16.0,
            16.0,
            w - 32.0,
            h - 32.0,
            28.0,
            rgba(200.0, 230.0, 245.0, 0.04),
            1.0,
        );

        let split = w >= 600.0;
        let height_pxcm = (h * 0.468) / 7.1;
        let cluster_w = (w * 0.385).clamp(232.0, 318.0);
        let card_x0 = w - cluster_w - 20.0;
        let pxcm = if split {
            let limit = (card_x0 - 186.0) / 4.68;
            height_pxcm.min(limit).max(24.0)
        } else {
            (h * 0.40) / 7.1
        };
        let ex = if split { 182.0 + 1.7 * pxcm } else { w * 0.56 };
        let cy = if split { h * 0.775 } else { h * 0.72 };
        let r = self.crank_r;
        let l = self.rod_l;
        let rp = r * pxcm;
        let inner = pxcm * 1.42;
        let wall = (pxcm * 0.28).clamp(7.0, 17.0);
        let ph = pxcm * 1.15;
        let head_h = pxcm * 1.92;
        let clearance = (pxcm * (2.1 / (self.compression - 1.0).max(0.5)) * 0.9).clamp(5.0, 24.0);

        let (sin_t, cos_t) = th.sin_cos();
        let pin_x = ex + rp * sin_t;
        let pin_y = cy - rp * cos_t;
        let s = Self::pin_s(th, r, l);
        let s_max = r + l;
        let piston_y = cy - s * pxcm;
        let tdc_pin_y = cy - s_max * pxcm;
        let tdc_crown_y = tdc_pin_y - 0.55 * ph;
        let fire_y = tdc_crown_y - clearance;
        let head_top = fire_y - head_h;
        let wall_bottom = cy - rp - pxcm * 0.12;
        let crown_now = piston_y - 0.55 * ph;

        // ── left stroke indicator ────────────────────────────────────────
        let deg = th.to_degrees();
        let sx = 22.0;
        let rc_x = sx + 25.0;
        let rc_y = 108.0;
        let rc_r = 21.0;
        let ca0 = 0.75 * pi;
        let ca1 = 2.25 * pi;
        p.arc(
            rc_x,
            rc_y,
            rc_r,
            rc_r,
            ca0,
            ca1,
            rgba(200.0, 230.0, 245.0, 0.14),
            4.0,
        );
        let cyc_cols = [
            (122.0, 190.0, 255.0),
            (160.0, 225.0, 240.0),
            (255.0, 178.0, 90.0),
            (255.0, 132.0, 110.0),
        ];
        for i in 0..4 {
            let f0 = i as f64 / 4.0;
            let f1 = (i + 1) as f64 / 4.0;
            let alpha = if i as i32 == cycle { 0.96 } else { 0.26 };
            let (cr, cg, cb) = cyc_cols[i];
            p.arc(
                rc_x,
                rc_y,
                rc_r,
                rc_r,
                ca0 + (ca1 - ca0) * f0,
                ca0 + (ca1 - ca0) * f1,
                rgba(cr, cg, cb, alpha),
                4.0,
            );
        }
        let ang_cur = ca0 + (ca1 - ca0) * (th / (4.0 * pi)).clamp(0.0, 1.0);
        let (cs_, cc_) = ang_cur.sin_cos();
        p.fill_circle(rc_x + cc_ * rc_r, rc_y + cs_ * rc_r, 3.4, c(0xFFF3D8));
        p.stroke_circle(
            rc_x + cc_ * rc_r,
            rc_y + cs_ * rc_r,
            6.0,
            rgba(255.0, 243.0, 216.0, 0.32),
            1.0,
        );
        p.text(
            &format!("{:.0}°", deg),
            rc_x,
            rc_y + 3.0,
            Face::MonoMed,
            7.8,
            ca(IVORY, 0.78),
            "center",
        );
        p.text_tracked(
            "STROKE CYCLE",
            sx + 56.0,
            103.0,
            Face::Mono,
            7.8,
            ca(IVORY, 0.46),
            "left",
            1.6,
        );
        p.text(
            &format!("{:.0}° / 720°", deg),
            sx + 56.0,
            117.0,
            Face::Mono,
            8.0,
            ca(IVORY, 0.6),
            "left",
        );
        p.text(
            &format!("{:.2} rev", th / (2.0 * pi)),
            sx + 56.0,
            130.0,
            Face::Mono,
            7.4,
            ca(IVORY, 0.34),
            "left",
        );
        let strokes = [
            ("INTAKE", 122u32, 190u32, 255u32),
            ("COMPRESSION", 160, 225, 240),
            ("POWER", 255, 178, 90),
            ("EXHAUST", 255, 132, 110),
        ];
        for (i, (name, cr, cg, cb)) in strokes.iter().enumerate() {
            let y = 162.0 + i as f64 * 31.0;
            let active = i as i32 == cycle;
            let alpha = if active { 0.96 } else { 0.4 };
            if active {
                let pulse = 0.65 + 0.35 * (time * 3.2).sin().abs();
                p.fill_rrect(
                    sx - 8.0,
                    y - 15.0,
                    94.0,
                    25.0,
                    7.0,
                    rgba(*cr as f64, *cg as f64, *cb as f64, 0.13 * pulse + 0.05),
                );
                p.stroke_rrect(
                    sx - 8.0,
                    y - 15.0,
                    94.0,
                    25.0,
                    7.0,
                    rgba(*cr as f64, *cg as f64, *cb as f64, 0.42),
                    1.0,
                );
                p.fill_circle(
                    sx + 2.0,
                    y - 2.0,
                    3.2,
                    rgba(*cr as f64, *cg as f64, *cb as f64, 0.95),
                );
            } else {
                p.stroke_circle(
                    sx + 2.0,
                    y - 2.0,
                    2.5,
                    rgba(*cr as f64, *cg as f64, *cb as f64, 0.4),
                    1.0,
                );
            }
            p.text_tracked(
                name,
                sx + 13.0,
                y + 1.2,
                Face::Mono,
                7.25,
                ca(IVORY, alpha),
                "left",
                0.95,
            );
            if active {
                p.fill_rrect(
                    sx + 13.0,
                    y + 6.0,
                    76.0,
                    2.0,
                    1.0,
                    rgba(*cr as f64, *cg as f64, *cb as f64, 0.22),
                );
                p.fill_rrect(
                    sx + 13.0,
                    y + 6.0,
                    76.0 * stroke_frac,
                    2.0,
                    1.0,
                    rgba(*cr as f64, *cg as f64, *cb as f64, 0.95),
                );
            }
        }

        // ── engine block rear housing ────────────────────────────────────
        let fly_r = (rp * 1.86).max(pxcm * 1.8);
        p.fill_rrect(
            ex - fly_r - 16.0,
            wall_bottom - 30.0,
            2.0 * fly_r + 32.0,
            (cy + fly_r + 18.0) - (wall_bottom - 30.0),
            28.0,
            rgba(10.0, 16.0, 24.0, 0.55),
        );
        p.stroke_rrect(
            ex - fly_r - 16.0,
            wall_bottom - 30.0,
            2.0 * fly_r + 32.0,
            (cy + fly_r + 18.0) - (wall_bottom - 30.0),
            28.0,
            rgba(150.0, 200.0, 220.0, 0.08),
            1.0,
        );

        // ── flywheel ─────────────────────────────────────────────────────
        let burst = ((self.rpm - 250.0) / 350.0).clamp(0.0, 1.0);
        let ghosts = 1 + (burst * 2.5) as usize;
        for ghost in 0..ghosts {
            let off = if ghost == 0 {
                0.0
            } else {
                -(ghost as f64) * 0.20
            };
            let a_ghost = if ghost == 0 { 1.0 } else { 0.22 / ghost as f64 };
            p.set_alpha(a_ghost as f32);
            p.fill_ellipse_grad3(
                ex,
                cy,
                fly_r,
                fly_r,
                0.0,
                c(0x263243),
                c(0x131B26),
                c(0x0A0F16),
            );
            p.glow(
                ex - fly_r * 0.3,
                cy - fly_r * 0.3,
                fly_r * 0.9,
                rgba(110.0, 150.0, 190.0, 0.10),
            );
            p.stroke_circle(ex, cy, fly_r, rgba(140.0, 210.0, 225.0, 0.26), 2.2);
            p.stroke_circle(ex, cy, fly_r * 0.86, rgba(140.0, 210.0, 225.0, 0.12), 1.2);
            for k in 0..36 {
                let a = th + off + k as f64 / 36.0 * std::f64::consts::TAU;
                let r1 = fly_r * if k % 3 == 0 { 0.86 } else { 0.91 };
                let (s_, c_) = a.sin_cos();
                let (al, wd) = if k % 3 == 0 { (0.38, 1.5) } else { (0.18, 1.0) };
                p.line(
                    ex + c_ * r1,
                    cy + s_ * r1,
                    ex + c_ * fly_r * 0.98,
                    cy + s_ * fly_r * 0.98,
                    rgba(180.0, 225.0, 240.0, al),
                    wd,
                );
            }
            // counterweight opposite crankpin
            let cw = th + off + pi;
            let (cwc, cws) = cw.sin_cos();
            let cwx = ex + cwc * fly_r * 0.56;
            let cwy = cy + cws * fly_r * 0.56;
            p.fill_rrect_rot(
                cwx,
                cwy,
                fly_r * 0.40,
                fly_r * 0.60,
                8.0,
                cw,
                rgba(255.0, 160.0, 90.0, 0.32),
            );
            p.stroke_rrect_rot(
                cwx,
                cwy,
                fly_r * 0.40,
                fly_r * 0.60,
                8.0,
                cw,
                rgba(255.0, 190.0, 120.0, 0.55),
                1.4,
            );
            p.set_alpha(1.0);
        }
        // hub
        p.orb(
            ex,
            cy,
            (rp * 0.30).clamp(12.0, 22.0),
            c(0xD7E2EC),
            c(0x57657A),
            Some((rgba(140.0, 200.0, 220.0, 1.0), 0.22)),
        );
        p.fill_circle(ex, cy, 4.2, c(0x0A0E14));

        // ── gas inside cylinder ──────────────────────────────────────────
        let gas_x0 = ex - inner + 3.0;
        let gas_x1 = ex + inner - 3.0;
        let gas_top = fire_y + 2.0;
        let gas_bot = crown_now - 1.0;
        // Keep the gas chamber clamp interval non-empty at very small viewports.
        if gas_bot > gas_top + 4.5 {
            p.clip_push(gas_x0, gas_top, gas_x1 - gas_x0, gas_bot - gas_top);
            let (top_col, bot_col) = match cycle {
                0 => (
                    rgba(104.0, 168.0, 255.0, 0.36),
                    rgba(104.0, 168.0, 255.0, 0.06),
                ),
                1 => {
                    let k = stroke_frac;
                    (
                        rgba(
                            lerp(110.0, 190.0, k),
                            lerp(175.0, 160.0, k),
                            lerp(255.0, 250.0, k),
                            0.42,
                        ),
                        rgba(120.0, 170.0, 255.0, 0.05),
                    )
                }
                2 => {
                    let k = (stroke_frac * 1.1).min(1.0);
                    (
                        rgba(255.0, lerp(200.0, 110.0, k), 80.0, 0.62 - 0.44 * k),
                        rgba(255.0, 140.0, 70.0, 0.05),
                    )
                }
                _ => (
                    rgba(255.0, 132.0, 110.0, 0.24 * (1.0 - stroke_frac * 0.6)),
                    rgba(255.0, 132.0, 110.0, 0.03),
                ),
            };
            p.fill_rrect_grad(
                gas_x0,
                gas_top,
                gas_x1 - gas_x0,
                gas_bot - gas_top,
                4.0,
                top_col,
                bot_col,
            );
            let hgt = gas_bot - gas_top;
            match cycle {
                0 => {
                    for k in 0..26 {
                        let ph_ = (k as f64 * 0.37 + th * 2.1).rem_euclid(1.0);
                        let px =
                            ex - inner * 0.55 + (k as f64 * 53.0 + th * 7.0).sin() * inner * 0.38;
                        let py = gas_top + ph_ * hgt;
                        p.fill_circle(
                            px,
                            py,
                            1.6 + (k % 3) as f64 * 0.5,
                            rgba(150.0, 205.0, 255.0, 0.55 * (1.0 - ph_)),
                        );
                    }
                }
                1 => {
                    for k in 0..16 {
                        let ph_ = (k as f64 * 0.31 + th * 1.4).rem_euclid(1.0);
                        let px = ex + ((k as f64 * 2.3 + ph_ * 9.0).sin()) * inner * 0.55;
                        let py = gas_top + ph_ * hgt;
                        p.fill_circle(
                            px,
                            py,
                            1.5,
                            rgba(190.0, 235.0, 255.0, 0.36 * (1.0 - ph_ * 0.5)),
                        );
                    }
                }
                2 => {
                    if stroke_frac < 0.62 {
                        let k = stroke_frac / 0.62;
                        let fl = 1.0 - k;
                        let fx = ex + (th * 23.0).sin() * inner * 0.08;
                        let fy = gas_top + hgt * 0.22;
                        p.glow(
                            fx,
                            fy,
                            inner * (1.25 + 0.15 * (time * 26.0).sin()),
                            rgba(255.0, 150.0, 60.0, 0.55 * fl),
                        );
                        for k2 in 0..12 {
                            let a = k2 as f64 * 0.63 + time * 3.0;
                            let rr = (inner * 0.4) * (0.3 + 0.7 * ((k2 as f64 * 1.7).sin().abs()));
                            let ccx = fx + a.cos() * rr * 0.9;
                            let ccy =
                                (fy + a.sin().abs() * rr * 1.2).clamp(gas_top + 2.0, gas_bot - 2.0);
                            p.fill_circle(
                                ccx,
                                ccy,
                                3.0 + (k2 % 3) as f64 * 1.4,
                                rgba((170 + (k2 % 3) * 22) as f64, 110.0, 70.0, 0.42 * fl),
                            );
                        }
                    }
                }
                _ => {
                    for k in 0..22 {
                        let ph_ = (k as f64 * 0.41 + th * 2.0).rem_euclid(1.0);
                        let px =
                            ex + inner * 0.45 + (k as f64 * 1.9 + th * 5.0).sin() * inner * 0.28;
                        let py = gas_bot - ph_ * hgt;
                        p.fill_circle(px, py, 1.8, rgba(255.0, 170.0, 150.0, 0.5 * (1.0 - ph_)));
                    }
                }
            }
            let men = (gas_bot - gas_top).min(inner * 1.4);
            p.fill_rrect_grad(
                gas_x0,
                gas_top,
                gas_x1 - gas_x0,
                men,
                0.0,
                ca(0xFFFFFF, 0.14),
                ca(0xFFFFFF, 0.0),
            );
            p.clip_pop();
        }

        // ── cylinder walls with fins ─────────────────────────────────────
        let wall_top = fire_y - head_h * 0.36;
        for side in [-1.0_f64, 1.0] {
            let wx = if side < 0.0 {
                ex - inner - wall
            } else {
                ex + inner
            };
            p.fill_rrect_grad3_h(
                wx,
                wall_top,
                wall,
                wall_bottom - wall_top,
                6.0,
                c(0x2A3444),
                c(0x1A2230),
                c(0x101720),
            );
            p.stroke_rrect(
                wx,
                wall_top,
                wall,
                wall_bottom - wall_top,
                6.0,
                ca(0xFFFFFF, 0.12),
                1.0,
            );
            let liner_x = if side < 0.0 { ex - inner } else { ex + inner };
            p.line(
                liner_x,
                wall_top + 14.0,
                liner_x,
                wall_bottom - 4.0,
                rgba(120.0, 228.0, 245.0, 0.45),
                2.2,
            );
            let fins = ((wall_bottom - wall_top - 60.0) / (pxcm * 0.34))
                .floor()
                .max(3.0) as usize;
            for k in 0..fins {
                let fy = wall_top
                    + 42.0
                    + k as f64 * (wall_bottom - wall_top - 70.0) / (fins - 1).max(1) as f64;
                let fx0 = if side < 0.0 { wx - 9.0 } else { wx + wall };
                let fx1 = fx0 + side * 9.0;
                let fx = fx0.min(fx1);
                p.fill_rrect(fx, fy, 9.0, 6.0, 2.0, c(0x18212D));
                p.stroke_rrect(fx, fy, 9.0, 6.0, 2.0, rgba(180.0, 220.0, 235.0, 0.13), 0.8);
            }
        }
        // crankcase top rim
        p.line(
            ex - inner - wall - 16.0,
            wall_bottom,
            ex - inner,
            wall_bottom,
            rgba(160.0, 200.0, 220.0, 0.25),
            2.0,
        );
        p.line(
            ex + inner,
            wall_bottom,
            ex + inner + wall + 16.0,
            wall_bottom,
            rgba(160.0, 200.0, 220.0, 0.25),
            2.0,
        );

        // ── cylinder head, ports, valves & spark plug ────────────────────
        let head_x0 = ex - inner - wall - 26.0;
        let head_w = 2.0 * (inner + wall + 26.0);
        let port_col_i = if cycle == 0 {
            rgba(104.0, 168.0, 255.0, 0.72)
        } else {
            rgba(90.0, 120.0, 150.0, 0.34)
        };
        let port_col_e = if cycle == 3 {
            rgba(255.0, 132.0, 110.0, 0.75)
        } else {
            rgba(150.0, 110.0, 105.0, 0.34)
        };
        // intake pipe (left)
        let intake = quad_curve(
            (head_x0 - 44.0, head_top - 26.0),
            (head_x0 + 16.0, head_top + 2.0),
            (ex - inner * 0.52, fire_y + 3.0),
        );
        p.polyline(&intake, rgba(10.0, 15.0, 22.0, 0.95), 20.0);
        p.polyline(&intake, port_col_i, 7.0);
        // exhaust pipe (right)
        let exhaust = quad_curve(
            (head_x0 + head_w + 44.0, head_top - 26.0),
            (head_x0 + head_w - 16.0, head_top + 2.0),
            (ex + inner * 0.52, fire_y + 3.0),
        );
        p.polyline(&exhaust, rgba(10.0, 15.0, 22.0, 0.95), 20.0);
        p.polyline(&exhaust, port_col_e, 7.0);

        // head block
        p.fill_rrect_grad3_v(
            head_x0,
            head_top,
            head_w,
            fire_y - head_top + 8.0,
            13.0,
            c(0x344052),
            c(0x263141),
            c(0x151D28),
        );
        p.stroke_rrect(
            head_x0,
            head_top,
            head_w,
            fire_y - head_top + 8.0,
            13.0,
            ca(0xFFFFFF, 0.14),
            1.2,
        );
        for k in 0..5 {
            let bx = head_x0 + 20.0 + k as f64 * (head_w - 40.0) / 4.0;
            if (bx - ex).abs() < inner * 0.34 {
                continue;
            }
            p.fill_circle(bx, head_top + 15.0, 3.4, c(0x0E141D));
            p.stroke_circle(
                bx,
                head_top + 15.0,
                3.4,
                rgba(200.0, 230.0, 240.0, 0.28),
                1.0,
            );
        }
        p.line(
            ex - inner,
            fire_y,
            ex + inner,
            fire_y,
            rgba(150.0, 225.0, 240.0, 0.48),
            2.0,
        );

        // valve lifts
        let lift_i = if cycle == 0 || cycle == 3 {
            (stroke_frac * pi).sin().powi(2) * pxcm * if cycle == 0 { 0.26 } else { 0.05 }
        } else {
            0.0
        };
        let lift_e = if cycle == 3 || cycle == 0 {
            (stroke_frac * pi).sin().powi(2) * pxcm * if cycle == 3 { 0.26 } else { 0.04 }
        } else {
            0.0
        };
        for (side, lift, open_rgb) in [
            (-1.0_f64, lift_i, (122.0, 190.0, 255.0)),
            (1.0_f64, lift_e, (255.0, 132.0, 110.0)),
        ] {
            let vx = ex + side * inner * 0.53;
            let stem_top = head_top - 22.0;
            let seat_y = fire_y + 1.0 + lift;
            p.fill_rrect(
                vx - 5.0,
                stem_top,
                10.0,
                (head_top - stem_top) + 8.0,
                3.0,
                c(0x131B26),
            );
            p.stroke_rrect(
                vx - 5.0,
                stem_top,
                10.0,
                (head_top - stem_top) + 8.0,
                3.0,
                rgba(200.0, 230.0, 240.0, 0.22),
                1.0,
            );
            p.zigzag(
                vx - 9.0,
                stem_top + 5.0,
                vx - 9.0,
                head_top - 2.0,
                4,
                5.0,
                rgba(170.0, 200.0, 215.0, 0.38),
                1.3,
            );
            p.line(vx, stem_top + 2.0, vx, seat_y - 4.0, c(0xC8D5E2), 3.4);
            let poppet = [
                (vx - 13.0, seat_y + 3.0),
                (vx - 7.0, seat_y - 4.0),
                (vx + 7.0, seat_y - 4.0),
                (vx + 13.0, seat_y + 3.0),
            ];
            p.fill_poly(&poppet, c(0xB7C6D6));
            p.polyline_closed(&poppet, ca(0xFFFFFF, 0.35), 0.8);
            if lift > 2.0 {
                let a = (lift / (pxcm * 0.26)).clamp(0.0, 1.0);
                p.line(
                    vx,
                    seat_y + 4.0,
                    vx + side * 8.0,
                    seat_y + 12.0 + 10.0 * a,
                    rgba(open_rgb.0, open_rgb.1, open_rgb.2, 0.18),
                    9.0,
                );
            }
        }
        // spark plug
        let sp_x = ex;
        let ceramic_top = head_top - 14.0;
        p.fill_rrect(sp_x - 6.0, ceramic_top, 12.0, 32.0, 3.0, c(0xDDE3E8));
        p.stroke_rrect(
            sp_x - 6.0,
            ceramic_top,
            12.0,
            32.0,
            3.0,
            ca(0x000000, 0.25),
            1.0,
        );
        p.fill_rrect(sp_x - 8.0, ceramic_top + 22.0, 16.0, 7.0, 2.0, c(0x8D99A6));
        p.line(
            sp_x,
            ceramic_top + 29.0,
            sp_x,
            fire_y + 1.0,
            c(0xC8D0D8),
            3.0,
        );
        // spark flash around TDC
        let spark = (-((th - 2.0 * pi) / 0.22).powi(2)).exp();
        if spark > 0.03 {
            p.glow(
                sp_x,
                fire_y + 8.0,
                inner * 1.2,
                rgba(160.0, 220.0, 255.0, 0.75 * spark),
            );
            p.glow(
                sp_x,
                fire_y + 8.0,
                inner * 0.6,
                rgba(255.0, 255.0, 255.0, 0.9 * spark),
            );
            for k in 0..7 {
                let a = k as f64 * 1.31 + 0.4;
                let len = inner * (0.22 + 0.25 * ((k as f64 * 2.1 + time * 40.0).sin().abs()));
                p.line(
                    sp_x,
                    fire_y + 4.0,
                    sp_x + a.cos() * len,
                    fire_y + 4.0 + a.sin().abs() * len * 0.8,
                    rgba(215.0, 240.0, 255.0, 0.85 * spark),
                    1.4,
                );
            }
        }

        // ── piston ───────────────────────────────────────────────────────
        let piston_top = crown_now;
        let piston_x0 = ex - inner + 3.0;
        let piston_w = 2.0 * inner - 6.0;
        p.fill_rrect_grad3_h(
            piston_x0,
            piston_top,
            piston_w,
            ph,
            6.0,
            c(0x222C3B),
            c(0x8C9CAE),
            c(0x1C2431),
        );
        p.stroke_rrect(
            piston_x0,
            piston_top,
            piston_w,
            ph,
            6.0,
            ca(0xFFFFFF, 0.28),
            1.0,
        );
        for k in 0..3 {
            let ry = piston_top + 7.0 + k as f64 * (ph * 0.085);
            p.line(
                piston_x0 + 5.0,
                ry,
                piston_x0 + piston_w - 5.0,
                ry,
                rgba(8.0, 12.0, 18.0, 0.72),
                2.4,
            );
            p.line(
                piston_x0 + 5.0,
                ry - 1.6,
                piston_x0 + piston_w - 5.0,
                ry - 1.6,
                ca(0xFFFFFF, 0.18),
                0.9,
            );
        }
        p.fill_rrect(
            piston_x0 + piston_w * 0.24,
            piston_top + 4.0,
            piston_w * 0.16,
            ph - 9.0,
            5.0,
            ca(0xFFFFFF, 0.07),
        );
        let wr = (ph * 0.17).clamp(5.0, 11.0);
        p.fill_circle(ex, piston_y, wr + 3.0, c(0x141C27));
        p.stroke_circle(ex, piston_y, wr + 3.0, rgba(200.0, 225.0, 240.0, 0.35), 1.2);
        p.orb(ex, piston_y, wr, c(0xD5E0EA), c(0x637186), None);
        p.fill_circle(ex, piston_y, wr * 0.32, c(0x0A0F16));

        // ── connecting rod ───────────────────────────────────────────────
        p.line(pin_x, pin_y, ex, piston_y, rgba(4.0, 8.0, 12.0, 0.65), 17.0);
        let mrx = lerp(pin_x, ex, 0.5);
        let mry = lerp(pin_y, piston_y, 0.5);
        p.line_grad(pin_x, pin_y, mrx, mry, c(0x8C9AAC), c(0xD3DEE9), 10.5, 4);
        p.line_grad(mrx, mry, ex, piston_y, c(0xD3DEE9), c(0x79879A), 10.5, 4);
        p.line(pin_x, pin_y, ex, piston_y, ca(0xFFFFFF, 0.34), 2.6);
        p.line(
            lerp(pin_x, ex, 0.25),
            lerp(pin_y, piston_y, 0.25),
            lerp(pin_x, ex, 0.75),
            lerp(pin_y, piston_y, 0.75),
            rgba(20.0, 30.0, 42.0, 0.4),
            2.0,
        );
        let br = (rp * 0.27).clamp(9.0, 16.0);
        p.fill_circle(pin_x, pin_y, br, c(0x1B2432));
        p.stroke_circle(pin_x, pin_y, br, rgba(215.0, 235.0, 245.0, 0.6), 1.8);
        p.orb(
            pin_x,
            pin_y,
            br * 0.55,
            c(0xFFE3A8),
            c(0xC8772A),
            Some((c(ORANGE), 0.25)),
        );
        p.stroke_circle(ex, piston_y, wr + 3.0, rgba(215.0, 235.0, 245.0, 0.5), 1.6);

        // port labels
        let exhaust_right =
            (if split { card_x0 - 14.0 } else { w - 18.0 }).min(head_x0 + head_w + 54.0);
        let pi_rgb = if cycle == 0 {
            (122.0, 190.0, 255.0, 0.9)
        } else {
            (90.0, 120.0, 150.0, 0.9)
        };
        let pe_rgb = if cycle == 3 {
            (255.0, 132.0, 110.0, 0.9)
        } else {
            (150.0, 110.0, 105.0, 0.9)
        };
        p.text_tracked(
            "INTAKE",
            head_x0 - 26.0,
            head_top - 38.0,
            Face::Mono,
            7.8,
            rgba(pi_rgb.0, pi_rgb.1, pi_rgb.2, pi_rgb.3),
            "center",
            1.4,
        );
        p.text_tracked(
            "EXHAUST",
            exhaust_right,
            head_top - 38.0,
            Face::Mono,
            7.8,
            rgba(pe_rgb.0, pe_rgb.1, pe_rgb.2, pe_rgb.3),
            "right",
            1.4,
        );

        // ── instrument cluster ───────────────────────────────────────────
        if split {
            let x0 = card_x0;
            let cw = cluster_w;
            let card1_y = (h * 0.135).max(72.0);
            let card1_h = (h * 0.325).clamp(210.0, 270.0);
            // tach card
            p.fill_rrect(x0, card1_y, cw, card1_h, 18.0, rgba(12.0, 20.0, 29.0, 0.78));
            p.stroke_rrect(
                x0,
                card1_y,
                cw,
                card1_h,
                18.0,
                rgba(200.0, 230.0, 245.0, 0.09),
                1.0,
            );
            p.text_tracked(
                "TACHOMETER",
                x0 + 18.0,
                card1_y + 23.0,
                Face::Mono,
                8.0,
                ca(IVORY, 0.46),
                "left",
                1.7,
            );
            p.text_tracked(
                "×1000 rev/min",
                x0 + cw - 18.0,
                card1_y + 23.0,
                Face::Mono,
                7.6,
                ca(IVORY, 0.3),
                "right",
                1.3,
            );
            let tcx = x0 + cw * 0.5;
            let tcy = card1_y + card1_h * 0.66;
            let tr = (cw * 0.34).min(card1_h * 0.46);
            let a0 = 0.75 * pi;
            let a1 = 2.25 * pi;
            let rpm_max = 650.0;
            p.arc(
                tcx,
                tcy,
                tr,
                tr,
                a0,
                a1,
                rgba(200.0, 230.0, 245.0, 0.12),
                7.0,
            );
            let ar = a0 + (a1 - a0) * (500.0 / rpm_max);
            p.arc(
                tcx,
                tcy,
                tr,
                tr,
                ar,
                a1,
                rgba(255.0, 122.0, 98.0, 0.72),
                7.0,
            );
            let frac = (self.rpm / rpm_max).clamp(0.0, 1.0);
            let ac = a0 + (a1 - a0) * frac;
            if frac > 0.005 {
                p.arc(
                    tcx,
                    tcy,
                    tr,
                    tr,
                    a0,
                    ac,
                    rgba(110.0, 232.0, 208.0, 0.88),
                    7.0,
                );
            }
            for k in 0..=26 {
                let v = k as f64 * 25.0;
                let a = a0 + (a1 - a0) * (v / rpm_max);
                let (s_, c_) = a.sin_cos();
                let major = k % 2 == 0;
                let r1 = tr - if major { 14.0 } else { 9.0 };
                let r0 = tr - 4.0;
                p.line(
                    tcx + c_ * r0,
                    tcy + s_ * r0,
                    tcx + c_ * r1,
                    tcy + s_ * r1,
                    rgba(220.0, 238.0, 246.0, if major { 0.55 } else { 0.22 }),
                    if major { 1.6 } else { 1.0 },
                );
                if major {
                    let label = format!("{}", (v / 100.0).round() as i32);
                    p.text(
                        &label,
                        tcx + c_ * (tr - 29.0),
                        tcy + s_ * (tr - 29.0) + 4.0,
                        Face::Mono,
                        8.2,
                        ca(IVORY, 0.62),
                        "center",
                    );
                }
            }
            let (ns, nc) = ac.sin_cos();
            p.line(
                tcx - nc * 8.0,
                tcy - ns * 8.0,
                tcx + nc * (tr - 12.0),
                tcy + ns * (tr - 12.0),
                ca(ORANGE, 0.22),
                7.0,
            );
            p.line(
                tcx - nc * 8.0,
                tcy - ns * 8.0,
                tcx + nc * (tr - 12.0),
                tcy + ns * (tr - 12.0),
                c(0xFFD27A),
                2.6,
            );
            p.orb(tcx, tcy, 8.0, c(0xFFE6B8), c(0xB8732A), None);
            p.fill_circle(tcx, tcy, 2.6, c(0x1A120A));
            p.text(
                &format!("{:.0}", self.rpm),
                tcx,
                tcy + tr * 0.62,
                Face::SansBold,
                (tr * 0.34).clamp(24.0, 40.0),
                c(IVORY),
                "center",
            );
            p.text_tracked(
                "RPM",
                tcx,
                tcy + tr * 0.62 + 15.0,
                Face::Mono,
                8.0,
                ca(IVORY, 0.45),
                "center",
                2.0,
            );

            // P–V card
            let card2_y = card1_y + card1_h + 14.0;
            let card2_h = (h - card2_y - 62.0).max(180.0);
            p.fill_rrect(x0, card2_y, cw, card2_h, 18.0, rgba(12.0, 20.0, 29.0, 0.78));
            p.stroke_rrect(
                x0,
                card2_y,
                cw,
                card2_h,
                18.0,
                rgba(200.0, 230.0, 245.0, 0.09),
                1.0,
            );
            let card_narrow = cw < 280.0;
            let pv_title = if card_narrow {
                "P–V DIAGRAM"
            } else {
                "P–V INDICATOR DIAGRAM"
            };
            p.text_tracked(
                pv_title,
                x0 + 18.0,
                card2_y + 23.0,
                Face::Mono,
                8.0,
                ca(IVORY, 0.46),
                "left",
                if card_narrow { 1.4 } else { 1.7 },
            );
            p.text(
                &format!("Wᵢ {:.0} J/cycle", self.work_j),
                x0 + cw - 18.0,
                card2_y + 23.0,
                Face::Mono,
                if card_narrow { 7.8 } else { 8.4 },
                rgba(255.0, 210.0, 140.0, 0.75),
                "right",
            );
            let px0 = x0 + 52.0;
            let px1 = x0 + cw - 22.0;
            let py0 = card2_y + 48.0;
            let py1 = card2_y + card2_h - 58.0;
            let pw = px1 - px0;
            let phh = py1 - py0;
            for k in 0..=4 {
                let y = py0 + phh * k as f64 / 4.0;
                p.line(px0, y, px1, y, rgba(190.0, 225.0, 245.0, 0.08), 1.0);
                let pv = self.p_max * (1.0 - k as f64 / 4.0);
                p.text(
                    &format!("{:.0}", pv),
                    px0 - 8.0,
                    y + 3.0,
                    Face::Mono,
                    7.4,
                    ca(IVORY, 0.42),
                    "right",
                );
            }
            for k in 0..=4 {
                let x = px0 + pw * k as f64 / 4.0;
                p.line(x, py0, x, py1, rgba(190.0, 225.0, 245.0, 0.06), 1.0);
                p.text(
                    &format!("{:.1}", k as f64 / 4.0),
                    x,
                    py1 + 15.0,
                    Face::Mono,
                    7.4,
                    ca(IVORY, 0.42),
                    "center",
                );
            }
            p.line(px0, py0, px0, py1, rgba(200.0, 230.0, 245.0, 0.28), 1.0);
            p.line(px0, py1, px1, py1, rgba(200.0, 230.0, 245.0, 0.28), 1.0);
            p.text_tracked(
                "p [bar]",
                px0,
                py0 - 10.0,
                Face::Mono,
                7.2,
                ca(IVORY, 0.36),
                "left",
                1.3,
            );
            p.text_tracked(
                "V / Vd",
                px1,
                py1 + 29.0,
                Face::Mono,
                7.2,
                ca(IVORY, 0.36),
                "right",
                1.3,
            );

            let map_pv = |v: f64, pv: f64| -> (f64, f64) {
                (px0 + v * pw, py1 - (pv / self.p_max).clamp(0.0, 1.04) * phh)
            };
            let mut loop_pts: Vec<(f64, f64)> = Vec::with_capacity(self.pv.len() + 1);
            for &(v, pv) in &self.pv {
                loop_pts.push(map_pv(v, pv));
            }
            p.fill_poly(&loop_pts, rgba(98.0, 227.0, 196.0, 0.055));
            for seg in loop_pts.windows(2) {
                p.soft_line(
                    seg[0].0,
                    seg[0].1,
                    seg[1].0,
                    seg[1].1,
                    rgba(98.0, 227.0, 196.0, 0.14),
                    6.0,
                );
            }
            p.polyline(&loop_pts, rgba(140.0, 240.0, 220.0, 0.92), 1.9);
            let v_cur = ((s_max - s) / (2.0 * r)).clamp(0.0, 1.0);
            let (dxp, dyp) = map_pv(v_cur, p_cur);
            p.glow(dxp, dyp, 22.0, ca(ORANGE, 0.6));
            p.fill_circle(dxp, dyp, 4.2, c(0xFFE3A6));
            p.stroke_circle(dxp, dyp, 8.5, ca(ORANGE, 0.5), 1.2);
            p.text_tracked(
                "POWER",
                px0 + pw * 0.60,
                py0 + phh * 0.16,
                Face::Mono,
                7.2,
                rgba(255.0, 190.0, 120.0, 0.62),
                "center",
                1.3,
            );
            p.text_tracked(
                "COMPRESSION",
                px0 + pw * 0.055,
                py0 + phh * 0.50,
                Face::Mono,
                7.0,
                rgba(170.0, 220.0, 245.0, 0.6),
                "left",
                1.3,
            );
            p.text_tracked(
                "INTAKE",
                px0 + pw * 0.03,
                py1 - 8.0,
                Face::Mono,
                7.2,
                rgba(140.0, 195.0, 255.0, 0.64),
                "left",
                1.3,
            );
            p.text_tracked(
                "EXHAUST",
                px0 + pw * 0.80,
                py1 - 10.0,
                Face::Mono,
                7.2,
                rgba(255.0, 150.0, 130.0, 0.64),
                "center",
                1.3,
            );
            let fy = card2_y + card2_h - 18.0;
            p.text_tracked(
                &format!("IMEP {:.1} bar", self.imep_bar),
                x0 + 18.0,
                fy,
                Face::Mono,
                7.8,
                ca(IVORY, 0.46),
                "left",
                1.4,
            );
            p.text_tracked(
                &format!("P {:.2} kW", self.power_kw),
                x0 + cw - 18.0,
                fy,
                Face::Mono,
                7.8,
                rgba(255.0, 210.0, 140.0, 0.7),
                "right",
                1.4,
            );
        }

        if w >= 720.0 {
            p.text_tracked(
                "FOUR-STROKE  ·  720° CYCLE  ·  SLIDER-CRANK",
                w - 30.0,
                h - 30.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.36),
                "right",
                1.4,
            );
        }
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        let omega = std::f64::consts::TAU * self.rpm / 60.0;
        let r = self.crank_r;
        let l = self.rod_l;
        let th = self.theta;
        let ds_dth = -r * th.sin()
            - (r * r * th.sin() * th.cos()) / (l * l - r * r * th.sin().powi(2)).max(1e-9).sqrt();
        let piston_speed = ds_dth.abs() * omega * UNIT_M;
        vec![
            Metric::new("Crank speed", fmt(self.rpm, 0), "RPM"),
            Metric::new("Piston speed", format!("{:.2}", piston_speed), "m/s"),
            Metric::new("Peak pressure", format!("{:.1}", self.p_max), "bar"),
            Metric::new("Indicated power", format!("{:.2}", self.power_kw), "kW"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v]
    }
}
