//! 7 Sets Venn Diagram - spinnable seven-set mandala with 128 colour regions
//! (port of the original moebio.com SVG geometry and physics-free viewer).
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, Layout, Pos2, Rect, Sense, Shape as EguiShape, Stroke, Vec2};
use mathnx_math::config;
use std::f64::consts::{PI, TAU};

fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (u8, u8, u8) {
    let h = (h.rem_euclid(1.0)) * 6.0;
    let i = h.floor();
    let f = h - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match i as i32 % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    ((r * 255.0).round() as u8, (g * 255.0).round() as u8, (b * 255.0).round() as u8)
}

const PIECES_SVG: &str = include_str!("../../../../../assets/mathviz/sevensets/pieces.svg");
const SETS_SVG: &str = include_str!("../../../../../assets/mathviz/sevensets/sets.svg");
const CENTERS_SVG: &str = include_str!("../../../../../assets/mathviz/sevensets/centers.svg");
const COLOR_NAMES_CSV: &str = include_str!("../../../../../assets/mathviz/sevensets/colorsNames.csv");

#[derive(Clone, Copy, Debug, PartialEq)]
struct P {
    x: f64,
    y: f64,
}

impl P {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    fn add(self, o: P) -> P {
        P::new(self.x + o.x, self.y + o.y)
    }
    fn rot(self, angle: f64) -> P {
        let (s, c) = angle.sin_cos();
        P::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }
}

#[derive(Clone, Debug)]
enum Seg {
    Line(P),
    Cubic(P, P, P),
}

#[derive(Clone, Debug)]
struct SubPath {
    start: P,
    segs: Vec<Seg>,
    flat: Vec<P>,
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
}

#[derive(Clone, Debug)]
struct Shape {
    subpaths: Vec<SubPath>,
}

impl Shape {
    fn contains(&self, p: P) -> bool {
        let mut inside = false;
        for sp in &self.subpaths {
            if p.x < sp.min_x || p.x > sp.max_x || p.y < sp.min_y || p.y > sp.max_y {
                continue;
            }
            if point_in_poly(&sp.flat, p) {
                inside = !inside;
            }
        }
        inside
    }
}

fn point_in_poly(poly: &[P], p: P) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let a = poly[i];
        let b = poly[j];
        if ((a.y > p.y) != (b.y > p.y))
            && (p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x)
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn flatten_subpath(start: P, segs: &[Seg]) -> Vec<P> {
    let mut pts = Vec::new();
    pts.push(start);
    let mut cur = start;
    for seg in segs {
        match seg {
            Seg::Line(p) => {
                pts.push(*p);
                cur = *p;
            }
            Seg::Cubic(c1, c2, end) => {
                let steps = 10;
                for k in 1..=steps {
                    let t = k as f64 / steps as f64;
                    let mt = 1.0 - t;
                    let x = mt * mt * mt * cur.x
                        + 3.0 * mt * mt * t * c1.x
                        + 3.0 * mt * t * t * c2.x
                        + t * t * t * end.x;
                    let y = mt * mt * mt * cur.y
                        + 3.0 * mt * mt * t * c1.y
                        + 3.0 * mt * t * t * c2.y
                        + t * t * t * end.y;
                    if k == steps {
                        pts.push(*end);
                    } else {
                        pts.push(P::new(x, y));
                    }
                }
                cur = *end;
            }
        }
    }
    pts
}

fn parse_svg_shapes(svg: &str) -> Vec<Shape> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(pos) = rest.find("<path") {
        rest = &rest[pos + 5..];
        let end_tag = rest.find('>').unwrap_or(rest.len());
        let tag = &rest[..end_tag];
        if let Some(dpos) = tag.find("d=\"") {
            let after = &tag[dpos + 3..];
            if let Some(q) = after.find('"') {
                let d = &after[..q];
                if let Some(shape) = parse_path(d) {
                    out.push(shape);
                }
            }
        }
        rest = &rest[end_tag..];
    }
    out
}

