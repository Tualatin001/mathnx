//! Complex Lab — draggable Argand plane with product, quotient and
//! function-map views (z², z³, 1/z, conjugate, z + 1/z).

use super::{fmt, pointer_client, svg_shell, view_point, LabAnimFold};
use dioxus::prelude::*;
use mathnx_content::lab_math::{complex_map, Complex};
use mathnx_content::labs::LabTask;
use std::fmt::Write as _;

const W: f64 = 720.0;
const H: f64 = 500.0;
const CX: f64 = 360.0;
const CY: f64 = 250.0;

fn cx_text(a: f64, b: f64) -> String {
    let periodic = 1e-6;
    let round = |v: f64| -> String {
        if v.abs() < periodic {
            "0".into()
        } else if (v - v.round()).abs() < 1e-9 {
            format!("{}", v.round() as i64).replace('-', "−")
        } else {
            fmt(v, 2).replace('-', "−")
        }
    };
    let re = round(a);
    let im_abs = if b.abs() < periodic {
        0.0
    } else if (b.abs() - b.abs().round()).abs() < 1e-9 {
        b.abs().round()
    } else {
        (b * 100.0).round() / 100.0
    };
    let im_body = if (im_abs - 1.0).abs() < periodic {
        "i".into()
    } else if (im_abs - im_abs.round()).abs() < 1e-9 {
        format!("{}i", im_abs.round() as i64)
    } else {
        format!("{}i", fmt(im_abs, 2))
    };
    if b.abs() < periodic {
        return re;
    }
    if a.abs() < periodic {
        return if b < 0.0 {
            format!("−{im_body}")
        } else {
            im_body
        };
    }
    format!("{re} {} {im_body}", if b < 0.0 { "−" } else { "+" })
}

fn polar_html(a: f64, b: f64) -> String {
    let r = (a * a + b * b).sqrt();
    let th = b.atan2(a).to_degrees();
    format!("{} · e<sup>i·{}°</sup>", fmt(r, 2), fmt(th, 1))
}

fn fn_label(kind: &str) -> &'static str {
    match kind {
        "z2" => "z²",
        "z3" => "z³",
        "inv" => "1/z",
        "conj" => "z̄",
        "jouk" => "z + 1/z",
        _ => "z",
    }
}

fn apply_fn(kind: &str, x: f64, y: f64) -> Option<(f64, f64)> {
    complex_map(kind, Complex::new(x, y)).map(|q| (q.re, q.im))
}

fn fit_scale(zx: f64, zy: f64, wx: f64, wy: f64, view: &str) -> f64 {
    let z = Complex::new(zx, zy);
    let w = Complex::new(wx, wy);
    let r = if view == "product" {
        z.mul(w)
    } else {
        z.div(w)
    };
    let res = if r.re.is_finite() && r.im.is_finite() {
        r.norm().min(1000.0)
    } else {
        1.0
    };
    let max_mag = 1.7_f64.max(z.norm()).max(w.norm()).max(res);
    44.0_f64
        .min((W / 2.0 - 58.0) / max_mag)
        .min((H / 2.0 - 58.0) / max_mag)
}

struct ComplexVisual {
    view: Option<&'static str>,
    fn_kind: Option<&'static str>,
    z: Option<[f64; 2]>,
    w: Option<[f64; 2]>,
}

