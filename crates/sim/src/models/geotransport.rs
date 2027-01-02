//! 19 · GEOTRANSPORT — stochastic river morphodynamics with momentum.
//!
//! Method basis (SIGGRAPH 2026 Honorable Mention):
//!   McDonald & Cordonnier, "Stochastic Geomorphological Transport",
//!   ACM TOG 45(4), Art. 78, July 2026, DOI 10.1145/3811336.
//!
//! The paper couples (i) stochastic point transport — water parcels routed as
//! Monte-Carlo samples rather than a deterministic flow accumulation — with
//! (ii) momentum conservation, so discharge carries inertia through bends and
//! splits into braided threads. Momentum is what lets channels migrate and
//! build meander belts, mid-channel bars and deltas instead of freezing into
//! steepest-descent rills. This CPU adaptation keeps that structure:
//!   · parcels erode/deposit according to a transport capacity that depends on
//!     speed and slope, with stochastic lateral kicks,
//!   · eroded material is carried as sediment load and dropped where momentum
//!     wanes (bars, point bars, the delta front),
//!   · uplift, rain discharge and hillslope talus relaxation keep relief alive,
//!   · R = height, G = discharge, B = fresh sediment feed the terrain shader.
use crate::models::Metric;
use crate::Input;
use mathnx_gfx::*;
use std::f64::consts::TAU;

const NX: usize = 128;
const NY: usize = 80;
const N: usize = NX * NY;
const NP: usize = 3000;

#[inline]
fn id(i: usize, j: usize) -> usize {
    j * NX + i
}

pub struct GeoTransport {
    rain: f64,
    erode: f64,
    inertia: f64,
    uplift: f64,
    // terrain & fields
    h: Vec<f64>,
    h_base: Vec<f64>,
    talus_delta: Vec<f64>,
    sort_delta: Vec<f64>, // scratch for talus transport
    dh: Vec<f64>,         // per-frame erosion/deposition accumulator
    sed: Vec<f64>,
    water: Vec<f64>,
    wcur: Vec<f64>,
    // parcel SoA
    px: Vec<f64>,
    py: Vec<f64>,
    vx: Vec<f64>,
    vy: Vec<f64>,
    load: Vec<f64>,
    alive: Vec<u8>,
    alive_count: usize,
    // diagnostics
    rng: Rng,
    seed: f64,
    time: f64,
    storm: f64,
    uplift_pulse: f64,
    export_total: f64,
    mean_elev: f64,
    relief: f64,
    mean_speed: f64,
    rgba: Vec<u8>,
    scope_v: [f64; 2],
}

impl GeoTransport {
    pub fn new() -> Self {
        let mut g = GeoTransport {
            rain: 0.62,
            erode: 0.55,
            inertia: 0.62,
            uplift: 0.35,
            h: vec![0.0; N],
            h_base: vec![0.0; N],
            talus_delta: vec![0.0; N],
            sort_delta: vec![0.0; N],
            dh: vec![0.0; N],
            sed: vec![0.0; N],
            water: vec![0.0; N],
            wcur: vec![0.0; N],
            px: vec![0.0; NP],
            py: vec![0.0; NP],
            vx: vec![0.0; NP],
            vy: vec![0.0; NP],
            load: vec![0.0; NP],
            alive: vec![0; NP],
            alive_count: 0,
            rng: Rng::new(0x6E0A2026),
            seed: 0.0,
            time: 0.0,
            storm: 0.0,
            uplift_pulse: 0.0,
            export_total: 0.0,
            mean_elev: 0.0,
            relief: 0.0,
            mean_speed: 0.0,
            rgba: vec![0u8; N * 4],
            scope_v: [0.0, 0.0],
        };
        g.reset(800.0, 600.0);
        g
    }

