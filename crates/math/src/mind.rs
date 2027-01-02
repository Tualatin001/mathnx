//! Text-completion tree and PCA helpers for the "mind" visualization.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct MindNode {
    pub text: String,
    pub word: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    /// Number of words in this prefix.
    pub depth: usize,
    /// Number of nodes in this subtree (including itself).
    pub n_down: usize,
    pub pca: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct MindTree {
    pub start: String,
    pub nodes: Vec<MindNode>,
    pub max_len: usize,
}

impl MindTree {
    /// Build a prefix tree from `(text, pca)` pairs. Missing ancestor prefixes are
    /// created automatically with a zero PCA position.
    pub fn build(start: &str, entries: &[(String, [f32; 3])]) -> Self {
        let mut nodes: Vec<MindNode> = Vec::new();
        let mut by_text: HashMap<String, usize> = HashMap::new();

        // Sort by word count so parents are usually created first.
        let mut order: Vec<usize> = (0..entries.len()).collect();
        order.sort_by_key(|&i| entries[i].0.split_whitespace().count());

        for idx in order {
            let (text, pca) = &entries[idx];
            let clean = text.trim();
            if clean.is_empty() {
                continue;
            }
            Self::ensure_node(clean, *pca, &mut nodes, &mut by_text);
        }
        if !start.trim().is_empty() {
            Self::ensure_node(start.trim(), [0.0; 3], &mut nodes, &mut by_text);
        }
        Self::recompute_counts(&mut nodes);
        let max_len = nodes
            .iter()
            .map(|n| n.text.chars().count())
            .max()
            .unwrap_or(1)
            .max(1);
        Self {
            start: start.to_string(),
            nodes,
            max_len,
        }
    }

    fn ensure_node(
        text: &str,
        pca: [f32; 3],
        nodes: &mut Vec<MindNode>,
        by_text: &mut HashMap<String, usize>,
    ) -> usize {
        if let Some(&i) = by_text.get(text) {
            return i;
        }
        let words: Vec<&str> = text.split_whitespace().collect();
        let depth = words.len().max(1);
        let word = words.last().copied().unwrap_or("").to_string();
        let parent_idx = if words.len() > 1 {
            let parent_text = words[..words.len() - 1].join(" ");
            let p = Self::ensure_node(&parent_text, [0.0; 3], nodes, by_text);
            Some(p)
        } else {
            None
        };
        let idx = nodes.len();
        nodes.push(MindNode {
            text: text.to_string(),
            word,
            parent: parent_idx,
            children: Vec::new(),
            depth,
            n_down: 1,
            pca,
        });
        by_text.insert(text.to_string(), idx);
        if let Some(p) = parent_idx {
            nodes[p].children.push(idx);
        }
        idx
    }

    fn recompute_counts(nodes: &mut [MindNode]) {
        let len = nodes.len();
        for n in nodes.iter_mut() {
            n.n_down = 1;
            n.children.retain(|&c| c < len);
        }
        // Iterate from deepest to shallowest: add each node's count to its parent.
        let mut order: Vec<usize> = (0..nodes.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(nodes[i].depth));
        for i in order {
            if let Some(p) = nodes[i].parent {
                let c = nodes[i].n_down;
                nodes[p].n_down += c;
            }
        }
    }

    pub fn root(&self) -> Option<usize> {
        self.nodes.iter().position(|n| n.parent.is_none())
    }

    /// Path from the root down to `idx` (inclusive).
    pub fn path_to_root(&self, idx: usize) -> Vec<usize> {
        let mut path = Vec::new();
        let mut cur = Some(idx);
        while let Some(i) = cur {
            path.push(i);
            cur = self.nodes[i].parent;
        }
        path.reverse();
        path
    }

    /// All descendant indices of `idx` (excluding itself), depth-first.
    pub fn descendants(&self, idx: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack: Vec<usize> = self.nodes[idx].children.iter().rev().copied().collect();
        while let Some(i) = stack.pop() {
            out.push(i);
            for &c in self.nodes[i].children.iter().rev() {
                stack.push(c);
            }
        }
        out
    }

    /// Sample a continuation after `idx` using temperature-scaled child counts.
    pub fn sample_completion(&self, idx: usize, temperature: f64, seed: &mut u64) -> String {
        let mut parts: Vec<&str> = Vec::new();
        let mut cur = idx;
        let temp = temperature.clamp(0.05, 4.0);
        let mut guard = 0;
        while !self.nodes[cur].children.is_empty() && guard < 128 {
            guard += 1;
            let children = &self.nodes[cur].children;
            let mut weights: Vec<f64> = children
                .iter()
                .map(|&c| (self.nodes[c].n_down as f64).powf(1.0 / temp))
                .collect();
            let sum: f64 = weights.iter().sum();
            if sum <= 0.0 {
                break;
            }
            *seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let r = ((*seed >> 11) as f64 / (1u64 << 53) as f64) * sum;
            let mut acc = 0.0;
            let mut chosen = *children.last().unwrap();
            for (i, &c) in children.iter().enumerate() {
                acc += weights[i];
                if r <= acc {
                    chosen = c;
                    weights.clear();
                    break;
                }
            }
            parts.push(self.nodes[chosen].word.as_str());
            cur = chosen;
        }
        parts.join(" ")
    }
}