fn visual_for_task(id: &str) -> Option<ComplexVisual> {
    if id == "complex-modulus-7" {
        return Some(ComplexVisual {
            view: Some("function"),
            fn_kind: Some("inv"),
            z: Some([2.0, 0.0]),
            w: None,
        });
    }
    let (view, z, w): (&'static str, [f64; 2], [f64; 2]) = match id {
        "complex-multiply-1" => ("product", [2.0, 3.0], [1.0, 4.0]),
        "complex-multiply-2" => ("product", [3.0, -2.0], [2.0, 1.0]),
        "complex-multiply-3" => ("product", [1.0, 1.0], [1.0, -1.0]),
        "complex-multiply-4" => ("product", [4.0, 1.0], [4.0, 1.0]),
        "complex-multiply-5" => ("product", [2.0, -1.0], [2.0, -1.0]),
        "complex-multiply-6" => ("product", [3.0, 2.0], [0.0, 1.0]),
        "complex-multiply-7" => ("product", [1.0, 1.0], [1.0, 1.0]),
        "complex-multiply-8" => ("product", [3.0, 4.0], [2.0, -5.0]),
        "complex-divide-1" => ("quotient", [5.0, 10.0], [2.0, 1.0]),
        "complex-divide-2" => ("quotient", [3.0, 1.0], [1.0, -1.0]),
        "complex-divide-3" => ("quotient", [4.0, 2.0], [1.0, -1.0]),
        "complex-divide-4" => ("quotient", [6.0, 3.0], [0.0, 3.0]),
        "complex-divide-5" => ("quotient", [2.0, -1.0], [1.0, 2.0]),
        "complex-divide-6" => ("quotient", [1.0, 0.0], [0.0, 1.0]),
        "complex-divide-7" => ("quotient", [1.0, 1.0], [1.0, -1.0]),
        "complex-divide-8" => ("quotient", [7.0, -1.0], [2.0, -1.0]),
        "complex-modulus-1" => ("product", [3.0, 4.0], [1.0, 0.0]),
        "complex-modulus-2" => ("product", [5.0, -12.0], [1.0, 0.0]),
        "complex-modulus-3" => ("product", [1.0, 1.0], [1.0, -1.0]),
        "complex-modulus-4" => ("product", [0.0, -1.0], [1.0, 0.0]),
        "complex-modulus-5" => ("product", [1.0, 1.0], [1.0, 1.0]),
        "complex-modulus-8" => ("product", [6.0, -8.0], [1.0, 0.0]),
        _ => return None,
    };
    Some(ComplexVisual {
        view: Some(view),
        fn_kind: None,
        z: Some(z),
        w: Some(w),
    })
}

