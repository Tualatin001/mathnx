//! Pure-Rust software rasteriser for the KINETICA `Painter` paint list on a
//! browser Canvas 2D context (via `web-sys`; no handwritten JavaScript).
//!
//! Coverage of the packed command stream (`gfx.rs`):
//!   * `KIND_SHAPE`  — rounded rects, outlines, ellipses, soft glows, lit orbs,
//!                     solid + 2/3-stop linear/radial gradients, rotation.
//!   * `KIND_LINE`   — capsule lines, soft bloom lines, batched strokes.
//!   * `KIND_POLY`   — vertex-coloured triangles / meshes / filled polygons.
//!   * `KIND_TEXT`   — per-glyph quads mapped back through the shared charset.
//!   * `KIND_FIELD`  — R8 / RGBA8 simulation fields with software shaders for
//!                     wave, SPH liquid, Ising, reaction–diffusion, Mixwell,
//!                     terrain and MPM splats.
//!   * `KIND_BG`     — studio gradient + additive glows + vignette.
//!
//! All commands honour their axis-aligned clip rectangle and malformed
//! commands are skipped defensively rather than panicking in WASM.

use lattice_sim::gfx::{
    ASCII_CHARS, CELLS_PER_ROW, CELL_H, CELL_PAD_X, CELL_W, EXTRA_CHARS, FONT_PX, GLYPH_ROWS,
    KIND_BG, KIND_FIELD, KIND_LINE, KIND_POLY, KIND_SHAPE, KIND_TEXT, STRIDE_LINE, STRIDE_POLY,
    STRIDE_SHAPE, STRIDE_TEXT,
};
use lattice_sim::Painter;
use std::cell::Cell;
use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasGradient, CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

const TAU: f64 = std::f64::consts::TAU;
const PI: f64 = std::f64::consts::PI;

thread_local! {
    static FONT_READY: Cell<bool> = const { Cell::new(false) };
}

fn charset() -> Vec<char> {
    let mut out: Vec<char> = ASCII_CHARS.chars().collect();
    out.extend(EXTRA_CHARS.chars());
    out.truncate(144);
    out
}