fn parse_path(d: &str) -> Option<Shape> {
    let chars: Vec<char> = d.chars().collect();
    let mut i = 0usize;
    let n = chars.len();
    let skip_sep = |i: &mut usize| {
        while *i < n && (chars[*i].is_whitespace() || chars[*i] == ',') {
            *i += 1;
        }
    };
    let read_num = |i: &mut usize| -> Option<f64> {
        while *i < n && (chars[*i].is_whitespace() || chars[*i] == ',') {
            *i += 1;
        }
        if *i >= n {
            return None;
        }
        let start = *i;
        if *i < n && (chars[*i] == '+' || chars[*i] == '-') {
            *i += 1;
        }
        let mut digits = false;
        while *i < n && chars[*i].is_ascii_digit() {
            *i += 1;
            digits = true;
        }
        if *i < n && chars[*i] == '.' {
            *i += 1;
            while *i < n && chars[*i].is_ascii_digit() {
                *i += 1;
                digits = true;
            }
        }
        if !digits {
            *i = start;
            return None;
        }
        if *i < n && (chars[*i] == 'e' || chars[*i] == 'E') {
            let save = *i;
            *i += 1;
            if *i < n && (chars[*i] == '+' || chars[*i] == '-') {
                *i += 1;
            }
            let dstart = *i;
            while *i < n && chars[*i].is_ascii_digit() {
                *i += 1;
            }
            if *i == dstart {
                *i = save;
            }
        }
        let s: String = chars[start..*i].iter().collect();
        s.parse::<f64>().ok()
    };

    let mut subpaths: Vec<SubPath> = Vec::new();
    let mut current_start = P::new(0.0, 0.0);
    let mut cur = current_start;
    let mut segs: Vec<Seg> = Vec::new();
    let mut cmd: Option<char> = None;
    let mut started = false;

    let finish_sub = |subpaths: &mut Vec<SubPath>, start: P, segs: &mut Vec<Seg>| {
        if !segs.is_empty() {
            let flat = flatten_subpath(start, segs);
            let (mut min_x, mut max_x, mut min_y, mut max_y) =
                (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
            for p in &flat {
                min_x = min_x.min(p.x);
                max_x = max_x.max(p.x);
                min_y = min_y.min(p.y);
                max_y = max_y.max(p.y);
            }
            subpaths.push(SubPath {
                start,
                segs: std::mem::take(segs),
                flat,
                min_x,
                max_x,
                min_y,
                max_y,
            });
        }
    };

    skip_sep(&mut i);
    while i < n {
        skip_sep(&mut i);
        if i >= n {
            break;
        }
        let ch = chars[i];
        if ch.is_ascii_alphabetic() {
            cmd = Some(ch);
            i += 1;
            match ch {
                'Z' | 'z' => {
                    // close current subpath
                    if started {
                        segs.push(Seg::Line(current_start));
                        cur = current_start;
                    }
                    continue;
                }
                _ => {}
            }
        }
        let Some(c) = cmd else {
            i += 1;
            continue;
        };
        match c {
            'M' | 'm' => {
                let (Some(x), Some(y)) = (read_num(&mut i), read_num(&mut i)) else {
                    break;
                };
                if started {
                    finish_sub(&mut subpaths, current_start, &mut segs);
                }
                let p = if c == 'm' { cur.add(P::new(x, y)) } else { P::new(x, y) };
                current_start = p;
                cur = p;
                started = true;
                // implicit subsequent lineto commands
                cmd = Some(if c == 'm' { 'l' } else { 'L' });
            }
            'L' | 'l' => {
                let (Some(x), Some(y)) = (read_num(&mut i), read_num(&mut i)) else {
                    break;
                };
                let p = if c == 'l' { cur.add(P::new(x, y)) } else { P::new(x, y) };
                segs.push(Seg::Line(p));
                cur = p;
            }
            'C' | 'c' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    read_num(&mut i),
                    read_num(&mut i),
                    read_num(&mut i),
                    read_num(&mut i),
                    read_num(&mut i),
                    read_num(&mut i),
                ) else {
                    break;
                };
                let (c1, c2, p) = if c == 'c' {
                    (
                        cur.add(P::new(x1, y1)),
                        cur.add(P::new(x2, y2)),
                        cur.add(P::new(x, y)),
                    )
                } else {
                    (P::new(x1, y1), P::new(x2, y2), P::new(x, y))
                };
                segs.push(Seg::Cubic(c1, c2, p));
                cur = p;
            }
            _ => {
                // unsupported command; stop to avoid an infinite loop
                break;
            }
        }
    }
    if started {
        finish_sub(&mut subpaths, current_start, &mut segs);
    }
    if subpaths.is_empty() {
        None
    } else {
        Some(Shape { subpaths })
    }
}

