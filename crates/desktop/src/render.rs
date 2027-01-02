//! EGUI paint-list backend for MathNX simulations (and any `mathnx_gfx::Painter`
//! stream).  Translates the packed KINETICA paint list — BG, SHAPE, LINE, POLY,
//! TEXT and FIELD — into native egui shapes, meshes and textures with no DOM,
//! script dependency.

use egui::{
    pos2, vec2, Align2, Color32, ColorImage, Context, CornerRadius, FontFamily, FontId, Mesh, Pos2,
    Rect, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions,
};
use mathnx_gfx::palette::{reaction_diffusion_color, wave_palette};
use mathnx_gfx::text::slot_char;
use mathnx_gfx::{
    Painter, CMD_LEN, KIND_BG, KIND_FIELD, KIND_LINE, KIND_POLY, KIND_SHAPE, KIND_TEXT,
};

#[derive(Clone, Copy, Debug, Default)]
pub struct RenderStats {
    pub draws: usize,
    pub instances: usize,
    pub fields: usize,
}

/// Stateful renderer for one canvas.  Owns a reusable field texture so mode
/// changes / streaming R8-RGBA data update the same GPU texture.
#[derive(Default)]
pub struct EguiPaintRenderer {
    field_tex: Option<TextureHandle>,
}

#[inline]
fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

#[inline]
fn col32(r: f32, g: f32, b: f32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        (clamp01(r) * 255.0 + 0.5) as u8,
        (clamp01(g) * 255.0 + 0.5) as u8,
        (clamp01(b) * 255.0 + 0.5) as u8,
        (clamp01(a) * 255.0 + 0.5) as u8,
    )
}

#[inline]
fn mix_col(a: [f32; 4], b: [f32; 4], t: f32) -> Color32 {
    let t = clamp01(t);
    col32(
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    )
}

