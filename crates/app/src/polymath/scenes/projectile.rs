use super::common::*;
use crate::polymath::ui::fmt;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use mathnx_content::polymath::{cfg_f64, cfg_get, cfg_string};

const G: f64 = 9.8;

#[component]
pub fn ProjectileScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let is_target = mode == "target";
    let init_angle = cfg_f64(cfg, "angle", if is_target { 40.0 } else { 45.0 });
    let init_speed = cfg_f64(cfg, "speed", 22.0);
    let target = cfg_f64(cfg, "target", 45.0);
    let tol = cfg_f64(cfg, "tol", 1.5);
    let min_angle = cfg_get(cfg, "minAngle").and_then(serde_yaml_ng::Value::as_f64);
    let accent_c = if accent.is_empty() {
        C_BLUE.to_string()
    } else {
        accent.clone()
    };

    let mut angle = use_signal(|| init_angle);
    let mut speed = use_signal(|| init_speed);
    let mut landed = use_signal(|| Option::<f64>::None);
    let mut anim = use_signal(|| Option::<f64>::None);
    let mut solved = use_signal(|| false);

    use_future(move || async move {
        loop {
            TimeoutFuture::new(30).await;
            if let Some(p) = anim() {
                let np = p + 0.035;
                if np >= 1.0 {
                    anim.set(None);
                    let ang = angle();
                    let sp = speed();
                    let rad = ang.to_radians();
                    let vx = sp * rad.cos();
                    let vy = sp * rad.sin();
                    let r = vx * (2.0 * vy / G);
                    landed.set(Some(r));
                    let ang_ok = min_angle.map(|m| ang >= m).unwrap_or(true);
                    let hit = is_target && (r - target).abs() <= tol && ang_ok;
                    if hit && !solved() {
                        solved.set(true);
                        on_solve.call(());
                    }
                } else {
                    anim.set(Some(np));
                }
            }
        }
    });

    let ang = angle();
    let sp = speed();
    let rad = ang.to_radians();
    let vx = sp * rad.cos();
    let vy = sp * rad.sin();
    let t_flight = 2.0 * vy / G;
    let range = vx * t_flight;
    let max_height = vy * vy / (2.0 * G);
    let cur_anim = anim();
    let cur_landed = landed();

    let max_x = {
        let raw = if is_target {
            (target * 1.4).max(50.0)
        } else {
            75.0f64.max(target * 1.35)
        };
        ((raw / 10.0).ceil() * 10.0).max(50.0)
    };
    let max_y = ((sp * sp / (2.0 * G)) * 1.35 / 5.0).ceil().max(0.0) * 5.0;
    let max_y = max_y.max(20.0);
    let p = Plot::new(46.0, 22.0, 532.0, 320.0, 0.0, max_x, 0.0, max_y);
    let mut s = p.grid(5, 4, |v| fmt(v, 0), |v| fmt(v, 0));
    s.push_str(&line(
        p.l,
        p.y(0.0),
        p.l + p.w,
        p.y(0.0),
        &with_alpha(&accent_c, 0.55),
        1.6,
        None,
    ));
    // velocity vectors
    let ox = p.x(0.0);
    let oy = p.y(0.0);
    let vscale = 0.45;
    let vx_px = rad.cos() * sp * vscale * (p.w / max_x);
    let vy_px = rad.sin() * sp * vscale * (p.h / max_y);
    s.push_str(&line(
        ox,
        oy,
        ox + vx_px,
        oy,
        &with_alpha(C_GREEN, 0.65),
        1.8,
        None,
    ));
    s.push_str(&line(
        ox,
        oy,
        ox,
        oy - vy_px,
        &with_alpha(C_WARM, 0.65),
        1.8,
        None,
    ));
    s.push_str(&label(
        ox + vx_px + 5.0,
        oy + 10.0,
        "vx",
        C_GREEN,
        10.0,
        "start",
    ));
    s.push_str(&label(ox - 20.0, oy - vy_px, "vy", C_WARM, 10.0, "start"));
    if is_target {
        let tx = p.x(target);
        let ty = p.y(0.0);
        s.push_str(&line(
            tx,
            ty,
            tx,
            ty - 42.0,
            &with_alpha(&accent_c, 0.9),
            2.0,
            None,
        ));
        s.push_str(&polygon(
            &[(tx, ty - 42.0), (tx + 22.0, ty - 34.0), (tx, ty - 26.0)],
            &with_alpha(&accent_c, 0.9),
            "",
            0.0,
        ));
        s.push_str(&label(
            tx,
            ty + 16.0,
            &format!("{} m", fmt(target, 0)),
            &with_alpha(&accent_c, 0.95),
            10.0,
            "middle",
        ));
    }
    // trajectory
    let traj: Vec<(f64, f64)> = (0..=90)
        .map(|i| {
            let u = i as f64 / 90.0;
            let t = u * t_flight;
            let x = vx * t;
            let y = (vy * t - 0.5 * G * t * t).max(0.0);
            (p.x(x), p.y(y))
        })
        .collect();
    if is_target {
        s.push_str(&polyline(
            &traj,
            &with_alpha(&accent_c, 0.35),
            1.5,
            Some("3 5"),
        ));
    } else {
        s.push_str(&polyline(&traj, &with_alpha(&accent_c, 0.9), 2.4, None));
    }
    s.push_str(&circle(ox, oy, 4.0, C_INK, C_BG, 1.5));
    if let Some(u) = cur_anim {
        let pts: Vec<(f64, f64)> = (0..=34)
            .map(|i| {
                let uu = u * i as f64 / 34.0;
                let tt = uu * t_flight;
                let xx = vx * tt;
                let yy = (vy * tt - 0.5 * G * tt * tt).max(0.0);
                (p.x(xx), p.y(yy))
            })
            .collect();
        s.push_str(&polyline(&pts, &accent_c, 2.8, None));
        let t = u * t_flight;
        let x = vx * t;
        let y = (vy * t - 0.5 * G * t * t).max(0.0);
        s.push_str(&circle(p.x(x), p.y(y), 6.0, &accent_c, C_BG, 1.6));
    } else if let Some(r) = cur_landed {
        s.push_str(&circle(p.x(r), p.y(0.0), 6.0, &accent_c, C_BG, 1.6));
        s.push_str(&circle(p.x(r), p.y(0.0), 4.5, "#F5F0E6", C_BG, 1.5));
    }
    let svg = svg_wrap(600.0, 380.0, "Projectile trajectory on a range plot", &s);

    let range_display = if is_target {
        cur_landed
            .map(|r| format!("{} m", fmt(r, 1)))
            .unwrap_or_else(|| "—".into())
    } else {
        format!("{} m", fmt(range, 1))
    };

    let (status_text, status_kind) = if cur_anim.is_some() {
        ("Projectile in flight…".to_string(), String::new())
    } else if is_target {
        if let Some(r) = cur_landed {
            let diff = r - target;
            if min_angle.map(|m| ang < m).unwrap_or(false) && diff.abs() <= tol {
                (
                    format!(
                        "That's the low arc ({} m). Now find the twin angle above {}°.",
                        fmt(r, 1),
                        fmt(min_angle.unwrap_or(0.0), 0)
                    ),
                    "is-warn".to_string(),
                )
            } else if diff.abs() <= tol {
                (
                    format!("● Flag hit at {} m", fmt(r, 1)),
                    "is-ok".to_string(),
                )
            } else {
                (
                    format!(
                        "Landed at {} m — {} {}. Adjust θ and launch again.",
                        fmt(r, 1),
                        if diff < 0.0 { "short by" } else { "long by" },
                        fmt(diff.abs(), 1)
                    ),
                    "is-warn".to_string(),
                )
            }
        } else {
            ("Aim, then press Launch to fire".to_string(), String::new())
        }
    } else if cur_landed.is_some() {
        (
            "Nice arc — try another angle or speed".to_string(),
            String::new(),
        )
    } else {
        (
            format!(
                "θ = {}° · v = {} m/s — press Launch to watch it fly",
                fmt(ang, 0),
                fmt(sp, 0)
            ),
            String::new(),
        )
    };

    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sim-canvas-wrap", style: "aspect-ratio:1.65;", dangerous_inner_html: "{svg}" }
            div { class: "sim-controls",
                SimSlider {
                    label: "angle θ".to_string(), min: 5.0, max: 85.0, step: 1.0, value: ang,
                    display: format!("{}°", fmt(ang, 0)), accent: accent_c.clone(),
                    on_input: move |v| { angle.set(v); landed.set(None); anim.set(None); },
                }
                if !is_target {
                    SimSlider {
                        label: "speed v".to_string(), min: 10.0, max: 35.0, step: 1.0, value: sp,
                        display: format!("{} m/s", fmt(sp, 0)), accent: accent_c.clone(),
                        on_input: move |v| { speed.set(v); landed.set(None); anim.set(None); },
                    }
                }
                div { class: "sim-actions",
                    SimButton {
                        label: "Launch".to_string(), primary: true, disabled: cur_anim.is_some(),
                        on_click: move |_| {
                            if anim().is_none() {
                                landed.set(None);
                                anim.set(Some(0.0));
                            }
                        },
                    }
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: if is_target { "last landing".to_string() } else { "range".to_string() }, value: range_display }
                SimReadout { label: "max height".to_string(), value: format!("{} m", fmt(max_height, 1)) }
                SimReadout { label: "flight time".to_string(), value: format!("{} s", fmt(t_flight, 2)) }
            }
            SimStatus { text: status_text, kind: status_kind }
        }
    }
}