fn parse_centers(svg: &str) -> Vec<P> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(pos) = rest.find("<circle") {
        rest = &rest[pos + 7..];
        let end = match (rest.find("/>"), rest.find('>')) {
            (Some(a), Some(b)) => a.min(b),
            (Some(a), None) => a,
            (None, Some(b)) => b,
            (None, None) => rest.len(),
        };
        let tag = &rest[..end];
        let get_attr = |name: &str| -> Option<f64> {
            let pat = format!("{}=\"", name);
            let p = tag.find(&pat)?;
            let after = &tag[p + pat.len()..];
            let q = after.find('"')?;
            after[..q].parse::<f64>().ok()
        };
        if let (Some(cx), Some(cy)) = (get_attr("cx"), get_attr("cy")) {
            out.push(P::new(cx, cy));
        }
        rest = &rest[end..];
    }
    out
}

fn parse_color_names(csv: &str) -> Vec<(String, [u8; 3])> {
    let mut out = Vec::new();
    for line in csv.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some((name, hex)) = line.split_once(',') {
            let hex = hex.trim().trim_start_matches('#');
            if hex.len() >= 6 {
                if let (Ok(r), Ok(g), Ok(b)) = (
                    u8::from_str_radix(&hex[0..2], 16),
                    u8::from_str_radix(&hex[2..4], 16),
                    u8::from_str_radix(&hex[4..6], 16),
                ) {
                    out.push((name.trim().to_string(), [r, g, b]));
                }
            }
        }
    }
    out
}

fn nearest_color_name(names: &[(String, [u8; 3])], rgb: [u8; 3]) -> String {
    let mut best = "black";
    let mut best_d = f64::INFINITY;
    for (name, c) in names {
        let d = (c[0] as f64 - rgb[0] as f64).powi(2)
            + (c[1] as f64 - rgb[1] as f64).powi(2)
            + (c[2] as f64 - rgb[2] as f64).powi(2);
        if d < best_d {
            best_d = d;
            best = name.as_str();
        }
    }
    best.to_string()
}

struct Piece {
    base_idx: usize,
    rot: f64,
    center: P,
    bin: usize,
    rgb: [u8; 3],
    color_css: String,
    set_colors: Vec<[u8; 3]>,
}

struct Geometry {
    base_pieces: Vec<Shape>,
    sets: Vec<Shape>,
    pieces: Vec<Piece>,
    bin_to_piece: Vec<Option<usize>>, // index bin 0..=127
    set_rgb: Vec<[u8; 3]>,
    set_css: Vec<String>,
    color_names: Vec<(String, [u8; 3])>,
}

fn rgb_css(c: [u8; 3]) -> String {
    format!("rgb({},{},{})", c[0], c[1], c[2])
}

