//! Low-precision geocentric solar system ephemeris (1800–2050) and planisphere
//! projection geometry.
//!
//! The planetary positions use NASA JPL Standish J2000 Keplerian elements; the
//! Moon uses truncated Meeus Ch. 47 periodic terms. Accuracy is well below a
//! planisphere pixel.

use std::f64::consts::PI;

pub const DEG_TO_RAD: f64 = PI / 180.0;
pub const RAD_TO_DEG: f64 = 180.0 / PI;
pub const RA_TO_RAD: f64 = PI * 2.0 / 24.0;
pub const RAD_TO_RA: f64 = 24.0 / (PI * 2.0);
pub const HALF_PI: f64 = PI * 0.5;
pub const TWO_PI: f64 = PI * 2.0;

#[inline]
pub fn normalize_radians(rad: f64) -> f64 {
    let mut r = rad % TWO_PI;
    if r < 0.0 {
        r += TWO_PI;
    }
    r
}

#[inline]
pub fn normalize_ra(ra: f64) -> f64 {
    let mut r = ra % 24.0;
    if r < 0.0 {
        r += 24.0;
    }
    r
}

pub fn wrap_deg_180(deg: f64) -> f64 {
    ((deg + 180.0) % 360.0 + 360.0) % 360.0 - 180.0
}

pub fn unix_ms_to_jd(ms: f64) -> f64 {
    ms / 86_400_000.0 + 2_440_587.5
}

pub fn date_to_julian_date(unix_ms: f64) -> f64 {
    unix_ms_to_jd(unix_ms)
}

fn solve_kepler(m_rad: f64, e: f64) -> f64 {
    let mut ecc_anom = m_rad + e * m_rad.sin();
    for _ in 0..10 {
        let d_e = (ecc_anom - e * ecc_anom.sin() - m_rad) / (1.0 - e * ecc_anom.cos());
        ecc_anom -= d_e;
        if d_e.abs() < 1e-11 {
            break;
        }
    }
    ecc_anom
}

#[derive(Clone, Copy)]
struct Elements {
    a: [f64; 2],
    e: [f64; 2],
    inc: [f64; 2],
    l: [f64; 2],
    w_bar: [f64; 2],
    omega: [f64; 2],
}

const EARTH: Elements = Elements {
    a: [1.00000261, 0.00000562],
    e: [0.01671123, -0.00004392],
    inc: [-0.00001531, -0.01294668],
    l: [100.46457166, 35999.37244981],
    w_bar: [102.93768193, 0.32327364],
    omega: [0.0, 0.0],
};
const MERCURY: Elements = Elements {
    a: [0.38709927, 0.00000037],
    e: [0.20563593, 0.00001906],
    inc: [7.00497902, -0.00594749],
    l: [252.25032350, 149472.67411175],
    w_bar: [77.45779628, 0.16047689],
    omega: [48.33076593, -0.12534081],
};
const VENUS: Elements = Elements {
    a: [0.72333566, 0.00000390],
    e: [0.00677672, -0.00004107],
    inc: [3.39467605, -0.00078890],
    l: [181.97909950, 58517.81538729],
    w_bar: [131.60246718, 0.00268329],
    omega: [76.67984255, -0.27769418],
};
const MARS: Elements = Elements {
    a: [1.52371034, 0.00001847],
    e: [0.09339410, 0.00007882],
    inc: [1.84969142, -0.00813131],
    l: [-4.55343205, 19140.30268499],
    w_bar: [-23.94362959, 0.44441088],
    omega: [49.55953891, -0.29257343],
};
const JUPITER: Elements = Elements {
    a: [5.20288700, -0.00011607],
    e: [0.04838624, -0.00013253],
    inc: [1.30439695, -0.00183714],
    l: [34.39644051, 3034.74612775],
    w_bar: [14.72847983, 0.21252668],
    omega: [100.47390909, 0.20469106],
};
const SATURN: Elements = Elements {
    a: [9.53667594, -0.00125060],
    e: [0.05386179, -0.00050991],
    inc: [2.48599187, 0.00193609],
    l: [49.95424423, 1222.49362201],
    w_bar: [92.59887831, -0.41897216],
    omega: [113.66242448, -0.28867794],
};
const URANUS: Elements = Elements {
    a: [19.18916464, -0.00196176],
    e: [0.04725744, -0.00004397],
    inc: [0.77263783, -0.00242939],
    l: [313.23810451, 428.48202785],
    w_bar: [170.95427630, 0.40805281],
    omega: [74.01692503, 0.04240589],
};
const NEPTUNE: Elements = Elements {
    a: [30.06992276, 0.00026291],
    e: [0.00859048, 0.00005105],
    inc: [1.77004347, 0.00035372],
    l: [-55.12002969, 218.45945325],
    w_bar: [44.96476227, -0.32241464],
    omega: [131.78422574, -0.00508664],
};
const PLUTO: Elements = Elements {
    a: [39.48168677, -0.00076912],
    e: [0.24880766, 0.00006465],
    inc: [17.14175, 11.07 / 3600.0],
    l: [238.92881, 522747.90 / 3600.0],
    w_bar: [224.06676, -132.25 / 3600.0],
    omega: [110.30347, -37.33 / 3600.0],
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
}

