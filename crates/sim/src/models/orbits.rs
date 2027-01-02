//! Orbital dynamics: a Keplerian orrery, the figure-eight three-body ballet,
//! and a gravity-assist probe with live trajectory prediction.
use crate::models::Metric;
use crate::Input;
use mathnx_gfx::*;
use std::collections::VecDeque;
use std::f64::consts::TAU;

fn unproj(x: f64, y: f64, z: f64, yaw: f64, tilt: f64) -> (f64, f64, f64) {
    let (sy, cy) = yaw.sin_cos();
    let xr = x * cy - y * sy;
    let yr = x * sy + y * cy;
    let (st, ct) = tilt.sin_cos();
    (xr, yr * st - z * ct, yr)
}

fn kepler_xyz(a: f64, e: f64, arg: f64, incl: f64, m: f64) -> (f64, f64, f64, f64, f64) {
    let m = m.rem_euclid(TAU);
    let e = e.clamp(0.0, 0.86);
    let mut ecc = if e < 0.8 {
        m + e * m.sin()
    } else {
        std::f64::consts::PI
    };
    let iters = if e < 0.25 { 3 } else { 7 };
    for _ in 0..iters {
        let f = ecc - e * ecc.sin() - m;
        let fp = 1.0 - e * ecc.cos();
        ecc -= f / fp.max(1e-9);
    }
    let nu = 2.0
        * (((1.0 + e) * 0.5).sqrt() * (ecc * 0.5).sin())
            .atan2(((1.0 - e) * 0.5).sqrt() * (ecc * 0.5).cos());
    let r = a * (1.0 - e * ecc.cos());
    let th = nu + arg;
    let (s, c) = th.sin_cos();
    let (si, ci) = incl.sin_cos();
    (r * c, r * s * ci, r * s * si, r, nu)
}

// ═══════════════════════════════════════════════════════════════════════
//  01 · CELESTIAL ORRERY
// ═══════════════════════════════════════════════════════════════════════

struct PlanetDef {
    a: f64,
    e0: f64,
    period: f64,
    phase: f64,
    arg: f64,
    hex: &'static str,
    radius: f64,
    incl: f64,
    ring: bool,
}

const PLANETS: [PlanetDef; 6] = [
    PlanetDef {
        a: 0.42,
        e0: 0.12,
        period: 22.0,
        phase: 0.5,
        arg: 1.1,
        hex: "#FFE0A6",
        radius: 5.2,
        incl: 0.07,
        ring: false,
    },
    PlanetDef {
        a: 0.67,
        e0: 0.04,
        period: 46.0,
        phase: 2.3,
        arg: 0.4,
        hex: "#7FD9FF",
        radius: 7.3,
        incl: 0.03,
        ring: false,
    },
    PlanetDef {
        a: 0.97,
        e0: 0.09,
        period: 82.0,
        phase: 4.2,
        arg: 2.2,
        hex: "#FF8B6E",
        radius: 7.4,
        incl: 0.05,
        ring: false,
    },
    PlanetDef {
        a: 1.35,
        e0: 0.14,
        period: 138.0,
        phase: 0.9,
        arg: 0.8,
        hex: "#6DD6C8",
        radius: 9.2,
        incl: 0.02,
        ring: false,
    },
    PlanetDef {
        a: 1.84,
        e0: 0.07,
        period: 265.0,
        phase: 3.5,
        arg: 0.25,
        hex: "#FFC15E",
        radius: 14.2,
        incl: 0.04,
        ring: false,
    },
    PlanetDef {
        a: 2.38,
        e0: 0.17,
        period: 470.0,
        phase: 5.2,
        arg: 2.65,
        hex: "#C9B8FF",
        radius: 12.4,
        incl: 0.06,
        ring: true,
    },
];

struct Asteroid {
    a: f64,
    e: f64,
    phase: f64,
    size: f64,
    alpha: f64,
    period: f64,
}

pub struct Orrery {
    p_time: f64,
    p_tilt: f64,
    p_ecc: f64,
    p_body: f64,
    t_days: f64,
    yaw: f64,
    zoom: f64,
    drag: bool,
    m_shift: [f64; 6],
    asteroids: Vec<Asteroid>,
    scope_v: f64,
}

impl Orrery {
    pub fn new() -> Self {
        let mut rng = Rng::new(0x0C1E57A2);
        let mut asteroids = Vec::with_capacity(260);
        for _ in 0..260 {
            let a = 1.52 + rng.f().powf(0.8) * 0.22;
            let e = rng.f() * 0.07;
            let period = a.powf(1.5) * 82.0;
            asteroids.push(Asteroid {
                a,
                e,
                phase: rng.f() * TAU,
                size: 0.45 + rng.f().powi(3) * 1.25,
                alpha: 0.18 + rng.f() * 0.5,
                period,
            });
        }
        let mut o = Orrery {
            p_time: 1.0,
            p_tilt: 58.0,
            p_ecc: 1.0,
            p_body: 1.0,
            t_days: 0.0,
            yaw: 0.42,
            zoom: 1.0,
            drag: false,
            m_shift: [0.0; 6],
            asteroids,
            scope_v: 46.0,
        };
        o.scope_v = o.inner_speed();
        o
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.t_days = 0.0;
        self.yaw = 0.42;
        self.zoom = 1.0;
        self.m_shift = [0.0; 6];
        self.scope_v = self.inner_speed();
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "time_warp" => self.p_time = value,
            "tilt" => self.p_tilt = value,
            "ecc_scale" => self.p_ecc = value,
            "body_scale" => self.p_body = value,
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        if key == "align" {
            for i in 0..6 {
                let m = PLANETS[i].phase + TAU * self.t_days / PLANETS[i].period + self.m_shift[i];
                self.m_shift[i] = -m.rem_euclid(TAU);
            }
        }
    }

    fn eff_e(&self, i: usize) -> f64 {
        (PLANETS[i].e0 * self.p_ecc).min(0.78)
    }

    fn mean_anomaly(&self, i: usize, t_days: f64) -> f64 {
        PLANETS[i].phase + TAU * t_days / PLANETS[i].period + self.m_shift[i]
    }

    fn inner_speed(&self) -> f64 {
        let p = &PLANETS[0];
        let e = self.eff_e(0);
        let m = self.mean_anomaly(0, self.t_days);
        let (_, _, _, _, nu) = kepler_xyz(p.a, e, p.arg, p.incl, m);
        let n = TAU / p.period;
        n * p.a * (1.0 + 2.0 * e * nu.cos() + e * e).sqrt() / (1.0 + e * nu.cos()) * 390.0
    }

    fn camera_input(&mut self, input: &Input) {
        if input.pressed {
            self.drag = true;
        }
        if !input.down {
            self.drag = false;
        }
        if self.drag && input.down {
            self.yaw += input.dx * 0.007;
            self.yaw = self.yaw.rem_euclid(TAU);
        }
        if input.wheel.abs() > 0.0 {
            self.zoom = (self.zoom * (-input.wheel * 0.0011).exp()).clamp(0.68, 1.85);
        }
    }

    pub fn interact(&mut self, input: &Input, _w: f64, _h: f64) {
        self.camera_input(input);
    }

