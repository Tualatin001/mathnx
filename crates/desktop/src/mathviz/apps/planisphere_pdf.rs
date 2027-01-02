//! Pure-Rust vector PDF generator for printable planisphere sheets.
//!
//! Outputs a compact multi-page PDF 1.4 (A4 landscape, 842 × 595 pt) with
//! monthly, timeless, stories, optional specific-day disks, and the foldable
//! frame with hours ring and horizon window.

use super::planisphere_data::{
    date_ring_angle, days_in_month, disk_geometry, project_point,
    project_unclipped, rotation_for_timestamp, SkyData,
};
use mathnx_math::astronomy::{
    compute_horizon_window, compute_solar_system, format_dec, format_ra, DiskGeom,
    SolarSystem, DEG_TO_RAD, RAD_TO_DEG, RA_TO_RAD,
};
use mathnx_math::config::PlanisphereConfig;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const PAGE_W: f64 = 842.0;
const PAGE_H: f64 = 595.0;
const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTHS_FULL: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

#[derive(Debug, Clone)]
pub struct PdfOptions {
    pub latitude: f64,
    pub year: i64,
    pub month: u32,
    pub include_day: bool,
    pub day_unix_ms: f64,
    pub day_date_label: String,
    pub day_time_label: String,
    pub message: String,
    pub mag_limit: f64,
}

struct PdfPage {
    content: String,
}

struct PdfDoc {
    pages: Vec<PdfPage>,
}

impl PdfDoc {
    fn new() -> Self {
        Self { pages: Vec::new() }
    }
    fn finish(self) -> Vec<u8> {
        let n = self.pages.len();
        let font_reg = 3 + n * 2;
        let font_bold = font_reg + 1;
        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
        let mut offsets: Vec<usize> = Vec::new();
        let mut push_obj = |out: &mut Vec<u8>, id: usize, body: &[u8]| {
            while offsets.len() <= id {
                offsets.push(0);
            }
            offsets[id] = out.len();
            out.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
            out.extend_from_slice(body);
            out.extend_from_slice(b"\nendobj\n");
        };
        push_obj(
            &mut out,
            1,
            b"<< /Type /Catalog /Pages 2 0 R >>",
        );
        let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 3 + i * 2)).collect();
        push_obj(
            &mut out,
            2,
            format!(
                "<< /Type /Pages /Kids [{}] /Count {} >>",
                kids.join(" "),
                n
            )
            .as_bytes(),
        );
        for (i, page) in self.pages.iter().enumerate() {
            let page_id = 3 + i * 2;
            let content_id = page_id + 1;
            let body = format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_W} {PAGE_H}] /Resources << /Font << /F1 {font_reg} 0 R /F2 {font_bold} 0 R >> >> /Contents {content_id} 0 R >>"
            );
            push_obj(&mut out, page_id, body.as_bytes());
            let stream = format!(
                "<< /Length {} >>\nstream\n{}\nendstream",
                page.content.len(),
                page.content
            );
            push_obj(&mut out, content_id, stream.as_bytes());
        }
        push_obj(
            &mut out,
            font_reg,
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
        );
        push_obj(
            &mut out,
            font_bold,
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>",
        );
        let max_id = font_bold;
        let xref_pos = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n", max_id + 1).as_bytes());
        out.extend_from_slice(b"0000000000 65535 f \n");
        for id in 1..=max_id {
            out.extend_from_slice(format!("{:010} 00000 n \n", offsets[id]).as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
                max_id + 1,
                xref_pos
            )
            .as_bytes(),
        );
        out
    }
}

#[derive(Clone, Copy)]
struct Rgb(f64, f64, f64);

fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb(r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0)
}

fn gray(v: f64) -> Rgb {
    let v = v.clamp(0.0, 1.0);
    Rgb(v, v, v)
}

const INK: Rgb = Rgb(0.07, 0.08, 0.10);
const MUTED: Rgb = Rgb(0.35, 0.40, 0.47);
const ACCENT: Rgb = Rgb(0.80, 0.29, 0.11);
const TEAL: Rgb = Rgb(0.14, 0.48, 0.46);
const BLUE: Rgb = Rgb(0.22, 0.36, 0.62);

fn map_winansi_char(c: char) -> Option<u8> {
    if c.is_ascii() {
        return Some(c as u8);
    }
    Some(match c {
        '°' => 0xB0,
        '±' => 0xB1,
        '×' => 0xD7,
        '−' => b'-',
        '—' => 0x97,
        '–' => 0x96,
        '…' => 0x85,
        '’' => 0x92,
        '‘' => 0x91,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        'é' => 0xE9,
        'è' => 0xE8,
        'á' => 0xE1,
        'í' => 0xED,
        'ó' => 0xF3,
        'ú' => 0xFA,
        'ñ' => 0xF1,
        'ü' => 0xFC,
        'ö' => 0xF6,
        'ä' => 0xE4,
        'ç' => 0xE7,
        '·' => 0xB7,
        '½' => 0xBD,
        '¼' => 0xBC,
        '¾' => 0xBE,
        _ => b'?',
    })
}

fn pdf_escape(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        let Some(b) = map_winansi_char(ch) else {
            out.push('?');
            continue;
        };
        match b {
            b'(' | b')' | b'\\' => {
                out.push('\\');
                out.push(b as char);
            }
            0x20..=0x7e => out.push(b as char),
            _ => out.push_str(&format!("\\{:03o}", b)),
        }
    }
    out
}

fn text_width(s: &str, size: f64) -> f64 {
    let mut w = 0.0;
    for ch in s.chars() {
        let f = match ch {
            'i' | 'l' | 'I' | '.' | ',' | '\'' | ':' | ';' | '|' | '!' | ' ' | '’' => 0.26,
            'm' | 'w' | 'M' | 'W' => 0.86,
            'f' | 't' | 'r' | 'j' | '-' | '(' | ')' => 0.34,
            'A'..='Z' => 0.66,
            '0'..='9' => 0.56,
            _ => 0.51,
        };
        w += f;
    }
    w * size
}

struct Canvas {
    buf: String,
    h: f64,
}

