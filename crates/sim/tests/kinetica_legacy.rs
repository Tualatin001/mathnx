#![allow(clippy::all)]
//! Port of the original KINETICA model / preset / action / stability tests
//! from `new/src/lib.rs` onto the safe host-testable `World` runtime API.

use lattice_sim::{catalog, World};

fn mv(world: &World, label: &str) -> f64 {
    let text = world.telemetry_json();
    let rows: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap_or_default();
    rows.iter()
        .find(|r| r.get("label").and_then(|v| v.as_str()) == Some(label))
        .and_then(|r| r.get("value").and_then(|v| v.as_str()))
        .map(|s| {
            s.replace(',', "")
                .replace('−', "-")
                .replace('+', "")
                .trim()
                .parse::<f64>()
                .unwrap_or(f64::NAN)
        })
        .unwrap_or(f64::NAN)
}

fn metric_rows(world: &World) -> Vec<serde_json::Value> {
    serde_json::from_str(&world.telemetry_json()).unwrap_or_default()
}

fn step(world: &mut World, n: usize) {
    for _ in 0..n {
        world.step(1.0 / 60.0).unwrap();
    }
}

#[test]
fn catalog_metadata_is_consistent() {
    let cat = catalog();
    assert_eq!(cat.len(), 21);
    let mut ids = Vec::new();
    for (i, m) in cat.iter().enumerate() {
        assert_eq!(m.index, i, "{} index mismatch", m.id);
        assert!(!ids.contains(&m.id), "duplicate id {}", m.id);
        ids.push(m.id);
        assert_eq!(m.params.len(), 4, "{} should expose 4 parameters", m.id);
        assert!(!m.presets.is_empty(), "{} has no presets", m.id);
        for p in &m.params {
            assert!(p.min < p.max, "{}.{} range", m.id, p.key);
            assert!(p.step > 0.0);
            assert!(
                p.default >= p.min && p.default <= p.max,
                "{}.{} default out of range",
                m.id,
                p.key
            );
            let k = (p.default - p.min) / p.step;
            assert!(
                (k - k.round()).abs() < 1e-6,
                "{}.{} default not aligned to step",
                m.id,
                p.key
            );
        }
        for preset in &m.presets {
            for (k, v) in &preset.values {
                let p = m.params.iter().find(|p| p.key == *k).unwrap_or_else(|| {
                    panic!(
                        "{} preset {} references unknown param {}",
                        m.id, preset.name, k
                    )
                });
                assert!(
                    *v >= p.min && *v <= p.max,
                    "{} preset {} value {} for {} out of range",
                    m.id,
                    preset.name,
                    v,
                    k
                );
            }
        }
    }
}

#[test]
fn all_models_step_and_paint_without_panicking() {
    let mut w = 820.0;
    let mut h = 720.0;
    for m in catalog() {
        let mut world = World::new(m.id, w, h).unwrap();
        for k in 0..12 {
            world.step(1.0 / 60.0).unwrap();
            if k == 11 {
                world.render();
            }
        }
        let metrics = metric_rows(&world);
        assert_eq!(metrics.len(), 4, "{} should expose 4 observables", m.id);
        for metric in &metrics {
            let val = metric.get("value").and_then(|v| v.as_str()).unwrap_or("");
            assert!(!val.contains("NaN"), "{} produced NaN for {}", m.id, metric);
        }
        let stats = world.stats();
        assert!(
            stats.scope_cmds_len > 0,
            "{} emitted no scope commands",
            m.id
        );
        assert!(!world.scope_painter().cmds().is_empty());
        assert!(
            !world.stage().cmds().is_empty(),
            "{} emitted no paint commands",
            m.id
        );
        assert_eq!(world.stage().cmds().len() % lattice_sim::gfx::CMD_LEN, 0);
        w += 1.0;
        h += 1.0;
    }
}

#[test]
fn all_models_survive_small_viewports() {
    for m in catalog() {
        for &(w, h) in &[(480.0, 300.0), (320.0, 240.0)] {
            let mut world = World::new(m.id, w, h).unwrap();
            for _ in 0..8 {
                world.step(1.0 / 60.0).unwrap();
                world.render();
            }
            assert!(
                !world.stage().cmds().is_empty(),
                "{} emitted no commands at {}x{}",
                m.id,
                w,
                h
            );
            assert_eq!(world.stage().cmds().len() % lattice_sim::gfx::CMD_LEN, 0);
        }
    }
}