fn f4(s: &[f32], i: usize) -> [f32; 4] {
    [s[i], s[i + 1], s[i + 2], s[i + 3]]
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = clamp01(t);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn color_at_mode3(stops: [([f32; 3], f32); 3], t: f32) -> [f32; 3] {
    let t = clamp01(t);
    if t < 0.5 {
        mix3(stops[0].0, stops[1].0, t * 2.0)
    } else {
        mix3(stops[1].0, stops[2].0, (t - 0.5) * 2.0)
    }
}

fn lens_chain(a: [f32; 3], b: [f32; 3], c: [f32; 3], t: f32) -> [f32; 3] {
    color_at_mode3([(a, 0.0), (b, 0.5), (c, 1.0)], t)
}

impl EguiPaintRenderer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replay one packed paint list into `painter`, mapping logical paint-list
    /// coordinates `(0..paint.w, 0..paint.h)` into `canvas_rect`.
    pub fn draw(
        &mut self,
        ctx: &Context,
        painter: &egui::Painter,
        canvas_rect: Rect,
        paint: &Painter,
    ) -> RenderStats {
        let cmds = paint.cmds();
        let data = paint.data();
        let tex = paint.tex();
        if cmds.is_empty() || paint.w <= 0.0 || paint.h <= 0.0 {
            return RenderStats::default();
        }
        let sx = canvas_rect.width() / paint.w;
        let sy = canvas_rect.height() / paint.h;
        let map = |x: f64, y: f64| -> Pos2 {
            pos2(
                canvas_rect.min.x + (x as f32) * sx,
                canvas_rect.min.y + (y as f32) * sy,
            )
        };
        let base_clip = canvas_rect;
        let mut stats = RenderStats::default();
        let mut idx = 0usize;
        while idx + CMD_LEN <= cmds.len() {
            let cmd = &cmds[idx..idx + CMD_LEN];
            idx += CMD_LEN;
            let kind = cmd[0];
            let flags = cmd[1];
            let off = cmd[2] as usize;
            let count = cmd[3].max(0) as usize;
            let clip_painter = if cmd[4] >= 0 && cmd[6] > 0 && cmd[7] > 0 {
                let mut r = Rect::from_min_max(
                    map(cmd[4] as f64, cmd[5] as f64),
                    map((cmd[4] + cmd[6]) as f64, (cmd[5] + cmd[7]) as f64),
                );
                r = r.intersect(base_clip);
                painter.with_clip_rect(r)
            } else {
                painter.with_clip_rect(base_clip)
            };
            match kind {
                KIND_BG => {
                    if off + 10 > data.len() {
                        continue;
                    }
                    draw_bg(&clip_painter, canvas_rect, &data[off..], count.min(4), &map);
                    stats.draws += 1;
                    stats.instances += 1;
                }
                KIND_SHAPE => {
                    if off + count * 24 > data.len() {
                        continue;
                    }
                    for k in 0..count {
                        let s = &data[off + k * 24..off + (k + 1) * 24];
                        draw_shape(&clip_painter, s, &map, sx, sy);
                    }
                    if count > 0 {
                        stats.draws += 1;
                        stats.instances += count;
                    }
                }
                KIND_LINE => {
                    if off + count * 12 > data.len() {
                        continue;
                    }
                    for k in 0..count {
                        let s = &data[off + k * 12..off + (k + 1) * 12];
                        let (x1, y1, x2, y2, w, soft) = (s[0], s[1], s[2], s[3], s[4], s[5]);
                        let c = col32(s[6], s[7], s[8], s[9]);
                        if w <= 0.0 || c.a() == 0 {
                            continue;
                        }
                        let p1 = map(x1 as f64, y1 as f64);
                        let p2 = map(x2 as f64, y2 as f64);
                        let sw = (w * sx.max(sy)).max(0.6);
                        if soft > 0.5 {
                            for (mul, alpha) in [(4.0, 0.14), (2.4, 0.22), (1.0, 0.65)] {
                                let c2 = Color32::from_rgba_unmultiplied(
                                    c.r(),
                                    c.g(),
                                    c.b(),
                                    ((c.a() as f32) * alpha) as u8,
                                );
                                clip_painter.line_segment([p1, p2], Stroke::new(sw * mul, c2));
                            }
                        } else {
                            clip_painter.line_segment([p1, p2], Stroke::new(sw, c));
                        }
                    }
                    if count > 0 {
                        stats.draws += 1;
                        stats.instances += count;
                    }
                }
                KIND_POLY => {
                    if count < 3 || off + count * 6 > data.len() {
                        continue;
                    }
                    let mut mesh = Mesh::default();
                    for k in 0..count {
                        let s = &data[off + k * 6..off + (k + 1) * 6];
                        let color = col32(s[2], s[3], s[4], s[5]);
                        mesh.colored_vertex(map(s[0] as f64, s[1] as f64), color);
                    }
                    for t in 0..(count / 3) {
                        let b = (t * 3) as u32;
                        mesh.add_triangle(b, b + 1, b + 2);
                    }
                    clip_painter.add(Shape::mesh(mesh));
                    stats.draws += 1;
                    stats.instances += count / 3;
                }
                KIND_TEXT => {
                    if off + count * 16 > data.len() {
                        continue;
                    }
                    for k in 0..count {
                        let s = &data[off + k * 16..off + (k + 1) * 16];
                        let cx = s[0];
                        let cy = s[1];
                        let gh = s[3];
                        let col = col32(s[10], s[11], s[12], s[13]);
                        if col.a() == 0 || gh <= 0.0 {
                            continue;
                        }
                        let col_idx = (s[6] * 16.0).round() as i64;
                        let row_idx = (s[7] * 9.0).round() as i64;
                        let slot = (row_idx * 16 + col_idx).clamp(0, 143) as usize;
                        let Some(ch) = slot_char(slot) else { continue };
                        if ch.is_whitespace() {
                            continue;
                        }
                        let size = (gh * 0.74 * sy).max(4.0);
                        let mut buf = [0u8; 4];
                        let text = ch.encode_utf8(&mut buf);
                        clip_painter.text(
                            map(cx as f64, cy as f64),
                            Align2::CENTER_CENTER,
                            text,
                            FontId::new(size, FontFamily::Monospace),
                            col,
                        );
                    }
                    if count > 0 {
                        stats.draws += 1;
                        stats.instances += count;
                    }
                }
                KIND_FIELD => {
                    if off + 9 > data.len() {
                        continue;
                    }
                    let x = data[off] as f64;
                    let y = data[off + 1] as f64;
                    let w = data[off + 2] as f64;
                    let h = data[off + 3] as f64;
                    let params = [data[off + 5], data[off + 6], data[off + 7], data[off + 8]];
                    let t_off = cmd[8].max(0) as usize;
                    let fw = cmd[9].max(0) as usize;
                    let fh = cmd[10].max(0) as usize;
                    let mode = cmd[11];
                    let rgba = (flags & 2) != 0;
                    let ch = if rgba { 4 } else { 1 };
                    if fw == 0 || fh == 0 || w <= 0.0 || h <= 0.0 {
                        continue;
                    }
                    let bytes = fw * fh * ch;
                    if t_off + bytes > tex.len() {
                        continue;
                    }
                    let img = colorize_field(&tex[t_off..t_off + bytes], fw, fh, ch, mode, params);
                    let id = match &mut self.field_tex {
                        Some(handle) => {
                            handle.set(img, TextureOptions::LINEAR);
                            handle.id()
                        }
                        None => {
                            let handle =
                                ctx.load_texture("mathnx-field", img, TextureOptions::LINEAR);
                            let id = handle.id();
                            self.field_tex = Some(handle);
                            id
                        }
                    };
                    let rect = Rect::from_min_max(map(x, y), map(x + w, y + h));
                    clip_painter.image(
                        id,
                        rect,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    stats.draws += 1;
                    stats.instances += 1;
                    stats.fields += 1;
                }
                _ => {}
            }
        }
        stats
    }
}

fn draw_bg(
    painter: &egui::Painter,
    rect: Rect,
    d: &[f32],
    ng: usize,
    map: &impl Fn(f64, f64) -> Pos2,
) {
    let top = [d[0], d[1], d[2], d[3]];
    let bot = [d[4], d[5], d[6], d[7]];
    let vig = clamp01(d[8]);
    let strips = 28usize;
    for i in 0..strips {
        let t = i as f32 / strips as f32;
        let t1 = (i + 1) as f32 / strips as f32;
        let c = mix_col(top, bot, (t + t1) * 0.5);
        let r = Rect::from_min_max(
            pos2(rect.min.x, rect.min.y + rect.height() * t),
            pos2(rect.max.x, rect.min.y + rect.height() * t1 + 0.5),
        );
        painter.rect_filled(r, 0.0, c);
    }
    // additive ambient glows (soft radial meshes)
    for g in 0..ng {
        let base = 10 + g * 8;
        if base + 8 > d.len() {
            break;
        }
        let cx = d[base] as f64;
        let cy = d[base + 1] as f64;
        let rx = d[base + 2].abs().max(1.0) as f64;
        let ry = d[base + 3].abs().max(1.0) as f64;
        let col = col32(
            d[base + 4],
            d[base + 5],
            d[base + 6],
            d[base + 7] * (1.0 - vig * 0.25),
        );
        if col.a() == 0 {
            continue;
        }
        let center = map(cx, cy);
        let rx_s = rx * rect.width() as f64 / 1.0; // computed below via relative scale
        let _ = rx_s;
        // compute radii from logical domain using canvas / paint dimensions
        // (map linear scale can be inferred from two points).
        let origin = map(0.0, 0.0);
        let unit = map(1.0, 1.0);
        let sxx = (unit.x - origin.x).abs();
        let syy = (unit.y - origin.y).abs();
        let rad = vec2((rx as f32) * sxx, (ry as f32) * syy);
        let mut mesh = Mesh::default();
        mesh.colored_vertex(center, col);
        let segments = 24;
        let transparent = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 0);
        for i in 0..segments {
            let a = i as f32 / segments as f32 * std::f32::consts::TAU;
            mesh.colored_vertex(
                pos2(center.x + rad.x * a.cos(), center.y + rad.y * a.sin()),
                transparent,
            );
        }
        for i in 0..segments {
            let ring = 1 + i as u32;
            let next = 1 + ((i + 1) % segments) as u32;
            mesh.add_triangle(0, ring, next);
        }
        painter.add(Shape::mesh(mesh));
    }
    if vig > 0.0 {
        // Subtle vignette darkening at edges (corner gradients via two transparent overlays).
        let vc = Color32::from_rgba_unmultiplied(0, 0, 0, (vig * 40.0) as u8);
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(rect.width().min(rect.height()) * 0.06, vc),
            StrokeKind::Inside,
        );
    }
}

