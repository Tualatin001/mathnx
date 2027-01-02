//! Planisphere — native EGUI port of the interactive rotating sky chart:
//! 9,529 stars, constellation figures & labels, Milky Way, Messier + Finest NGC
//! deep-sky objects, Sun/Moon/planets/Pluto/lunar nodes, horizon window, hours
//! & months rings, night-vision red mode, stories view and pure-Rust PDF export.
#![allow(dead_code)]
#[path = "planisphere_data.rs"]
mod planisphere_data;
#[path = "planisphere_pdf.rs"]
mod planisphere_pdf;

use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use mathnx_math::astronomy::{
    approx_sun_ra_hours, compute_horizon_window, compute_solar_system, create_disk_geometry,
    format_dec, format_ra, hour_to_ring_angle, is_point_on_months_ring, project_to_disk,
    unix_ms_from_utc, DiskGeom, HorizonWindow, DEG_TO_RAD, RAD_TO_DEG, RAD_TO_RA, RA_TO_RAD,
};
use mathnx_math::config;
use planisphere_data as pdata;
use planisphere_data::SkyData;
use planisphere_pdf::{generate_pdf, pdf_filename, PdfOptions};
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

const SOLAR_TO_SIDEREAL: f64 = 365.2422 / 366.2422;
const MONTHS_SHORT: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

fn hex(s: &str) -> Color32 {
    let h = s.trim().trim_start_matches('#');
    if h.len() >= 6 {
        if let Ok(v) = u32::from_str_radix(&h[..6], 16) {
            return Color32::from_rgb(((v >> 16) & 255) as u8, ((v >> 8) & 255) as u8, (v & 255) as u8);
        }
    }
    ui::TEXT
}
fn hx(hexstr: &str, a: f32) -> Color32 {
    let c = hex(hexstr);
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}
fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

#[derive(Clone)]
struct Theme {
    canvas_bg: Color32,
    disk_fill: Color32,
    disk_rim: Color32,
    hours_ring_fill: Color32,
    months_ring_fill: Color32,
    months_hover_fill: Color32,
    months_hover_rim: Color32,
    ring_tick_major: Color32,
    ring_tick_minor: Color32,
    ring_label: Color32,
    ring_label_muted: Color32,
    today_tick: Color32,
    horizon_mask_fill: Color32,
    horizon_stroke: Color32,
    cardinal_label: Color32,
    zenith_mark: Color32,
    milky_way: [Color32; 5],
    grid_line: Color32,
    equator_line: Color32,
    ecliptic_line: Color32,
    constellation_line: Color32,
    constellation_label: Color32,
    star_color: Color32,
    star_halo: Color32,
    star_label: Color32,
    dso_label: Color32,
    hover_stroke: Color32,
    story_myth: Color32,
    story_history: Color32,
    world_map_bg: Color32,
    world_map_border: Color32,
    world_map_graticule: Color32,
    world_map_equator: Color32,
    world_map_land: Color32,
    world_map_lat_line: Color32,
    red_mode: bool,
}

fn dark_theme() -> Theme {
    Theme {
        canvas_bg: hex("#090b10"),
        disk_fill: hex("#0d121b"),
        disk_rim: hex("#39465c"),
        hours_ring_fill: hex("#111722"),
        months_ring_fill: hex("#151d2b"),
        months_hover_fill: hex("#1a2436"),
        months_hover_rim: hex("#6ea8e0"),
        ring_tick_major: rgba(210, 224, 242, 166),
        ring_tick_minor: rgba(155, 175, 202, 77),
        ring_label: rgba(218, 228, 242, 209),
        ring_label_muted: rgba(155, 175, 202, 158),
        today_tick: hex("#e07b53"),
        horizon_mask_fill: rgba(9, 12, 18, 209),
        horizon_stroke: rgba(182, 204, 232, 184),
        cardinal_label: rgba(224, 234, 248, 224),
        zenith_mark: rgba(182, 204, 232, 140),
        milky_way: [
            rgba(116, 148, 196, 26),
            rgba(130, 162, 210, 26),
            rgba(148, 178, 224, 26),
            rgba(168, 196, 238, 26),
            rgba(192, 214, 248, 28),
        ],
        grid_line: rgba(130, 155, 190, 36),
        equator_line: rgba(214, 134, 86, 87),
        ecliptic_line: rgba(116, 158, 224, 97),
        constellation_line: rgba(130, 165, 205, 107),
        constellation_label: rgba(145, 172, 204, 122),
        star_color: hex("#eef3fa"),
        star_halo: rgba(215, 232, 255, 56),
        star_label: rgba(225, 235, 248, 184),
        dso_label: rgba(210, 224, 240, 199),
        hover_stroke: hex("#f0a850"),
        story_myth: hex("#63c4bd"),
        story_history: hex("#e0a04c"),
        world_map_bg: hex("#0b0f17"),
        world_map_border: rgba(155, 175, 202, 61),
        world_map_graticule: rgba(155, 175, 202, 31),
        world_map_equator: rgba(155, 175, 202, 71),
        world_map_land: rgba(176, 196, 224, 87),
        world_map_lat_line: hex("#e07b53"),
        red_mode: false,
    }
}
fn red_theme() -> Theme {
    let mut t = dark_theme();
    t.canvas_bg = hex("#050101");
    t.disk_fill = hex("#0a0202");
    t.disk_rim = hex("#5c1b15");
    t.hours_ring_fill = hex("#0e0303");
    t.months_ring_fill = hex("#130404");
    t.months_hover_fill = hex("#1b0606");
    t.months_hover_rim = hex("#d94130");
    t.ring_tick_major = rgba(215, 65, 52, 184);
    t.ring_tick_minor = rgba(165, 42, 34, 92);
    t.ring_label = rgba(218, 68, 54, 224);
    t.ring_label_muted = rgba(165, 46, 36, 173);
    t.today_tick = hex("#ff4d36");
    t.horizon_mask_fill = rgba(5, 1, 1, 219);
    t.horizon_stroke = rgba(205, 56, 44, 194);
    t.cardinal_label = rgba(225, 74, 58, 235);
    t.zenith_mark = rgba(195, 52, 40, 148);
    t.milky_way = [
        rgba(115, 22, 18, 36),
        rgba(130, 26, 20, 36),
        rgba(148, 30, 22, 36),
        rgba(166, 36, 26, 36),
        rgba(186, 42, 30, 38),
    ];
    t.grid_line = rgba(145, 32, 24, 51);
    t.equator_line = rgba(205, 58, 38, 97);
    t.ecliptic_line = rgba(175, 45, 34, 107);
    t.constellation_line = rgba(168, 42, 32, 122);
    t.constellation_label = rgba(168, 46, 36, 143);
    t.star_color = hex("#ff5540");
    t.star_halo = rgba(255, 80, 60, 56);
    t.star_label = rgba(230, 70, 55, 199);
    t.dso_label = rgba(220, 66, 50, 204);
    t.hover_stroke = hex("#ff6b55");
    t.story_myth = hex("#e25a49");
    t.story_history = hex("#b84437");
    t.world_map_bg = hex("#0a0202");
    t.world_map_border = rgba(180, 55, 44, 89);
    t.world_map_graticule = rgba(180, 55, 44, 41);
    t.world_map_equator = rgba(200, 65, 50, 89);
    t.world_map_land = rgba(190, 60, 48, 89);
    t.world_map_lat_line = hex("#ff5a45");
    t.red_mode = true;
    t
}

#[derive(Clone)]
struct HoverInfo {
    kind_label: String,
    title: String,
    badge: String,
    subtitle: String,
    lines: Vec<(String, String)>,
    extra_title: Option<String>,
    extra_lines: Vec<String>,
    x: f64,
    y: f64,
    reticle: f64,
}

#[derive(Clone, Copy)]
enum Drag {
    None,
    Pan { last: Pos2 },
    Rotate { prev_angle: f64 },
}

fn parse_date(s: &str) -> Option<(i64, u32, u32)> {
    let mut parts = s.trim().split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || !(1800..=2050).contains(&y) {
        return None;
    }
    Some((y, m, d))
}
fn parse_time(s: &str) -> Option<(u32, u32)> {
    let mut parts = s.trim().split(':');
    let h: u32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    if h > 23 || m > 59 {
        return None;
    }
    Some((h, m))
}
fn fmt_lat(lat: f64) -> String {
    let v = (lat * 10.0).round() / 10.0;
    format!("{:.1}", if v == 0.0 { 0.0 } else { v })
}
fn star_radius(vis_m: f64, zoom: f64) -> f64 {
    let m = vis_m.clamp(-1.5, 9.0);
    let base = (0.30 + 3.0 * 0.60f64.powf(m)).min(4.5);
    let zoom_scale = 1.0 + zoom.max(1.0).log2() * 0.22;
    (base * zoom_scale) / zoom
}
fn star_alpha(vis_m: f64) -> f64 {
    if vis_m <= 3.0 {
        return 1.0;
    }
    let t = ((vis_m - 3.0) / 5.0).clamp(0.0, 1.0);
    1.0 - 0.62 * t.powf(0.85)
}
fn constellation_centroids(data: &SkyData) -> Vec<(String, f64, f64)> {
    let mut map: HashMap<String, (f64, f64, f64)> = HashMap::new();
    for seg in &data.segments {
        let e = map.entry(seg.id.clone()).or_insert((0.0, 0.0, 0.0));
        for (ra, dec) in [(seg.ra0, seg.dec0), (seg.ra1, seg.dec1)] {
            let ra_r = ra * RA_TO_RAD;
            let dec_r = dec * DEG_TO_RAD;
            e.0 += dec_r.cos() * ra_r.cos();
            e.1 += dec_r.cos() * ra_r.sin();
            e.2 += dec_r.sin();
        }
    }
    let mut out = Vec::new();
    for meta in &data.constellations {
        if let Some((sx, sy, sz)) = map.get(&meta.id) {
            let len = (sx * sx + sy * sy + sz * sz).sqrt();
            if len > 1e-6 {
                let dec = (sz / len).clamp(-1.0, 1.0).asin() / DEG_TO_RAD;
                let ra = (sy.atan2(*sx) * RAD_TO_RA).rem_euclid(24.0);
                out.push((meta.name.clone(), ra, dec));
            }
        }
    }
    out
}

