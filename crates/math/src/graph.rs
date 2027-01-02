//! Small graph algorithms on dense integer node ids: BFS/DFS, Dijkstra,
//! connected components, topological sort and minimum spanning tree.
//!
//! # Example
//! ```
//! use mathnx_math::graph::Graph;
//!
//! let mut g = Graph::new(4, false);
//! g.add_edge(0, 1, 1.0);
//! g.add_edge(1, 2, 2.0);
//! g.add_edge(0, 2, 5.0);
//! let (dist, path) = g.dijkstra(0, 2).unwrap();
//! assert!((dist - 3.0).abs() < 1e-12);
//! assert_eq!(path, vec![0, 1, 2]);
//! ```

use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub to: usize,
    pub weight: f64,
}

/// Adjacency-list graph with optional edge weights.
#[derive(Clone, Debug)]
pub struct Graph {
    pub nodes: usize,
    pub directed: bool,
    adjacency: Vec<Vec<Edge>>,
}

impl Graph {
    pub fn new(nodes: usize, directed: bool) -> Self {
        Self {
            nodes,
            directed,
            adjacency: vec![Vec::new(); nodes],
        }
    }
    pub fn add_edge(&mut self, from: usize, to: usize, weight: f64) {
        if from >= self.nodes || to >= self.nodes {
            return;
        }
        self.adjacency[from].push(Edge { to, weight });
        if !self.directed && from != to {
            self.adjacency[to].push(Edge { to: from, weight });
        }
    }
    pub fn neighbors(&self, node: usize) -> &[Edge] {
        self.adjacency
            .get(node)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }
    pub fn degree(&self, node: usize) -> usize {
        self.neighbors(node).len()
    }
    pub fn edge_count(&self) -> usize {
        let total: usize = self.adjacency.iter().map(|v| v.len()).sum();
        if self.directed {
            total
        } else {
            total / 2
        }
    }
    pub fn clear(&mut self) {
        for row in &mut self.adjacency {
            row.clear();
        }
    }