/// Measure the shared glyph charset with the browser's text engine and push
/// advances into the simulator's paint-list layout metrics (once per page).
pub fn ensure_font_metrics() {
    if FONT_READY.with(|f| f.get()) {
        return;
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(doc) = window.document() else { return };
    let Ok(el) = doc.create_element("canvas") else {
        return;
    };
    let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>() else {
        return;
    };
    let Ok(Some(ctx_val)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(ctx) = ctx_val.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };
    const FONTS: [&str; 5] = [
        "400 48px Manrope, 'DejaVu Sans', sans-serif",
        "600 48px Manrope, 'DejaVu Sans', sans-serif",
        "400 48px 'JetBrains Mono', 'DejaVu Sans Mono', monospace",
        "500 48px 'JetBrains Mono', 'DejaVu Sans Mono', monospace",
        "italic 400 48px Fraunces, 'DejaVu Serif', serif",
    ];
    let chars = charset();
    for (face, font) in FONTS.iter().enumerate() {
        ctx.set_font(font);
        let mut widths = vec![FONT_PX * 0.55; chars.len()];
        for (i, ch) in chars.iter().enumerate() {
            let mut buf = [0u8; 4];
            let s = ch.encode_utf8(&mut buf);
            if let Ok(m) = ctx.measure_text(s) {
                let w = m.width();
                if w.is_finite() && w > 0.0 {
                    widths[i] = w as f32;
                }
            }
        }
        lattice_sim::gfx::set_metrics(face, &widths);
    }
    FONT_READY.with(|f| f.set(true));
}

/// Owns a reusable offscreen canvas for software-rendered simulation fields.
pub struct PaintRenderer {
    field_canvas: HtmlCanvasElement,
    field_ctx: CanvasRenderingContext2d,
    field_w: u32,
    field_h: u32,
    field_buf: Vec<u8>,
}

impl PaintRenderer {
    pub fn new() -> Option<Self> {
        ensure_font_metrics();
        let doc = web_sys::window()?.document()?;
        let el = doc.create_element("canvas").ok()?;
        let field_canvas = el.dyn_into::<HtmlCanvasElement>().ok()?;
        let ctx = field_canvas
            .get_context("2d")
            .ok()??
            .dyn_into::<CanvasRenderingContext2d>()
            .ok()?;
        Some(Self {
            field_canvas,
            field_ctx: ctx,
            field_w: 0,
            field_h: 0,
            field_buf: Vec::new(),
        })
    }

    /// Paint `painter` onto `canvas`, scaling the logical paint-list coordinate
    /// space to the element's CSS box with device-pixel-ratio backing store.
    pub fn render_painter(
        &mut self,
        canvas: &HtmlCanvasElement,
        painter: &Painter,
    ) -> Result<(), JsValue> {
        let css_w = canvas.client_width() as f64;
        let css_h = canvas.client_height() as f64;
        if css_w < 2.0 || css_h < 2.0 {
            return Ok(());
        }
        let dpr = web_sys::window()
            .map(|w| w.device_pixel_ratio())
            .filter(|d| d.is_finite() && *d > 0.0)
            .unwrap_or(1.0)
            .clamp(1.0, 3.0);
        let bw = ((css_w * dpr).round() as u32).max(1);
        let bh = ((css_h * dpr).round() as u32).max(1);
        if canvas.width() != bw {
            canvas.set_width(bw);
        }
        if canvas.height() != bh {
            canvas.set_height(bh);
        }
        let ctx = canvas
            .get_context("2d")?
            .ok_or_else(|| JsValue::from_str("no 2d context"))?
            .dyn_into::<CanvasRenderingContext2d>()?;

        let pw = painter.w.max(1.0) as f64;
        let ph = painter.h.max(1.0) as f64;
        let sx = dpr * css_w / pw;
        let sy = dpr * css_h / ph;
        ctx.set_transform(sx, 0.0, 0.0, sy, 0.0, 0.0)?;
        ctx.clear_rect(0.0, 0.0, pw, ph);
        ctx.set_global_alpha(1.0);
        ctx.set_global_composite_operation("source-over")?;
        ctx.set_line_cap("round");
        ctx.set_line_join("round");
        ctx.set_text_baseline("alphabetic");
        ctx.set_text_align("left");
        ctx.set_image_smoothing_enabled(true);

        let cmds = painter.cmds();
        let data = painter.data();
        let tex = painter.tex();
        for chunk in cmds.chunks_exact(12) {
            let kind = chunk[0];
            let flags = chunk[1];
            let base = chunk[2];
            let count = chunk[3];
            let clip = clip_rect(chunk);
            if let Some(r) = clip {
                if r.2 <= 0.0 || r.3 <= 0.0 {
                    continue;
                }
                ctx.save();
                ctx.begin_path();
                ctx.rect(r.0, r.1, r.2, r.3);
                ctx.clip();
            }
            let res = match kind {
                KIND_SHAPE => draw_shapes(&ctx, data, base, count),
                KIND_LINE => draw_lines(&ctx, data, base, count),
                KIND_POLY => draw_polys(&ctx, data, base, count),
                KIND_TEXT => draw_texts(&ctx, data, base, count),
                KIND_FIELD => self.draw_field(&ctx, data, tex, base, flags, chunk, count),
                KIND_BG => draw_bg(&ctx, data, base, count, pw, ph),
                _ => Ok(()),
            };
            if clip.is_some() {
                ctx.restore();
            }
            res?;
            ctx.set_global_composite_operation("source-over")?;
            ctx.set_global_alpha(1.0);
        }
        Ok(())
    }

    fn draw_field(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        data: &[f32],
        tex: &[u8],
        base: i32,
        flags: i32,
        chunk: &[i32],
        _count: i32,
    ) -> Result<(), JsValue> {
        let off = base.max(0) as usize;
        if off + 9 > data.len() {
            return Ok(());
        }
        let x = data[off] as f64;
        let y = data[off + 1] as f64;
        let w = data[off + 2] as f64;
        let h = data[off + 3] as f64;
        let radius = data[off + 4] as f64;
        let params = [data[off + 5], data[off + 6], data[off + 7], data[off + 8]];
        if !(x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0)
        {
            return Ok(());
        }
        let fw = chunk[9];
        let fh = chunk[10];
        let mode = chunk[11];
        if !(1..=1024).contains(&fw) || !(1..=1024).contains(&fh) {
            return Ok(());
        }
        let (fw, fh) = (fw as usize, fh as usize);
        let rgba = (flags & 2) != 0;
        let channels = if rgba { 4usize } else { 1usize };
        let needed = match fw.checked_mul(fh).and_then(|n| n.checked_mul(channels)) {
            Some(n) => n,
            None => return Ok(()),
        };
        let toff = chunk[8];
        if toff < 0 || (toff as usize).saturating_add(needed) > tex.len() {
            return Ok(());
        }
        let src = &tex[toff as usize..toff as usize + needed];
        let field = FieldSrc {
            tex: src,
            fw,
            fh,
            rgba,
            rect_w: w.max(1.0),
            rect_h: h.max(1.0),
        };
        self.field_buf.clear();
        self.field_buf.resize(fw * fh * 4, 0);
        render_field_shader(mode, params, &field, &mut self.field_buf);
        if self.field_w != fw as u32 {
            self.field_canvas.set_width(fw as u32);
            self.field_w = fw as u32;
        }
        if self.field_h != fh as u32 {
            self.field_canvas.set_height(fh as u32);
            self.field_h = fh as u32;
        }
        let img = ImageData::new_with_u8_clamped_array_and_sh(
            Clamped(&self.field_buf),
            fw as u32,
            fh as u32,
        )?;
        self.field_ctx.put_image_data(&img, 0.0, 0.0)?;

        ctx.save();
        let pts = rrect_points(
            x + w * 0.5,
            y + h * 0.5,
            w * 0.5,
            h * 0.5,
            radius.max(0.0),
            1.0,
            0.0,
        );
        trace_poly(ctx, &pts);
        ctx.clip();
        ctx.set_image_smoothing_enabled(true);
        ctx.draw_image_with_html_canvas_element_and_dw_and_dh(&self.field_canvas, x, y, w, h)?;
        ctx.restore();
        Ok(())
    }
}

// ───────────────────────────── helpers ─────────────────────────────────

fn clip_rect(chunk: &[i32]) -> Option<(f64, f64, f64, f64)> {
    let x = chunk[4];
    let y = chunk[5];
    let w = chunk[6];
    let h = chunk[7];
    if x == -1 && y == -1 && w == -1 && h == -1 {
        None
    } else if w < 0 || h < 0 {
        Some((x as f64, y as f64, 0.0, 0.0))
    } else {
        Some((x as f64, y as f64, w as f64, h as f64))
    }
}

fn css_col(c: [f32; 4]) -> String {
    let r = (c[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let g = (c[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let b = (c[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let a = c[3].clamp(0.0, 1.0);
    if a >= 0.999 {
        format!("rgb({r},{g},{b})")
    } else {
        format!("rgba({r},{g},{b},{a:.4})")
    }
}

fn css_col_mul(c: [f32; 4], mul: f32) -> String {
    css_col([c[0], c[1], c[2], (c[3] * mul).clamp(0.0, 1.0)])
}

fn add_stops(g: &CanvasGradient, stops: &[(f32, String)]) {
    for (t, col) in stops {
        let _ = g.add_color_stop(t.clamp(0.0, 1.0), col);
    }
}

fn trace_poly(ctx: &CanvasRenderingContext2d, pts: &[(f64, f64)]) {
    if pts.len() < 2 {
        return;
    }
    ctx.begin_path();
    ctx.move_to(pts[0].0, pts[0].1);
    for p in &pts[1..] {
        ctx.line_to(p.0, p.1);
    }
    ctx.close_path();
}

fn rrect_points(cx: f64, cy: f64, hw: f64, hh: f64, r: f64, cs: f64, sn: f64) -> Vec<(f64, f64)> {
    let hw = hw.max(0.0);
    let hh = hh.max(0.0);
    let r = r.clamp(0.0, hw.min(hh));
    let mut local: Vec<(f64, f64)> = Vec::with_capacity(40);
    if r < 0.05 {
        local.push((-hw, -hh));
        local.push((hw, -hh));
        local.push((hw, hh));
        local.push((-hw, hh));
    } else {
        let seg = 8usize;
        let corners = [
            (-hw + r, -hh + r, PI),
            (hw - r, -hh + r, 1.5 * PI),
            (hw - r, hh - r, 0.0),
            (-hw + r, hh - r, 0.5 * PI),
        ];
        for (ccx, ccy, a0) in corners {
            for k in 0..=seg {
                let a = a0 + 0.5 * PI * k as f64 / seg as f64;
                local.push((ccx + r * a.cos(), ccy + r * a.sin()));
            }
        }
    }
    local
        .into_iter()
        .map(|(x, y)| (cx + x * cs - y * sn, cy + x * sn + y * cs))
        .collect()
}

fn ellipse_points(cx: f64, cy: f64, rx: f64, ry: f64, rot: f64) -> Vec<(f64, f64)> {
    let (sn, cs) = rot.sin_cos();
    let n = ((rx.abs().max(ry.abs()) * 2.0).clamp(12.0, 48.0).ceil() as usize).max(12);
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let a = TAU * i as f64 / n as f64;
        let x = rx * a.cos();
        let y = ry * a.sin();
        pts.push((cx + x * cs - y * sn, cy + x * sn + y * cs));
    }
    pts
}

fn f32_at(data: &[f32], i: usize) -> f32 {
    data.get(i).copied().unwrap_or(0.0)
}

fn col_at(data: &[f32], i: usize) -> [f32; 4] {
    [
        f32_at(data, i),
        f32_at(data, i + 1),
        f32_at(data, i + 2),
        f32_at(data, i + 3),
    ]
}

fn col_finite(c: [f32; 4]) -> bool {
    c.iter().all(|v| v.is_finite())
}

// ───────────────────────────── shapes ──────────────────────────────────

fn draw_shapes(
    ctx: &CanvasRenderingContext2d,
    data: &[f32],
    base: i32,
    count: i32,
) -> Result<(), JsValue> {
    let base = base.max(0) as usize;
    let count = count.max(0) as usize;
    for i in 0..count {
        let o = match base.checked_add(i * STRIDE_SHAPE) {
            Some(v) if v + STRIDE_SHAPE <= data.len() => v,
            _ => break,
        };
        let cx = f32_at(data, o) as f64;
        let cy = f32_at(data, o + 1) as f64;
        let hw = f32_at(data, o + 2) as f64;
        let hh = f32_at(data, o + 3) as f64;
        let cs = f32_at(data, o + 4) as f64;
        let sn = f32_at(data, o + 5) as f64;
        let kind = f32_at(data, o + 6).round() as i32;
        let p1 = f32_at(data, o + 7) as f64;
        let p2 = f32_at(data, o + 8) as f64;
        let ca = col_at(data, o + 12);
        let cb = col_at(data, o + 16);
        let cc = col_at(data, o + 20);
        if !(cx.is_finite() && cy.is_finite() && hw.is_finite() && hh.is_finite())
            || hw <= 0.0
            || hh <= 0.0
        {
            continue;
        }
        let cs = if cs.is_finite() { cs } else { 1.0 };
        let sn = if sn.is_finite() { sn } else { 0.0 };
        match kind {
            0 => {
                // rounded rect fill with optional gradient
                let pts = rrect_points(cx, cy, hw, hh, p1, cs, sn);
                trace_poly(ctx, &pts);
                let mode = p2.round() as i32;
                if mode <= 0 {
                    if !col_finite(ca) || ca[3] <= 0.0 {
                        continue;
                    }
                    ctx.set_fill_style_str(&css_col(ca));
                } else {
                    let dir_x = (cs, sn);
                    let dir_y = (-sn, cs);
                    let grad = match mode {
                        1 | 5 => {
                            let g = ctx.create_linear_gradient(
                                cx - dir_y.0 * hh,
                                cy - dir_y.1 * hh,
                                cx + dir_y.0 * hh,
                                cy + dir_y.1 * hh,
                            );
                            if mode == 1 {
                                add_stops(&g, &[(0.0, css_col(ca)), (1.0, css_col(cb))]);
                            } else {
                                add_stops(
                                    &g,
                                    &[(0.0, css_col(ca)), (0.5, css_col(cb)), (1.0, css_col(cc))],
                                );
                            }
                            Some(g)
                        }
                        2 | 6 => {
                            let g = ctx.create_linear_gradient(
                                cx - dir_x.0 * hw,
                                cy - dir_x.1 * hw,
                                cx + dir_x.0 * hw,
                                cy + dir_x.1 * hw,
                            );
                            if mode == 2 {
                                add_stops(&g, &[(0.0, css_col(ca)), (1.0, css_col(cb))]);
                            } else {
                                add_stops(
                                    &g,
                                    &[(0.0, css_col(ca)), (0.5, css_col(cb)), (1.0, css_col(cc))],
                                );
                            }
                            Some(g)
                        }
                        3 => {
                            let g = ctx.create_linear_gradient(
                                cx - dir_x.0 * hw - dir_y.0 * hh,
                                cy - dir_x.1 * hw - dir_y.1 * hh,
                                cx + dir_x.0 * hw + dir_y.0 * hh,
                                cy + dir_x.1 * hw + dir_y.1 * hh,
                            );
                            add_stops(&g, &[(0.0, css_col(ca)), (1.0, css_col(cb))]);
                            Some(g)
                        }
                        _ => {
                            let rad = (hw * hw + hh * hh).sqrt().max(0.001);
                            ctx.create_radial_gradient(cx, cy, 0.0, cx, cy, rad)
                                .ok()
                                .map(|g| {
                                    add_stops(&g, &[(0.0, css_col(ca)), (1.0, css_col(cb))]);
                                    g
                                })
                        }
                    };
                    if let Some(g) = grad {
                        ctx.set_fill_style_canvas_gradient(&g);
                    } else {
                        continue;
                    }
                }
                ctx.fill();
            }
            1 => {
                // rounded rect outline
                if !col_finite(ca) || p2 <= 0.0 || ca[3] <= 0.0 {
                    continue;
                }
                let pts = rrect_points(cx, cy, hw, hh, p1, cs, sn);
                trace_poly(ctx, &pts);
                ctx.set_stroke_style_str(&css_col(ca));
                ctx.set_line_width(p2.max(0.5));
                ctx.stroke();
            }
            2 => {
                // ellipse fill (solid or radial gradient)
                let rot = sn.atan2(cs);
                let rx = hw;
                let ry = hh;
                let mode = p1.round() as i32;
                if mode <= 0 {
                    if !col_finite(ca) || ca[3] <= 0.0 {
                        continue;
                    }
                    let pts = ellipse_points(cx, cy, rx, ry, rot);
                    trace_poly(ctx, &pts);
                    ctx.set_fill_style_str(&css_col(ca));
                    ctx.fill();
                } else {
                    ctx.save();
                    ctx.translate(cx, cy)?;
                    ctx.rotate(rot)?;
                    ctx.scale(rx.max(0.0001), ry.max(0.0001))?;
                    if let Ok(g) = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, 1.0) {
                        match mode {
                            1 => add_stops(&g, &[(0.0, css_col(ca)), (1.0, css_col(cb))]),
                            2 => add_stops(
                                &g,
                                &[(0.0, css_col(ca)), (0.5, css_col(cb)), (1.0, css_col(cc))],
                            ),
                            _ => {
                                let mix = |t: f64| -> [f32; 4] {
                                    let t = t as f32;
                                    [
                                        ca[0] + (cb[0] - ca[0]) * t,
                                        ca[1] + (cb[1] - ca[1]) * t,
                                        ca[2] + (cb[2] - ca[2]) * t,
                                        ca[3] + (cb[3] - ca[3]) * t,
                                    ]
                                };
                                let mut stops = Vec::new();
                                for k in 0..=6 {
                                    let q = 0.35 + (1.0 - 0.35) * k as f64 / 6.0;
                                    let t = smoothstep_f(0.35, 1.0, q);
                                    stops.push((q as f32, css_col(mix(t))));
                                }
                                add_stops(&g, &stops);
                            }
                        }
                        ctx.set_fill_style_canvas_gradient(&g);
                        ctx.begin_path();
                        let _ = ctx.arc(0.0, 0.0, 1.0, 0.0, TAU);
                        ctx.fill();
                    }
                    ctx.restore();
                }
            }
            3 => {
                // soft radial glow (quadratic falloff)
                if !col_finite(ca) || ca[3] <= 0.0 {
                    continue;
                }
                let rot = sn.atan2(cs);
                ctx.save();
                ctx.translate(cx, cy)?;
                ctx.rotate(rot)?;
                ctx.scale(hw.max(0.0001), hh.max(0.0001))?;
                if let Ok(g) = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, 1.0) {
                    let stops = [
                        (0.0f32, 1.0f32),
                        (0.25, 0.5625),
                        (0.5, 0.25),
                        (0.75, 0.0625),
                        (1.0, 0.0),
                    ];
                    for (q, f) in stops {
                        let _ = g.add_color_stop(q, &css_col_mul(ca, f));
                    }
                    ctx.set_fill_style_canvas_gradient(&g);
                    ctx.begin_path();
                    let _ = ctx.arc(0.0, 0.0, 1.0, 0.0, TAU);
                    ctx.fill();
                }
                ctx.restore();
            }
            4 => {
                // lit sphere with highlight, dark rim and specular
                if !(col_finite(ca) && col_finite(cb)) || ca[3] <= 0.0 {
                    continue;
                }
                let rot = sn.atan2(cs);
                ctx.save();
                ctx.translate(cx, cy)?;
                ctx.rotate(rot)?;
                ctx.scale(hw.max(0.0001), hh.max(0.0001))?;
                ctx.begin_path();
                let _ = ctx.arc(0.0, 0.0, 1.0, 0.0, TAU);
                ctx.clip();
                // base lit gradient
                if let Ok(g) = ctx.create_radial_gradient(-0.36, -0.40, 0.0, -0.36, -0.40, 1.30) {
                    let mix = |t: f32| -> [f32; 4] {
                        [
                            ca[0] + (cb[0] - ca[0]) * t,
                            ca[1] + (cb[1] - ca[1]) * t,
                            ca[2] + (cb[2] - ca[2]) * t,
                            ca[3],
                        ]
                    };
                    let stops = [
                        (0.0f32, mix(0.0)),
                        (0.25, mix(smoothstep_f(0.02, 0.82, 0.25) as f32)),
                        (0.50, mix(smoothstep_f(0.02, 0.82, 0.50) as f32)),
                        (0.632, mix(1.0)),
                        (1.0, mix(1.0)),
                    ];
                    let st: Vec<(f32, String)> =
                        stops.iter().map(|(t, c)| (*t, css_col(*c))).collect();
                    add_stops(&g, &st);
                    ctx.set_fill_style_canvas_gradient(&g);
                    ctx.begin_path();
                    let _ = ctx.arc(0.0, 0.0, 1.0, 0.0, TAU);
                    ctx.fill();
                }
                // dark rim
                if let Ok(g) = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, 1.0) {
                    let mut st = Vec::new();
                    for k in 0..=6 {
                        let q = 0.70 + 0.30 * k as f32 / 6.0;
                        let f = smoothstep_f(0.70, 1.0, q as f64) as f32 * 0.58;
                        st.push((q, format!("rgba(4,5,9,{:.4})", f * ca[3].clamp(0.0, 1.0))));
                    }
                    add_stops(&g, &st);
                    ctx.set_fill_style_canvas_gradient(&g);
                    ctx.begin_path();
                    let _ = ctx.arc(0.0, 0.0, 1.0, 0.0, TAU);
                    ctx.fill();
                }
                // specular highlight
                if let Ok(g) = ctx.create_radial_gradient(-0.331, -0.368, 0.0, -0.331, -0.368, 0.34)
                {
                    let a = ca[3].clamp(0.0, 1.0);
                    add_stops(
                        &g,
                        &[
                            (0.0, format!("rgba(255,250,240,{:.4})", 0.92 * a)),
                            (0.5, format!("rgba(255,250,240,{:.4})", 0.46 * a)),
                            (1.0, "rgba(255,250,240,0)".to_string()),
                        ],
                    );
                    ctx.set_fill_style_canvas_gradient(&g);
                    ctx.begin_path();
                    let _ = ctx.arc(-0.331, -0.368, 0.34, 0.0, TAU);
                    ctx.fill();
                }
                ctx.restore();
            }
            _ => {
                // ellipse outline / ring
                if !col_finite(ca) || p1 <= 0.0 || ca[3] <= 0.0 {
                    continue;
                }
                let rot = sn.atan2(cs);
                let pts = ellipse_points(cx, cy, hw, hh, rot);
                trace_poly(ctx, &pts);
                ctx.set_stroke_style_str(&css_col(ca));
                ctx.set_line_width(p1.max(0.5));
                ctx.stroke();
            }
        }
    }
    Ok(())
}

// ───────────────────────────── lines ───────────────────────────────────

struct LineStyle {
    width: f32,
    soft: bool,
    col: [f32; 4],
}

impl LineStyle {
    fn same(&self, o: &LineStyle) -> bool {
        self.soft == o.soft
            && (self.width - o.width).abs() < 1e-4
            && (self.col[0] - o.col[0]).abs() < 1e-4
            && (self.col[1] - o.col[1]).abs() < 1e-4
            && (self.col[2] - o.col[2]).abs() < 1e-4
            && (self.col[3] - o.col[3]).abs() < 1e-4
    }
}

fn stroke_soft(ctx: &CanvasRenderingContext2d, width: f64, col: [f32; 4]) {
    // Approximate the shader's quadratic soft capsule with nested strokes.
    let passes = [(1.0, 0.30), (0.64, 0.34), (0.30, 0.46)];
    for (k, a) in passes {
        ctx.set_stroke_style_str(&css_col_mul(col, a));
        ctx.set_line_width((width * k).max(0.5));
        ctx.stroke();
    }
}

fn draw_lines(
    ctx: &CanvasRenderingContext2d,
    data: &[f32],
    base: i32,
    count: i32,
) -> Result<(), JsValue> {
    let base = base.max(0) as usize;
    let count = count.max(0) as usize;
    let mut i = 0usize;
    while i < count {
        let o = match base.checked_add(i * STRIDE_LINE) {
            Some(v) if v + STRIDE_LINE <= data.len() => v,
            _ => break,
        };
        let width = f32_at(data, o + 4);
        let soft = f32_at(data, o + 5) > 0.5;
        let col = col_at(data, o + 6);
        let style = LineStyle { width, soft, col };
        if !width.is_finite() || width <= 0.0 || !col_finite(col) || col[3] <= 0.0 {
            i += 1;
            continue;
        }
        let mut j = i;
        ctx.begin_path();
        while j < count {
            let oo = match base.checked_add(j * STRIDE_LINE) {
                Some(v) if v + STRIDE_LINE <= data.len() => v,
                _ => break,
            };
            let w = f32_at(data, oo + 4);
            let s = f32_at(data, oo + 5) > 0.5;
            let c = col_at(data, oo + 6);
            let st = LineStyle {
                width: w,
                soft: s,
                col: c,
            };
            if !st.same(&style) {
                break;
            }
            let x1 = f32_at(data, oo) as f64;
            let y1 = f32_at(data, oo + 1) as f64;
            let x2 = f32_at(data, oo + 2) as f64;
            let y2 = f32_at(data, oo + 3) as f64;
            if x1.is_finite() && y1.is_finite() && x2.is_finite() && y2.is_finite() {
                let dx = x2 - x1;
                let dy = y2 - y1;
                if dx * dx + dy * dy > 1e-9 {
                    ctx.move_to(x1, y1);
                    ctx.line_to(x2, y2);
                }
            }
            j += 1;
        }
        let w = (style.width as f64).max(0.5);
        if style.soft {
            stroke_soft(ctx, w, style.col);
        } else {
            ctx.set_stroke_style_str(&css_col(style.col));
            ctx.set_line_width(w);
            ctx.stroke();
        }
        i = j.max(i + 1);
    }
    Ok(())
}

// ───────────────────────────── polygons ────────────────────────────────

fn col_distance(a: [f32; 4], b: [f32; 4]) -> f32 {
    let dr = a[0] - b[0];
    let dg = a[1] - b[1];
    let db = a[2] - b[2];
    let da = a[3] - b[3];
    dr * dr + dg * dg + db * db + da * da
}

fn draw_polys(
    ctx: &CanvasRenderingContext2d,
    data: &[f32],
    base: i32,
    count: i32,
) -> Result<(), JsValue> {
    let base = base.max(0) as usize;
    let verts = count.max(0) as usize;
    let tris = verts / 3;
    let mut pending: Option<String> = None;
    let add_tri = |ctx: &CanvasRenderingContext2d, p: [(f64, f64); 3]| {
        ctx.move_to(p[0].0, p[0].1);
        ctx.line_to(p[1].0, p[1].1);
        ctx.line_to(p[2].0, p[2].1);
        ctx.close_path();
    };
    for t in 0..tris {
        let vo = base + t * 3 * STRIDE_POLY;
        if vo + 3 * STRIDE_POLY > data.len() {
            break;
        }
        let mut pts = [(0.0f64, 0.0f64); 3];
        let mut cols = [[0.0f32; 4]; 3];
        let mut ok = true;
        for k in 0..3 {
            let o = vo + k * STRIDE_POLY;
            let x = f32_at(data, o) as f64;
            let y = f32_at(data, o + 1) as f64;
            let c = col_at(data, o + 2);
            if !(x.is_finite() && y.is_finite()) || !col_finite(c) {
                ok = false;
                break;
            }
            pts[k] = (x, y);
            cols[k] = c;
        }
        if !ok {
            continue;
        }
        let max_d = col_distance(cols[0], cols[1])
            .max(col_distance(cols[1], cols[2]))
            .max(col_distance(cols[2], cols[0]));
        if max_d <= 0.020 || (cols[0][3] <= 0.0 && cols[1][3] <= 0.0 && cols[2][3] <= 0.0) {
            // Smooth/flat shading: average colour and batch consecutive equal
            // fills into one path to keep dense meshes fast.
            if max_d <= 1e-7 {
                if cols[0][3] <= 0.0 {
                    continue;
                }
                let key = css_col(cols[0]);
                if pending.as_deref() != Some(key.as_str()) {
                    if pending.is_some() {
                        ctx.fill();
                    }
                    ctx.begin_path();
                    ctx.set_fill_style_str(&key);
                    pending = Some(key);
                }
                add_tri(ctx, pts);
            } else {
                if pending.is_some() {
                    ctx.fill();
                    pending = None;
                }
                let avg = [
                    (cols[0][0] + cols[1][0] + cols[2][0]) / 3.0,
                    (cols[0][1] + cols[1][1] + cols[2][1]) / 3.0,
                    (cols[0][2] + cols[1][2] + cols[2][2]) / 3.0,
                    (cols[0][3] + cols[1][3] + cols[2][3]) / 3.0,
                ];
                if avg[3] <= 0.0 {
                    continue;
                }
                trace_pts(ctx, &pts);
                ctx.set_fill_style_str(&css_col(avg));
                ctx.fill();
            }
        } else {
            if pending.is_some() {
                ctx.fill();
                pending = None;
            }
            draw_gradient_tri(ctx, pts, cols);
        }
    }
    if pending.is_some() {
        ctx.fill();
    }
    Ok(())
}

fn trace_pts(ctx: &CanvasRenderingContext2d, pts: &[(f64, f64); 3]) {
    ctx.begin_path();
    ctx.move_to(pts[0].0, pts[0].1);
    ctx.line_to(pts[1].0, pts[1].1);
    ctx.line_to(pts[2].0, pts[2].1);
    ctx.close_path();
}

fn draw_gradient_tri(ctx: &CanvasRenderingContext2d, pts: [(f64, f64); 3], cols: [[f32; 4]; 3]) {
    // Choose the vertex pair with the strongest colour separation and build a
    // linear gradient between them, placing the third vertex as a mid stop.
    let pairs = [(0usize, 1usize, 2usize), (1, 2, 0), (2, 0, 1)];
    let mut best = pairs[0];
    let mut best_d = -1.0f32;
    for p in pairs {
        let d = col_distance(cols[p.0], cols[p.1]);
        if d > best_d {
            best_d = d;
            best = p;
        }
    }
    let (ia, ib, ic) = best;
    let (pa, pb, pc) = (pts[ia], pts[ib], pts[ic]);
    let ax = pb.0 - pa.0;
    let ay = pb.1 - pa.1;
    let len2 = ax * ax + ay * ay;
    if len2 < 1e-9
        || !(pa.0.is_finite()
            && pa.1.is_finite()
            && pb.0.is_finite()
            && pb.1.is_finite()
            && pc.0.is_finite()
            && pc.1.is_finite())
    {
        let avg = [
            (cols[0][0] + cols[1][0] + cols[2][0]) / 3.0,
            (cols[0][1] + cols[1][1] + cols[2][1]) / 3.0,
            (cols[0][2] + cols[1][2] + cols[2][2]) / 3.0,
            (cols[0][3] + cols[1][3] + cols[2][3]) / 3.0,
        ];
        trace_pts(ctx, &pts);
        ctx.set_fill_style_str(&css_col(avg));
        ctx.fill();
        return;
    }
    let tc = (((pc.0 - pa.0) * ax + (pc.1 - pa.1) * ay) / len2).clamp(0.0, 1.0) as f32;
    let g = ctx.create_linear_gradient(pa.0, pa.1, pb.0, pb.1);
    let mut stops: Vec<(f32, String)> = vec![(0.0, css_col(cols[ia])), (1.0, css_col(cols[ib]))];
    if tc > 0.002 && tc < 0.998 {
        stops.push((tc, css_col(cols[ic])));
    }
    stops.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    add_stops(&g, &stops);
    trace_pts(ctx, &pts);
    ctx.set_fill_style_canvas_gradient(&g);
    ctx.fill();
}

// ───────────────────────────── text ────────────────────────────────────

fn draw_texts(
    ctx: &CanvasRenderingContext2d,
    data: &[f32],
    base: i32,
    count: i32,
) -> Result<(), JsValue> {
    let base = base.max(0) as usize;
    let count = count.max(0) as usize;
    let chars = charset();
    ctx.set_text_baseline("alphabetic");
    ctx.set_text_align("left");
    let mut last_size = -1.0f32;
    let mut last_mono = false;
    let mut last_col = String::new();
    for i in 0..count {
        let o = match base.checked_add(i * STRIDE_TEXT) {
            Some(v) if v + STRIDE_TEXT <= data.len() => v,
            _ => break,
        };
        let cx = f32_at(data, o) as f64;
        let cy = f32_at(data, o + 1) as f64;
        let gw = f32_at(data, o + 2) as f64;
        let gh = f32_at(data, o + 3) as f64;
        let cs = f32_at(data, o + 4) as f64;
        let sn = f32_at(data, o + 5) as f64;
        let u0 = f32_at(data, o + 6);
        let v0 = f32_at(data, o + 7);
        let col = col_at(data, o + 10);
        if !(cx.is_finite()
            && cy.is_finite()
            && gw.is_finite()
            && gh.is_finite()
            && cs.is_finite()
            && sn.is_finite())
        {
            continue;
        }
        if gh <= 0.0 || gw <= 0.0 || !col_finite(col) || col[3] <= 0.0 {
            continue;
        }
        let col_i = (u0 * CELLS_PER_ROW as f32).round() as i32;
        let row_i = (v0 * GLYPH_ROWS as f32).round() as i32;
        if !(0..CELLS_PER_ROW as i32).contains(&col_i) || !(0..GLYPH_ROWS as i32).contains(&row_i) {
            continue;
        }
        let slot = (row_i as usize) * CELLS_PER_ROW as usize + col_i as usize;
        let Some(&ch) = chars.get(slot) else { continue };
        if ch.is_whitespace() {
            continue;
        }
        let scale = gh as f64 / CELL_H as f64;
        let font_px = FONT_PX as f64 * scale;
        if !font_px.is_finite() || !(0.5..=400.0).contains(&font_px) {
            continue;
        }
        let mono = font_px < 11.0;
        if (font_px as f32 - last_size).abs() > 0.02 || mono != last_mono {
            let family = if mono {
                "'JetBrains Mono', 'DejaVu Sans Mono', monospace"
            } else {
                "Manrope, 'DejaVu Sans', sans-serif"
            };
            let weight = if mono { 500 } else { 600 };
            ctx.set_font(&format!("{weight} {:.2}px {family}", font_px));
            last_size = font_px as f32;
            last_mono = mono;
        }
        let cstr = css_col(col);
        if cstr != last_col {
            ctx.set_fill_style_str(&cstr);
            last_col = cstr;
        }
        // Recover the baseline pen position from the quad centre. The quad
        // centre sits at local offset (CELL_W/2 - PAD, -FONT_PX + CELL_H/2)*scale.
        let off_x = (CELL_W as f64 * 0.5 - CELL_PAD_X as f64) * scale;
        let off_y = (-FONT_PX as f64 + CELL_H as f64 * 0.5) * scale;
        let rx = off_x * cs - off_y * sn;
        let ry = off_x * sn + off_y * cs;
        let px = cx - rx;
        let py = cy - ry;
        let angle = sn.atan2(cs);
        let mut buf = [0u8; 4];
        let s = ch.encode_utf8(&mut buf);
        if angle.abs() < 1e-4 {
            ctx.fill_text(s, px, py)?;
        } else {
            ctx.save();
            ctx.translate(px, py)?;
            ctx.rotate(angle)?;
            ctx.fill_text(s, 0.0, 0.0)?;
            ctx.restore();
        }
    }
    Ok(())
}

// ───────────────────────────── background ──────────────────────────────

fn draw_bg(
    ctx: &CanvasRenderingContext2d,
    data: &[f32],
    base: i32,
    count: i32,
    w: f64,
    h: f64,
) -> Result<(), JsValue> {
    let off = base.max(0) as usize;
    if off + 10 > data.len() {
        return Ok(());
    }
    let top = col_at(data, off);
    let bot = col_at(data, off + 4);
    let vig = f32_at(data, off + 8) as f64;
    let ng = count.clamp(0, 4) as usize;
    if off + 10 + ng * 8 > data.len() {
        return Ok(());
    }
    let g = ctx.create_linear_gradient(0.0, 0.0, 0.0, h);
    add_stops(&g, &[(0.0, css_col(top)), (1.0, css_col(bot))]);
    ctx.set_fill_style_canvas_gradient(&g);
    ctx.fill_rect(0.0, 0.0, w, h);
    // additive analytic glows
    ctx.set_global_composite_operation("lighter")?;
    for i in 0..ng {
        let o = off + 10 + i * 8;
        let cx = f32_at(data, o) as f64;
        let cy = f32_at(data, o + 1) as f64;
        let rx = f32_at(data, o + 2) as f64;
        let ry = f32_at(data, o + 3) as f64;
        let c = col_at(data, o + 4);
        if !(cx.is_finite() && cy.is_finite() && rx.is_finite() && ry.is_finite())
            || rx <= 0.0
            || ry <= 0.0
            || !col_finite(c)
            || c[3] <= 0.0
        {
            continue;
        }
        ctx.save();
        ctx.translate(cx, cy)?;
        ctx.scale(rx, ry)?;
        if let Ok(g) = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, 1.0) {
            let stops = [
                (0.0f32, 1.0f32),
                (0.25, 0.5625),
                (0.5, 0.25),
                (0.75, 0.0625),
                (1.0, 0.0),
            ];
            for (q, f) in stops {
                let _ = g.add_color_stop(q, &css_col_mul(c, f));
            }
            ctx.set_fill_style_canvas_gradient(&g);
            ctx.begin_path();
            let _ = ctx.arc(0.0, 0.0, 1.0, 0.0, TAU);
            ctx.fill();
        }
        ctx.restore();
    }
    ctx.set_global_composite_operation("source-over")?;
    // vignette
    if vig > 0.0 {
        ctx.save();
        ctx.translate(w * 0.5, h * 0.5)?;
        ctx.scale((w * 0.5).max(1.0), (h * 0.5).max(1.0))?;
        if let Ok(g) = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, 1.5) {
            let k = vig * 0.82;
            for j in 0..=10 {
                let r = 1.5 * j as f64 / 10.0;
                let s = smoothstep_f(0.42, 1.08, r);
                let alpha = (s * k).clamp(0.0, 1.0);
                let _ = g.add_color_stop(r as f32 / 1.5, &format!("rgba(0,0,0,{alpha:.4})"));
            }
            ctx.set_fill_style_canvas_gradient(&g);
            ctx.begin_path();
            let _ = ctx.arc(0.0, 0.0, 1.5, 0.0, TAU);
            ctx.fill();
        }
        ctx.restore();
    }
    Ok(())
}

// ───────────────────── software simulation fields ──────────────────────

struct FieldSrc<'a> {
    tex: &'a [u8],
    fw: usize,
    fh: usize,
    rgba: bool,
    rect_w: f64,
    rect_h: f64,
}