/// Ear-clipping triangulation for simple polygons.
fn ear_clip(points: &[(f64, f64)]) -> Vec<[usize; 3]> {
    let n = points.len();
    let mut out = Vec::new();
    if n < 3 {
        return out;
    }
    let mut area = 0.0;
    for i in 0..n {
        let j = (i + 1) % n;
        area += points[i].0 * points[j].1 - points[j].0 * points[i].1;
    }
    let ccw = area > 0.0;
    let mut idx: Vec<usize> = (0..n).collect();
    let cross = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let point_in_tri = |p: (f64, f64), a: (f64, f64), b: (f64, f64), c: (f64, f64)| -> bool {
        let d1 = cross(a, b, p);
        let d2 = cross(b, c, p);
        let d3 = cross(c, a, p);
        let neg = d1 < -1e-12 || d2 < -1e-12 || d3 < -1e-12;
        let pos = d1 > 1e-12 || d2 > 1e-12 || d3 > 1e-12;
        !(neg && pos)
    };
    let mut guard = 0usize;
    while idx.len() > 3 && guard < n * n + 16 {
        guard += 1;
        let mut clipped = false;
        let m = idx.len();
        for i in 0..m {
            let ia = idx[(i + m - 1) % m];
            let ib = idx[i];
            let ic = idx[(i + 1) % m];
            let (a, b, c) = (points[ia], points[ib], points[ic]);
            let cr = cross(a, b, c);
            let convex = if ccw { cr > 1e-12 } else { cr < -1e-12 };
            if !convex {
                continue;
            }
            let mut contains = false;
            for &j in &idx {
                if j == ia || j == ib || j == ic {
                    continue;
                }
                let p = points[j];
                if (p.0 - a.0).abs() < 1e-12 && (p.1 - a.1).abs() < 1e-12 {
                    continue;
                }
                if point_in_tri(p, a, b, c) {
                    contains = true;
                    break;
                }
            }
            if contains {
                continue;
            }
            out.push([ia, ib, ic]);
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
    } else if idx.len() > 3 {
        for i in 1..idx.len() - 1 {
            out.push([idx[0], idx[i], idx[i + 1]]);
        }
    }
    out
}

pub struct PlanisphereApp {
    data: Arc<SkyData>,
    centroids: Vec<(String, f64, f64)>,
    story_index: HashMap<String, usize>,
    lat: f64,
    lon: Option<f64>,
    mag_limit: f64,
    night_red: bool,
    selected_ms: f64,
    playing: bool,
    last_tick: f64,
    rotation: f64,
    geom: DiskGeom,
    geom_size: (f32, f32),
    horizon: Option<HorizonWindow>,
    milky_tris: Vec<Vec<[(f64, f64); 3]>>,
    world_land_tris: Vec<[(f64, f64); 3]>,
    camera_ox: f64,
    camera_oy: f64,
    zoom: f64,
    view_stories: bool,
    drag: Drag,
    hovered_ring: bool,
    hover: Option<HoverInfo>,
    hover_story_id: Option<String>,
    date_text: String,
    time_text: String,
    lat_text: String,
    use_lon: bool,
    lon_text: String,
    lon_deg: f64,
    pdf_open: bool,
    pdf_year: i64,
    pdf_month: u32,
    pdf_include_day: bool,
    pdf_lat_text: String,
    pdf_date_text: String,
    pdf_time_text: String,
    pdf_message: String,
    pdf_status: String,
}

impl PlanisphereApp {
    pub fn new() -> Self {
        let cfg = config::planisphere();
        let data = Arc::new(pdata::load_sky_data().unwrap_or_default());
        let centroids = constellation_centroids(&data);
        let mut story_index = HashMap::new();
        for (i, n) in data.history_nodes.iter().enumerate() {
            story_index.insert(n.id.clone(), i);
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as f64)
            .unwrap_or(0.0);
        let geom = create_disk_geometry(900.0, 640.0, cfg.default_latitude, 20.0);
        let (year, month, day, hour, minute, _, _) = pdata::utc_date_parts(now);
        let mut world_land_tris = Vec::new();
        for poly in &data.world_land {
            for ring in poly {
                if ring.len() < 3 {
                    continue;
                }
                let step = (ring.len() / 180).max(1);
                let pts: Vec<(f64, f64)> = ring.iter().step_by(step).map(|&(lon, lat)| (lon, -lat)).collect();
                for t in ear_clip(&pts) {
                    world_land_tris.push([pts[t[0]], pts[t[1]], pts[t[2]]]);
                }
            }
        }
        let mut s = Self {
            data,
            centroids,
            story_index,
            lat: cfg.default_latitude,
            lon: None,
            mag_limit: cfg.default_magnitude_limit.clamp(3.5, 8.0),
            night_red: false,
            selected_ms: now,
            playing: false,
            last_tick: 0.0,
            rotation: 0.0,
            geom,
            geom_size: (0.0, 0.0),
            horizon: None,
            milky_tris: Vec::new(),
            world_land_tris,
            camera_ox: 0.0,
            camera_oy: 0.0,
            zoom: 1.0,
            view_stories: false,
            drag: Drag::None,
            hovered_ring: false,
            hover: None,
            hover_story_id: None,
            date_text: format!("{:04}-{:02}-{:02}", year, month, day),
            time_text: format!("{:02}:{:02}", hour, minute),
            lat_text: fmt_lat(cfg.default_latitude),
            use_lon: false,
            lon_text: format!("{:.1}", cfg.default_longitude),
            lon_deg: cfg.default_longitude,
            pdf_open: false,
            pdf_year: year,
            pdf_month: month,
            pdf_include_day: false,
            pdf_lat_text: fmt_lat(cfg.default_latitude),
            pdf_date_text: format!("{:04}-{:02}-{:02}", year, month, day),
            pdf_time_text: format!("{:02}:{:02}", hour, minute),
            pdf_message: String::new(),
            pdf_status: String::new(),
        };
        s.rebuild_caches(900.0, 640.0);
        let (rot, _) = pdata::rotation_for_timestamp(now, &s.geom, None);
        s.rotation = rot;
        s.last_tick = now / 1000.0;
        s
    }
    fn theme(&self) -> Theme {
        if self.night_red { red_theme() } else { dark_theme() }
    }
    fn rebuild_caches(&mut self, w: f32, h: f32) {
        self.geom = create_disk_geometry(w.max(120.0) as f64, h.max(120.0) as f64, self.lat, 22.0);
        self.geom_size = (w, h);
        self.horizon = Some(compute_horizon_window(&self.geom, 240));
        self.milky_tris.clear();
        let geom = self.geom;
        for layer in &self.data.milkyway {
            let mut tris = Vec::new();
            for ring in layer {
                if ring.len() < 3 {
                    continue;
                }
                let step = (ring.len() / 160).max(1);
                let mut pts: Vec<(f64, f64)> = Vec::new();
                for &(ra, dec) in ring.iter().step_by(step) {
                    let (x, y, _) = mathnx_math::astronomy::project_to_disk_unclipped(ra, dec, &geom, 0.0);
                    let dx = x - geom.cx;
                    let dy = y - geom.cy;
                    if dx * dx + dy * dy <= geom.radius * geom.radius * 1.04 {
                        pts.push((x, y));
                    }
                }
                if pts.len() < 3 {
                    continue;
                }
                for t in ear_clip(&pts) {
                    tris.push([pts[t[0]], pts[t[1]], pts[t[2]]]);
                }
            }
            self.milky_tris.push(tris);
        }
    }
    fn ensure_geom(&mut self, w: f32, h: f32) {
        if (w - self.geom_size.0).abs() > 1.0 || (h - self.geom_size.1).abs() > 1.0 {
            self.rebuild_caches(w, h);
            let (rot, _) = pdata::rotation_for_timestamp(self.selected_ms, &self.geom, self.lon);
            self.rotation = rot;
        }
    }
    fn sync_time_texts(&mut self) {
        let p = pdata::utc_date_parts(self.selected_ms);
        self.date_text = format!("{:04}-{:02}-{:02}", p.0, p.1, p.2);
        self.time_text = format!("{:02}:{:02}", p.3, p.4);
    }
    fn set_time_ms(&mut self, ms: f64) {
        let min = unix_ms_from_utc(1800, 1, 1, 0.0);
        let max = unix_ms_from_utc(2050, 12, 31, 23.99);
        self.selected_ms = ms.clamp(min, max);
        let (rot, _) = pdata::rotation_for_timestamp(self.selected_ms, &self.geom, self.lon);
        self.rotation = rot;
        self.sync_time_texts();
        self.hover = None;
        self.hover_story_id = None;
    }
    fn recompute_rotation(&mut self) {
        let (rot, _) = pdata::rotation_for_timestamp(self.selected_ms, &self.geom, self.lon);
        self.rotation = rot;
    }
    fn set_latitude(&mut self, lat: f64) {
        let lat = lat.clamp(-90.0, 90.0);
        if (lat - self.lat).abs() < 1e-9 {
            return;
        }
        self.lat = lat;
        self.lat_text = fmt_lat(lat);
        self.rebuild_caches(self.geom_size.0.max(200.0), self.geom_size.1.max(200.0));
        self.recompute_rotation();
        self.hover = None;
        self.hover_story_id = None;
    }
    fn set_lon(&mut self, lon: Option<f64>) {
        self.lon = lon;
        self.recompute_rotation();
        self.hover = None;
    }
    fn reset_view(&mut self) {
        self.camera_ox = 0.0;
        self.camera_oy = 0.0;
        self.zoom = 1.0;
    }
    fn to_screen(&self, rect: Rect, x: f64, y: f64) -> Pos2 {
        Pos2::new(
            rect.left() + (x * self.zoom + self.camera_ox) as f32,
            rect.top() + (y * self.zoom + self.camera_oy) as f32,
        )
    }
    fn to_world(&self, rect: Rect, pos: Pos2) -> (f64, f64) {
        let lx = (pos.x - rect.left()) as f64;
        let ly = (pos.y - rect.top()) as f64;
        ((lx - self.camera_ox) / self.zoom, (ly - self.camera_oy) / self.zoom)
    }

    fn pick_story(&self, wx: f64, wy: f64) -> Option<HoverInfo> {
        let cfg = config::planisphere();
        let labels = &cfg.inspector;
        let inv_zoom = 1.0 / self.zoom;
        let geom = self.geom;
        let mut best: Option<(usize, f64)> = None;
        for (i, node) in self.data.history_nodes.iter().enumerate() {
            if node.dec < geom.min_dec_deg || node.dec > geom.max_dec_deg {
                continue;
            }
            if let Some((x, y)) = project_to_disk(node.ra, node.dec, &geom, self.rotation) {
                let dx = x - geom.cx;
                let dy = y - geom.cy;
                if dx * dx + dy * dy > (geom.radius * 0.94) * (geom.radius * 0.94) {
                    continue;
                }
                let r = (4.5 + (node.degree as f64).sqrt() * 2.6) * inv_zoom.sqrt().max(0.75);
                let d = ((x - wx).powi(2) + (y - wy).powi(2)).sqrt();
                let hit = (r * 1.6).max(14.0 * inv_zoom);
                if d <= hit && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                    best = Some((i, d));
                }
            }
        }
        let (i, _) = best?;
        let node = &self.data.history_nodes[i];
        let mut rels = Vec::new();
        for rel in &self.data.relations {
            if rel.from != node.id && rel.to != node.id {
                continue;
            }
            let other = if rel.from == node.id { &rel.to } else { &rel.from };
            let other_name = self
                .data
                .history_nodes
                .iter()
                .find(|n| n.id == *other)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| other.clone());
            let from_name = if rel.from == node.id { node.name.clone() } else { other_name.clone() };
            let to_name = if rel.to == node.id { node.name.clone() } else { other_name.clone() };
            let arrow = if rel.directed { "->" } else { "<->" };
            rels.push(format!("{from_name} {arrow} {to_name}: {}", rel.text));
        }
        let (x, y) = project_to_disk(node.ra, node.dec, &geom, self.rotation)?;
        let r = (4.5 + (node.degree as f64).sqrt() * 2.6) * inv_zoom.sqrt().max(0.75);
        Some(HoverInfo {
            kind_label: labels.constellation.clone(),
            title: node.name.clone(),
            badge: node.year.clone(),
            subtitle: node.text.clone(),
            lines: vec![
                (labels.year.clone(), format!("{} ({})", node.year, node.era)),
                (labels.relations.clone(), format!("{}", rels.len())),
            ],
            extra_title: Some(labels.relations.clone()),
            extra_lines: rels,
            x,
            y,
            reticle: (r * 1.4).max(12.0 * inv_zoom),
        })
    }

    fn pick_sky(&self, wx: f64, wy: f64) -> Option<HoverInfo> {
        let cfg = config::planisphere();
        let labels = &cfg.inspector;
        let geom = self.geom;
        let dx = wx - geom.cx;
        let dy = wy - geom.cy;
        if dx * dx + dy * dy > geom.radius * geom.radius {
            return None;
        }
        let inv_zoom = 1.0 / self.zoom;
        let sys = compute_solar_system(self.selected_ms, Some((self.lat, self.lon.unwrap_or(0.0))));
        let mut best_dist = f64::INFINITY;
        let mut best_info: Option<HoverInfo> = None;
        let mut check_body = |ra: f64, dec: f64, radius_world: f64, kind_label: String, title: String, badge: String, subtitle: String, lines: Vec<(String, String)>| {
            if let Some((x, y)) = project_to_disk(ra, dec, &geom, self.rotation) {
                let d = ((x - wx).powi(2) + (y - wy).powi(2)).sqrt();
                let hit = (radius_world * 1.6).max(13.0 * inv_zoom);
                if d <= hit && d < best_dist {
                    best_dist = d;
                    best_info = Some(HoverInfo {
                        kind_label,
                        title,
                        badge,
                        subtitle,
                        lines,
                        extra_title: None,
                        extra_lines: Vec::new(),
                        x,
                        y,
                        reticle: (radius_world * 2.0).max(12.0 * inv_zoom),
                    });
                }
            }
        };
        let sun = &sys.sun;
        check_body(
            sun.ra,
            sun.dec,
            7.0,
            labels.sun.clone(),
            sun.name.clone(),
            "G2V".into(),
            sun.common_name.clone(),
            vec![
                (labels.magnitude.clone(), format!("{:.2}", sun.mag)),
                (labels.distance.clone(), format!("{:.4} AU", sun.distance_au)),
                (labels.ra_dec.clone(), format!("{} {}", format_ra(sun.ra), format_dec(sun.dec))),
            ],
        );
        let moon = &sys.moon;
        let mut moon_lines = vec![
            (labels.magnitude.clone(), format!("{:.1}", moon.mag)),
            (labels.distance.clone(), format!("{:.4} AU", moon.distance_au)),
            (labels.ra_dec.clone(), format!("{} {}", format_ra(moon.ra), format_dec(moon.dec))),
        ];
        if let Some(ill) = moon.illumination {
            moon_lines.push((labels.illumination.clone(), format!("{:.0}%", ill * 100.0)));
        }
        check_body(
            moon.ra,
            moon.dec,
            6.0,
            labels.moon.clone(),
            moon.name.clone(),
            moon.phase_name.clone().unwrap_or_default(),
            moon.common_name.clone(),
            moon_lines,
        );
        for p in &sys.planets {
            let mut lines = vec![
                (labels.magnitude.clone(), format!("{:.1}", p.mag)),
                (labels.distance.clone(), format!("{:.3} AU", p.distance_au)),
                (labels.ra_dec.clone(), format!("{} {}", format_ra(p.ra), format_dec(p.dec))),
            ];
            if let Some(ill) = p.illumination {
                lines.push((labels.illumination.clone(), format!("{:.0}%", ill * 100.0)));
            }
            if p.retrograde {
                lines.push((labels.retrograde.clone(), "yes".into()));
            }
            check_body(p.ra, p.dec, 5.0, labels.planet.clone(), p.name.clone(), p.kind.to_string(), p.common_name.clone(), lines);
        }
        check_body(
            sys.north_node.ra,
            sys.north_node.dec,
            4.5,
            labels.lunar_node.clone(),
            "Ascending node".into(),
            "node".into(),
            "Lunar ascending node".into(),
            vec![(labels.ra_dec.clone(), format!("{} {}", format_ra(sys.north_node.ra), format_dec(sys.north_node.dec)))],
        );
        check_body(
            sys.south_node.ra,
            sys.south_node.dec,
            4.5,
            labels.lunar_node.clone(),
            "Descending node".into(),
            "node".into(),
            "Lunar descending node".into(),
            vec![(labels.ra_dec.clone(), format!("{} {}", format_ra(sys.south_node.ra), format_dec(sys.south_node.dec)))],
        );
        if best_info.is_some() {
            return best_info;
        }
        for dso in &self.data.dsos {
            if let Some(mag) = dso.mag {
                if mag > self.mag_limit + 0.6 {
                    continue;
                }
            }
            if dso.dec < geom.min_dec_deg || dso.dec > geom.max_dec_deg {
                continue;
            }
            if let Some((x, y)) = project_to_disk(dso.ra, dso.dec, &geom, self.rotation) {
                let dx = x - geom.cx;
                let dy = y - geom.cy;
                if dx * dx + dy * dy > (geom.radius * 0.97) * (geom.radius * 0.97) {
                    continue;
                }
                let d = ((x - wx).powi(2) + (y - wy).powi(2)).sqrt();
                let hit = (11.0 * inv_zoom).max(6.0);
                if d <= hit && d < best_dist {
                    best_dist = d;
                    let title = if dso.common.is_empty() {
                        dso.id.clone()
                    } else {
                        format!("{} · {}", dso.id, dso.common)
                    };
                    let mut lines = vec![
                        (labels.magnitude.clone(), dso.mag.map(|m| format!("{:.1}", m)).unwrap_or_else(|| "-".into())),
                        (labels.ra_dec.clone(), format!("{} {}", format_ra(dso.ra), format_dec(dso.dec))),
                        ("Catalog".into(), dso.catalog.to_string()),
                        ("Constellation".into(), dso.constellation.clone()),
                    ];
                    if let Some(dist) = dso.dist_ly {
                        lines.push((labels.distance.clone(), format!("{:.0} ly", dist)));
                    }
                    if let Some(size) = dso.size_arcmin {
                        lines.push(("Size".into(), format!("{:.1}'", size)));
                    }
                    best_info = Some(HoverInfo {
                        kind_label: labels.deep_sky.clone(),
                        title,
                        badge: dso.type_key.to_string(),
                        subtitle: dso.raw_type.clone(),
                        lines,
                        extra_title: None,
                        extra_lines: Vec::new(),
                        x,
                        y,
                        reticle: (11.0 * inv_zoom).max(7.0),
                    });
                }
            }
        }
        if best_info.is_some() {
            return best_info;
        }
        let mut best_score = f64::INFINITY;
        let mut star_pick: Option<usize> = None;
        for (i, star) in self.data.stars.iter().enumerate() {
            if star.vis_m > self.mag_limit {
                continue;
            }
            if star.dec < geom.min_dec_deg || star.dec > geom.max_dec_deg {
                continue;
            }
            if let Some((x, y)) = project_to_disk(star.ra, star.dec, &geom, self.rotation) {
                let dx = x - geom.cx;
                let dy = y - geom.cy;
                if dx * dx + dy * dy > geom.radius * geom.radius {
                    continue;
                }
                let d = ((x - wx).powi(2) + (y - wy).powi(2)).sqrt();
                if d > 10.0 * inv_zoom.max(1.0) {
                    continue;
                }
                let rad = star_radius(star.vis_m, self.zoom);
                let hit = (rad * 2.2 + 5.0 * inv_zoom).max(7.0 * inv_zoom);
                if d <= hit {
                    let brightness_bonus = (3.0 - star.vis_m).max(0.0) * 0.8;
                    let score = d - brightness_bonus * inv_zoom;
                    if score < best_score {
                        best_score = score;
                        star_pick = Some(i);
                    }
                }
            }
        }
        if let Some(i) = star_pick {
            let star = &self.data.stars[i];
            if let Some((x, y)) = project_to_disk(star.ra, star.dec, &geom, self.rotation) {
                let mut lines = vec![
                    (labels.magnitude.clone(), format!("{:.2}", star.vis_m)),
                    (labels.ra_dec.clone(), format!("{} {}", format_ra(star.ra), format_dec(star.dec))),
                ];
                if let Some(d) = star.dist {
                    lines.push((labels.distance.clone(), format!("{:.0} ly", d)));
                }
                if !star.hd.is_empty() {
                    lines.push(("HD".into(), star.hd.clone()));
                }
                let title = if star.name.is_empty() { format!("HD {}", star.hd) } else { star.name.clone() };
                return Some(HoverInfo {
                    kind_label: labels.star.clone(),
                    title,
                    badge: format!("mag {:.2}", star.vis_m),
                    subtitle: String::new(),
                    lines,
                    extra_title: None,
                    extra_lines: Vec::new(),
                    x,
                    y,
                    reticle: (star_radius(star.vis_m, self.zoom) * 2.5).max(7.0 * inv_zoom),
                });
            }
        }
        best_info
    }

    fn update_hover(&mut self, wx: f64, wy: f64) {
        let info = if self.view_stories { self.pick_story(wx, wy) } else { self.pick_sky(wx, wy) };
        let new_id = if self.view_stories {
            let title = info.as_ref().map(|i| i.title.clone());
            title.and_then(|t| self.data.history_nodes.iter().find(|n| n.name == t).map(|n| n.id.clone()))
        } else {
            None
        };
        let changed = match (&self.hover, &info) {
            (None, None) => false,
            (Some(a), Some(b)) => a.title != b.title || a.badge != b.badge,
            _ => true,
        };
        if changed {
            self.hover_story_id = new_id;
            self.hover = info;
        }
    }

    fn draw_dso(p: &egui::Painter, type_key: &str, pos: Pos2, r: f32, color: Color32, zoom: f32) {
        let lw = (1.15 / zoom).max(0.6);
        match type_key {
            "Galaxy" => {
                let pts = |rx: f32, ry: f32| -> Vec<Pos2> {
                    (0..=24)
                        .map(|i| {
                            let a = i as f32 / 24.0 * std::f32::consts::TAU;
                            let (s, c) = (-0.45f32).sin_cos();
                            let x = rx * a.cos();
                            let y = ry * a.sin();
                            Pos2::new(pos.x + x * c - y * s, pos.y + x * s + y * c)
                        })
                        .collect()
                };
                p.add(Shape::closed_line(pts(r * 1.25, r * 0.62), Stroke::new(lw, color)));
                p.add(Shape::closed_line(pts(r * 0.55, r * 0.26), Stroke::new(lw, color)));
            }
            "Open Cluster" => {
                p.circle_stroke(pos, r * 0.75, Stroke::new(lw, color));
                for i in 0..5 {
                    let a = i as f32 / 5.0 * std::f32::consts::TAU + 0.3;
                    let q = Pos2::new(pos.x + r * 1.25 * a.cos(), pos.y + r * 1.25 * a.sin());
                    p.circle_filled(q, r * 0.18, color);
                }
            }
            "Globular Cluster" => {
                p.circle_stroke(pos, r * 0.8, Stroke::new(lw, color));
                p.line_segment([Pos2::new(pos.x - r, pos.y), Pos2::new(pos.x + r, pos.y)], Stroke::new(lw, color));
                p.line_segment([Pos2::new(pos.x, pos.y - r), Pos2::new(pos.x, pos.y + r)], Stroke::new(lw, color));
            }
            "Nebula" | "Supernova Remnant" => {
                let pts = vec![Pos2::new(pos.x, pos.y - r), Pos2::new(pos.x + r, pos.y), Pos2::new(pos.x, pos.y + r), Pos2::new(pos.x - r, pos.y)];
                p.add(Shape::closed_line(pts, Stroke::new(lw, color)));
            }
            "Planetary Nebula" => {
                p.circle_stroke(pos, r * 0.65, Stroke::new(lw, color));
                p.line_segment([Pos2::new(pos.x - r * 0.45, pos.y - r), Pos2::new(pos.x + r * 0.45, pos.y - r)], Stroke::new(lw, color));
                p.line_segment([Pos2::new(pos.x - r * 0.45, pos.y + r), Pos2::new(pos.x + r * 0.45, pos.y + r)], Stroke::new(lw, color));
            }
            _ => {
                p.rect_stroke(Rect::from_center_size(pos, Vec2::splat(r * 1.5)), 0.0, Stroke::new(lw, color), egui::StrokeKind::Middle);
            }
        }
    }

    fn draw_world_map(&mut self, ui: &mut egui::Ui) {
        let cfg = config::planisphere();
        let theme = self.theme();
        let w = ui.available_width().max(120.0).min(320.0);
        let (resp, p) = ui.allocate_painter(Vec2::new(w, 128.0), Sense::click_and_drag());
        let rect = resp.rect;
        p.rect_filled(rect, 6.0, theme.world_map_bg);
        let px = |lon: f64| rect.left() + ((lon + 180.0) / 360.0 * rect.width() as f64) as f32;
        let py = |lat: f64| rect.top() + ((90.0 - lat) / 180.0 * rect.height() as f64) as f32;
        for lon in (-150..=150).step_by(30) {
            p.line_segment(
                [Pos2::new(px(lon as f64), rect.top()), Pos2::new(px(lon as f64), rect.bottom())],
                Stroke::new(1.0, theme.world_map_graticule),
            );
        }
        for lat in [-60.0, -30.0, 30.0, 60.0] {
            p.line_segment(
                [Pos2::new(rect.left(), py(lat)), Pos2::new(rect.right(), py(lat))],
                Stroke::new(1.0, theme.world_map_graticule),
            );
        }
        p.line_segment(
            [Pos2::new(rect.left(), py(0.0)), Pos2::new(rect.right(), py(0.0))],
            Stroke::new(1.0, theme.world_map_equator),
        );
        for tri in &self.world_land_tris {
            let pts: Vec<Pos2> = tri.iter().map(|&(lon, neg_lat)| Pos2::new(px(lon), py(-neg_lat))).collect();
            p.add(Shape::convex_polygon(pts, theme.world_map_land, Stroke::NONE));
        }
        let y_line = py(self.lat);
        p.line_segment([Pos2::new(rect.left(), y_line), Pos2::new(rect.right(), y_line)], Stroke::new(1.6, theme.world_map_lat_line));
        p.circle_filled(Pos2::new(rect.center().x, y_line), 3.2, theme.world_map_lat_line);
        p.rect_stroke(rect, 6.0, Stroke::new(1.0, theme.world_map_border), egui::StrokeKind::Inside);
        if let Some(pos) = resp.interact_pointer_pos() {
            if resp.clicked() || resp.dragged() {
                let u = ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0) as f64;
                self.set_latitude(90.0 - u * 180.0);
                if self.use_lon {
                    let v = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                    self.lon_deg = v * 360.0 - 180.0;
                    self.lon_text = format!("{:.1}", self.lon_deg);
                    self.set_lon(Some(self.lon_deg));
                }
            }
        }
        ui.label(
            egui::RichText::new(format!(
                "{}: click / drag the map to set latitude{}",
                cfg.latitude_label,
                if self.use_lon { " and longitude" } else { "" }
            ))
            .size(9.2)
            .color(ui::MUTED),
        );
    }

    fn draw_rings(&self, p: &egui::Painter, rect: Rect, theme: &Theme) {
        let geom = self.geom;
        let zoom = self.zoom as f32;
        let inv = 1.0 / self.zoom;
        let center = self.to_screen(rect, geom.cx, geom.cy);
        let r_disk = (geom.radius * self.zoom) as f32;
        let r_hours_out = (geom.hours_outer_radius * self.zoom) as f32;
        let r_months_out = (geom.months_outer_radius * self.zoom) as f32;
        p.circle_filled(center, r_months_out, if self.hovered_ring { theme.months_hover_fill } else { theme.months_ring_fill });
        p.circle_filled(center, r_hours_out, theme.hours_ring_fill);
        p.circle_filled(center, r_disk, theme.disk_fill);
        let parts = pdata::utc_date_parts(self.selected_ms);
        let year = parts.0;
        let r_in = geom.months_inner_radius;
        let r_out = geom.months_outer_radius;
        let band = r_out - r_in;
        for m in 1..=12u32 {
            let a_start = pdata::date_ring_angle(year, m as i64, 1, 0.0, &geom, self.rotation);
            let (ny, nm) = if m == 12 { (year + 1, 1) } else { (year, m + 1) };
            let a_end = pdata::date_ring_angle(ny, nm as i64, 1, 0.0, &geom, self.rotation);
            let mut span = a_end - a_start;
            while span > PI {
                span -= TAU;
            }
            while span < -PI {
                span += TAU;
            }
            let b0 = (geom.cx + r_in * a_start.cos(), geom.cy + r_in * a_start.sin());
            let b1 = (geom.cx + r_out * a_start.cos(), geom.cy + r_out * a_start.sin());
            p.line_segment(
                [self.to_screen(rect, b0.0, b0.1), self.to_screen(rect, b1.0, b1.1)],
                Stroke::new(1.0 * inv as f32, theme.ring_tick_major),
            );
            let ndays = pdata::days_in_month(year, m);
            for day in 1..ndays {
                let a = a_start + (day as f64 / ndays as f64) * span;
                let r_tick = if (day + 1) % 5 == 0 { r_in + band * 0.36 } else { r_in + band * 0.22 };
                let t0 = (geom.cx + r_in * a.cos(), geom.cy + r_in * a.sin());
                let t1 = (geom.cx + r_tick * a.cos(), geom.cy + r_tick * a.sin());
                p.line_segment(
                    [self.to_screen(rect, t0.0, t0.1), self.to_screen(rect, t1.0, t1.1)],
                    Stroke::new(0.75 * inv as f32, theme.ring_tick_minor),
                );
            }
            for day_marker in [10u32, 20] {
                let a = a_start + ((day_marker - 1) as f64 / ndays as f64) * span;
                let pt = self.to_screen(rect, geom.cx + (r_in + band * 0.5) * a.cos(), geom.cy + (r_in + band * 0.5) * a.sin());
                p.text(
                    pt,
                    Align2::CENTER_CENTER,
                    day_marker.to_string(),
                    FontId::monospace((band * 0.26).clamp(6.5, 8.0) as f32 * inv as f32),
                    theme.ring_label_muted,
                );
            }
            let a_mid = a_start + span * 0.5;
            let pt = self.to_screen(rect, geom.cx + (r_in + band * 0.75) * a_mid.cos(), geom.cy + (r_in + band * 0.75) * a_mid.sin());
            p.text(
                pt,
                Align2::CENTER_CENTER,
                MONTHS_SHORT[(m - 1) as usize],
                FontId::proportional((band * 0.36).clamp(8.0, 11.0) as f32 * inv as f32),
                theme.ring_label,
            );
        }
        let a_sel = pdata::date_ring_angle(parts.0, parts.1 as i64, parts.2 as i64, parts.3 as f64 + parts.4 as f64 / 60.0, &geom, self.rotation);
        let s0 = (geom.cx + r_in * a_sel.cos(), geom.cy + r_in * a_sel.sin());
        let s1 = (geom.cx + (r_in + band * 0.5) * a_sel.cos(), geom.cy + (r_in + band * 0.5) * a_sel.sin());
        p.line_segment([self.to_screen(rect, s0.0, s0.1), self.to_screen(rect, s1.0, s1.1)], Stroke::new(2.0 / zoom, theme.today_tick));
        let h_in = geom.hours_inner_radius;
        let h_out = geom.hours_outer_radius;
        let hband = h_out - h_in;
        for q in 0..96 {
            if q % 4 == 0 {
                continue;
            }
            let hour = q as f64 / 4.0;
            let a = hour_to_ring_angle(hour, &geom);
            let r_end = if q % 2 == 0 { h_out - hband * 0.24 } else { h_out - hband * 0.14 };
            let t0 = (geom.cx + h_out * a.cos(), geom.cy + h_out * a.sin());
            let t1 = (geom.cx + r_end * a.cos(), geom.cy + r_end * a.sin());
            p.line_segment([self.to_screen(rect, t0.0, t0.1), self.to_screen(rect, t1.0, t1.1)], Stroke::new(0.75 / zoom, theme.ring_tick_minor));
        }
        for h in 0..24 {
            let a = hour_to_ring_angle(h as f64, &geom);
            let t0 = (geom.cx + h_out * a.cos(), geom.cy + h_out * a.sin());
            let t1 = (geom.cx + (h_out - hband * 0.34) * a.cos(), geom.cy + (h_out - hband * 0.34) * a.sin());
            p.line_segment([self.to_screen(rect, t0.0, t0.1), self.to_screen(rect, t1.0, t1.1)], Stroke::new(1.0 / zoom, theme.ring_tick_major));
            let pt = self.to_screen(rect, geom.cx + (h_in + hband * 0.42) * a.cos(), geom.cy + (h_in + hband * 0.42) * a.sin());
            p.text(pt, Align2::CENTER_CENTER, format!("{:02}", h), FontId::monospace((hband * 0.42).clamp(8.0, 10.5) as f32 / zoom), theme.ring_label);
        }
        let solar_hour = pdata::effective_solar_hour(parts, self.lon);
        let a_now = hour_to_ring_angle(solar_hour, &geom);
        let n0 = (geom.cx + h_out * a_now.cos(), geom.cy + h_out * a_now.sin());
        let n1 = (geom.cx + (h_out - hband * 0.48) * a_now.cos(), geom.cy + (h_out - hband * 0.48) * a_now.sin());
        p.line_segment([self.to_screen(rect, n0.0, n0.1), self.to_screen(rect, n1.0, n1.1)], Stroke::new(2.0 / zoom, theme.today_tick));
        p.circle_stroke(center, r_months_out, Stroke::new((if self.hovered_ring { 1.6 } else { 1.25 }) / zoom, if self.hovered_ring { theme.months_hover_rim } else { theme.disk_rim }));
        p.circle_stroke(center, r_hours_out, Stroke::new(1.1 / zoom, theme.disk_rim));
        p.circle_stroke(center, r_disk, Stroke::new(1.2 / zoom, theme.disk_rim));
    }

    fn draw_sky(&self, p: &egui::Painter, rect: Rect, theme: &Theme, data: &SkyData) {
        let geom = self.geom;
        let zoom = self.zoom;
        let inv = (1.0 / zoom) as f32;
        let inside = |x: f64, y: f64, factor: f64| -> bool {
            let dx = x - geom.cx;
            let dy = y - geom.cy;
            dx * dx + dy * dy <= (geom.radius * factor) * (geom.radius * factor)
        };
        let ts = |x: f64, y: f64| self.to_screen(rect, x, y);
        let (sn, cs) = self.rotation.sin_cos();
        for (i, tris) in self.milky_tris.iter().enumerate() {
            let col = theme.milky_way[i.min(4)];
            for t in tris {
                let mut pts = [Pos2::ZERO; 3];
                for (k, &(x, y)) in t.iter().enumerate() {
                    let dx = x - geom.cx;
                    let dy = y - geom.cy;
                    let rx = geom.cx + dx * cs - dy * sn;
                    let ry = geom.cy + dx * sn + dy * cs;
                    pts[k] = ts(rx, ry);
                }
                p.add(Shape::convex_polygon(pts.to_vec(), col, Stroke::NONE));
            }
        }
        for dec in [-60.0f64, -30.0, 30.0, 60.0] {
            if dec < geom.min_dec_deg || dec > geom.max_dec_deg {
                continue;
            }
            let mut run = Vec::new();
            for i in 0..=96 {
                let ra = i as f64 / 96.0 * 24.0;
                match project_to_disk(ra, dec, &geom, self.rotation) {
                    Some((x, y)) if inside(x, y, 1.0) => run.push(ts(x, y)),
                    _ => {
                        if run.len() >= 2 {
                            p.add(Shape::line(std::mem::take(&mut run), Stroke::new(0.6 * inv, theme.grid_line)));
                        } else {
                            run.clear();
                        }
                    }
                }
            }
            if run.len() >= 2 {
                p.add(Shape::line(run, Stroke::new(0.6 * inv, theme.grid_line)));
            }
        }
        for hr in 0..12 {
            let ra = hr as f64 * 2.0;
            let mut run = Vec::new();
            for i in 0..=48 {
                let dec = geom.min_dec_deg + (geom.max_dec_deg - geom.min_dec_deg) * i as f64 / 48.0;
                match project_to_disk(ra, dec, &geom, self.rotation) {
                    Some((x, y)) if inside(x, y, 1.0) => run.push(ts(x, y)),
                    _ => {
                        if run.len() >= 2 {
                            p.add(Shape::line(std::mem::take(&mut run), Stroke::new(0.6 * inv, theme.grid_line)));
                        } else {
                            run.clear();
                        }
                    }
                }
            }
            if run.len() >= 2 {
                p.add(Shape::line(run, Stroke::new(0.6 * inv, theme.grid_line)));
            }
        }
        if geom.min_dec_deg <= 0.0 && geom.max_dec_deg >= 0.0 {
            let mut run = Vec::new();
            for i in 0..=120 {
                let ra = i as f64 / 120.0 * 24.0;
                match project_to_disk(ra, 0.0, &geom, self.rotation) {
                    Some((x, y)) if inside(x, y, 1.0) => run.push(ts(x, y)),
                    _ => {
                        if run.len() >= 2 {
                            p.add(Shape::line(std::mem::take(&mut run), Stroke::new(1.0 * inv, theme.equator_line)));
                        } else {
                            run.clear();
                        }
                    }
                }
            }
            if run.len() >= 2 {
                p.add(Shape::line(run, Stroke::new(1.0 * inv, theme.equator_line)));
            }
        }
        let eps = 23.43928 * DEG_TO_RAD;
        let mut run = Vec::new();
        for i in 0..=180 {
            let lon = i as f64 / 180.0 * TAU;
            let y_ecl = lon.sin();
            let z_ecl = lon.sin() * eps.sin();
            let x_ecl = lon.cos();
            let y_eq = y_ecl * eps.cos();
            let ra = (y_eq.atan2(x_ecl) * RAD_TO_RA).rem_euclid(24.0);
            let dec = z_ecl.clamp(-1.0, 1.0).asin() / DEG_TO_RAD;
            match project_to_disk(ra, dec, &geom, self.rotation) {
                Some((x, y)) if inside(x, y, 1.0) => run.push(ts(x, y)),
                _ => {
                    if run.len() >= 2 {
                        p.add(Shape::line(std::mem::take(&mut run), Stroke::new(1.0 * inv, theme.ecliptic_line)));
                    } else {
                        run.clear();
                    }
                }
            }
        }
        if run.len() >= 2 {
            p.add(Shape::line(run, Stroke::new(1.0 * inv, theme.ecliptic_line)));
        }
        for seg in &data.segments {
            if let (Some((x0, y0)), Some((x1, y1))) = (
                project_to_disk(seg.ra0, seg.dec0, &geom, self.rotation),
                project_to_disk(seg.ra1, seg.dec1, &geom, self.rotation),
            ) {
                if inside(x0, y0, 1.01) && inside(x1, y1, 1.01) {
                    p.line_segment([ts(x0, y0), ts(x1, y1)], Stroke::new(1.0 * inv, theme.constellation_line));
                }
            }
        }
        for (name, ra, dec) in &self.centroids {
            if *dec < geom.min_dec_deg || *dec > geom.max_dec_deg {
                continue;
            }
            if let Some((x, y)) = project_to_disk(*ra, *dec, &geom, self.rotation) {
                if inside(x, y, 0.88) {
                    p.text(ts(x, y), Align2::CENTER_CENTER, name.to_uppercase(), FontId::proportional(9.0 * inv), theme.constellation_label);
                }
            }
        }
        for star in &data.stars {
            if star.vis_m > self.mag_limit {
                continue;
            }
            if star.dec < geom.min_dec_deg || star.dec > geom.max_dec_deg {
                continue;
            }
            if let Some((x, y)) = project_to_disk(star.ra, star.dec, &geom, self.rotation) {
                if !inside(x, y, 1.0) {
                    continue;
                }
                let r = (star_radius(star.vis_m, self.zoom) * zoom) as f32;
                let pos = ts(x, y);
                if star.vis_m <= 4.5 {
                    if star.vis_m < 1.6 {
                        p.circle_filled(pos, r * 2.6, theme.star_halo);
                    }
                    let a = star_alpha(star.vis_m) as f32;
                    p.circle_filled(
                        pos,
                        r.max(0.9),
                        Color32::from_rgba_unmultiplied(theme.star_color.r(), theme.star_color.g(), theme.star_color.b(), (a * 255.0) as u8),
                    );
                } else {
                    let a = star_alpha(star.vis_m) as f32 * 0.8;
                    p.circle_filled(
                        pos,
                        r.max(0.55),
                        Color32::from_rgba_unmultiplied(theme.star_color.r(), theme.star_color.g(), theme.star_color.b(), (a * 255.0) as u8),
                    );
                }
            }
        }
        if self.zoom >= 0.9 {
            for star in &data.stars {
                if star.vis_m > 1.6 || star.name.is_empty() {
                    continue;
                }
                if let Some((x, y)) = project_to_disk(star.ra, star.dec, &geom, self.rotation) {
                    if inside(x, y, 0.95) {
                        let pos = ts(x, y);
                        p.text(
                            Pos2::new(pos.x + 6.0 * inv, pos.y - 2.0 * inv),
                            Align2::LEFT_CENTER,
                            &star.name,
                            FontId::proportional(9.5 * inv),
                            theme.star_label,
                        );
                    }
                }
            }
        }
        for dso in &data.dsos {
            if let Some(mag) = dso.mag {
                if mag > self.mag_limit + 0.6 {
                    continue;
                }
            }
            if dso.dec < geom.min_dec_deg || dso.dec > geom.max_dec_deg {
                continue;
            }
            if let Some((x, y)) = project_to_disk(dso.ra, dso.dec, &geom, self.rotation) {
                if !inside(x, y, 0.97) {
                    continue;
                }
                let color = if theme.red_mode {
                    theme.star_color
                } else {
                    match dso.type_key {
                        "Galaxy" => hex("#7fd47f"),
                        "Planetary Nebula" => hex("#58c9b9"),
                        "Nebula" => hex("#d4a656"),
                        "Open Cluster" => hex("#b596e6"),
                        "Globular Cluster" => hex("#e3c567"),
                        "Supernova Remnant" => hex("#e08456"),
                        _ => hex("#9fb4c7"),
                    }
                };
                Self::draw_dso(p, dso.type_key, ts(x, y), 4.6 * zoom as f32, color, zoom as f32);
            }
        }
        if self.zoom >= 0.85 && self.mag_limit >= 6.0 {
            for dso in &data.dsos {
                if dso.catalog != "Messier" {
                    continue;
                }
                if !dso.mag.map(|m| m <= 6.8).unwrap_or(false) {
                    continue;
                }
                if let Some((x, y)) = project_to_disk(dso.ra, dso.dec, &geom, self.rotation) {
                    if inside(x, y, 0.92) {
                        let pos = ts(x, y);
                        p.text(
                            Pos2::new(pos.x + 7.0 * inv, pos.y + 1.0 * inv),
                            Align2::LEFT_CENTER,
                            &dso.id,
                            FontId::proportional(8.5 * inv),
                            theme.dso_label,
                        );
                    }
                }
            }
        }
        let sys = compute_solar_system(self.selected_ms, Some((self.lat, self.lon.unwrap_or(0.0))));
        if let Some((x, y)) = project_to_disk(sys.sun.ra, sys.sun.dec, &geom, self.rotation) {
            if inside(x, y, 1.0) {
                let pos = ts(x, y);
                let color = if theme.red_mode { hex("#ff5a45") } else { hex("#f7cf54") };
                p.circle_filled(pos, 13.0, rgba(247, 207, 84, 51));
                p.circle_filled(pos, 5.2, color);
                p.circle_stroke(pos, 7.5, Stroke::new(inv, color));
                p.text(Pos2::new(pos.x + 10.0 * inv, pos.y - 4.0 * inv), Align2::LEFT_CENTER, "Sun", FontId::proportional(9.5 * inv), theme.star_label);
            }
        }
        if let Some((x, y)) = project_to_disk(sys.moon.ra, sys.moon.dec, &geom, self.rotation) {
            if inside(x, y, 1.0) {
                let pos = ts(x, y);
                let k = sys.moon.illumination.unwrap_or(0.0).clamp(0.0, 1.0);
                let phase_name = sys.moon.phase_name.clone().unwrap_or_default();
                let waxing = matches!(phase_name.as_str(), "Waxing Crescent" | "First Quarter" | "Waxing Gibbous");
                let lit_on_right = if geom.hemisphere == 'S' { waxing } else { !waxing };
                let r = 5.4 * zoom as f32;
                let dark = if theme.red_mode { hex("#3a0d09") } else { hex("#333d4d") };
                let light = if theme.red_mode { hex("#ff8a70") } else { hex("#e6ecf5") };
                p.circle_filled(pos, r, dark);
                if k > 0.015 {
                    if k > 0.985 {
                        p.circle_filled(pos, r, light);
                    } else {
                        let sign = if lit_on_right { 1.0f64 } else { -1.0f64 };
                        let n = 24usize;
                        let rf = r as f64;
                        let limb = |th: f64| Pos2::new(pos.x + (sign * rf * th.cos()) as f32, pos.y + (rf * th.sin()) as f32);
                        let term = |th: f64| Pos2::new(pos.x + (-sign * (2.0 * k - 1.0) * rf * th.cos()) as f32, pos.y + (rf * th.sin()) as f32);
                        for i in 0..n {
                            let th0 = -FRAC_PI_2 + i as f64 / n as f64 * PI;
                            let th1 = -FRAC_PI_2 + (i + 1) as f64 / n as f64 * PI;
                            p.add(Shape::convex_polygon(vec![limb(th0), limb(th1), term(th1), term(th0)], light, Stroke::NONE));
                        }
                    }
                }
                p.circle_stroke(pos, r, Stroke::new(0.8 * inv, theme.horizon_stroke));
                p.text(Pos2::new(pos.x + 10.0 * inv, pos.y - 4.0 * inv), Align2::LEFT_CENTER, "Moon", FontId::proportional(9.5 * inv), theme.star_label);
            }
        }
        for p2 in &sys.planets {
            if let Some((x, y)) = project_to_disk(p2.ra, p2.dec, &geom, self.rotation) {
                if !inside(x, y, 1.0) {
                    continue;
                }
                let pos = ts(x, y);
                let color = if theme.red_mode {
                    hex("#ff5540")
                } else {
                    match p2.name.as_str() {
                        "Mercury" => hex("#c8ced8"),
                        "Venus" => hex("#f7eed4"),
                        "Mars" => hex("#e6835c"),
                        "Jupiter" => hex("#e8c892"),
                        "Saturn" => hex("#dfd09e"),
                        "Uranus" => hex("#88d4e0"),
                        "Neptune" => hex("#7ea4f0"),
                        _ => hex("#c8b3c2"),
                    }
                };
                p.circle_filled(pos, 7.5, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 64));
                p.circle_filled(pos, 3.5, color);
                if p2.name == "Saturn" {
                    let pts: Vec<Pos2> = (0..=28)
                        .map(|i| {
                            let a = i as f32 / 28.0 * std::f32::consts::TAU;
                            let rx = 7.0f32 * a.cos();
                            let ry = 2.45f32 * a.sin();
                            let (s, c) = (-0.35f32).sin_cos();
                            Pos2::new(pos.x + rx * c - ry * s, pos.y + rx * s + ry * c)
                        })
                        .collect();
                    p.add(Shape::closed_line(pts, Stroke::new(0.9 * inv, color)));
                }
                let label = if p2.retrograde { format!("{} R", p2.name) } else { p2.name.clone() };
                p.text(Pos2::new(pos.x + 8.0 * inv, pos.y - 4.0 * inv), Align2::LEFT_CENTER, label, FontId::proportional(9.5 * inv), theme.star_label);
            }
        }
        for (node, is_north) in [(&sys.north_node, true), (&sys.south_node, false)] {
            if let Some((x, y)) = project_to_disk(node.ra, node.dec, &geom, self.rotation) {
                if !inside(x, y, 1.0) {
                    continue;
                }
                let pos = ts(x, y);
                let color = if theme.red_mode { theme.horizon_stroke } else { hex("#9fb4c7") };
                p.circle_stroke(pos, 3.2, Stroke::new(1.1 * inv, color));
                p.line_segment([Pos2::new(pos.x - 4.5, pos.y), Pos2::new(pos.x + 4.5, pos.y)], Stroke::new(1.1 * inv, color));
                if is_north {
                    p.text(Pos2::new(pos.x + 5.0 * inv, pos.y - 5.0 * inv), Align2::LEFT_CENTER, "N", FontId::proportional(8.0 * inv), theme.star_label);
                }
            }
        }
        self.draw_horizon_mask(p, rect, theme);
    }

    fn draw_horizon_mask(&self, p: &egui::Painter, rect: Rect, theme: &Theme) {
        let geom = self.geom;
        let Some(hw) = &self.horizon else { return };
        if hw.polygon.len() < 3 {
            return;
        }
        let center = self.to_screen(rect, geom.cx, geom.cy);
        let radius = (geom.radius * self.zoom) as f32;
        let poly_s: Vec<Pos2> = hw.polygon.iter().map(|&(x, y)| self.to_screen(rect, x, y)).collect();
        let top = center.y - radius;
        let bottom = center.y + radius;
        let step = 2.5f32;
        let mut y = top;
        while y < bottom {
            let dy = y + 0.5 * step - center.y;
            let mut mask_intervals: Vec<(f32, f32)> = Vec::new();
            if dy.abs() < radius {
                let half = (radius * radius - dy * dy).sqrt();
                mask_intervals.push((center.x - half, center.x + half));
            }
            let mut xs: Vec<f32> = Vec::new();
            for i in 0..poly_s.len() {
                let a = poly_s[i];
                let b = poly_s[(i + 1) % poly_s.len()];
                if (a.y <= y && b.y > y) || (b.y <= y && a.y > y) {
                    let t = (y - a.y) / (b.y - a.y);
                    xs.push(a.x + t * (b.x - a.x));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            for pair in xs.chunks(2) {
                if pair.len() < 2 {
                    continue;
                }
                let (hx0, hx1) = (pair[0], pair[1]);
                let mut next = Vec::new();
                for &(a, b) in &mask_intervals {
                    if hx1 <= a || hx0 >= b {
                        next.push((a, b));
                    } else {
                        if hx0 > a {
                            next.push((a, hx0));
                        }
                        if hx1 < b {
                            next.push((hx1, b));
                        }
                    }
                }
                mask_intervals = next;
            }
            for (a, b) in mask_intervals {
                if b > a {
                    p.rect_filled(Rect::from_min_max(Pos2::new(a, y), Pos2::new(b, y + step + 0.5)), 0.0, theme.horizon_mask_fill);
                }
            }
            y += step;
        }
        p.add(Shape::closed_line(poly_s, Stroke::new(1.4 / self.zoom as f32, theme.horizon_stroke)));
        let zs = 5.0 / self.zoom;
        let zp = self.to_screen(rect, hw.zenith.0, hw.zenith.1);
        p.line_segment([Pos2::new(zp.x - zs as f32, zp.y), Pos2::new(zp.x + zs as f32, zp.y)], Stroke::new(1.0 / self.zoom as f32, theme.zenith_mark));
        p.line_segment([Pos2::new(zp.x, zp.y - zs as f32), Pos2::new(zp.x, zp.y + zs as f32)], Stroke::new(1.0 / self.zoom as f32, theme.zenith_mark));
        let cfg = config::planisphere();
        let names = [&cfg.stories.north, &cfg.stories.east, &cfg.stories.south, &cfg.stories.west];
        for (i, &(_, x, y)) in hw.cardinals.iter().enumerate() {
            let dx = x - hw.zenith.0;
            let dy = y - hw.zenith.1;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let lx = x - dx / len * 12.0;
            let ly = y - dy / len * 12.0;
            p.text(self.to_screen(rect, lx, ly), Align2::CENTER_CENTER, names[i % 4], FontId::proportional(10.5 / self.zoom as f32), theme.cardinal_label);
        }
    }

    fn draw_stories(&self, p: &egui::Painter, rect: Rect, theme: &Theme, data: &SkyData) {
        let geom = self.geom;
        let inv = (1.0 / self.zoom) as f32;
        let ts = |x: f64, y: f64| self.to_screen(rect, x, y);
        for seg in &data.segments {
            if let (Some((x0, y0)), Some((x1, y1))) = (
                project_to_disk(seg.ra0, seg.dec0, &geom, self.rotation),
                project_to_disk(seg.ra1, seg.dec1, &geom, self.rotation),
            ) {
                p.line_segment([ts(x0, y0), ts(x1, y1)], Stroke::new(0.7 * inv, theme.constellation_line));
            }
        }
        let mut positions: Vec<Option<(f64, f64, f64)>> = vec![None; data.history_nodes.len()];
        for (i, node) in data.history_nodes.iter().enumerate() {
            if node.dec < geom.min_dec_deg || node.dec > geom.max_dec_deg {
                continue;
            }
            if let Some((x, y)) = project_to_disk(node.ra, node.dec, &geom, self.rotation) {
                let dx = x - geom.cx;
                let dy = y - geom.cy;
                if dx * dx + dy * dy <= (geom.radius * 0.94) * (geom.radius * 0.94) {
                    let r = (4.5 + (node.degree as f64).sqrt() * 2.6) * self.zoom.sqrt().max(0.75);
                    positions[i] = Some((x, y, r));
                }
            }
        }
        let hover_id = self.hover_story_id.as_deref();
        for rel in &data.relations {
            let (Some(&fi), Some(&ti)) = (self.story_index.get(&rel.from), self.story_index.get(&rel.to)) else { continue };
            let (Some(a), Some(b)) = (positions[fi], positions[ti]) else { continue };
            let (x0, y0) = (a.0, a.1);
            let (x1, y1) = (b.0, b.1);
            let dx = x1 - x0;
            let dy = y1 - y0;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 4.0 {
                continue;
            }
            let mx = (x0 + x1) * 0.5;
            let my = (y0 + y1) * 0.5;
            let bend = (dist * 0.16).min(50.0 / self.zoom);
            let cpx = mx + (-dy / dist) * bend;
            let cpy = my + (dx / dist) * bend;
            let base = if rel.kind == "myth" { theme.story_myth } else { theme.story_history };
            let related = hover_id.map(|id| rel.from == id || rel.to == id).unwrap_or(false);
            let dim = hover_id.is_some() && !related;
            let alpha = if dim { 0.16 } else if related { 1.0 } else { 0.62 };
            let col = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (alpha * 255.0) as u8);
            let pts: Vec<Pos2> = (0..=12)
                .map(|k| {
                    let t = k as f64 / 12.0;
                    let u = 1.0 - t;
                    let x = u * u * x0 + 2.0 * u * t * cpx + t * t * x1;
                    let y = u * u * y0 + 2.0 * u * t * cpy + t * t * y1;
                    ts(x, y)
                })
                .collect();
            p.add(Shape::line(pts, Stroke::new((if related { 2.2 } else { 1.1 }) * inv, col)));
            if rel.directed {
                let ang = (y1 - cpy).atan2(x1 - cpx);
                let hl = 7.0 / self.zoom;
                let tip = ts(x1, y1);
                let a1 = ts(x1 - hl * (ang - 0.45).cos(), y1 - hl * (ang - 0.45).sin());
                let a2 = ts(x1 - hl * (ang + 0.45).cos(), y1 - hl * (ang + 0.45).sin());
                p.line_segment([a1, tip], Stroke::new(1.2 * inv, col));
                p.line_segment([tip, a2], Stroke::new(1.2 * inv, col));
            }
        }
        for (i, node) in data.history_nodes.iter().enumerate() {
            let Some((x, y, r)) = positions[i] else { continue };
            let hovered = hover_id.map(|id| id == node.id).unwrap_or(false);
            let connected = hover_id
                .map(|id| data.relations.iter().any(|rel| (rel.from == id && rel.to == node.id) || (rel.to == id && rel.from == node.id)))
                .unwrap_or(true);
            let alpha = if hover_id.is_some() && !hovered && !connected { 0.22 } else { 1.0 };
            let col = if node.degree >= 5 {
                if theme.red_mode { hex("#ff7a63") } else { hex("#f5c16c") }
            } else if theme.red_mode {
                hex("#d94b3b")
            } else {
                hex("#7fb2f0")
            };
            let pos = ts(x, y);
            let rr = if hovered { r * 1.35 } else { r } * self.zoom;
            if hovered {
                p.circle_filled(pos, (rr * 2.2) as f32, Color32::from_rgba_unmultiplied(theme.hover_stroke.r(), theme.hover_stroke.g(), theme.hover_stroke.b(), 70));
            }
            p.circle_filled(pos, rr as f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), (alpha * 255.0) as u8));
            if !theme.red_mode {
                p.circle_stroke(pos, rr as f32, Stroke::new(0.9 * inv, Color32::from_rgba_unmultiplied(255, 255, 255, (alpha * 0.35 * 255.0) as u8)));
            }
        }
        for (i, node) in data.history_nodes.iter().enumerate() {
            let Some((x, y, r)) = positions[i] else { continue };
            let hovered = hover_id.map(|id| id == node.id).unwrap_or(false);
            let alpha = if hover_id.is_some() && !hovered { 0.25 } else { 0.86 };
            let pos = self.to_screen(rect, x, y + r / self.zoom + 2.0 / self.zoom);
            if hovered {
                p.text(pos, Align2::CENTER_TOP, &node.name, FontId::proportional(12.0 * inv), Color32::WHITE);
            } else {
                let c = theme.star_label;
                p.text(pos, Align2::CENTER_TOP, &node.name, FontId::proportional(9.5 * inv), Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (alpha * 255.0) as u8));
            }
        }
        let cfg = config::planisphere();
        p.text(
            ts(geom.cx - geom.radius + 16.0 / self.zoom, geom.cy + geom.radius - 14.0 / self.zoom),
            Align2::LEFT_BOTTOM,
            &cfg.inspector.stories_hint,
            FontId::proportional(11.0 * inv),
            rgba(148, 163, 184, 190),
        );
    }

    fn draw_canvas(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let cfg = config::planisphere();
        let theme = self.theme();
        let size = Vec2::new(ui.available_width().max(420.0), ui.available_height().max(420.0));
        let (resp, p) = ui.allocate_painter(size, Sense::click_and_drag());
        let rect = resp.rect;
        self.ensure_geom(rect.width(), rect.height());
        p.rect_filled(rect, 10.0, theme.canvas_bg);
        p.rect_stroke(rect, 10.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
        if resp.double_clicked() {
            self.reset_view();
        }
        if resp.drag_started() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let (wx, wy) = self.to_world(rect, pos);
                if is_point_on_months_ring(wx, wy, &self.geom, 12.0 / self.zoom) {
                    self.drag = Drag::Rotate { prev_angle: (wy - self.geom.cy).atan2(wx - self.geom.cx) };
                } else {
                    self.drag = Drag::Pan { last: pos };
                }
                self.hover = None;
                self.hover_story_id = None;
            }
        }
        if resp.dragged() {
            if let Some(pos) = resp.interact_pointer_pos() {
                match self.drag {
                    Drag::Rotate { prev_angle } => {
                        let (wx, wy) = self.to_world(rect, pos);
                        let angle = (wy - self.geom.cy).atan2(wx - self.geom.cx);
                        let mut delta = angle - prev_angle;
                        while delta > PI {
                            delta -= TAU;
                        }
                        while delta < -PI {
                            delta += TAU;
                        }
                        if delta.abs() > 1e-5 {
                            self.rotation = (self.rotation + delta).rem_euclid(TAU);
                            let delta_sidereal_hours = (-self.geom.hemi_sign * delta) * RAD_TO_RA;
                            let delta_solar_ms = delta_sidereal_hours * SOLAR_TO_SIDEREAL * 3_600_000.0;
                            let min = unix_ms_from_utc(1800, 1, 1, 0.0);
                            let max = unix_ms_from_utc(2050, 12, 31, 23.99);
                            self.selected_ms = (self.selected_ms + delta_solar_ms).clamp(min, max);
                            self.sync_time_texts();
                            self.drag = Drag::Rotate { prev_angle: angle };
                        }
                    }
                    Drag::Pan { last } => {
                        self.camera_ox += (pos.x - last.x) as f64;
                        self.camera_oy += (pos.y - last.y) as f64;
                        self.drag = Drag::Pan { last: pos };
                    }
                    Drag::None => {}
                }
            }
        }
        if resp.drag_stopped() {
            if matches!(self.drag, Drag::Rotate { .. }) {
                self.recompute_rotation();
            }
            self.drag = Drag::None;
        }
        let hover_pos = resp.hover_pos();
        if let Some(pos) = hover_pos {
            let (wx, wy) = self.to_world(rect, pos);
            let on_ring = is_point_on_months_ring(wx, wy, &self.geom, 12.0 / self.zoom);
            if on_ring != self.hovered_ring {
                self.hovered_ring = on_ring;
            }
            if matches!(self.drag, Drag::None) {
                self.update_hover(wx, wy);
            }
            if resp.hovered() {
                let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
                if scroll.abs() > 0.01 {
                    let old = self.zoom;
                    let new_zoom = (old * (scroll as f64 * 0.0014).exp()).clamp(1.0_f64.max(cfg.min_zoom), cfg.max_zoom);
                    if (new_zoom - old).abs() > 1e-12 {
                        let sx = (pos.x - rect.left()) as f64;
                        let sy = (pos.y - rect.top()) as f64;
                        let ratio = new_zoom / old;
                        self.camera_ox = sx - (sx - self.camera_ox) * ratio;
                        self.camera_oy = sy - (sy - self.camera_oy) * ratio;
                        self.zoom = new_zoom;
                        let (wx2, wy2) = self.to_world(rect, pos);
                        self.update_hover(wx2, wy2);
                    }
                }
            }
        } else if matches!(self.drag, Drag::None) {
            self.hovered_ring = false;
            self.hover = None;
            self.hover_story_id = None;
        }
        self.draw_rings(&p, rect, &theme);
        let data = self.data.clone();
        if self.view_stories {
            self.draw_stories(&p, rect, &theme, &data);
        } else {
            self.draw_sky(&p, rect, &theme, &data);
        }
        let center = self.to_screen(rect, self.geom.cx, self.geom.cy);
        p.circle_stroke(center, (self.geom.radius * self.zoom) as f32, Stroke::new(1.2 / self.zoom as f32, theme.disk_rim));
        if let Some(info) = &self.hover {
            let pos = self.to_screen(rect, info.x, info.y);
            p.circle_stroke(pos, (info.reticle * self.zoom) as f32, Stroke::new(1.6, theme.hover_stroke));
        }
        let pt = pdata::utc_date_parts(self.selected_ms);
        let status = format!(
            "{}-{:02}-{:02} {:02}:{:02} UTC · lat {:.1}°{} · mag limit {:.1}",
            pt.0,
            pt.1,
            pt.2,
            pt.3,
            pt.4,
            self.lat,
            if self.lon.is_some() { format!(" · lon {:.1}°", self.lon.unwrap_or(0.0)) } else { String::new() },
            self.mag_limit
        );
        p.text(Pos2::new(rect.left() + 14.0, rect.top() + 12.0), Align2::LEFT_TOP, status, FontId::proportional(10.5), theme.star_label);
        if let Some(info) = &self.hover {
            let base_x = rect.left() + 14.0;
            let lines_to_show = info.extra_lines.len().min(4);
            let h = 64.0 + info.lines.len() as f32 * 16.0 + if info.subtitle.is_empty() { 0.0 } else { 16.0 } + if lines_to_show > 0 { 22.0 + lines_to_show as f32 * 14.0 } else { 0.0 };
            let y = rect.bottom() - 18.0 - h;
            let w = 330.0f32.min(rect.width() - 28.0);
            let card = Rect::from_min_size(Pos2::new(base_x, y), Vec2::new(w, h));
            p.rect_filled(card, 8.0, rgba(8, 12, 20, 232));
            p.rect_stroke(card, 8.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
            let mut ty = card.top() + 8.0;
            p.text(Pos2::new(card.left() + 10.0, ty), Align2::LEFT_TOP, &info.title, FontId::proportional(13.0), ui::TEXT);
            p.text(Pos2::new(card.right() - 10.0, ty + 1.0), Align2::RIGHT_TOP, &info.kind_label, FontId::proportional(9.5), ui::TEAL);
            ty += 18.0;
            if !info.subtitle.is_empty() {
                p.text(Pos2::new(card.left() + 10.0, ty), Align2::LEFT_TOP, &info.subtitle, FontId::proportional(10.0), ui::MUTED);
                ty += 16.0;
            }
            if !info.badge.is_empty() {
                p.text(Pos2::new(card.left() + 10.0, ty), Align2::LEFT_TOP, &info.badge, FontId::proportional(10.0), ui::GOLD);
            }
            ty += 16.0;
            for (k, v) in &info.lines {
                p.text(Pos2::new(card.left() + 10.0, ty), Align2::LEFT_TOP, k, FontId::proportional(9.5), ui::MUTED);
                p.text(Pos2::new(card.left() + 92.0, ty), Align2::LEFT_TOP, v, FontId::monospace(9.5), ui::TEXT);
                ty += 16.0;
            }
            if let Some(et) = &info.extra_title {
                p.text(Pos2::new(card.left() + 10.0, ty), Align2::LEFT_TOP, format!("{et} ({})", info.extra_lines.len()), FontId::proportional(9.5), ui::MUTED);
                ty += 16.0;
                for line in info.extra_lines.iter().take(4) {
                    p.text(Pos2::new(card.left() + 10.0, ty), Align2::LEFT_TOP, line, FontId::proportional(9.0), ui::ca(0xCBD5E1, 220));
                    ty += 14.0;
                }
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let cfg = config::planisphere();
        let now_s = ctx.input(|i| i.time);
        let dt = (now_s - self.last_tick).clamp(0.0, 0.1);
        self.last_tick = now_s;
        if self.playing {
            let min = unix_ms_from_utc(1800, 1, 1, 0.0);
            let max = unix_ms_from_utc(2050, 12, 31, 23.99);
            self.set_time_ms(self.selected_ms + dt * 600_000.0);
            if self.selected_ms <= min || self.selected_ms >= max {
                self.playing = false;
            }
            ctx.request_repaint();
        }
        if !ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_pressed(egui::Key::R)) {
            self.reset_view();
        }
        ui::app_header(ui, &cfg.title, "Interactive rotating star chart · 9,529 stars · constellations · deep sky · Sun, Moon & planets", ui::PURPLE);
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(318.0, body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("planisphere-mathnx-sidebar").auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(302.0);
                    ui::section_title(ui, &cfg.observer_heading);
                    ui.label(egui::RichText::new(&cfg.date_time_label).size(10.5).color(ui::MUTED));
                    ui.horizontal(|ui| {
                        let d = ui.add(egui::TextEdit::singleline(&mut self.date_text).desired_width(104.0).font(FontId::monospace(11.5)));
                        let t = ui.add(egui::TextEdit::singleline(&mut self.time_text).desired_width(58.0).font(FontId::monospace(11.5)));
                        if ui.button(&cfg.now_button).clicked() {
                            self.playing = false;
                            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0);
                            self.set_time_ms(now);
                        }
                        if d.changed() || t.changed() {
                            if let (Some((y, m, day)), Some((h, min))) = (parse_date(&self.date_text), parse_time(&self.time_text)) {
                                self.playing = false;
                                self.set_time_ms(unix_ms_from_utc(y, m, day, h as f64 + min as f64 / 60.0));
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.button(&cfg.step_hour_minus).clicked() {
                            self.playing = false;
                            self.set_time_ms(self.selected_ms - 3_600_000.0);
                        }
                        if ui.button(&cfg.step_hour_plus).clicked() {
                            self.playing = false;
                            self.set_time_ms(self.selected_ms + 3_600_000.0);
                        }
                        if ui.button(&cfg.step_day_plus).clicked() {
                            self.playing = false;
                            self.set_time_ms(self.selected_ms + 86_400_000.0);
                        }
                        let play_label = if self.playing { &cfg.pause } else { &cfg.play };
                        if ui.button(play_label).clicked() {
                            self.playing = !self.playing;
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(format!("{} (deg)", cfg.latitude_label)).size(10.5).color(ui::MUTED));
                    ui.horizontal(|ui| {
                        if ui.button("-5").clicked() {
                            let v = (self.lat - 5.0).clamp(cfg.latitude_min, cfg.latitude_max);
                            self.set_latitude(v);
                        }
                        let lat_edit = ui.add(egui::TextEdit::singleline(&mut self.lat_text).desired_width(66.0).font(FontId::monospace(11.5)));
                        if lat_edit.changed() {
                            if let Ok(v) = self.lat_text.trim().parse::<f64>() {
                                if (cfg.latitude_min..=cfg.latitude_max).contains(&v) {
                                    let lat = (v * 10.0).round() / 10.0;
                                    self.lat = lat;
                                    if self.geom_size.0 > 1.0 {
                                        self.rebuild_caches(self.geom_size.0, self.geom_size.1);
                                        self.recompute_rotation();
                                    }
                                }
                            }
                        }
                        if ui.button("+5").clicked() {
                            let v = (self.lat + 5.0).clamp(cfg.latitude_min, cfg.latitude_max);
                            self.set_latitude(v);
                        }
                        if ui.button(&cfg.locate_button).clicked() {
                            self.set_latitude(cfg.default_latitude);
                            self.use_lon = false;
                            self.set_lon(None);
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut self.use_lon, "Longitude").changed() {
                            if self.use_lon {
                                self.lon_deg = self.lon_text.trim().parse().unwrap_or(cfg.default_longitude);
                                self.set_lon(Some(self.lon_deg));
                            } else {
                                self.set_lon(None);
                            }
                        }
                        if self.use_lon {
                            let le = ui.add(egui::TextEdit::singleline(&mut self.lon_text).desired_width(64.0).font(FontId::monospace(11.5)));
                            if le.changed() {
                                if let Ok(v) = self.lon_text.trim().parse::<f64>() {
                                    self.lon_deg = v.clamp(-180.0, 180.0);
                                    self.set_lon(Some(self.lon_deg));
                                }
                            }
                        }
                    });
                    ui.add_space(4.0);
                    self.draw_world_map(ui);
                    ui.separator();
                    ui::section_title(ui, &cfg.display_heading);
                    ui.label(egui::RichText::new(&cfg.interactive_disk_label).size(10.5).color(ui::MUTED));
                    ui.horizontal(|ui| {
                        if ui.selectable_label(!self.view_stories, &cfg.sky_chart_tab).clicked() && self.view_stories {
                            self.view_stories = false;
                            self.hover = None;
                            self.hover_story_id = None;
                        }
                        if ui.selectable_label(self.view_stories, &cfg.stories_tab).clicked() && !self.view_stories {
                            self.view_stories = true;
                            self.hover = None;
                            self.hover_story_id = None;
                        }
                    });
                    ui.add(egui::Slider::new(&mut self.mag_limit, 3.5..=8.0).step_by(0.1).text(&cfg.magnitude_label));
                    ui.checkbox(&mut self.night_red, &cfg.night_vision_label);
                    ui.add_space(4.0);
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new(&cfg.download_pdf_button).strong().color(ui::TEXT))
                                .fill(ui::PURPLE.linear_multiply(0.35))
                                .stroke(Stroke::new(1.0, ui::PURPLE))
                                .min_size(Vec2::new(ui.available_width(), 28.0)),
                        )
                        .clicked()
                    {
                        let p = pdata::utc_date_parts(self.selected_ms);
                        self.pdf_year = p.0;
                        self.pdf_month = p.1;
                        self.pdf_date_text = self.date_text.clone();
                        self.pdf_time_text = self.time_text.clone();
                        self.pdf_lat_text = fmt_lat(self.lat);
                        self.pdf_status.clear();
                        self.pdf_open = true;
                    }
                    ui.label(egui::RichText::new(&cfg.pdf_note).size(9.5).color(ui::MUTED));
                    ui.add_space(2.0);
                    ui.label(egui::RichText::new(&cfg.recommendations_note).size(9.5).color(ui::MUTED));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(format!("{} Santiago Ortiz · moebio.com", cfg.footer_prefix)).size(9.2).color(ui::MUTED));
                    ui.label(egui::RichText::new(&cfg.inspector.hover_hint).size(9.5).color(ui::MUTED));
                    ui.label(egui::RichText::new(&cfg.reset_view).size(9.2).color(ui::MUTED));
                });
            });
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                self.draw_canvas(ui, ctx);
            });
        });
        if self.pdf_open {
            let mut open = true;
            let mut close = false;
            let mut download = false;
            egui::Window::new(&cfg.pdf_dialog.title)
                .collapsible(false)
                .resizable(false)
                .default_width(430.0)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new(&cfg.pdf_dialog.included_label).strong().size(11.5).color(ui::TEXT));
                    for it in &cfg.pdf_dialog.included_items {
                        ui.label(egui::RichText::new(format!("• {it}")).size(11.0).color(ui::MUTED));
                    }
                    ui.add_space(6.0);
                    ui.checkbox(&mut self.pdf_include_day, format!("{} ({})", cfg.pdf_dialog.add_day_title, cfg.pdf_dialog.add_day_pill));
                    ui.label(egui::RichText::new(&cfg.pdf_dialog.add_day_desc).size(10.0).color(ui::MUTED));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(format!("{} (1800-2050)", cfg.pdf_dialog.date_label));
                        ui.add(egui::TextEdit::singleline(&mut self.pdf_date_text).desired_width(92.0));
                        ui.label(&cfg.pdf_dialog.time_label);
                        ui.add(egui::TextEdit::singleline(&mut self.pdf_time_text).desired_width(54.0));
                    });
                    ui.horizontal(|ui| {
                        ui.label(&cfg.pdf_dialog.latitude_label);
                        ui.add(egui::TextEdit::singleline(&mut self.pdf_lat_text).desired_width(62.0));
                        ui.label("Month (1-12)");
                        ui.add(egui::DragValue::new(&mut self.pdf_month).range(1..=12));
                        ui.label("Year");
                        ui.add(egui::DragValue::new(&mut self.pdf_year).range(1800..=2050));
                    });
                    ui.label(&cfg.pdf_dialog.message_label);
                    ui.add(egui::TextEdit::singleline(&mut self.pdf_message).desired_width(f32::INFINITY));
                    ui.label(egui::RichText::new(&cfg.pdf_dialog.note).size(9.8).color(ui::MUTED));
                    if !self.pdf_status.is_empty() {
                        ui.label(egui::RichText::new(&self.pdf_status).size(10.5).color(ui::TEAL));
                    }
                    ui.horizontal(|ui| {
                        if ui.button(egui::RichText::new(&cfg.pdf_dialog.download_button).strong()).clicked() {
                            download = true;
                        }
                        if ui.button(&cfg.pdf_dialog.cancel_button).clicked() {
                            close = true;
                        }
                    });
                });
            if download {
                self.pdf_status = self.save_pdf(&cfg);
            }
            self.pdf_open = open && !close;
        }
    }

    fn save_pdf(&self, cfg: &mathnx_math::config::PlanisphereConfig) -> String {
        let lat = self.pdf_lat_text.trim().parse::<f64>().unwrap_or(self.lat).clamp(-90.0, 90.0);
        let (y, m, d) = parse_date(&self.pdf_date_text).unwrap_or((self.pdf_year, self.pdf_month, 15));
        let (h, min) = parse_time(&self.pdf_time_text).unwrap_or((21, 0));
        let day_ms = unix_ms_from_utc(y, m, d, h as f64 + min as f64 / 60.0);
        let opts = PdfOptions {
            latitude: lat,
            year: self.pdf_year,
            month: self.pdf_month,
            include_day: self.pdf_include_day,
            day_unix_ms: day_ms,
            day_date_label: format!("{:04}-{:02}-{:02}", y, m, d),
            day_time_label: format!("{:02}:{:02}", h, min),
            message: self.pdf_message.clone(),
            mag_limit: self.mag_limit,
        };
        let bytes = generate_pdf(&self.data, cfg, &opts);
        let filename = pdf_filename(&opts);
        let dir = std::env::current_dir().unwrap_or_else(|_| std::env::temp_dir());
        let mut path = dir.join(&filename);
        if std::fs::write(&path, &bytes).is_err() {
            path = std::env::temp_dir().join(&filename);
            if let Err(e) = std::fs::write(&path, &bytes) {
                return format!("PDF write failed: {e}");
            }
        }
        format!("Saved {} ({} KB)", path.display(), bytes.len() / 1024)
    }
}