fn heliocentric(el: &Elements, t: f64) -> Vec3 {
    let a = el.a[0] + el.a[1] * t;
    let e = el.e[0] + el.e[1] * t;
    let inc = (el.inc[0] + el.inc[1] * t) * DEG_TO_RAD;
    let l = el.l[0] + el.l[1] * t;
    let w_bar_deg = el.w_bar[0] + el.w_bar[1] * t;
    let omega_deg = el.omega[0] + el.omega[1] * t;
    let omega = omega_deg * DEG_TO_RAD;
    let w_arg = (w_bar_deg - omega_deg) * DEG_TO_RAD;
    let m = wrap_deg_180(l - w_bar_deg) * DEG_TO_RAD;
    let ecc = solve_kepler(m, e);
    let x_prime = a * (ecc.cos() - e);
    let y_prime = a * (1.0 - e * e).sqrt() * ecc.sin();
    let (cos_w, sin_w) = (w_arg.cos(), w_arg.sin());
    let (cos_o, sin_o) = (omega.cos(), omega.sin());
    let (cos_i, sin_i) = (inc.cos(), inc.sin());
    let x = (cos_w * cos_o - sin_w * sin_o * cos_i) * x_prime
        + (-sin_w * cos_o - cos_w * sin_o * cos_i) * y_prime;
    let y = (cos_w * sin_o + sin_w * cos_o * cos_i) * x_prime
        + (-sin_w * sin_o + cos_w * cos_o * cos_i) * y_prime;
    let z = (sin_w * sin_i) * x_prime + (cos_w * sin_i) * y_prime;
    Vec3 {
        x,
        y,
        z,
        r: (x * x + y * y + z * z).sqrt(),
    }
}

const OBLIQUITY_J2000_RAD: f64 = 23.43928 * DEG_TO_RAD;

fn obliquity() -> (f64, f64) {
    (OBLIQUITY_J2000_RAD.cos(), OBLIQUITY_J2000_RAD.sin())
}

#[derive(Debug, Clone)]
pub struct SolarBody {
    pub id: String,
    pub name: String,
    pub symbol: &'static str,
    pub kind: &'static str,
    pub common_name: String,
    pub ra: f64,
    pub dec: f64,
    pub mag: f64,
    pub ecliptic_lon_deg: f64,
    pub distance_au: f64,
    pub retrograde: bool,
    pub illumination: Option<f64>,
    pub phase_name: Option<String>,
    pub age_days: Option<f64>,
    pub dark_color: &'static str,
    pub light_color: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct LunarNode {
    pub ra: f64,
    pub dec: f64,
}

#[derive(Debug, Clone)]
pub struct SolarSystem {
    pub sun: SolarBody,
    pub moon: SolarBody,
    pub planets: Vec<SolarBody>,
    pub north_node: LunarNode,
    pub south_node: LunarNode,
}

fn estimate_visual_magnitude(id: &str, h: f64, r_au: f64, delta_au: f64, phase_deg: f64) -> f64 {
    let base = h + 5.0 * (r_au * delta_au).log10();
    let i = phase_deg;
    match id {
        "Mercury" => base + 0.038 * i - 0.000273 * i * i + 2e-6 * i * i * i,
        "Venus" => base + 0.0009 * i + 0.000239 * i * i - 6.5e-7 * i * i * i,
        "Mars" => base + 0.016 * i,
        "Jupiter" => base + 0.005 * i,
        "Saturn" => base + 0.044 * i,
        _ => base,
    }
}

struct PlanetMeta {
    id: &'static str,
    name: &'static str,
    symbol: &'static str,
    kind: &'static str,
    common_name: &'static str,
    h: f64,
    dark: &'static str,
    light: &'static str,
    el: Elements,
}

fn planet_metas() -> [PlanetMeta; 8] {
    [
        PlanetMeta {
            id: "Mercury",
            name: "Mercury",
            symbol: "☿",
            kind: "Planet",
            common_name: "Naked-eye planet",
            h: -0.60,
            dark: "#c8ced8",
            light: "#525c6b",
            el: MERCURY,
        },
        PlanetMeta {
            id: "Venus",
            name: "Venus",
            symbol: "♀",
            kind: "Planet",
            common_name: "Naked-eye planet",
            h: -4.40,
            dark: "#f7eed4",
            light: "#8f6f22",
            el: VENUS,
        },
        PlanetMeta {
            id: "Mars",
            name: "Mars",
            symbol: "♂",
            kind: "Planet",
            common_name: "Naked-eye planet",
            h: -1.52,
            dark: "#e6835c",
            light: "#b84321",
            el: MARS,
        },
        PlanetMeta {
            id: "Jupiter",
            name: "Jupiter",
            symbol: "♃",
            kind: "Planet",
            common_name: "Naked-eye planet",
            h: -9.40,
            dark: "#e8c892",
            light: "#8c6428",
            el: JUPITER,
        },
        PlanetMeta {
            id: "Saturn",
            name: "Saturn",
            symbol: "♄",
            kind: "Planet",
            common_name: "Naked-eye planet",
            h: -8.95,
            dark: "#dfd09e",
            light: "#7e6b32",
            el: SATURN,
        },
        PlanetMeta {
            id: "Uranus",
            name: "Uranus",
            symbol: "♅",
            kind: "Planet",
            common_name: "Ice giant",
            h: -7.19,
            dark: "#88d4e0",
            light: "#267c8a",
            el: URANUS,
        },
        PlanetMeta {
            id: "Neptune",
            name: "Neptune",
            symbol: "♆",
            kind: "Planet",
            common_name: "Ice giant",
            h: -6.87,
            dark: "#7ea4f0",
            light: "#2b529e",
            el: NEPTUNE,
        },
        PlanetMeta {
            id: "Pluto",
            name: "Pluto",
            symbol: "♇",
            kind: "Dwarf Planet",
            common_name: "Dwarf planet",
            h: -0.70,
            dark: "#c8b3c2",
            light: "#6e4e68",
            el: PLUTO,
        },
    ]
}

fn compute_sun(earth: &Vec3) -> SolarBody {
    let (cos_eps, sin_eps) = obliquity();
    let xg = -earth.x;
    let yg = -earth.y;
    let zg = -earth.z;
    let delta = earth.r;
    let x_eq = xg;
    let y_eq = yg * cos_eps - zg * sin_eps;
    let z_eq = yg * sin_eps + zg * cos_eps;
    let ra = normalize_ra(y_eq.atan2(x_eq) * RAD_TO_RA);
    let dec = (z_eq / delta).clamp(-1.0, 1.0).asin() * RAD_TO_DEG;
    let ecliptic_lon_deg = ((yg.atan2(xg) * RAD_TO_DEG) % 360.0 + 360.0) % 360.0;
    SolarBody {
        id: "SOLAR-Sun".to_string(),
        name: "Sun".to_string(),
        symbol: "☉",
        kind: "Sun",
        common_name: "G2V main-sequence star".to_string(),
        ra,
        dec,
        mag: -26.74,
        ecliptic_lon_deg,
        distance_au: delta,
        retrograde: false,
        illumination: None,
        phase_name: None,
        age_days: None,
        dark_color: "#f7cf54",
        light_color: "#c47d0e",
    }
}

fn lunar_phase_name(phase_fraction: f64) -> &'static str {
    let idx = (((phase_fraction + 1.0 / 16.0) % 1.0) * 8.0).floor() as i32;
    const NAMES: [&str; 8] = [
        "New Moon",
        "Waxing Crescent",
        "First Quarter",
        "Waxing Gibbous",
        "Full Moon",
        "Waning Gibbous",
        "Last Quarter",
        "Waning Crescent",
    ];
    NAMES[(idx.rem_euclid(8)) as usize]
}