#[component]
pub fn ComplexWorkbench(active_task: Signal<Option<LabTask>>) -> Element {
    let mut view = use_signal(|| "product".to_string());
    let mut fn_kind = use_signal(|| "z2".to_string());
    let mut zr = use_signal(|| 2.0f64);
    let mut zi = use_signal(|| 1.0f64);
    let mut wr = use_signal(|| 1.0f64);
    let mut wi = use_signal(|| 2.0f64);
    let mut drag = use_signal(|| Option::<String>::None);
    let mut drag_scale = use_signal(|| 38.0f64);

    let mut view_eff = view;
    let mut fn_eff = fn_kind;
    let mut zr_eff = zr;
    let mut zi_eff = zi;
    let mut wr_eff = wr;
    let mut wi_eff = wi;
    use_effect(move || {
        let id_opt = active_task.read().as_ref().map(|t| t.id.clone());
        if let Some(id) = id_opt {
            if let Some(vis) = visual_for_task(&id) {
                if let Some(vw) = vis.view {
                    view_eff.set(vw.to_string());
                }
                if let Some(fk) = vis.fn_kind {
                    fn_eff.set(fk.to_string());
                }
                if let Some(z) = vis.z {
                    zr_eff.set(z[0]);
                    zi_eff.set(z[1]);
                }
                if let Some(w) = vis.w {
                    wr_eff.set(w[0]);
                    wi_eff.set(w[1]);
                }
            }
        }
    });

    let v = view();
    let fk = fn_kind();
    let (zx, zy) = (zr(), zi());
    let (wx, wy) = (wr(), wi());
    let z = Complex::new(zx, zy);
    let w = Complex::new(wx, wy);
    let result = if v == "function" {
        complex_map(&fk, z)
    } else if v == "product" {
        Some(z.mul(w))
    } else {
        Some(z.div(w))
    };
    let result_pair = result.map(|r| (r.re, r.im));
    let scale = if v == "function" {
        30.0
    } else if drag().is_some() {
        drag_scale()
    } else {
        fit_scale(zx, zy, wx, wy, &v)
    };

    let mut g = String::new();
    // grid
    let step = if scale < 16.0 { 2.0 } else { 1.0 };
    let x_max = ((W / 2.0) / (scale * step)).ceil() as i32;
    let y_max = ((H / 2.0) / (scale * step)).ceil() as i32;
    for k in -x_max..=x_max {
        let px = CX + k as f64 * step * scale;
        if px < 16.0 || px > W - 16.0 {
            continue;
        }
        let _ = write!(
            g,
            "<line x1=\"{px:.1}\" y1=\"14\" x2=\"{px:.1}\" y2=\"{:.1}\" class=\"lab-svg-grid\"/>",
            H - 14.0
        );
    }
    for k in -y_max..=y_max {
        let py = CY - k as f64 * step * scale;
        if py < 14.0 || py > H - 14.0 {
            continue;
        }
        let _ = write!(
            g,
            "<line x1=\"14\" y1=\"{py:.1}\" x2=\"{:.1}\" y2=\"{py:.1}\" class=\"lab-svg-grid\"/>",
            W - 14.0
        );
    }

    let vec_svg = |a: f64,
                   b: f64,
                   color: &str,
                   label: &str,
                   width: f64,
                   label_pos: Option<(f64, f64, &str)>|
     -> String {
        let x = CX + a * scale;
        let y = CY - b * scale;
        if (x - CX).abs() > 4000.0 || (y - CY).abs() > 4000.0 {
            return String::new();
        }
        let dx = x - CX;
        let dy = y - CY;
        let len = (dx * dx + dy * dy).sqrt();
        let (mut lx, mut ly, anchor) = if let Some((ldx, ldy, anc)) = label_pos {
            (x + ldx, y + ldy, anc)
        } else if len > 6.0 && dx < 0.0 {
            (x + (dx / len) * 18.0, y + (dy / len) * 18.0, "end")
        } else if len > 6.0 {
            (x + (dx / len) * 16.0, y + (dy / len) * 16.0, "start")
        } else {
            (x + 10.0, y - 10.0, "start")
        };
        lx = if anchor == "end" {
            lx.clamp(110.0, W - 24.0)
        } else {
            lx.clamp(24.0, W - 110.0)
        };
        ly = ly.clamp(58.0, H - 40.0);
        let mut out = String::new();
        let _ = write!(
            out,
            "<line x1=\"{CX}\" y1=\"{CY}\" x2=\"{x:.1}\" y2=\"{y:.1}\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\"/><circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{:.1}\" fill=\"{color}\" stroke=\"var(--panel)\" stroke-width=\"2.5\"/><text x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"{anchor}\" class=\"lab-svg-label\" style=\"fill:{color}\">{label}</text>",
            width + 2.6
        );
        out
    };

    if v == "function" {
        // mapped grid lines
        let map_path = |pts: &[(f64, f64)]| -> String {
            let mut d = String::new();
            let mut pen = false;
            for &(px, py) in pts {
                match apply_fn(&fk, px, py) {
                    Some((qx, qy))
                        if qx.is_finite()
                            && qy.is_finite()
                            && qx.abs() <= 11.0
                            && qy.abs() <= 7.5 =>
                    {
                        let sx = CX + qx * scale;
                        let sy = CY - qy * scale;
                        if pen {
                            let _ = write!(d, " L {sx:.1} {sy:.1}");
                        } else {
                            let _ = write!(d, " M {sx:.1} {sy:.1}");
                            pen = true;
                        }
                    }
                    _ => pen = false,
                }
            }
            d
        };
        for k in -8..=8 {
            let mut v_pts = Vec::new();
            let mut h_pts = Vec::new();
            let mut t = -8.0;
            while t <= 8.0001 {
                v_pts.push((k as f64, t));
                h_pts.push((t, k as f64));
                t += 0.12;
            }
            let dv = map_path(&v_pts);
            let dh = map_path(&h_pts);
            if !dv.is_empty() {
                let _ = write!(
                    g,
                    "<path d=\"{dv}\" fill=\"none\" stroke=\"rgba(122,84,232,.20)\" stroke-width=\"1.2\"/>"
                );
            }
            if !dh.is_empty() {
                let _ = write!(
                    g,
                    "<path d=\"{dh}\" fill=\"none\" stroke=\"rgba(122,84,232,.20)\" stroke-width=\"1.2\"/>"
                );
            }
        }
        let circle_pts = |rad: f64| -> Vec<(f64, f64)> {
            (0..=120)
                .map(|i| {
                    let a = i as f64 / 120.0 * std::f64::consts::TAU;
                    (rad * a.cos(), rad * a.sin())
                })
                .collect()
        };
        let dc2 = map_path(&circle_pts(2.0));
        if !dc2.is_empty() {
            let _ = write!(
                g,
                "<path d=\"{dc2}\" fill=\"none\" stroke=\"var(--amber)\" stroke-width=\"1.7\" stroke-dasharray=\"5 5\" opacity=\".65\"/>"
            );
        }
        let dc1 = map_path(&circle_pts(1.0));
        if !dc1.is_empty() {
            let _ = write!(
                g,
                "<path d=\"{dc1}\" fill=\"none\" stroke=\"#7A54E8\" stroke-width=\"3\" stroke-linecap=\"round\"/>"
            );
        }
        // axes after mapped grid
        let _ = write!(
            g,
            "<line x1=\"14\" y1=\"{CY}\" x2=\"{:.1}\" y2=\"{CY}\" class=\"lab-svg-axis\"/><line x1=\"{CX}\" y1=\"14\" x2=\"{CX}\" y2=\"{:.1}\" class=\"lab-svg-axis\"/><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">Re</text><text x=\"{:.1}\" y=\"26\" class=\"lab-svg-tick\">Im</text><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">1</text><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">i</text>",
            W - 14.0,
            H - 14.0,
            W - 26.0,
            CY - 10.0,
            CX + 10.0,
            CX + scale - 4.0,
            CY + 18.0,
            CX - 18.0,
            CY - scale + 4.0
        );
        let zx_px = CX + zx * scale;
        let zy_px = CY - zy * scale;
        let _ = write!(
            g,
            "<circle data-handle=\"z\" cx=\"{zx_px:.1}\" cy=\"{zy_px:.1}\" r=\"18\" fill=\"rgba(122,84,232,.12)\" stroke=\"rgba(122,84,232,.4)\" stroke-width=\"1.5\" stroke-dasharray=\"3 3\" style=\"cursor:grab\"/>"
        );
        g.push_str(&vec_svg(
            zx,
            zy,
            "#FF6B4A",
            &format!("z = {}", cx_text(zx, zy)),
            3.2,
            None,
        ));
        if let Some((qx, qy)) = apply_fn(&fk, zx, zy) {
            if qx.is_finite() && qy.is_finite() && qx.abs() < 40.0 && qy.abs() < 24.0 {
                g.push_str(&vec_svg(
                    qx,
                    qy,
                    "#7A54E8",
                    &format!("f(z) = {}", cx_text(qx, qy)),
                    3.6,
                    None,
                ));
            }
        }
        let _ = write!(
            g,
            "<text x=\"26\" y=\"36\" class=\"lab-svg-title\">Map f(z) = {}</text><text x=\"26\" y=\"{:.1}\" class=\"lab-svg-small muted\">Drag the coral point z. The violet unit circle maps to the bold curve; the amber circle has radius 2.</text>",
            fn_label(&fk),
            H - 26.0
        );
    } else {
        let res_color = if v == "product" { "#7A54E8" } else { "#0E9E7B" };
        let res_label = if v == "product" { "z·w" } else { "z ÷ w" };
        let _ = write!(
            g,
            "<circle cx=\"{CX}\" cy=\"{CY}\" r=\"{scale}\" fill=\"none\" stroke=\"var(--line-strong)\" stroke-width=\"1.5\" stroke-dasharray=\"4 5\"/>"
        );
        let _ = write!(
            g,
            "<line x1=\"14\" y1=\"{CY}\" x2=\"{:.1}\" y2=\"{CY}\" class=\"lab-svg-axis\"/><line x1=\"{CX}\" y1=\"14\" x2=\"{CX}\" y2=\"{:.1}\" class=\"lab-svg-axis\"/><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">Re</text><text x=\"{:.1}\" y=\"26\" class=\"lab-svg-tick\">Im</text><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">1</text><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">i</text>",
            W - 14.0,
            H - 14.0,
            W - 26.0,
            CY - 10.0,
            CX + 10.0,
            CX + scale - 4.0,
            CY + 18.0,
            CX - 18.0,
            CY - scale + 4.0
        );
        if let Some((rx, ry)) = result_pair {
            let ang = ry.atan2(rx);
            let arc_r = 52.0;
            let ex = CX + ang.cos() * arc_r;
            let ey = CY - ang.sin() * arc_r;
            if (rx * rx + ry * ry).sqrt() > 0.2 {
                let _ = write!(
                    g,
                    "<path d=\"M {:.1} {CY} A {arc_r} {arc_r} 0 {} {} {ex:.1} {ey:.1}\" fill=\"none\" stroke=\"{res_color}\" stroke-width=\"2\" opacity=\".65\"/>",
                    CX + arc_r,
                    if ang.abs() > std::f64::consts::PI { 1 } else { 0 },
                    if ang > 0.0 { 0 } else { 1 }
                );
            }
            if v == "product" {
                let zx_px = CX + zx * scale;
                let zy_px = CY - zy * scale;
                let wx_px = CX + wx * scale;
                let wy_px = CY - wy * scale;
                let rx_px = CX + rx * scale;
                let ry_px = CY - ry * scale;
                let _ = write!(
                    g,
                    "<line x1=\"{rx_px:.1}\" y1=\"{ry_px:.1}\" x2=\"{zx_px:.1}\" y2=\"{zy_px:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.2\" stroke-dasharray=\"3 4\" opacity=\".7\"/><line x1=\"{rx_px:.1}\" y1=\"{ry_px:.1}\" x2=\"{wx_px:.1}\" y2=\"{wy_px:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.2\" stroke-dasharray=\"3 4\" opacity=\".7\"/>"
                );
            }
        }
        let _ = write!(
            g,
            "<circle data-handle=\"z\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"19\" fill=\"rgba(255,107,74,.10)\" stroke=\"rgba(255,107,74,.35)\" stroke-width=\"1.4\" stroke-dasharray=\"3 3\" style=\"cursor:grab\"/><circle data-handle=\"w\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"19\" fill=\"rgba(59,99,246,.10)\" stroke=\"rgba(59,99,246,.35)\" stroke-width=\"1.4\" stroke-dasharray=\"3 3\" style=\"cursor:grab\"/>",
            CX + zx * scale,
            CY - zy * scale,
            CX + wx * scale,
            CY - wy * scale
        );
        g.push_str(&vec_svg(
            zx,
            zy,
            "#FF6B4A",
            &format!("z = {}", cx_text(zx, zy)),
            3.2,
            Some((12.0, 22.0, "start")),
        ));
        g.push_str(&vec_svg(
            wx,
            wy,
            "#3B63F6",
            &format!("w = {}", cx_text(wx, wy)),
            3.2,
            Some((-12.0, -12.0, "end")),
        ));
        if let Some((rx, ry)) = result_pair {
            if rx.is_finite() && ry.is_finite() && (rx.abs() < 40.0 && ry.abs() < 24.0) {
                g.push_str(&vec_svg(
                    rx,
                    ry,
                    res_color,
                    &format!("{res_label} = {}", cx_text(rx, ry)),
                    3.7,
                    None,
                ));
            }
        }
        let title = if v == "product" {
            "Multiply: add angles, multiply lengths"
        } else {
            "Divide: subtract angles, multiply lengths".into()
        };
        let _ = write!(
            g,
            "<text x=\"26\" y=\"36\" class=\"lab-svg-title\">{title}</text><text x=\"26\" y=\"{:.1}\" class=\"lab-svg-small muted\">Drag the coral z point or the blue w point. Snap grid: 0.5.</text>",
            H - 26.0
        );
    }
    let svg_doc = svg_shell("cx-svg", 720, 500, &g);

    let mod_z = z.norm();
    let arg_z = z.arg_deg();
    let mod_w = w.norm();
    let arg_w = w.arg_deg();
    let mod_z_fact = fmt(mod_z, 2);
    let arg_z_fact = format!("{}°", fmt(arg_z, 1));
    let polar_z = polar_html(zx, zy);
    let live_html = if v == "function" {
        let q = apply_fn(&fk, zx, zy);
        let q_txt = q
            .filter(|(qx, qy)| (qx * qx + qy * qy).sqrt() < 40.0)
            .map(|(qx, qy)| cx_text(qx, qy))
            .unwrap_or_else(|| "undefined".into());
        format!(
            "<div class=\"cx-live-box\"><span class=\"mini-label\">FUNCTION MAP</span><div class=\"cx-live-formula\">f(z) = {} &nbsp;·&nbsp; z = {} &nbsp;→&nbsp; f(z) = {}</div></div>",
            fn_label(&fk),
            cx_text(zx, zy),
            q_txt
        )
    } else if v == "product" {
        let (rx, ry) = result_pair.unwrap_or((0.0, 0.0));
        let mod_r = (rx * rx + ry * ry).sqrt();
        let arg_r = ry.atan2(rx).to_degrees();
        format!(
            "<div class=\"cx-live-box\"><span class=\"mini-label\">LIVE PRODUCT</span><div class=\"cx-live-formula\">({})·({}) = {} &nbsp;·&nbsp; |z·w| = {}·{} = {} &nbsp;·&nbsp; arg(z·w) = {}° + {}° = {}°</div></div>",
            cx_text(zx, zy),
            cx_text(wx, wy),
            cx_text(rx, ry),
            fmt(mod_z, 2),
            fmt(mod_w, 2),
            fmt(mod_r, 2),
            fmt(arg_z, 1),
            fmt(arg_w, 1),
            fmt(arg_r, 1)
        )
    } else {
        let (rx, ry) = result_pair.unwrap_or((0.0, 0.0));
        let mod_r = (rx * rx + ry * ry).sqrt();
        let arg_r = ry.atan2(rx).to_degrees();
        format!(
            "<div class=\"cx-live-box\"><span class=\"mini-label\">LIVE QUOTIENT</span><div class=\"cx-live-formula\">({}) ÷ ({}) = ({})·({}) / {} = {} &nbsp;·&nbsp; |z/w| = {}, arg = {}°</div></div>",
            cx_text(zx, zy),
            cx_text(wx, wy),
            cx_text(zx, zy),
            cx_text(wx, -wy),
            fmt(mod_w * mod_w, 2),
            cx_text(rx, ry),
            fmt(mod_r, 2),
            fmt(arg_r, 1)
        )
    };
    let res_txt = result_pair
        .map(|(rx, ry)| {
            format!(
                "{} = {}",
                if v == "product" {
                    "z·w"
                } else if v == "function" {
                    "f(z)"
                } else {
                    "z/w"
                },
                cx_text(rx, ry)
            )
        })
        .unwrap_or_else(|| "—".into());
    let res_chip_class = if v == "product" {
        "chip violet"
    } else if v == "function" {
        "chip violet"
    } else {
        "chip green"
    };

    let set_preset = move |key: &str,
                           view: &mut Signal<String>,
                           fn_kind: &mut Signal<String>,
                           zr: &mut Signal<f64>,
                           zi: &mut Signal<f64>,
                           wr: &mut Signal<f64>,
                           wi: &mut Signal<f64>| {
        match key {
            "rotate" => {
                view.set("product".into());
                zr.set(2.0);
                zi.set(1.0);
                wr.set(0.0);
                wi.set(1.0);
            }
            "square" => {
                view.set("product".into());
                zr.set(1.0);
                zi.set(1.0);
                wr.set(1.0);
                wi.set(1.0);
            }
            "divide" => {
                view.set("quotient".into());
                zr.set(3.0);
                zi.set(2.0);
                wr.set(0.0);
                wi.set(1.0);
            }
            _ => {
                view.set("product".into());
                zr.set(2.0);
                zi.set(1.0);
                wr.set(1.0);
                wi.set(2.0);
                fn_kind.set("z2".into());
            }
        }
    };

    let update_drag = move |client_x: f64,
                            client_y: f64,
                            view: &str,
                            fk: &str,
                            zr: &mut Signal<f64>,
                            zi: &mut Signal<f64>,
                            wr: &mut Signal<f64>,
                            wi: &mut Signal<f64>| {
        let Some((px, py)) = view_point(client_x, client_y, "cx-svg", W, H) else {
            return;
        };
        let scale = if view == "function" {
            30.0
        } else {
            drag_scale()
        };
        let world_x = (px - CX) / scale;
        let world_y = (CY - py) / scale;
        let sx = (world_x * 2.0).round() / 2.0;
        let sy = (world_y * 2.0).round() / 2.0;
        let (x, y) = if view == "function" {
            (sx.clamp(-7.5, 7.5), sy.clamp(-5.2, 5.2))
        } else {
            (sx.clamp(-7.2, 7.2), sy.clamp(-4.6, 4.6))
        };
        let _ = fk;
        if drag() == Some("z".to_string()) {
            zr.set(x);
            zi.set(y);
        } else if drag() == Some("w".to_string()) {
            if x.abs() < 0.25 && y.abs() < 0.25 {
                return;
            }
            wr.set(x);
            wi.set(y);
        }
    };

    rsx! {
        section { class: "lab-stage complex-lab-stage",
            div { class: "lab-stage-head",
                div { div { class: "eyebrow", "ARGAND PLANE · LIVE" } h3 { "Drag " em { "z" } " and " em { "w" } " — watch angles and lengths combine" } }
                div { class: "stage-chips", id: "cx-chips",
                    span { class: "chip coral", "z = {cx_text(zx, zy)}" }
                    span { class: "chip blue", "w = {cx_text(wx, wy)}" }
                    span { class: "{res_chip_class}", "{res_txt}" }
                }
            }
            div {
                class: "lab-canvas-wrap complex-canvas",
                id: "cx-stage",
                onpointerdown: move |evt: PointerEvent| {
                    let (cxp, cyp) = pointer_client(&evt);
                    let Some((px, py)) = view_point(cxp, cyp, "cx-svg", W, H) else { return };
                    let v_now = view();
                    let fit = fit_scale(zr(), zi(), wr(), wi(), &v_now);
                    let scale = if v_now == "function" { 30.0 } else if drag().is_some() { drag_scale() } else { fit };
                    let wx = (px - CX) / scale;
                    let wy = (CY - py) / scale;
                    let mut best: Option<String> = None;
                    let mut best_d = 1.05f64;
                    let d_z = ((wx - zr()).powi(2) + (wy - zi()).powi(2)).sqrt();
                    if d_z < best_d { best_d = d_z; best = Some("z".into()); }
                    if v_now != "function" {
                        let d_w = ((wx - wr()).powi(2) + (wy - wi()).powi(2)).sqrt();
                        if d_w < best_d { best = Some("w".into()); }
                    }
                    if let Some(which) = best {
                        evt.prevent_default();
                        if v_now != "function" {
                            drag_scale.set(fit);
                        }
                        drag.set(Some(which));
                        update_drag(cxp, cyp, &v_now, &fn_kind(), &mut zr, &mut zi, &mut wr, &mut wi);
                    }
                },
                onpointermove: move |evt: PointerEvent| {
                    if drag().is_some() {
                        let (cxp, cyp) = pointer_client(&evt);
                        evt.prevent_default();
                        update_drag(cxp, cyp, &view(), &fn_kind(), &mut zr, &mut zi, &mut wr, &mut wi);
                    }
                },
                onpointerup: move |_| drag.set(None),
                onpointercancel: move |_| drag.set(None),
                dangerous_inner_html: "{svg_doc}"
            }
            div { class: "lab-controls",
                div { class: "lab-control-row wrap",
                    span { class: "lab-control-label", "view" }
                    div { class: "seg-toggle", id: "cx-view",
                        button { class: if v == "product" { "is-active" } else { "" }, "data-view": "product", onclick: move |_| view.set("product".into()), "z · w" }
                        button { class: if v == "quotient" { "is-active" } else { "" }, "data-view": "quotient", onclick: move |_| view.set("quotient".into()), "z ÷ w" }
                        button { class: if v == "function" { "is-active" } else { "" }, "data-view": "function", onclick: move |_| view.set("function".into()), "f(z) map" }
                    }
                    if v == "function" {
                        div { class: "seg-toggle", id: "cx-fns",
                            for (key, label) in [("z2", "z²"), ("z3", "z³"), ("inv", "1/z"), ("conj", "z̄"), ("jouk", "z + 1/z")] {
                                button { class: if fk == key { "is-active" } else { "" }, "data-fn": key, onclick: move |_| fn_kind.set(key.into()), "{label}" }
                            }
                        }
                    }
                    div { class: "stage-presets", id: "cx-presets",
                        button { class: "chip-btn", "data-preset": "rotate", onclick: move |_| set_preset("rotate", &mut view, &mut fn_kind, &mut zr, &mut zi, &mut wr, &mut wi), "×i rotation" }
                        button { class: "chip-btn", "data-preset": "square", onclick: move |_| set_preset("square", &mut view, &mut fn_kind, &mut zr, &mut zi, &mut wr, &mut wi), "(1+i)²" }
                        button { class: "chip-btn", "data-preset": "divide", onclick: move |_| set_preset("divide", &mut view, &mut fn_kind, &mut zr, &mut zi, &mut wr, &mut wi), "÷ i" }
                        button { class: "chip-btn", "data-preset": "reset", onclick: move |_| set_preset("reset", &mut view, &mut fn_kind, &mut zr, &mut zi, &mut wr, &mut wi), "Reset" }
                    }
                }
                div { class: "cx-live", id: "cx-live", dangerous_inner_html: "{live_html}" }
            }
            div { class: "lab-facts-row",
                div { class: "lab-fact", span { class: "fact-k", "Modulus" } strong { id: "cx-fact-mod", "{mod_z_fact}" } small { "|z| — distance from origin" } }
                div { class: "lab-fact", span { class: "fact-k", "Argument" } strong { id: "cx-fact-arg", "{arg_z_fact}" } small { "arg z — counter-clockwise angle" } }
                div { class: "lab-fact", span { class: "fact-k", "Polar form" } strong { id: "cx-fact-polar", dangerous_inner_html: "{polar_z}" } small { "r e^(iθ) = r(cos θ + i sin θ)" } }
                div { class: "lab-fact", span { class: "fact-k", "Euler" } strong { "e^(iπ) + 1 = 0" } small { "the most beautiful equation" } }
            }
            LabAnimFold { title: "Euler’s formula: rotation is a wave".to_string(), anim_id: "phasor-euler".to_string() }
        }
    }
}
