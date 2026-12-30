#![allow(dead_code)]
//! KINETICA low-level paint list.
//!
//! Models never touch a browser canvas API. Every frame they emit compact,
//! GPU-ready primitives into a `Painter`:
//!
//!   * SDF shapes   — rounded rects, ellipses, rings, glows, shaded orbs
//!   * capsule lines — antialiased polylines, trails, glows, arcs
//!   * triangles    — vertex-coloured meshes and filled curves
//!   * glyph quads  — textured text from a pre-baked SDF atlas
//!   * field quads  — single-channel R8 simulation textures + GPU palettes
//!
//! Primitives are coalesced into draw batches; `engine.js` turns the packed
//! buffers into a handful of WebGL2 instanced draw calls. No DOM calls, no
//! string formatting and no per-primitive allocations happen in the hot path.
use std::cell::RefCell;

// ───────────────────────────── colours ─────────────────────────────────
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Col {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Col {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Col {
        Col { r, g, b, a }
    }
    pub const fn transparent() -> Col {
        Col {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        }
    }
    pub const fn white() -> Col {
        Col {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        }
    }
    pub const fn black() -> Col {
        Col {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        }
    }
    /// Multiply alpha (keeps rgb).
    pub fn mul_a(self, k: f64) -> Col {
        Col {
            r: self.r,
            g: self.g,
            b: self.b,
            a: (self.a as f64 * k) as f32,
        }
    }
    pub fn with_a(self, a: f64) -> Col {
        Col {
            r: self.r,
            g: self.g,
            b: self.b,
            a: a.clamp(0.0, 1.0) as f32,
        }
    }
    pub fn mix(self, o: Col, t: f32) -> Col {
        let t = t.clamp(0.0, 1.0);
        Col {
            r: self.r + (o.r - self.r) * t,
            g: self.g + (o.g - self.g) * t,
            b: self.b + (o.b - self.b) * t,
            a: self.a + (o.a - self.a) * t,
        }
    }
    pub fn scale(self, s: f32) -> Col {
        Col {
            r: self.r * s,
            g: self.g * s,
            b: self.b * s,
            a: self.a,
        }
    }
    pub fn lighten(self, k: f32) -> Col {
        Col {
            r: (self.r + k).min(1.0),
            g: (self.g + k).min(1.0),
            b: (self.b + k).min(1.0),
            a: self.a,
        }
    }
    pub fn darken(self, k: f32) -> Col {
        self.scale(1.0 - k)
    }
    pub fn add(self, o: Col) -> Col {
        Col {
            r: (self.r + o.r).min(1.0),
            g: (self.g + o.g).min(1.0),
            b: (self.b + o.b).min(1.0),
            a: (self.a + o.a),
        }
    }
    pub fn from_hex_str(s: &str) -> Col {
        let h = s.trim_start_matches('#');
        let v = u32::from_str_radix(h, 16).unwrap_or(0xFFFFFF);
        c(v)
    }
}

/// `c(0xRRGGBB)` — opaque colour from hex.
pub const fn c(hex: u32) -> Col {
    Col {
        r: ((hex >> 16) & 255) as f32 / 255.0,
        g: ((hex >> 8) & 255) as f32 / 255.0,
        b: (hex & 255) as f32 / 255.0,
        a: 1.0,
    }
}
/// `ca(0xRRGGBB, alpha)`.
pub fn ca(hex: u32, a: f64) -> Col {
    let k = c(hex);
    Col {
        r: k.r,
        g: k.g,
        b: k.b,
        a: a.clamp(0.0, 1.0) as f32,
    }
}
/// `rgba(r, g, b, a)` with 0..255 channels.
pub fn rgba(r: f64, g: f64, b: f64, a: f64) -> Col {
    Col {
        r: (r / 255.0) as f32,
        g: (g / 255.0) as f32,
        b: (b / 255.0) as f32,
        a: a.clamp(0.0, 1.0) as f32,
    }
}
pub const fn rgb01(r: f32, g: f32, b: f32) -> Col {
    Col { r, g, b, a: 1.0 }
}
pub const fn rgb01a(r: f32, g: f32, b: f32, a: f32) -> Col {
    Col { r, g, b, a }
}

pub const IVORY: u32 = 0xF3EFE4;
pub const ORANGE: u32 = 0xFFC15E;
pub const CORAL: u32 = 0xFF7A62;
pub const MINT: u32 = 0x62E3C4;
pub const BLUE: u32 = 0x7AA7FF;

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn lerp32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ───────────────────────────── text metrics ────────────────────────────
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum Face {
    Sans = 0,
    SansBold = 1,
    Mono = 2,
    MonoMed = 3,
    SerifItalic = 4,
}
pub const NFACES: usize = 5;

/// Rasterisation size of glyph cells in the atlas.
pub const FONT_PX: f32 = 48.0;
pub const CELL_W: f32 = 56.0;
pub const CELL_H: f32 = 64.0;
pub const CELL_PAD_X: f32 = 4.0;
pub const CELLS_PER_ROW: u32 = 16;
pub const GLYPH_ROWS: u32 = 9;
pub const ATLAS_W: f32 = 16.0 * CELL_W; // 896
pub const ATLAS_H: f32 = 9.0 * CELL_H; // 576
pub const NGLYPHS: usize = 144;

/// Shared charset — must match `CHARSET` in engine.js exactly.
pub const ASCII_CHARS: &str = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~";
pub const EXTRA_CHARS: &str = "°²³·¹½×ÿΓΔΣΦαβγδεθλμνπρσφωᵏᵢẋẍ–—′⁻ⁿ₀₁₂ₑₚ→∂∇−√∝∞∫ⱼ";

thread_local! {
    static WIDTHS: RefCell<[[f32; NGLYPHS]; NFACES]> = RefCell::new([[0.0; NGLYPHS]; NFACES]);
}

/// Called once from JS with per-glyph advances measured at 48 px.
pub fn set_metrics(face: usize, widths: &[f32]) {
    if face >= NFACES {
        return;
    }
    WIDTHS.with(|w| {
        let mut w = w.borrow_mut();
        for (i, v) in widths.iter().take(NGLYPHS).enumerate() {
            w[face][i] = *v;
        }
    });
}

fn glyph_slot(ch: char) -> Option<usize> {
    let code = ch as u32;
    if (32..=126).contains(&code) {
        return Some((code - 32) as usize);
    }
    EXTRA_CHARS.chars().position(|x| x == ch).map(|i| 95 + i)
}

// ───────────────────────────── packed frame ────────────────────────────
pub const CMD_LEN: usize = 12;
pub const KIND_SHAPE: i32 = 0;
pub const KIND_LINE: i32 = 1;
pub const KIND_POLY: i32 = 2;
pub const KIND_TEXT: i32 = 3;
pub const KIND_FIELD: i32 = 4;
pub const KIND_BG: i32 = 5;

pub const STRIDE_SHAPE: usize = 24;
pub const STRIDE_LINE: usize = 12;
pub const STRIDE_TEXT: usize = 16;
pub const STRIDE_POLY: usize = 6;

pub const FIELD_WAVE: u32 = 0;
pub const FIELD_LIQUID: u32 = 1;
pub const FIELD_ISING: u32 = 2;
pub const FIELD_RD: u32 = 3;
/// RGBA8 pigment texture rendered with the Mixwell silk shader.
pub const FIELD_MIXWELL: u32 = 4;
/// RGBA8 terrain map: R = height, G = water, B = fresh sediment.
pub const FIELD_TERRAIN: u32 = 5;
/// RGBA8 MPM particle splat: premultiplied colour + coverage in alpha.
pub const FIELD_MPM: u32 = 6;

#[derive(Clone, Copy)]
struct Open {
    cmd: usize,
    kind: i32,
    add: bool,
    clip: Option<[f32; 4]>,
}

/// A compact, GPU-ready draw list reused across frames.
pub struct Painter {
    pub cmds: Vec<i32>,
    pub data: Vec<f32>,
    pub tex: Vec<u8>,
    text_data: Vec<f32>,
    text_count: i32,
    open: Option<Open>,
    clip: Option<[f32; 4]>,
    clip_stack: Vec<Option<[f32; 4]>>,
    alpha: f32,
    pub w: f32,
    pub h: f32,
}

impl Painter {
    pub fn new() -> Self {
        Painter {
            cmds: Vec::with_capacity(512 * 12),
            data: Vec::with_capacity(32_000),
            tex: Vec::with_capacity(65_536),
            text_data: Vec::with_capacity(8192),
            text_count: 0,
            open: None,
            clip: None,
            clip_stack: Vec::with_capacity(8),
            alpha: 1.0,
            w: 800.0,
            h: 700.0,
        }
    }

    pub fn begin(&mut self, w: f64, h: f64) {
        self.cmds.clear();
        self.data.clear();
        self.tex.clear();
        self.text_data.clear();
        self.text_count = 0;
        self.open = None;
        self.clip = None;
        self.clip_stack.clear();
        self.alpha = 1.0;
        self.w = w.max(1.0) as f32;
        self.h = h.max(1.0) as f32;
    }

    pub fn set_alpha(&mut self, a: f32) {
        self.alpha = a.clamp(0.0, 1.0);
    }
    pub fn reset_alpha(&mut self) {
        self.alpha = 1.0;
    }

    pub fn draw_calls(&self) -> usize {
        self.cmds.len() / CMD_LEN
    }

    /// Packed draw commands (12 × i32 per command), valid until the next begin.
    pub fn cmds(&self) -> &[i32] {
        &self.cmds
    }

    /// Packed float instance/geometry data referenced by command offsets.
    pub fn data(&self) -> &[f32] {
        &self.data
    }

    /// Packed R8 / RGBA8 field texture bytes referenced by FIELD commands.
    pub fn tex(&self) -> &[u8] {
        &self.tex
    }

    // ── batching internals ─────────────────────────────────────────────
    fn close_batch(&mut self) {
        self.open = None;
    }

    fn ensure(&mut self, kind: i32, _add: bool) {
        if let Some(o) = self.open {
            // Blending is folded into a single premultiplied "over" pass: glows,
            // trails and shapes therefore share the same batch and draw call.
            if o.kind == kind && o.clip == self.clip {
                return;
            }
        }
        let base = self.data.len() as i32;
        let cl = self.clip.unwrap_or([-1.0, -1.0, -1.0, -1.0]);
        self.cmds.extend_from_slice(&[
            kind,
            0,
            base,
            0,
            cl[0] as i32,
            cl[1] as i32,
            cl[2] as i32,
            cl[3] as i32,
            0,
            0,
            0,
            0,
        ]);
        let cmd = self.cmds.len() - CMD_LEN;
        self.open = Some(Open {
            cmd,
            kind,
            add: false,
            clip: self.clip,
        });
    }

    fn add_batch(&mut self, kind: i32, add: bool, floats: &[f32], count_inc: i32) {
        self.ensure(kind, add);
        self.data.extend_from_slice(floats);
        let cmd = self.open.unwrap().cmd;
        self.cmds[cmd + 3] += count_inc;
    }

    fn cp(&self, col: Col) -> [f32; 4] {
        [
            col.r.clamp(0.0, 1.0),
            col.g.clamp(0.0, 1.0),
            col.b.clamp(0.0, 1.0),
            (col.a * self.alpha).clamp(0.0, 1.0),
        ]
    }

    // ── clipping ───────────────────────────────────────────────────────
    pub fn clip_push(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.close_batch();
        let new = [x as f32, y as f32, w as f32, h as f32];
        let inter = match self.clip {
            None => new,
            Some(c) => {
                let x0 = c[0].max(new[0]);
                let y0 = c[1].max(new[1]);
                let x1 = (c[0] + c[2]).min(new[0] + new[2]);
                let y1 = (c[1] + c[3]).min(new[1] + new[3]);
                [x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0)]
            }
        };
        self.clip_stack.push(self.clip);
        self.clip = Some(inter);
    }
    pub fn clip_pop(&mut self) {
        self.close_batch();
        self.clip = self.clip_stack.pop().unwrap_or(None);
    }
    pub fn clip_reset(&mut self) {
        self.close_batch();
        self.clip = None;
        self.clip_stack.clear();
    }

    // ── backdrop helpers ───────────────────────────────────────────────
    pub fn backdrop(&mut self, w: f64, h: f64, top: Col, bottom: Col) {
        self.fill_rrect_grad(0.0, 0.0, w, h, 0.0, top, bottom);
    }

    /// One full-screen shader pass: vertical studio gradient + up to 4 analytic
    /// additive glows + vignette. Replaces 4–6 full-screen Canvas layers.
    pub fn scene_bg(
        &mut self,
        _w: f64,
        _h: f64,
        top: Col,
        bottom: Col,
        glows: &[(f64, f64, f64, f64, Col)],
        vignette: f64,
    ) {
        self.close_batch();
        let base = self.data.len() as i32;
        let t = self.cp(top);
        let b = self.cp(bottom);
        self.data.extend_from_slice(&[
            t[0],
            t[1],
            t[2],
            t[3],
            b[0],
            b[1],
            b[2],
            b[3],
            vignette as f32,
            0.0,
        ]);
        let mut n = 0usize;
        for &(cx, cy, rx, ry, col) in glows.iter().take(4) {
            let c_ = self.cp(col);
            self.data.extend_from_slice(&[
                cx as f32, cy as f32, rx as f32, ry as f32, c_[0], c_[1], c_[2], c_[3],
            ]);
            n += 1;
        }
        self.cmds
            .extend_from_slice(&[KIND_BG, 0, base, n as i32, -1, -1, -1, -1, 0, 0, 0, 0]);
        self.open = None;
    }

    pub fn vignette(&mut self, w: f64, h: f64, strength: f64) {
        let r = w.max(h) * 0.80;
        let col = ca(0x000000, strength * 0.82);
        let cx = w * 0.5;
        let cy = h * 0.5;
        let [cr, cg, cb, calpha] = self.cp(Col::transparent());
        let [br, bg, bb, ba] = self.cp(col);
        self.emit_shape(
            false,
            2.0,
            3.0,
            0.0,
            cx as f32,
            cy as f32,
            r as f32,
            r as f32,
            0.0,
            [cr, cg, cb, calpha],
            [br, bg, bb, ba],
            [0.0; 4],
        );
    }

    // ── SDF shapes ─────────────────────────────────────────────────────
    #[allow(clippy::too_many_arguments)]
    fn emit_shape(
        &mut self,
        add: bool,
        kind: f32,
        p1: f32,
        p2: f32,
        cx: f32,
        cy: f32,
        hw: f32,
        hh: f32,
        rot: f32,
        ca_: [f32; 4],
        cb_: [f32; 4],
        cc_: [f32; 4],
    ) {
        if hw <= 0.0 || hh <= 0.0 {
            return;
        }
        let (sin, cos) = if rot == 0.0 {
            (0.0, 1.0)
        } else {
            rot.sin_cos()
        };
        let mut f = [0.0f32; STRIDE_SHAPE];
        f[0] = cx;
        f[1] = cy;
        f[2] = hw;
        f[3] = hh;
        f[4] = cos;
        f[5] = sin;
        f[6] = kind;
        f[7] = p1;
        f[8] = p2;
        f[12..16].copy_from_slice(&ca_);
        f[16..20].copy_from_slice(&cb_);
        f[20..24].copy_from_slice(&cc_);
        self.add_batch(KIND_SHAPE, add, &f, 1);
    }

    pub fn fill_rrect(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, col: Col) {
        self.fill_rrect_solid(x, y, w, h, r, col);
    }

    pub fn fill_rrect_grad(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r: f64,
        top: Col,
        bottom: Col,
    ) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let rad = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let a = self.cp(top);
        let b = self.cp(bottom);
        self.emit_shape(
            false,
            0.0,
            rad as f32,
            1.0,
            (x + w * 0.5) as f32,
            (y + h * 0.5) as f32,
            (w * 0.5) as f32,
            (h * 0.5) as f32,
            0.0,
            a,
            b,
            a,
        );
    }

    pub fn fill_rrect_solid(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, col: Col) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let rad = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let a = self.cp(col);
        self.emit_shape(
            false,
            0.0,
            rad as f32,
            0.0,
            (x + w * 0.5) as f32,
            (y + h * 0.5) as f32,
            (w * 0.5) as f32,
            (h * 0.5) as f32,
            0.0,
            a,
            a,
            a,
        );
    }

    pub fn fill_rrect_hgrad(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r: f64,
        left: Col,
        right: Col,
    ) {
        self.fill_rrect_g3(x, y, w, h, r, left, left.mix(right, 0.5), right, 2.0);
    }

    pub fn fill_rrect_diag(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, a: Col, b: Col) {
        self.fill_rrect_g3(x, y, w, h, r, a, a.mix(b, 0.5), b, 3.0);
    }

    /// `mode`: 1 vertical, 2 horizontal, 3 diagonal, 4 radial, 5 vertical 3-stop.
    pub fn fill_rrect_g3(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r: f64,
        a: Col,
        b: Col,
        c: Col,
        mode: f32,
    ) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let rad = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let aa = self.cp(a);
        let bb = self.cp(b);
        let cc = self.cp(c);
        self.emit_shape(
            false,
            0.0,
            rad as f32,
            mode,
            (x + w * 0.5) as f32,
            (y + h * 0.5) as f32,
            (w * 0.5) as f32,
            (h * 0.5) as f32,
            0.0,
            aa,
            bb,
            cc,
        );
    }

    pub fn fill_rrect_grad3_v(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r: f64,
        top: Col,
        mid: Col,
        bottom: Col,
    ) {
        self.fill_rrect_g3(x, y, w, h, r, top, mid, bottom, 5.0);
    }

    pub fn fill_rrect_grad3_h(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r: f64,
        left: Col,
        mid: Col,
        right: Col,
    ) {
        self.fill_rrect_g3(x, y, w, h, r, left, mid, right, 6.0);
    }

    pub fn fill_rrect_rot(&mut self, cx: f64, cy: f64, w: f64, h: f64, r: f64, rot: f64, col: Col) {
        let a = self.cp(col);
        self.emit_shape(
            false,
            0.0,
            r.min(w * 0.5).min(h * 0.5) as f32,
            0.0,
            cx as f32,
            cy as f32,
            (w * 0.5) as f32,
            (h * 0.5) as f32,
            rot as f32,
            a,
            a,
            a,
        );
    }

    pub fn fill_rrect_rot_grad(
        &mut self,
        cx: f64,
        cy: f64,
        w: f64,
        h: f64,
        r: f64,
        rot: f64,
        top: Col,
        bottom: Col,
    ) {
        let a = self.cp(top);
        let b = self.cp(bottom);
        self.emit_shape(
            false,
            0.0,
            r.min(w * 0.5).min(h * 0.5) as f32,
            1.0,
            cx as f32,
            cy as f32,
            (w * 0.5) as f32,
            (h * 0.5) as f32,
            rot as f32,
            a,
            b,
            a,
        );
    }

    pub fn stroke_rrect(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, col: Col, width: f64) {
        if w <= 0.0 || h <= 0.0 || width <= 0.0 {
            return;
        }
        let rad = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let a = self.cp(col);
        self.emit_shape(
            false,
            1.0,
            rad as f32,
            width as f32,
            (x + w * 0.5) as f32,
            (y + h * 0.5) as f32,
            (w * 0.5) as f32,
            (h * 0.5) as f32,
            0.0,
            a,
            a,
            a,
        );
    }

    pub fn stroke_rrect_rot(
        &mut self,
        cx: f64,
        cy: f64,
        w: f64,
        h: f64,
        r: f64,
        rot: f64,
        col: Col,
        width: f64,
    ) {
        if w <= 0.0 || h <= 0.0 || width <= 0.0 {
            return;
        }
        let a = self.cp(col);
        self.emit_shape(
            false,
            1.0,
            r.min(w * 0.5).min(h * 0.5) as f32,
            width as f32,
            cx as f32,
            cy as f32,
            (w * 0.5) as f32,
            (h * 0.5) as f32,
            rot as f32,
            a,
            a,
            a,
        );
    }

    /// Soft additive radial glow. `col.a` is the centre opacity.
    pub fn glow(&mut self, x: f64, y: f64, r: f64, col: Col) {
        if r <= 0.0 || col.a <= 0.0 {
            return;
        }
        let a = self.cp(col);
        self.emit_shape(
            true, 3.0, 0.0, 0.0, x as f32, y as f32, r as f32, r as f32, 0.0, a, a, a,
        );
    }

    pub fn glow_ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, col: Col) {
        if rx <= 0.0 || ry <= 0.0 || col.a <= 0.0 {
            return;
        }
        let a = self.cp(col);
        self.emit_shape(
            true, 3.0, 0.0, 0.0, x as f32, y as f32, rx as f32, ry as f32, 0.0, a, a, a,
        );
    }

    pub fn fill_circle(&mut self, x: f64, y: f64, r: f64, col: Col) {
        if r <= 0.0 || col.a <= 0.0 {
            return;
        }
        let a = self.cp(col);
        self.emit_shape(
            false, 2.0, 0.0, 0.0, x as f32, y as f32, r as f32, r as f32, 0.0, a, a, a,
        );
    }

    pub fn fill_ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, rot: f64, col: Col) {
        if rx <= 0.0 || ry <= 0.0 || col.a <= 0.0 {
            return;
        }
        let a = self.cp(col);
        self.emit_shape(
            false, 2.0, 0.0, 0.0, x as f32, y as f32, rx as f32, ry as f32, rot as f32, a, a, a,
        );
    }

    pub fn fill_ellipse_grad(
        &mut self,
        x: f64,
        y: f64,
        rx: f64,
        ry: f64,
        rot: f64,
        a: Col,
        b: Col,
    ) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let ca_ = self.cp(a);
        let cb_ = self.cp(b);
        self.emit_shape(
            false, 2.0, 1.0, 0.0, x as f32, y as f32, rx as f32, ry as f32, rot as f32, ca_, cb_,
            ca_,
        );
    }

    pub fn fill_ellipse_grad3(
        &mut self,
        x: f64,
        y: f64,
        rx: f64,
        ry: f64,
        rot: f64,
        a: Col,
        b: Col,
        c_: Col,
    ) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let ca_ = self.cp(a);
        let cb_ = self.cp(b);
        let cc_ = self.cp(c_);
        self.emit_shape(
            false, 2.0, 2.0, 0.0, x as f32, y as f32, rx as f32, ry as f32, rot as f32, ca_, cb_,
            cc_,
        );
    }

    pub fn stroke_circle(&mut self, x: f64, y: f64, r: f64, col: Col, width: f64) {
        if r <= 0.0 || width <= 0.0 || col.a <= 0.0 {
            return;
        }
        let a = self.cp(col);
        self.emit_shape(
            false,
            5.0,
            width as f32,
            0.0,
            x as f32,
            y as f32,
            r as f32,
            r as f32,
            0.0,
            a,
            a,
            a,
        );
    }

    pub fn stroke_ellipse(
        &mut self,
        x: f64,
        y: f64,
        rx: f64,
        ry: f64,
        rot: f64,
        col: Col,
        width: f64,
    ) {
        if rx <= 0.0 || ry <= 0.0 || width <= 0.0 || col.a <= 0.0 {
            return;
        }
        let a = self.cp(col);
        self.emit_shape(
            false,
            5.0,
            width as f32,
            0.0,
            x as f32,
            y as f32,
            rx as f32,
            ry as f32,
            rot as f32,
            a,
            a,
            a,
        );
    }

    /// Shaded sphere with optional additive halo. `glow` is (colour, centre alpha).
    pub fn orb(&mut self, x: f64, y: f64, r: f64, light: Col, dark: Col, glow: Option<(Col, f32)>) {
        if r <= 0.0 {
            return;
        }
        if let Some((gc, ga)) = glow {
            self.glow(x, y, r * 3.6, gc.mul_a(ga as f64));
        }
        let a = self.cp(light);
        let b = self.cp(dark);
        self.emit_shape(
            false, 4.0, 0.0, 0.0, x as f32, y as f32, r as f32, r as f32, 0.0, a, b, a,
        );
    }

    // ── lines ──────────────────────────────────────────────────────────
    fn emit_line(
        &mut self,
        add: bool,
        soft: bool,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        width: f64,
        col: Col,
    ) {
        if width <= 0.0 || col.a <= 0.0 {
            return;
        }
        let dx = x2 - x1;
        let dy = y2 - y1;
        if dx * dx + dy * dy < 1e-9 {
            return;
        }
        let a = self.cp(col);
        let f = [
            x1 as f32,
            y1 as f32,
            x2 as f32,
            y2 as f32,
            width as f32,
            if soft { 1.0 } else { 0.0 },
            a[0],
            a[1],
            a[2],
            a[3],
            0.0,
            0.0,
        ];
        self.add_batch(KIND_LINE, add, &f, 1);
    }

    pub fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, col: Col, width: f64) {
        self.emit_line(false, false, x1, y1, x2, y2, width, col);
    }

    pub fn line_add(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, col: Col, width: f64) {
        self.emit_line(true, false, x1, y1, x2, y2, width, col);
    }

    /// Wide, soft additive underlay stroke (fake bloom, one capsule).
    pub fn soft_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, col: Col, width: f64) {
        self.emit_line(true, true, x1, y1, x2, y2, width, col);
    }

    pub fn polyline(&mut self, pts: &[(f64, f64)], col: Col, width: f64) {
        for w in pts.windows(2) {
            self.emit_line(false, false, w[0].0, w[0].1, w[1].0, w[1].1, width, col);
        }
    }

    pub fn polyline_closed(&mut self, pts: &[(f64, f64)], col: Col, width: f64) {
        self.polyline(pts, col, width);
        if let (Some(a), Some(b)) = (pts.first(), pts.last()) {
            self.emit_line(false, false, b.0, b.1, a.0, a.1, width, col);
        }
    }

    pub fn polyline_add(&mut self, pts: &[(f64, f64)], col: Col, width: f64) {
        for w in pts.windows(2) {
            self.emit_line(true, false, w[0].0, w[0].1, w[1].0, w[1].1, width, col);
        }
    }

    /// Linear-gradient thick line built from short capsule segments.
    pub fn line_grad(
        &mut self,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        a: Col,
        b: Col,
        width: f64,
        segs: usize,
    ) {
        let n = segs.max(1);
        for i in 0..n {
            let t0 = i as f64 / n as f64;
            let t1 = (i + 1) as f64 / n as f64;
            let tm = (t0 + t1) * 0.5;
            self.line(
                lerp(x1, x2, t0),
                lerp(y1, y2, t0),
                lerp(x1, x2, t1),
                lerp(y1, y2, t1),
                a.mix(b, tm as f32),
                width,
            );
        }
    }

    pub fn dashed_line(
        &mut self,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        col: Col,
        width: f64,
        dash: f64,
        gap: f64,
    ) {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-6 || dash <= 0.0 {
            return;
        }
        let ux = dx / len;
        let uy = dy / len;
        let step = dash + gap.max(0.0);
        let mut t = 0.0;
        while t < len {
            let e = (t + dash).min(len);
            self.emit_line(
                false,
                false,
                x1 + ux * t,
                y1 + uy * t,
                x1 + ux * e,
                y1 + uy * e,
                width,
                col,
            );
            t += step;
        }
    }

    /// Dashed polyline (dash pattern measured along arc length).
    pub fn dashed_polyline(
        &mut self,
        pts: &[(f64, f64)],
        col: Col,
        width: f64,
        dash: f64,
        gap: f64,
    ) {
        if pts.len() < 2 || dash <= 0.0 {
            return;
        }
        let period = dash + gap.max(0.0);
        let mut phase = 0.0_f64; // distance into the current dash+gap period
        for seg in pts.windows(2) {
            let (x1, y1) = seg[0];
            let (x2, y2) = seg[1];
            let dx = x2 - x1;
            let dy = y2 - y1;
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-9 {
                continue;
            }
            let ux = dx / len;
            let uy = dy / len;
            let mut t = 0.0;
            while t < len - 1e-9 {
                let in_period = phase % period;
                if in_period < dash {
                    let run = (dash - in_period).min(len - t);
                    self.emit_line(
                        false,
                        false,
                        x1 + ux * t,
                        y1 + uy * t,
                        x1 + ux * (t + run),
                        y1 + uy * (t + run),
                        width,
                        col,
                    );
                    t += run;
                    phase += run;
                } else {
                    let run = (period - in_period).min(len - t);
                    t += run;
                    phase += run;
                }
            }
        }
    }

    /// Elliptical arc in canvas coordinates (angle 0 = +x, increasing clockwise).
    pub fn arc(
        &mut self,
        cx: f64,
        cy: f64,
        rx: f64,
        ry: f64,
        a0: f64,
        a1: f64,
        col: Col,
        width: f64,
    ) {
        let sweep = (a1 - a0).abs();
        if sweep < 1e-6 {
            return;
        }
        let steps = ((sweep * rx.max(ry) / 7.0).ceil() as usize).clamp(2, 200);
        let mut px = cx + rx * a0.cos();
        let mut py = cy + ry * a0.sin();
        for i in 1..=steps {
            let a = a0 + (a1 - a0) * i as f64 / steps as f64;
            let nx = cx + rx * a.cos();
            let ny = cy + ry * a.sin();
            self.emit_line(false, false, px, py, nx, ny, width, col);
            px = nx;
            py = ny;
        }
    }

    pub fn arc_add(
        &mut self,
        cx: f64,
        cy: f64,
        rx: f64,
        ry: f64,
        a0: f64,
        a1: f64,
        col: Col,
        width: f64,
    ) {
        let sweep = (a1 - a0).abs();
        if sweep < 1e-6 {
            return;
        }
        let steps = ((sweep * rx.max(ry) / 8.0).ceil() as usize).clamp(2, 160);
        let mut px = cx + rx * a0.cos();
        let mut py = cy + ry * a0.sin();
        for i in 1..=steps {
            let a = a0 + (a1 - a0) * i as f64 / steps as f64;
            let nx = cx + rx * a.cos();
            let ny = cy + ry * a.sin();
            self.emit_line(true, false, px, py, nx, ny, width, col);
            px = nx;
            py = ny;
        }
    }

    pub fn dashed_circle(
        &mut self,
        cx: f64,
        cy: f64,
        r: f64,
        col: Col,
        width: f64,
        dash: f64,
        gap: f64,
    ) {
        let circ = std::f64::consts::TAU * r;
        let step = dash + gap.max(0.0);
        if circ <= 1e-6 || step <= 0.0 {
            return;
        }
        let mut s = 0.0;
        while s < circ {
            let a0 = s / r;
            let a1 = (s + dash).min(circ) / r;
            self.arc(cx, cy, r, r, a0, a1, col, width);
            s += step;
        }
    }

    pub fn zigzag(
        &mut self,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        coils: usize,
        amp: f64,
        col: Col,
        width: f64,
    ) {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.01 || coils == 0 {
            return;
        }
        let ux = dx / len;
        let uy = dy / len;
        let (px, py) = (-uy, ux);
        let n = coils * 2;
        let lead = 0.06;
        let mut prev = (x1, y1);
        for i in 1..n {
            let t = i as f64 / n as f64;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let tt = lead + t * (1.0 - 2.0 * lead);
            let q = (
                x1 + dx * tt + px * amp * side,
                y1 + dy * tt + py * amp * side,
            );
            self.emit_line(false, false, prev.0, prev.1, q.0, q.1, width, col);
            prev = q;
        }
        self.emit_line(false, false, prev.0, prev.1, x2, y2, width, col);
    }

    pub fn arrow(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, col: Col, width: f64, head: f64) {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.01 {
            return;
        }
        let ux = dx / len;
        let uy = dy / len;
        let hl = head.min(len * 0.55);
        let bx = x2 - ux * hl;
        let by = y2 - uy * hl;
        self.emit_line(false, false, x1, y1, bx, by, width, col);
        let hw = hl * 0.42;
        let p0 = (x2, y2);
        let p1 = (bx - uy * hw, by + ux * hw);
        let p2 = (bx + uy * hw, by - ux * hw);
        self.tri(p0, p1, p2, col, col, col);
    }

    /// Fading glowing polyline (tail → head): width and opacity ramp together.
    pub fn fading_trail(
        &mut self,
        pts: &[(f64, f64)],
        col: Col,
        width: f64,
        alpha_max: f64,
        additive: bool,
    ) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let denom = (n - 1) as f64;
        for i in 0..(n - 1) {
            let f = (i + 1) as f64 / denom;
            let a = alpha_max * f.powf(1.7);
            let w = width * (0.35 + 0.65 * f);
            self.emit_line(
                additive,
                false,
                pts[i].0,
                pts[i].1,
                pts[i + 1].0,
                pts[i + 1].1,
                w,
                col.mul_a(a),
            );
        }
    }

    // ── triangles / polygons ───────────────────────────────────────────
    #[allow(clippy::too_many_arguments)]
    pub fn tri(
        &mut self,
        pa: (f64, f64),
        pb: (f64, f64),
        pc: (f64, f64),
        ca_: Col,
        cb_: Col,
        cc_: Col,
    ) {
        let raw = [self.cp(ca_), self.cp(cb_), self.cp(cc_)];
        let raw_pts = [pa, pb, pc];
        let mut out = [0.0f32; 18];
        for i in 0..3 {
            out[i * 6] = raw_pts[i].0 as f32;
            out[i * 6 + 1] = raw_pts[i].1 as f32;
            out[i * 6 + 2..i * 6 + 6].copy_from_slice(&raw[i]);
        }
        self.add_batch(KIND_POLY, false, &out, 3);
    }

    fn emit_tri_idx(
        &mut self,
        pts: &[(f64, f64)],
        ia: usize,
        ib: usize,
        ic: usize,
        cols: [Col; 3],
    ) {
        let idx = [ia, ib, ic];
        let mut out = [0.0f32; 18];
        for k in 0..3 {
            let p = pts[idx[k]];
            let col = self.cp(cols[k]);
            out[k * 6] = p.0 as f32;
            out[k * 6 + 1] = p.1 as f32;
            out[k * 6 + 2..k * 6 + 6].copy_from_slice(&col);
        }
        self.add_batch(KIND_POLY, false, &out, 3);
    }

    pub fn fill_poly(&mut self, pts: &[(f64, f64)], col: Col) {
        if pts.len() < 3 || col.a <= 0.0 {
            return;
        }
        let tris = triangulate(pts);
        for t in tris {
            self.emit_tri_idx(pts, t[0], t[1], t[2], [col, col, col]);
        }
    }

    /// Filled polygon with a vertical gradient.
    pub fn fill_poly_vgrad(&mut self, pts: &[(f64, f64)], top: Col, bottom: Col) {
        if pts.len() < 3 {
            return;
        }
        let (mut ymin, mut ymax) = (f64::INFINITY, f64::NEG_INFINITY);
        for p in pts {
            ymin = ymin.min(p.1);
            ymax = ymax.max(p.1);
        }
        let span = (ymax - ymin).max(1e-6);
        let tris = triangulate(pts);
        for t in tris {
            let mut cols = [top; 3];
            for k in 0..3 {
                let f = ((pts[t[k]].1 - ymin) / span) as f32;
                cols[k] = top.mix(bottom, f);
            }
            self.emit_tri_idx(pts, t[0], t[1], t[2], cols);
        }
    }

    /// Filled polygon whose colours ramp horizontally from `x0` to `x1`.
    pub fn fill_poly_xgrad(&mut self, pts: &[(f64, f64)], x0: f64, x1: f64, left: Col, right: Col) {
        if pts.len() < 3 {
            return;
        }
        let span = (x1 - x0).abs().max(1e-6);
        let tris = triangulate(pts);
        for t in tris {
            let mut cols = [left; 3];
            for k in 0..3 {
                let f = ((pts[t[k]].0 - x0) / span).clamp(0.0, 1.0) as f32;
                cols[k] = left.mix(right, f);
            }
            self.emit_tri_idx(pts, t[0], t[1], t[2], cols);
        }
    }

    /// Arbitrary vertex-coloured quad (corners in order: TL, TR, BR, BL).
    pub fn quad_colors(&mut self, pts: [(f64, f64); 4], cols: [Col; 4]) {
        self.tri(pts[0], pts[1], pts[2], cols[0], cols[1], cols[2]);
        self.tri(pts[0], pts[2], pts[3], cols[0], cols[2], cols[3]);
    }

    // ── text ───────────────────────────────────────────────────────────
    pub fn measure_text(&self, s: &str, face: Face, size: f64) -> f64 {
        self.measure_tracked(s, face, size, 0.0)
    }

    pub fn measure_tracked(&self, s: &str, face: Face, size: f64, tracking: f64) -> f64 {
        let widths = WIDTHS.with(|w| w.borrow()[face as usize]);
        let scale = size / FONT_PX as f64;
        let mut total = 0.0;
        let mut count = 0usize;
        for ch in s.chars() {
            let slot = glyph_slot(ch);
            let w = match slot {
                Some(i) if widths[i] > 0.0 => widths[i] as f64,
                _ => FONT_PX as f64 * 0.55,
            };
            total += w * scale;
            count += 1;
        }
        if count > 0 {
            total += tracking * (count - 1) as f64;
        }
        total
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_rot(
        &mut self,
        s: &str,
        x: f64,
        y: f64,
        face: Face,
        size: f64,
        col: Col,
        align: &str,
        tracking: f64,
        angle: f64,
    ) {
        if s.is_empty() || col.a <= 0.0 || size <= 0.0 {
            return;
        }
        let widths = WIDTHS.with(|w| w.borrow()[face as usize]);
        let scale = size / FONT_PX as f64;
        let total = self.measure_tracked(s, face, size, tracking);
        let mut pen = match align {
            "center" => -total * 0.5,
            "right" | "end" => -total,
            _ => 0.0,
        };
        let (sin_a, cos_a) = if angle == 0.0 {
            (0.0, 1.0)
        } else {
            angle.sin_cos()
        };
        let cp = self.cp(col);
        let gw = CELL_W as f64 * scale;
        let gh = CELL_H as f64 * scale;
        let cx_local = (CELL_W as f64 * 0.5 - CELL_PAD_X as f64) * scale;
        let cy_local = -size + CELL_H as f64 * 0.5 * scale;
        for ch in s.chars() {
            let slot = glyph_slot(ch);
            let adv = match slot {
                Some(i) if widths[i] > 0.0 => widths[i] as f64 * scale,
                _ => FONT_PX as f64 * 0.55 * scale,
            };
            if let Some(i) = slot {
                if !ch.is_whitespace() && adv > 0.0 {
                    let lx = pen + cx_local;
                    let ly = cy_local;
                    let cx = x + lx * cos_a - ly * sin_a;
                    let cy = y + lx * sin_a + ly * cos_a;
                    let col_i = (i as u32) % CELLS_PER_ROW;
                    let row_i = (i as u32) / CELLS_PER_ROW;
                    let u0 = col_i as f32 * CELL_W / ATLAS_W;
                    let v0 = row_i as f32 * CELL_H / ATLAS_H;
                    let u1 = (col_i as f32 + 1.0) * CELL_W / ATLAS_W;
                    let v1 = (row_i as f32 + 1.0) * CELL_H / ATLAS_H;
                    let mut f = [0.0f32; STRIDE_TEXT];
                    f[0] = cx as f32;
                    f[1] = cy as f32;
                    f[2] = gw as f32;
                    f[3] = gh as f32;
                    f[4] = cos_a as f32;
                    f[5] = sin_a as f32;
                    f[6] = u0;
                    f[7] = v0;
                    f[8] = u1;
                    f[9] = v1;
                    f[10..14].copy_from_slice(&cp);
                    // Text never breaks an open geometry batch: glyphs are
                    // accumulated and flushed as one final overlay batch.
                    self.text_data.extend_from_slice(&f);
                    self.text_count += 1;
                }
            }
            pen += adv + tracking;
        }
    }

    pub fn text(&mut self, s: &str, x: f64, y: f64, face: Face, size: f64, col: Col, align: &str) {
        self.text_rot(s, x, y, face, size, col, align, 0.0, 0.0);
    }

    pub fn text_tracked(
        &mut self,
        s: &str,
        x: f64,
        y: f64,
        face: Face,
        size: f64,
        col: Col,
        align: &str,
        tracking: f64,
    ) {
        self.text_rot(s, x, y, face, size, col, align, tracking, 0.0);
    }

    pub fn text_tracked_rot(
        &mut self,
        s: &str,
        x: f64,
        y: f64,
        face: Face,
        size: f64,
        col: Col,
        align: &str,
        tracking: f64,
        angle: f64,
    ) {
        self.text_rot(s, x, y, face, size, col, align, tracking, angle);
    }

    // ── simulation field textures ──────────────────────────────────────
    /// Submit a single-channel R8 simulation field (wave, liquid, Ising, RD).
    #[allow(clippy::too_many_arguments)]
    pub fn field(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        radius: f64,
        mode: u32,
        params: [f32; 4],
        data: &[u8],
        fw: u32,
        fh: u32,
    ) {
        self.field_impl(0, x, y, w, h, radius, mode, params, data, fw, fh);
    }

    /// Submit an RGBA8 field texture (Mixwell pigments, shaded terrain, or a
    /// custom game minimap). Command flag bit 1 tells the renderer to upload
    /// four bytes per texel instead of one.
    #[allow(clippy::too_many_arguments)]
    pub fn field_rgba(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        radius: f64,
        mode: u32,
        params: [f32; 4],
        rgba: &[u8],
        fw: u32,
        fh: u32,
    ) {
        self.field_impl(2, x, y, w, h, radius, mode, params, rgba, fw, fh);
    }

    #[allow(clippy::too_many_arguments)]
    fn field_impl(
        &mut self,
        flags: i32,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        radius: f64,
        mode: u32,
        params: [f32; 4],
        data: &[u8],
        fw: u32,
        fh: u32,
    ) {
        self.close_batch();
        let base = self.data.len() as i32;
        self.data.extend_from_slice(&[
            x as f32,
            y as f32,
            w as f32,
            h as f32,
            radius as f32,
            params[0],
            params[1],
            params[2],
            params[3],
        ]);
        let tex_off = self.tex.len() as i32;
        self.tex.extend_from_slice(data);
        let cl = self.clip.unwrap_or([-1.0, -1.0, -1.0, -1.0]);
        self.cmds.extend_from_slice(&[
            KIND_FIELD,
            flags,
            base,
            1,
            cl[0] as i32,
            cl[1] as i32,
            cl[2] as i32,
            cl[3] as i32,
            tex_off,
            fw as i32,
            fh as i32,
            mode as i32,
        ]);
        self.open = None;
    }

    /// Flush the deferred glyph overlay and close the frame.
    pub fn finish(&mut self) {
        self.close_batch();
        if self.text_count > 0 {
            let base = self.data.len() as i32;
            self.data.extend_from_slice(&self.text_data);
            self.cmds.extend_from_slice(&[
                KIND_TEXT,
                0,
                base,
                self.text_count,
                -1,
                -1,
                -1,
                -1,
                0,
                0,
                0,
                0,
            ]);
            self.text_data.clear();
            self.text_count = 0;
        }
    }
}