fn load_geometry() -> Geometry {
    let base_pieces = parse_svg_shapes(PIECES_SVG);
    let sets = parse_svg_shapes(SETS_SVG);
    let centers = parse_centers(CENTERS_SVG);
    let color_names = parse_color_names(COLOR_NAMES_CSV);
    let mut set_rgb: Vec<[u8; 3]> = Vec::new();
    for i in 0..7 {
        let (r, g, b) = hsv_to_rgb(i as f64 / 7.0, 1.0, 1.0);
        set_rgb.push([r, g, b]);
    }
    let set_css: Vec<String> = set_rgb.iter().map(|c| rgb_css(*c)).collect();

    let mut pieces: Vec<Piece> = Vec::new();
    // Central piece (path 0), grey, contained in all 7 sets.
    pieces.push(Piece {
        base_idx: 0,
        rot: 0.0,
        center: P::new(0.0, 0.0),
        bin: 127,
        rgb: [123, 123, 123],
        color_css: rgb_css([123, 123, 123]),
        set_colors: set_rgb.clone(),
    });

    for i in 1..base_pieces.len() {
        let base = &base_pieces[i];
        let center_base = centers
            .iter()
            .copied()
            .find(|c| base.contains(*c))
            .unwrap_or(P::new(0.0, 0.0));
        for j in 0..7 {
            let angle = j as f64 * TAU / 7.0;
            let center_piece = center_base.rot(angle);
            let mut bin = 0usize;
            let mut rgb = [0.0f64; 3];
            let mut n_sets = 0usize;
            let mut cols: Vec<[u8; 3]> = Vec::new();
            for (k, set) in sets.iter().enumerate() {
                if set.contains(center_piece) {
                    bin += 1usize << k;
                    n_sets += 1;
                    for ch in 0..3 {
                        rgb[ch] += set_rgb[k][ch] as f64;
                    }
                    cols.push(set_rgb[k]);
                }
            }
            if n_sets > 0 {
                for ch in 0..3 {
                    rgb[ch] /= n_sets as f64;
                }
            }
            let rgb_u = [
                rgb[0].round().clamp(0.0, 255.0) as u8,
                rgb[1].round().clamp(0.0, 255.0) as u8,
                rgb[2].round().clamp(0.0, 255.0) as u8,
            ];
            pieces.push(Piece {
                base_idx: i,
                rot: angle,
                center: center_base,
                bin,
                rgb: rgb_u,
                color_css: rgb_css(rgb_u),
                set_colors: cols,
            });
        }
    }
    pieces.sort_by_key(|p| p.bin);
    let mut bin_to_piece = vec![None; 128];
    for (idx, p) in pieces.iter().enumerate() {
        if p.bin < 128 {
            bin_to_piece[p.bin] = Some(idx);
        }
    }
    Geometry {
        base_pieces,
        sets,
        pieces,
        bin_to_piece,
        set_rgb,
        set_css,
        color_names,
    }
}


pub struct SevenSetsApp {
    geom: Geometry,
    categories: Vec<String>,
    rot_x: f64,
    rot_y: f64,
    rot_z: f64,
    target_y: f64,
    dragging: bool,
    last_pointer: Option<Pos2>,
    zoom: f64,
    hover_bin: usize,
    hover_piece: Option<usize>,
    hover_sets: Vec<usize>,
    hover_set_name: Option<String>,
    hover_region_name: Option<String>,
    tex: Option<egui::TextureHandle>,
    tex_dirty: bool,
    last_front: bool,
    last_time: f64,
    last_zoom: f64,
}

fn rotate_vec(x: f64, y: f64, z: f64, rx: f64, ry: f64, rz: f64) -> (f64, f64, f64) {
    let (sy, cy) = ry.sin_cos();
    let x1 = x * cy + z * sy;
    let z1 = -x * sy + z * cy;
    let y1 = y;
    let (sx, cx) = rx.sin_cos();
    let y2 = y1 * cx - z1 * sx;
    let z2 = y1 * sx + z1 * cx;
    let x2 = x1;
    let (sz, cz) = rz.sin_cos();
    let x3 = x2 * cz - y2 * sz;
    let y3 = x2 * sz + y2 * cz;
    (x3, y3, z2)
}
fn inverse_rotate(x: f64, y: f64, z: f64, rx: f64, ry: f64, rz: f64) -> (f64, f64, f64) {
    rotate_vec(x, y, z, -rx, -ry, -rz)
}

impl SevenSetsApp {
    pub fn new() -> Self {
        let cfg = config::sevensets();
        Self {
            geom: load_geometry(),
            categories: cfg.categories,
            rot_x: 0.0,
            rot_y: 0.0,
            rot_z: 0.0,
            target_y: 0.0,
            dragging: false,
            last_pointer: None,
            zoom: 1.0,
            hover_bin: 0,
            hover_piece: None,
            hover_sets: Vec::new(),
            hover_set_name: None,
            hover_region_name: None,
            tex: None,
            tex_dirty: true,
            last_front: true,
            last_time: 0.0,
            last_zoom: 1.0,
        }
    }