fn compute_moon_at(t: f64, sun: &SolarBody) -> (SolarBody, f64) {
    let (cos_eps, sin_eps) = obliquity();
    let l0 = 218.3164477 + 481267.88123421 * t - 0.0015786 * t * t;
    let d = 297.8501921 + 445267.1114034 * t - 0.0018819 * t * t;
    let m = 357.5291092 + 35999.0502909 * t - 0.0001536 * t * t;
    let mp = 134.9633964 + 477198.8675055 * t + 0.0087414 * t * t;
    let f = 93.2720950 + 483202.0175233 * t - 0.0036539 * t * t;
    let dr = wrap_deg_180(d) * DEG_TO_RAD;
    let mr = wrap_deg_180(m) * DEG_TO_RAD;
    let mpr = wrap_deg_180(mp) * DEG_TO_RAD;
    let fr = wrap_deg_180(f) * DEG_TO_RAD;
    let lon_of_date = l0
        + 6.288774 * mpr.sin()
        + 1.274027 * (2.0 * dr - mpr).sin()
        + 0.658314 * (2.0 * dr).sin()
        + 0.213618 * (2.0 * mpr).sin()
        - 0.185116 * mr.sin()
        - 0.114332 * (2.0 * fr).sin()
        + 0.058793 * (2.0 * dr - 2.0 * mpr).sin()
        + 0.057066 * (2.0 * dr - mr - mpr).sin()
        + 0.053322 * (2.0 * dr + mpr).sin()
        + 0.045758 * (2.0 * dr - mr).sin()
        - 0.040923 * (mr - mpr).sin()
        - 0.034720 * dr.sin()
        - 0.030383 * (mr + mpr).sin();
    let lat_deg = 5.128122 * fr.sin()
        + 0.280602 * (mpr + fr).sin()
        + 0.277693 * (mpr - fr).sin()
        + 0.173237 * (2.0 * dr - fr).sin()
        + 0.055413 * (2.0 * dr - mpr + fr).sin()
        + 0.046271 * (2.0 * dr - mpr - fr).sin()
        + 0.032573 * (2.0 * dr + fr).sin()
        + 0.017198 * (2.0 * mpr + fr).sin();
    let distance_km = 385000.56
        - 20905.355 * mpr.cos()
        - 3699.111 * (2.0 * dr - mpr).cos()
        - 2955.968 * (2.0 * dr).cos()
        - 569.925 * (2.0 * mpr).cos();
    let lon_j2000_deg = ((lon_of_date - 1.396971 * t) % 360.0 + 360.0) % 360.0;
    let lon_rad = lon_j2000_deg * DEG_TO_RAD;
    let lat_rad = lat_deg * DEG_TO_RAD;
    let x_ecl = lat_rad.cos() * lon_rad.cos();
    let y_ecl = lat_rad.cos() * lon_rad.sin();
    let z_ecl = lat_rad.sin();
    let x_eq = x_ecl;
    let y_eq = y_ecl * cos_eps - z_ecl * sin_eps;
    let z_eq = y_ecl * sin_eps + z_ecl * cos_eps;
    let ra = normalize_ra(y_eq.atan2(x_eq) * RAD_TO_RA);
    let dec = z_eq.clamp(-1.0, 1.0).asin() * RAD_TO_DEG;

    let sun_ra_rad = sun.ra * 15.0 * DEG_TO_RAD;
    let sun_dec_rad = sun.dec * DEG_TO_RAD;
    let sx = sun_dec_rad.cos() * sun_ra_rad.cos();
    let sy = sun_dec_rad.cos() * sun_ra_rad.sin();
    let sz = sun_dec_rad.sin();
    let cos_elong = (x_eq * sx + y_eq * sy + z_eq * sz).clamp(-1.0, 1.0);
    let elongation_deg = cos_elong.acos() * RAD_TO_DEG;
    let illumination = (1.0 - cos_elong) * 0.5;
    let delta_lon_deg = ((lon_j2000_deg - sun.ecliptic_lon_deg) % 360.0 + 360.0) % 360.0;
    let phase_fraction = delta_lon_deg / 360.0;
    let age_days = phase_fraction * 29.53058867;
    let phase_name = lunar_phase_name(phase_fraction);
    let seleno_phase = 180.0 - elongation_deg;
    let mag = -12.73 + 0.026 * seleno_phase + 4e-9 * seleno_phase.powi(4);

    let body = SolarBody {
        id: "SOLAR-Moon".to_string(),
        name: "Moon".to_string(),
        symbol: "☾",
        kind: "Moon",
        common_name: phase_name.to_string(),
        ra,
        dec,
        mag,
        ecliptic_lon_deg: lon_j2000_deg,
        distance_au: distance_km / 149_597_870.7,
        retrograde: false,
        illumination: Some(illumination),
        phase_name: Some(phase_name.to_string()),
        age_days: Some(age_days),
        dark_color: "#e6ecf5",
        light_color: "#333d4d",
    };
    (body, distance_km)
}

