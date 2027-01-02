//! 15–16 · EMERGENT SYSTEMS
//!  · Ising Ferromagnet — checkerboard Metropolis on a 128×128 lattice
//!  · Reaction–Diffusion — Gray–Scott 9-point stencil on a 160×100 dish
//! Both simulations live in single-channel R8 textures that the GPU palettes
//! in real time (FIELD_ISING / FIELD_RD).
use crate::models::Metric;
use crate::Input;
use mathnx_gfx::*;

// ═══════════════════════════════════════════════════════════════════════
//  15 · ISING FERROMAGNET
// ═══════════════════════════════════════════════════════════════════════

const L: usize = 128;
const LN: usize = L * L;

pub struct Ising {
    temperature: f64,
    field: f64,
    coupling: f64,
    rate: f64,
    spins: Vec<i8>,
    tex: Vec<u8>,
    rng: Rng,
    sweep_acc: f64,
    sweeps: u64,
    mag: f64,    // total magnetization Σ sᵢ
    energy: f64, // total energy −J Σ sᵢsⱼ − h Σ sᵢ
    m_avg: f64,
    m2_avg: f64,
    last_flip_frac: f64,
    scope_v: [f64; 2],
}

impl Ising {
    pub fn new() -> Self {
        let mut m = Ising {
            temperature: 2.18,
            field: 0.000,
            coupling: 1.0,
            rate: 2.0,
            spins: vec![1i8; LN],
            tex: vec![0u8; LN],
            rng: Rng::new(0x1511A6C0),
            sweep_acc: 0.0,
            sweeps: 0,
            mag: 0.0,
            energy: 0.0,
            m_avg: 0.0,
            m2_avg: 1.0,
            last_flip_frac: 0.0,
            scope_v: [0.0, 0.0],
        };
        m.reset(800.0, 700.0);
        m
    }

    fn randomize(&mut self) {
        for s in &mut self.spins {
            *s = if self.rng.next() & 1 == 0 { -1 } else { 1 };
        }
        self.recompute();
    }

    fn recompute(&mut self) {
        let mut m = 0.0;
        let j = self.coupling;
        let h = self.field;
        let mut e = 0.0;
        for y in 0..L {
            let up = ((y + L - 1) % L) * L;
            let dn = ((y + 1) % L) * L;
            let row = y * L;
            for x in 0..L {
                let lf = (x + L - 1) % L;
                let rt = (x + 1) % L;
                let s = self.spins[row + x] as f64;
                m += s;
                let sum = self.spins[row + lf] as f64
                    + self.spins[row + rt] as f64
                    + self.spins[up + x] as f64
                    + self.spins[dn + x] as f64;
                e += -0.5 * j * s * sum - h * s;
            }
        }
        self.mag = m;
        self.energy = e;
        self.m_avg = m / LN as f64;
        self.m2_avg = self.m_avg * self.m_avg;
        self.scope_v = [self.m_avg, e / LN as f64];
    }

    fn sweep(&mut self) {
        let t = self.temperature.max(1e-3);
        let j = self.coupling;
        let h = self.field;
        // ΔE = 2 s (J Σneigh + h): only 2 × 9 distinct moves per sweep.
        let mut accept = [[0.0_f64; 9]; 2];
        for (si, s) in [-1.0_f64, 1.0_f64].iter().enumerate() {
            for k in 0..9 {
                let sum = k as i32 - 4;
                let de = 2.0 * s * (j * sum as f64 + h);
                accept[si][k] = if de <= 0.0 { 1.0 } else { (-de / t).exp() };
            }
        }
        let mut flips = 0usize;
        let mut dm = 0.0;
        let mut de_sum = 0.0;
        let tbl = [&accept[0], &accept[1]];
        let spins = &mut self.spins;
        let rng = &mut self.rng;
        for parity in 0..2usize {
            for y in 0..L {
                let up = ((y + L - 1) % L) * L;
                let dn = ((y + 1) % L) * L;
                let row = y * L;
                let mut x = (parity ^ (y & 1)) & 1;
                while x < L {
                    let lf = if x == 0 { L - 1 } else { x - 1 };
                    let rt = if x + 1 == L { 0 } else { x + 1 };
                    let i = row + x;
                    let s = spins[i];
                    let sum = spins[row + lf] as i32
                        + spins[row + rt] as i32
                        + spins[up + x] as i32
                        + spins[dn + x] as i32;
                    let k = (sum + 4).clamp(0, 8) as usize;
                    let p = tbl[if s > 0 { 1 } else { 0 }][k];
                    if rng.f() < p {
                        spins[i] = -s;
                        let sf = s as f64;
                        flips += 1;
                        dm += -2.0 * sf;
                        de_sum += 2.0 * sf * (j * sum as f64 + h);
                    }
                    x += 2;
                }
            }
        }
        self.mag += dm;
        self.energy += de_sum;
        self.sweeps += 1;
        self.last_flip_frac = flips as f64 / LN as f64;
        let mn = self.mag / LN as f64;
        self.m_avg += (mn - self.m_avg) * 0.012;
        self.m2_avg += (mn * mn - self.m2_avg) * 0.012;
        self.scope_v = [mn, self.energy / LN as f64];
    }