    /// Breadth-first traversal order and optional predecessor map.
    pub fn bfs(&self, start: usize) -> Vec<usize> {
        if start >= self.nodes {
            return Vec::new();
        }
        let mut seen = vec![false; self.nodes];
        let mut order = Vec::new();
        let mut queue = VecDeque::new();
        seen[start] = true;
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            order.push(u);
            for e in self.neighbors(u) {
                if !seen[e.to] {
                    seen[e.to] = true;
                    queue.push_back(e.to);
                }
            }
        }
        order
    }

    /// Depth-first preorder traversal.
    pub fn dfs(&self, start: usize) -> Vec<usize> {
        if start >= self.nodes {
            return Vec::new();
        }
        let mut seen = vec![false; self.nodes];
        let mut order = Vec::new();
        let mut stack = vec![start];
        while let Some(u) = stack.pop() {
            if seen[u] {
                continue;
            }
            seen[u] = true;
            order.push(u);
            for e in self.neighbors(u).iter().rev() {
                if !seen[e.to] {
                    stack.push(e.to);
                }
            }
        }
        order
    }

    /// Shortest unweighted path from `start` to `goal`.
    pub fn shortest_path_unweighted(&self, start: usize, goal: usize) -> Option<Vec<usize>> {
        if start >= self.nodes || goal >= self.nodes {
            return None;
        }
        if start == goal {
            return Some(vec![start]);
        }
        let mut parent = vec![usize::MAX; self.nodes];
        let mut seen = vec![false; self.nodes];
        let mut queue = VecDeque::new();
        seen[start] = true;
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            for e in self.neighbors(u) {
                if !seen[e.to] {
                    seen[e.to] = true;
                    parent[e.to] = u;
                    if e.to == goal {
                        return Some(reconstruct(&parent, start, goal));
                    }
                    queue.push_back(e.to);
                }
            }
        }
        None
    }

    /// Dijkstra shortest path with non-negative weights; returns distance + path.
    pub fn dijkstra(&self, start: usize, goal: usize) -> Option<(f64, Vec<usize>)> {
        if start >= self.nodes || goal >= self.nodes {
            return None;
        }
        let mut dist = vec![f64::INFINITY; self.nodes];
        let mut parent = vec![usize::MAX; self.nodes];
        let mut heap = BinaryHeap::new();
        dist[start] = 0.0;
        heap.push(State {
            cost: 0.0,
            node: start,
        });
        while let Some(State { cost, node }) = heap.pop() {
            if cost > dist[node] + 1e-15 {
                continue;
            }
            if node == goal {
                return Some((dist[goal], reconstruct(&parent, start, goal)));
            }
            for e in self.neighbors(node) {
                if e.weight < 0.0 || !e.weight.is_finite() {
                    continue;
                }
                let next = cost + e.weight;
                if next + 1e-15 < dist[e.to] {
                    dist[e.to] = next;
                    parent[e.to] = node;
                    heap.push(State {
                        cost: next,
                        node: e.to,
                    });
                }
            }
        }
        None
    }

    /// Connected components (weakly connected for directed graphs).
    pub fn connected_components(&self) -> Vec<Vec<usize>> {
        let undirected = self.undirected_adjacency();
        let mut seen = vec![false; self.nodes];
        let mut components = Vec::new();
        for start in 0..self.nodes {
            if seen[start] {
                continue;
            }
            let mut comp = Vec::new();
            let mut stack = vec![start];
            seen[start] = true;
            while let Some(u) = stack.pop() {
                comp.push(u);
                for &v in &undirected[u] {
                    if !seen[v] {
                        seen[v] = true;
                        stack.push(v);
                    }
                }
            }
            comp.sort_unstable();
            components.push(comp);
        }
        components
    }

    fn undirected_adjacency(&self) -> Vec<Vec<usize>> {
        let mut adj = vec![Vec::new(); self.nodes];
        for u in 0..self.nodes {
            for e in self.neighbors(u) {
                adj[u].push(e.to);
                if !self.directed {
                    adj[e.to].push(u);
                }
            }
        }
        adj
    }

    /// Kahn topological ordering; returns `None` when a cycle exists.
    pub fn topological_sort(&self) -> Option<Vec<usize>> {
        let mut indeg = vec![0usize; self.nodes];
        for u in 0..self.nodes {
            for e in self.neighbors(u) {
                indeg[e.to] += 1;
            }
        }
        let mut queue: VecDeque<usize> = (0..self.nodes).filter(|&i| indeg[i] == 0).collect();
        let mut order = Vec::with_capacity(self.nodes);
        while let Some(u) = queue.pop_front() {
            order.push(u);
            for e in self.neighbors(u) {
                indeg[e.to] = indeg[e.to].saturating_sub(1);
                if indeg[e.to] == 0 {
                    queue.push_back(e.to);
                }
            }
        }
        if order.len() == self.nodes {
            Some(order)
        } else {
            None
        }
    }

    /// Kruskal minimum spanning forest; returns edges `(u, v, weight)`.
    pub fn minimum_spanning_tree(&self) -> Vec<(usize, usize, f64)> {
        let mut edges = Vec::new();
        for u in 0..self.nodes {
            for e in self.neighbors(u) {
                let (a, b) = if self.directed {
                    (u, e.to)
                } else if u <= e.to {
                    (u, e.to)
                } else {
                    (e.to, u)
                };
                if self.directed || u <= e.to {
                    edges.push((a, b, e.weight));
                }
            }
        }
        edges.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(Ordering::Equal));
        let mut parent: Vec<usize> = (0..self.nodes).collect();
        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }
        let mut out = Vec::new();
        for (u, v, w) in edges {
            if !w.is_finite() || w < 0.0 {
                continue;
            }
            let ru = find(&mut parent, u);
            let rv = find(&mut parent, v);
            if ru != rv {
                parent[ru] = rv;
                out.push((u, v, w));
            }
        }
        out
    }

    /// Adjacency matrix as `Vec<Vec<f64>>` (`0.0` for no edge).
    pub fn adjacency_matrix(&self) -> Vec<Vec<f64>> {
        let mut m = vec![vec![0.0; self.nodes]; self.nodes];
        for u in 0..self.nodes {
            for e in self.neighbors(u) {
                m[u][e.to] = e.weight;
            }
        }
        m
    }

    /// PageRank-style stationary distribution for a simple directed/undirected
    /// graph using power iteration (deterministic initial vector).
    pub fn pagerank(&self, damping: f64, iterations: usize) -> Vec<f64> {
        if self.nodes == 0 {
            return Vec::new();
        }
        let d = damping.clamp(0.0, 0.999);
        let mut rank = vec![1.0 / self.nodes as f64; self.nodes];
        for _ in 0..iterations {
            let mut next = vec![(1.0 - d) / self.nodes as f64; self.nodes];
            let mut dangling = 0.0;
            for u in 0..self.nodes {
                let deg = self.degree(u);
                if deg == 0 || self.directed {
                    if deg == 0 {
                        dangling += rank[u];
                    } else {
                        let share = d * rank[u] / deg as f64;
                        for e in self.neighbors(u) {
                            next[e.to] += share;
                        }
                    }
                } else {
                    let share = d * rank[u] / deg as f64;
                    for e in self.neighbors(u) {
                        next[e.to] += share;
                    }
                }
            }
            let base = d * dangling / self.nodes as f64;
            for v in &mut next {
                *v += base;
            }
            rank = next;
        }
        rank
    }
}