fn apply_topocentric_moon_parallax(
    moon: &mut SolarBody,
    sun: &SolarBody,
    jd: f64,
    t: f64,
    lat_deg: f64,
    lon_deg: f64,
) {
    const EARTH_EQUATORIAL_RADIUS_KM: f64 = 6378.137;
    const EARTH_FLATTENING: f64 = 1.0 / 298.257223563;
    let distance_km = moon.distance_au * 149_597_870.7;
    let gmst_deg = 280.46061837 + 360.98564736629 * (jd - 2451545.0) + 0.000387933 * t * t
        - (t * t * t) / 38_710_000.0;
    let lst_rad = (gmst_deg + lon_deg) * DEG_TO_RAD;
    let lat_rad = lat_deg * DEG_TO_RAD;
    let u = ((1.0 - EARTH_FLATTENING) * lat_rad.tan()).atan();
    let rho_cos_phi = u.cos();
    let rho_sin_phi = (1.0 - EARTH_FLATTENING) * u.sin();
    let ox = rho_cos_phi * lst_rad.cos();
    let oy = rho_cos_phi * lst_rad.sin();
    let oz = rho_sin_phi;
    let r_re = distance_km / EARTH_EQUATORIAL_RADIUS_KM;
    let m_ra = moon.ra * 15.0 * DEG_TO_RAD;
    let m_dec = moon.dec * DEG_TO_RAD;
    let tx = r_re * m_dec.cos() * m_ra.cos() - ox;
    let ty = r_re * m_dec.cos() * m_ra.sin() - oy;
    let tz = r_re * m_dec.sin() - oz;
    let td_re = (tx * tx + ty * ty + tz * tz).sqrt();
    let ra = normalize_ra(ty.atan2(tx) * RAD_TO_RA);
    let dec = (tz / td_re).clamp(-1.0, 1.0).asin() * RAD_TO_DEG;
    let sun_ra_rad = sun.ra * 15.0 * DEG_TO_RAD;
    let sun_dec_rad = sun.dec * DEG_TO_RAD;
    let sx = sun_dec_rad.cos() * sun_ra_rad.cos();
    let sy = sun_dec_rad.cos() * sun_ra_rad.sin();
    let sz = sun_dec_rad.sin();
    let cos_elong = ((tx * sx + ty * sy + tz * sz) / td_re).clamp(-1.0, 1.0);
    moon.ra = ra;
    moon.dec = dec;
    moon.distance_au = (td_re * EARTH_EQUATORIAL_RADIUS_KM) / 149_597_870.7;
    let _ = cos_elong;
}