impl Canvas {
    fn new() -> Self {
        Self {
            buf: String::new(),
            h: PAGE_H,
        }
    }
    fn y(&self, y: f64) -> f64 {
        self.h - y
    }
    fn fill_rgb(&mut self, c: Rgb) {
        self.buf.push_str(&format!("{:.3} {:.3} {:.3} rg\n", c.0, c.1, c.2));
    }
    fn stroke_rgb(&mut self, c: Rgb) {
        self.buf.push_str(&format!("{:.3} {:.3} {:.3} RG\n", c.0, c.1, c.2));
    }
    fn line_width(&mut self, w: f64) {
        self.buf.push_str(&format!("{:.2} w\n", w));
    }
    fn dash(&mut self, on: f64, off: f64) {
        self.buf.push_str(&format!("[{:.1} {:.1}] 0 d\n", on, off));
    }
    fn solid(&mut self) {
        self.buf.push_str("[] 0 d\n");
    }
    fn save(&mut self) {
        self.buf.push_str("q\n");
    }
    fn restore(&mut self) {
        self.buf.push_str("Q\n");
    }
    fn move_to(&mut self, x: f64, y: f64) {
        self.buf
            .push_str(&format!("{:.2} {:.2} m\n", x, self.y(y)));
    }
    fn line_to(&mut self, x: f64, y: f64) {
        self.buf
            .push_str(&format!("{:.2} {:.2} l\n", x, self.y(y)));
    }
    fn curve_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, x: f64, y: f64) {
        let py = self.y(y);
        self.buf.push_str(&format!(
            "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n",
            x1,
            self.y(y1),
            x2,
            self.y(y2),
            x,
            py
        ));
    }
    fn close(&mut self) {
        self.buf.push_str("h\n");
    }
    fn circle_path(&mut self, cx: f64, cy: f64, r: f64) {
        let k = 0.5522847498 * r;
        self.move_to(cx + r, cy);
        self.curve_to(cx + r, cy + k, cx + k, cy + r, cx, cy + r);
        self.curve_to(cx - k, cy + r, cx - r, cy + k, cx - r, cy);
        self.curve_to(cx - r, cy - k, cx - k, cy - r, cx, cy - r);
        self.curve_to(cx + k, cy - r, cx + r, cy - k, cx + r, cy);
        self.close();
    }
    fn rect_path(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.buf.push_str(&format!(
            "{:.2} {:.2} {:.2} {:.2} re\n",
            x,
            self.y(y + h),
            w,
            h
        ));
    }
    fn fill(&mut self) {
        self.buf.push_str("f\n");
    }
    fn fill_evenodd(&mut self) {
        self.buf.push_str("f*\n");
    }
    fn stroke(&mut self) {
        self.buf.push_str("S\n");
    }
    fn fill_stroke(&mut self) {
        self.buf.push_str("B\n");
    }
    fn clip_circle(&mut self, cx: f64, cy: f64, r: f64) {
        self.save();
        self.circle_path(cx, cy, r);
        self.buf.push_str("W n\n");
    }
    fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        self.move_to(x0, y0);
        self.line_to(x1, y1);
    }
    fn circle_fill(&mut self, cx: f64, cy: f64, r: f64, color: Rgb) {
        self.fill_rgb(color);
        self.circle_path(cx, cy, r);
        self.fill();
    }
    fn circle_stroke(&mut self, cx: f64, cy: f64, r: f64, color: Rgb, width: f64) {
        self.stroke_rgb(color);
        self.line_width(width);
        self.circle_path(cx, cy, r);
        self.stroke();
    }
    fn text(&mut self, x: f64, y: f64, size: f64, bold: bool, color: Rgb, align: &str, s: &str) {
        let w = text_width(s, size);
        let dx = match align {
            "center" => -w * 0.5,
            "right" => -w,
            _ => 0.0,
        };
        let font = if bold { "/F2" } else { "/F1" };
        let escaped = pdf_escape(s);
        self.buf.push_str(&format!(
            "{r:.3} {g:.3} {b:.3} rg\nBT {font} {size:.2} Tf 1 0 0 1 {x:.2} {py:.2} Tm ({escaped}) Tj ET\n",
            r = color.0,
            g = color.1,
            b = color.2,
            x = x + dx,
            py = self.y(y)
        ));
    }
    /// Rotated text; angle is in canvas (y-down) convention and the text is centered on (x,y).
    fn text_rotated(&mut self, x: f64, y: f64, size: f64, bold: bool, color: Rgb, angle: f64, s: &str) {
        let w = text_width(s, size);
        let a = -angle;
        let (sa, ca) = a.sin_cos();
        let cx = x;
        let cy = self.y(y);
        let ox = cx - (w * 0.5) * ca + 0.35 * size * sa;
        let oy = cy - (w * 0.5) * sa - 0.35 * size * ca;
        let font = if bold { "/F2" } else { "/F1" };
        let escaped = pdf_escape(s);
        self.buf.push_str(&format!(
            "{r:.3} {g:.3} {b:.3} rg\nBT {font} {size:.2} Tf {ca:.4} {sa:.4} {na:.4} {ca:.4} {ox:.2} {oy:.2} Tm ({escaped}) Tj ET\n",
            r = color.0,
            g = color.1,
            b = color.2,
            na = -sa,
        ));
    }
}

fn annulus_fill(canvas: &mut Canvas, cx: f64, cy: f64, r_in: f64, r_out: f64, color: Rgb) {
    canvas.fill_rgb(color);
    canvas.circle_path(cx, cy, r_out);
    // inner circle reversed by using even-odd fill instead
    canvas.circle_path(cx, cy, r_in);
    canvas.fill_evenodd();
}

fn star_radius_pdf(mag: f64) -> f64 {
    let m = mag.clamp(-1.5, 9.0);
    (0.24 + 2.0 * 0.60f64.powf(m)).min(3.0)
}

// ---------------------------------------------------------------------------
// Shared print disk renderer
// ---------------------------------------------------------------------------

struct DiskPageOptions<'a> {
    title: &'a str,
    subtitle: &'a str,
    total_pages: usize,
    month_highlight: Option<(i64, u32)>,
    show_planets_on_ms: Option<f64>,
    mag_limit: f64,
    footer_message: &'a str,
    stories: bool,
}

fn draw_page_header_footer(canvas: &mut Canvas, title: &str, subtitle: &str, page: usize, total: usize, message: &str) {
    canvas.text(42.0, 34.0, 15.0, true, INK, "left", title);
    if !subtitle.is_empty() {
        canvas.text(PAGE_W - 42.0, 34.0, 9.0, false, MUTED, "right", subtitle);
    }
    canvas.text(
        PAGE_W - 42.0,
        PAGE_H - 18.0,
        8.0,
        false,
        MUTED,
        "right",
        &format!("Page {} of {}", page, total),
    );
    canvas.text(
        42.0,
        PAGE_H - 18.0,
        8.0,
        false,
        MUTED,
        "left",
        if message.is_empty() {
            "Print at 100% scale on A4 landscape card stock."
        } else {
            message
        },
    );
}

