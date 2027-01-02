//! Data loading & parsing for the native Planisphere screen.
//!
//! All catalogs are embedded from `assets/mathviz/planisphere/` and parsed in
//! pure Rust (JSON/CSV/TSV upstream datasets, identical to the web assets).

use mathnx_math::astronomy::{
    approx_sun_ra_hours, create_disk_geometry, days_from_civil, project_to_disk, DiskGeom,
    DEG_TO_RAD, RAD_TO_DEG, RA_TO_RAD,
};
use serde::Deserialize;
use std::collections::HashMap;

/// Civil UTC date parts for an epoch-ms timestamp:
/// `(year, month, day, hour, minute, second, milliseconds)`.
pub fn utc_date_parts(unix_ms: f64) -> (i64, u32, u32, u32, u32, u32, f64) {
    let days = (unix_ms / 86_400_000.0).floor() as i64;
    let mut rem = unix_ms - days as f64 * 86_400_000.0;
    if rem < 0.0 {
        rem += 86_400_000.0;
    }
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    let total_sec = (rem / 1000.0).floor() as i64;
    let ms = rem - total_sec as f64 * 1000.0;
    let hour = (total_sec / 3600).rem_euclid(24) as u32;
    let minute = ((total_sec % 3600) / 60).rem_euclid(60) as u32;
    let second = (total_sec % 60).rem_euclid(60) as u32;
    (year, m as u32, d as u32, hour, minute, second, ms)
}

#[derive(Debug, Clone)]
pub struct Star {
    pub name: String,
    pub vis_m: f64,
    pub ra: f64,
    pub dec: f64,
    pub dist: Option<f64>,
    pub hd: String,
}

#[derive(Debug, Clone)]
pub struct ConstSeg {
    pub id: String,
    pub ra0: f64,
    pub dec0: f64,
    pub ra1: f64,
    pub dec1: f64,
}