#[test]
fn every_preset_param_extreme_and_action_is_safe() {
    let (w, h) = (820.0, 700.0);
    for m in catalog() {
        let mut world = World::new(m.id, w, h).unwrap();
        for (pi, preset) in m.presets.iter().enumerate() {
            world.apply_preset_index(pi).unwrap();
            // also check every preset value resolved through the public API
            for (k, v) in &preset.values {
                let got = world.param_value(k).unwrap_or(f64::NAN);
                assert!(
                    (got - v).abs() < 1e-9,
                    "{} preset {} param {} expected {} got {}",
                    m.id,
                    preset.name,
                    k,
                    v,
                    got
                );
            }
            step(&mut world, 2);
            for metric in metric_rows(&world) {
                let value = metric.get("value").and_then(|v| v.as_str()).unwrap_or("");
                assert!(
                    !value.contains("NaN") && !value.contains("inf"),
                    "{} preset {} produced {}={}",
                    m.id,
                    preset.name,
                    metric.get("label").and_then(|v| v.as_str()).unwrap_or(""),
                    value
                );
            }
        }
        world.reset();
        for p in &m.params {
            for &v in &[p.min, p.max, p.default] {
                world.set_param(p.key, v).unwrap();
                step(&mut world, 1);
            }
        }
        for a in &m.actions {
            world.action(a.key).unwrap();
            step(&mut world, 2);
        }
        world.render();
        assert!(
            !world.stage().cmds().is_empty(),
            "{} emitted no paint commands",
            m.id
        );
        assert!(!world.scope_painter().cmds().is_empty());
        for metric in metric_rows(&world) {
            let value = metric.get("value").and_then(|v| v.as_str()).unwrap_or("");
            let bad = value.contains("NaN") || value.contains("inf");
            assert!(
                !bad,
                "{} produced {}={}",
                m.id,
                metric.get("label").and_then(|v| v.as_str()).unwrap_or(""),
                value
            );
        }
        assert!(
            world.scope_painter().data().iter().all(|v| v.is_finite()),
            "{} produced non-finite scope",
            m.id
        );
        assert!(
            world.stage().data().iter().all(|v| v.is_finite()),
            "{} produced non-finite stage data",
            m.id
        );
    }
}

#[test]
fn double_pendulum_conserves_energy_without_damping() {
    let mut world = World::new("double_pendulum", 800.0, 700.0).unwrap();
    world.set_param("damping", 0.0).unwrap();
    world.reset();
    let e0 = mv(&world, "Total energy");
    step(&mut world, 150);
    let e1 = mv(&world, "Total energy");
    assert!(
        (e1 - e0).abs() < 0.04,
        "double pendulum energy drifted {e0} -> {e1}"
    );
}

#[test]
fn three_body_conserves_energy_and_angular_momentum() {
    let mut world = World::new("three_body", 800.0, 700.0).unwrap();
    let e0 = mv(&world, "Total energy");
    step(&mut world, 180);
    let e1 = mv(&world, "Total energy");
    let l = mv(&world, "Angular momentum");
    assert!(
        (e1 - e0).abs() < 0.01,
        "three-body energy drifted {e0} -> {e1}"
    );
    assert!(l.abs() < 0.01, "three-body angular momentum drifted to {l}");
    world.action("restore").unwrap();
    let rows = metric_rows(&world);
    let first = rows[0].get("value").and_then(|v| v.as_str()).unwrap_or("");
    assert_eq!(first, format!("{:.3}", e0));
}

#[test]
fn truss_matches_hand_checked_stiffness_solution() {
    let mut world = World::new("truss", 800.0, 700.0).unwrap();
    assert!((mv(&world, "Peak tension") - 116.7).abs() < 0.5);
    assert!((mv(&world, "Peak compression") - 133.3).abs() < 0.5);
    assert!((mv(&world, "Capacity used") - 66.7).abs() < 0.3);
    world.set_param("load", 0.0).unwrap();
    assert_eq!(mv(&world, "Capacity used"), 0.0);
    assert!(mv(&world, "Max deflection").abs() < 1e-6);
    world.set_param("depth", 0.9).unwrap();
    world.set_param("load", 180.0).unwrap();
    assert!(mv(&world, "Capacity used") > 180.0);
    world.set_param("depth", 1.5).unwrap();
    world.set_param("load", 80.0).unwrap();
    let d0 = mv(&world, "Max deflection");
    world.set_param("stiffness", 1.8).unwrap();
    let d1 = mv(&world, "Max deflection");
    assert!(
        d1 < d0 * 0.6,
        "stiffness did not reduce deflection ({d0} -> {d1})"
    );
}