fn draw_months_ring(canvas: &mut Canvas, geom: &DiskGeom, year: i64, highlight: Option<(i64, u32)>) {
    let cx = geom.cx;
    let cy = geom.cy;
    let r_in = geom.months_inner_radius;
    let r_out = geom.months_outer_radius;
    let band = r_out - r_in;
    annulus_fill(canvas, cx, cy, r_in, r_out, RGB_WHITE_PDF);
    // Month boundaries + ticks
    let year = highlight.map(|(y, _)| y).unwrap_or(year);
    for m in 1..=12u32 {
        let start = date_ring_angle(year, m as i64, 1, 0.0, geom, 0.0);
        let (ny, nm) = if m == 12 { (year + 1, 1) } else { (year, m + 1) };
        let end = date_ring_angle(ny, nm as i64, 1, 0.0, geom, 0.0);
        let mut span = end - start;
        while span > PI {
            span -= TAU;
        }
        while span < -PI {
            span += TAU;
        }
        // boundary line
        canvas.stroke_rgb(gray(0.25));
        canvas.line_width(0.6);
        canvas.line(
            cx + r_in * start.cos(),
            cy + r_in * start.sin(),
            cx + r_out * start.cos(),
            cy + r_out * start.sin(),
        );
        canvas.stroke();
        let ndays = days_in_month(year, m);
        // daily ticks
        canvas.stroke_rgb(gray(0.55));
        canvas.line_width(0.35);
        for day in 1..ndays {
            let a = start + span * (day as f64 / ndays as f64);
            let len = if (day + 1) % 5 == 0 { band * 0.36 } else { band * 0.22 };
            canvas.line(
                cx + r_in * a.cos(),
                cy + r_in * a.sin(),
                cx + (r_in + len) * a.cos(),
                cy + (r_in + len) * a.sin(),
            );
        }
        canvas.stroke();
        // month label
        let a_mid = start + span * 0.5;
        let lr = r_in + band * 0.72;
        canvas.text_rotated(
            cx + lr * a_mid.cos(),
            cy + lr * a_mid.sin(),
            (band * 0.34).clamp(5.0, 8.5),
            true,
            gray(0.15),
            a_mid + FRAC_PI_2,
            MONTHS_SHORT[(m - 1) as usize],
        );
    }
    if let Some((hy, hm)) = highlight {
        let start = date_ring_angle(hy, hm as i64, 1, 0.0, geom, 0.0);
        let (ny, nm) = if hm == 12 { (hy + 1, 1) } else { (hy, hm + 1) };
        let end = date_ring_angle(ny, nm as i64, 1, 0.0, geom, 0.0);
        let steps = 24;
        let mut span = end - start;
        while span > PI {
            span -= TAU;
        }
        while span < -PI {
            span += TAU;
        }
        canvas.stroke_rgb(ACCENT);
        canvas.line_width(1.6);
        for i in 0..steps {
            let a0 = start + span * i as f64 / steps as f64;
            let a1 = start + span * (i + 1) as f64 / steps as f64;
            let rr = r_out - band * 0.10;
            canvas.line(
                cx + rr * a0.cos(),
                cy + rr * a0.sin(),
                cx + rr * a1.cos(),
                cy + rr * a1.sin(),
            );
        }
        canvas.stroke();
        // close the start boundary stroke
        canvas.stroke_rgb(ACCENT);
        canvas.line_width(1.2);
        canvas.line(
            cx + r_in * start.cos(),
            cy + r_in * start.sin(),
            cx + r_out * start.cos(),
            cy + r_out * start.sin(),
        );
        canvas.stroke();
    }
    canvas.circle_stroke(cx, cy, r_out, gray(0.20), 0.9);
    canvas.circle_stroke(cx, cy, r_in, gray(0.42), 0.6);
}

const RGB_WHITE_PDF: Rgb = Rgb(1.0, 1.0, 1.0);

fn draw_hours_ring_pdf(canvas: &mut Canvas, geom: &DiskGeom) {
    let cx = geom.cx;
    let cy = geom.cy;
    let r_in = geom.hours_inner_radius;
    let r_out = geom.hours_outer_radius;
    let band = r_out - r_in;
    annulus_fill(canvas, cx, cy, r_in, r_out, RGB_WHITE_PDF);
    canvas.stroke_rgb(gray(0.35));
    canvas.line_width(0.35);
    for q in 0..96 {
        if q % 4 == 0 {
            continue;
        }
        let hour = q as f64 / 4.0;
        let a = -FRAC_PI_2 - geom.hemi_sign * hour * RA_TO_RAD;
        let len = if q % 2 == 0 { band * 0.26 } else { band * 0.14 };
        canvas.line(
            cx + r_out * a.cos(),
            cy + r_out * a.sin(),
            cx + (r_out - len) * a.cos(),
            cy + (r_out - len) * a.sin(),
        );
    }
    canvas.stroke();
    canvas.stroke_rgb(gray(0.15));
    canvas.line_width(0.65);
    for h in 0..24 {
        let a = -FRAC_PI_2 - geom.hemi_sign * h as f64 * RA_TO_RAD;
        canvas.line(
            cx + r_out * a.cos(),
            cy + r_out * a.sin(),
            cx + (r_out - band * 0.34) * a.cos(),
            cy + (r_out - band * 0.34) * a.sin(),
        );
    }
    canvas.stroke();
    for h in 0..24 {
        let a = -FRAC_PI_2 - geom.hemi_sign * h as f64 * RA_TO_RAD;
        canvas.text_rotated(
            cx + (r_in + band * 0.42) * a.cos(),
            cy + (r_in + band * 0.42) * a.sin(),
            (band * 0.40).clamp(5.5, 8.0),
            false,
            gray(0.15),
            a + FRAC_PI_2,
            &format!("{:02}", h),
        );
    }
    canvas.circle_stroke(cx, cy, r_out, gray(0.20), 0.9);
    canvas.circle_stroke(cx, cy, r_in, gray(0.42), 0.6);
}

fn project_constellation_label_points(data: &SkyData) -> Vec<(String, f64, f64)> {
    // name -> spherical centroid of segments
    let mut map: std::collections::HashMap<String, (f64, f64, f64, usize)> =
        std::collections::HashMap::new();
    for seg in &data.segments {
        let e = map.entry(seg.id.clone()).or_insert((0.0, 0.0, 0.0, 0));
        for (ra, dec) in [(seg.ra0, seg.dec0), (seg.ra1, seg.dec1)] {
            let ra_r = ra * RA_TO_RAD;
            let dec_r = dec * DEG_TO_RAD;
            e.0 += dec_r.cos() * ra_r.cos();
            e.1 += dec_r.cos() * ra_r.sin();
            e.2 += dec_r.sin();
            e.3 += 1;
        }
    }
    let mut out = Vec::new();
    for meta in &data.constellations {
        if let Some((sx, sy, sz, _)) = map.get(&meta.id) {
            let len = (sx * sx + sy * sy + sz * sz).sqrt();
            if len > 1e-6 {
                let dec = (sz / len).clamp(-1.0, 1.0).asin() * RAD_TO_DEG;
                let ra = (sy.atan2(*sx) * RAD_TO_DEG / 15.0).rem_euclid(24.0);
                out.push((meta.name.clone(), ra, dec));
            }
        }
    }
    out
}