    pub fn step(&mut self, dt: f64, input: &Input, _w: f64, _h: f64) {
        self.camera_input(input);
        self.t_days += dt * self.p_time * 22.0;
        self.scope_v = self.inner_speed();
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, _input: &Input) {
        let tilt = self.p_tilt.to_radians();
        let yaw = self.yaw + time * 0.028;
        let base = (w * 0.42).min(h * 0.72) / 3.05;
        let scale = base * self.zoom;
        let cx = w * 0.5;
        let cy = h * 0.515;
        let proj = |x: f64, y: f64, z: f64| -> (f64, f64, f64) {
            let (xr, yr, d) = unproj(x, y, z, yaw, tilt);
            (cx + xr * scale, cy + yr * scale, d)
        };

        // one full-screen pass: studio gradient + ambient glows + orbital plane wash + vignette
        let sheet_ry = (scale * 2.9 * tilt.sin()).max(1.0);
        p.scene_bg(
            w,
            h,
            c(0x070A13),
            c(0x04060B),
            &[
                (
                    w * 0.5,
                    h * 0.50,
                    w.max(h) * 0.62,
                    w.max(h) * 0.62,
                    rgba(255.0, 150.0, 70.0, 0.075),
                ),
                (
                    w * 0.18,
                    h * 0.16,
                    w * 0.42,
                    w * 0.42,
                    rgba(80.0, 110.0, 220.0, 0.05),
                ),
                (
                    cx,
                    cy,
                    scale * 2.9,
                    sheet_ry,
                    rgba(255.0, 193.0, 94.0, 0.075),
                ),
            ],
            0.55,
        );
        star_field(p, w, h, 0x51A7, 330, c(0xECF0FF), 0.8);

        // asteroid belt
        for ast in &self.asteroids {
            let m = ast.phase + TAU * self.t_days / ast.period;
            let (x, y, z, _, _) = kepler_xyz(ast.a, ast.e, 0.0, 0.0, m);
            let (sx, sy, _) = proj(x, y, z);
            if sx < -8.0 || sx > w + 8.0 || sy < -8.0 || sy > h + 8.0 {
                continue;
            }
            p.fill_circle(sx, sy, ast.size, rgba(255.0, 217.0, 160.0, ast.alpha));
        }

        // everything below can share the line batch until the sun is drawn
        // sparse instrument rings on the orbital plane
        let mut ring = [(0.0f64, 0.0f64); 141];
        for &(r_ring, a) in &[(0.82, 0.055), (1.66, 0.06), (2.58, 0.085)] {
            for (k, slot) in ring.iter_mut().enumerate() {
                let th = k as f64 / 140.0 * TAU;
                let (x, y, _) = proj(r_ring * th.cos(), r_ring * th.sin(), 0.0);
                *slot = (x, y);
            }
            p.polyline(&ring, rgba(184.0, 200.0, 255.0, a), 1.0);
        }
        for k in 0..48 {
            let th = k as f64 / 48.0 * TAU;
            let (s, c_) = th.sin_cos();
            let r0 = 2.58;
            let r1 = 2.58 + if k % 4 == 0 { 0.085 } else { 0.042 };
            let (x1, y1, _) = proj(r0 * c_, r0 * s, 0.0);
            let (x2, y2, _) = proj(r1 * c_, r1 * s, 0.0);
            p.line(
                x1,
                y1,
                x2,
                y2,
                rgba(198.0, 210.0, 255.0, if k % 4 == 0 { 0.28 } else { 0.13 }),
                1.0,
            );
        }
        // faint cardinal axes
        for &(ax, ay) in &[(2.58, 0.0), (0.0, 2.58)] {
            let (x1, y1, _) = proj(-ax, -ay, 0.0);
            let (x2, y2, _) = proj(ax, ay, 0.0);
            p.dashed_line(
                x1,
                y1,
                x2,
                y2,
                rgba(198.0, 210.0, 255.0, 0.09),
                1.0,
                2.0,
                7.0,
            );
        }

        // orbit rings + bright progress arc
        for (i, pl) in PLANETS.iter().enumerate() {
            let e = self.eff_e(i);
            let col =
                c(u32::from_str_radix(pl.hex.trim_start_matches('#'), 16).unwrap_or(0xFFFFFF));
            let m_now = self.mean_anomaly(i, self.t_days);
            let mut orbit = [(0.0f64, 0.0f64); 121];
            for (k, slot) in orbit.iter_mut().enumerate() {
                let m = k as f64 / 120.0 * TAU;
                let (x, y, z, _, _) = kepler_xyz(pl.a, e, pl.arg, pl.incl, m);
                let (sx, sy, _) = proj(x, y, z);
                *slot = (sx, sy);
            }
            p.polyline(&orbit, rgba(214.0, 222.0, 255.0, 0.13), 1.0);
            // luminous wake arc behind the planet
            let steps = 46;
            for pass in 0..2 {
                let (a, wd) = if pass == 0 { (0.16, 4.2) } else { (0.62, 1.45) };
                let mut wake = [(0.0f64, 0.0f64); 47];
                for (k, slot) in wake.iter_mut().enumerate() {
                    let back = 1.15 * (1.0 - k as f64 / steps as f64);
                    let (x, y, z, _, _) = kepler_xyz(pl.a, e, pl.arg, pl.incl, m_now - back);
                    let (sx, sy, _) = proj(x, y, z);
                    *slot = (sx, sy);
                }
                p.polyline(&wake, col.with_a(a), wd);
            }
        }

        // sun
        let pulse = 1.0 + 0.05 * (time * 2.3).sin();
        let (sun_x, sun_y, _) = proj(0.0, 0.0, 0.0);
        p.glow(sun_x, sun_y, 190.0 * pulse, rgba(255.0, 170.0, 80.0, 0.46));
        p.glow(sun_x, sun_y, 70.0 * pulse, rgba(255.0, 220.0, 160.0, 0.62));
        p.glow_ellipse(sun_x, sun_y, 135.0, 2.6, rgba(255.0, 220.0, 170.0, 0.34));
        let sr = 12.5 * (0.9 + 0.1 * self.p_body);
        p.orb(
            sun_x,
            sun_y,
            sr,
            c(0xFFE9B0),
            c(0xFF9B3D),
            Some((rgba(255.0, 190.0, 100.0, 1.0), 0.5)),
        );
        for k in 0..3 {
            let rr = sr * (2.1 + k as f64 * 0.7);
            let ry = rr * tilt.sin() * (0.85 + 0.15 * ((time * 0.8 + k as f64).cos()));
            let rot = 0.3 + k as f64 * 0.9 + time * 0.04 * (k as f64 - 1.0);
            p.stroke_ellipse(
                sun_x,
                sun_y,
                rr,
                ry,
                rot,
                rgba(255.0, 210.0, 140.0, 0.22),
                1.0,
            );
        }

        // planets, depth sorted
        let mut order: [(usize, f64, f64, f64, f64); 6] = [(0, 0.0, 0.0, 0.0, 0.0); 6];
        for (i, slot) in order.iter_mut().enumerate() {
            let pl = &PLANETS[i];
            let e = self.eff_e(i);
            let (x, y, z, _, _) =
                kepler_xyz(pl.a, e, pl.arg, pl.incl, self.mean_anomaly(i, self.t_days));
            let (sx, sy, d) = proj(x, y, z);
            *slot = (i, sx, sy, d, z);
        }
        order.sort_by(|a, b| a.3.partial_cmp(&b.3).unwrap_or(std::cmp::Ordering::Equal));
        let mut label_pos = [(0usize, 0.0f64, 0.0f64); 6];
        for (slot, &(i, sx, sy, _d, _z)) in label_pos.iter_mut().zip(order.iter()) {
            let pl = &PLANETS[i];
            let hexv = u32::from_str_radix(pl.hex.trim_start_matches('#'), 16).unwrap_or(0xFFFFFF);
            let col = c(hexv);
            let r = pl.radius * self.p_body * (1.0 + 0.03 * (time * 1.7 + i as f64).sin());
            if pl.ring {
                p.stroke_ellipse(sx, sy, r * 2.05, r * 0.68, -0.35, col.with_a(0.5), 2.0);
                p.stroke_ellipse(sx, sy, r * 2.05, r * 0.68, -0.35, col.with_a(0.22), 4.4);
            }
            p.orb(
                sx,
                sy,
                r,
                col,
                col.mix(c(0x080B14), 0.62),
                Some((col, 0.30)),
            );
            p.stroke_circle(sx, sy, r + 6.0, col.with_a(0.28), 1.0);
            if i == 3 {
                let ma = time * 2.3 + 0.8;
                let mx = sx + ma.cos() * (r + 13.0);
                let my = sy + ma.sin() * (r + 13.0) * tilt.sin().max(0.35);
                p.stroke_ellipse(
                    sx,
                    sy,
                    r + 13.0,
                    (r + 13.0) * tilt.sin().max(0.35),
                    0.0,
                    rgba(216.0, 230.0, 255.0, 0.18),
                    0.9,
                );
                p.fill_circle(mx, my, 2.0, c(0xE8EEFF));
            }
            *slot = (i, sx, sy);
        }

        // planet labels — radially outward, collision-resolved, with soft backing plates
        if w > 520.0 {
            const PLABELS: [&str; 6] = [
                "I  ·  VESPER",
                "II  ·  THALASSA",
                "III  ·  CINDER",
                "IV  ·  AURELIA",
                "V  ·  HALCYON",
                "VI  ·  BOREAS",
            ];
            let mut labs: [(usize, f64, f64, f64, f64, f64, f64, &'static str, bool); 6] =
                [(0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, "", false); 6];
            for (k, &(i, sx, sy)) in label_pos.iter().enumerate() {
                let pl = &PLANETS[i];
                let r = (pl.radius * self.p_body).max(4.0);
                let right_side = sx >= cx;
                let label = PLABELS[i];
                let tw = p.measure_tracked(label, Face::Mono, 8.0, 1.1);
                let bw = tw + 12.0;
                let mut px = if right_side {
                    sx + r + 12.0
                } else {
                    sx - r - 12.0 - bw
                };
                px = px.clamp(28.0, w - 28.0 - bw);
                let mut py = sy - r - 24.0;
                py = py.clamp(64.0, h - 78.0);
                labs[k] = (i, sx, sy, r, px, py, bw, label, right_side);
            }
            let mut ord = [0usize, 1, 2, 3, 4, 5];
            ord.sort_by(|&a, &b| {
                labs[a]
                    .5
                    .partial_cmp(&labs[b].5)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            for _pass in 0..8 {
                let mut moved = false;
                for oi in 0..ord.len() {
                    for oj in (oi + 1)..ord.len() {
                        let (ia, ib) = (ord[oi], ord[oj]);
                        let (ax, aw, ay) = (labs[ia].4, labs[ia].6, labs[ia].5);
                        let (bx, bw, by) = (labs[ib].4, labs[ib].6, labs[ib].5);
                        let x_overlap = ax < bx + bw + 4.0 && bx < ax + aw + 4.0;
                        let y_overlap = (ay - 3.0) < by + 15.0 && (by - 3.0) < ay + 15.0;
                        if x_overlap && y_overlap {
                            let mut ny = ay - 16.5;
                            if ny < 62.0 {
                                ny = by + 16.5;
                            }
                            labs[ia].5 = ny.clamp(60.0, h - 76.0);
                            moved = true;
                        }
                    }
                }
                if !moved {
                    break;
                }
            }
            // batched by primitive: all leaders, then all pills, then all labels
            for lb in &labs {
                let (i, sx, sy, r, px, py, bw, _label, right_side) = *lb;
                let pl = &PLANETS[i];
                let col =
                    c(u32::from_str_radix(pl.hex.trim_start_matches('#'), 16).unwrap_or(0xFFFFFF));
                let pill_cx = px + bw * 0.5;
                let edge_y = if sy > py + 7.5 { py + 15.0 } else { py };
                p.line(
                    sx + if right_side { r * 0.72 } else { -r * 0.72 },
                    sy - r * 0.72,
                    pill_cx,
                    edge_y,
                    col.with_a(0.26),
                    0.8,
                );
            }
            for lb in &labs {
                let (i, _sx, _sy, _r, px, py, bw, _label, _right_side) = *lb;
                let pl = &PLANETS[i];
                let col =
                    c(u32::from_str_radix(pl.hex.trim_start_matches('#'), 16).unwrap_or(0xFFFFFF));
                p.fill_rrect(px, py, bw, 15.0, 4.5, rgba(5.0, 8.0, 14.0, 0.66));
                p.stroke_rrect(px, py, bw, 15.0, 4.5, col.with_a(0.24), 0.8);
            }
            for lb in &labs {
                let (_i, _sx, _sy, _r, px, py, bw, label, _right_side) = *lb;
                p.text_tracked(
                    label,
                    px + bw * 0.5,
                    py + 10.4,
                    Face::Mono,
                    8.0,
                    ca(IVORY, 0.86),
                    "center",
                    1.1,
                );
            }
        }

        // scale bar
        let bar = scale;
        let bx2 = w - 44.0;
        let bx1 = bx2 - bar;
        let by = h - 39.0;
        p.line(bx1, by - 4.0, bx1, by + 4.0, ca(IVORY, 0.5), 1.2);
        p.line(bx1, by, bx2, by, ca(IVORY, 0.5), 1.2);
        p.line(bx2, by - 4.0, bx2, by + 4.0, ca(IVORY, 0.5), 1.2);
        p.text_tracked(
            "1.0 AU",
            (bx1 + bx2) * 0.5,
            by - 8.0,
            Face::Mono,
            8.0,
            ca(IVORY, 0.5),
            "center",
            1.2,
        );

        if self.drag {
            p.text_tracked(
                "ORBITING CAMERA",
                w - 44.0,
                96.0,
                Face::Mono,
                8.5,
                ca(ORANGE, 0.85),
                "right",
                1.6,
            );
        }
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Simulated time", fmt(self.t_days, 0), "days"),
            Metric::new("Vesper year", fmt(PLANETS[0].period, 0), "days"),
            Metric::new("Boreas year", fmt(PLANETS[5].period, 0), "days"),
            Metric::new("Asteroids", "260", "tracked"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v]
    }
}

// ═══════════════════════════════════════════════════════════════════════
//  02 · THREE-BODY BALLET
// ═══════════════════════════════════════════════════════════════════════

const TB_NAMES: [&str; 3] = ["BODY I", "BODY II", "BODY III"];
const FIG8_X: [[f64; 2]; 3] = [
    [0.97000436, -0.24308753],
    [-0.97000436, 0.24308753],
    [0.0, 0.0],
];
const FIG8_V: [[f64; 2]; 3] = [
    [0.4662036850, 0.4323657300],
    [0.4662036850, 0.4323657300],
    [-0.93240737, -0.86473146],
];

pub struct ThreeBody {
    gravity: f64,
    time_flow: f64,
    trail_cap: usize,
    softening: f64,
    pos: [[f64; 2]; 3],
    vel: [[f64; 2]; 3],
    trails: [VecDeque<(f64, f64)>; 3],
    scratch: Vec<(f64, f64)>,
    dragging: Option<usize>,
    time: f64,
    scope_v: f64,
}

impl ThreeBody {
    pub fn new() -> Self {
        let mut m = ThreeBody {
            gravity: 1.0,
            time_flow: 1.0,
            trail_cap: 480,
            softening: 0.008,
            pos: FIG8_X,
            vel: FIG8_V,
            trails: [
                VecDeque::with_capacity(900),
                VecDeque::with_capacity(900),
                VecDeque::with_capacity(900),
            ],
            scratch: Vec::with_capacity(900),
            dragging: None,
            time: 0.0,
            scope_v: 0.93,
        };
        m.reset(800.0, 700.0);
        m
    }

    fn restore(&mut self) {
        self.pos = FIG8_X;
        self.vel = FIG8_V;
        for t in &mut self.trails {
            t.clear();
        }
        self.time = 0.0;
        self.scope_v = (self.vel[0][0] * self.vel[0][0] + self.vel[0][1] * self.vel[0][1]).sqrt();
    }

    pub fn reset(&mut self, w: f64, h: f64) {
        self.restore();
        self.dragging = None;
        // pre-roll a full figure-eight so the luminous ribbon is drawn on arrival
        let frames = (4.0 * 60.0) as usize;
        for _ in 0..frames {
            self.push_trail();
            self.integrate(1.0 / 60.0, true);
        }
        let _ = (w, h);
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "gravity" => self.gravity = value,
            "time_flow" => self.time_flow = value,
            "trail_len" => {
                self.trail_cap = value.round() as usize;
                for t in &mut self.trails {
                    while t.len() > self.trail_cap {
                        t.pop_front();
                    }
                }
            }
            "softening" => self.softening = value,
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "perturb" => {
                // a deliberate symmetry-breaking nudge, the butterfly effect in action
                let n = (self.time * 7.31).sin() * 0.012;
                self.pos[0][0] += 0.020;
                self.pos[0][1] -= 0.010;
                self.vel[0][0] += 0.085 + n;
                self.vel[0][1] += 0.055;
                self.vel[1][0] -= 0.040;
                self.vel[1][1] += 0.075 - n;
                self.vel[2][0] -= 0.045;
                self.vel[2][1] -= 0.130;
            }
            "restore" => self.restore(),
            _ => {}
        }
    }

    fn accel(pos: &[[f64; 2]; 3], g: f64, eps2: f64) -> [[f64; 2]; 3] {
        let mut a = [[0.0; 2]; 3];
        for i in 0..3 {
            for j in 0..3 {
                if i == j {
                    continue;
                }
                let dx = pos[j][0] - pos[i][0];
                let dy = pos[j][1] - pos[i][1];
                let r2 = dx * dx + dy * dy + eps2;
                let inv = g / (r2 * r2.sqrt());
                a[i][0] += dx * inv;
                a[i][1] += dy * inv;
            }
        }
        a
    }

    fn rk4(&mut self, h: f64) {
        let g = self.gravity;
        let eps2 = self.softening * self.softening;
        let p0 = self.pos;
        let v0 = self.vel;
        let a1 = Self::accel(&p0, g, eps2);
        let mut p = [[0.0; 2]; 3];
        let mut v = [[0.0; 2]; 3];
        for i in 0..3 {
            for k in 0..2 {
                p[i][k] = p0[i][k] + 0.5 * h * v0[i][k];
                v[i][k] = v0[i][k] + 0.5 * h * a1[i][k];
            }
        }
        let a2 = Self::accel(&p, g, eps2);
        for i in 0..3 {
            for k in 0..2 {
                p[i][k] = p0[i][k] + 0.5 * h * v[i][k];
                v[i][k] = v0[i][k] + 0.5 * h * a2[i][k];
            }
        }
        let a3 = Self::accel(&p, g, eps2);
        for i in 0..3 {
            for k in 0..2 {
                p[i][k] = p0[i][k] + h * v[i][k];
                v[i][k] = v0[i][k] + h * a3[i][k];
            }
        }
        let a4 = Self::accel(&p, g, eps2);
        for i in 0..3 {
            for k in 0..2 {
                let v1 = v0[i][k];
                let v2 = v0[i][k] + 0.5 * h * a1[i][k];
                let v3 = v0[i][k] + 0.5 * h * a2[i][k];
                let v4 = v0[i][k] + h * a3[i][k];
                self.pos[i][k] = p0[i][k] + h / 6.0 * (v1 + 2.0 * v2 + 2.0 * v3 + v4);
                self.vel[i][k] =
                    v0[i][k] + h / 6.0 * (a1[i][k] + 2.0 * a2[i][k] + 2.0 * a3[i][k] + a4[i][k]);
            }
        }
    }

    fn push_trail(&mut self) {
        let minsq = 0.0045 * 0.0045;
        for i in 0..3 {
            let p = (self.pos[i][0], self.pos[i][1]);
            let push = match self.trails[i].back() {
                None => true,
                Some(last) => (last.0 - p.0).powi(2) + (last.1 - p.1).powi(2) > minsq,
            };
            if push {
                self.trails[i].push_back(p);
                if self.trails[i].len() > self.trail_cap {
                    self.trails[i].pop_front();
                }
            }
        }
    }

    fn integrate(&mut self, dt: f64, record: bool) {
        let total = dt * self.time_flow * 0.74;
        let sub = 10;
        let h = total / sub as f64;
        for _ in 0..sub {
            self.rk4(h);
        }
        self.time += total;
        if record {
            self.push_trail();
        }
        let v = self.vel[0];
        self.scope_v = (v[0] * v[0] + v[1] * v[1]).sqrt();
    }

    fn view(w: f64, h: f64) -> (f64, f64, f64) {
        let scale = (w * 0.322).min(h * 0.375).min(330.0);
        (scale, w * 0.5, h * 0.505)
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        let (scale, cx, cy) = Self::view(w, h);
        if input.pressed && self.dragging.is_none() {
            let mut best: Option<(usize, f64)> = None;
            for i in 0..3 {
                let sx = cx + self.pos[i][0] * scale;
                let sy = cy + self.pos[i][1] * scale;
                let d2 = (sx - input.x).powi(2) + (sy - input.y).powi(2);
                if d2 < 54.0 * 54.0 && best.map(|b| d2 < b.1).unwrap_or(true) {
                    best = Some((i, d2));
                }
            }
            if let Some((i, _)) = best {
                self.dragging = Some(i);
                for v in &mut self.vel {
                    *v = [0.0, 0.0];
                }
            }
        }
        if let Some(i) = self.dragging {
            if input.down {
                self.pos[i][0] = ((input.x - cx) / scale).clamp(-1.9, 1.9);
                self.pos[i][1] = ((input.y - cy) / scale).clamp(-1.9, 1.9);
                self.vel[i] = [0.0, 0.0];
            } else {
                self.dragging = None;
            }
        }
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        let (scale, cx, cy) = Self::view(w, h);
        let dt = dt.max(1e-4);
        if input.pressed && self.dragging.is_none() {
            let mut best: Option<(usize, f64)> = None;
            for i in 0..3 {
                let sx = cx + self.pos[i][0] * scale;
                let sy = cy + self.pos[i][1] * scale;
                let d2 = (sx - input.x).powi(2) + (sy - input.y).powi(2);
                if d2 < 54.0 * 54.0 && best.map(|b| d2 < b.1).unwrap_or(true) {
                    best = Some((i, d2));
                }
            }
            if let Some((i, _)) = best {
                self.dragging = Some(i);
                for v in &mut self.vel {
                    *v = [0.0, 0.0];
                }
            }
        }
        if let Some(i) = self.dragging {
            if input.down {
                let nx = ((input.x - cx) / scale).clamp(-1.9, 1.9);
                let ny = ((input.y - cy) / scale).clamp(-1.9, 1.9);
                if !input.pressed {
                    let mut vx = (nx - self.pos[i][0]) / dt * 0.62;
                    let vy = (ny - self.pos[i][1]) / dt * 0.62;
                    let sp = (vx * vx + vy * vy).sqrt();
                    if sp > 3.2 {
                        vx = vx / sp * 3.2;
                    }
                    let vy = if sp > 3.2 { vy / sp * 3.2 } else { vy };
                    self.vel[i] = [vx, vy];
                }
                self.pos[i] = [nx, ny];
            } else {
                self.dragging = None;
                self.scope_v = (self.vel[i][0].powi(2) + self.vel[i][1].powi(2)).sqrt();
            }
            return;
        }
        self.integrate(dt, true);
    }

    fn energy(&self) -> f64 {
        let mut e = 0.0;
        for i in 0..3 {
            e += 0.5 * (self.vel[i][0].powi(2) + self.vel[i][1].powi(2));
        }
        let eps2 = self.softening * self.softening;
        for i in 0..3 {
            for j in (i + 1)..3 {
                let dx = self.pos[j][0] - self.pos[i][0];
                let dy = self.pos[j][1] - self.pos[i][1];
                e -= self.gravity / (dx * dx + dy * dy + eps2).sqrt();
            }
        }
        e
    }

    fn angular_momentum(&self) -> f64 {
        let mut l = 0.0;
        for i in 0..3 {
            l += self.pos[i][0] * self.vel[i][1] - self.pos[i][1] * self.vel[i][0];
        }
        l
    }

    fn min_separation(&self) -> f64 {
        let mut m = f64::MAX;
        for i in 0..3 {
            for j in (i + 1)..3 {
                let d = ((self.pos[j][0] - self.pos[i][0]).powi(2)
                    + (self.pos[j][1] - self.pos[i][1]).powi(2))
                .sqrt();
                m = m.min(d);
            }
        }
        m
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, input: &Input) {
        p.scene_bg(
            w,
            h,
            c(0x070A14),
            c(0x04050B),
            &[
                (
                    w * 0.5,
                    h * 0.50,
                    w.max(h) * 0.58,
                    w.max(h) * 0.58,
                    rgba(255.0, 150.0, 90.0, 0.06),
                ),
                (
                    w * 0.2,
                    h * 0.3,
                    w * 0.4,
                    w * 0.4,
                    rgba(90.0, 120.0, 240.0, 0.045),
                ),
            ],
            0.6,
        );
        star_field(p, w, h, 0x3B0D1E, 270, c(0xE8ECFF), 0.78);

        let (scale, cx, cy) = Self::view(w, h);

        // instrument rings
        for &(r, a, dashed) in &[(1.02, 0.06, false), (1.42, 0.04, false), (1.86, 0.06, true)] {
            if dashed {
                p.dashed_circle(
                    cx,
                    cy,
                    r * scale,
                    rgba(198.0, 210.0, 255.0, a),
                    1.0,
                    1.5,
                    5.5,
                );
            } else {
                p.stroke_circle(cx, cy, r * scale, rgba(198.0, 210.0, 255.0, a), 1.0);
            }
        }
        for k in 0..72 {
            let th = k as f64 / 72.0 * TAU + time * 0.03;
            let (s, c_) = th.sin_cos();
            let r1 = 1.86 * scale;
            let r2 = r1 + if k % 6 == 0 { 9.0 } else { 4.5 };
            p.line(
                cx + c_ * r1,
                cy + s * r1,
                cx + c_ * r2,
                cy + s * r2,
                rgba(198.0, 210.0, 255.0, if k % 6 == 0 { 0.2 } else { 0.09 }),
                1.0,
            );
        }
        p.line(
            cx - 1.86 * scale,
            cy,
            cx + 1.86 * scale,
            cy,
            rgba(198.0, 210.0, 255.0, 0.045),
            1.0,
        );
        p.line(
            cx,
            cy - 1.86 * scale,
            cx,
            cy + 1.86 * scale,
            rgba(198.0, 210.0, 255.0, 0.045),
            1.0,
        );
        p.line(cx - 5.0, cy, cx + 5.0, cy, ca(IVORY, 0.2), 1.0);
        p.line(cx, cy - 5.0, cx, cy + 5.0, ca(IVORY, 0.2), 1.0);

        // trails (luminous braided ribbons)
        let tb = [c(0xFFC15E), c(0xFF7A62), c(0x7AA7FF)];
        for i in 0..3 {
            self.scratch.clear();
            for &pt in &self.trails[i] {
                self.scratch.push((cx + pt.0 * scale, cy + pt.1 * scale));
            }
            p.fading_trail(&self.scratch, tb[i], 8.0, 0.17, true);
            p.fading_trail(&self.scratch, tb[i], 2.9, 0.95, true);
            p.fading_trail(&self.scratch, c(0xFFF4E0), 1.0, 0.30, true);
        }

        // bodies
        for i in 0..3 {
            let sx = cx + self.pos[i][0] * scale;
            let sy = cy + self.pos[i][1] * scale;
            let col = tb[i];
            let pulse = 1.0 + 0.06 * (time * 3.0 + i as f64 * 2.1).sin();
            p.glow(sx, sy, 55.0 * pulse, col.with_a(0.42));
            if self.dragging == Some(i) {
                p.stroke_circle(sx, sy, 23.0, col.with_a(0.75), 1.2);
                p.dashed_circle(sx, sy, 30.0, col.with_a(0.3), 1.0, 3.0, 4.0);
            }
            p.stroke_circle(sx, sy, 15.5, col.with_a(0.22), 1.0);
            p.orb(
                sx,
                sy,
                10.5,
                col,
                col.mix(c(0x070A12), 0.6),
                Some((col, 0.45)),
            );
            p.stroke_circle(sx, sy, 10.5, ca(0xFFFFFF, 0.35), 0.8);
            p.text_tracked(
                TB_NAMES[i],
                sx + 19.0,
                sy - 14.0,
                Face::Mono,
                8.2,
                col.with_a(0.85),
                "left",
                1.3,
            );
            let vx = self.vel[i][0];
            let vy = self.vel[i][1];
            let sp = (vx * vx + vy * vy).sqrt().max(1e-3);
            let vl = (sp * 18.0).min(38.0);
            p.arrow(
                sx + vx / sp * 17.0,
                sy + vy / sp * 17.0,
                sx + vx / sp * (17.0 + vl),
                sy + vy / sp * (17.0 + vl),
                col.with_a(0.5),
                1.2,
                5.0,
            );
        }

        if w >= 600.0 {
            p.text_tracked(
                "FIG. 8  ·  CHENCINER–MONTGOMERY  ·  T = 6.3259",
                w - 38.0,
                h - 38.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.36),
                "right",
                1.4,
            );
        }
        p.text_tracked(
            "COM",
            cx + 8.0,
            cy + 15.0,
            Face::Mono,
            7.5,
            ca(IVORY, 0.3),
            "left",
            1.2,
        );
        let _ = input;
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Total energy", fmt(self.energy(), 3), "E"),
            Metric::new(
                "Angular momentum",
                {
                    let l = self.angular_momentum();
                    if l.abs() < 0.0005 {
                        "0.000".to_string()
                    } else {
                        fmt(l, 3)
                    }
                },
                "L",
            ),
            Metric::new("Min. separation", fmt(self.min_separation(), 3), "u"),
            Metric::new("System time", fmt(self.time, 1), "t"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v]
    }
}

// ═══════════════════════════════════════════════════════════════════════
//  03 · GRAVITY ASSIST
// ═══════════════════════════════════════════════════════════════════════

const MU_S: f64 = 20.0;
const R_PLANET: f64 = 2.7;
const MU_P0: f64 = 9.0;
const PHI0: f64 = 2.0943951023931953; // 120° — tuned for a clean default flyby
const LAUNCH_X: f64 = -5.6;

pub struct Slingshot {
    launch_speed: f64,
    aim: f64,
    planet_mass: f64,
    time_warp: f64,
    px: f64,
    py: f64,
    vx: f64,
    vy: f64,
    alive: bool,
    flight_t: f64,
    trail: VecDeque<(f64, f64)>,
    scratch: Vec<(f64, f64)>,
    pred: Vec<(f64, f64)>,
    pred_age: u32,
    best_approach: f64,
    max_speed: f64,
    last_speed: f64,
    respawn: f64,
    flash: f64,
    hit_pos: (f64, f64),
    aiming: bool,
    scope_v: f64,
}

impl Slingshot {
    pub fn new() -> Self {
        let mut s = Slingshot {
            launch_speed: 2.20,
            aim: 0.90,
            planet_mass: 1.0,
            time_warp: 1.0,
            px: LAUNCH_X,
            py: 0.90,
            vx: 2.20,
            vy: 0.0,
            alive: true,
            flight_t: 0.0,
            trail: VecDeque::with_capacity(1200),
            scratch: Vec::with_capacity(1200),
            pred: Vec::with_capacity(260),
            pred_age: 0,
            best_approach: 99.0,
            max_speed: 2.20,
            last_speed: 2.20,
            respawn: 0.0,
            flash: 0.0,
            hit_pos: (0.0, 0.0),
            aiming: false,
            scope_v: 2.20,
        };
        s.reset(800.0, 700.0);
        s
    }

    fn omega_p() -> f64 {
        (MU_S / (R_PLANET * R_PLANET * R_PLANET)).sqrt()
    }

    fn planet_pos(t: f64) -> (f64, f64) {
        let th = PHI0 + Self::omega_p() * t;
        (R_PLANET * th.cos(), R_PLANET * th.sin())
    }

    fn launch(&mut self) {
        self.aiming = false;
        self.px = LAUNCH_X;
        self.py = self.aim;
        self.vx = self.launch_speed;
        self.vy = 0.0;
        self.alive = true;
        self.flight_t = 0.0;
        self.trail.clear();
        self.best_approach = 99.0;
        self.max_speed = self.launch_speed;
        self.last_speed = self.launch_speed;
        self.respawn = 0.0;
        self.flash = 0.0;
        self.scope_v = self.launch_speed;
        self.pred_age = 0;
        self.refresh_prediction();
    }

    fn refresh_prediction(&mut self) {
        let mut out = std::mem::take(&mut self.pred);
        out.clear();
        if self.alive {
            let mut t = self.flight_t;
            let mut x = self.px;
            let mut y = self.py;
            let mut vx = self.vx;
            let mut vy = self.vy;
            let h = 0.006;
            for step in 0..720 {
                let k1 = Self::deriv(t, x, y, vx, vy, self.planet_mass);
                let k2 = Self::deriv(
                    t + h * 0.5,
                    x + h * 0.5 * k1[0],
                    y + h * 0.5 * k1[1],
                    vx + h * 0.5 * k1[2],
                    vy + h * 0.5 * k1[3],
                    self.planet_mass,
                );
                let k3 = Self::deriv(
                    t + h * 0.5,
                    x + h * 0.5 * k2[0],
                    y + h * 0.5 * k2[1],
                    vx + h * 0.5 * k2[2],
                    vy + h * 0.5 * k2[3],
                    self.planet_mass,
                );
                let k4 = Self::deriv(
                    t + h,
                    x + h * k3[0],
                    y + h * k3[1],
                    vx + h * k3[2],
                    vy + h * k3[3],
                    self.planet_mass,
                );
                x += h / 6.0 * (k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0]);
                y += h / 6.0 * (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1]);
                vx += h / 6.0 * (k1[2] + 2.0 * k2[2] + 2.0 * k3[2] + k4[2]);
                vy += h / 6.0 * (k1[3] + 2.0 * k2[3] + 2.0 * k3[3] + k4[3]);
                t += h;
                if step % 3 == 0 {
                    out.push((x, y));
                }
                let r = (x * x + y * y).sqrt();
                let (plx, ply) = Self::planet_pos(t);
                let dp = ((plx - x).powi(2) + (ply - y).powi(2)).sqrt();
                if r < 0.26 || dp < 0.15 || r > 8.6 {
                    break;
                }
            }
        }
        self.pred = out;
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.launch();
        // let the probe get under way so the opening frame shows a live arc + forecast
        let idle = Input::default();
        for _ in 0..64 {
            if !self.alive {
                break;
            }
            self.step(1.0 / 60.0, &idle, 800.0, 700.0);
        }
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "launch_speed" => {
                self.launch_speed = value;
                self.launch();
            }
            "aim_offset" => {
                self.aim = value;
                self.launch();
            }
            "planet_mass" => {
                self.planet_mass = value;
                self.launch();
            }
            "time_warp" => self.time_warp = value,
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        if key == "relaunch" {
            self.launch();
        }
    }

