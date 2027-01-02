#![allow(clippy::all)]
//! MathNX pure-Rust simulation core: 18 KINETICA computational-physics models
//! (MIT licensed, see LICENSE-KINETICA) plus two MathViz world simulations
//! (lattice explorer and Prisoner's Kaleidoscope). All 20 models run
//! deterministically in native Rust with no browser or script runtime.
mod catalog;
pub mod models;

pub use catalog::{ActionDef, ModelMeta, ParamDef, PresetDef};
pub use models::{Metric, Sim};

use mathnx_gfx::*;

pub const SCOPE_CAP: usize = 220;

#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub x: f64,
    pub y: f64,
    pub px: f64,
    pub py: f64,
    pub dx: f64,
    pub dy: f64,
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    pub inside: bool,
    pub wheel: f64,
}

impl Default for Input {
    fn default() -> Self {
        Input {
            x: -9999.0,
            y: -9999.0,
            px: -9999.0,
            py: -9999.0,
            dx: 0.0,
            dy: 0.0,
            down: false,
            pressed: false,
            released: false,
            inside: false,
            wheel: 0.0,
        }
    }
}

pub fn catalog() -> Vec<ModelMeta> {
    catalog::catalog()
}

pub fn catalog_yaml() -> String {
    catalog::catalog_yaml()
}

pub fn catalog_json() -> String {
    catalog::catalog_json()
}

pub fn model_by_id(id: &str) -> Option<ModelMeta> {
    catalog::catalog().into_iter().find(|m| m.id == id)
}

pub fn model_at(index: usize) -> Option<ModelMeta> {
    catalog::catalog().into_iter().nth(index)
}

pub fn draw_scope_panel(
    p: &mut Painter,
    hist: &[std::collections::VecDeque<f64>],
    scope_lo: &mut f64,
    scope_hi: &mut f64,
    scope_init: &mut bool,
    accent_hex: &str,
    w: f64,
    h: f64,
) {
    use std::collections::VecDeque;
    let pad_l = 4.0;
    let pad_r = 10.0;
    let pad_t = 7.0;
    let pad_b = 7.0;
    let iw = (w - pad_l - pad_r).max(1.0);
    let ih = (h - pad_t - pad_b).max(1.0);
    for k in 0..=4 {
        let y = pad_t + ih * k as f64 / 4.0;
        p.line(pad_l, y, pad_l + iw, y, ca(0xFFFFFF, 0.055), 1.0);
    }
    for k in 0..=6 {
        let x = pad_l + iw * k as f64 / 6.0;
        p.line(x, pad_t, x, pad_t + ih, ca(0xFFFFFF, 0.055), 1.0);
    }
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for q in hist {
        for &v in q {
            if v.is_finite() {
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        lo = 0.0;
        hi = 1.0;
    }
    if hi - lo < 1e-7 {
        let c = 0.5 * (hi + lo);
        lo = c - 1.0;
        hi = c + 1.0;
    }
    let pad = (hi - lo) * 0.16;
    let tlo = lo - pad;
    let thi = hi + pad;
    if !*scope_init {
        *scope_lo = tlo;
        *scope_hi = thi;
        *scope_init = true;
    } else {
        *scope_lo += (tlo - *scope_lo) * 0.10;
        *scope_hi += (thi - *scope_hi) * 0.10;
    }
    let slo = *scope_lo;
    let shi = (*scope_hi - *scope_lo).abs().max(1e-9) + *scope_lo;
    let y_of = |v: f64| -> f64 { pad_t + (1.0 - ((v - slo) / (shi - slo)).clamp(-0.1, 1.1)) * ih };
    let x_of = |i: usize| -> f64 { pad_l + i as f64 / (SCOPE_CAP - 1) as f64 * iw };
    let accent = Col::from_hex_str(accent_hex);
    let colors = [accent, c(0xFF7A62)];
    if slo < 0.0 && shi > 0.0 {
        let y0 = y_of(0.0);
        p.dashed_line(pad_l, y0, pad_l + iw, y0, ca(0xFFFFFF, 0.10), 1.0, 2.0, 4.0);
    }
    let n_ch = hist.len().min(2);
    let base_y = pad_t + ih;
    let mut pts: Vec<(f64, f64)> = Vec::with_capacity(SCOPE_CAP);
    let mut fill_pts: Vec<(f64, f64)> = Vec::with_capacity(SCOPE_CAP + 2);
    for (ch, q) in hist.iter().enumerate().take(n_ch) {
        if q.len() < 2 {
            continue;
        }
        let col = colors[ch];
        let offset = SCOPE_CAP - q.len();
        fill_pts.clear();
        fill_pts.push((x_of(offset), base_y));
        for (i, &v) in q.iter().enumerate() {
            fill_pts.push((x_of(offset + i), y_of(v)));
        }
        fill_pts.push((x_of(offset + q.len() - 1), base_y));
        p.fill_poly_vgrad(&fill_pts, col.with_a(0.20), col.with_a(0.04));
    }
    for (ch, q) in hist.iter().enumerate().take(n_ch) {
        if q.len() < 2 {
            continue;
        }
        let col = colors[ch];
        let offset = SCOPE_CAP - q.len();
        pts.clear();
        for (i, &v) in q.iter().enumerate() {
            pts.push((x_of(offset + i), y_of(v)));
        }
        for seg in pts.windows(2) {
            p.soft_line(
                seg[0].0,
                seg[0].1,
                seg[1].0,
                seg[1].1,
                col.with_a(0.13),
                5.0,
            );
        }
        p.polyline(&pts, col.with_a(0.95), 1.9);
    }
    for (ch, q) in hist.iter().enumerate().take(n_ch) {
        if q.is_empty() {
            continue;
        }
        let col = colors[ch];
        let offset = SCOPE_CAP - q.len();
        let (hx, hy) = (x_of(offset + q.len() - 1), y_of(*q.back().unwrap()));
        p.glow(hx, hy, 12.0, col.with_a(0.45));
        p.fill_circle(hx, hy, 2.7, Col::white());
    }
    let fade = c(0x0C141F);
    p.fill_rrect_hgrad(
        pad_l,
        pad_t,
        22.0,
        ih,
        0.0,
        fade.with_a(0.85),
        fade.with_a(0.0),
    );
    let _ = VecDeque::<f64>::new();
}