fn draw_shape(
    painter: &egui::Painter,
    s: &[f32],
    map: &impl Fn(f64, f64) -> Pos2,
    sx: f32,
    sy: f32,
) {
    let cx = s[0];
    let cy = s[1];
    let hw = s[2];
    let hh = s[3];
    let cs = s[4];
    let sn = s[5];
    let kind = s[6].round() as i32;
    let p1 = s[7];
    let p2 = s[8];
    let ca = f4(s, 12);
    let cb = f4(s, 16);
    let cc = f4(s, 20);
    if hw <= 0.0 || hh <= 0.0 {
        return;
    }
    let local = |lx: f32, ly: f32| -> Pos2 {
        let wx = cx + lx * cs - ly * sn;
        let wy = cy + lx * sn + ly * cs;
        map(wx as f64, wy as f64)
    };
    let center = map(cx as f64, cy as f64);
    let scale = sx.max(sy);
    match kind {
        0 => {
            let mode = p2.round() as i32;
            let radius = p1.min(hw.min(hh)).max(0.0) * scale;
            if mode == 0 && (cs - 1.0).abs() < 1e-4 && sn.abs() < 1e-4 {
                let r = Rect::from_center_size(center, vec2(hw * 2.0 * sx, hh * 2.0 * sy));
                painter.rect_filled(
                    r,
                    CornerRadius::same(radius.clamp(0.0, 255.0) as u8),
                    col32(ca[0], ca[1], ca[2], ca[3]),
                );
                return;
            }
            if (cs - 1.0).abs() < 1e-4 && sn.abs() < 1e-4 {
                // Axis-aligned gradient: 4-corner colored mesh.
                let c_at = |qx: f32, qy: f32| -> Color32 {
                    match mode {
                        0 => col32(ca[0], ca[1], ca[2], ca[3]),
                        1 | 5 => {
                            let t = clamp01(qy * 0.5 + 0.5);
                            if mode == 5 {
                                let c = lens_chain(
                                    [ca[0], ca[1], ca[2]],
                                    [cb[0], cb[1], cb[2]],
                                    [cc[0], cc[1], cc[2]],
                                    t,
                                );
                                col32(c[0], c[1], c[2], ca[3] + (cc[3] - ca[3]) * t)
                            } else {
                                mix_col(ca, cb, t)
                            }
                        }
                        2 | 6 => {
                            let t = clamp01(qx * 0.5 + 0.5);
                            if mode == 6 {
                                let c = lens_chain(
                                    [ca[0], ca[1], ca[2]],
                                    [cb[0], cb[1], cb[2]],
                                    [cc[0], cc[1], cc[2]],
                                    t,
                                );
                                col32(c[0], c[1], c[2], ca[3] + (cc[3] - ca[3]) * t)
                            } else {
                                mix_col(ca, cb, t)
                            }
                        }
                        3 => mix_col(ca, cb, clamp01((qx + qy) * 0.25 + 0.5)),
                        _ => mix_col(ca, cb, clamp01((qx * qx + qy * qy).sqrt())),
                    }
                };
                let pts = [
                    local(-hw, -hh),
                    local(hw, -hh),
                    local(hw, hh),
                    local(-hw, hh),
                ];
                let cols = [
                    c_at(-1.0, -1.0),
                    c_at(1.0, -1.0),
                    c_at(1.0, 1.0),
                    c_at(-1.0, 1.0),
                ];
                let mut mesh = Mesh::default();
                for (p, c) in pts.iter().zip(cols) {
                    mesh.colored_vertex(*p, c);
                }
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                painter.add(Shape::mesh(mesh));
            } else {
                let pts = vec![
                    local(-hw, -hh),
                    local(hw, -hh),
                    local(hw, hh),
                    local(-hw, hh),
                ];
                painter.add(Shape::convex_polygon(
                    pts,
                    col32(ca[0], ca[1], ca[2], ca[3]),
                    Stroke::NONE,
                ));
            }
        }
        1 => {
            let width = (p2.max(0.5)) * scale;
            let stroke = Stroke::new(width, col32(ca[0], ca[1], ca[2], ca[3]));
            if (cs - 1.0).abs() < 1e-4 && sn.abs() < 1e-4 {
                let r = Rect::from_center_size(center, vec2(hw * 2.0 * sx, hh * 2.0 * sy));
                let radius = p1.min(hw.min(hh)).max(0.0) * scale;
                painter.rect_stroke(
                    r,
                    CornerRadius::same(radius.clamp(0.0, 255.0) as u8),
                    stroke,
                    StrokeKind::Middle,
                );
            } else {
                let pts = vec![
                    local(-hw, -hh),
                    local(hw, -hh),
                    local(hw, hh),
                    local(-hw, hh),
                ];
                painter.add(Shape::closed_line(pts, stroke));
            }
        }
        2 => {
            let mode = p1.round() as i32;
            let radius = vec2(hw * sx, hh * sy);
            let angle = sn.atan2(cs);
            if mode == 0 {
                painter.add(Shape::Ellipse(egui::epaint::EllipseShape {
                    center,
                    radius,
                    fill: col32(ca[0], ca[1], ca[2], ca[3]),
                    stroke: Stroke::NONE,
                    angle,
                }));
            } else {
                // Radial fan with centre/edge colour stops.
                let segments = 28usize;
                let mut mesh = Mesh::default();
                let inner = match mode {
                    2 | 3 => mix_col(ca, cb, 0.5),
                    _ => col32(ca[0], ca[1], ca[2], ca[3]),
                };
                let outer = if mode == 2 {
                    col32(cc[0], cc[1], cc[2], cc[3])
                } else {
                    col32(cb[0], cb[1], cb[2], cb[3])
                };
                mesh.colored_vertex(center, inner);
                for i in 0..segments {
                    let a = i as f32 / segments as f32 * std::f32::consts::TAU;
                    let p = local(hw * a.cos(), hh * a.sin());
                    mesh.colored_vertex(p, outer);
                }
                for i in 0..segments {
                    let b = 1 + i as u32;
                    let n = 1 + ((i + 1) % segments) as u32;
                    mesh.add_triangle(0, b, n);
                }
                painter.add(Shape::mesh(mesh));
            }
        }
        3 => {
            // Soft additive radial glow: center alpha -> transparent rim.
            let segments = 28usize;
            let mut mesh = Mesh::default();
            mesh.colored_vertex(center, col32(ca[0], ca[1], ca[2], ca[3]));
            let rim = Color32::from_rgba_unmultiplied(
                (clamp01(ca[0]) * 255.0) as u8,
                (clamp01(ca[1]) * 255.0) as u8,
                (clamp01(ca[2]) * 255.0) as u8,
                0,
            );
            for i in 0..segments {
                let a = i as f32 / segments as f32 * std::f32::consts::TAU;
                mesh.colored_vertex(local(hw * a.cos(), hh * a.sin()), rim);
            }
            for i in 0..segments {
                let b = 1 + i as u32;
                let n = 1 + ((i + 1) % segments) as u32;
                mesh.add_triangle(0, b, n);
            }
            painter.add(Shape::mesh(mesh));
        }
        4 => {
            // Lit orb: radial mesh with bright offset highlight and dark rim.
            let radius = vec2(hw * sx, hh * sy);
            let angle = sn.atan2(cs);
            painter.add(Shape::Ellipse(egui::epaint::EllipseShape {
                center,
                radius,
                fill: col32(cb[0], cb[1], cb[2], cb[3]),
                stroke: Stroke::NONE,
                angle,
            }));
            let light = col32(
                (ca[0] + 0.15).min(1.0),
                (ca[1] + 0.15).min(1.0),
                (ca[2] + 0.15).min(1.0),
                ca[3],
            );
            let off = vec2(-hw * sx * 0.26, -hh * sy * 0.28);
            painter.add(Shape::Ellipse(egui::epaint::EllipseShape {
                center: center + off,
                radius: vec2(radius.x * 0.62, radius.y * 0.62),
                fill: Color32::from_rgba_unmultiplied(
                    light.r(),
                    light.g(),
                    light.b(),
                    (light.a() as f32 * 0.72) as u8,
                ),
                stroke: Stroke::NONE,
                angle,
            }));
            painter.circle_filled(
                center + vec2(-radius.x * 0.34, -radius.y * 0.38),
                radius.x.min(radius.y) * 0.16,
                Color32::from_rgba_unmultiplied(255, 250, 240, 170),
            );
        }
        _ => {
            let width = (p1.max(0.5)) * scale;
            let stroke = Stroke::new(width, col32(ca[0], ca[1], ca[2], ca[3]));
            let radius = vec2(hw * sx, hh * sy);
            let angle = sn.atan2(cs);
            painter.add(Shape::Ellipse(egui::epaint::EllipseShape {
                center,
                radius,
                fill: Color32::TRANSPARENT,
                stroke,
                angle,
            }));
        }
    }
}