// ───────────────────────── polygon triangulation ───────────────────────
fn cross(o: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

fn point_in_tri(p: (f64, f64), a: (f64, f64), b: (f64, f64), c_: (f64, f64)) -> bool {
    let d1 = cross(a, b, p);
    let d2 = cross(b, c_, p);
    let d3 = cross(c_, a, p);
    let has_neg = d1 < -1e-12 || d2 < -1e-12 || d3 < -1e-12;
    let has_pos = d1 > 1e-12 || d2 > 1e-12 || d3 > 1e-12;
    !(has_neg && has_pos)
}

/// Triangulate a simple polygon (fan for convex, ear-clipping otherwise).
pub fn triangulate(pts: &[(f64, f64)]) -> Vec<[usize; 3]> {
    let n = pts.len();
    let mut out = Vec::with_capacity(n.saturating_sub(2));
    if n < 3 {
        return out;
    }
    // Convex quick path.
    let mut pos = false;
    let mut neg = false;
    for i in 0..n {
        let cr = cross(pts[i], pts[(i + 1) % n], pts[(i + 2) % n]);
        if cr > 1e-9 {
            pos = true;
        }
        if cr < -1e-9 {
            neg = true;
        }
    }
    if !(pos && neg) {
        for i in 1..(n - 1) {
            out.push([0, i, i + 1]);
        }
        return out;
    }
    let mut idx: Vec<usize> = (0..n).collect();
    let ccw = signed_area(pts) > 0.0;
    let mut guard = 0;
    while idx.len() > 3 && guard < n * n + 16 {
        guard += 1;
        let mut clipped = false;
        let m = idx.len();
        for i in 0..m {
            let ia = idx[(i + m - 1) % m];
            let ib = idx[i];
            let ic = idx[(i + 1) % m];
            let (a, b, c_) = (pts[ia], pts[ib], pts[ic]);
            let cr = cross(a, b, c_);
            let convex = if ccw { cr > 1e-12 } else { cr < -1e-12 };
            if !convex {
                continue;
            }
            let mut contains = false;
            for &j in &idx {
                if j == ia || j == ib || j == ic {
                    continue;
                }
                if point_in_tri(pts[j], a, b, c_) {
                    contains = true;
                    break;
                }
            }
            if contains {
                continue;
            }
            out.push(if ccw { [ia, ib, ic] } else { [ia, ic, ib] });
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        out.push([idx[0], idx[1], idx[2]]);
    }
    out
}

fn signed_area(pts: &[(f64, f64)]) -> f64 {
    let mut s = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        s += a.0 * b.1 - b.0 * a.1;
    }
    s * 0.5
}

// ───────────────────────── shared composite helpers ────────────────────
pub fn glow(p: &mut Painter, x: f64, y: f64, r: f64, col: Col) {
    p.glow(x, y, r, col);
}

pub fn star_field(
    p: &mut Painter,
    w: f64,
    h: f64,
    seed: u64,
    count: usize,
    tint: Col,
    max_alpha: f64,
) {
    let mut rng = Rng::new(seed);
    let mut glows: Vec<(f64, f64, f64, f64)> = Vec::with_capacity(count / 16 + 2);
    for i in 0..count {
        let x = rng.f() * w;
        let y = rng.f() * h;
        let r = 0.35 + rng.f().powi(3) * 1.5;
        let a = max_alpha * (0.25 + 0.75 * rng.f());
        p.fill_circle(x, y, r, tint.with_a(a));
        if i % 19 == 0 {
            glows.push((x, y, r * 7.0, a * 0.35));
        }
    }
    for (x, y, r, a) in glows {
        p.glow(x, y, r, tint.with_a(a));
    }
}

pub fn dot_grid(p: &mut Painter, x: f64, y: f64, w: f64, h: f64, step: f64, col: Col, radius: f64) {
    let mut gy = 0;
    let mut yy = y;
    while yy <= y + h + 0.1 {
        let mut xx = x;
        while xx <= x + w + 0.1 {
            p.fill_circle(xx, yy, radius, col);
            xx += step;
        }
        gy += 1;
        if gy > 400 {
            break;
        }
        yy += step;
    }
}

pub fn grid_lines(
    p: &mut Painter,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    step_x: f64,
    step_y: f64,
    col: Col,
    width: f64,
) {
    let mut xx = x;
    while xx <= x + w + 0.1 {
        p.line(xx, y, xx, y + h, col, width);
        xx += step_x;
    }
    let mut yy = y;
    while yy <= y + h + 0.1 {
        p.line(x, yy, x + w, yy, col, width);
        yy += step_y;
    }
}

// ───────────────────────────── drawing math ─────────────────────────────
pub fn wrap_pi(a: f64) -> f64 {
    let mut x = a % std::f64::consts::TAU;
    if x > std::f64::consts::PI {
        x -= std::f64::consts::TAU;
    }
    if x < -std::f64::consts::PI {
        x += std::f64::consts::TAU;
    }
    x
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Rng(pub u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / ((1u64 << 53) as f64)
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    pub fn u32(&mut self) -> u32 {
        (self.next() >> 32) as u32
    }
    pub fn usize(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

pub fn fmt(v: f64, decimals: usize) -> String {
    let s = format!("{:.*}", decimals, v);
    let (sign, rest) = if let Some(r) = s.strip_prefix('-') {
        ("-", r)
    } else {
        ("", s.as_str())
    };
    let (int_part, frac) = match rest.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (rest, None),
    };
    let mut out = String::new();
    let bytes = int_part.as_bytes();
    for (i, ch) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*ch as char);
    }
    match frac {
        Some(f) => format!("{}{}.{}", sign, out, f),
        None => format!("{}{}", sign, out),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgba_field_command_carries_flag_and_four_bytes_per_texel() {
        let mut p = Painter::new();
        p.begin(800.0, 600.0);
        p.field_rgba(
            10.0,
            20.0,
            200.0,
            100.0,
            8.0,
            FIELD_TERRAIN,
            [22.0, 0.0, 0.0, 0.0],
            &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            2,
            2,
        );
        p.finish();
        assert_eq!(p.cmds.len(), CMD_LEN);
        assert_eq!(p.cmds[0], KIND_FIELD);
        assert_eq!(p.cmds[1], 2, "RGBA upload flag bit");
        assert_eq!(p.cmds[8], 0);
        assert_eq!(p.cmds[9], 2);
        assert_eq!(p.cmds[10], 2);
        assert_eq!(p.cmds[11], FIELD_TERRAIN as i32);
        assert_eq!(p.tex.len(), 12);
        assert_eq!(p.data[5], 22.0);
    }
}