fn compute_planets_from_earth(earth: &Vec3, t: f64, unix_ms: f64) -> Vec<SolarBody> {
    let (cos_eps, sin_eps) = obliquity();
    let metas = planet_metas();
    let mut out = Vec::with_capacity(metas.len());
    for meta in metas.iter() {
        let p = heliocentric(&meta.el, t);
        let xg = p.x - earth.x;
        let yg = p.y - earth.y;
        let zg = p.z - earth.z;
        let delta = (xg * xg + yg * yg + zg * zg).sqrt();
        let x_eq = xg;
        let y_eq = yg * cos_eps - zg * sin_eps;
        let z_eq = yg * sin_eps + zg * cos_eps;
        let ra = normalize_ra(y_eq.atan2(x_eq) * RAD_TO_RA);
        let dec = (z_eq / delta).clamp(-1.0, 1.0).asin() * RAD_TO_DEG;
        let ecliptic_lon_deg = ((yg.atan2(xg) * RAD_TO_DEG) % 360.0 + 360.0) % 360.0;
        let cos_phase = ((p.r * p.r + delta * delta - earth.r * earth.r) / (2.0 * p.r * delta))
            .clamp(-1.0, 1.0);
        let phase_deg = cos_phase.acos() * RAD_TO_DEG;
        let mag = estimate_visual_magnitude(meta.id, meta.h, p.r, delta, phase_deg);

        // Retrograde check: ecliptic longitude decreasing over time?
        let before = heliocentric(&meta.el, t - 1.0 / 36525.0);
        let xg0 = before.x - earth.x;
        let yg0 = before.y - earth.y;
        let lon0 = yg0.atan2(xg0).to_degrees();
        let after = heliocentric(&meta.el, t + 1.0 / 36525.0);
        let xg1 = after.x - earth.x;
        let yg1 = after.y - earth.y;
        let lon1 = yg1.atan2(xg1).to_degrees();
        let dl = wrap_deg_180(lon1 - lon0);
        let _ = unix_ms;
        out.push(SolarBody {
            id: format!("PLANET-{}", meta.id),
            name: meta.name.to_string(),
            symbol: meta.symbol,
            kind: meta.kind,
            common_name: meta.common_name.to_string(),
            ra,
            dec,
            mag,
            ecliptic_lon_deg,
            distance_au: delta,
            retrograde: dl < 0.0,
            illumination: Some((1.0 + phase_deg.to_radians().cos()) * 0.5),
            phase_name: None,
            age_days: None,
            dark_color: meta.dark,
            light_color: meta.light,
        });
    }
    out
}

fn compute_lunar_nodes(t: f64) -> (LunarNode, LunarNode) {
    let (cos_eps, sin_eps) = obliquity();
    let omega_of_date =
        ((125.0445479 - 1934.1362891 * t + 0.0020754 * t * t + (t * t * t) / 467441.0
            - (t * t * t * t) / 60_616_000.0)
            % 360.0
            + 360.0)
            % 360.0;
    let lon_j2000 = ((omega_of_date - 1.396971 * t) % 360.0 + 360.0) % 360.0;
    let lon_rad = lon_j2000 * DEG_TO_RAD;
    let x_eq = lon_rad.cos();
    let y_eq = lon_rad.sin() * cos_eps;
    let z_eq = lon_rad.sin() * sin_eps;
    let ra = normalize_ra(y_eq.atan2(x_eq) * RAD_TO_RA);
    let dec = z_eq.clamp(-1.0, 1.0).asin() * RAD_TO_DEG;
    (
        LunarNode { ra, dec },
        LunarNode {
            ra: normalize_ra(ra + 12.0),
            dec: -dec,
        },
    )
}

/// Compute the Sun, topocentric Moon, all planets + Pluto and lunar nodes.
pub fn compute_solar_system(unix_ms: f64, observer: Option<(f64, f64)>) -> SolarSystem {
    let jd = date_to_julian_date(unix_ms);
    let t = (jd - 2451545.0) / 36525.0;
    let earth = heliocentric(&EARTH, t);
    let sun = compute_sun(&earth);
    let (mut moon, _dist) = compute_moon_at(t, &sun);
    if let Some((lat, lon)) = observer {
        if lat.is_finite()
            && lon.is_finite()
            && (-90.0..=90.0).contains(&lat)
            && (-180.0..=180.0).contains(&lon)
        {
            apply_topocentric_moon_parallax(&mut moon, &sun, jd, t, lat, lon);
        }
    }
    let planets = compute_planets_from_earth(&earth, t, unix_ms);
    let (north_node, south_node) = compute_lunar_nodes(t);
    SolarSystem {
        sun,
        moon,
        planets,
        north_node,
        south_node,
    }
}