fn draw_sky_content_pdf(
    canvas: &mut Canvas,
    geom: &DiskGeom,
    data: &SkyData,
    opts: &DiskPageOptions,
    rotation: f64,
) {
    let cx = geom.cx;
    let cy = geom.cy;
    let r = geom.radius;
    canvas.clip_circle(cx, cy, r + 0.5);

    // Milky Way contours
    let shades = [0.93, 0.91, 0.89, 0.87, 0.85];
    for (li, layer) in data.milkyway.iter().enumerate() {
        canvas.fill_rgb(gray(shades[li.min(shades.len() - 1)]));
        let mut any = false;
        for ring in layer {
            if ring.len() < 3 {
                continue;
            }
            let step = if ring.len() > 1400 { 2 } else { 1 };
            let mut first = true;
            let mut k = 0;
            while k < ring.len() {
                let (ra, dec) = ring[k];
                let (x, y) = project_unclipped(ra, dec, geom, rotation);
                if first {
                    canvas.move_to(x, y);
                    first = false;
                } else {
                    canvas.line_to(x, y);
                }
                k += step;
            }
            canvas.close();
            any = true;
        }
        if any {
            canvas.fill_evenodd();
        }
    }

    if opts.stories {
        draw_story_content_pdf(canvas, geom, data, rotation);
        canvas.restore();
        return;
    }

    // Subtle equatorial grid
    canvas.stroke_rgb(gray(0.84));
    canvas.line_width(0.35);
    for &dec in &[-60.0, -30.0, 0.0, 30.0, 60.0] {
        if dec < geom.min_dec_deg || dec > geom.max_dec_deg {
            continue;
        }
        let pts = 72;
        let mut started = false;
        for i in 0..=pts {
            let ra = i as f64 / pts as f64 * 24.0;
            if let Some((x, y)) = project_point(ra, dec, geom, rotation) {
                if !started {
                    canvas.move_to(x, y);
                    started = true;
                } else {
                    canvas.line_to(x, y);
                }
            }
        }
        if started {
            canvas.stroke();
        }
    }
    for h in 0..12 {
        let ra = h as f64 * 2.0;
        let mut started = false;
        for i in 0..=36 {
            let dec = geom.min_dec_deg + (geom.max_dec_deg - geom.min_dec_deg) * i as f64 / 36.0;
            if let Some((x, y)) = project_point(ra, dec, geom, rotation) {
                if !started {
                    canvas.move_to(x, y);
                    started = true;
                } else {
                    canvas.line_to(x, y);
                }
            }
        }
        if started {
            canvas.stroke();
        }
    }

    // Constellation lines
    canvas.stroke_rgb(gray(0.28));
    canvas.line_width(0.65);
    for seg in &data.segments {
        if let (Some(p0), Some(p1)) = (
            project_point(seg.ra0, seg.dec0, geom, rotation),
            project_point(seg.ra1, seg.dec1, geom, rotation),
        ) {
            // simple 4-point great-circle interpolation
            let (x0, y0) = p0;
            let (x1, y1) = p1;
            canvas.move_to(x0, y0);
            canvas.line_to(x1, y1);
        }
    }
    canvas.stroke();

    // Constellation labels
    for (name, ra, dec) in project_constellation_label_points(data) {
        if let Some((x, y)) = project_point(ra, dec, geom, rotation) {
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy < (r * 0.86) * (r * 0.86) {
                canvas.text(x, y, 5.4, true, gray(0.38), "center", &name.to_uppercase());
            }
        }
    }

    // Stars
    for star in &data.stars {
        if star.vis_m > opts.mag_limit {
            continue;
        }
        if let Some((x, y)) = project_point(star.ra, star.dec, geom, rotation) {
            let rad = star_radius_pdf(star.vis_m) * 0.78;
            let shade = if star.vis_m <= 3.0 {
                0.08
            } else {
                let t = ((star.vis_m - 3.0) / 5.0).clamp(0.0, 1.0);
                0.08 + 0.45 * t.powf(0.85)
            };
            canvas.fill_rgb(gray(shade));
            if rad < 0.35 {
                canvas.rect_path(x - 0.25, y - 0.25, 0.5, 0.5);
            } else {
                canvas.circle_path(x, y, rad);
            }
            canvas.fill();
        }
    }

    // Deep-sky objects
    for dso in &data.dsos {
        if let Some(mag) = dso.mag {
            if mag > opts.mag_limit + 0.6 {
                continue;
            }
        }
        if let Some((x, y)) = project_point(dso.ra, dso.dec, geom, rotation) {
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy > (r * 0.97) * (r * 0.97) {
                continue;
            }
            draw_dso_marker_pdf(canvas, dso.type_key, x, y, 2.2);
            if dso.catalog == "Messier"
                && dso.mag.map(|m| m <= 6.8).unwrap_or(false)
                && opts.mag_limit >= 6.0
            {
                canvas.text(x + 3.4, y + 1.2, 4.6, true, gray(0.25), "left", &dso.id);
            }
        }
    }

    // Sun / Moon / planets for monthly or day disks
    if let Some(unix_ms) = opts.show_planets_on_ms {
        let sys = compute_solar_system(unix_ms, Some((geom.latitude_deg, 0.0)));
        draw_solar_system_pdf(canvas, geom, rotation, &sys, true);
    }

    canvas.restore();
}

fn draw_dso_marker_pdf(canvas: &mut Canvas, type_key: &str, x: f64, y: f64, r: f64) {
    let color = match type_key {
        "Galaxy" => BLUE,
        "Planetary Nebula" => TEAL,
        "Nebula" => rgb(180, 105, 30),
        "Open Cluster" => rgb(120, 80, 160),
        "Globular Cluster" => rgb(150, 115, 25),
        "Supernova Remnant" => rgb(170, 70, 35),
        _ => gray(0.35),
    };
    canvas.stroke_rgb(color);
    canvas.line_width(0.6);
    match type_key {
        "Galaxy" => {
            // ellipse approximated with 4 curves
            let k = 0.5523;
            let (ex, ey) = (r * 1.7, r * 0.85);
            canvas.move_to(x + ex, y);
            canvas.curve_to(x + ex, y + ey * k, x + ex * k, y + ey, x, y + ey);
            canvas.curve_to(x - ex * k, y + ey, x - ex, y + ey * k, x - ex, y);
            canvas.curve_to(x - ex, y - ey * k, x - ex * k, y - ey, x, y - ey);
            canvas.curve_to(x + ex * k, y - ey, x + ex, y - ey * k, x + ex, y);
            canvas.close();
            canvas.stroke();
        }
        "Open Cluster" => {
            canvas.circle_path(x, y, r);
            canvas.stroke();
            for i in 0..4 {
                let a = i as f64 * PI * 0.5 + 0.4;
                canvas.move_to(x + r * 1.4 * a.cos(), y + r * 1.4 * a.sin());
                canvas.line_to(x + r * 1.4 * a.cos() + 0.1, y + r * 1.4 * a.sin() + 0.1);
            }
            canvas.stroke();
        }
        "Globular Cluster" => {
            canvas.circle_path(x, y, r);
            canvas.stroke();
            canvas.line(x - r, y, x + r, y);
            canvas.line(x, y - r, x, y + r);
            canvas.stroke();
        }
        "Nebula" => {
            canvas.move_to(x, y - r);
            canvas.line_to(x + r, y);
            canvas.line_to(x, y + r);
            canvas.line_to(x - r, y);
            canvas.close();
            canvas.stroke();
        }
        "Planetary Nebula" => {
            canvas.circle_path(x, y, r);
            canvas.stroke();
            canvas.line(x - r * 0.5, y - r, x + r * 0.5, y - r);
            canvas.line(x - r * 0.5, y + r, x + r * 0.5, y + r);
            canvas.stroke();
        }
        _ => {
            canvas.rect_path(x - r, y - r, r * 2.0, r * 2.0);
            canvas.stroke();
        }
    }
}