#[derive(Debug, Clone)]
pub struct ConstellationMeta {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct Dso {
    pub id: String,
    pub common: String,
    pub catalog: &'static str,
    pub raw_type: String,
    pub type_key: &'static str,
    pub constellation: String,
    pub ra: f64,
    pub dec: f64,
    pub mag: Option<f64>,
    pub size_arcmin: Option<f64>,
    pub dist_ly: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct HistoryMeta {
    pub id: String,
    pub name: String,
    pub era: String,
    pub year: String,
    pub text: String,
    pub ra: Option<f64>,
    pub dec: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct HistoryRel {
    pub from: String,
    pub to: String,
    pub kind: String,
    pub text: String,
    pub directed: bool,
}

#[derive(Debug, Clone)]
pub struct HistoryNodeGeo {
    pub id: String,
    pub name: String,
    pub era: String,
    pub year: String,
    pub text: String,
    pub ra: f64,
    pub dec: f64,
    pub degree: usize,
}

#[derive(Debug, Clone, Default)]
pub struct SkyData {
    pub stars: Vec<Star>,
    pub segments: Vec<ConstSeg>,
    pub constellations: Vec<ConstellationMeta>,
    pub dsos: Vec<Dso>,
    /// Milky Way layers: each layer is a list of rings of (ra_hours, dec_deg).
    pub milkyway: Vec<Vec<Vec<(f64, f64)>>>,
    /// Simplified world land polygons: polygon -> rings -> (lon, lat).
    pub world_land: Vec<Vec<Vec<(f64, f64)>>>,
    pub relations: Vec<HistoryRel>,
    pub history_nodes: Vec<HistoryNodeGeo>,
}

#[derive(Deserialize)]
struct StarsFile {
    stars: Vec<RawStar>,
}

#[derive(Deserialize)]
struct RawStar {
    #[serde(default)]
    name: String,
    #[serde(rename = "visM")]
    vis_m: f64,
    ra: f64,
    dec: f64,
    #[serde(default)]
    d: Option<f64>,
    #[serde(default)]
    hd: Option<String>,
}

fn parse_ra_str(raw: &str) -> Option<f64> {
    let s = raw.trim();
    let h_pos = s.find('h')?;
    let hours: f64 = s[..h_pos].trim().parse().ok()?;
    let rest = &s[h_pos + 1..];
    let m_pos = rest.find('m');
    let (min_str, sec_str) = match m_pos {
        Some(i) => (&rest[..i], rest[i + 1..].trim().trim_end_matches('s')),
        None => (rest.trim_end_matches('s'), ""),
    };
    let minutes: f64 = if min_str.trim().is_empty() {
        0.0
    } else {
        min_str.trim().parse().ok()?
    };
    let seconds: f64 = if sec_str.is_empty() {
        0.0
    } else {
        sec_str.parse().ok()?
    };
    let v = hours + minutes / 60.0 + seconds / 3600.0;
    Some(v.rem_euclid(24.0))
}

fn parse_dec_str(raw: &str) -> Option<f64> {
    let cleaned = raw.trim().replace('\u{2212}', "-");
    if cleaned.is_empty() {
        return None;
    }
    let mut sign = 1.0;
    let mut s = cleaned.as_str();
    if let Some(rest) = s.strip_prefix('-') {
        sign = -1.0;
        s = rest;
    } else if let Some(rest) = s.strip_prefix('+') {
        s = rest;
    }
    let deg_pos = s.find('°')?;
    let degrees: f64 = s[..deg_pos].trim().parse().ok()?;
    let rest = s[deg_pos + '°'.len_utf8()..].trim();
    let rest = rest.replace('′', "'").replace('″', "\"");
    let (arcmin, arcsec) = if let Some(q) = rest.find('\'') {
        let m: f64 = rest[..q].trim().parse().ok()?;
        let sec_part = rest[q + 1..].trim().trim_end_matches('"');
        let sc: f64 = if sec_part.is_empty() {
            0.0
        } else {
            sec_part.parse().ok()?
        };
        (m, sc)
    } else if let Some(q) = rest.find('"') {
        let m: f64 = rest[..q].trim().parse().unwrap_or(0.0);
        (m, 0.0)
    } else if rest.is_empty() {
        (0.0, 0.0)
    } else {
        let m: f64 = rest.split_whitespace().next().unwrap_or("0").parse().ok()?;
        (m, 0.0)
    };
    Some(sign * (degrees + arcmin / 60.0 + arcsec / 3600.0))
}

fn parse_size_arcmin(raw: &str) -> Option<f64> {
    let cleaned = raw.trim();
    if cleaned.is_empty() {
        return None;
    }
    let primary = cleaned
        .split(|c| c == 'x' || c == '×' || c == 'X')
        .next()
        .unwrap_or(cleaned)
        .trim();
    let primary = primary.replace('″', "\"").replace('′', "'");
    if let Some(v) = primary.strip_suffix('"') {
        return v.trim().parse::<f64>().ok().map(|x| x / 60.0);
    }
    if let Some(v) = primary.strip_suffix('\'') {
        return v.trim().parse::<f64>().ok();
    }
    primary.parse::<f64>().ok()
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            in_quotes = true;
        } else if c == ',' {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    out.push(cur);
    out
}

fn normalize_type_key(raw_type: &str, catalog: &str) -> &'static str {
    let t = raw_type.trim();
    let lower = t.to_lowercase();
    if catalog == "FinestNGC" {
        match t {
            "PN" => return "Planetary Nebula",
            "OC" | "OCL" => return "Open Cluster",
            "GC" => return "Globular Cluster",
            "Gal" | "GAL" => return "Galaxy",
            "EN" | "E/RN" | "RN" | "EN+OC" => return "Nebula",
            "DS" => return "Double Star",
            _ => {}
        }
        if lower.contains("gal") {
            return "Galaxy";
        }
        if lower.contains("neb") {
            return "Nebula";
        }
        return "Deep-Sky Object";
    }
    // Messier catalog type strings
    if lower.contains("galaxy") {
        "Galaxy"
    } else if lower.contains("globular") {
        "Globular Cluster"
    } else if lower.contains("open cluster") {
        "Open Cluster"
    } else if lower.contains("planetary") {
        "Planetary Nebula"
    } else if lower.contains("supernova") {
        "Supernova Remnant"
    } else if lower.contains("nebula") {
        "Nebula"
    } else if lower.contains("double") || lower.contains("asterism") {
        "Asterism"
    } else {
        "Deep-Sky Object"
    }
}

fn parse_messier(csv: &str) -> Vec<Dso> {
    let mut out = Vec::new();
    for (idx, line) in csv.lines().enumerate() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || idx == 0 {
            continue;
        }
        let row = parse_csv_line(line);
        if row.len() < 8 {
            continue;
        }
        let id = row[0].trim().to_string();
        let ngc_raw = row[1].trim();
        let parts: Vec<&str> = ngc_raw.split_whitespace().collect();
        let common = if parts.len() > 2 {
            parts[2..].join(" ")
        } else {
            String::new()
        };
        let raw_type = row[2].trim().to_string();
        let constellation = row[3].trim().to_string();
        let Some(ra) = parse_ra_str(&row[4]) else {
            continue;
        };
        let Some(dec) = parse_dec_str(&row[5]) else {
            continue;
        };
        let mag = row[6].trim().parse::<f64>().ok();
        let size_arcmin = parse_size_arcmin(&row[7]);
        let dist_ly = row
            .get(8)
            .and_then(|s| s.trim().replace(',', "").parse::<f64>().ok());
        out.push(Dso {
            id,
            common,
            catalog: "Messier",
            type_key: normalize_type_key(&raw_type, "Messier"),
            raw_type,
            constellation,
            ra,
            dec,
            mag,
            size_arcmin,
            dist_ly,
        });
    }
    out
}

fn parse_finest(csv: &str) -> Vec<Dso> {
    let mut out = Vec::new();
    for line in csv.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() < 10 {
            continue;
        }
        let multi = parts.get(3).map(|s| s.trim()) == Some("+");
        let (ngc_idx, common_idx) = if multi { (2, 4) } else { (2, 3) };
        let cons_idx = if multi { 5 } else { 4 };
        let type_idx = if multi { 6 } else { 5 };
        let ra_idx = if multi { 7 } else { 6 };
        let dec_idx = if multi { 8 } else { 7 };
        let rest_idx = if multi { 9 } else { 8 };
        if parts.len() <= rest_idx {
            continue;
        }
        let mut ngc = parts[ngc_idx].trim().to_string();
        if multi {
            ngc.push('+');
        }
        let rest = parts[rest_idx..].join(",");
        let (before_notable, _notable) = match rest.rfind(',') {
            Some(i) => (&rest[..i], &rest[i + 1..]),
            None => (rest.as_str(), ""),
        };
        let (mag_str, size_str) = match before_notable.rfind(',') {
            Some(i) => (&before_notable[..i], &before_notable[i + 1..]),
            None => ("", before_notable),
        };
        let mag = {
            let s = mag_str.trim().replace(',', ".");
            if s.is_empty() {
                None
            } else {
                s.parse::<f64>().ok()
            }
        };
        let Some(ra) = parse_ra_str(parts[ra_idx]) else {
            continue;
        };
        let Some(dec) = parse_dec_str(parts[dec_idx]) else {
            continue;
        };
        let raw_type = parts[type_idx].trim().to_string();
        out.push(Dso {
            id: ngc,
            common: parts[common_idx].trim().to_string(),
            catalog: "FinestNGC",
            type_key: normalize_type_key(&raw_type, "FinestNGC"),
            raw_type,
            constellation: parts[cons_idx].trim().to_string(),
            ra,
            dec,
            mag,
            size_arcmin: parse_size_arcmin(size_str),
            dist_ly: None,
        });
    }
    out
}

