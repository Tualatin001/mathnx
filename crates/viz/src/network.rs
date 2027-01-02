//! Network graph view with deterministic layouts and arrow/edge rendering.
//!
//! # Example
//! ```
//! use mathnx_gfx::{c, Painter};
//! use mathnx_viz::axes::PlotTheme;
//! use mathnx_viz::network::{NetworkView, circular_layout};
//!
//! let mut view = NetworkView::new(circular_layout(4, 100.0, 100.0, 70.0));
//! view.add_edge(0, 1, 1.5, c(0xFFC15E));
//! view.add_edge(1, 2, 1.5, c(0x62E3C4));
//! let mut p = Painter::new();
//! p.begin(200.0, 200.0);
//! view.render(&mut p, &PlotTheme::dark());
//! p.finish();
//! assert!(!p.cmds.is_empty());
//! ```

use super::axes::{PlotTheme, Rect};
use mathnx_gfx::{Col, Face, Painter, Rng};

#[derive(Clone, Debug, PartialEq)]
pub struct NetworkNode {
    pub pos: (f64, f64),
    pub radius: f64,
    pub color: Col,
    pub label: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NetworkEdge {
    pub a: usize,
    pub b: usize,
    pub width: f64,
    pub color: Col,
    pub directed: bool,
    pub weight: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NetworkView {
    pub nodes: Vec<NetworkNode>,
    pub edges: Vec<NetworkEdge>,
    pub background: Option<Col>,
    pub node_outline: Option<Col>,
    pub font_size: f64,
    pub show_labels: bool,
}

impl NetworkView {
    pub fn new(nodes: Vec<NetworkNode>) -> Self {
        Self {
            nodes,
            edges: Vec::new(),
            background: None,
            node_outline: None,
            font_size: 10.0,
            show_labels: true,
        }
    }

    pub fn add_edge(&mut self, a: usize, b: usize, width: f64, color: Col) {
        self.edges.push(NetworkEdge {
            a,
            b,
            width,
            color,
            directed: false,
            weight: 1.0,
        });
    }

    pub fn add_directed_edge(&mut self, a: usize, b: usize, width: f64, color: Col) {
        self.edges.push(NetworkEdge {
            a,
            b,
            width,
            color,
            directed: true,
            weight: 1.0,
        });
    }

    pub fn render(&self, p: &mut Painter, _theme: &PlotTheme) {
        if let Some(bg) = self.background {
            let (x0, y0, x1, y1) = self.bounding_box();
            p.fill_rrect_solid(
                x0 - 16.0,
                y0 - 16.0,
                x1 - x0 + 32.0,
                y1 - y0 + 32.0,
                8.0,
                bg,
            );
        }
        for e in &self.edges {
            let (Some(a), Some(b)) = (self.nodes.get(e.a), self.nodes.get(e.b)) else {
                continue;
            };
            if e.directed {
                p.arrow(
                    a.pos.0,
                    a.pos.1,
                    b.pos.0,
                    b.pos.1,
                    e.color,
                    e.width.max(0.8),
                    10.0,
                );
            } else {
                p.line(
                    a.pos.0,
                    a.pos.1,
                    b.pos.0,
                    b.pos.1,
                    e.color,
                    e.width.max(0.8),
                );
            }
        }
        for node in &self.nodes {
            if let Some(outline) = self.node_outline {
                p.stroke_circle(node.pos.0, node.pos.1, node.radius + 1.5, outline, 1.5);
            }
            p.fill_circle(node.pos.0, node.pos.1, node.radius, node.color);
            if self.show_labels {
                if let Some(label) = &node.label {
                    p.text(
                        label,
                        node.pos.0,
                        node.pos.1 + node.radius + self.font_size + 2.0,
                        Face::Mono,
                        self.font_size,
                        Col::new(0.9, 0.93, 0.95, 0.85),
                        "center",
                    );
                }
            }
        }
    }

    pub fn bounding_box(&self) -> (f64, f64, f64, f64) {
        if self.nodes.is_empty() {
            return (0.0, 0.0, 1.0, 1.0);
        }
        let mut x0 = f64::INFINITY;
        let mut y0 = f64::INFINITY;
        let mut x1 = f64::NEG_INFINITY;
        let mut y1 = f64::NEG_INFINITY;
        for n in &self.nodes {
            x0 = x0.min(n.pos.0 - n.radius);
            y0 = y0.min(n.pos.1 - n.radius);
            x1 = x1.max(n.pos.0 + n.radius);
            y1 = y1.max(n.pos.1 + n.radius);
        }
        (x0, y0, x1, y1)
    }
}

/// Arrange `n` nodes uniformly on a circle (first node at angle 0).
pub fn circular_layout(n: usize, cx: f64, cy: f64, radius: f64) -> Vec<NetworkNode> {
    (0..n)
        .map(|i| {
            let a = i as f64 / n.max(1) as f64 * std::f64::consts::TAU;
            NetworkNode {
                pos: (cx + radius * a.cos(), cy + radius * a.sin()),
                radius: 9.0,
                color: Col::from_hex_str("#62E3C4"),
                label: Some(format!("{i}")),
            }
        })
        .collect()
}

/// Simple deterministic spring/repulsion layout inside `rect` (Fruchterman–
/// Reingold style, `iterations` passes, seeded initial positions).
pub fn spring_layout(
    n: usize,
    edges: &[(usize, usize)],
    rect: Rect,
    iterations: usize,
    seed: u64,
) -> Vec<NetworkNode> {
    if n == 0 {
        return Vec::new();
    }
    let mut rng = Rng::new(seed.max(1));
    let mut pos: Vec<(f64, f64)> = (0..n)
        .map(|_| {
            (
                rect.x + (0.1 + 0.8 * rng.f()) * rect.w,
                rect.y + (0.1 + 0.8 * rng.f()) * rect.h,
            )
        })
        .collect();
    let k = (rect.w * rect.h / n as f64).sqrt() * 0.55;
    let mut disp = vec![(0.0, 0.0); n];
    for iter in 0..iterations.max(1) {
        disp.fill((0.0, 0.0));
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = pos[i].0 - pos[j].0;
                let dy = pos[i].1 - pos[j].1;
                let dist = (dx * dx + dy * dy).sqrt().max(0.01);
                let rep = k * k / dist;
                let ux = dx / dist;
                let uy = dy / dist;
                disp[i].0 += ux * rep;
                disp[i].1 += uy * rep;
                disp[j].0 -= ux * rep;
                disp[j].1 -= uy * rep;
            }
        }
        for &(a, b) in edges {
            if a >= n || b >= n || a == b {
                continue;
            }
            let dx = pos[a].0 - pos[b].0;
            let dy = pos[a].1 - pos[b].1;
            let dist = (dx * dx + dy * dy).sqrt().max(0.01);
            let att = dist * dist / k.max(0.01);
            let ux = dx / dist;
            let uy = dy / dist;
            disp[a].0 -= ux * att;
            disp[a].1 -= uy * att;
            disp[b].0 += ux * att;
            disp[b].1 += uy * att;
        }
        let temp = rect.w.max(rect.h) * 0.12 * (1.0 - iter as f64 / iterations.max(1) as f64);
        for i in 0..n {
            let d = (disp[i].0 * disp[i].0 + disp[i].1 * disp[i].1)
                .sqrt()
                .max(1e-9);
            let step = d.min(temp.max(0.01));
            pos[i].0 = (pos[i].0 + disp[i].0 / d * step).clamp(rect.x + 10.0, rect.right() - 10.0);
            pos[i].1 = (pos[i].1 + disp[i].1 / d * step).clamp(rect.y + 10.0, rect.bottom() - 10.0);
        }
    }
    pos.into_iter()
        .enumerate()
        .map(|(i, p)| NetworkNode {
            pos: p,
            radius: 9.0,
            color: Col::from_hex_str("#7AA7FF"),
            label: Some(format!("{i}")),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use mathnx_gfx::c;

    #[test]
    fn network_layout_and_render() {
        let nodes = circular_layout(5, 100.0, 100.0, 60.0);
        assert_eq!(nodes.len(), 5);
        let (x0, y0, x1, y1) = NetworkView::new(nodes.clone()).bounding_box();
        assert!(x1 > x0 && y1 > y0);
        let mut view = NetworkView::new(nodes);
        view.background = Some(c(0x0C1418));
        view.node_outline = Some(c(0x62E3C4));
        view.add_edge(0, 1, 2.0, c(0xFFC15E));
        view.add_directed_edge(1, 2, 1.5, c(0xFF7A62));
        view.edges.push(NetworkEdge {
            a: 0,
            b: 99,
            width: 1.0,
            color: c(0xFFFFFF),
            directed: false,
            weight: 1.0,
        });
        let mut p = Painter::new();
        p.begin(220.0, 220.0);
        view.render(&mut p, &PlotTheme::dark());
        p.finish();
        assert!(p.cmds.chunks(12).any(|cmd| cmd[0] == mathnx_gfx::KIND_LINE));
        assert!(p
            .cmds
            .chunks(12)
            .any(|cmd| cmd[0] == mathnx_gfx::KIND_SHAPE));
        assert!(p.cmds.chunks(12).any(|cmd| cmd[0] == mathnx_gfx::KIND_POLY));
        assert!(p.cmds.chunks(12).any(|cmd| cmd[0] == mathnx_gfx::KIND_TEXT));

        let laid = spring_layout(
            8,
            &[
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 0),
                (4, 5),
                (5, 6),
                (6, 7),
                (7, 4),
                (0, 4),
            ],
            Rect::new(10.0, 10.0, 300.0, 200.0),
            30,
            42,
        );
        assert_eq!(laid.len(), 8);
        assert!(laid.iter().all(|n| n.pos.0 >= 10.0 && n.pos.0 <= 310.0));
        assert_eq!(
            spring_layout(0, &[], Rect::new(0.0, 0.0, 1.0, 1.0), 2, 1).len(),
            0
        );
    }
}