    fn is_front(&self) -> bool { self.rot_y.cos() >= 0.0 }
    fn scale_f(&self, r: f32) -> f64 { 2.0 * r as f64 / 100.0 }
    fn lens(&self, r: f32) -> f64 { r as f64 * 2.4 }
    fn project(&self, lx: f64, ly: f64, center: Pos2, r: f32) -> Pos2 {
        let (x, y, z) = rotate_vec(lx, ly, 0.0, self.rot_x, self.rot_y, self.rot_z);
        let lens = self.lens(r);
        let persp = lens / (lens - z).max(lens * 0.25);
        Pos2::new(center.x + (x * self.zoom * persp) as f32, center.y + (y * self.zoom * persp) as f32)
    }
    fn shape_points(&self, shape: &Shape, piece_rot: f64, center: Pos2, r: f32) -> Vec<Vec<Pos2>> {
        let scale = self.scale_f(r);
        let (sr, cr) = piece_rot.sin_cos();
        let front = self.is_front();
        shape.subpaths.iter().map(|sp| {
            sp.flat.iter().map(|p| {
                let rx = (p.x * cr - p.y * sr) * scale;
                let ry = (p.x * sr + p.y * cr) * scale;
                let lx = if front { rx } else { -rx };
                self.project(lx, ry, center, r)
            }).collect()
        }).collect()
    }

    fn set_name(&self, k: usize) -> String {
        self.categories.get(k).cloned().unwrap_or_else(|| ["ART", "INTERFACE", "SCIENCE", "LANGUAGE", "TECHNOLOGY", "HUMANISM", "NETWORKS"].get(k).unwrap_or(&"?").to_string())
    }

    fn clear_hover(&mut self) {
        if self.hover_bin != 0 || !self.hover_sets.is_empty() {
            self.hover_bin = 0;
            self.hover_piece = None;
            self.hover_sets.clear();
            self.hover_set_name = None;
            self.hover_region_name = None;
        }
    }

    fn update_hover(&mut self, pos: Pos2, center: Pos2, r: f32) {
        if r <= 1.0 { self.clear_hover(); return; }
        let rx = (pos.x - center.x) as f64 / self.zoom;
        let ry = (pos.y - center.y) as f64 / self.zoom;
        let (lx, ly, _) = inverse_rotate(rx, ry, 0.0, self.rot_x, self.rot_y, self.rot_z);
        let scale = self.scale_f(r);
        if scale.abs() < 1e-9 { return; }
        let mut bx = lx / scale;
        let by = ly / scale;
        if !self.is_front() { bx = -bx; }
        let base = P::new(bx, by);
        if (base.x * base.x + base.y * base.y).sqrt() > 53.0 / self.zoom.max(0.2) {
            self.clear_hover();
            return;
        }
        let mut in_sets = Vec::new();
        for (k, set) in self.geom.sets.iter().enumerate() {
            if set.contains(base) { in_sets.push(k); }
        }
        let mut bin = 0usize;
        for piece in &self.geom.pieces {
            let unrot = base.rot(-piece.rot);
            if self.geom.base_pieces[piece.base_idx].contains(unrot) {
                bin = piece.bin;
                break;
            }
        }
        let piece_idx = self.geom.bin_to_piece.get(bin).copied().flatten();
        let new_piece = if bin != 0 { piece_idx } else { None };
        self.hover_bin = bin;
        self.hover_piece = new_piece;
        self.hover_sets = in_sets;
        self.hover_set_name = if !self.hover_sets.is_empty() {
            Some(self.hover_sets.iter().map(|&k| self.set_name(k)).collect::<Vec<_>>().join(" + "))
        } else { None };
        self.hover_region_name = new_piece.map(|idx| nearest_color_name(&self.geom.color_names, self.geom.pieces[idx].rgb));
    }

    fn settle(&mut self, dt: f64) -> bool {
        if self.dragging { return false; }
        let mut moving = false;
        let dy = self.target_y - self.rot_y;
        if dy.abs() > 0.001 { self.rot_y += dy * 0.12; moving = true; } else { self.rot_y = self.target_y; }
        for a in [&mut self.rot_x, &mut self.rot_z] {
            if a.abs() > 0.001 { *a *= 0.86; moving = true; } else { *a = 0.0; }
        }
        let _ = dt;
        if moving || (self.is_front() != self.last_front) || (self.zoom - self.last_zoom).abs() > 1e-6 {
            self.rot_x = self.rot_x.clamp(-0.95, 0.95);
            self.tex_dirty = true;
            self.last_front = self.is_front();
            self.last_zoom = self.zoom;
        }
        moving
    }

