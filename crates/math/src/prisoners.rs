//! The Prisoner's Kaleidoscope — prisoner's dilemma on a square or hexagonal
//! lattice (after Dirk Brockmann's Complexity Explorable, CC BY 4.0).
//!
//! The update rule ports the reference model exactly:
//! 1. Every agent counts cooperators/defectors in its closed neighbourhood,
//!    computes `pc = R*nC + S*nD`, `pd = T*nC + P*nD`, keeps the payoff for its
//!    current strategy plus `0.001 * rand`, and snapshots its state.
//! 2. Every agent adopts the previous state of its highest-scoring neighbour
//!    when that neighbour's score is `>=` its own, otherwise keeps its own.

use crate::lattices::{Boundary, Lattice, LatticeKind};
use crate::rng::Mulberry32 as Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrisonersLattice {
    Square,
    Hexagonal,
}

impl PrisonersLattice {
    pub fn name(self) -> &'static str {
        match self {
            Self::Square => "square",
            Self::Hexagonal => "hexagonal",
        }
    }

    pub fn lattice(self) -> Lattice {
        match self {
            Self::Square => Lattice::square(100)
                .set_boundary(Boundary::Periodic)
                .clone(),
            Self::Hexagonal => Lattice::hex(50).set_boundary(Boundary::Periodic).clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitialCondition {
    Random,
    DefectorSeed,
}

#[derive(Clone, Copy, Debug)]
pub struct PrisonersParams {
    pub t: f64,
    pub r: f64,
    pub s: f64,
    pub p: f64,
    pub defector_concentration: f64,
    pub initial_condition: InitialCondition,
    pub lattice_type: PrisonersLattice,
    pub show_transition_states: bool,
}

impl Default for PrisonersParams {
    fn default() -> Self {
        Self {
            t: 1.85,
            r: 1.0,
            s: 0.0,
            p: 0.05,
            defector_concentration: 0.1,
            initial_condition: InitialCondition::DefectorSeed,
            lattice_type: PrisonersLattice::Square,
            show_transition_states: true,
        }
    }
}

pub const STATE_C: u8 = 0;
pub const STATE_D: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrisonersColor {
    Black,
    Teal,
    Aqua,
    White,
}

impl PrisonersColor {
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Black => [0, 0, 0],
            Self::Teal => [0, 128, 128],
            Self::Aqua => [0, 255, 255],
            Self::White => [255, 255, 255],
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Black => "black",
            Self::Teal => "teal",
            Self::Aqua => "aqua",
            Self::White => "white",
        }
    }
}

pub struct PrisonersModel {
    pub params: PrisonersParams,
    pub lattice: Lattice,
    pub states: Vec<u8>,
    pub previous: Vec<u8>,
    pub scores: Vec<f64>,
    pub tick: u64,
    rng: Rng,
    seed: u32,
}

impl PrisonersModel {
    /// Standard reference sizes: square(100) = 201×201 = 40,401 nodes;
    /// hex(50) = 1 + 3·50·51 = 7,651 nodes.
    pub fn new(params: PrisonersParams, seed: u32) -> Self {
        Self::from_lattice(params, seed, None)
    }

    /// Small model for tests / previews.
    pub fn small(params: PrisonersParams, seed: u32, n: usize) -> Self {
        Self::from_lattice(params, seed, Some(n))
    }

    fn from_lattice(params: PrisonersParams, seed: u32, small_n: Option<usize>) -> Self {
        let mut lattice = match (params.lattice_type, small_n) {
            (PrisonersLattice::Square, Some(n)) => Lattice::square(n),
            (PrisonersLattice::Hexagonal, Some(n)) => Lattice::hex(n),
            (kind, None) => kind.lattice(),
        };
        lattice.set_boundary(Boundary::Periodic);
        if lattice.kind == LatticeKind::Square {
            lattice.set_hood(crate::lattices::Neighborhood::N8);
        }
        let node_count = lattice.node_count;
        let mut model = Self {
            params,
            lattice,
            states: vec![STATE_C; node_count],
            previous: vec![STATE_C; node_count],
            scores: vec![0.0; node_count],
            tick: 0,
            rng: Rng::new(seed),
            seed,
        };
        model.initialize();
        model
    }