fn draw_symbol_with_label(
    canvas: &mut Canvas,
    x: f64,
    y: f64,
    color: Rgb,
    r: f64,
    label: &str,
    label_color: Rgb,
) {
    canvas.circle_fill(x, y, r, color);
    canvas.circle_stroke(x, y, r + 1.2, color, 0.45);
    if !label.is_empty() {
        canvas.text(x + r + 2.4, y + 1.3, 5.4, true, label_color, "left", label);
    }
}

fn draw_solar_system_pdf(
    canvas: &mut Canvas,
    geom: &DiskGeom,
    rotation: f64,
    sys: &SolarSystem,
    show_nodes: bool,
) {
    let mut draw_body = |ra: f64, dec: f64, color: Rgb, r: f64, label: &str| {
        if let Some((x, y)) = project_point(ra, dec, geom, rotation) {
            let dx = x - geom.cx;
            let dy = y - geom.cy;
            if dx * dx + dy * dy <= (geom.radius * 0.99) * (geom.radius * 0.99) {
                draw_symbol_with_label(canvas, x, y, color, r, label, gray(0.12));
            }
        }
    };
    draw_body(sys.sun.ra, sys.sun.dec, rgb(215, 150, 20), 3.4, "Sun");
    draw_body(
        sys.moon.ra,
        sys.moon.dec,
        gray(0.35),
        2.8,
        &format!("Moon ({})", sys.moon.phase_name.clone().unwrap_or_default()),
    );
    for p in &sys.planets {
        let color = match p.name.as_str() {
            "Mercury" => gray(0.42),
            "Venus" => rgb(190, 140, 35),
            "Mars" => rgb(185, 75, 35),
            "Jupiter" => rgb(150, 105, 40),
            "Saturn" => rgb(140, 115, 50),
            "Uranus" => rgb(45, 130, 145),
            "Neptune" => rgb(45, 80, 155),
            _ => rgb(110, 80, 110),
        };
        let deg = if p.retrograde { " R" } else { "" };
        draw_body(p.ra, p.dec, color, 2.2, &format!("{}{}", p.name, deg));
    }
    if show_nodes {
        draw_body(
            sys.north_node.ra,
            sys.north_node.dec,
            gray(0.25),
            1.8,
            "Asc. node",
        );
        draw_body(
            sys.south_node.ra,
            sys.south_node.dec,
            gray(0.25),
            1.8,
            "Desc. node",
        );
    }
}

fn quadratic_curve_points(
    x0: f64,
    y0: f64,
    cpx: f64,
    cpy: f64,
    x1: f64,
    y1: f64,
    steps: usize,
) -> Vec<(f64, f64)> {
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let mt = 1.0 - t;
        pts.push((
            mt * mt * x0 + 2.0 * mt * t * cpx + t * t * x1,
            mt * mt * y0 + 2.0 * mt * t * cpy + t * t * y1,
        ));
    }
    pts
}

fn story_node_layout_pdf(
    data: &SkyData,
    geom: &DiskGeom,
    rotation: f64,
) -> std::collections::HashMap<String, (f64, f64)> {
    let mut map = std::collections::HashMap::new();
    for node in &data.history_nodes {
        if let Some((x, y)) = project_point(node.ra, node.dec, geom, rotation) {
            let dx = x - geom.cx;
            let dy = y - geom.cy;
            if dx * dx + dy * dy <= (geom.radius * 0.93) * (geom.radius * 0.93) {
                map.insert(node.id.clone(), (x, y));
            }
        }
    }
    map
}

fn draw_story_content_pdf(canvas: &mut Canvas, geom: &DiskGeom, data: &SkyData, rotation: f64) {
    let positions = story_node_layout_pdf(data, geom, rotation);
    // relations
    for rel in &data.relations {
        let (Some(&(x0, y0)), Some(&(x1, y1))) =
            (positions.get(&rel.from), positions.get(&rel.to))
        else {
            continue;
        };
        let dx = x1 - x0;
        let dy = y1 - y0;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 4.0 {
            continue;
        }
        let mx = (x0 + x1) * 0.5;
        let my = (y0 + y1) * 0.5;
        let nx = -dy / dist;
        let ny = dx / dist;
        let bend = (dist * 0.16).min(40.0);
        let cpx = mx + nx * bend;
        let cpy = my + ny * bend;
        let color = if rel.kind == "myth" { TEAL } else { ACCENT };
        canvas.stroke_rgb(color);
        canvas.line_width(0.7);
        let pts = quadratic_curve_points(x0, y0, cpx, cpy, x1, y1, 20);
        canvas.move_to(pts[0].0, pts[0].1);
        for p in &pts[1..] {
            canvas.line_to(p.0, p.1);
        }
        canvas.stroke();
        if rel.directed {
            let prev = &pts[pts.len() - 2];
            let ang = (y1 - prev.1).atan2(x1 - prev.0);
            let hl = 4.2;
            canvas.stroke_rgb(color);
            canvas.line_width(0.7);
            canvas.line(x1, y1, x1 - hl * (ang - 0.45).cos(), y1 - hl * (ang - 0.45).sin());
            canvas.line(x1, y1, x1 - hl * (ang + 0.45).cos(), y1 - hl * (ang + 0.45).sin());
            canvas.stroke();
        }
    }
    // nodes
    for node in &data.history_nodes {
        let Some(&(x, y)) = positions.get(&node.id) else {
            continue;
        };
        let r = 1.6 + (node.degree as f64).sqrt() * 0.9;
        canvas.fill_rgb(BLUE);
        canvas.circle_path(x, y, r);
        canvas.fill();
        canvas.stroke_rgb(RGB_WHITE_PDF);
        canvas.line_width(0.5);
        canvas.circle_path(x, y, r);
        canvas.stroke();
    }
    // labels
    for node in &data.history_nodes {
        let Some(&(x, y)) = positions.get(&node.id) else {
            continue;
        };
        let r = 1.6 + (node.degree as f64).sqrt() * 0.9;
        let label = if node.name.len() > 14 {
            node.name.chars().take(13).collect::<String>()
        } else {
            node.name.clone()
        };
        canvas.text(x, y + r + 5.5, 5.2, false, gray(0.22), "center", &label);
    }
}