/// Decimal year from a UTC timestamp.
pub fn decimal_year_from_unix_ms(unix_ms: f64) -> f64 {
    let year = 1970.0 + (unix_ms / (365.2425 * 86_400_000.0)).floor();
    let y = year as i64;
    let start = unix_ms_from_utc(y, 1, 1, 0.0);
    let end = unix_ms_from_utc(y + 1, 1, 1, 0.0);
    y as f64 + (unix_ms - start) / (end - start)
}

/// Days from 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's algorithm).
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as i64;
    let m = month as i64;
    let d = day as i64;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Convert UTC civil date-time to milliseconds since Unix epoch.
pub fn unix_ms_from_utc(year: i64, month: u32, day: u32, hours: f64) -> f64 {
    let days = days_from_civil(year, month, day);
    days as f64 * 86_400_000.0 + hours * 3_600_000.0
}

/// Approximate solar RA in hours [0, 24) for a local civil date-time.
pub fn approx_sun_ra_hours(civil_year: i64, month: u32, day: u32, hour: f64) -> f64 {
    let ms = unix_ms_from_utc(civil_year, month, day, hour);
    let dec_year = decimal_year_from_unix_ms(ms);
    let equinox_ms = unix_ms_from_utc(civil_year, 3, 20, 12.0);
    let equinox_dec = decimal_year_from_unix_ms(equinox_ms);
    normalize_ra((dec_year - equinox_dec) * 24.0)
}

// ---------------------------------------------------------------------------
// Planisphere geometry
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct DiskGeom {
    pub cx: f64,
    pub cy: f64,
    pub radius: f64,
    pub hours_inner_radius: f64,
    pub hours_outer_radius: f64,
    pub months_inner_radius: f64,
    pub months_outer_radius: f64,
    pub latitude_deg: f64,
    pub hemisphere: char,
    pub hemi_sign: f64,
    pub pole_dec_deg: f64,
    pub edge_dec_deg: f64,
    pub min_dec_deg: f64,
    pub max_dec_deg: f64,
    pub dec_span_deg: f64,
    pub equator_radius: f64,
}

pub fn create_disk_geometry(
    width: f64,
    height: f64,
    latitude_deg: f64,
    padding_px: f64,
) -> DiskGeom {
    let lat = latitude_deg.clamp(-90.0, 90.0);
    let is_south = lat < 0.0;
    let hemi_sign = if is_south { -1.0 } else { 1.0 };
    let pole_dec_deg = if is_south { -90.0 } else { 90.0 };
    let dec_extra_deg = 90.0 - lat.abs() + 2.0;
    let edge_dec_deg = if is_south {
        (90.0f64).min(dec_extra_deg)
    } else {
        (-90.0f64).max(-dec_extra_deg)
    };
    let min_dec_deg = if is_south { -90.0 } else { edge_dec_deg };
    let max_dec_deg = if is_south { edge_dec_deg } else { 90.0 };
    let dec_span_deg = max_dec_deg - min_dec_deg;
    let outer_radius = (width.min(height) * 0.5 - padding_px).max(80.0);
    let months_band = (outer_radius * 0.095).clamp(24.0, 34.0);
    let hours_band = (outer_radius * 0.08).clamp(20.0, 28.0);
    let months_outer_radius = outer_radius;
    let months_inner_radius = months_outer_radius - months_band;
    let hours_outer_radius = months_inner_radius;
    let hours_inner_radius = hours_outer_radius - hours_band;
    let radius = hours_inner_radius.max(20.0);
    let equator_radius = radius * 90.0 / dec_span_deg;
    DiskGeom {
        cx: width * 0.5,
        cy: height * 0.5,
        radius,
        hours_inner_radius,
        hours_outer_radius,
        months_inner_radius,
        months_outer_radius,
        latitude_deg: lat,
        hemisphere: if is_south { 'S' } else { 'N' },
        hemi_sign,
        pole_dec_deg,
        edge_dec_deg,
        min_dec_deg,
        max_dec_deg,
        dec_span_deg,
        equator_radius,
    }
}

pub fn hour_to_ring_angle(hour: f64, geom: &DiskGeom) -> f64 {
    -HALF_PI - geom.hemi_sign * hour * RA_TO_RAD
}

pub fn date_to_ring_angle(sun_ra_hours: f64, geom: &DiskGeom, rotation_rad: f64) -> f64 {
    HALF_PI + geom.hemi_sign * sun_ra_hours * RA_TO_RAD + rotation_rad
}

pub fn rotation_for_datetime(sun_ra_hours: f64, solar_hour: f64, geom: &DiskGeom) -> f64 {
    let target = hour_to_ring_angle(solar_hour, geom);
    let base = date_to_ring_angle(sun_ra_hours, geom, 0.0);
    normalize_radians(target - base)
}

pub fn lst_from_rotation(rotation_rad: f64, geom: &DiskGeom) -> f64 {
    normalize_ra((-geom.hemi_sign * rotation_rad) * RAD_TO_RA)
}