    fn build_terrain(&mut self) {
        let ph = self.seed * 1.618 + 0.4;
        for j in 0..NY {
            let y = (j as f64 + 0.5) / NY as f64;
            // Sinuous trunk valley carved into the uplifted plateau.
            let xc = 0.50 + 0.15 * (y * 5.2 + ph).sin() + 0.055 * (y * 12.4 + ph * 0.7).sin();
            let valley_w = 0.070 + 0.030 * y;
            for i in 0..NX {
                let x = (i as f64 + 0.5) / NX as f64;
                // regional slope: high plateau at the top, basin at the bottom
                let mut h = 0.050 + 0.46 * y.powf(1.05);
                let top_band = smooth(0.40, 0.96, y);
                let ridge = 0.5
                    + 0.28 * (x * 9.0 + ph + 1.3 * (y * 5.0).sin()).sin()
                    + 0.16 * (x * 21.0 - ph * 1.7 + y * 7.0).cos();
                h += 0.31 * top_band * ridge.max(0.0);
                // fractal ridges across the catchment so channels braid
                h += 0.040 * (x * 17.0 + 2.0 * (y * 9.0 + ph).sin()).sin()
                    + 0.028 * (y * 23.0 - 1.5 * (x * 11.0 + ph).cos()).sin()
                    + 0.020 * ((x + y) * 31.0 + ph * 2.3).sin()
                    + 0.018 * (x * 43.0 - y * 29.0 + ph).sin();
                // hillslope envelope keeps the noise from swamping the lowlands
                let rough = smooth(0.20, 0.75, y);
                h = 0.055 + (h - 0.055) * (0.80 + 0.20 * rough);
                // trunk valley carve
                let d = (x - xc) / valley_w;
                let carve = (-d * d).exp() * (0.30 + 0.70 * smooth(0.05, 0.25, y));
                h -= 0.080 * carve;
                // shallow coastal basin
                h -= 0.020 * (1.0 - smooth(0.0, 0.12, y));
                let idx = id(i, j);
                self.h[idx] = h.clamp(0.020, 0.92);
                self.h_base[idx] = self.h[idx];
                self.sed[idx] = 0.0;
            }
        }
        self.water.fill(0.0);
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.seed += 1.0;
        self.rng = Rng::new(0x6E0A2026u64 ^ (self.seed as u64).wrapping_mul(0x9E3779B1));
        self.time = 0.0;
        self.storm = 0.0;
        self.uplift_pulse = 0.0;
        self.export_total = 0.0;
        self.alive_count = 0;
        for k in 0..NP {
            self.alive[k] = 0;
            self.px[k] = 0.5;
            self.py[k] = -1.0;
            self.vx[k] = 0.0;
            self.vy[k] = 0.0;
            self.load[k] = 0.0;
        }
        self.build_terrain();
        let idle = Input::default();
        // Let the river incision establish itself before the scene opens.
        for _ in 0..110 {
            self.simulate(1.0 / 60.0, &idle, 800.0, 600.0, true);
        }
        self.time = 0.0;
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "rain" => self.rain = value.clamp(0.08, 1.0),
            "erode" => self.erode = value.clamp(0.10, 1.0),
            "inertia" => self.inertia = value.clamp(0.0, 1.0),
            "uplift" => self.uplift = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "monsoon" => {
                self.storm = 1.0;
            }
            "uplift" => {
                self.uplift_pulse = 1.0;
            }
            "reset" => self.reset(800.0, 600.0),
            _ => {}
        }
    }

    fn spawn(&mut self, k: usize) {
        // Monte-Carlo entry: most discharge enters the upland catchment,
        // with the remainder scattered along the divide.
        let u = self.rng.f() + self.rng.f() + self.rng.f() - 1.5;
        let x = if self.rng.f() < 0.88 {
            (0.50 + 0.17 * u).clamp(0.04, 0.96)
        } else {
            0.04 + 0.92 * self.rng.f()
        };
        self.px[k] = x;
        self.py[k] = 0.945 + 0.02 * self.rng.f();
        self.vx[k] = 0.12 * (self.rng.f() - 0.5);
        self.vy[k] = -0.15;
        self.load[k] = 0.0;
        self.alive[k] = 1;
    }

    fn kill(&mut self, k: usize) {
        self.alive[k] = 0;
        self.py[k] = -1.0;
    }

    fn target_active(&self) -> usize {
        let boost = 1.0 + 1.6 * self.storm;
        let frac = (0.16 + 0.80 * self.rain).min(1.0);
        ((NP as f64 * frac * boost.min(1.7)) as usize).min(NP)
    }

    fn simulate(&mut self, dt_frame: f64, input: &Input, w: f64, h: f64, warm: bool) {
        let dt = dt_frame.clamp(0.0, 0.0334).max(1e-4);
        self.time += dt;
        self.storm *= (-0.55 * dt).exp();
        if self.storm < 0.002 {
            self.storm = 0.0;
        }
        self.uplift_pulse *= (-0.8 * dt).exp();
        let rain_eff = (self.rain + 0.85 * self.storm).clamp(0.0, 1.9);

        // ── 1 · Spawn / park parcels to match the discharge ──────────────
        let target = self.target_active();
        if !warm {
            let mut budget = 10 + (target / 240).max(4);
            if self.alive_count < target {
                for _ in 0..budget {
                    if self.alive_count >= target {
                        break;
                    }
                    let start = self.rng.usize(NP);
                    let mut found = None;
                    for off in 0..NP {
                        let k = (start + off) % NP;
                        if self.alive[k] == 0 {
                            found = Some(k);
                            break;
                        }
                    }
                    if let Some(k) = found {
                        self.spawn(k);
                        self.alive_count += 1;
                    } else {
                        break;
                    }
                }
            } else if self.alive_count > target {
                budget = (self.alive_count - target).min(40);
                let start = self.rng.usize(NP);
                let mut removed = 0;
                for off in 0..NP {
                    if removed >= budget {
                        break;
                    }
                    let k = (start + off) % NP;
                    if self.alive[k] != 0 {
                        self.kill(k);
                        self.alive_count -= 1;
                        removed += 1;
                    }
                }
            }
        } else {
            while self.alive_count < target {
                let k = self.alive_count;
                self.spawn(k);
                self.alive_count += 1;
            }
        }
        self.wcur.fill(0.0);
        self.dh.fill(0.0);

        // ── 2 · Uplift keeps the plateau from eroding to a peneplain ─────
        let uplift_rate = 0.012 * self.uplift + 0.085 * self.uplift_pulse;
        if uplift_rate > 1e-5 {
            for j in 0..NY {
                let y = (j as f64 + 0.5) / NY as f64;
                let band = smooth(0.58, 0.96, y);
                if band <= 0.0 {
                    continue;
                }
                let warp = 0.55 + 0.45 * (y * 7.0 + self.seed).sin();
                let inc = uplift_rate * dt * band * warp;
                for i in 0..NX {
                    let idx = id(i, j);
                    self.h[idx] = (self.h[idx] + inc).min(0.92);
                }
            }
        }

        // ── 3 · Stochastic point transport with momentum ─────────────────
        let drag = 0.32 + (1.0 - self.inertia) * 2.9;
        let grav = 1.85;
        let erode_k = self.erode * (0.55 + 0.45 * rain_eff);
        let kick = 0.55 + 0.65 * self.inertia;
        let mut mean_speed_acc = 0.0;
        let mut live = 0usize;
        let mut exited: Vec<usize> = Vec::with_capacity(64);
        for k in 0..NP {
            if self.alive[k] == 0 {
                continue;
            }
            let mut x = self.px[k];
            let mut y = self.py[k];
            let mut vx = self.vx[k];
            let mut vy = self.vy[k];
            let mut load = self.load[k];
            let mut dead = false;
            for _sub in 0..2 {
                let sub = dt * 0.5;
                // terrain gradient at the parcel
                let gx_n = x * NX as f64 - 0.5;
                let gy_n = y * NY as f64 - 0.5;
                let hc = sample(&self.h, gx_n, gy_n);
                let hx_p = sample(&self.h, gx_n + 1.0, gy_n);
                let hx_m = sample(&self.h, gx_n - 1.0, gy_n);
                let hy_p = sample(&self.h, gx_n, gy_n + 1.0);
                let hy_m = sample(&self.h, gx_n, gy_n - 1.0);
                let slope_x = (hx_p - hx_m) * 0.5 * NX as f64;
                let slope_y = (hy_p - hy_m) * 0.5 * NY as f64;
                let slope = (slope_x * slope_x + slope_y * slope_y).sqrt();
                // pressure from local water depth gently spreads flow sideways
                let depth = sample(&self.water, gx_n, gy_n) * 0.018;
                let ax = -grav * (slope_x + (hx_p - hx_m) * depth * 2.0) * 2.1;
                let ay = -grav * (slope_y + (hy_p - hy_m) * depth * 2.0) * 2.1;
                // stochastic routing: Monte-Carlo lateral kicks on rough ground
                let rough = smooth(0.03, 0.16, slope);
                let ang = self.rng.f() * TAU;
                let kmag = kick * (0.12 + 0.55 * rough) * 0.36;
                vx += (ax + ang.cos() * kmag) * sub;
                vy += (ay + ang.sin() * kmag) * sub;
                let dmp = (-drag * sub).exp();
                vx *= dmp;
                vy *= dmp;
                // speed limit for stability at steep escarpments
                let sp = (vx * vx + vy * vy).sqrt();
                if sp > 5.5 {
                    let s = 5.5 / sp;
                    vx *= s;
                    vy *= s;
                }
                // pointer storm: drag the mouse to inject momentum + discharge
                if !warm && input.down {
                    if let Some((mx, my, inside)) = Self::to_sim(input.x, input.y, w, h) {
                        if inside {
                            let ddx = x - mx;
                            let ddy = y - my;
                            let d2 = ddx * ddx + ddy * ddy;
                            if d2 < 0.018 {
                                let fall = 1.0 - d2 / 0.018;
                                vx += (input.dx / w * 7.0 - ddy * 5.0) * fall;
                                vy += (-input.dy / h * 7.0 + ddx * 5.0) * fall;
                            }
                        }
                    }
                }
                x += vx * sub;
                y += vy * sub;
                // walls
                if x < 0.015 {
                    x = 0.015;
                    if vx < 0.0 {
                        vx *= -0.25;
                    }
                }
                if x > 0.985 {
                    x = 0.985;
                    if vx > 0.0 {
                        vx *= -0.25;
                    }
                }
                // ── entrainment / deposition (transport-limited) ─────────
                let speed = (vx * vx + vy * vy).sqrt();
                let capacity = erode_k * (0.16 + 0.95 * speed) * (0.30 + 2.0 * slope.min(1.2));
                if load < capacity {
                    // Rates are integrated over thousands of parcels, so each
                    // parcel moves only a tiny slice of bedrock per substep.
                    let want = (capacity - load) * 0.085 * sub;
                    let avail = (hc - 0.020).max(0.0);
                    let amt = want.min(avail * 0.55).min(0.008);
                    if amt > 0.0 {
                        self.splat_h(gx_n, gy_n, -amt, false);
                        load += amt;
                    }
                } else {
                    let over = (load - capacity).max(0.0);
                    let amt = (over * 0.11 * sub + 0.010 * load * sub).min(load);
                    if amt > 0.0 {
                        self.splat_h(gx_n, gy_n, amt, true);
                        load -= amt;
                    }
                }
                // delta front: velocity collapses near the base level and a
                // share of the load is dropped regardless of capacity
                if y < 0.115 {
                    let drop = load
                        * (1.0 - smooth(0.0, 0.115, y)).min(0.55)
                        * (0.055 * sub + 0.018 * self.inertia * sub)
                        * 6.0;
                    if drop > 0.0 {
                        self.splat_h(gx_n, gy_n, drop.min(load), true);
                        load -= drop.min(load);
                    }
                }
                // discharge visualisation: deposit this visit into the water map
                // Weight discharge by momentum: fast converging threads glow,
                // slow headwater sheet-flow stays dark.
                self.splat_water(gx_n, gy_n, 0.04 + speed.powf(1.5) * 0.34);
                mean_speed_acc += speed;
                live += 1;
                if y < 0.018 {
                    // river mouth: remainder of the load reaches the basin/sea
                    let gx = (x * NX as f64 - 0.5).clamp(0.0, (NX - 1) as f64);
                    let gy = 0.5;
                    self.splat_h(gx, gy, load * 0.22, true);
                    self.export_total += load * 0.78;
                    dead = true;
                    break;
                }
                if y > 0.99 {
                    y = 0.99;
                    vy = -vy.abs() * 0.2;
                }
            }
            if dead {
                exited.push(k);
            } else {
                self.px[k] = x;
                self.py[k] = y;
                self.vx[k] = vx;
                self.vy[k] = vy;
                self.load[k] = load.min(1.05);
            }
        }
        for k in exited {
            self.kill(k);
            self.alive_count = self.alive_count.saturating_sub(1);
        }
        self.mean_speed = if live > 0 {
            mean_speed_acc / live as f64
        } else {
            0.0
        };

        // ── 4 · Commit bounded bed change, then relax + fill depressions ──
        let max_dh = 0.00065;
        for idx in 0..N {
            let d = self.dh[idx];
            if d != 0.0 {
                let dc = d.clamp(-max_dh, max_dh);
                self.h[idx] = (self.h[idx] + dc).clamp(0.020, 0.92);
            }
        }
        self.talus();
        self.fill_depressions();

        // ── 5 · Fields: decay old water, blend new discharge, fade sediment
        let decay = 0.78;
        let gain = 0.30;
        for idx in 0..N {
            self.water[idx] = self.water[idx] * decay + self.wcur[idx] * gain;
            self.sed[idx] *= 0.992;
        }
        // ── 6 · Diagnostics ──────────────────────────────────────────────
        let mut sum = 0.0;
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for &v in &self.h {
            sum += v;
            lo = lo.min(v);
            hi = hi.max(v);
        }
        self.mean_elev = sum / N as f64;
        self.relief = hi - lo;
        self.scope_v = [self.mean_elev, self.relief];
    }

    #[inline]
    fn splat_h(&mut self, gx: f64, gy: f64, delta: f64, sediment: bool) {
        let i0 = gx.floor() as i32;
        let j0 = gy.floor() as i32;
        let fx = gx - i0 as f64;
        let fy = gy - j0 as f64;
        for dj in 0..2 {
            let j = j0 + dj;
            if j < 0 || j >= NY as i32 {
                continue;
            }
            let wy = if dj == 0 { 1.0 - fy } else { fy };
            for di in 0..2 {
                let i = i0 + di;
                if i < 0 || i >= NX as i32 {
                    continue;
                }
                let w = wy * if di == 0 { 1.0 - fx } else { fx };
                let idx = id(i as usize, j as usize);
                let d = delta * w;
                self.dh[idx] += d;
                if sediment {
                    self.sed[idx] = (self.sed[idx] + d * 6.0).min(2.2);
                }
            }
        }
    }

    #[inline]
    fn splat_water(&mut self, gx: f64, gy: f64, amount: f64) {
        // Bilinear core with a little four-neighbour bleed so single
        // threads read as a continuous river rather than dotted pixels.
        let i0 = gx.floor() as i32;
        let j0 = gy.floor() as i32;
        let fx = gx - i0 as f64;
        let fy = gy - j0 as f64;
        for dj in 0..2i32 {
            let j = j0 + dj;
            if j < 0 || j >= NY as i32 {
                continue;
            }
            let wy = if dj == 0 { 1.0 - fy } else { fy };
            for di in 0..2i32 {
                let i = i0 + di;
                if i < 0 || i >= NX as i32 {
                    continue;
                }
                let wx = if di == 0 { 1.0 - fx } else { fx };
                let w = wx * wy * amount;
                let idx = id(i as usize, j as usize);
                self.wcur[idx] += w * 0.70;
                // four-neighbour bleed (edges safely clamped)
                let bleed = w * 0.075;
                let l = if i > 0 { idx - 1 } else { idx };
                let r = if (i as usize) + 1 < NX { idx + 1 } else { idx };
                let d = if j > 0 { idx - NX } else { idx };
                let u = if (j as usize) + 1 < NY { idx + NX } else { idx };
                self.wcur[l] += bleed;
                self.wcur[r] += bleed;
                self.wcur[d] += bleed;
                self.wcur[u] += bleed;
            }
        }
    }

    /// Priority-flood style depression filling: ensures every cell has a
    /// downhill neighbour toward the basin so discharge never pools forever
    /// in endorheic pits (which would read as lakes instead of rivers).
    fn fill_depressions(&mut self) {
        let eps = 0.0007;
        for j in 1..NY {
            for i in 0..NX {
                let k = id(i, j);
                let mut spill = self.h[id(i, j - 1)];
                if i > 0 {
                    spill = spill.min(self.h[k - 1]);
                }
                if i + 1 < NX {
                    spill = spill.min(self.h[k + 1]);
                }
                let target = spill + eps;
                if self.h[k] < target {
                    self.h[k] = target;
                }
            }
            for i in (0..NX).rev() {
                let k = id(i, j);
                let mut spill = self.h[id(i, j - 1)];
                if i > 0 {
                    spill = spill.min(self.h[k - 1]);
                }
                if i + 1 < NX {
                    spill = spill.min(self.h[k + 1]);
                }
                let target = spill + eps;
                if self.h[k] < target {
                    self.h[k] = target.min(0.92);
                }
            }
        }
    }

    fn talus(&mut self) {
        let talus_angle = 0.070;
        let rate = 0.0045;
        self.talus_delta.fill(0.0);
        for j in 1..NY - 1 {
            for i in 1..NX - 1 {
                let k = id(i, j);
                let hc = self.h[k];
                let neighbors = [k - 1, k + 1, k - NX, k + NX];
                for &n in &neighbors {
                    let d = hc - self.h[n];
                    if d > talus_angle {
                        let move_amt = (d - talus_angle) * rate;
                        self.sort_delta[k] -= move_amt;
                        self.sort_delta[n] += move_amt;
                    }
                }
            }
        }
        for k in 0..N {
            self.h[k] = (self.h[k] + self.sort_delta[k]).clamp(0.020, 0.92);
        }
        let _ = &self.talus_delta;
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        if dt > 1e-5 {
            self.simulate(dt, input, w, h, false);
        }
    }

    fn pack_rgba(&mut self) {
        for row in 0..NY {
            let j = NY - 1 - row;
            for i in 0..NX {
                let k = id(i, j);
                // Sequential data row `row` with j = NY-1-row puts high terrain at v=0 (top).
                let p = (row * NX + i) * 4;
                let water = self.water[k].clamp(0.0, 1.0);
                let sed = (self.sed[k] * 0.72).clamp(0.0, 1.0);
                self.rgba[p] = (self.h[k].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                self.rgba[p + 1] = (water * 255.0 + 0.5) as u8;
                self.rgba[p + 2] = (sed * 255.0 + 0.5) as u8;
                self.rgba[p + 3] = 255;
            }
        }
    }

    fn tank_rect(w: f64, h: f64) -> (f64, f64, f64, f64) {
        let aspect = NX as f64 / NY as f64;
        let margin_x = if w < 640.0 { 40.0 } else { 96.0 };
        let tw = (w - margin_x * 2.0).min((h * 0.72) * aspect).max(250.0);
        let th = tw / aspect;
        let tx = (w - tw) * 0.5;
        let ty = (h - th) * 0.5 + 10.0;
        (tx, ty, tw, th)
    }

    fn to_sim(mx: f64, my: f64, w: f64, h: f64) -> Option<(f64, f64, bool)> {
        if !mx.is_finite() || !my.is_finite() {
            return None;
        }
        let (tx, ty, tw, th) = Self::tank_rect(w, h);
        let x = (mx - tx) / tw;
        let y = 1.0 - (my - ty) / th;
        Some((x, y, x > 0.0 && x < 1.0 && y > 0.0 && y < 1.0))
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, input: &Input) {
        p.scene_bg(
            w,
            h,
            c(0x07100E),
            c(0x030706),
            &[
                (
                    w * 0.32,
                    h * 0.34,
                    w * 0.56,
                    w * 0.56,
                    rgba(70.0, 190.0, 140.0, 0.055),
                ),
                (
                    w * 0.74,
                    h * 0.74,
                    w * 0.50,
                    w * 0.50,
                    rgba(80.0, 140.0, 255.0, 0.075),
                ),
            ],
            0.58,
        );
        dot_grid(
            p,
            16.0,
            16.0,
            w - 32.0,
            h - 32.0,
            28.0,
            ca(IVORY, 0.03),
            1.0,
        );
        let (tx, ty, tw, th) = Self::tank_rect(w, h);

        p.fill_rrect(
            tx - 18.0,
            ty - 12.0,
            tw + 36.0,
            th + 52.0,
            24.0,
            c(0x050A09),
        );
        p.fill_rrect_grad(
            tx - 10.0,
            ty - 10.0,
            tw + 20.0,
            th + 20.0,
            18.0,
            c(0x15201C),
            c(0x0A100E),
        );
        self.pack_rgba();
        p.field_rgba(
            tx,
            ty,
            tw,
            th,
            12.0,
            FIELD_TERRAIN,
            [22.0, 0.0, 0.0, 0.0],
            &self.rgba,
            NX as u32,
            NY as u32,
        );
        p.stroke_rrect(
            tx - 10.0,
            ty - 10.0,
            tw + 20.0,
            th + 20.0,
            18.0,
            rgba(210.0, 235.0, 220.0, 0.13),
            1.4,
        );
        p.stroke_rrect(tx, ty, tw, th, 12.0, rgba(215.0, 240.0, 225.0, 0.25), 1.2);
        for (cx, cy, dx, dy) in [
            (tx - 10.0, ty - 10.0, 1.0, 1.0),
            (tx + tw + 10.0, ty - 10.0, -1.0, 1.0),
            (tx - 10.0, ty + th + 10.0, 1.0, -1.0),
            (tx + tw + 10.0, ty + th + 10.0, -1.0, -1.0),
        ] {
            p.line(
                cx + dx * 24.0,
                cy,
                cx,
                cy,
                rgba(170.0, 240.0, 210.0, 0.45),
                2.0,
            );
            p.line(
                cx,
                cy,
                cx,
                cy + dy * 24.0,
                rgba(170.0, 240.0, 210.0, 0.45),
                2.0,
            );
        }

        // flow direction and basin marker
        let nx = tx + tw - 46.0;
        let ny = ty + 46.0;
        p.fill_circle(nx, ny, 17.0, rgba(5.0, 12.0, 10.0, 0.55));
        p.stroke_circle(nx, ny, 17.0, rgba(220.0, 245.0, 230.0, 0.28), 1.0);
        p.line(
            nx,
            ny - 9.0,
            nx,
            ny + 8.0,
            rgba(240.0, 255.0, 245.0, 0.85),
            1.6,
        );
        p.line(
            nx,
            ny + 9.0,
            nx - 4.0,
            ny + 3.0,
            rgba(240.0, 255.0, 245.0, 0.85),
            1.6,
        );
        p.line(
            nx,
            ny + 9.0,
            nx + 4.0,
            ny + 3.0,
            rgba(240.0, 255.0, 245.0, 0.85),
            1.6,
        );
        p.text(
            "N",
            nx + 13.0,
            ny - 12.0,
            Face::Mono,
            7.4,
            rgba(230.0, 250.0, 238.0, 0.55),
            "left",
        );
        p.text(
            "UPLAND",
            tx + 14.0,
            ty + 22.0,
            Face::Mono,
            7.2,
            rgba(238.0, 246.0, 238.0, 0.5),
            "left",
        );

        // pointer storm ring
        if let Some((mx, my, inside)) = Self::to_sim(input.x, input.y, w, h) {
            if input.inside && inside {
                let pulse = 0.5 + 0.5 * (time * 5.0).sin();
                p.glow(input.x, input.y, 34.0, rgba(120.0, 220.0, 255.0, 0.14));
                p.stroke_circle(
                    input.x,
                    input.y,
                    18.0 + 3.0 * pulse,
                    rgba(205.0, 242.0, 255.0, 0.6),
                    1.3,
                );
                let _ = (mx, my);
            }
        }

        // header / footer typography
        let narrow = w < 600.0;
        p.text_tracked(
            if narrow {
                "GEOTRANSPORT · STOCHASTIC RIVERS"
            } else {
                "STOCHASTIC GEOMORPHOLOGICAL TRANSPORT  ·  MOMENTUM-CONSERVING BRAIDED RIVERS"
            },
            tx - 10.0,
            ty - 34.0,
            Face::Mono,
            if narrow { 7.2 } else { 8.2 },
            rgba(214.0, 240.0, 226.0, 0.56),
            "left",
            if narrow { 1.2 } else { 1.6 },
        );
        let storm_on = if self.storm > 0.05 {
            format!("MONSOON {:.0}%", self.storm * 100.0)
        } else if self.uplift_pulse > 0.05 {
            format!("UPLIFT {:.0}%", self.uplift_pulse * 100.0)
        } else {
            format!("{} PARCELS", self.alive_count)
        };
        p.text(
            &storm_on,
            tx + tw + 10.0,
            ty - 34.0,
            Face::MonoMed,
            if narrow { 7.8 } else { 9.0 },
            rgba(255.0, 214.0, 150.0, 0.86),
            "right",
        );

        // legend under the map
        let by = ty + th + 34.0;
        let items = [
            (c(0x6B5B45), "BEDROCK / UPLIFT"),
            (c(0x2F9BD0), "DISCHARGE"),
            (c(0xC79A52), "FRESH SEDIMENT"),
            (c(0xE6E2D6), "SNOWLINE PEAKS"),
        ];
        let mut x = tx + 2.0;
        for (col, label) in items {
            p.fill_rrect(x, by - 11.0, 12.0, 12.0, 4.0, col);
            let tw_lbl = p.measure_tracked(label, Face::Mono, 7.2, 1.1);
            p.text_tracked(
                label,
                x + 17.0,
                by,
                Face::Mono,
                7.2,
                ca(IVORY, 0.44),
                "left",
                1.1,
            );
            x += 17.0 + tw_lbl + if narrow { 10.0 } else { 20.0 };
            if x > tx + tw - 50.0 {
                break;
            }
        }
        p.text_tracked(
            "MCDONALD & CORDONNIER  ·  SIGGRAPH 2026 HONORABLE MENTION  ·  TOG 45(4) ART. 78",
            tx,
            h - 34.0,
            Face::Mono,
            if narrow { 6.6 } else { 7.6 },
            rgba(190.0, 225.0, 210.0, 0.32),
            "left",
            1.2,
        );
        p.text(
            &format!(
                "EXP {:.0}  ·  |v| {:.2}",
                self.export_total * 100.0,
                self.mean_speed
            ),
            tx + tw,
            h - 34.0,
            Face::Mono,
            8.0,
            rgba(206.0, 232.0, 222.0, 0.46),
            "right",
        );
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Discharge", format!("{}", self.alive_count), "parcels"),
            Metric::new(
                "Mean elevation",
                format!("{:.3}", self.mean_elev),
                "normalised",
            ),
            Metric::new("Relief", format!("{:.3}", self.relief), "max − min"),
            Metric::new(
                "Sediment export",
                format!("{:.1}", self.export_total * 100.0),
                "load × 10²",
            ),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v[0], self.scope_v[1]]
    }
}

