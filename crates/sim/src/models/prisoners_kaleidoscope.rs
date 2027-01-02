//! 23 · THE PRISONER'S KALEIDOSCOPE — the prisoner's dilemma on a square or
//! hexagonal lattice (Dirk Brockmann's Complexity Explorable, CC BY 4.0).
//!
//! The update rule is the reference synchronous imitation model: score the
//! closed neighbourhood (`P_c = R·n_C + S·n_D`, `P_d = T·n_C + P·n_D`) with
//! 0.001 jitter, then copy the previous state of the highest-scoring neighbour
//! when that neighbour scores at least as much.
use crate::models::Metric;
use crate::Input;
use mathnx_gfx::*;
use mathnx_math::lattices::LatticeKind;
use mathnx_math::prisoners::{InitialCondition, PrisonersLattice, PrisonersModel, PrisonersParams};

const BG_TOP: u32 = 0x090D17;
const BG_BOT: u32 = 0x050810;
const PAPER: [u8; 3] = [232, 237, 243];
const RASTER: usize = 320;
const GEN_PER_SEC: f64 = 20.0;

struct HexRaster {
    pixel_cell: Vec<i16>,
    rgba: Vec<u8>,
}

pub struct PrisonersKaleidoscope {
    model: PrisonersModel,
    lattice: i32,
    transition: i32,
    initial: i32,
    conc: f64,
    paused: bool,
    accum: f64,
    seed: u32,
    hover: Option<usize>,
    selected: Option<usize>,
    rgba: Vec<u8>,
    hex: Option<HexRaster>,
}

impl PrisonersKaleidoscope {
    pub fn new() -> Self {
        let mut sim = PrisonersKaleidoscope {
            model: PrisonersModel::new(PrisonersParams::default(), 1),
            lattice: 0,
            transition: 1,
            initial: 0,
            conc: 0.1,
            paused: false,
            accum: 0.0,
            seed: 1,
            hover: None,
            selected: None,
            rgba: vec![0u8; 201 * 201 * 4],
            hex: None,
        };
        sim.rebuild();
        sim
    }

    fn build_params(&self) -> PrisonersParams {
        PrisonersParams {
            t: self.model.params.t,
            r: self.model.params.r,
            s: self.model.params.s,
            p: self.model.params.p,
            defector_concentration: self.conc,
            initial_condition: if self.initial == 1 {
                InitialCondition::Random
            } else {
                InitialCondition::DefectorSeed
            },
            lattice_type: if self.lattice == 1 {
                PrisonersLattice::Hexagonal
            } else {
                PrisonersLattice::Square
            },
            show_transition_states: self.transition != 0,
        }
    }

    fn rebuild(&mut self) {
        let params = self.build_params();
        self.model = PrisonersModel::new(params, self.seed);
        self.hex = None;
        self.hover = None;
        self.selected = None;
        self.accum = 0.0;
    }