fn parse_constellations_tsv(tsv: &str) -> Vec<ConstellationMeta> {
    let mut out = Vec::new();
    for line in tsv.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 3 {
            continue;
        }
        let name = cols[0].trim().to_string();
        let genitive = cols[2].trim();
        // IAU 3-letter id is derived from the genitive stem (cols[2] like "Andr")
        let id = if genitive.len() >= 3 {
            genitive[..3].to_uppercase()
        } else {
            cols[1].trim().to_uppercase()
        };
        out.push(ConstellationMeta { id, name });
    }
    out
}

fn parse_constellation_segments(csv: &str) -> Vec<ConstSeg> {
    let mut out = Vec::new();
    for line in csv.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let row = parse_csv_line(line);
        if row.len() < 5 {
            continue;
        }
        let id = row[0].trim().to_uppercase();
        // CSV columns are: constellation, dec0 (deg), ra0 (hours), dec1, ra1.
        let (Ok(dec0), Ok(ra0), Ok(dec1), Ok(ra1)) = (
            row[1].trim().parse::<f64>(),
            row[2].trim().parse::<f64>(),
            row[3].trim().parse::<f64>(),
            row[4].trim().parse::<f64>(),
        ) else {
            continue;
        };
        out.push(ConstSeg {
            id,
            ra0,
            dec0,
            ra1,
            dec1,
        });
    }
    out
}