fn colorize_field(
    bytes: &[u8],
    fw: usize,
    fh: usize,
    ch: usize,
    mode: i32,
    params: [f32; 4],
) -> ColorImage {
    let mut rgba = vec![0u8; fw * fh * 4];
    let sample = |x: isize, y: isize, channel: usize| -> f32 {
        if fw == 0 || fh == 0 {
            return 0.0;
        }
        let xi = x.rem_euclid(fw as isize) as usize;
        let yi = y.rem_euclid(fh as isize) as usize;
        let idx = (yi * fw + xi) * ch + channel.min(ch - 1);
        bytes.get(idx).copied().unwrap_or(0) as f32 / 255.0
    };
    let put = |rgba: &mut [u8], i: usize, c: [f32; 3], a: f32| {
        rgba[i] = (clamp01(c[0]) * 255.0 + 0.5) as u8;
        rgba[i + 1] = (clamp01(c[1]) * 255.0 + 0.5) as u8;
        rgba[i + 2] = (clamp01(c[2]) * 255.0 + 0.5) as u8;
        rgba[i + 3] = (clamp01(a) * 255.0 + 0.5) as u8;
    };
    for y in 0..fh {
        for x in 0..fw {
            let i = (y * fw + x) * 4;
            let xi = x as isize;
            let yi = y as isize;
            match mode {
                0 => {
                    let e = sample(xi, yi, 0);
                    let s0 = e * 2.0 - 1.0;
                    let s = s0.signum() * s0.abs().powf(0.58);
                    let e_l = sample(xi - 1, yi, 0);
                    let e_r = sample(xi + 1, yi, 0);
                    let e_u = sample(xi, yi - 1, 0);
                    let e_d = sample(xi, yi + 1, 0);
                    let bright = (1.0 + (e_r - e_l) * 3.6 + (e_d - e_u) * 1.5).clamp(0.62, 1.42);
                    let c = wave_palette(s as f64);
                    put(
                        &mut rgba,
                        i,
                        [c.r * bright, c.g * bright, c.b * bright],
                        1.0,
                    );
                }
                1 => {
                    let d = sample(xi, yi, 0);
                    let body = {
                        let t = ((d - (params[0] - params[1])) / (2.0 * params[1]).max(1e-5))
                            .clamp(0.0, 1.0);
                        t * t * (3.0 - 2.0 * t)
                    };
                    let t = (x as f32 / fw.max(1) as f32 * 0.6
                        + y as f32 / fh.max(1) as f32 * 0.52)
                        .clamp(0.0, 1.0);
                    let c = mix3([0.24, 0.56, 1.0], [0.44, 0.38, 1.0], t);
                    put(&mut rgba, i, c, body);
                }
                2 => {
                    let spin = sample(xi, yi, 0);
                    let wall = [
                        sample(xi - 1, yi, 0),
                        sample(xi + 1, yi, 0),
                        sample(xi, yi - 1, 0),
                        sample(xi, yi + 1, 0),
                    ];
                    let wall = ((wall[0] - spin).abs()
                        + (wall[1] - spin).abs()
                        + (wall[2] - spin).abs()
                        + (wall[3] - spin).abs())
                        * 0.8;
                    let t = smooth(0.22, 0.78, spin);
                    let base = mix3([0.16, 0.37, 0.96], [1.0, 0.74, 0.33], t);
                    let c = mix3(base, [0.95, 0.99, 1.0], wall.clamp(0.0, 1.0) * 0.58);
                    put(&mut rgba, i, c, 1.0);
                }
                3 => {
                    let v = sample(xi, yi, 0);
                    let c = reaction_diffusion_color(v as f64);
                    put(&mut rgba, i, [c.r, c.g, c.b], 1.0);
                }
                4 => {
                    let r = sample(xi, yi, 0);
                    let g = sample(xi, yi, 1);
                    let b = sample(xi, yi, 2);
                    let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                    let cr = ((lum + (r - lum) * 1.24 - 0.5) * 1.12 + 0.5).clamp(0.0, 1.0);
                    let cg = ((lum + (g - lum) * 1.24 - 0.5) * 1.12 + 0.5).clamp(0.0, 1.0);
                    let cb = ((lum + (b - lum) * 1.24 - 0.5) * 1.12 + 0.5).clamp(0.0, 1.0);
                    put(&mut rgba, i, [cr, cg, cb], 1.0);
                }
                5 => {
                    let hc = sample(xi, yi, 0);
                    let water = sample(xi, yi, 1);
                    let sed = sample(xi, yi, 2);
                    let hl = sample(xi - 1, yi, 0);
                    let hr = sample(xi + 1, yi, 0);
                    let hu = sample(xi, yi - 1, 0);
                    let hd = sample(xi, yi + 1, 0);
                    let exag = if params[0] > 0.0 { params[0] } else { 10.0 };
                    let nx = (hl - hr) * exag;
                    let nz = (hd - hu) * exag;
                    let nl = (nx * nx + 1.0 + nz * nz).sqrt();
                    let nx = nx / nl;
                    let nz = nz / nl;
                    let diff =
                        ((nx * -0.546 + nz * -0.417 + 0.715) * 0.92 + 0.40).clamp(0.42, 1.38);
                    let mut base = mix3(
                        [0.030, 0.065, 0.110],
                        [0.130, 0.270, 0.205],
                        smooth(0.035, 0.135, hc),
                    );
                    base = mix3(base, [0.560, 0.405, 0.250], smooth(0.180, 0.345, hc));
                    base = mix3(base, [0.910, 0.885, 0.830], smooth(0.510, 0.690, hc));
                    base = mix3(base, [0.76, 0.57, 0.32], sed.clamp(0.0, 1.0) * 0.72);
                    let mut c = [base[0] * diff, base[1] * diff, base[2] * diff];
                    let wmix = smooth(0.025, 0.30, water.clamp(0.0, 1.0)) * 0.94;
                    let wshade = (0.60 + 0.9 * (hr - hl) + 0.45 * (hd - hu)).clamp(0.0, 1.25);
                    let wcol = mix3([0.035, 0.17, 0.33], [0.20, 0.64, 0.84], wshade);
                    c = mix3(c, wcol, wmix);
                    put(&mut rgba, i, c, 1.0);
                }
                6 => {
                    let r = sample(xi, yi, 0);
                    let g = sample(xi, yi, 1);
                    let b = sample(xi, yi, 2);
                    let a = smooth(0.06, 0.88, sample(xi, yi, 3));
                    let boost = 0.86 + 0.22 * (1.0 - y as f32 / fh.max(1) as f32);
                    put(&mut rgba, i, [r * boost, g * boost, b * boost], a);
                }
                _ => {
                    let r = sample(xi, yi, 0);
                    let g = sample(xi, yi, 1);
                    let b = sample(xi, yi, 2);
                    let a = if ch == 4 { sample(xi, yi, 3) } else { 1.0 };
                    put(&mut rgba, i, [r, g, b], a);
                }
            }
        }
    }
    let pixels: Vec<Color32> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
        .collect();
    ColorImage::new([fw, fh], pixels)
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    if (e1 - e0).abs() < 1e-8 {
        return if x >= e1 { 1.0 } else { 0.0 };
    }
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mathnx_gfx::Painter;

    #[test]
    fn colorize_modes_produce_valid_rgba() {
        let r8: Vec<u8> = (0..16 * 12).map(|i| (i % 256) as u8).collect();
        for mode in 0..=3 {
            let img = colorize_field(&r8, 16, 12, 1, mode, [0.5, 0.1, 0.0, 0.0]);
            assert_eq!(img.resolution(), [16, 12]);
            assert!(img.pixels().iter().any(|p| p.a() > 0));
        }
        let rgba: Vec<u8> = (0..16 * 12 * 4).map(|i| (i % 256) as u8).collect();
        for mode in 4..=7 {
            let img = colorize_field(&rgba, 16, 12, 4, mode, [22.0, 0.0, 0.0, 0.0]);
            assert_eq!(img.resolution(), [16, 12]);
        }
    }

    #[test]
    fn paint_list_geometry_replays_without_panics() {
        // Build a small paint list that covers every command kind using the
        // same wire format the simulation painter emits.
        let mut p = Painter::new();
        p.begin(320.0, 200.0);
        p.scene_bg(
            320.0,
            200.0,
            mathnx_gfx::c(0x070A13),
            mathnx_gfx::c(0x02040A),
            &[],
            0.5,
        );
        p.fill_rrect(10.0, 10.0, 100.0, 40.0, 8.0, mathnx_gfx::c(0xFFC15E));
        p.fill_rrect_grad(
            10.0,
            60.0,
            100.0,
            40.0,
            8.0,
            mathnx_gfx::c(0xFFC15E),
            mathnx_gfx::c(0x7AA7FF),
        );
        p.stroke_rrect(10.0, 110.0, 100.0, 40.0, 8.0, mathnx_gfx::c(0x62E3C4), 2.0);
        p.fill_circle(160.0, 50.0, 20.0, mathnx_gfx::c(0xFFFFFF));
        p.stroke_circle(160.0, 100.0, 20.0, mathnx_gfx::c(0xFFFFFF), 2.0);
        p.glow(240.0, 60.0, 30.0, mathnx_gfx::ca(0xFF7A62, 0.5));
        p.orb(
            260.0,
            140.0,
            18.0,
            mathnx_gfx::c(0xFFC15E),
            mathnx_gfx::c(0x7A3B12),
            None,
        );
        p.line(0.0, 0.0, 320.0, 200.0, mathnx_gfx::c(0x62E3C4), 2.0);
        p.soft_line(0.0, 200.0, 320.0, 0.0, mathnx_gfx::ca(0xFFC15E, 0.3), 6.0);
        p.tri(
            (10.0, 150.0),
            (50.0, 150.0),
            (30.0, 190.0),
            mathnx_gfx::c(0xFF0000),
            mathnx_gfx::c(0x00FF00),
            mathnx_gfx::c(0x0000FF),
        );
        p.text(
            "HELLO",
            40.0,
            180.0,
            mathnx_gfx::Face::Mono,
            12.0,
            mathnx_gfx::c(0xFFFFFF),
            "left",
        );
        let field: Vec<u8> = (0..8 * 8).map(|i| (i * 4) as u8).collect();
        p.field(200.0, 120.0, 80.0, 60.0, 4.0, 0, [0.0; 4], &field, 8, 8);
        p.finish();
        let ctx = Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = ui.ctx().clone();
            egui::CentralPanel::default().show(ui, |ui| {
                let (resp, painter) = ui.allocate_painter(vec2(640.0, 400.0), egui::Sense::hover());
                let mut renderer = EguiPaintRenderer::new();
                let stats = renderer.draw(&ctx, &painter, resp.rect, &p);
                assert!(stats.draws >= 6 && stats.fields == 1);
            });
        });
        let shape_count = out.shapes.len();
        out.textures_delta.clear();
        assert!(shape_count > 0);
    }
}