    fn run_sweeps(&mut self, n: usize) {
        for _ in 0..n {
            self.sweep();
        }
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.rng = Rng::new(0x1511A6C0);
        self.randomize();
        // Anneal just below Tc so the opening frame already shows rich domains.
        self.run_sweeps(22);
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "temperature" => self.temperature = value.clamp(0.3, 4.0),
            "field" => self.field = value.clamp(-0.8, 0.8),
            "coupling" => self.coupling = value.clamp(0.4, 1.6),
            "rate" => self.rate = value.clamp(1.0, 12.0),
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "randomize" => {
                self.randomize();
                self.run_sweeps(6);
            }
            "up" => {
                self.spins.fill(1);
                self.recompute();
            }
            _ => {}
        }
    }

    fn board_rect(w: f64, h: f64) -> (f64, f64, f64) {
        let side = (w * 0.62).min(h * 0.685).max(220.0);
        let left = (w - side) * 0.5;
        let top = (h - side) * 0.5 + 4.0;
        (left, top, side)
    }

    fn paint_domain(&mut self, input: &Input, w: f64, h: f64) {
        let (left, top, side) = Self::board_rect(w, h);
        let gx = (input.x - left) / side * L as f64;
        let gy = (input.y - top) / side * L as f64;
        if gx < -6.0 || gy < -6.0 || gx > L as f64 + 6.0 || gy > L as f64 + 6.0 {
            return;
        }
        let cx = gx.round() as i32;
        let cy = gy.round() as i32;
        let r = 5i32;
        let r2 = r * r;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy > r2 {
                    continue;
                }
                let x = (cx + dx).rem_euclid(L as i32) as usize;
                let y = (cy + dy).rem_euclid(L as i32) as usize;
                self.spins[y * L + x] = 1;
            }
        }
        self.recompute();
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        if input.down {
            self.paint_domain(input, w, h);
        }
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        self.interact(input, w, h);
        self.sweep_acc += dt.clamp(0.0, 0.04) * 60.0 * self.rate;
        let mut guard = 0;
        while self.sweep_acc >= 1.0 && guard < 16 {
            self.sweep_acc -= 1.0;
            self.sweep();
            guard += 1;
        }
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, _time: f64, _input: &Input) {
        let (left, top, side) = Self::board_rect(w, h);
        p.scene_bg(
            w,
            h,
            c(0x070812),
            c(0x04050A),
            &[
                (
                    w * 0.32,
                    h * 0.38,
                    w * 0.48,
                    w * 0.48,
                    rgba(255.0, 165.0, 80.0, 0.065),
                ),
                (
                    w * 0.70,
                    h * 0.62,
                    w * 0.48,
                    w * 0.48,
                    rgba(90.0, 120.0, 255.0, 0.065),
                ),
            ],
            0.55,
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

        for i in 0..LN {
            self.tex[i] = if self.spins[i] > 0 { 255 } else { 0 };
        }
        p.field(
            left,
            top,
            side,
            side,
            18.0,
            FIELD_ISING,
            [0.0; 4],
            &self.tex,
            L as u32,
            L as u32,
        );

        // glass frame + corner brackets
        p.stroke_rrect(
            left - 8.0,
            top - 8.0,
            side + 16.0,
            side + 16.0,
            22.0,
            rgba(195.0, 215.0, 255.0, 0.15),
            1.4,
        );
        p.stroke_rrect(
            left,
            top,
            side,
            side,
            18.0,
            rgba(195.0, 215.0, 255.0, 0.24),
            1.2,
        );
        for (cx, cy, dx, dy) in [
            (left - 8.0, top - 8.0, 1.0, 1.0),
            (left + side + 8.0, top - 8.0, -1.0, 1.0),
            (left - 8.0, top + side + 8.0, 1.0, -1.0),
            (left + side + 8.0, top + side + 8.0, -1.0, -1.0),
        ] {
            p.line(
                cx + dx * 22.0,
                cy,
                cx,
                cy,
                rgba(170.0, 220.0, 255.0, 0.45),
                2.0,
            );
            p.line(
                cx,
                cy,
                cx,
                cy + dy * 22.0,
                rgba(170.0, 220.0, 255.0, 0.45),
                2.0,
            );
        }

        let m = self.mag / LN as f64;
        let e = self.energy / LN as f64;
        let t = self.temperature.max(1e-3);
        let chi = ((self.m2_avg - self.m_avg * self.m_avg) * LN as f64 / t).max(0.0);
        let _ = e;

        // header labels
        let narrow = w < 560.0;
        if narrow {
            p.text_tracked(
                "ISING 128 × 128",
                left - 8.0,
                top - 26.0,
                Face::Mono,
                8.0,
                rgba(215.0, 228.0, 255.0, 0.52),
                "left",
                1.4,
            );
        } else {
            p.text_tracked(
                "ISING MATHNX  ·  128 × 128  ·  TOROIDAL",
                left - 8.0,
                top - 26.0,
                Face::Mono,
                8.2,
                rgba(215.0, 228.0, 255.0, 0.52),
                "left",
                1.6,
            );
        }
        p.text(
            &format!("T/Tc {:.2}", self.temperature / 2.269185),
            left + side + 8.0,
            top - 26.0,
            Face::MonoMed,
            9.2,
            if self.temperature < 2.269 {
                ca(ORANGE, 0.88)
            } else {
                ca(BLUE, 0.88)
            },
            "right",
        );

        // legend
        let ly = top + side + 34.0;
        p.fill_circle(left + 2.0, ly - 3.0, 4.2, c(0xFFC15E));
        if narrow {
            p.text_tracked(
                "↑",
                left + 10.0,
                ly,
                Face::Mono,
                8.4,
                ca(IVORY, 0.58),
                "left",
                1.0,
            );
            p.fill_circle(left + 44.0, ly - 3.0, 4.2, c(0x3A6BFF));
            p.text_tracked(
                "↓",
                left + 52.0,
                ly,
                Face::Mono,
                8.4,
                ca(IVORY, 0.58),
                "left",
                1.0,
            );
        } else {
            p.text_tracked(
                "SPIN ↑",
                left + 12.0,
                ly,
                Face::Mono,
                7.8,
                ca(IVORY, 0.52),
                "left",
                1.4,
            );
            p.fill_circle(left + 84.0, ly - 3.0, 4.2, c(0x3A6BFF));
            p.text_tracked(
                "SPIN ↓",
                left + 94.0,
                ly,
                Face::Mono,
                7.8,
                ca(IVORY, 0.52),
                "left",
                1.4,
            );
        }

        // magnetization meter
        let mw = if narrow { 104.0 } else { 170.0 };
        let mx = left + side - mw;
        let my = ly;
        p.fill_rrect(mx, my - 6.0, mw, 6.0, 3.0, ca(0xFFFFFF, 0.08));
        let mid = mx + mw * 0.5;
        let half = (m.abs() * mw * 0.5).clamp(0.0, mw * 0.5);
        if m >= 0.0 {
            p.fill_rrect(mid, my - 6.0, half, 6.0, 3.0, ca(ORANGE, 0.92));
        } else {
            p.fill_rrect(mid - half, my - 6.0, half, 6.0, 3.0, ca(BLUE, 0.92));
        }
        p.line(mid, my - 10.0, mid, my + 2.0, ca(IVORY, 0.35), 1.0);
        p.text(
            &format!("M {}{:.2}", if m >= 0.0 { "+" } else { "−" }, m.abs()),
            mx + mw,
            my + 18.0,
            Face::Mono,
            8.2,
            ca(IVORY, 0.58),
            "right",
        );
        if !narrow {
            p.text_tracked(
                "MAGNETIZATION",
                mx,
                my + 18.0,
                Face::Mono,
                7.2,
                ca(IVORY, 0.35),
                "left",
                1.4,
            );
        }
        let _ = (chi, e);
        if w >= 600.0 {
            p.text_tracked(
                "METROPOLIS  ·  CHECKERBOARD SWEEP  ·  H = −J Σ sᵢsⱼ − h Σ sᵢ",
                w - 34.0,
                h - 36.0,
                Face::Mono,
                8.0,
                ca(IVORY, 0.36),
                "right",
                1.4,
            );
        }
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        let m = self.mag / LN as f64;
        let e = self.energy / LN as f64;
        let t = self.temperature.max(1e-3);
        let chi = ((self.m2_avg - self.m_avg * self.m_avg) * LN as f64 / t).max(0.0);
        vec![
            Metric::new("Magnetization |M|", format!("{:.3}", m.abs()), ""),
            Metric::new("Energy / spin", format!("{:+.3}", e), "J"),
            Metric::new("Susceptibility χ", format!("{:.1}", chi), "β·var"),
            Metric::new(
                "Spin flips / sweep",
                format!("{:.1}", self.last_flip_frac * 100.0),
                "%",
            ),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v[0], self.scope_v[1]]
    }
}