    pub fn initialize(&mut self) {
        self.tick = 0;
        self.rng = Rng::new(self.seed);
        let n = self.lattice.node_count;
        match self.params.initial_condition {
            InitialCondition::Random => {
                let p = self.params.defector_concentration.clamp(0.0, 1.0);
                for i in 0..n {
                    let d = self.rng.next_f64() < p;
                    let st = if d { STATE_D } else { STATE_C };
                    self.states[i] = st;
                    self.previous[i] = st;
                }
            }
            InitialCondition::DefectorSeed => {
                for i in 0..n {
                    self.states[i] = STATE_C;
                    self.previous[i] = STATE_C;
                }
                let center = self
                    .lattice
                    .nodes
                    .iter()
                    .position(|node| node.x == 0.0 && node.y == 0.0)
                    .unwrap_or(0);
                self.states[center] = STATE_D;
                self.previous[center] = STATE_D;
            }
        }
        self.scores.fill(0.0);
    }

    pub fn reset_with_seed(&mut self, seed: u32) {
        self.seed = seed;
        self.rng = Rng::new(seed);
        self.initialize();
    }

    pub fn set_lattice(&mut self, kind: PrisonersLattice) {
        self.params.lattice_type = kind;
        self.lattice = kind.lattice();
        let n = self.lattice.node_count;
        self.states = vec![STATE_C; n];
        self.previous = vec![STATE_C; n];
        self.scores = vec![0.0; n];
        self.initialize();
    }

    pub fn step(&mut self) {
        self.tick += 1;
        let n = self.lattice.node_count;
        let (t, r, s, p) = (self.params.t, self.params.r, self.params.s, self.params.p);
        // Pass 1: score every agent from the current configuration.
        for a in 0..n {
            let mut n_d = 0usize;
            let mut n_c = 0usize;
            for &nb in &self.lattice.nodes[a].neighbors {
                if self.states[nb] == STATE_D {
                    n_d += 1;
                } else {
                    n_c += 1;
                }
            }
            if self.states[a] == STATE_D {
                n_d += 1;
            } else {
                n_c += 1;
            }
            let nd = n_d as f64;
            let nc = n_c as f64;
            let pc = r * nc + s * nd;
            let pd = t * nc + p * nd;
            self.scores[a] =
                (if self.states[a] == STATE_D { pd } else { pc }) + 0.001 * self.rng.next_f64();
            self.previous[a] = self.states[a];
        }
        // Pass 2: synchronous imitation of the best neighbour (ties keep first).
        for a in 0..n {
            let myscore = self.scores[a];
            let neigh = &self.lattice.nodes[a].neighbors;
            if neigh.is_empty() {
                self.states[a] = self.previous[a];
                continue;
            }
            let mut best = neigh[0];
            let mut best_score = self.scores[best];
            for &nb in &neigh[1..] {
                if self.scores[nb] > best_score {
                    best_score = self.scores[nb];
                    best = nb;
                }
            }
            self.states[a] = if best_score >= myscore {
                self.previous[best]
            } else {
                self.previous[a]
            };
        }
    }

    pub fn color_index(&self, i: usize) -> usize {
        let st = self.states[i];
        let prev = self.previous[i];
        if !self.params.show_transition_states {
            // D = black (0), C = teal (1)
            return if st == STATE_D { 0 } else { 1 };
        }
        match (st, prev) {
            // paint[state + previous_state]
            (0, 0) => 1, // CC teal
            (1, 1) => 0, // DD black
            (0, 1) => 2, // CD aqua (current C, previous D)
            (1, 0) => 3, // DC white (current D, previous C)
            _ => 0,
        }
    }

    pub fn color_for(&self, i: usize) -> PrisonersColor {
        const ALL: [PrisonersColor; 4] = [
            PrisonersColor::Black,
            PrisonersColor::Teal,
            PrisonersColor::Aqua,
            PrisonersColor::White,
        ];
        ALL[self.color_index(i).min(3)]
    }

    pub fn cooperator_fraction(&self) -> f64 {
        if self.states.is_empty() {
            return 0.0;
        }
        let c = self.states.iter().filter(|&&s| s == STATE_C).count();
        c as f64 / self.states.len() as f64
    }

    pub fn defector_fraction(&self) -> f64 {
        1.0 - self.cooperator_fraction()
    }

    pub fn mean_score(&self) -> f64 {
        if self.scores.is_empty() {
            return 0.0;
        }
        let sum: f64 = self.scores.iter().sum();
        sum / self.scores.len() as f64
    }