fn parse_milkyway(text: &str) -> Vec<Vec<Vec<(f64, f64)>>> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let mut layers = Vec::new();
    let Some(features) = v.get("features").and_then(|f| f.as_array()) else {
        return layers;
    };
    for feat in features {
        let Some(coords) = feat
            .get("geometry")
            .and_then(|g| g.get("coordinates"))
            .and_then(|c| c.as_array())
        else {
            continue;
        };
        let mut rings = Vec::new();
        for poly in coords {
            let Some(poly_arr) = poly.as_array() else {
                continue;
            };
            for ring in poly_arr {
                let Some(ring_arr) = ring.as_array() else {
                    continue;
                };
                let mut pts = Vec::with_capacity(ring_arr.len());
                for pt in ring_arr {
                    let Some(arr) = pt.as_array() else { continue };
                    if arr.len() < 2 {
                        continue;
                    }
                    let (Some(lon), Some(dec)) = (arr[0].as_f64(), arr[1].as_f64()) else {
                        continue;
                    };
                    pts.push((((lon % 360.0) + 360.0) % 360.0 / 15.0, dec));
                }
                if pts.len() >= 3 {
                    rings.push(pts);
                }
            }
        }
        if !rings.is_empty() {
            layers.push(rings);
        }
    }
    layers
}

fn parse_world_land(text: &str) -> Vec<Vec<Vec<(f64, f64)>>> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let Some(polys) = v.get("polygons").and_then(|p| p.as_array()) else {
        return out;
    };
    for poly in polys {
        let Some(poly_arr) = poly.as_array() else {
            continue;
        };
        let mut rings = Vec::new();
        for ring in poly_arr {
            let Some(ring_arr) = ring.as_array() else {
                continue;
            };
            let mut pts = Vec::new();
            for pt in ring_arr {
                let Some(arr) = pt.as_array() else { continue };
                if arr.len() < 2 {
                    continue;
                }
                let (Some(lon), Some(lat)) = (arr[0].as_f64(), arr[1].as_f64()) else {
                    continue;
                };
                pts.push((lon, lat));
            }
            if pts.len() >= 3 {
                rings.push(pts);
            }
        }
        if !rings.is_empty() {
            out.push(rings);
        }
    }
    out
}

fn parse_history(text: &str) -> Option<(Vec<HistoryMeta>, Vec<HistoryRel>)> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let mut metas = Vec::new();
    if let Some(arr) = v.get("constellations").and_then(|c| c.as_array()) {
        for c in arr {
            let get = |k: &str| c.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
            metas.push(HistoryMeta {
                id: get("id"),
                name: get("name"),
                era: get("era"),
                year: get("year"),
                text: get("text"),
                ra: None,
                dec: None,
            });
        }
    }
    if let Some(arr) = v.get("characters").and_then(|c| c.as_array()) {
        for c in arr {
            let get = |k: &str| c.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
            metas.push(HistoryMeta {
                id: get("id"),
                name: get("name"),
                era: get("era"),
                year: get("year"),
                text: get("text"),
                ra: c.get("ra").and_then(|x| x.as_f64()),
                dec: c.get("dec").and_then(|x| x.as_f64()),
            });
        }
    }
    let mut rels = Vec::new();
    if let Some(arr) = v.get("relations").and_then(|c| c.as_array()) {
        for r in arr {
            let get = |k: &str| r.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
            rels.push(HistoryRel {
                from: get("from"),
                to: get("to"),
                kind: get("kind"),
                text: get("text"),
                directed: r.get("directed").and_then(|x| x.as_bool()).unwrap_or(false),
            });
        }
    }
    Some((metas, rels))
}