fn draw_sky_wheel_page(
    data: &SkyData,
    opts: &DiskPageOptions,
    lat: f64,
    page_num: usize,
) -> Vec<u8> {
    let mut canvas = Canvas::new();
    draw_page_header_footer(
        &mut canvas,
        opts.title,
        opts.subtitle,
        page_num,
        opts.total_pages,
        opts.footer_message,
    );
    let geom = disk_geometry(PAGE_W, PAGE_H, lat, 68.0);
    let rotation = 0.0;
    let hy = opts.month_highlight.map(|(y, _)| y).unwrap_or(2026);
    draw_months_ring(&mut canvas, &geom, hy, opts.month_highlight);
    // Spacer ring where the frame's hours ring sits
    let cx = geom.cx;
    let cy = geom.cy;
    let hp = geom.hours_outer_radius;
    let skin = geom.radius;
    canvas.stroke_rgb(gray(0.72));
    canvas.line_width(0.3);
    canvas.circle_stroke(cx, cy, hp, gray(0.72), 0.3);
    // Spacer labels
    let lat_tag = format!(
        "{:.1}°{}",
        lat.abs(),
        if lat < 0.0 { "S" } else { "N" }
    );
    for i in 0..4 {
        let a = -FRAC_PI_2 + i as f64 * PI * 0.5;
        let r = skin + (hp - skin) * 0.5;
        canvas.text_rotated(
            cx + r * a.cos(),
            cy + r * a.sin(),
            4.8,
            false,
            gray(0.55),
            a + FRAC_PI_2,
            if i % 2 == 0 {
                &lat_tag
            } else {
                "PLANISPHERE"
            },
        );
    }
    // Inner disk
    draw_sky_content_pdf(&mut canvas, &geom, data, opts, rotation);
    // Inner boundary and cut line
    canvas.circle_stroke(cx, cy, geom.radius, gray(0.42), 0.6);
    canvas.circle_stroke(cx, cy, geom.months_inner_radius, gray(0.22), 0.8);
    // Outer dashed cut line
    canvas.save();
    canvas.dash(3.0, 2.5);
    canvas.stroke_rgb(gray(0.35));
    canvas.line_width(0.6);
    canvas.circle_path(cx, cy, geom.months_outer_radius + 1.5);
    canvas.stroke();
    canvas.restore();
    canvas.solid();
    // Pivot crosshair
    canvas.stroke_rgb(gray(0.35));
    canvas.line_width(0.5);
    canvas.line(cx - 4.0, cy, cx + 4.0, cy);
    canvas.line(cx, cy - 4.0, cx, cy + 4.0);
    canvas.stroke();
    if opts.stories {
        draw_stories_legend_pdf(&mut canvas);
    }
    // Instruction lines in bottom-left corner
    canvas.finish_page()
}

impl Canvas {
    fn finish_page(self) -> Vec<u8> {
        self.buf.into_bytes()
    }
}

fn draw_stories_legend_pdf(canvas: &mut Canvas) {
    let x = 42.0;
    let y = PAGE_H - 50.0;
    canvas.fill_rgb(RGB_WHITE_PDF);
    canvas.rect_path(x - 8.0, y - 12.0, 210.0, 36.0);
    canvas.fill_stroke();
    canvas.stroke_rgb(TEAL);
    canvas.line_width(1.0);
    canvas.line(x - 2.0, y, x + 20.0, y);
    canvas.stroke();
    canvas.text(x + 26.0, y + 2.5, 7.5, false, gray(0.2), "left", "Myth connection");
    canvas.stroke_rgb(ACCENT);
    canvas.line_width(1.0);
    canvas.line(x - 2.0, y + 12.0, x + 20.0, y + 12.0);
    canvas.stroke();
    canvas.text(x + 26.0, y + 14.0, 7.5, false, gray(0.2), "left", "Historical split / shared stars");
    canvas.circle_fill(x + 4.0, y + 22.0, 2.2, BLUE);
    canvas.text(x + 26.0, y + 24.0, 7.0, false, gray(0.2), "left", "Node size = number of story links");
}

fn draw_frame_page(
    config: &PlanisphereConfig,
    opts: &PdfOptions,
    page: usize,
    total: usize,
    lat: f64,
) -> Vec<u8> {
    let mut canvas = Canvas::new();
    let lat_tag = format!("{:.1}°{}", lat.abs(), if lat < 0.0 { "S" } else { "N" });
    canvas.text(
        42.0,
        32.0,
        15.0,
        true,
        INK,
        "left",
        &format!("{} \u{2014} Frame & horizon window", config.title),
    );
    canvas.text(
        PAGE_W - 42.0,
        32.0,
        9.0,
        false,
        MUTED,
        "right",
        &format!("Latitude {}", lat_tag),
    );
    if !opts.message.is_empty() {
        canvas.text(PAGE_W * 0.5, PAGE_H - 16.0, 9.0, true, INK, "center", &opts.message);
    }
    canvas.text(
        PAGE_W - 42.0,
        PAGE_H - 16.0,
        8.0,
        false,
        MUTED,
        "right",
        &format!("Page {} of {}", page, total),
    );
    let geom = disk_geometry(PAGE_W, PAGE_H, lat, 58.0);
    let cx = geom.cx;
    let cy = geom.cy;
    // Foldable pocket outline (pocket with side tabs + bottom flap)
    let outer = geom.months_outer_radius + 26.0;
    canvas.save();
    canvas.dash(2.5, 2.0);
    canvas.stroke_rgb(gray(0.65));
    canvas.line_width(0.6);
    canvas.rect_path(cx - outer - 10.0, cy - outer + 6.0, (outer + 10.0) * 2.0, outer * 2.0 - 6.0);
    canvas.stroke();
    // folds
    canvas.line(cx - outer, cy - outer + 6.0, cx - outer, cy + outer);
    canvas.line(cx + outer, cy - outer + 6.0, cx + outer, cy + outer);
    canvas.line(cx - outer, cy + outer - 22.0, cx + outer, cy + outer - 22.0);
    canvas.stroke();
    canvas.restore();
    canvas.solid();
    canvas.text(
        cx,
        cy + outer + 24.0,
        7.5,
        true,
        MUTED,
        "center",
        "CUT OUTER DISK + OVAL WINDOW \u{2022} FOLD TABS ALONG DASHED LINES \u{2022} INSERT A ROTATING DISK BEHIND",
    );

    // White face inside hours ring + horizon window cutout
    canvas.fill_rgb(RGB_WHITE_PDF);
    canvas.circle_path(cx, cy, geom.hours_inner_radius);
    canvas.fill();
    let hw = compute_horizon_window(&geom, 240);
    // Mask outside horizon (between inner hours ring and horizon oval) in very light gray
    canvas.fill_rgb(gray(0.94));
    canvas.circle_path(cx, cy, geom.radius);
    if hw.polygon.len() >= 3 {
        canvas.move_to(hw.polygon[0].0, hw.polygon[0].1);
        for p in &hw.polygon[1..] {
            canvas.line_to(p.0, p.1);
        }
        canvas.close();
    }
    canvas.fill_evenodd();
    // Dashed cut oval
    canvas.save();
    canvas.dash(3.0, 2.2);
    canvas.stroke_rgb(gray(0.35));
    canvas.line_width(0.7);
    if hw.polygon.len() >= 3 {
        canvas.move_to(hw.polygon[0].0, hw.polygon[0].1);
        for p in &hw.polygon[1..] {
            canvas.line_to(p.0, p.1);
        }
        canvas.close();
    }
    canvas.stroke();
    canvas.restore();
    canvas.solid();
    // Horizon border
    canvas.stroke_rgb(gray(0.15));
    canvas.line_width(1.0);
    if hw.polygon.len() >= 3 {
        canvas.move_to(hw.polygon[0].0, hw.polygon[0].1);
        for p in &hw.polygon[1..] {
            canvas.line_to(p.0, p.1);
        }
        canvas.close();
    }
    canvas.stroke();
    // Zenith cross
    canvas.stroke_rgb(gray(0.4));
    canvas.line_width(0.5);
    canvas.line(hw.zenith.0 - 4.0, hw.zenith.1, hw.zenith.0 + 4.0, hw.zenith.1);
    canvas.line(hw.zenith.0, hw.zenith.1 - 4.0, hw.zenith.0, hw.zenith.1 + 4.0);
    canvas.stroke();
    // Cardinals
    for (ch, x, y) in &hw.cardinals {
        let dx = x - hw.zenith.0;
        let dy = y - hw.zenith.1;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let lx = x - dx / len * 11.0;
        let ly = y - dy / len * 11.0;
        let name = match ch {
            'N' => config.stories.north.as_str(),
            'E' => config.stories.east.as_str(),
            'S' => config.stories.south.as_str(),
            _ => config.stories.west.as_str(),
        };
        canvas.text(lx, ly + 2.5, 7.5, true, INK, "center", name);
    }
    // Hours ring on top
    draw_hours_ring_pdf(&mut canvas, &geom);
    // centre cut-out marker
    canvas.stroke_rgb(gray(0.45));
    canvas.line_width(0.45);
    canvas.line(cx - 3.0, cy, cx + 3.0, cy);
    canvas.line(cx, cy - 3.0, cx, cy + 3.0);
    canvas.stroke();
    canvas.finish_page()
}