    pub fn lattice_type(&self) -> LatticeKind {
        self.lattice.kind
    }

    pub fn nodes(&self) -> usize {
        self.states.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small_model(kind: PrisonersLattice, init: InitialCondition) -> PrisonersModel {
        let params = PrisonersParams {
            lattice_type: kind,
            initial_condition: init,
            ..Default::default()
        };
        // 2 -> square 5x5; hex 2 -> 19 nodes
        PrisonersModel::small(params, 42, 2)
    }

    #[test]
    fn defector_seed_initialization() {
        for kind in [PrisonersLattice::Square, PrisonersLattice::Hexagonal] {
            let model = small_model(kind, InitialCondition::DefectorSeed);
            let d_count = model.states.iter().filter(|&&s| s == STATE_D).count();
            assert_eq!(d_count, 1);
            let center = model
                .lattice
                .nodes
                .iter()
                .position(|n| n.x == 0.0 && n.y == 0.0)
                .unwrap();
            assert_eq!(model.states[center], STATE_D);
            assert!(model.previous.iter().filter(|&&s| s == STATE_D).count() == 1);
        }
    }

    #[test]
    fn random_initialization_uses_concentration() {
        let params = PrisonersParams {
            initial_condition: InitialCondition::Random,
            defector_concentration: 0.5,
            lattice_type: PrisonersLattice::Square,
            ..Default::default()
        };
        let model = PrisonersModel::small(params, 7, 20); // 41x41=1681 nodes
        let frac = model.defector_fraction();
        assert!((frac - 0.5).abs() < 0.06, "frac {frac}");
        // deterministic for same seed
        let model2 = PrisonersModel::small(params, 7, 20);
        assert_eq!(model.states, model2.states);
    }

    #[test]
    fn transition_colors_match_reference_keys() {
        let mut model = small_model(PrisonersLattice::Square, InitialCondition::DefectorSeed);
        let params_check = model.params.show_transition_states;
        assert!(params_check);
        // Find an agent that changes C<->D after one step to exercise CD/DC.
        let before = model.states.clone();
        model.step();
        let mut seen = [false; 4];
        for i in 0..model.states.len() {
            let key = (model.states[i], before[i]);
            match key {
                (0, 0) => {
                    assert_eq!(model.color_for(i), PrisonersColor::Teal);
                    seen[1] = true;
                }
                (1, 1) => {
                    assert_eq!(model.color_for(i), PrisonersColor::Black);
                    seen[0] = true;
                }
                (0, 1) => {
                    assert_eq!(model.color_for(i), PrisonersColor::Aqua);
                    seen[2] = true;
                }
                (1, 0) => {
                    assert_eq!(model.color_for(i), PrisonersColor::White);
                    seen[3] = true;
                }
                _ => {}
            }
        }
        assert!(seen[1], "some C remained C");
        assert!(seen[0] || seen[3], "some D present or newly formed");
        model.params.show_transition_states = false;
        for i in 0..model.states.len() {
            if model.states[i] == STATE_C {
                assert_eq!(model.color_for(i), PrisonersColor::Teal);
            } else {
                assert_eq!(model.color_for(i), PrisonersColor::Black);
            }
        }
    }

    #[test]
    fn deterministic_steps_and_tick() {
        let params = PrisonersParams::default();
        let mut a = PrisonersModel::small(params, 123, 4);
        let mut b = PrisonersModel::small(params, 123, 4);
        for _ in 0..10 {
            a.step();
            b.step();
        }
        assert_eq!(a.tick, 10);
        assert_eq!(a.states, b.states);
        assert!((a.cooperator_fraction() + a.defector_fraction() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn reference_lattice_sizes() {
        let sq = PrisonersModel::new(PrisonersParams::default(), 1);
        assert_eq!(sq.nodes(), 201 * 201);
        assert_eq!(sq.lattice.nodes[0].neighbors.len(), 8);
        let mut hp = PrisonersParams::default();
        hp.lattice_type = PrisonersLattice::Hexagonal;
        let hx = PrisonersModel::new(hp, 1);
        assert_eq!(hx.nodes(), 1 + 3 * 50 * 51);
        for node in &hx.lattice.nodes {
            assert_eq!(node.neighbors.len(), 6);
        }
    }
}