fn build_history_nodes(
    history: &[HistoryMeta],
    relations: &[HistoryRel],
    segments: &[ConstSeg],
) -> Vec<HistoryNodeGeo> {
    let mut groups: HashMap<String, Vec<(f64, f64)>> = HashMap::new();
    for seg in segments {
        groups
            .entry(seg.id.clone())
            .or_default()
            .push((seg.ra0, seg.dec0));
        groups
            .entry(seg.id.clone())
            .or_default()
            .push((seg.ra1, seg.dec1));
    }
    let mut degree: HashMap<String, usize> = HashMap::new();
    for rel in relations {
        *degree.entry(rel.from.clone()).or_default() += 1;
        *degree.entry(rel.to.clone()).or_default() += 1;
    }
    let mut out = Vec::new();
    for meta in history {
        if let (Some(ra), Some(dec)) = (meta.ra, meta.dec) {
            out.push(HistoryNodeGeo {
                id: meta.id.clone(),
                name: meta.name.clone(),
                era: meta.era.clone(),
                year: meta.year.clone(),
                text: meta.text.clone(),
                ra,
                dec,
                degree: degree.get(&meta.id).copied().unwrap_or(0),
            });
            continue;
        }
        let Some(points) = groups.get(&meta.id) else {
            continue;
        };
        let mut sx = 0.0;
        let mut sy = 0.0;
        let mut sz = 0.0;
        for (ra, dec) in points {
            let ra_r = ra * RA_TO_RAD;
            let dec_r = dec * DEG_TO_RAD;
            sx += dec_r.cos() * ra_r.cos();
            sy += dec_r.cos() * ra_r.sin();
            sz += dec_r.sin();
        }
        let len = (sx * sx + sy * sy + sz * sz).sqrt();
        if len < 1e-9 {
            continue;
        }
        let dec = (sz / len).clamp(-1.0, 1.0).asin() * RAD_TO_DEG;
        let ra = (sy.atan2(sx) * RAD_TO_DEG / 15.0).rem_euclid(24.0);
        out.push(HistoryNodeGeo {
            id: meta.id.clone(),
            name: meta.name.clone(),
            era: meta.era.clone(),
            year: meta.year.clone(),
            text: meta.text.clone(),
            ra,
            dec,
            degree: degree.get(&meta.id).copied().unwrap_or(0),
        });
    }
    out
}

pub fn parse_sky_data(
    stars_json: &str,
    constellations_tsv: &str,
    constellations_simple: &str,
    messier_csv: &str,
    finest_csv: &str,
    milkyway_json: &str,
    world_land_json: &str,
    history_json: &str,
) -> Result<SkyData, String> {
    let stars_file: StarsFile =
        serde_json::from_str(stars_json).map_err(|e| format!("stars.json: {e}"))?;
    let stars = stars_file
        .stars
        .into_iter()
        .map(|s| Star {
            name: s.name,
            vis_m: s.vis_m,
            ra: s.ra,
            dec: s.dec,
            dist: s.d,
            hd: s.hd.unwrap_or_default(),
        })
        .collect();
    let constellations = parse_constellations_tsv(constellations_tsv);
    let segments = parse_constellation_segments(constellations_simple);
    let mut dsos = parse_messier(messier_csv);
    dsos.extend(parse_finest(finest_csv));
    let milkyway = parse_milkyway(milkyway_json);
    let world_land = parse_world_land(world_land_json);
    let (history, relations) = parse_history(history_json).unwrap_or_default();
    let history_nodes = build_history_nodes(&history, &relations, &segments);
    Ok(SkyData {
        stars,
        segments,
        constellations,
        dsos,
        milkyway,
        world_land,
        relations,
        history_nodes,
    })
}

/// Load the embedded planisphere catalogs (stars, constellations, deep-sky
/// catalogs, Milky Way, world land and history data).
pub fn load_sky_data() -> Result<SkyData, String> {
    let stars = include_str!("../../../../../assets/mathviz/planisphere/stars.json");
    let tsv = include_str!("../../../../../assets/mathviz/planisphere/constellations.tsv");
    let simple = include_str!("../../../../../assets/mathviz/planisphere/constellationsSimple.csv");
    let messier = include_str!("../../../../../assets/mathviz/planisphere/MessierCatalog.csv");
    let finest = include_str!("../../../../../assets/mathviz/planisphere/FinestNGC.csv");
    let milkyway = include_str!("../../../../../assets/mathviz/planisphere/milkyway.json");
    let world = include_str!("../../../../../assets/mathviz/planisphere/worldLand.json");
    let history = include_str!("../../../../../assets/mathviz/planisphere/constellationsHistory.json");
    parse_sky_data(stars, tsv, simple, messier, finest, milkyway, world, history)
}