impl<'a> FieldSrc<'a> {
    fn fetch(&self, x: usize, y: usize) -> [f64; 4] {
        let idx = y * self.fw + x;
        if self.rgba {
            let p = idx * 4;
            [
                self.tex[p] as f64 / 255.0,
                self.tex[p + 1] as f64 / 255.0,
                self.tex[p + 2] as f64 / 255.0,
                self.tex[p + 3] as f64 / 255.0,
            ]
        } else {
            [self.tex[idx] as f64 / 255.0, 0.0, 0.0, 1.0]
        }
    }

    fn sample(&self, u: f64, v: f64) -> [f64; 4] {
        let u = u.clamp(0.0, 1.0);
        let v = v.clamp(0.0, 1.0);
        let x = (u * self.fw as f64 - 0.5).clamp(0.0, (self.fw - 1) as f64);
        let y = (v * self.fh as f64 - 0.5).clamp(0.0, (self.fh - 1) as f64);
        let x0 = x.floor() as usize;
        let y0 = y.floor() as usize;
        let fx = x - x0 as f64;
        let fy = y - y0 as f64;
        if fx < 1e-9 && fy < 1e-9 {
            return self.fetch(x0.min(self.fw - 1), y0.min(self.fh - 1));
        }
        let x1 = (x0 + 1).min(self.fw - 1);
        let y1 = (y0 + 1).min(self.fh - 1);
        let a = self.fetch(x0, y0);
        let b = self.fetch(x1, y0);
        let c = self.fetch(x0, y1);
        let d = self.fetch(x1, y1);
        let mut out = [0.0; 4];
        for k in 0..4 {
            let top = a[k] + (b[k] - a[k]) * fx;
            let bot = c[k] + (d[k] - c[k]) * fx;
            out[k] = top + (bot - top) * fy;
        }
        out
    }