    fn deriv(t: f64, x: f64, y: f64, vx: f64, vy: f64, pmass: f64) -> [f64; 4] {
        let r2 = x * x + y * y;
        let r = r2.sqrt();
        let rs = (r2 + 0.0025).max(1e-3);
        let mut ax = -MU_S * x / (rs * rs.sqrt());
        let mut ay = -MU_S * y / (rs * rs.sqrt());
        let (plx, ply) = Self::planet_pos(t);
        let dx = plx - x;
        let dy = ply - y;
        let d2 = dx * dx + dy * dy + 0.0004;
        let inv = MU_P0 * pmass / (d2 * d2.sqrt());
        ax += dx * inv;
        ay += dy * inv;
        let _ = r;
        [vx, vy, ax, ay]
    }

    fn rk4(&mut self, h: f64) {
        let t = self.flight_t;
        let k1 = Self::deriv(t, self.px, self.py, self.vx, self.vy, self.planet_mass);
        let k2 = Self::deriv(
            t + h * 0.5,
            self.px + h * 0.5 * k1[0],
            self.py + h * 0.5 * k1[1],
            self.vx + h * 0.5 * k1[2],
            self.vy + h * 0.5 * k1[3],
            self.planet_mass,
        );
        let k3 = Self::deriv(
            t + h * 0.5,
            self.px + h * 0.5 * k2[0],
            self.py + h * 0.5 * k2[1],
            self.vx + h * 0.5 * k2[2],
            self.vy + h * 0.5 * k2[3],
            self.planet_mass,
        );
        let k4 = Self::deriv(
            t + h,
            self.px + h * k3[0],
            self.py + h * k3[1],
            self.vx + h * k3[2],
            self.vy + h * k3[3],
            self.planet_mass,
        );
        self.px += h / 6.0 * (k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0]);
        self.py += h / 6.0 * (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1]);
        self.vx += h / 6.0 * (k1[2] + 2.0 * k2[2] + 2.0 * k3[2] + k4[2]);
        self.vy += h / 6.0 * (k1[3] + 2.0 * k2[3] + 2.0 * k3[3] + k4[3]);
        self.flight_t += h;
    }

    fn view(w: f64, h: f64) -> (f64, f64, f64) {
        let scale = (w / 14.4).min(h / 10.7);
        (scale, w * 0.5, h * 0.505)
    }
    fn screen(&self, x: f64, y: f64, w: f64, h: f64) -> (f64, f64) {
        let (scale, cx, cy) = Self::view(w, h);
        (cx + x * scale, cy - y * scale)
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        let (scale, cx, cy) = Self::view(w, h);
        if input.pressed {
            self.aiming = true;
        }
        if self.aiming && input.down {
            let wx = (input.x - cx) / scale;
            let wy = (cy - input.y) / scale;
            self.aim = wy.clamp(-4.4, 4.6);
            self.launch_speed = (wx - LAUNCH_X).clamp(0.55, 7.0);
            self.px = LAUNCH_X;
            self.py = self.aim;
            self.vx = self.launch_speed;
            self.vy = 0.0;
            self.alive = true;
            self.flight_t = 0.0;
            self.trail.clear();
            self.best_approach = 99.0;
            self.max_speed = self.launch_speed;
            self.last_speed = self.launch_speed;
            self.respawn = 0.0;
            self.flash = 0.0;
            self.scope_v = self.launch_speed;
            self.refresh_prediction();
        } else if self.aiming {
            self.launch();
        }
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        if input.pressed || self.aiming {
            self.interact(input, w, h);
        }
        if self.aiming {
            return;
        }
        if !self.alive {
            self.respawn -= dt;
            self.flash += dt;
            self.pred.clear();
            if self.respawn <= 0.0 {
                self.launch();
            }
            return;
        }
        let total = dt * self.time_warp * 0.58;
        let h = total / 4.0;
        for _ in 0..4 {
            self.rk4(h);
            let r = (self.px * self.px + self.py * self.py).sqrt();
            let (plx, ply) = Self::planet_pos(self.flight_t);
            let dp = ((plx - self.px).powi(2) + (ply - self.py).powi(2)).sqrt();
            self.best_approach = self.best_approach.min(dp);
            let speed = (self.vx * self.vx + self.vy * self.vy).sqrt();
            self.max_speed = self.max_speed.max(speed);
            self.last_speed = speed;
            if r < 0.25 {
                self.alive = false;
                self.respawn = 1.25;
                self.flash = 0.0;
                self.hit_pos = (self.px, self.py);
                break;
            }
            if dp < 0.145 {
                self.alive = false;
                self.respawn = 1.25;
                self.flash = 0.0;
                self.hit_pos = (self.px, self.py);
                break;
            }
            if r > 8.3 {
                self.alive = false;
                self.respawn = 1.15;
                self.flash = 0.0;
                self.hit_pos = (self.px, self.py);
                break;
            }
        }
        if self.alive {
            let p = (self.px, self.py);
            if self
                .trail
                .back()
                .map(|l| (l.0 - p.0).powi(2) + (l.1 - p.1).powi(2) > 0.0006)
                .unwrap_or(true)
            {
                self.trail.push_back(p);
                if self.trail.len() > 1200 {
                    self.trail.pop_front();
                }
            }
            self.scope_v = self.last_speed;
        }
        if !self.alive {
            self.pred.clear();
        } else {
            self.pred_age = self.pred_age.wrapping_add(1);
            if self.pred_age % 2 == 0 {
                self.refresh_prediction();
            }
        }
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, _input: &Input) {
        p.scene_bg(
            w,
            h,
            c(0x070A14),
            c(0x04060B),
            &[
                (
                    w * 0.5,
                    h * 0.50,
                    w.max(h) * 0.6,
                    w.max(h) * 0.6,
                    rgba(255.0, 160.0, 80.0, 0.075),
                ),
                (
                    w * 0.78,
                    h * 0.2,
                    w * 0.45,
                    w * 0.45,
                    rgba(80.0, 120.0, 250.0, 0.045),
                ),
            ],
            0.58,
        );
        star_field(p, w, h, 0x51D6A7, 310, c(0xE9EDFF), 0.8);

        let (scale, cx, cy) = Self::view(w, h);

        // sparse guide rings + outer degree ticks
        for &(r, a) in &[(1.35, 0.04), (2.7, 0.06), (4.5, 0.032), (6.2, 0.035)] {
            p.stroke_circle(cx, cy, r * scale, rgba(198.0, 210.0, 255.0, a), 1.0);
        }
        for k in 0..72 {
            let th = k as f64 / 72.0 * TAU + time * 0.02;
            let (s_, c_) = th.sin_cos();
            let r0 = 6.2 * scale;
            let r1 = r0 + if k % 6 == 0 { 8.0 } else { 4.0 };
            p.line(
                cx + c_ * r0,
                cy - s_ * r0,
                cx + c_ * r1,
                cy - s_ * r1,
                rgba(198.0, 210.0, 255.0, if k % 6 == 0 { 0.17 } else { 0.08 }),
                1.0,
            );
        }
        p.dashed_line(
            cx - 6.1 * scale,
            cy,
            cx + 6.1 * scale,
            cy,
            rgba(198.0, 210.0, 255.0, 0.07),
            1.0,
            2.0,
            8.0,
        );
        p.dashed_line(
            cx,
            cy - 6.1 * scale,
            cx,
            cy + 6.1 * scale,
            rgba(198.0, 210.0, 255.0, 0.07),
            1.0,
            2.0,
            8.0,
        );

        // planet orbit + wake arc
        let (plx, ply) = Self::planet_pos(self.flight_t);
        let (psx, psy) = self.screen(plx, ply, w, h);
        let prgb = Col::new(127.0 / 255.0, 212.0 / 255.0, 1.0, 1.0);
        p.stroke_circle(
            cx,
            cy,
            R_PLANET * scale,
            rgba(191.0, 217.0, 255.0, 0.18),
            1.1,
        );
        let ang_now = PHI0 + Self::omega_p() * self.flight_t;
        let mut wake = [(0.0f64, 0.0f64); 37];
        for (k, slot) in wake.iter_mut().enumerate() {
            let th = ang_now - 1.0 * (1.0 - k as f64 / 36.0);
            *slot = (
                cx + R_PLANET * th.cos() * scale,
                cy - R_PLANET * th.sin() * scale,
            );
        }
        p.polyline(&wake, prgb.with_a(0.14), 5.0);
        p.polyline(&wake, prgb.with_a(0.62), 1.7);

        // gravity well around planet
        let well_r = (0.95 * self.planet_mass.sqrt()).clamp(0.45, 1.55) * scale;
        p.glow(psx, psy, well_r * 1.25, prgb.with_a(0.17));
        for k in 0..4 {
            let rr = (0.25 + 0.19 * k as f64) * self.planet_mass.sqrt() * scale;
            p.dashed_circle(
                psx,
                psy,
                rr,
                prgb.with_a(0.24 - 0.04 * k as f64),
                1.0,
                2.0,
                5.0 + k as f64 * 1.5,
            );
        }

        // predicted future — pearl-white dotted ephemeris (cached forecast)
        if self.alive {
            let n = self.pred.len();
            for (i, &(x, y)) in self.pred.iter().enumerate() {
                let (sx, sy) = self.screen(x, y, w, h);
                if sx < -10.0 || sx > w + 10.0 || sy < -10.0 || sy > h + 10.0 {
                    continue;
                }
                let f = 1.0 - i as f64 / n.max(1) as f64;
                if i % 4 == 0 {
                    p.glow(sx, sy, 10.0, rgba(210.0, 235.0, 255.0, 0.25 * f));
                }
                p.fill_circle(
                    sx,
                    sy,
                    1.55 + 0.9 * f,
                    rgba(234.0, 243.0, 255.0, 0.22 + 0.66 * f),
                );
            }
            if n > 34 {
                let (lx, ly) = self.screen(self.pred[n / 3].0, self.pred[n / 3].1, w, h);
                p.text_tracked(
                    "PREDICTED PATH",
                    lx + 14.0,
                    ly - 10.0,
                    Face::Mono,
                    7.6,
                    rgba(226.0, 240.0, 255.0, 0.55),
                    "left",
                    1.5,
                );
            }
        }

        // launch marker
        let (lx, ly) = self.screen(LAUNCH_X, self.aim, w, h);
        p.stroke_circle(lx, ly, 8.0, ca(IVORY, 0.35), 1.0);
        p.stroke_circle(lx, ly, 2.0, ca(IVORY, 0.7), 1.0);
        p.arrow(
            lx + 14.0,
            ly,
            lx + 14.0 + self.launch_speed * 16.0,
            ly,
            ca(ORANGE, 0.6),
            1.4,
            6.0,
        );
        p.text_tracked(
            "LAUNCH",
            lx - 2.0,
            ly - 14.0,
            Face::Mono,
            7.8,
            ca(IVORY, 0.45),
            "center",
            1.3,
        );

        // star
        p.glow(
            cx,
            cy,
            150.0 * (1.0 + 0.04 * (time * 2.1).sin()),
            rgba(255.0, 170.0, 80.0, 0.42),
        );
        p.glow(cx, cy, 52.0, rgba(255.0, 225.0, 170.0, 0.62));
        p.orb(
            cx,
            cy,
            11.0,
            c(0xFFE9B0),
            c(0xFF9B3D),
            Some((rgba(255.0, 190.0, 100.0, 1.0), 0.5)),
        );
        p.text_tracked(
            "STAR  ·  μ 20",
            cx,
            cy + 31.0,
            Face::Mono,
            7.8,
            ca(IVORY, 0.4),
            "center",
            1.25,
        );

        // planet
        let pr = 8.2;
        p.orb(psx, psy, pr, c(0xB6ECFF), c(0x2E6FD8), Some((prgb, 0.5)));
        p.stroke_circle(psx, psy, pr + 5.0, prgb.with_a(0.25), 1.0);
        p.text_tracked(
            "PLANET",
            psx + pr + 12.0,
            psy - pr - 6.0,
            Face::Mono,
            7.8,
            prgb.with_a(0.8),
            "left",
            1.3,
        );

        // probe trail
        if self.trail.len() > 1 {
            self.scratch.clear();
            for &pt in &self.trail {
                self.scratch.push(self.screen(pt.0, pt.1, w, h));
            }
            p.fading_trail(
                &self.scratch,
                rgba(255.0, 200.0, 110.0, 1.0),
                7.0,
                0.16,
                true,
            );
            p.fading_trail(
                &self.scratch,
                rgba(255.0, 218.0, 150.0, 1.0),
                2.5,
                0.95,
                true,
            );
        }

        // probe + velocity vector
        if self.alive {
            let (sx, sy) = self.screen(self.px, self.py, w, h);
            let speed = (self.vx * self.vx + self.vy * self.vy).sqrt();
            p.glow(sx, sy, 34.0, rgba(170.0, 225.0, 255.0, 0.45));
            p.orb(
                sx,
                sy,
                5.2,
                c(0xFFFFFF),
                c(0x8EC5FF),
                Some((rgba(180.0, 228.0, 255.0, 1.0), 0.6)),
            );
            p.stroke_circle(sx, sy, 10.5, rgba(191.0, 230.0, 255.0, 0.42), 1.0);
            if speed > 0.01 {
                let vl = (speed * 12.0).clamp(18.0, 75.0);
                p.arrow(
                    sx,
                    sy,
                    sx + self.vx / speed * vl,
                    sy - self.vy / speed * vl,
                    rgba(191.0, 230.0, 255.0, 0.7),
                    1.4,
                    6.0,
                );
            }
            p.text_tracked(
                "PROBE",
                sx + 15.0,
                sy + 18.0,
                Face::Mono,
                7.8,
                ca(IVORY, 0.7),
                "left",
                1.3,
            );
        } else if self.flash < 0.9 {
            let (hx, hy) = self.screen(self.hit_pos.0, self.hit_pos.1, w, h);
            let f = (self.flash / 0.9).clamp(0.0, 1.0);
            for k in 0..3 {
                let rr = 8.0 + (f * 70.0) + k as f64 * 13.0;
                p.stroke_circle(
                    hx,
                    hy,
                    rr,
                    rgba(255.0, 180.0, 106.0, (1.0 - f) * (0.6 - 0.16 * k as f64)),
                    1.6 - 0.3 * k as f64,
                );
            }
            p.glow(
                hx,
                hy,
                70.0 * (1.0 - f) + 18.0,
                rgba(255.0, 170.0, 90.0, (1.0 - f) * 0.5),
            );
        }

        if w >= 600.0 {
            p.text_tracked(
                "PATCHED CONIC  ·  LIVE PREDICTION",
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
        let gain = self.last_speed - self.launch_speed;
        vec![
            Metric::new("Probe speed", fmt(self.last_speed, 2), "u/s"),
            Metric::new(
                "Speed gained",
                format!("{}{}", if gain >= 0.0 { "+" } else { "" }, fmt(gain, 2)),
                "u/s",
            ),
            Metric::new(
                "Closest approach",
                if self.best_approach > 50.0 {
                    "—".into()
                } else {
                    fmt(self.best_approach, 2)
                },
                "u",
            ),
            Metric::new("Flight time", fmt(self.flight_t, 2), "s"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v]
    }
}