// ---------------------------------------------------------------------------
// Shared helpers for canvas + PDF rendering
// ---------------------------------------------------------------------------

/// Angle on the months ring for a given civil date (year, month 1..12, day, local hour).
pub fn date_ring_angle(
    year: i64,
    month: i64,
    day: i64,
    hour: f64,
    geom: &DiskGeom,
    rotation: f64,
) -> f64 {
    let sun_ra = approx_sun_ra_hours(year, month as u32, day as u32, hour);
    std::f64::consts::FRAC_PI_2 + geom.hemi_sign * sun_ra * RA_TO_RAD + rotation
}

/// Effective local solar hour (applies longitude offset from the timezone meridian).
pub fn effective_solar_hour(parts: (i64, u32, u32, u32, u32, u32, f64), longitude: Option<f64>) -> f64 {
    let civil = parts.3 as f64 + parts.4 as f64 / 60.0 + parts.5 as f64 / 3600.0;
    if let Some(lon) = longitude {
        let std_meridian = parts.6 / 4.0;
        let corr = (lon - std_meridian) / 15.0;
        (civil + corr).rem_euclid(24.0)
    } else {
        civil
    }
}

/// Compute the sky-disk rotation for a timestamp in local civil time.
pub fn rotation_for_timestamp(
    unix_ms: f64,
    geom: &DiskGeom,
    longitude: Option<f64>,
) -> (f64, (i64, u32, u32, u32, u32, u32, f64)) {
    let parts = utc_date_parts(unix_ms);
    let solar_hour = effective_solar_hour(parts, longitude);
    let civil = parts.3 as f64 + parts.4 as f64 / 60.0 + parts.5 as f64 / 3600.0;
    let sun_ra = approx_sun_ra_hours(parts.0, parts.1, parts.2, civil);
    let target = -std::f64::consts::FRAC_PI_2 - geom.hemi_sign * solar_hour * RA_TO_RAD;
    let base = std::f64::consts::FRAC_PI_2 + geom.hemi_sign * sun_ra * RA_TO_RAD;
    let rot = (target - base).rem_euclid(std::f64::consts::TAU);
    (rot, parts)
}

/// Sun RA hours for a civil timestamp (used for month ring ticks).
/// Convert a local wall-clock date/time to UTC ms via the browser timezone.
/// Days in a civil month.
pub fn days_in_month(year: i64, month: u32) -> u32 {
    let next_first = if month == 12 {
        days_from_civil(year + 1, 1, 1)
    } else {
        days_from_civil(year, month + 1, 1)
    };
    let this_first = days_from_civil(year, month, 1);
    (next_first - this_first) as u32
}

/// Comma-separated numeric formatter trimming trailing zeros.
/// Re-export helper for projecting a point to the disk ignoring declination clipping.
pub fn project_unclipped(ra: f64, dec: f64, geom: &DiskGeom, rotation: f64) -> (f64, f64) {
    let angle = std::f64::consts::FRAC_PI_2 + geom.hemi_sign * ra * RA_TO_RAD + rotation;
    let polar_dist = if geom.hemisphere == 'S' { 90.0 + dec } else { 90.0 - dec };
    let r = geom.radius * polar_dist / geom.dec_span_deg;
    (geom.cx + r * angle.cos(), geom.cy + r * angle.sin())
}

/// Standard projection wrapper.
pub fn project_point(ra: f64, dec: f64, geom: &DiskGeom, rotation: f64) -> Option<(f64, f64)> {
    project_to_disk(ra, dec, geom, rotation)
}

/// Build disk geometry for a viewport in CSS pixels.
pub fn disk_geometry(width: f64, height: f64, latitude: f64, padding: f64) -> DiskGeom {
    create_disk_geometry(width, height, latitude, padding)
}