    fn r(&self, u: f64, v: f64) -> f64 {
        self.sample(u, v)[0]
    }
}

#[inline]
fn clampf(x: f64, a: f64, b: f64) -> f64 {
    x.max(a).min(b)
}

#[inline]
fn mixf(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[inline]
fn mix3(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        mixf(a[0], b[0], t),
        mixf(a[1], b[1], t),
        mixf(a[2], b[2], t),
    ]
}

#[inline]
fn smoothstep_f(e0: f64, e1: f64, x: f64) -> f64 {
    if (e1 - e0).abs() < 1e-12 {
        return if x >= e1 { 1.0 } else { 0.0 };
    }
    let t = clampf((x - e0) / (e1 - e0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn fract(x: f64) -> f64 {
    x - x.floor()
}

fn wave_palette(s: f64) -> [f64; 3] {
    let c0 = [0.024, 0.047, 0.102];
    if s >= 0.0 {
        let c1 = [0.110, 0.322, 0.588];
        let c2 = [0.322, 0.816, 0.941];
        let c3 = [0.588, 0.965, 0.941];
        let c4 = [1.000, 0.957, 0.839];
        if s < 0.22 {
            mix3(c0, c1, s / 0.22)
        } else if s < 0.55 {
            mix3(c1, c2, (s - 0.22) / 0.33)
        } else if s < 0.82 {
            mix3(c2, c3, (s - 0.55) / 0.27)
        } else {
            mix3(c3, c4, clampf((s - 0.82) / 0.18, 0.0, 1.0))
        }
    } else {
        let t = -s;
        let c1 = [0.110, 0.157, 0.470];
        let c2 = [0.227, 0.290, 0.863];
        let c3 = [0.541, 0.376, 1.000];
        if t < 0.30 {
            mix3(c0, c1, t / 0.30)
        } else if t < 0.68 {
            mix3(c1, c2, (t - 0.30) / 0.38)
        } else {
            mix3(c2, c3, clampf((t - 0.68) / 0.32, 0.0, 1.0))
        }
    }
}

fn put_px(out: &mut [u8], idx: usize, r: f64, g: f64, b: f64, a: f64) {
    let p = idx * 4;
    out[p] = (clampf(r, 0.0, 1.0) * 255.0 + 0.5) as u8;
    out[p + 1] = (clampf(g, 0.0, 1.0) * 255.0 + 0.5) as u8;
    out[p + 2] = (clampf(b, 0.0, 1.0) * 255.0 + 0.5) as u8;
    out[p + 3] = (clampf(a, 0.0, 1.0) * 255.0 + 0.5) as u8;
}

fn render_field_shader(mode: i32, params: [f32; 4], src: &FieldSrc, out: &mut [u8]) {
    let (fw, fh) = (src.fw, src.fh);
    let tx = 1.0 / fw as f64;
    let ty = 1.0 / fh as f64;
    let p = [
        params[0] as f64,
        params[1] as f64,
        params[2] as f64,
        params[3] as f64,
    ];
    for j in 0..fh {
        let v = (j as f64 + 0.5) / fh as f64;
        for i in 0..fw {
            let u = (i as f64 + 0.5) / fw as f64;
            let idx = j * fw + i;
            match mode {
                0 => {
                    // ripple tank: signed shaped height + directional relief
                    let e = src.r(u, v);
                    let s0 = e * 2.0 - 1.0;
                    let s = s0.signum() * s0.abs().powf(0.58);
                    let e_l = src.r(u - tx, v);
                    let e_r = src.r(u + tx, v);
                    let e_u = src.r(u, v - ty);
                    let e_d = src.r(u, v + ty);
                    let bright = clampf(1.0 + (e_r - e_l) * 3.6 + (e_d - e_u) * 1.5, 0.62, 1.42);
                    let pal = wave_palette(s);
                    put_px(
                        out,
                        idx,
                        pal[0] * bright,
                        pal[1] * bright,
                        pal[2] * bright,
                        1.0,
                    );
                }
                1 => {
                    // SPH liquid metaballs + rim + halo
                    let d = src.r(u, v);
                    let d_l = src.r(u - tx, v);
                    let d_r = src.r(u + tx, v);
                    let d_u = src.r(u, v - ty);
                    let d_d = src.r(u, v + ty);
                    let body = smoothstep_f(p[0] - p[1], p[0] + p[1], d);
                    let mut glow = 0.0;
                    let rad = (5.0 * fw as f64 / src.rect_w.max(1.0)).clamp(1.0, 6.0);
                    for k in 0..8 {
                        let a = k as f64 * 0.785398;
                        glow += src.r(u + a.cos() * rad * tx, v + a.sin() * rad * ty);
                    }
                    glow = (glow / 8.0 - p[0] * 0.52).max(0.0);
                    let mixxy = clampf(u * 0.60 + v * 0.52, 0.0, 1.0);
                    let mut tint = mix3(
                        [0.24, 0.56, 1.0],
                        [0.44, 0.38, 1.0],
                        smoothstep_f(0.12, 0.85, mixxy),
                    );
                    tint = mix3(tint, [0.78, 0.46, 1.0], smoothstep_f(0.55, 1.0, u) * 0.55);
                    let grad = ((d_r - d_l).powi(2) + (d_d - d_u).powi(2)).sqrt();
                    let rim = smoothstep_f(0.035, 0.17, grad) * body;
                    let dens = smoothstep_f(p[0], p[0] + 0.42, d);
                    let mut liquid = mix3(
                        [tint[0] * 0.92, tint[1] * 0.92, tint[2] * 0.92],
                        mix3(tint, [0.78, 0.92, 1.0], 0.42),
                        dens * 0.52,
                    );
                    liquid[0] += 0.58 * rim * 0.78;
                    liquid[1] += 0.82 * rim * 0.78;
                    liquid[2] += 1.0 * rim * 0.78;
                    let shim = 0.5 + 0.5 * (u * 42.0 + v * 37.0 + p[2] * 0.7).sin();
                    liquid[0] += 0.32 * dens * shim * 0.06;
                    liquid[1] += 0.55 * dens * shim * 0.06;
                    liquid[2] += 1.0 * dens * shim * 0.06;
                    let alpha = body * (0.88 + 0.12 * dens);
                    let out_a = clampf(alpha + glow * 0.34, 0.0, 1.0);
                    let bloom = [0.25 * glow, 0.46 * glow, 1.0 * glow];
                    let bf = 0.42 + 0.30 * body;
                    let pr = liquid[0] * alpha + bloom[0] * bf;
                    let pg = liquid[1] * alpha + bloom[1] * bf;
                    let pb = liquid[2] * alpha + bloom[2] * bf;
                    if out_a > 1e-4 {
                        put_px(out, idx, pr / out_a, pg / out_a, pb / out_a, out_a);
                    } else {
                        put_px(out, idx, 0.0, 0.0, 0.0, 0.0);
                    }
                }
                2 => {
                    // Ising lattice: gold/cobalt + domain walls
                    let spin = src.r(u, v);
                    let s_l = src.r(u - tx, v);
                    let s_r = src.r(u + tx, v);
                    let s_u = src.r(u, v - ty);
                    let s_d = src.r(u, v + ty);
                    let wall = clampf(
                        ((spin - s_l).abs()
                            + (spin - s_r).abs()
                            + (spin - s_u).abs()
                            + (spin - s_d).abs())
                            * 0.8,
                        0.0,
                        1.0,
                    );
                    let up = [1.00, 0.74, 0.33];
                    let down = [0.16, 0.37, 0.96];
                    let mut base = mix3(down, up, smoothstep_f(0.22, 0.78, spin));
                    let checker = (fract(u * 128.0).floor() + fract(v * 128.0).floor()) % 2.0;
                    let k = (0.93 + 0.07 * checker)
                        * (0.88 + 0.14 * (1.0 - ((u - 0.5) * 1.2).hypot((v - 0.5) * 1.2)));
                    for c in &mut base {
                        *c *= k;
                    }
                    let mut c = mix3(base, [0.95, 0.99, 1.0], wall * 0.58);
                    c[0] += 0.38 * wall * wall * 0.32;
                    c[1] += 0.68 * wall * wall * 0.32;
                    c[2] += 1.0 * wall * wall * 0.32;
                    put_px(out, idx, c[0], c[1], c[2], 1.0);
                }
                4 => {
                    // Mixwell silk: RGBA pigment with contrast + woven sheen
                    let s = src.sample(u, v);
                    let lum = 0.2126 * s[0] + 0.7152 * s[1] + 0.0722 * s[2];
                    let mut c = [
                        lum + (s[0] - lum) * 1.24,
                        lum + (s[1] - lum) * 1.24,
                        lum + (s[2] - lum) * 1.24,
                    ];
                    for v_ in &mut c {
                        *v_ = clampf((*v_ - 0.5) * 1.12 + 0.5, 0.0, 1.0);
                    }
                    let weave = 0.5
                        + 0.5 * (u * src.rect_w * 1.75 + (v * src.rect_h * 1.1).sin() * 1.2).sin();
                    let warp = 0.5 + 0.5 * (v * src.rect_h * 2.05).sin();
                    let k = 0.945 + 0.055 * weave + 0.025 * warp;
                    let sheen = smoothstep_f(0.55, 0.0, (u - 0.28).hypot(v - 0.22));
                    put_px(
                        out,
                        idx,
                        c[0] * k + 0.055 * sheen,
                        c[1] * k + 0.060 * sheen,
                        c[2] * k + 0.075 * sheen,
                        1.0,
                    );
                }
                5 => {
                    // Terrain map: R height, G water, B sediment
                    let s = src.sample(u, v);
                    let h_c = s[0];
                    let h_l = src.r(u - tx, v);
                    let h_r = src.r(u + tx, v);
                    let h_u = src.r(u, v - ty);
                    let h_d = src.r(u, v + ty);
                    let exag = if p[0] > 0.0 { p[0] } else { 10.0 };
                    let nx = (h_l - h_r) * exag;
                    let ny = 1.0;
                    let nz = (h_d - h_u) * exag;
                    let nl = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-9);
                    let nx = nx / nl;
                    let ny = ny / nl;
                    let nz = nz / nl;
                    let lx: f64 = -0.55;
                    let ly: f64 = 0.72;
                    let lz: f64 = -0.42;
                    let ll = (lx * lx + ly * ly + lz * lz).sqrt();
                    let diff = clampf((nx * lx + ny * ly + nz * lz) / ll * 0.92 + 0.40, 0.42, 1.38);
                    let mut base = mix3(
                        [0.030, 0.065, 0.110],
                        [0.130, 0.270, 0.205],
                        smoothstep_f(0.035, 0.135, h_c),
                    );
                    base = mix3(base, [0.560, 0.405, 0.250], smoothstep_f(0.180, 0.345, h_c));
                    base = mix3(base, [0.910, 0.885, 0.830], smoothstep_f(0.510, 0.690, h_c));
                    let strata = 0.5 + 0.5 * (h_c * 190.0 + (u * 23.0).sin() * 1.6).sin();
                    for v_ in &mut base {
                        *v_ *= 0.93 + 0.07 * strata;
                    }
                    let sed = clampf(s[2], 0.0, 1.0);
                    base = mix3(base, [0.76, 0.57, 0.32], sed * 0.72);
                    let contour = smoothstep_f(0.035, 0.0, (fract(h_c * 15.0) - 0.5).abs());
                    let mut col = [base[0] * diff, base[1] * diff, base[2] * diff];
                    col = mix3(
                        col,
                        [
                            col[0] * 0.74 + 0.22,
                            col[1] * 0.74 + 0.17,
                            col[2] * 0.74 + 0.11,
                        ],
                        contour * 0.26,
                    );
                    let water = clampf(s[1], 0.0, 1.0);
                    let wshade = clampf(0.60 + 0.9 * (h_r - h_l) + 0.45 * (h_d - h_u), 0.0, 1.25);
                    let mut wcol = mix3([0.035, 0.17, 0.33], [0.20, 0.64, 0.84], wshade);
                    let rim = (1.0 - ny).powi(2) * 0.55;
                    wcol[0] += 0.55 * rim;
                    wcol[1] += 0.80 * rim;
                    wcol[2] += 0.95 * rim;
                    col = mix3(col, wcol, smoothstep_f(0.025, 0.30, water) * 0.94);
                    put_px(out, idx, col[0], col[1], col[2], 1.0);
                }
                6 => {
                    // MPM particle splat: soft metaball coverage + glass highlight
                    let s = src.sample(u, v);
                    let a = smoothstep_f(0.06, 0.88, s[3]);
                    let q = ((u - 0.42).powi(2) + ((v - 0.36) * 1.35).powi(2)).sqrt();
                    let hi = smoothstep_f(0.42, 0.0, q);
                    let rim =
                        smoothstep_f(0.55, 0.95, s[3]) * (1.0 - smoothstep_f(0.88, 1.0, s[3]));
                    let shade = 0.86 + 0.22 * (1.0 - v);
                    let mut c = [s[0] * shade, s[1] * shade, s[2] * shade];
                    c[0] += 0.95 * hi * 0.22 * a + 0.65 * rim * 0.16;
                    c[1] += 0.97 * hi * 0.22 * a + 0.82 * rim * 0.16;
                    c[2] += 1.0 * hi * 0.22 * a + 1.0 * rim * 0.16;
                    put_px(out, idx, c[0], c[1], c[2], a);
                }
                _ => {
                    // Gray-Scott reaction-diffusion palette
                    let val = src.r(u, v);
                    let v_l = src.r(u - tx, v);
                    let v_r = src.r(u + tx, v);
                    let v_u = src.r(u, v - ty);
                    let v_d = src.r(u, v + ty);
                    let grad = ((v_r - v_l).powi(2) + (v_d - v_u).powi(2)).sqrt();
                    let t = clampf(val * 1.28 + grad * 0.42, 0.0, 1.0);
                    let c0 = [0.024, 0.043, 0.094];
                    let c1 = [0.075, 0.165, 0.470];
                    let c2 = [0.110, 0.560, 0.870];
                    let c3 = [0.350, 0.920, 0.860];
                    let c4 = [1.000, 0.925, 0.760];
                    let mut c = if t < 0.24 {
                        mix3(c0, c1, t / 0.24)
                    } else if t < 0.50 {
                        mix3(c1, c2, (t - 0.24) / 0.26)
                    } else if t < 0.76 {
                        mix3(c2, c3, (t - 0.50) / 0.26)
                    } else {
                        mix3(c3, c4, (t - 0.76) / 0.24)
                    };
                    let glow = smoothstep_f(0.10, 0.42, grad) * 0.38;
                    c[0] += 0.55 * glow;
                    c[1] += 0.88 * glow;
                    c[2] += 1.0 * glow;
                    let contour = 0.5 + 0.5 * (val * 28.0).sin();
                    let k = contour * (1.0 - t) * 0.35;
                    c[0] += 0.08 * k;
                    c[1] += 0.20 * k;
                    c[2] += 0.32 * k;
                    put_px(out, idx, c[0], c[1], c[2], 1.0);
                }
            }
        }
    }
}