/// Fit `k` principal axes of a set of equal-length points using power iteration
/// with deflation (covariance operator, not explicitly materialised).
pub fn pca_fit(points: &[Vec<f64>], k: usize) -> Vec<Vec<f64>> {
    if points.is_empty() {
        return Vec::new();
    }
    let n = points.len();
    let d = points[0].len();
    let mean: Vec<f64> = (0..d)
        .map(|j| points.iter().map(|p| p[j]).sum::<f64>() / n as f64)
        .collect();
    let centered: Vec<Vec<f64>> = points
        .iter()
        .map(|p| (0..d).map(|j| p[j] - mean[j]).collect())
        .collect();

    let mut axes: Vec<Vec<f64>> = Vec::new();
    let mut state: u64 = 0x9E3779B97F4A7C15;
    for _ in 0..k {
        let mut v = vec![0.0f64; d];
        for val in v.iter_mut() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *val = ((state >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0;
        }
        // Orthonormalise the starting vector.
        for axis in &axes {
            let dot: f64 = v.iter().zip(axis.iter()).map(|(a, b)| a * b).sum();
            for j in 0..d {
                v[j] -= dot * axis[j];
            }
        }
        let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        if norm > 1e-12 {
            for x in v.iter_mut() {
                *x /= norm;
            }
        } else {
            v[0] = 1.0;
        }
        for _iter in 0..120 {
            // w = X^T (X v) / (n-1)
            let mut w = vec![0.0f64; d];
            for p in &centered {
                let dot: f64 = p.iter().zip(v.iter()).map(|(a, b)| a * b).sum();
                for j in 0..d {
                    w[j] += dot * p[j];
                }
            }
            // Orthonormalise against previous axes.
            for axis in &axes {
                let dot: f64 = w.iter().zip(axis.iter()).map(|(a, b)| a * b).sum();
                for j in 0..d {
                    w[j] -= dot * axis[j];
                }
            }
            let norm = w.iter().map(|x| x * x).sum::<f64>().sqrt();
            if norm <= 1e-14 {
                break;
            }
            for x in w.iter_mut() {
                *x /= norm;
            }
            let align: f64 = w
                .iter()
                .zip(v.iter())
                .map(|(a, b)| a * b)
                .sum::<f64>()
                .abs();
            v = w;
            if align > 1.0 - 1e-10 {
                break;
            }
        }
        axes.push(v);
    }
    axes
}

pub fn pca_project(points: &[Vec<f64>], axes: &[Vec<f64>]) -> Vec<[f64; 3]> {
    let mut out = Vec::with_capacity(points.len());
    for p in points {
        let mut coords = [0.0f64; 3];
        for (a, axis) in axes.iter().take(3).enumerate() {
            coords[a] = p.iter().zip(axis.iter()).map(|(x, y)| x * y).sum();
        }
        out.push(coords);
    }
    // If fewer than 3 axes, remaining coordinates are zero.
    if axes.len() < 3 {
        // projections with missing axes are already 0; no-op
    }
    out.iter().map(|c| [c[0], c[1], c[2]]).collect()
}

/// Project a single point onto the first 3 axes.
pub fn pca_project_one(point: &[f64], axes: &[Vec<f64>]) -> [f64; 3] {
    let mut out = [0.0f64; 3];
    for (a, axis) in axes.iter().take(3).enumerate() {
        out[a] = point.iter().zip(axis.iter()).map(|(x, y)| x * y).sum();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_tree_counts_and_path() {
        let entries = vec![
            ("Intelligence".to_string(), [0.0; 3]),
            ("Intelligence is".to_string(), [1.0, 0.0, 0.0]),
            ("Intelligence is the".to_string(), [2.0, 0.0, 0.0]),
            ("Intelligence is a".to_string(), [3.0, 0.0, 0.0]),
        ];
        let tree = MindTree::build("Intelligence", &entries);
        assert_eq!(tree.nodes.len(), 4);
        let root = tree.root().unwrap();
        assert_eq!(tree.nodes[root].n_down, 4);
        let the = tree
            .nodes
            .iter()
            .position(|n| n.text.ends_with("the"))
            .unwrap();
        assert_eq!(tree.path_to_root(the).len(), 3);
        assert_eq!(tree.descendants(root).len(), 3);
        let mut seed = 42u64;
        let mut s = tree.sample_completion(root, 1.6, &mut seed);
        if !s.starts_with("is") {
            s = tree.sample_completion(root, 1.6, &mut seed);
        }
        assert!(s.starts_with("is "), "sample={s}");
    }

    #[test]
    fn pca_recovers_dominant_direction() {
        // Points mostly along e1 with a smaller e2 component.
        let points: Vec<Vec<f64>> = (0..50)
            .map(|i| {
                let t = (i as f64 - 25.0) / 25.0;
                let u = ((i * 7) % 11) as f64 / 11.0 - 0.5;
                vec![t * 10.0 + u * 0.1, t * 0.5 + u * 2.0, u * 0.3, 0.0, 0.0]
            })
            .collect();
        let axes = pca_fit(&points, 3);
        assert_eq!(axes.len(), 3);
        assert!(
            axes[0][0].abs() > 0.95,
            "first axis {axis:?}",
            axis = axes[0]
        );
        // Axes orthonormal.
        let d12: f64 = axes[0].iter().zip(axes[1].iter()).map(|(a, b)| a * b).sum();
        assert!(d12.abs() < 1e-6);
    }

    #[test]
    fn pca_projection_preserves_1d_ordering() {
        let pts: Vec<Vec<f64>> = (-10..=10).map(|i| vec![i as f64, 0.0, 0.0, 0.0]).collect();
        let axes = pca_fit(&pts, 2);
        let proj = pca_project(&pts, &axes);
        let first_diff = proj[1][0] - proj[0][0];
        let last_diff = proj[20][0] - proj[19][0];
        assert!(
            first_diff * last_diff > 0.0,
            "projections must be monotonic"
        );
    }
}