fn draw_day_disk_page(
    data: &SkyData,
    config: &PlanisphereConfig,
    opts: &PdfOptions,
    page: usize,
    total: usize,
    lat: f64,
) -> Vec<u8> {
    let title = format!(
        "Specific day sky \u{2014} {} {}",
        opts.day_date_label, opts.day_time_label
    );
    let subtitle = format!(
        "{:.1}°{}",
        lat.abs(),
        if lat < 0.0 { "S" } else { "N" }
    );
    let geom = disk_geometry(PAGE_W, PAGE_H, lat, 68.0);
    let (rot, _parts) = rotation_for_timestamp(opts.day_unix_ms, &geom, None);
    let month_h = None;
    let page_opts = DiskPageOptions {
        title: &title,
        subtitle: &subtitle,
        total_pages: total,
        month_highlight: month_h,
        show_planets_on_ms: Some(opts.day_unix_ms),
        mag_limit: opts.mag_limit,
        footer_message: if opts.message.is_empty() {
            &config.pdf_dialog.note
        } else {
            &opts.message
        },
        stories: false,
    };
    // Prepend rotation: draw wheel with months ring then content using rotation.
    // Reuse draw_sky_wheel_page layout by rendering custom content with rotation.
    let _ = rot;
    let mut canvas = Canvas::new();
    draw_page_header_footer(
        &mut canvas,
        &title,
        &subtitle,
        page,
        total,
        &page_opts.footer_message,
    );
    let cx = geom.cx;
    let cy = geom.cy;
    draw_months_ring(&mut canvas, &geom, opts.year, None);
    canvas.circle_stroke(cx, cy, geom.hours_outer_radius, gray(0.72), 0.3);
    let lat_tag = subtitle.clone();
    for i in 0..4 {
        let a = -FRAC_PI_2 + i as f64 * PI * 0.5;
        let r = geom.radius + (geom.hours_outer_radius - geom.radius) * 0.5;
        canvas.text_rotated(
            cx + r * a.cos(),
            cy + r * a.sin(),
            4.8,
            false,
            gray(0.55),
            a + FRAC_PI_2,
            if i % 2 == 0 { &lat_tag } else { "PLANISPHERE" },
        );
    }
    draw_sky_content_pdf(&mut canvas, &geom, data, &page_opts, rot);
    canvas.circle_stroke(cx, cy, geom.radius, gray(0.42), 0.6);
    canvas.circle_stroke(cx, cy, geom.months_inner_radius, gray(0.22), 0.8);
    canvas.save();
    canvas.dash(3.0, 2.5);
    canvas.stroke_rgb(gray(0.35));
    canvas.line_width(0.6);
    canvas.circle_path(cx, cy, geom.months_outer_radius + 1.5);
    canvas.stroke();
    canvas.restore();
    canvas.solid();
    canvas.stroke_rgb(gray(0.35));
    canvas.line_width(0.5);
    canvas.line(cx - 4.0, cy, cx + 4.0, cy);
    canvas.line(cx, cy - 4.0, cx, cy + 4.0);
    canvas.stroke();
    canvas.finish_page()
}

fn draw_sky_card_page(
    config: &PlanisphereConfig,
    opts: &PdfOptions,
    sys: &SolarSystem,
    page: usize,
    total: usize,
    lat: f64,
) -> Vec<u8> {
    let mut canvas = Canvas::new();
    let title = format!(
        "Sky Card \u{2014} {} {}",
        opts.day_date_label, opts.day_time_label
    );
    canvas.text(42.0, 40.0, 16.0, true, INK, "left", &title);
    let lat_tag = format!("{:.1}°{}", lat.abs(), if lat < 0.0 { "S" } else { "N" });
    canvas.text(
        PAGE_W - 42.0,
        40.0,
        10.0,
        false,
        MUTED,
        "right",
        &format!("Latitude {}", lat_tag),
    );
    if !opts.message.is_empty() {
        canvas.text(42.0, 58.0, 10.0, true, ACCENT, "left", &opts.message);
    }
    let mut rows: Vec<(String, String, String, String, String)> = Vec::new();
    let sun = &sys.sun;
    rows.push((
        "Sun".to_string(),
        "G2V star".to_string(),
        format!("{}  {}", format_ra(sun.ra), format_dec(sun.dec)),
        format!("{:.2}", sun.mag),
        String::new(),
    ));
    let moon = &sys.moon;
    rows.push((
        "Moon".to_string(),
        moon.phase_name.clone().unwrap_or_default(),
        format!("{}  {}", format_ra(moon.ra), format_dec(moon.dec)),
        format!("{:.1}", moon.mag),
        moon.illumination
            .map(|i| format!("{:.0}% lit", i * 100.0))
            .unwrap_or_default(),
    ));
    for p in &sys.planets {
        let mut extra = String::new();
        if p.retrograde {
            extra.push_str("retrograde");
        }
        if let Some(ill) = p.illumination {
            if !extra.is_empty() {
                extra.push_str(", ");
            }
            extra.push_str(&format!("{:.0}% lit", ill * 100.0));
        }
        rows.push((
            p.name.clone(),
            p.common_name.clone(),
            format!("{}  {}", format_ra(p.ra), format_dec(p.dec)),
            format!("{:.1}", p.mag),
            extra,
        ));
    }
    for (label, node) in [
        ("Ascending lunar node", &sys.north_node),
        ("Descending lunar node", &sys.south_node),
    ] {
        rows.push((
            label.to_string(),
            "Lunar node".to_string(),
            format!("{}  {}", format_ra(node.ra), format_dec(node.dec)),
            String::new(),
            String::new(),
        ));
    }
    let x0 = 60.0;
    let mut y = 96.0;
    canvas.text(x0, y, 9.0, true, MUTED, "left", "BODY");
    canvas.text(x0 + 170.0, y, 9.0, true, MUTED, "left", "TYPE / PHASE");
    canvas.text(x0 + 340.0, y, 9.0, true, MUTED, "left", "RA / DEC");
    canvas.text(x0 + 530.0, y, 9.0, true, MUTED, "left", "MAG");
    canvas.text(x0 + 610.0, y, 9.0, true, MUTED, "left", "NOTES");
    canvas.stroke_rgb(gray(0.7));
    canvas.line_width(0.6);
    canvas.line(x0, y + 5.0, PAGE_W - 60.0, y + 5.0);
    canvas.stroke();
    y += 23.0;
    for (i, (name, kind, radec, mag, extra)) in rows.iter().enumerate() {
        if i % 2 == 0 {
            canvas.fill_rgb(gray(0.96));
            canvas.rect_path(x0 - 6.0, y - 12.0, PAGE_W - 108.0, 21.0);
            canvas.fill();
        }
        canvas.text(x0, y, 10.5, true, INK, "left", name);
        canvas.text(x0 + 170.0, y, 9.5, false, gray(0.25), "left", kind);
        canvas.text(x0 + 340.0, y, 9.5, false, INK, "left", radec);
        canvas.text(x0 + 530.0, y, 9.5, false, INK, "left", mag);
        canvas.text(x0 + 610.0, y, 9.5, false, MUTED, "left", extra);
        y += 23.0;
    }
    if y < PAGE_H - 80.0 && !opts.message.is_empty() {
        canvas.text(
            PAGE_W * 0.5,
            PAGE_H - 62.0,
            12.0,
            true,
            INK,
            "center",
            &opts.message,
        );
    }
    canvas.text(
        PAGE_W - 42.0,
        PAGE_H - 18.0,
        8.0,
        false,
        MUTED,
        "right",
        &format!("Page {} of {}", page, total),
    );
    canvas.text(
        42.0,
        PAGE_H - 18.0,
        8.0,
        false,
        MUTED,
        "left",
        &config.footer_prefix,
    );
    canvas.finish_page()
}