#[test]
fn tuned_mass_damper_absorbs_most_of_the_resonance() {
    let world = World::new("damper", 800.0, 700.0).unwrap();
    let reduced = mv(&world, "Motion reduced");
    let bare = mv(&world, "Roof RMS · bare");
    let tmd = mv(&world, "Roof RMS · TMD");
    assert!(reduced > 55.0, "TMD only reduced motion by {reduced}%");
    assert!(bare > tmd * 2.0, "bare roof {bare} cm vs TMD roof {tmd} cm");
}

#[test]
fn piston_power_scales_with_speed_and_compression() {
    let mut world = World::new("piston", 800.0, 700.0).unwrap();
    let p0 = mv(&world, "Indicated power");
    let pk0 = mv(&world, "Peak pressure");
    assert!(p0 > 0.05 && p0 < 2.0, "unexpected power {p0}");
    world.set_param("rpm", 360.0).unwrap();
    let p1 = mv(&world, "Indicated power");
    assert!(
        (p1 / p0 - 2.0).abs() < 0.05,
        "power did not double with rpm: {p0} -> {p1}"
    );
    world.set_param("compression", 13.0).unwrap();
    let pk1 = mv(&world, "Peak pressure");
    assert!(
        pk1 > pk0 * 1.3,
        "compression ratio did not raise peak pressure ({pk0} -> {pk1})"
    );
}

#[test]
fn galton_board_builds_a_bell_curve() {
    let mut world = World::new("galton", 800.0, 700.0).unwrap();
    let landed = mv(&world, "Beads landed");
    let mean = mv(&world, "Mean bin");
    let std = mv(&world, "Std. deviation");
    assert!(landed >= 40.0, "warm-up landed only {landed} beads");
    assert!(mean.abs() < 0.45, "mean drifted to {mean}");
    assert!((std - 1.5).abs() < 0.45, "std {std} far from binomial 1.5");
    world.action("clear").unwrap();
    assert_eq!(mv(&world, "Beads landed"), 0.0);
    world.action("burst").unwrap();
    step(&mut world, 320);
    assert!(mv(&world, "Beads landed") > 40.0);
}

#[test]
fn aerofoil_obeys_kutta_joukowski_trends() {
    let mut world = World::new("aerofoil", 800.0, 700.0).unwrap();
    let cl_cruise = mv(&world, "Lift coefficient");
    assert!(cl_cruise > 0.5 && mv(&world, "Lift / drag") > 8.0);
    world.set_param("camber", 0.0).unwrap();
    world.set_param("alpha", 0.0).unwrap();
    assert!(mv(&world, "Lift coefficient").abs() < 0.02);
    world.set_param("alpha", 6.0).unwrap();
    let cl_pos = mv(&world, "Lift coefficient");
    assert!(cl_pos > 0.55 && cl_pos < 0.8, "unexpected CL {cl_pos}");
    world.set_param("alpha", -6.0).unwrap();
    assert!(mv(&world, "Lift coefficient") < -0.55);
    world.set_param("alpha", 6.0).unwrap();
    let l1 = mv(&world, "Lift force");
    world.set_param("wind", 60.0).unwrap();
    let l2 = mv(&world, "Lift force");
    assert!(
        (l2 / l1 - 4.0).abs() < 0.05,
        "lift did not scale with U²: {l1} -> {l2}"
    );
}

#[test]
fn wave_tank_sustains_interference_pattern() {
    let mut world = World::new("wave_tank", 800.0, 700.0).unwrap();
    assert!(
        mv(&world, "Bright fringes") >= 5.0,
        "too few fringes at startup"
    );
    let p0 = mv(&world, "Bright fringes");
    world.action("pulse").unwrap();
    step(&mut world, 300);
    assert!(
        mv(&world, "Bright fringes") >= 4.0,
        "fringe count collapsed after pebble: {}",
        mv(&world, "Bright fringes")
    );
    assert!(p0 >= 3.0);
}

#[test]
fn galaxy_collision_is_finite_after_sustained_evolution() {
    let mut world = World::new("galaxy", 800.0, 700.0).unwrap();
    let sep0 = mv(&world, "Core separation");
    assert!(
        sep0 > 0.2 && sep0 < 5.0,
        "unexpected initial core separation {sep0}"
    );
    for k in 0..150 {
        if k == 60 {
            world.action("replay").unwrap();
        }
        world.step(1.0 / 60.0).unwrap();
        let ms = mv(&world, "Mean speed");
        assert!(
            ms.is_finite() && ms > 0.0 && ms < 12.0,
            "runaway mean speed {ms}"
        );
    }
    assert_eq!(world.scope_size().0, 240.0);
    world.set_param("impact", -0.5).unwrap();
    world.set_param("spin", 1.2).unwrap();
    assert!(
        mv(&world, "Sim time") < 3.0,
        "param reset should restart the encounter"
    );
}