#[inline]
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn sample(data: &[f64], x: f64, y: f64) -> f64 {
    let x = x.clamp(0.0, (NX - 1) as f64);
    let y = y.clamp(0.0, (NY - 1) as f64);
    let i0 = x.floor() as usize;
    let j0 = y.floor() as usize;
    let i1 = (i0 + 1).min(NX - 1);
    let j1 = (j0 + 1).min(NY - 1);
    let fx = x - i0 as f64;
    let fy = y - j0 as f64;
    let a = data[j0 * NX + i0] * (1.0 - fx) + data[j0 * NX + i1] * fx;
    let b = data[j1 * NX + i0] * (1.0 - fx) + data[j1 * NX + i1] * fx;
    a * (1.0 - fy) + b * fy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geotransport_erodes_and_builds_bounded_terrain() {
        let mut g = GeoTransport::new();
        let idle = Input::default();
        assert!(g.alive_count > 100);
        let h0 = g.mean_elev;
        g.action("monsoon");
        g.action("uplift");
        for _ in 0..240 {
            g.step(1.0 / 60.0, &idle, 800.0, 600.0);
            assert!(g.h.iter().all(|v| v.is_finite() && *v >= 0.0 && *v <= 1.0));
            assert!(g.px.iter().all(|v| v.is_finite()) && g.py.iter().all(|v| v.is_finite()));
            assert!(g.alive_count <= NP && g.alive_count > 0);
        }
        assert!(g.export_total > 0.0, "no sediment reached the basin");
        assert!((g.mean_elev - h0).abs() < 0.5, "elevation ran away");
        assert!(
            g.relief > 0.15,
            "terrain flattened unexpectedly: {}",
            g.relief
        );
        g.pack_rgba();
        assert_eq!(g.rgba.len(), N * 4);
        g.set_param("rain", 0.1, 800.0, 600.0);
        g.set_param("erode", 1.0, 800.0, 600.0);
        g.set_param("inertia", 0.0, 800.0, 600.0);
        g.set_param("uplift", 1.0, 800.0, 600.0);
        for _ in 0..120 {
            g.step(1.0 / 60.0, &idle, 800.0, 600.0);
        }
        assert!(g.scope_values().len() == 2);
    }
}