/// Generate the complete planisphere PDF.
pub fn generate_pdf(data: &SkyData, config: &PlanisphereConfig, opts: &PdfOptions) -> Vec<u8> {
    let lat = opts.latitude.clamp(-90.0, 90.0);
    let lat_tag = format!("{:.1}°{}", lat.abs(), if lat < 0.0 { "S" } else { "N" });
    let month_idx = (opts.month.clamp(1, 12) - 1) as usize;
    let total = if opts.include_day { 6 } else { 4 };
    let mut doc = PdfDoc::new();

    // Page 1: Monthly rotating disk
    let month_title = format!(
        "Monthly sky disk \u{2014} {} {}",
        MONTHS_FULL[month_idx], opts.year
    );
    let month_geom = disk_geometry(PAGE_W, PAGE_H, lat, 68.0);
    // Position the Sun/planets at the 15th of the month at 21:00 local time.
    let mid_ms = super_days_unix(opts.year, opts.month, 15, 21.0);
    let _ = rotation_for_timestamp(mid_ms, &month_geom, None);
    let monthly_opts = DiskPageOptions {
        title: &month_title,
        subtitle: &format!("Latitude {}", lat_tag),
        total_pages: total,
        month_highlight: Some((opts.year, opts.month)),
        show_planets_on_ms: Some(mid_ms),
        mag_limit: opts.mag_limit,
        footer_message: if opts.message.is_empty() {
            &config.pdf_dialog.note
        } else {
            &opts.message
        },
        stories: false,
    };
    let p1 = draw_sky_wheel_page(data, &monthly_opts, lat, 1);
    doc.pages.push(PdfPage { content: String::new() });
    // pages store raw content; write into doc via helper
    doc.pages.pop();
    push_raw_page(&mut doc, p1);

    // Page 2: Timeless disk
    let timeless_opts = DiskPageOptions {
        title: "Timeless sky disk \u{2014} stars, constellations & deep sky",
        subtitle: &format!("Latitude {} \u{2022} Magnitude limit {:.1}", lat_tag, opts.mag_limit),
        total_pages: total,
        month_highlight: None,
        show_planets_on_ms: None,
        mag_limit: opts.mag_limit,
        footer_message: if opts.message.is_empty() {
            &config.pdf_dialog.note
        } else {
            &opts.message
        },
        stories: false,
    };
    let p2 = draw_sky_wheel_page(data, &timeless_opts, lat, 2);
    push_raw_page(&mut doc, p2);

    // Page 3: Stories disk
    let stories_opts = DiskPageOptions {
        title: "Stories disk \u{2014} constellations, myths & history",
        subtitle: &format!("Latitude {}", lat_tag),
        total_pages: total,
        month_highlight: None,
        show_planets_on_ms: None,
        mag_limit: opts.mag_limit,
        footer_message: if opts.message.is_empty() {
            "Myth connections (teal) and historical splits or shared stars (orange)."
        } else {
            &opts.message
        },
        stories: true,
    };
    let p3 = draw_sky_wheel_page(data, &stories_opts, lat, 3);
    push_raw_page(&mut doc, p3);

    let mut next_page = 4;
    if opts.include_day {
        let p_day = draw_day_disk_page(data, config, opts, next_page, total, lat);
        push_raw_page(&mut doc, p_day);
        next_page += 1;
        let sys = compute_solar_system(opts.day_unix_ms, Some((lat, 0.0)));
        let p_card = draw_sky_card_page(config, opts, &sys, next_page, total, lat);
        push_raw_page(&mut doc, p_card);
        next_page += 1;
    }
    let _ = next_page;
    let frame_page = draw_frame_page(config, opts, total, total, lat);
    push_raw_page(&mut doc, frame_page);

    // Rebuild doc with raw contents: convert PdfPage content directly
    let final_doc = rebuild_with_contents(doc);
    final_doc.finish()
}

fn push_raw_page(doc: &mut PdfDoc, bytes: Vec<u8>) {
    let content = String::from_utf8(bytes).unwrap_or_default();
    doc.pages.push(PdfPage { content });
}

fn rebuild_with_contents(doc: PdfDoc) -> PdfDoc {
    doc
}

fn super_days_unix(year: i64, month: u32, day: u32, hour: f64) -> f64 {
    let days = mathnx_math::astronomy::days_from_civil(year, month, day);
    days as f64 * 86_400_000.0 + hour * 3_600_000.0
}

/// Suggested filename matching the original app's naming convention.
pub fn pdf_filename(opts: &PdfOptions) -> String {
    let lat = opts.latitude.clamp(-90.0, 90.0);
    let hemi = if lat < 0.0 { "S" } else { "N" };
    let lat_tag = format!("{:.1}{}", lat.abs(), hemi);
    if opts.include_day {
        let label = opts.day_date_label.replace(['/', ' '], "-");
        format!("planisphere-{}-{}.pdf", lat_tag, label)
    } else {
        format!(
            "planisphere-{}-{:04}-{:02}.pdf",
            lat_tag, opts.year, opts.month
        )
    }
}

/// Unused helper retained for PDF text layout parity.
#[allow(dead_code)]
fn _format_ra_dec(sys: &SolarSystem) -> String {
    format!(
        "{} {}",
        format_ra(sys.sun.ra),
        format_dec(sys.sun.dec)
    )
}