    fn rebuild_lattice(&mut self) {
        let kind = if self.lattice == 1 {
            PrisonersLattice::Hexagonal
        } else {
            PrisonersLattice::Square
        };
        self.model.params.lattice_type = kind;
        self.model.params.initial_condition = if self.initial == 1 {
            InitialCondition::Random
        } else {
            InitialCondition::DefectorSeed
        };
        self.model.params.defector_concentration = self.conc;
        self.model.params.show_transition_states = self.transition != 0;
        self.model.set_lattice(kind);
        self.hex = None;
        self.hover = None;
        self.selected = None;
        self.accum = 0.0;
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.paused = false;
        self.seed = 1;
        self.hover = None;
        self.selected = None;
        self.rebuild();
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "t" => self.model.params.t = value.clamp(1.5, 2.5),
            "r" => self.model.params.r = value.clamp(0.5, 1.0),
            "s" => self.model.params.s = value.clamp(0.0, 0.1),
            "p" => self.model.params.p = value.clamp(0.0, 0.2),
            "lattice" => {
                let v = value.round().clamp(0.0, 1.0) as i32;
                if v != self.lattice {
                    self.lattice = v;
                    self.rebuild_lattice();
                }
            }
            "transition" => {
                let v = value.round().clamp(0.0, 1.0) as i32;
                if v != self.transition {
                    self.transition = v;
                    self.model.params.show_transition_states = v != 0;
                }
            }
            "initial" => {
                let v = value.round().clamp(0.0, 1.0) as i32;
                if v != self.initial {
                    self.initial = v;
                    self.rebuild();
                }
            }
            "defector" => {
                let v = value.clamp(0.0, 1.0);
                if (v - self.conc).abs() > 1e-9 {
                    self.conc = v;
                    if self.initial == 1 {
                        self.rebuild();
                    }
                }
            }
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "toggle_play" => self.paused = !self.paused,
            "step" => {
                self.model.step();
            }
            "reseed" => {
                self.seed = self.seed.wrapping_add(1);
                self.rebuild();
            }
            _ => {}
        }
    }

    fn board_rect(w: f64, h: f64) -> (f64, f64, f64) {
        let side = (h - 100.0).min(w * 0.58).max(110.0);
        let left = 28.0 + ((w * 0.64) - side).max(0.0) * 0.5;
        let top = 82.0 + ((h - 100.0) - side).max(0.0) * 0.5;
        (left, top, side)
    }

    fn node_center(&self, id: usize, left: f64, top: f64, side: f64) -> (f64, f64, f64) {
        let lat = &self.model.lattice;
        match lat.kind {
            LatticeKind::Hex => {
                let node = &lat.nodes[id];
                let r = (lat.dx * side * 0.9).max(3.0);
                (left + (node.x + 0.5) * side, top + (node.y + 0.5) * side, r)
            }
            _ => {
                let n = lat.side.max(1);
                let node = &lat.nodes[id];
                let cell = side / n as f64;
                (
                    left + (node.m as f64 + 0.5) * cell,
                    top + (node.n as f64 + 0.5) * cell,
                    (cell * 0.9).max(3.0),
                )
            }
        }
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        self.step(0.0, input, w, h);
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        let (left, top, side) = Self::board_rect(w, h);
        let mut found = None;
        if input.inside
            && input.x >= left
            && input.x <= left + side
            && input.y >= top
            && input.y <= top + side
        {
            match self.model.lattice.kind {
                LatticeKind::Hex => {
                    let wx = (input.x - left) / side - 0.5;
                    let wy = (input.y - top) / side - 0.5;
                    let lat = &self.model.lattice;
                    let mut best = (lat.dx * 0.85).max(1e-6);
                    for node in &lat.nodes {
                        let d = ((node.x - wx).powi(2) + (node.y - wy).powi(2)).sqrt();
                        if d <= best {
                            best = d;
                            found = Some(node.id);
                        }
                    }
                }
                _ => {
                    let lat = &self.model.lattice;
                    let n = lat.side.max(1);
                    let ux = (input.x - left) / side;
                    let uy = (input.y - top) / side;
                    let m = (ux * n as f64).floor() as isize;
                    let row = (uy * n as f64).floor() as isize;
                    if m >= 0 && row >= 0 && (m as usize) < n && (row as usize) < n {
                        found = Some(row as usize * n + m as usize);
                    }
                }
            }
        }
        self.hover = found;
        if input.pressed {
            if let Some(id) = found {
                self.selected = if self.selected == Some(id) {
                    None
                } else {
                    Some(id)
                };
            } else {
                self.selected = None;
            }
        }
        if self.paused {
            return;
        }
        self.accum += dt.clamp(0.0, 0.1) * GEN_PER_SEC;
        let mut guard = 0;
        while self.accum >= 1.0 && guard < 8 {
            self.model.step();
            self.accum -= 1.0;
            guard += 1;
        }
        if self.accum > 4.0 {
            self.accum = 0.0;
        }
    }

    fn ensure_hex(&mut self) {
        if self.hex.is_some() {
            return;
        }
        let lat = &self.model.lattice;
        let big_n = lat.n_param as i32;
        let span = (2 * big_n + 1) as usize;
        let mut grid = vec![-1i16; span * span];
        for node in &lat.nodes {
            let gx = node.m + big_n;
            let gy = node.n + big_n;
            if gx >= 0 && gy >= 0 && (gx as usize) < span && (gy as usize) < span {
                grid[gy as usize * span + gx as usize] = node.id as i16;
            }
        }
        let dx = lat.dx;
        let b2y = 3.0f64.sqrt() / 2.0;
        let inv_dx = 1.0 / dx;
        let mut pixel_cell = vec![-1i16; RASTER * RASTER];
        for row in 0..RASTER {
            let v = (row as f64 + 0.5) / RASTER as f64 - 0.5;
            let mf = v / (dx * b2y);
            for col in 0..RASTER {
                let u = (col as f64 + 0.5) / RASTER as f64 - 0.5;
                let lf = u * inv_dx - mf * 0.5;
                let mut rl = lf.round();
                let mut rm = mf.round();
                let rn = (-lf - mf).round();
                let dl = (rl - lf).abs();
                let dm = (rm - mf).abs();
                let dn = (rn + lf + mf).abs();
                if dl > dm && dl > dn {
                    rl = -rm - rn;
                } else if dm > dn {
                    rm = -rl - rn;
                }
                let li = rl as i32;
                let mi = rm as i32;
                let ni = -li - mi;
                if li.abs() <= big_n && mi.abs() <= big_n && ni.abs() <= big_n {
                    let gx = (li + big_n) as usize;
                    let gy = (mi + big_n) as usize;
                    let cid = grid[gy * span + gx];
                    if cid >= 0 {
                        pixel_cell[row * RASTER + col] = cid;
                    }
                }
            }
        }
        self.hex = Some(HexRaster {
            pixel_cell,
            rgba: vec![0u8; RASTER * RASTER * 4],
        });
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, _time: f64, _input: &Input) {
        p.scene_bg(
            w,
            h,
            c(BG_TOP),
            c(BG_BOT),
            &[
                (
                    w * 0.34,
                    h * 0.42,
                    w * 0.5,
                    h * 0.66,
                    rgba(0.0, 200.0, 200.0, 0.06),
                ),
                (
                    w * 0.66,
                    h * 0.58,
                    w * 0.45,
                    h * 0.58,
                    rgba(249.0, 115.0, 22.0, 0.055),
                ),
            ],
            0.45,
        );
        let (left, top, side) = Self::board_rect(w, h);
        let narrow = w < 540.0;
        p.text_tracked(
            "THE PRISONER'S KALEIDOSCOPE",
            26.0,
            56.0,
            Face::Mono,
            if narrow { 8.0 } else { 9.5 },
            rgba(253.0, 186.0, 116.0, 0.82),
            "left",
            1.5,
        );
        p.text(
            &format!(
                "{:.0} gen/s · {}",
                GEN_PER_SEC,
                if self.paused { "paused" } else { "running" }
            ),
            w - 26.0,
            56.0,
            Face::Sans,
            9.5,
            rgba(215.0, 228.0, 255.0, 0.66),
            "right",
        );

        // card backing
        p.fill_rrect_solid(
            left - 8.0,
            top - 8.0,
            side + 16.0,
            side + 16.0,
            14.0,
            ca(0x0D1424, 0.95),
        );
        p.stroke_rrect(
            left - 8.0,
            top - 8.0,
            side + 16.0,
            side + 16.0,
            14.0,
            rgba(249.0, 115.0, 22.0, 0.22),
            1.2,
        );

        match self.model.lattice.kind {
            LatticeKind::Hex => {
                self.ensure_hex();
                if let Some(raster) = self.hex.as_mut() {
                    for px in 0..RASTER * RASTER {
                        let o = px * 4;
                        let cid = raster.pixel_cell[px];
                        let col = if cid < 0 {
                            PAPER
                        } else {
                            self.model.color_for(cid as usize).rgb()
                        };
                        raster.rgba[o] = col[0];
                        raster.rgba[o + 1] = col[1];
                        raster.rgba[o + 2] = col[2];
                        raster.rgba[o + 3] = 255;
                    }
                    p.field_rgba(
                        left,
                        top,
                        side,
                        side,
                        6.0,
                        FIELD_RAW,
                        [0.0; 4],
                        &raster.rgba,
                        RASTER as u32,
                        RASTER as u32,
                    );
                }
            }
            _ => {
                let lat = &self.model.lattice;
                let n = lat.side.max(1);
                let need = n * n * 4;
                if self.rgba.len() != need {
                    self.rgba.resize(need, 0);
                }
                for node in &lat.nodes {
                    let col = self.model.color_for(node.id).rgb();
                    let m = (node.m as usize).min(n - 1);
                    let row = (node.n as usize).min(n - 1);
                    let idx = (row * n + m) * 4;
                    self.rgba[idx] = col[0];
                    self.rgba[idx + 1] = col[1];
                    self.rgba[idx + 2] = col[2];
                    self.rgba[idx + 3] = 255;
                }
                p.field_rgba(
                    left, top, side, side, 6.0, FIELD_RAW, [0.0; 4], &self.rgba, n as u32, n as u32,
                );
            }
        }

        // hover / selected agent rings
        if let Some(id) = self.hover {
            if id < self.model.nodes() {
                let (cx, cy, r) = self.node_center(id, left, top, side);
                p.stroke_circle(cx, cy, r, c(0xF97316), 2.0);
            }
        }
        if let Some(id) = self.selected {
            if id < self.model.nodes() {
                let (cx, cy, r) = self.node_center(id, left, top, side);
                p.stroke_circle(cx, cy, r + 1.5, c(0xFDE047), 1.8);
            }
        }

        // info column
        let col_x = left + side + 24.0;
        if col_x + 140.0 < w {
            let mut y = 92.0;
            p.text(
                "GENERATION",
                col_x,
                y,
                Face::Mono,
                8.0,
                ca(0xFB923C, 0.8),
                "left",
            );
            y += 30.0;
            p.text(
                &format!("{}", self.model.tick),
                col_x,
                y,
                Face::SansBold,
                26.0,
                c(0xF8FAFC),
                "left",
            );
            y += 34.0;
            let coop = self.model.cooperator_fraction();
            let score = self.model.mean_score();
            p.text(
                &format!("Cooperators {:.1}%", coop * 100.0),
                col_x,
                y,
                Face::Sans,
                11.5,
                c(0x5EEAD4),
                "left",
            );
            y += 18.0;
            p.text(
                &format!("Mean score {:.3}", score),
                col_x,
                y,
                Face::Sans,
                11.5,
                rgba(226.0, 232.0, 240.0, 0.85),
                "left",
            );
            y += 18.0;
            p.text(
                &format!("Agents {}", self.model.nodes()),
                col_x,
                y,
                Face::Sans,
                10.5,
                rgba(180.0, 195.0, 215.0, 0.72),
                "left",
            );
            y += 26.0;
            let kind_txt = if self.model.lattice.kind == LatticeKind::Hex {
                "Hexagonal lattice · periodic"
            } else {
                "Square lattice · periodic"
            };
            p.text(
                kind_txt,
                col_x,
                y,
                Face::Mono,
                8.2,
                rgba(180.0, 195.0, 215.0, 0.62),
                "left",
            );
            y += 26.0;

            // legend
            let items: [(&str, u32, &str); 4] = if self.transition != 0 {
                [
                    ("D→D", 0x000000, "defect → defect"),
                    ("C→C", 0x008080, "cooperate → cooperate"),
                    ("D→C", 0x00FFFF, "defect → cooperate"),
                    ("C→D", 0xFFFFFF, "cooperate → defect"),
                ]
            } else {
                [
                    ("D", 0x000000, "defect"),
                    ("C", 0x008080, "cooperate"),
                    ("", 0, ""),
                    ("", 0, ""),
                ]
            };
            p.text(
                if self.transition != 0 {
                    "TRANSITIONS"
                } else {
                    "CURRENT STRATEGY"
                },
                col_x,
                y,
                Face::Mono,
                8.0,
                rgba(160.0, 175.0, 195.0, 0.72),
                "left",
            );
            y += 16.0;
            for (tag, hex, desc) in items {
                if tag.is_empty() {
                    continue;
                }
                p.fill_rrect_solid(col_x, y - 10.0, 14.0, 14.0, 3.0, c(hex));
                p.stroke_rrect(
                    col_x,
                    y - 10.0,
                    14.0,
                    14.0,
                    3.0,
                    rgba(255.0, 255.0, 255.0, 0.34),
                    1.0,
                );
                p.text(
                    &format!("{}  {}", tag, desc),
                    col_x + 22.0,
                    y + 1.0,
                    Face::Mono,
                    8.6,
                    rgba(226.0, 232.0, 240.0, 0.88),
                    "left",
                );
                y += 20.0;
            }

            // inspect selected / hovered agent
            let focus = self.selected.or(self.hover);
            if let Some(id) = focus {
                if id < self.model.nodes() {
                    y += 12.0;
                    p.text(
                        &format!("AGENT #{}", id),
                        col_x,
                        y,
                        Face::Mono,
                        8.4,
                        c(0xFDE047),
                        "left",
                    );
                    y += 17.0;
                    let st = if self.model.states[id] == 0 { "C" } else { "D" };
                    let prev = if self.model.previous[id] == 0 {
                        "C"
                    } else {
                        "D"
                    };
                    let deg = self.model.lattice.nodes[id].neighbors.len();
                    p.text(
                        &format!("state {} · prev {} · deg {}", st, prev, deg),
                        col_x,
                        y,
                        Face::Mono,
                        8.4,
                        rgba(226.0, 232.0, 240.0, 0.85),
                        "left",
                    );
                    y += 16.0;
                    p.text(
                        &format!("score {:.3}", self.model.scores[id]),
                        col_x,
                        y,
                        Face::Mono,
                        8.4,
                        rgba(226.0, 232.0, 240.0, 0.85),
                        "left",
                    );
                }
            }
            // payoff reminder at bottom of column
            let by = h - 34.0;
            p.text(
                "P_c = R·n_C + S·n_D",
                col_x,
                by - 15.0,
                Face::Mono,
                8.2,
                rgba(253.0, 186.0, 116.0, 0.78),
                "left",
            );
            p.text(
                "P_d = T·n_C + P·n_D",
                col_x,
                by,
                Face::Mono,
                8.2,
                rgba(253.0, 186.0, 116.0, 0.78),
                "left",
            );
        }
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        let mut out = vec![
            Metric::new("Generation", format!("{}", self.model.tick), ""),
            Metric::new(
                "Cooperators",
                format!("{:.1}%", self.model.cooperator_fraction() * 100.0),
                "",
            ),
            Metric::new(
                "Defectors",
                format!("{:.1}%", self.model.defector_fraction() * 100.0),
                "",
            ),
            Metric::new("Mean score", format!("{:.3}", self.model.mean_score()), ""),
            Metric::new("Agents", format!("{}", self.model.nodes()), ""),
            Metric::new(
                "Lattice",
                if self.model.lattice.kind == LatticeKind::Hex {
                    "hexagonal · 7,651".to_string()
                } else {
                    "square · 40,401".to_string()
                },
                "",
            ),
        ];
        if let Some(id) = self.selected.or(self.hover) {
            if id < self.model.nodes() {
                let st = if self.model.states[id] == 0 { "C" } else { "D" };
                out.push(Metric::new(
                    "Selected agent",
                    format!("#{} · {} · score {:.3}", id, st, self.model.scores[id]),
                    "",
                ));
            }
        }
        out
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![
            self.model.cooperator_fraction() * 100.0,
            self.model.mean_score(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prisoners_advances_and_switches_lattices() {
        let mut m = PrisonersKaleidoscope::new();
        assert_eq!(m.model.nodes(), 40401);
        assert_eq!(m.model.tick, 0);
        let inp = Input::default();
        // 0.6 simulated seconds at 20 gen/s → 12 generations.
        for _ in 0..36 {
            m.step(1.0 / 60.0, &inp, 820.0, 520.0);
        }
        assert!(
            m.model.tick >= 10 && m.model.tick <= 13,
            "tick {}",
            m.model.tick
        );
        m.set_param("lattice", 1.0, 820.0, 520.0);
        assert_eq!(m.model.lattice.kind, LatticeKind::Hex);
        assert_eq!(m.model.nodes(), 7651);
        m.action("toggle_play");
        let before = m.model.tick;
        m.step(0.5, &inp, 820.0, 520.0);
        assert_eq!(m.model.tick, before);
        m.action("step");
        assert_eq!(m.model.tick, before + 1);
        let tel = m.telemetry();
        assert!(tel
            .iter()
            .all(|t| t.value.chars().any(|c| c.is_ascii_digit())));
    }
}