    fn rebuild_texture(&mut self, ctx: &egui::Context, center: Pos2, r: f32) {
        const S: usize = 340;
        let mut rgba = vec![0u8; S * S * 4];
        if !self.is_front() {
            let half = S as f64 * 0.5;
            // map canvas -> texture coordinates: disc radius r maps to S/2
            let scale = self.scale_f(r);
            let (sr, cr) = 0.0f64.sin_cos();
            for piece in &self.geom.pieces {
                let shape = &self.geom.base_pieces[piece.base_idx];
                let (ps, pc) = piece.rot.sin_cos();
                let _ = (sr, cr);
                for sp in &shape.subpaths {
                    let mut pts: Vec<(f64, f64)> = sp.flat.iter().map(|p| {
                        let rx = (p.x * pc - p.y * ps) * scale;
                        let ry = (p.x * ps + p.y * pc) * scale;
                        let lx = -rx;
                        let (x, y, z) = rotate_vec(lx, ry, 0.0, self.rot_x, self.rot_y, self.rot_z);
                        let lens = self.lens(r);
                        let persp = lens / (lens - z).max(lens * 0.25);
                        let sx = center.x as f64 + x * self.zoom * persp;
                        let sy = center.y as f64 + y * self.zoom * persp;
                        let tx = (sx - center.x as f64) / r as f64 * half + half;
                        let ty = (sy - center.y as f64) / r as f64 * half + half;
                        (tx, ty)
                    }).collect();
                    if pts.len() < 3 { continue; }
                    pts.push(pts[0]);
                    let min_y = pts.iter().map(|p| p.1).fold(f64::INFINITY, f64::min).ceil().max(0.0) as isize;
                    let max_y = pts.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max).floor().min((S - 1) as f64) as isize;
                    let [pr, pg, pb] = piece.rgb;
                    for y in min_y..=max_y {
                        let fy = y as f64 + 0.5;
                        let mut xs: Vec<f64> = Vec::new();
                        for w in pts.windows(2) {
                            let (x0, y0) = w[0];
                            let (x1, y1) = w[1];
                            if (y0 <= fy && y1 > fy) || (y1 <= fy && y0 > fy) {
                                let t = (fy - y0) / (y1 - y0);
                                xs.push(x0 + t * (x1 - x0));
                            }
                        }
                        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                        for pair in xs.chunks_exact(2) {
                            let xa = pair[0].ceil().max(0.0) as usize;
                            let xb = pair[1].floor().min((S - 1) as f64) as usize;
                            if xb >= S || xa > xb { continue; }
                            for x in xa..=xb {
                                let o = (y as usize * S + x) * 4;
                                rgba[o] = pr; rgba[o + 1] = pg; rgba[o + 2] = pb; rgba[o + 3] = 255;
                            }
                        }
                    }
                }
            }
        }
        let img = egui::ColorImage::from_rgba_unmultiplied([S, S], &rgba);
        match &mut self.tex {
            Some(t) => t.set(img, egui::TextureOptions::LINEAR),
            None => self.tex = Some(ctx.load_texture("sevensets-back", img, egui::TextureOptions::LINEAR)),
        }
        self.tex_dirty = false;
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let dt = (now - self.last_time).clamp(0.0, 0.1);
        self.last_time = now;
        let animating = self.settle(dt);
        let cfg = config::sevensets();
        ui::app_header(ui, &cfg.title, &cfg.subtitle, ui::c(0xFB7185));
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(300.0, body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(284.0);
                    ui::section_title(ui, "Mandala");
                    ui.label(format!("{} · {}", if self.is_front() { &cfg.side_a } else { &cfg.side_b }, if self.is_front() { "crows & set outlines" } else { "colour mixtures" }));
                    ui.label(egui::RichText::new(&cfg.hint).size(10.5).color(ui::MUTED));
                    for line in cfg.description.iter().take(2) {
                        ui.label(egui::RichText::new(line).size(9.8).color(ui::MUTED));
                    }
                    ui.label(egui::RichText::new(&cfg.spin_hint).size(10.0).color(ui::ORANGE));
                    if ui.button("Reset orientation").clicked() {
                        self.rot_x = 0.0; self.rot_y = 0.0; self.rot_z = 0.0; self.target_y = 0.0; self.zoom = 1.0; self.tex_dirty = true; self.clear_hover();
                    }
                    ui.horizontal(|ui| {
                        ui.label("Zoom");
                        if ui.add(egui::Slider::new(&mut self.zoom, 0.65..=2.4)).changed() { self.tex_dirty = true; }
                    });
                    ui::section_title(ui, &cfg.inspector.region);
                    if let Some(name) = &self.hover_set_name {
                        ui.label(egui::RichText::new(format!("{}: {}", cfg.inspector.sets, name)).strong().color(ui::GOLD));
                    }
                    if let Some(reg) = &self.hover_region_name {
                        ui.label(format!("{}: {reg}", cfg.inspector.color));
                        if self.hover_bin != 0 && self.hover_sets.len() < 7 {
                            let missing: Vec<String> = (0..7).filter(|k| !self.hover_sets.contains(k)).map(|k| self.set_name(k)).collect();
                            if !missing.is_empty() { ui.label(egui::RichText::new(format!("{}: {}", cfg.inspector.outside, missing.join(", "))).size(11.0).color(ui::MUTED)); }
                        }
                    } else if self.hover_sets.is_empty() {
                        ui.label(egui::RichText::new("Hover a cell to identify its colour combination.").size(10.5).color(ui::MUTED));
                    }
                    ui::section_title(ui, "Seven sets");
                    for (k, name) in self.categories.iter().enumerate() {
                        let c = self.geom.set_rgb[k];
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                            ui.painter().circle_filled(rect.center(), 5.0, Color32::from_rgb(c[0], c[1], c[2]));
                            ui.label(egui::RichText::new(name).size(11.0).color(if self.hover_sets.contains(&k) { ui::GOLD } else { ui::TEXT }));
                        });
                    }
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(format!("{} base pieces · {} placed petals · 128 regions", self.geom.base_pieces.len(), self.geom.pieces.len())).size(10.5).color(ui::MUTED));
                    ui.label(egui::RichText::new(format!("{} {} ({})", cfg.credit_prefix, cfg.credit_name, cfg.source_url)).size(9.2).color(ui::MUTED));
                });
            });
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                let size = Vec2::new(ui.available_width().max(320.0), ui.available_height().max(320.0));
                let (resp, p, rect) = ui::canvas(ui, size, Sense::click_and_drag());
                p.rect_filled(rect, 8.0, ui::c(0x05070C));
                let center = Pos2::new(rect.center().x, rect.center().y - 8.0);
                let r = 0.43 * rect.width().min(rect.height());
                let front = self.is_front();
                if resp.drag_started() { self.dragging = true; self.last_pointer = resp.interact_pointer_pos(); self.clear_hover(); }
                if resp.dragged() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        if let Some(last) = self.last_pointer {
                            let dx = (pos.x - last.x) as f64;
                            let dy = (pos.y - last.y) as f64;
                            self.rot_y += dx * 0.009;
                            self.rot_x = (self.rot_x + dy * 0.006).clamp(-0.95, 0.95);
                            self.target_y = self.rot_y;
                            self.tex_dirty = true;
                            self.last_front = self.is_front();
                        }
                        self.last_pointer = Some(pos);
                    }
                }
                if resp.drag_stopped() {
                    self.dragging = false;
                    self.last_pointer = None;
                    self.target_y = (self.rot_y / PI).round() * PI;
                }
                if resp.hovered() {
                    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                    if scroll.abs() > 0.1 { self.zoom = (self.zoom * (scroll * 0.0012).exp() as f64).clamp(0.65, 2.4); self.tex_dirty = true; }
                }
                // background rings
                p.circle_stroke(center, r, Stroke::new(1.2, ui::ca(0x94A3B8, 70)));
                p.circle_stroke(center, r * 1.13, Stroke::new(1.0, ui::ca(0x94A3B8, 45)));
                let pts: Vec<Pos2> = (0..=96).map(|i| { let a = i as f32 / 96.0 * std::f32::consts::TAU; Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()) }).collect();
                if !front {
                    if self.tex_dirty { self.rebuild_texture(ctx, center, r); }
                    if let Some(t) = &self.tex {
                        let img_rect = Rect::from_center_size(center, Vec2::splat(2.0 * r));
                        p.image(t.id(), img_rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    }
                } else {
                    // dark disc fill for front side
                    let disc: Vec<Pos2> = (0..=64).map(|i| { let a = i as f32 / 64.0 * std::f32::consts::TAU; Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()) }).collect();
                    p.add(EguiShape::convex_polygon(disc, ui::c(0x080B12), Stroke::new(1.0, ui::ca(0x94A3B8, 90))));
                }
                // piece outlines
                for (idx, piece) in self.geom.pieces.iter().enumerate() {
                    let shape = &self.geom.base_pieces[piece.base_idx];
                    let subpolys = self.shape_points(shape, piece.rot, center, r);
                    let is_hover = self.hover_piece == Some(idx);
                    let stroke_col = if is_hover {
                        if front { ui::c(piece.rgb[0] as u32 * 65536 + piece.rgb[1] as u32 * 256 + piece.rgb[2] as u32) } else { Color32::WHITE }
                    } else if front { ui::ca(0xFFFFFF, 28) } else { ui::ca(0x000000, 180) };
                    let w = if is_hover { 2.8 } else if front { 0.8 } else { 1.0 };
                    for poly in subpolys {
                        if poly.len() >= 2 { p.add(EguiShape::closed_line(poly, Stroke::new(w, stroke_col))); }
                    }
                }
                // hovered set outlines
                for &k in &self.hover_sets {
                    if let Some(shape) = self.geom.sets.get(k) {
                        let col = if front { ui::c(self.geom.set_rgb[k][0] as u32 * 65536 + self.geom.set_rgb[k][1] as u32 * 256 + self.geom.set_rgb[k][2] as u32) } else { Color32::BLACK };
                        for poly in self.shape_points(shape, 0.0, center, r) {
                            if poly.len() >= 2 { p.add(EguiShape::closed_line(poly, Stroke::new(2.0, col))); }
                        }
                    }
                }
                // peripheral set dots
                for &k in &self.hover_sets {
                    let angle = -TAU * k as f64 / 7.0 - PI * 0.44;
                    let px = (r as f64 * 1.2) * angle.cos();
                    let py = (r as f64 * 1.2) * angle.sin();
                    let sp = self.project(px, py, center, r);
                    let c = self.geom.set_rgb[k];
                    p.circle_filled(sp, 9.0, Color32::from_rgb(c[0], c[1], c[2]));
                }
                // front side crow dots
                if front {
                    let scale = self.scale_f(r);
                    for piece in &self.geom.pieces {
                        if piece.set_colors.is_empty() { continue; }
                        let c2 = piece.center.rot(piece.rot);
                        let sx = center.x + (c2.x * scale) as f32;
                        let sy = center.y + (c2.y * scale) as f32;
                        let angle0 = c2.y.atan2(c2.x);
                        let n = piece.set_colors.len();
                        let rr = n as f64 * 2.0 + 1.0;
                        for (k, color) in piece.set_colors.iter().enumerate() {
                            let a = angle0 + TAU * k as f64 / n as f64;
                            let vx = sx + (rr * a.cos()) as f32 - center.x;
                            let vy = sy + (rr * a.sin()) as f32 - center.y;
                            let sp = self.project(vx as f64, vy as f64, center, r);
                            p.circle_filled(sp, 3.4, Color32::from_rgb(color[0], color[1], color[2]));
                        }
                    }
                }
                // hover hit testing
                if !self.dragging {
                    if let Some(pos) = resp.hover_pos() {
                        if pos.distance(center) < r * 1.28 { self.update_hover(pos, center, r); } else { self.clear_hover(); }
                    } else { self.clear_hover(); }
                }
                // inspector text bottom
                let mut ly = rect.bottom() - 46.0;
                ui::text(&p, rect.left() + 16.0, ly, Align2::LEFT_BOTTOM, format!("{} - {}", if front { &cfg.side_a } else { &cfg.side_b }, if front { "drag to spin · hover a cell to identify its colour combination" } else { "colour mixtures · drag to spin back to Side A" }), 11.0, ui::MUTED);
                if let Some(name) = &self.hover_set_name {
                    ly += 20.0;
                    ui::text(&p, rect.left() + 16.0, ly, Align2::LEFT_BOTTOM, format!("{}  =  {}", name, self.hover_region_name.clone().unwrap_or_default()), 13.0, ui::GOLD);
                }
                ui::text(&p, rect.right() - 16.0, rect.bottom() - 16.0, Align2::RIGHT_BOTTOM, if front { &cfg.side_a } else { &cfg.side_b }, 10.5, if front { ui::ca(0x94A3B8, 200) } else { ui::c(0xF472B6) });
                let _ = pts;
                if animating { ctx.request_repaint(); }
            });
        });
    }
}