// ═══════════════════════════════════════════════════════════════════════
//  16 · REACTION–DIFFUSION (Gray–Scott)
// ═══════════════════════════════════════════════════════════════════════

const RW: usize = 160;
const RH: usize = 100;
const RN: usize = RW * RH;

pub struct ReactionDiffusion {
    feed: f64,
    kill: f64,
    diffusion: f64,
    rate: f64,
    u: Vec<f64>,
    v: Vec<f64>,
    u2: Vec<f64>,
    v2: Vec<f64>,
    tex: Vec<u8>,
    rng: Rng,
    acc: f64,
    iters: u64,
    coverage: f64,
    mean_b: f64,
    peak_b: f64,
    growth: f64,
    cov_mark: f64,
    it_mark: u64,
    scope_v: [f64; 2],
}

impl ReactionDiffusion {
    pub fn new() -> Self {
        let mut rd = ReactionDiffusion {
            feed: 0.0545,
            kill: 0.062,
            diffusion: 1.0,
            rate: 8.0,
            u: vec![1.0; RN],
            v: vec![0.0; RN],
            u2: vec![1.0; RN],
            v2: vec![0.0; RN],
            tex: vec![0u8; RN],
            rng: Rng::new(0x6A4A5C07),
            acc: 0.0,
            iters: 0,
            coverage: 0.0,
            mean_b: 0.0,
            peak_b: 0.0,
            growth: 0.0,
            cov_mark: 0.0,
            it_mark: 0,
            scope_v: [0.0, 0.0],
        };
        rd.reset(800.0, 700.0);
        rd
    }