#[test]
fn cloth_stays_stable_under_gusts_and_drag() {
    let mut world = World::new("cloth", 800.0, 700.0).unwrap();
    world.pointer_down(520.0, 420.0);
    for k in 0..150 {
        if k == 40 {
            world.action("gust").unwrap();
        }
        if (80..110).contains(&k) {
            world.pointer_move(520.0 + 4.0 * (k - 79) as f64, 420.0);
        }
        if k == 110 {
            world.pointer_up(520.0 + 4.0 * 31.0, 420.0);
        }
        world.step(1.0 / 60.0).unwrap();
        let strain = mv(&world, "Peak strain");
        let speed = mv(&world, "Mean speed");
        assert!(
            strain.is_finite() && strain < 180.0,
            "cloth strain blew up: {strain}%"
        );
        assert!(
            speed.is_finite() && speed < 30.0,
            "cloth speed blew up: {speed}"
        );
    }
    world.action("reset").unwrap();
    assert!(mv(&world, "Peak strain") < 60.0);
}

#[test]
fn ising_orders_in_a_field_and_disorders_when_hot() {
    let mut world = World::new("ising", 800.0, 700.0).unwrap();
    assert!(
        mv(&world, "Magnetization |M|") > 0.05,
        "warm-start lattice is featureless"
    );
    // cold + positive field → strong positive order
    world.set_param("temperature", 0.7).unwrap();
    world.set_param("field", 0.5).unwrap();
    world.action("randomize").unwrap();
    step(&mut world, 90);
    assert!(
        mv(&world, "Magnetization |M|") > 0.75,
        "cold field did not polarise the lattice"
    );
    assert!(mv(&world, "Energy / spin") < -0.5);
    // hot + zero field → paramagnet
    world.set_param("temperature", 3.8).unwrap();
    world.set_param("field", 0.0).unwrap();
    world.action("randomize").unwrap();
    step(&mut world, 120);
    assert!(
        mv(&world, "Magnetization |M|") < 0.12,
        "hot lattice failed to disorder: {}",
        mv(&world, "Magnetization |M|")
    );
    world.action("up").unwrap();
    assert!(mv(&world, "Magnetization |M|") > 0.999);
    world.set_param("coupling", 1.4).unwrap();
    world.set_param("rate", 9.0).unwrap();
    assert!(!world.scope_painter().cmds().is_empty());
}

#[test]
fn reaction_diffusion_grows_patterns_and_respects_controls() {
    let mut world = World::new("reaction_diffusion", 800.0, 700.0).unwrap();
    let cov0 = mv(&world, "Coverage");
    assert!(
        cov0 > 8.0,
        "warm-start pattern has too little structure: {cov0}%"
    );
    assert!(mv(&world, "Mean B") > 0.01);
    let peak = mv(&world, "Peak B");
    assert!(peak > 0.2 && peak < 1.2, "unexpected peak B {peak}");
    world.action("clear").unwrap();
    assert_eq!(mv(&world, "Coverage"), 0.0);
    assert_eq!(mv(&world, "Mean B"), 0.0);
    world.action("inject").unwrap();
    step(&mut world, 80);
    let cov1 = mv(&world, "Coverage");
    assert!(cov1 > 0.0, "injected droplets failed to grow");
    world.set_param("feed", 0.0367).unwrap();
    world.set_param("kill", 0.0649).unwrap();
    world.set_param("diffusion", 1.2).unwrap();
    world.set_param("rate", 12.0).unwrap();
    world.action("restart").unwrap();
    assert!(mv(&world, "Iterations") > 500.0);
    assert!(mv(&world, "Coverage") > 0.0);
}

#[test]
fn slingshot_prewarms_into_a_flyby() {
    // World parameter initialisation re-launches the probe after Sim::new, so
    // reproduce the original 64-tick warm-up explicitly before the flyby run.
    let mut world = World::new("slingshot", 800.0, 700.0).unwrap();
    world.action("relaunch").unwrap();
    step(&mut world, 64);
    assert!(mv(&world, "Closest approach") < 2.0);
    step(&mut world, 90);
    let gain = mv(&world, "Speed gained");
    assert!(
        gain > 1.0,
        "probe did not gain speed from the flyby: {gain}"
    );
    assert!(mv(&world, "Closest approach") < 0.6);
}
