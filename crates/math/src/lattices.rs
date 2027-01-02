//! Square and hexagonal lattice construction, ported from the ISC-licensed
//! `lattices` library by Dirk Brockmann.
//!
//! Supports `square(M)` (side `2M+1`), `square_simple(N)` and `hex(N)` with
//! periodic or Dirichlet boundaries, `n4`/`n8` neighborhoods, scaling, cell
//! polygons, neighbor lists and interior point sampling.

use crate::rng::hash32;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LatticeKind {
    Square,
    SquareSimple,
    Hex,
}

impl LatticeKind {
    pub fn type_name(self) -> &'static str {
        match self {
            Self::Square | Self::SquareSimple => "square",
            Self::Hex => "hexagonal",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boundary {
    Periodic,
    Dirichlet,
}

impl Boundary {
    pub fn name(self) -> &'static str {
        match self {
            Self::Periodic => "periodic",
            Self::Dirichlet => "dirichlet",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Neighborhood {
    N4,
    N8,
}

impl Neighborhood {
    pub fn name(self) -> &'static str {
        match self {
            Self::N4 => "n4",
            Self::N8 => "n8",
        }
    }
}

#[derive(Clone, Debug)]
pub struct LatticeNode {
    pub id: usize,
    /// Spatial coordinates in `[-L/2, L/2]` (square/hex) or integer grid (simple).
    pub x: f64,
    pub y: f64,
    /// Square: grid column; square_simple: x index; hex: axial `l`.
    pub m: i32,
    /// Square: grid row; square_simple: y index; hex: axial `m`.
    pub n: i32,
    /// Hex axial third coordinate (`l + m + n == 0`), 0 otherwise.
    pub n3: i32,
    pub neighbors: Vec<usize>,
    pub is_boundary: bool,
    /// Hex only: pairs of neighbor indices forming the 6 triangular wedges.
    pub triangles: Vec<[usize; 2]>,
}

#[derive(Clone, Debug)]
pub struct Lattice {
    pub kind: LatticeKind,
    pub boundary: Boundary,
    pub neighborhood: Neighborhood,
    /// `M` for square, `N` for hex / square_simple (matching JS `.N`).
    pub n_param: usize,
    /// Side length in nodes for square/simple (`2M+1` or `N`); 0 for hex.
    pub side: usize,
    pub node_count: usize,
    /// Linear physical extent `.L`.
    pub l: f64,
    /// Patch size `.dx`.
    pub dx: f64,
    pub nodes: Vec<LatticeNode>,
    hex_lookup: Option<HashMap<(i32, i32, i32), usize>>,
}

const HEX_U: [(i32, i32, i32); 6] = [
    (1, 0, -1),
    (1, -1, 0),
    (0, -1, 1),
    (0, 1, -1),
    (-1, 0, 1),
    (-1, 1, 0),
];
const HEX_TRI: [(usize, usize); 6] = [(0, 1), (1, 2), (2, 4), (4, 5), (5, 3), (3, 0)];

fn hex_is_boundary(node: &LatticeNode, big_n: i32) -> bool {
    node.m == -big_n
        || node.m == big_n
        || node.n == -big_n
        || node.n == big_n
        || node.n3 == -big_n
        || node.n3 == big_n
}

fn square_hood(hood: Neighborhood) -> &'static [(i32, i32)] {
    match hood {
        Neighborhood::N4 => &[(-1, 0), (1, 0), (0, -1), (0, 1)],
        Neighborhood::N8 => &[
            (-1, -1),
            (0, -1),
            (1, -1),
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
        ],
    }
}

fn square_neighbors(index: usize, side: usize, bc: Boundary, hood: Neighborhood) -> Vec<usize> {
    let mut out = Vec::new();
    let x = (index % side) as i32;
    let y = (index / side) as i32;
    let n = side as i32;
    for &(i, j) in square_hood(hood) {
        let a = x + i;
        let b = y + j;
        match bc {
            Boundary::Periodic => {
                let wrapped_a = (a + n) % n;
                let wrapped_b = (b + n) % n;
                out.push((side as i32 * wrapped_b + wrapped_a) as usize);
            }
            Boundary::Dirichlet => {
                if a >= 0 && a < n && b >= 0 && b < n {
                    out.push((side as i32 * b + a) as usize);
                }
            }
        }
    }
    out
}

impl Lattice {
    pub fn square(m: usize) -> Self {
        let n_param = m.max(1);
        let side = 2 * n_param + 1;
        let l = 1.0f64;
        let dx = l / side as f64;
        let mut nodes = Vec::with_capacity(side * side);
        for index in 0..side * side {
            let pos_x = (index % side) as i32;
            let pos_y = (index / side) as i32;
            nodes.push(LatticeNode {
                id: index,
                x: dx * (pos_x as f64 + 0.5) - l / 2.0,
                y: dx * (pos_y as f64 + 0.5) - l / 2.0,
                m: pos_x,
                n: pos_y,
                n3: 0,
                neighbors: Vec::new(),
                is_boundary: false,
                triangles: Vec::new(),
            });
        }
        for (i, node) in nodes.iter_mut().enumerate() {
            node.neighbors = square_neighbors(i, side, Boundary::Periodic, Neighborhood::N8);
        }
        Self {
            kind: LatticeKind::Square,
            boundary: Boundary::Periodic,
            neighborhood: Neighborhood::N8,
            n_param,
            side,
            node_count: side * side,
            l,
            dx,
            nodes,
            hex_lookup: None,
        }
    }

    pub fn square_simple(n: usize) -> Self {
        let n_param = n.max(1);
        let side = n_param;
        let l = side as f64;
        let mut nodes = Vec::with_capacity(side * side);
        for index in 0..side * side {
            let pos_x = (index % side) as i32;
            let pos_y = (index / side) as i32;
            nodes.push(LatticeNode {
                id: index,
                x: pos_x as f64,
                y: pos_y as f64,
                m: pos_x,
                n: pos_y,
                n3: 0,
                neighbors: Vec::new(),
                is_boundary: false,
                triangles: Vec::new(),
            });
        }
        for (i, node) in nodes.iter_mut().enumerate() {
            node.neighbors = square_neighbors(i, side, Boundary::Periodic, Neighborhood::N8);
        }
        Self {
            kind: LatticeKind::SquareSimple,
            boundary: Boundary::Periodic,
            neighborhood: Neighborhood::N8,
            n_param,
            side,
            node_count: side * side,
            l,
            dx: 1.0,
            nodes,
            hex_lookup: None,
        }
    }

    pub fn hex(n: usize) -> Self {
        let n_param = n.max(1);
        let ni = n_param as i32;
        let l = 1.0f64;
        let dx = l / (2 * ni + 1) as f64;
        let b2x = 0.5f64;
        let b2y = 3.0f64.sqrt() / 2.0;
        let mut nodes = Vec::new();
        let mut lookup = HashMap::new();
        for li in -ni..=ni {
            for mi in -ni..=ni {
                let n3 = -li - mi;
                if n3 < -ni || n3 > ni {
                    continue;
                }
                let x = dx * li as f64 + dx * mi as f64 * b2x;
                let y = dx * mi as f64 * b2y;
                let id = nodes.len();
                lookup.insert((li, mi, n3), id);
                nodes.push(LatticeNode {
                    id,
                    x,
                    y,
                    m: li,
                    n: mi,
                    n3,
                    neighbors: Vec::new(),
                    is_boundary: false,
                    triangles: Vec::new(),
                });
            }
        }
        let expected = 1 + 3 * n_param * (n_param + 1);
        debug_assert_eq!(nodes.len(), expected);
        let mut lat = Self {
            kind: LatticeKind::Hex,
            boundary: Boundary::Periodic,
            neighborhood: Neighborhood::N8,
            n_param,
            side: 0,
            node_count: nodes.len(),
            l,
            dx,
            nodes,
            hex_lookup: Some(lookup),
        };
        lat.rebuild_hex(true);
        lat
    }

    fn hex_wrap(&self, l: i32, m: i32, n: i32) -> Option<usize> {
        let lookup = self.hex_lookup.as_ref()?;
        if let Some(&idx) = lookup.get(&(l, m, n)) {
            return Some(idx);
        }
        let big_n = self.n_param as i32;
        let mut k = (l, m, n);
        let mut matched = false;
        if l == big_n + 1 && m.abs() <= big_n + 1 && n.abs() <= big_n {
            k = (l - (2 * big_n + 1), m + (big_n + 1), n + big_n);
            matched = true;
        } else if l == -(big_n + 1) && m.abs() <= big_n + 1 && n.abs() <= big_n {
            k = (l + (2 * big_n + 1), m - (big_n + 1), n - big_n);
            matched = true;
        } else if m == big_n + 1 && l.abs() <= big_n && n.abs() <= big_n + 1 {
            k = (l + big_n, m - (2 * big_n + 1), n + (big_n + 1));
            matched = true;
        } else if m == -(big_n + 1) && l.abs() <= big_n && n.abs() <= big_n + 1 {
            k = (l - big_n, m + (2 * big_n + 1), n - (big_n + 1));
            matched = true;
        } else if n == big_n + 1 && l.abs() <= big_n + 1 && m.abs() <= big_n {
            k = (l + (big_n + 1), m + big_n, n - (2 * big_n + 1));
            matched = true;
        } else if n == -(big_n + 1) && l.abs() <= big_n + 1 && m.abs() <= big_n {
            k = (l - (big_n + 1), m - big_n, n + (2 * big_n + 1));
            matched = true;
        }
        if !matched {
            return None;
        }
        lookup.get(&k).copied()
    }

    fn rebuild_hex(&mut self, periodic: bool) {
        let big_n = self.n_param as i32;
        let mut neighbor_lists: Vec<Vec<usize>> = vec![Vec::new(); self.node_count];
        let mut triangle_lists: Vec<Vec<[usize; 2]>> = vec![Vec::new(); self.node_count];
        for node in &self.nodes {
            let mut nbs = Vec::new();
            for &(dl, dm, dn) in &HEX_U {
                let target = (node.m + dl, node.n + dm, node.n3 + dn);
                let idx = if periodic {
                    self.hex_wrap(target.0, target.1, target.2)
                } else {
                    self.hex_lookup
                        .as_ref()
                        .and_then(|l| l.get(&target).copied())
                };
                if let Some(i) = idx {
                    nbs.push(i);
                }
            }
            neighbor_lists[node.id] = nbs;
            let mut tris = Vec::new();
            for &(ai, bi) in &HEX_TRI {
                let (a, b) = (HEX_U[ai], HEX_U[bi]);
                let ta = (node.m + a.0, node.n + a.1, node.n3 + a.2);
                let tb = (node.m + b.0, node.n + b.1, node.n3 + b.2);
                let ia = if periodic {
                    self.hex_wrap(ta.0, ta.1, ta.2)
                } else {
                    self.hex_lookup.as_ref().and_then(|l| l.get(&ta).copied())
                };
                let ib = if periodic {
                    self.hex_wrap(tb.0, tb.1, tb.2)
                } else {
                    self.hex_lookup.as_ref().and_then(|l| l.get(&tb).copied())
                };
                if let (Some(i), Some(j)) = (ia, ib) {
                    tris.push([i, j]);
                }
            }
            triangle_lists[node.id] = tris;
        }
        for (i, node) in self.nodes.iter_mut().enumerate() {
            node.neighbors = neighbor_lists[i].clone();
            node.triangles = triangle_lists[i].clone();
            node.is_boundary = !periodic && hex_is_boundary(node, big_n);
        }
    }

    /// Recompute neighbor lists from `self.boundary` / `self.neighborhood`.
    pub fn rebuild_neighbors(&mut self) {
        if self.kind == LatticeKind::Hex {
            let periodic = self.boundary == Boundary::Periodic;
            self.rebuild_hex(periodic);
            return;
        }
        let side = self.side;
        let bc = self.boundary;
        let hood = self.neighborhood;
        for (i, node) in self.nodes.iter_mut().enumerate() {
            node.neighbors = square_neighbors(i, side, bc, hood);
            if self.kind == LatticeKind::Square {
                let m = i % side;
                let n = i / side;
                node.is_boundary = bc == Boundary::Dirichlet
                    && (n == 0 || n == 2 * self.n_param || m == 0 || m == 2 * self.n_param);
            } else {
                let m = i % side;
                let n = i / side;
                node.is_boundary = bc == Boundary::Dirichlet
                    && (n == 0 || n == side - 1 || m == 0 || m == side - 1);
            }
        }
    }

    pub fn set_boundary(&mut self, bc: Boundary) -> &mut Self {
        self.boundary = bc;
        self.rebuild_neighbors();
        self
    }

    pub fn set_hood(&mut self, hood: Neighborhood) -> &mut Self {
        if self.kind != LatticeKind::Hex {
            self.neighborhood = hood;
            self.rebuild_neighbors();
        }
        self
    }

    pub fn set_scale(&mut self, s: f64) -> &mut Self {
        match self.kind {
            LatticeKind::Square => {
                self.l = s;
                self.dx = s / self.side as f64;
                let side = self.side as f64;
                for node in &mut self.nodes {
                    node.x = (node.m as f64 + 0.5) * s / side - s / 2.0;
                    node.y = (node.n as f64 + 0.5) * s / side - s / 2.0;
                }
            }
            LatticeKind::Hex => {
                self.l = s;
                let dx = s / (2.0 * self.n_param as f64 + 1.0);
                self.dx = dx;
                let b2y = 3.0f64.sqrt() / 2.0;
                for node in &mut self.nodes {
                    let l = node.m as f64;
                    let m = node.n as f64;
                    node.x = dx * l + dx * m * 0.5;
                    node.y = dx * m * b2y;
                }
            }
            LatticeKind::SquareSimple => {}
        }
        self
    }

    pub fn boundary_cells(&self) -> Vec<usize> {
        if self.boundary == Boundary::Periodic {
            return Vec::new();
        }
        self.nodes
            .iter()
            .filter(|n| n.is_boundary)
            .map(|n| n.id)
            .collect()
    }

    /// Cell polygon for node `index` (closed: first point repeated at the end,
    /// matching the reference library).
    pub fn cell(&self, index: usize) -> Vec<(f64, f64)> {
        let d = &self.nodes[index];
        match self.kind {
            LatticeKind::Square => {
                let half = self.dx / 2.0;
                vec![
                    (d.x + half, d.y + half),
                    (d.x - half, d.y + half),
                    (d.x - half, d.y - half),
                    (d.x + half, d.y - half),
                    (d.x + half, d.y + half),
                ]
            }
            LatticeKind::SquareSimple => vec![
                (d.x, d.y),
                (d.x + 1.0, d.y),
                (d.x + 1.0, d.y + 1.0),
                (d.x, d.y + 1.0),
                (d.x, d.y),
            ],
            LatticeKind::Hex => {
                let dx = self.dx;
                let k = 1.0 / 3.0f64.sqrt();
                vec![
                    (d.x + dx / 2.0, d.y + k * dx / 2.0),
                    (d.x, d.y + k * dx),
                    (d.x - dx / 2.0, d.y + k * dx / 2.0),
                    (d.x - dx / 2.0, d.y - k * dx / 2.0),
                    (d.x, d.y - k * dx),
                    (d.x + dx / 2.0, d.y - k * dx / 2.0),
                    (d.x + dx / 2.0, d.y + k * dx / 2.0),
                ]
            }
        }
    }

    /// Random interior point inside node `index`'s cell.
    /// `rng` must return uniform values in `[0, 1)`.
    pub fn random_interior_point<R: FnMut() -> f64>(
        &self,
        index: usize,
        rng: &mut R,
    ) -> (f64, f64) {
        let d = &self.nodes[index];
        match self.kind {
            LatticeKind::Square => {
                let x = d.x + self.dx * (rng() - 0.5);
                let y = d.y + self.dx * (rng() - 0.5);
                (x, y)
            }
            LatticeKind::SquareSimple => (d.x + rng(), d.y + rng()),
            LatticeKind::Hex => {
                let k = 1.0 / 3.0f64.sqrt();
                let r1 = rng();
                let r2 = rng();
                let theta_step = (rng() * 6.0).floor() as i32;
                let theta = theta_step as f64 * 2.0 * std::f64::consts::PI / 6.0;
                let x = self.dx / 2.0 * r1.sqrt();
                let y = self.dx / 2.0 * r1.sqrt() * k * (1.0 - 2.0 * r2);
                let xn = theta.cos() * x - theta.sin() * y;
                let yn = theta.sin() * x + theta.cos() * y;
                (d.x + xn, d.y + yn)
            }
        }
    }

    /// Undirected edges (each edge listed once, lower index first).
    pub fn edges(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for node in &self.nodes {
            for &nb in &node.neighbors {
                if node.id < nb {
                    out.push((node.id, nb));
                }
            }
        }
        out
    }

    /// Hex triangular wedge pairs (for rendering / inspection).
    pub fn triangles(&self) -> Vec<(usize, [usize; 2])> {
        let mut out = Vec::new();
        for node in &self.nodes {
            for &tri in &node.triangles {
                out.push((node.id, tri));
            }
        }
        out
    }

    pub fn mean_degree(&self) -> f64 {
        if self.node_count == 0 {
            return 0.0;
        }
        self.nodes
            .iter()
            .map(|n| n.neighbors.len() as f64)
            .sum::<f64>()
            / self.node_count as f64
    }

    /// Deterministic hash used only for color/point variety in the viewer.
    pub fn hash_point(&self, x: f64, y: f64) -> u32 {
        hash32(
            (x * 1000.0).round() as i32,
            (y * 1000.0).round() as i32,
            self.node_count as i32,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_geometry_and_neighbors() {
        let mut sq = Lattice::square(2);
        assert_eq!(sq.side, 5);
        assert_eq!(sq.node_count, 25);
        assert_eq!(sq.nodes[0].m, 0);
        assert_eq!(sq.nodes[0].n, 0);
        let center = &sq.nodes[12];
        assert!((center.x).abs() < 1e-9 && (center.y).abs() < 1e-9);
        assert_eq!(center.neighbors.len(), 8);
        sq.set_boundary(Boundary::Dirichlet);
        assert_eq!(sq.boundary_cells().len(), 16);
        assert_eq!(sq.nodes[0].neighbors.len(), 3);
        assert_eq!(sq.nodes[12].neighbors.len(), 8);
        sq.set_hood(Neighborhood::N4);
        assert_eq!(sq.nodes[12].neighbors.len(), 4);
        assert_eq!(sq.nodes[0].neighbors.len(), 2);
        sq.set_scale(2.0);
        assert!((sq.nodes[0].x + 0.8).abs() < 1e-9);
        assert!((sq.dx - 0.4).abs() < 1e-9);
    }

    #[test]
    fn square_periodic_wraps() {
        let sq = Lattice::square(1); // {3}
        let n = 3usize;
        assert_eq!(n, sq.side);
        let corner = &sq.nodes[0];
        assert!(corner
            .neighbors
            .contains(&(sq.side * (sq.side - 1) + (sq.side - 1))));
        assert_eq!(corner.neighbors.len(), 8);
        // Periodic lat has no boundary cells.
        assert!(sq.boundary_cells().is_empty());
    }

    #[test]
    fn square_simple_coordinates_cells() {
        let mut ss = Lattice::square_simple(4);
        assert_eq!(ss.node_count, 16);
        assert_eq!(ss.nodes[0].x, 0.0);
        assert_eq!(ss.nodes[5].x, 1.0);
        assert_eq!(ss.nodes[5].y, 1.0);
        assert_eq!(ss.cell(0).len(), 5);
        assert_eq!(ss.cell(0)[1], (1.0, 0.0));
        ss.set_scale(9.0);
        assert_eq!(ss.l, 4.0);
        assert_eq!(ss.nodes[0].x, 0.0);
    }

    #[test]
    fn hex_counts_and_neighbors() {
        let mut hx = Lattice::hex(1);
        assert_eq!(hx.node_count, 7);
        assert_eq!(hx.node_count, 1 + 3 * 1 * 2);
        for node in &hx.nodes {
            assert_eq!(node.m + node.n + node.n3, 0);
            assert_eq!(node.neighbors.len(), 6);
            assert_eq!(node.triangles.len(), 6);
        }
        let center_id = hx
            .nodes
            .iter()
            .find(|n| n.x == 0.0 && n.y == 0.0)
            .unwrap()
            .id;
        hx.set_boundary(Boundary::Dirichlet);
        assert_eq!(hx.boundary_cells().len(), 6);
        assert_eq!(hx.nodes[center_id].neighbors.len(), 6);
        let boundary_deg: Vec<usize> = hx
            .nodes
            .iter()
            .filter(|n| n.is_boundary)
            .map(|n| n.neighbors.len())
            .collect();
        assert!(boundary_deg.iter().all(|&d| d == 3));
        hx.set_scale(2.0);
        let east = hx.nodes.iter().find(|n| n.m == 1 && n.n == 0).unwrap();
        assert!((east.x - 2.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn hex_cells_and_interior_points() {
        let hx = Lattice::hex(2);
        assert_eq!(hx.node_count, 1 + 3 * 2 * 3);
        for i in 0..hx.node_count {
            assert_eq!(hx.cell(i).len(), 7);
        }
        let mut rng = crate::rng::Mulberry32::new(7);
        let mut f = || rng.next_f64();
        for i in 0..hx.node_count {
            let (x, y) = hx.random_interior_point(i, &mut f);
            let dx = x - hx.nodes[i].x;
            let dy = y - hx.nodes[i].y;
            assert!((dx * dx + dy * dy).sqrt() <= hx.dx / 3.0f64.sqrt() + 1e-9);
        }
    }

    #[test]
    fn l2d_roundtrip() {
        for n in [3usize, 5, 7] {
            let sq = Lattice::square((n - 1) / 2);
            for (i, node) in sq.nodes.iter().enumerate() {
                assert_eq!(node.m as usize, i % n);
                assert_eq!(node.n as usize, i / n);
            }
        }
    }
}