    fn clear(&mut self) {
        self.u.fill(1.0);
        self.v.fill(0.0);
        self.u2.fill(1.0);
        self.v2.fill(0.0);
        self.iters = 0;
        self.growth = 0.0;
        self.cov_mark = 0.0;
        self.it_mark = 0;
        self.measure();
    }

    fn blob(&mut self, cx: f64, cy: f64, r: f64) {
        let x0 = ((cx - r * 2.0).floor() as i32).max(2);
        let x1 = ((cx + r * 2.0).ceil() as i32).min(RW as i32 - 3);
        let y0 = ((cy - r * 2.0).floor() as i32).max(2);
        let y1 = ((cy + r * 2.0).ceil() as i32).min(RH as i32 - 3);
        let inv = 1.0 / (r * r);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f64 - cx;
                let dy = y as f64 - cy;
                let d2 = (dx * dx + dy * dy) * inv;
                if d2 > 4.0 {
                    continue;
                }
                let w = (-d2 * 1.25).exp();
                let idx = y as usize * RW + x as usize;
                // chemical B seed with a little symmetry-breaking noise
                let n = (self.rng.f() - 0.5) * 0.06;
                self.v[idx] = (self.v[idx] + w * (0.95 + n)).clamp(0.0, 1.0);
                self.u[idx] = (self.u[idx] - w * 0.55).clamp(0.0, 1.0);
            }
        }
    }

    fn seed_field(&mut self) {
        // A loose constellation of droplets so growth fronts interact.
        let seeds = [
            (40.0, 50.0, 5.2),
            (78.0, 38.0, 5.8),
            (112.0, 56.0, 5.0),
            (62.0, 70.0, 5.4),
            (126.0, 32.0, 4.2),
            (96.0, 74.0, 4.6),
            (26.0, 72.0, 4.0),
            (140.0, 76.0, 3.8),
        ];
        for &(x, y, r) in &seeds {
            self.blob(x, y, r);
        }
    }

    fn measure(&mut self) {
        let mut sum = 0.0;
        let mut cov = 0usize;
        let mut peak = 0.0_f64;
        for i in 0..RN {
            let b = self.v[i];
            sum += b;
            if b > 0.12 {
                cov += 1;
            }
            if b > peak {
                peak = b;
            }
        }
        self.mean_b = sum / RN as f64;
        self.coverage = cov as f64 / RN as f64;
        self.peak_b = peak;
        let dit = self.iters.saturating_sub(self.it_mark);
        if dit >= 40 {
            self.growth = (self.coverage - self.cov_mark) / dit as f64 * 1000.0;
            self.cov_mark = self.coverage;
            self.it_mark = self.iters;
        }
        self.scope_v = [self.coverage, self.mean_b];
    }

    fn chemical_step(&mut self) {
        let f = self.feed;
        let k = self.kill;
        let du = 1.0 * self.diffusion;
        let dv = 0.5 * self.diffusion;
        let u = &self.u;
        let v = &self.v;
        let un = &mut self.u2;
        let vn = &mut self.v2;
        let w = RW;
        for y in 1..(RH - 1) {
            let row = y * w;
            for x in 1..(RW - 1) {
                let i = row + x;
                let uc = u[i];
                let vc = v[i];
                let lap_u = 0.2 * (u[i - 1] + u[i + 1] + u[i - w] + u[i + w])
                    + 0.05 * (u[i - w - 1] + u[i - w + 1] + u[i + w - 1] + u[i + w + 1])
                    - uc;
                let lap_v = 0.2 * (v[i - 1] + v[i + 1] + v[i - w] + v[i + w])
                    + 0.05 * (v[i - w - 1] + v[i - w + 1] + v[i + w - 1] + v[i + w + 1])
                    - vc;
                let uvv = uc * vc * vc;
                let uu = uc + du * lap_u - uvv + f * (1.0 - uc);
                let vv = vc + dv * lap_v + uvv - (f + k) * vc;
                un[i] = uu.clamp(0.0, 1.3);
                vn[i] = vv.clamp(0.0, 1.0);
            }
        }
        // no-flux (Neumann) edges: copy the adjacent interior row/column
        for y in 0..RH {
            let row = y * w;
            un[row] = un[row + 1];
            vn[row] = vn[row + 1];
            un[row + w - 1] = un[row + w - 2];
            vn[row + w - 1] = vn[row + w - 2];
        }
        for x in 0..RW {
            un[x] = un[w + x];
            vn[x] = vn[w + x];
            let last = (RH - 1) * w + x;
            un[last] = un[(RH - 2) * w + x];
            vn[last] = vn[(RH - 2) * w + x];
        }
        std::mem::swap(&mut self.u, &mut self.u2);
        std::mem::swap(&mut self.v, &mut self.v2);
        self.iters += 1;
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.clear();
        self.rng = Rng::new(0x6A4A5C07);
        self.seed_field();
        for _ in 0..760 {
            self.chemical_step();
        }
        self.measure();
        self.cov_mark = self.coverage;
        self.it_mark = self.iters;
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "feed" => self.feed = value.clamp(0.005, 0.12),
            "kill" => self.kill = value.clamp(0.03, 0.09),
            "diffusion" => self.diffusion = value.clamp(0.4, 1.8),
            "rate" => self.rate = value.clamp(1.0, 16.0),
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "inject" => {
                for _ in 0..3 {
                    let cx = 12.0 + self.rng.f() * (RW as f64 - 24.0);
                    let cy = 12.0 + self.rng.f() * (RH as f64 - 24.0);
                    let rr = 4.2 + self.rng.f() * 2.0;
                    self.blob(cx, cy, rr);
                }
                self.measure();
            }
            "clear" => self.clear(),
            "restart" => self.reset(800.0, 700.0),
            _ => {}
        }
    }

    fn dish_rect(w: f64, h: f64) -> (f64, f64, f64, f64) {
        let aspect = RW as f64 / RH as f64;
        let tw = (w * 0.84).min((h * 0.70) * aspect).max(240.0);
        let th = tw / aspect;
        let tx = (w - tw) * 0.5;
        let ty = (h - th) * 0.5 + 6.0;
        (tx, ty, tw, th)
    }

    fn paint(&mut self, input: &Input, w: f64, h: f64) {
        let (tx, ty, tw, th) = Self::dish_rect(w, h);
        if input.x < tx || input.x > tx + tw || input.y < ty || input.y > ty + th {
            return;
        }
        let gx = (input.x - tx) / tw * RW as f64;
        let gy = (input.y - ty) / th * RH as f64;
        let r = 5.0;
        let x0 = ((gx - r * 2.0).floor() as i32).max(1);
        let x1 = ((gx + r * 2.0).ceil() as i32).min(RW as i32 - 2);
        let y0 = ((gy - r * 2.0).floor() as i32).max(1);
        let y1 = ((gy + r * 2.0).ceil() as i32).min(RH as i32 - 2);
        let inv = 1.0 / (r * r);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f64 - gx;
                let dy = y as f64 - gy;
                let d2 = (dx * dx + dy * dy) * inv;
                if d2 > 4.0 {
                    continue;
                }
                let wgt = (-d2 * 1.2).exp();
                let idx = y as usize * RW + x as usize;
                self.v[idx] = (self.v[idx] + wgt * 0.9).clamp(0.0, 1.0);
                self.u[idx] = (self.u[idx] - wgt * 0.5).clamp(0.0, 1.0);
            }
        }
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        if input.down {
            self.paint(input, w, h);
        }
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        self.interact(input, w, h);
        self.acc += dt.clamp(0.0, 0.04) * 60.0 * self.rate;
        let steps = (self.acc.floor() as usize).min(18);
        if steps > 0 {
            self.acc -= steps as f64;
            for _ in 0..steps {
                self.chemical_step();
            }
            self.measure();
        }
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, _time: f64, _input: &Input) {
        let (tx, ty, tw, th) = Self::dish_rect(w, h);
        p.scene_bg(
            w,
            h,
            c(0x050B15),
            c(0x02050B),
            &[
                (
                    w * 0.36,
                    h * 0.44,
                    w * 0.52,
                    w * 0.52,
                    rgba(40.0, 150.0, 220.0, 0.075),
                ),
                (
                    w * 0.74,
                    h * 0.68,
                    w * 0.44,
                    w * 0.44,
                    rgba(140.0, 80.0, 230.0, 0.05),
                ),
            ],
            0.55,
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

        // encode B concentration (0..0.5) as R8 for the GPU palette
        for i in 0..RN {
            let v = (self.v[i] / 0.5).clamp(0.0, 1.0);
            self.tex[i] = (v * 255.0 + 0.5) as u8;
        }
        p.field(
            tx, ty, tw, th, 20.0, FIELD_RD, [0.0; 4], &self.tex, RW as u32, RH as u32,
        );

        // dish rim
        p.stroke_rrect(
            tx - 8.0,
            ty - 8.0,
            tw + 16.0,
            th + 16.0,
            26.0,
            rgba(180.0, 230.0, 255.0, 0.14),
            1.4,
        );
        p.stroke_rrect(tx, ty, tw, th, 20.0, rgba(185.0, 232.0, 255.0, 0.26), 1.2);
        for (cx, cy, dx, dy) in [
            (tx - 8.0, ty - 8.0, 1.0, 1.0),
            (tx + tw + 8.0, ty - 8.0, -1.0, 1.0),
            (tx - 8.0, ty + th + 8.0, 1.0, -1.0),
            (tx + tw + 8.0, ty + th + 8.0, -1.0, -1.0),
        ] {
            p.line(
                cx + dx * 24.0,
                cy,
                cx,
                cy,
                rgba(170.0, 228.0, 255.0, 0.45),
                2.0,
            );
            p.line(
                cx,
                cy,
                cx,
                cy + dy * 24.0,
                rgba(170.0, 228.0, 255.0, 0.45),
                2.0,
            );
        }

        // labels
        let narrow = w < 560.0;
        if narrow {
            p.text_tracked(
                "GRAY–SCOTT 160 × 100",
                tx - 6.0,
                ty - 26.0,
                Face::Mono,
                7.8,
                rgba(210.0, 235.0, 255.0, 0.55),
                "left",
                1.3,
            );
        } else {
            p.text_tracked(
                "GRAY–SCOTT REACTION–DIFFUSION  ·  160 × 100 CELLS",
                tx - 6.0,
                ty - 26.0,
                Face::Mono,
                8.2,
                rgba(210.0, 235.0, 255.0, 0.55),
                "left",
                1.6,
            );
        }
        p.text(
            &format!("F {:.4} · k {:.4}", self.feed, self.kill),
            tx + tw + 6.0,
            ty - 26.0,
            Face::MonoMed,
            if narrow { 8.4 } else { 9.4 },
            rgba(255.0, 220.0, 160.0, 0.86),
            "right",
        );

        // gradient key bottom-left
        let gy = ty + th + 32.0;
        let gx = tx;
        let key_w = if narrow { 96.0 } else { 150.0 };
        p.fill_rrect_grad3_h(
            gx,
            gy - 4.0,
            key_w,
            5.0,
            2.5,
            c(0x0B1B3A),
            c(0x35D0E6),
            c(0xFFF0C8),
        );
        if !narrow {
            p.text_tracked(
                "A → B FRONT",
                gx + 160.0,
                gy,
                Face::Mono,
                7.4,
                ca(IVORY, 0.42),
                "left",
                1.4,
            );
        }

        // live readouts bottom-right
        let rx = tx + tw;
        if narrow {
            p.text(
                &format!("{:.0}% · B {:.3}", self.coverage * 100.0, self.mean_b),
                rx,
                gy,
                Face::Mono,
                8.0,
                rgba(205.0, 232.0, 255.0, 0.58),
                "right",
            );
        } else {
            p.text(
                &format!(
                    "{:.1}% COVERED  ·  {:.3} MEAN B",
                    self.coverage * 100.0,
                    self.mean_b
                ),
                rx,
                gy,
                Face::Mono,
                8.2,
                rgba(205.0, 232.0, 255.0, 0.56),
                "right",
            );
        }
        if w >= 640.0 {
            p.text_tracked(
                "∂u/∂t = Dᵤ∇²u − uv² + F(1−u)   ·   ∂v/∂t = Dᵥ∇²v + uv² − (F+k)v",
                tx,
                h - 52.0,
                Face::Mono,
                7.8,
                ca(IVORY, 0.36),
                "left",
                1.3,
            );
        }
        if w >= 600.0 {
            p.text_tracked(
                "9-POINT STENCIL  ·  NO-FLUX BOUNDARY  ·  DRAG TO INJECT B",
                w - 34.0,
                h - 34.0,
                Face::Mono,
                8.0,
                ca(IVORY, 0.34),
                "right",
                1.4,
            );
        }
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Coverage", format!("{:.1}", self.coverage * 100.0), "%"),
            Metric::new("Mean B", format!("{:.3}", self.mean_b), "conc."),
            Metric::new("Peak B", format!("{:.2}", self.peak_b), "conc."),
            Metric::new("Iterations", format!("{}", self.iters), "steps"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v[0], self.scope_v[1]]
    }
}