fn reconstruct(parent: &[usize], start: usize, goal: usize) -> Vec<usize> {
    let mut path = vec![goal];
    let mut cur = goal;
    while cur != start {
        let p = parent[cur];
        if p == usize::MAX {
            break;
        }
        path.push(p);
        cur = p;
    }
    path.reverse();
    path
}

#[derive(Clone, Copy, Debug)]
struct State {
    cost: f64,
    node: usize,
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost && self.node == other.node
    }
}
impl Eq for State {}
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // Min-heap by cost.
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(Ordering::Equal)
            .then_with(|| other.node.cmp(&self.node))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn traversal_and_shortest_paths() {
        let mut g = Graph::new(5, false);
        g.add_edge(0, 1, 1.0);
        g.add_edge(1, 2, 2.0);
        g.add_edge(0, 2, 5.0);
        g.add_edge(2, 3, 1.0);
        assert_eq!(g.edge_count(), 4);
        let bfs = g.bfs(0);
        assert_eq!(bfs[0], 0);
        assert_eq!(bfs.len(), 4);
        let dfs = g.dfs(0);
        assert_eq!(dfs.len(), 4);
        assert_eq!(g.shortest_path_unweighted(0, 3), Some(vec![0, 2, 3]));
        let (dist, path) = g.dijkstra(0, 3).unwrap();
        assert!(close(dist, 4.0));
        assert_eq!(path, vec![0, 1, 2, 3]);
        assert!(g.dijkstra(0, 4).is_none());
        assert_eq!(g.connected_components(), vec![vec![0, 1, 2, 3], vec![4]]);
        let mst = g.minimum_spanning_tree();
        assert_eq!(mst.len(), 3);
        assert!(close(mst.iter().map(|e| e.2).sum::<f64>(), 4.0));
        assert_eq!(g.adjacency_matrix()[0][2], 5.0);
    }

    #[test]
    fn directed_topological_and_pagerank() {
        let mut dag = Graph::new(6, true);
        dag.add_edge(0, 1, 1.0);
        dag.add_edge(0, 2, 1.0);
        dag.add_edge(1, 3, 1.0);
        dag.add_edge(2, 3, 1.0);
        dag.add_edge(3, 4, 1.0);
        dag.add_edge(2, 5, 1.0);
        let order = dag.topological_sort().unwrap();
        assert_eq!(order.len(), 6);
        let pos: Vec<usize> = (0..6)
            .map(|n| order.iter().position(|&x| x == n).unwrap())
            .collect();
        for u in 0..6 {
            for e in dag.neighbors(u) {
                assert!(pos[u] < pos[e.to]);
            }
        }
        let rank = dag.pagerank(0.85, 40);
        assert!(rank.iter().all(|v| v.is_finite() && *v >= 0.0));
        assert!((rank.iter().sum::<f64>() - 1.0).abs() < 1e-6);
        let mut cyclic = Graph::new(3, true);
        cyclic.add_edge(0, 1, 1.0);
        cyclic.add_edge(1, 2, 1.0);
        cyclic.add_edge(2, 0, 1.0);
        assert!(cyclic.topological_sort().is_none());
    }
}