pub fn is_point_on_months_ring(x: f64, y: f64, geom: &DiskGeom, outer_slack: f64) -> bool {
    let r = ((x - geom.cx).powi(2) + (y - geom.cy).powi(2)).sqrt();
    r >= geom.months_inner_radius && r <= geom.months_outer_radius + outer_slack
}

pub fn project_to_disk_unclipped(
    ra: f64,
    dec: f64,
    geom: &DiskGeom,
    rotation_rad: f64,
) -> (f64, f64, f64) {
    let angle = HALF_PI + geom.hemi_sign * ra * RA_TO_RAD + rotation_rad;
    let polar_dist = if geom.hemisphere == 'S' {
        90.0 + dec
    } else {
        90.0 - dec
    };
    let r = geom.radius * polar_dist / geom.dec_span_deg;
    (geom.cx + r * angle.cos(), geom.cy + r * angle.sin(), r)
}

pub fn project_to_disk(
    ra: f64,
    dec: f64,
    geom: &DiskGeom,
    rotation_rad: f64,
) -> Option<(f64, f64)> {
    if dec < geom.min_dec_deg || dec > geom.max_dec_deg {
        return None;
    }
    let (x, y, _) = project_to_disk_unclipped(ra, dec, geom, rotation_rad);
    Some((x, y))
}

pub fn inverse_from_disk(x: f64, y: f64, geom: &DiskGeom, rotation_rad: f64) -> Option<(f64, f64)> {
    let dx = x - geom.cx;
    let dy = y - geom.cy;
    let r = (dx * dx + dy * dy).sqrt();
    if r > geom.radius {
        return None;
    }
    let polar_dist = r * geom.dec_span_deg / geom.radius;
    let dec = if geom.hemisphere == 'S' {
        -90.0 + polar_dist
    } else {
        90.0 - polar_dist
    };
    if r == 0.0 {
        return Some((0.0, dec));
    }
    let raw_angle = dy.atan2(dx);
    let ra = normalize_ra(geom.hemi_sign * (raw_angle - rotation_rad - HALF_PI) * RAD_TO_RA);
    Some((ra, dec))
}

pub fn declination_radius(dec_deg: f64, geom: &DiskGeom) -> Option<f64> {
    if dec_deg < geom.min_dec_deg || dec_deg > geom.max_dec_deg {
        return None;
    }
    let polar_dist = if geom.hemisphere == 'S' {
        90.0 + dec_deg
    } else {
        90.0 - dec_deg
    };
    Some(geom.radius * polar_dist / geom.dec_span_deg)
}

/// Point on the local horizon (alt = 0) at hour angle HA.
fn horizon_point_at_ha(ha_rad: f64, geom: &DiskGeom, sin_lat_abs: f64, cos_lat: f64) -> (f64, f64) {
    let is_south = geom.hemisphere == 'S';
    let num = if is_south { 1.0 } else { -1.0 } * cos_lat * ha_rad.cos();
    let dec = num.atan2(sin_lat_abs) * RAD_TO_DEG;
    let angle = HALF_PI - geom.hemi_sign * ha_rad;
    let polar_dist = if is_south { 90.0 + dec } else { 90.0 - dec };
    let r = geom.radius * polar_dist / geom.dec_span_deg;
    (geom.cx + r * angle.cos(), geom.cy + r * angle.sin())
}

/// Project local horizontal coordinates (alt, az in degrees; az 0=N, 90=E) to the fixed disk frame.
pub fn project_alt_az_to_fixed_disk(alt_deg: f64, az_deg: f64, geom: &DiskGeom) -> (f64, f64) {
    let alt = alt_deg * DEG_TO_RAD;
    let az = az_deg * DEG_TO_RAD;
    let lat = geom.latitude_deg * DEG_TO_RAD;
    let sin_dec = (alt.sin() * lat.sin() + alt.cos() * lat.cos() * az.cos()).clamp(-1.0, 1.0);
    let dec = sin_dec.asin() * RAD_TO_DEG;
    let ha =
        (-alt.cos() * az.sin()).atan2(alt.sin() * lat.cos() - alt.cos() * lat.sin() * az.cos());
    let screen_angle = HALF_PI - geom.hemi_sign * ha;
    let polar_dist = if geom.hemisphere == 'S' {
        90.0 + dec
    } else {
        90.0 - dec
    };
    let r = geom.radius * polar_dist / geom.dec_span_deg;
    (
        geom.cx + r * screen_angle.cos(),
        geom.cy + r * screen_angle.sin(),
    )
}

#[derive(Debug, Clone)]
pub struct HorizonWindow {
    pub polygon: Vec<(f64, f64)>,
    pub zenith: (f64, f64),
    pub cardinals: Vec<(char, f64, f64)>,
}

pub fn compute_horizon_window(geom: &DiskGeom, segments: usize) -> HorizonWindow {
    let mut polygon = Vec::new();
    let near_equator = geom.latitude_deg.abs() < 1e-4;
    let at_pole = geom.latitude_deg.abs() > 89.5;
    if near_equator {
        let steps = segments.max(90);
        for i in 0..=steps {
            let a = (i as f64 / steps as f64) * PI;
            polygon.push((
                geom.cx + geom.radius * a.cos(),
                geom.cy + geom.radius * a.sin(),
            ));
        }
    } else {
        let lat_rad = geom.latitude_deg * DEG_TO_RAD;
        let sin_lat_abs = lat_rad.sin().abs();
        let cos_lat = lat_rad.cos();
        let steps = segments.max(120);
        for i in 0..steps {
            let ha = i as f64 / steps as f64 * TWO_PI;
            polygon.push(horizon_point_at_ha(ha, geom, sin_lat_abs, cos_lat));
        }
    }
    let zenith = if near_equator {
        (geom.cx, geom.cy + geom.equator_radius)
    } else {
        project_alt_az_to_fixed_disk(90.0, 0.0, geom)
    };
    let mut cardinals = Vec::new();
    if !at_pole {
        for (label, az) in [('N', 0.0), ('E', 90.0), ('S', 180.0), ('W', 270.0)] {
            let (x, y) = if near_equator {
                match label {
                    'N' => (geom.cx, geom.cy),
                    'E' => (geom.cx - geom.equator_radius, geom.cy),
                    'S' => (geom.cx, geom.cy + geom.radius),
                    _ => (geom.cx + geom.equator_radius, geom.cy),
                }
            } else {
                project_alt_az_to_fixed_disk(0.0, az, geom)
            };
            cardinals.push((label, x, y));
        }
    }
    HorizonWindow {
        polygon,
        zenith,
        cardinals,
    }
}

/// Solar altitude in degrees for a solar declination and local solar hour.
pub fn compute_solar_altitude_deg(lat_deg: f64, sun_dec_deg: f64, solar_hour: f64) -> f64 {
    let lat = lat_deg * DEG_TO_RAD;
    let dec = sun_dec_deg * DEG_TO_RAD;
    let ha = (solar_hour - 12.0) * 15.0 * DEG_TO_RAD;
    let sin_alt = lat.sin() * dec.sin() + lat.cos() * dec.cos() * ha.cos();
    sin_alt.clamp(-1.0, 1.0).asin() * RAD_TO_DEG
}

pub fn format_ra(ra_hours: f64) -> String {
    let ra = normalize_ra(ra_hours);
    let h = ra.floor() as i32;
    let m = ((ra - h as f64) * 60.0).floor() as i32;
    format!("{:02}h{:02}m", h, m)
}

pub fn format_dec(dec_deg: f64) -> String {
    let sign = if dec_deg >= 0.0 { '+' } else { '-' };
    let d = dec_deg.abs().floor() as i32;
    let m = ((dec_deg.abs() - d as f64) * 60.0).floor() as i32;
    format!("{}{}°{}'", sign, d, m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_sun_position_j2000() {
        // 2000-01-01 12:00 UTC (JD 2451545.0): Sun RA ~18h41m, Dec ~-23.0
        let sys = compute_solar_system(946_728_000_000.0, None);
        assert!((sys.sun.ra - 18.75).abs() < 0.05, "ra {}", sys.sun.ra);
        assert!((sys.sun.dec + 23.04).abs() < 0.1, "dec {}", sys.sun.dec);
        assert_eq!(sys.planets.len(), 8);
        // Moon phase fraction in [0,1]
        let moon = &sys.moon;
        assert!(moon.ra >= 0.0 && moon.ra < 24.0);
        assert!(moon.dec >= -90.0 && moon.dec <= 90.0);
    }

    #[test]
    fn disk_projection_roundtrip() {
        let geom = create_disk_geometry(800.0, 800.0, 40.0, 48.0);
        let (x, y) = project_to_disk(6.0, 20.0, &geom, 0.7).unwrap();
        let (ra, dec) = inverse_from_disk(x, y, &geom, 0.7).unwrap();
        assert!((ra - 6.0).abs() < 1e-9, "ra {ra}");
        assert!((dec - 20.0).abs() < 1e-9, "dec {dec}");
        assert!(project_to_disk(6.0, -89.0, &geom, 0.0).is_none());
    }

    #[test]
    fn horizon_window_closed() {
        for lat in [-60.0, -0.01, 0.0, 0.01, 38.8, 89.9] {
            let geom = create_disk_geometry(800.0, 600.0, lat, 40.0);
            let hw = compute_horizon_window(&geom, 180);
            assert!(hw.polygon.len() > 50);
            if lat.abs() < 89.0 {
                assert_eq!(hw.cardinals.len(), 4);
            }
        }
    }

    #[test]
    fn ring_rotation_consistency() {
        let geom = create_disk_geometry(800.0, 800.0, 40.0, 48.0);
        let sun_ra = 6.0;
        let hour = 22.0;
        let rot = rotation_for_datetime(sun_ra, hour, &geom);
        let target = hour_to_ring_angle(hour, &geom);
        let date_ang = date_to_ring_angle(sun_ra, &geom, rot);
        let diff = normalize_radians(date_ang - target);
        assert!(diff.abs() < 1e-9 || (diff - TWO_PI).abs() < 1e-9);
    }
}
