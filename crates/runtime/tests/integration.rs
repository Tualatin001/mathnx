#![allow(clippy::all)]
//! Automated verification for the pure-Rust KINETICA integration:
//!   * catalog metadata completeness and YAML mirror
//!   * deterministic fixed-step / presets / actions / pointer / resize replay
//!   * paint-list wire-format bounds for both stage and scope buffers
//!   * World runtime contract, error handling and scene serialisation
//!   * stability / anti-runaway checks across every model under abuse

use mathnx_gfx::Painter;
use mathnx_gfx::{
    CMD_LEN, FIELD_MIXWELL, FIELD_WAVE, KIND_BG, KIND_FIELD, KIND_LINE, KIND_POLY, KIND_SHAPE,
    KIND_TEXT, STRIDE_LINE, STRIDE_POLY, STRIDE_SHAPE, STRIDE_TEXT,
};
use mathnx_runtime::{World, WorldError};
use mathnx_sim::{catalog, catalog_yaml, model_at, model_by_id, Metric};
use std::collections::BTreeSet;

fn telemetry_rows(world: &World) -> Vec<Metric> {
    world.telemetry()
}

fn assert_finite_telemetry(world: &World, ctx: &str) {
    let rows = telemetry_rows(world);
    assert!(
        rows.len() >= 4,
        "{ctx}: expected at least 4 telemetry rows, got {}",
        rows.len()
    );
    for row in rows {
        let label = row.label;
        let value = row.value;
        let unit = row.unit;
        assert!(!label.is_empty(), "{ctx}: empty telemetry label");
        assert!(
            !value.is_empty(),
            "{ctx}: empty telemetry value for {label}"
        );
        assert!(
            !value.contains("NaN")
                && !value.contains("nan")
                && !value.contains("inf")
                && !value.contains("Inf"),
            "{ctx}: non-finite telemetry {label}={value}"
        );
        // If the value is a plain number (possibly signed/grouped/percent), it
        // must be finite and bounded (no runaway values).
        let cleaned = value
            .replace(',', "")
            .replace('−', "-")
            .replace('+', "")
            .replace('%', "")
            .replace('×', "")
            .trim()
            .to_string();
        if let Ok(v) = cleaned.parse::<f64>() {
            assert!(v.is_finite(), "{ctx}: parsed non-finite {label}");
            assert!(v.abs() < 1e12, "{ctx}: runaway telemetry {label}={value}");
        }
        let _ = unit;
    }
}

fn color_ok(c: &[f32]) -> bool {
    c.len() == 4
        && c.iter()
            .all(|v| v.is_finite() && *v >= -1e-6 && *v <= 1.0 + 1e-6)
}

/// Strict decoder/bounds check mirroring what `sim_paint.rs` expects from the
/// packed command stream. Returns the number of commands and fields seen.
fn validate_paint_list(p: &Painter, ctx: &str) -> (usize, usize) {
    let cmds = p.cmds();
    let data = p.data();
    let tex = p.tex();
    assert_eq!(
        cmds.len() % CMD_LEN,
        0,
        "{ctx}: cmds not a multiple of CMD_LEN"
    );
    let n_cmds = cmds.len() / CMD_LEN;
    assert!(n_cmds > 0, "{ctx}: paint list is empty");
    assert!(n_cmds < 30_000, "{ctx}: runaway command count {n_cmds}");
    assert!(
        data.len() < 4_000_000,
        "{ctx}: runaway data length {}",
        data.len()
    );
    assert!(
        tex.len() < 4_000_000,
        "{ctx}: runaway texture length {}",
        tex.len()
    );
    assert!(
        data.iter().all(|v| v.is_finite()),
        "{ctx}: non-finite float in data"
    );
    assert!(
        p.w.is_finite() && p.h.is_finite() && p.w > 0.0 && p.h > 0.0,
        "{ctx}: bad painter dims"
    );

    let mut field_count = 0usize;
    for (ci, c) in cmds.chunks_exact(CMD_LEN).enumerate() {
        let kind = c[0];
        let flags = c[1];
        let base = c[2];
        let count = c[3];
        assert!(base >= 0, "{ctx} cmd {ci}: negative base");
        assert!(count >= 0, "{ctx} cmd {ci}: negative count");
        let base_u = base as usize;
        let count_u = count as usize;
        let (cx, cy, cw, ch) = (c[4], c[5], c[6], c[7]);
        let no_clip = cx == -1 && cy == -1 && cw == -1 && ch == -1;
        assert!(
            no_clip || (cw >= 0 && ch >= 0),
            "{ctx} cmd {ci}: malformed clip {cx},{cy},{cw},{ch}"
        );
        match kind {
            KIND_SHAPE => {
                assert!(count_u > 0, "{ctx} cmd {ci}: empty shape batch");
                let end = base_u
                    .checked_add(count_u * STRIDE_SHAPE)
                    .unwrap_or(usize::MAX);
                assert!(
                    end <= data.len(),
                    "{ctx} cmd {ci}: shape batch OOB {end} > {}",
                    data.len()
                );
                for k in 0..count_u {
                    let o = base_u + k * STRIDE_SHAPE;
                    let s = &data[o..o + STRIDE_SHAPE];
                    assert!(s[0].is_finite() && s[1].is_finite());
                    assert!(
                        s[2] >= 0.0 && s[3] >= 0.0,
                        "{ctx}: negative shape half extents"
                    );
                    let cs = s[4];
                    let sn = s[5];
                    assert!(cs.is_finite() && sn.is_finite());
                    assert!(
                        (cs * cs + sn * sn - 1.0).abs() < 1e-3,
                        "{ctx} cmd {ci} shape {k}: non-unit rotation {cs},{sn}"
                    );
                    let kind_f = s[6];
                    assert!(
                        (0.0..=5.0).contains(&kind_f) && (kind_f - kind_f.round()).abs() < 1e-6
                    );
                    assert!(s[7].is_finite() && s[8].is_finite());
                    assert!(color_ok(&s[12..16]) && color_ok(&s[16..20]) && color_ok(&s[20..24]));
                }
            }
            KIND_LINE => {
                assert!(count_u > 0, "{ctx} cmd {ci}: empty line batch");
                let end = base_u
                    .checked_add(count_u * STRIDE_LINE)
                    .unwrap_or(usize::MAX);
                assert!(end <= data.len(), "{ctx} cmd {ci}: line batch OOB");
                for k in 0..count_u {
                    let o = base_u + k * STRIDE_LINE;
                    let s = &data[o..o + STRIDE_LINE];
                    assert!(
                        s[0].is_finite()
                            && s[1].is_finite()
                            && s[2].is_finite()
                            && s[3].is_finite()
                    );
                    assert!(
                        s[4].is_finite() && s[4] > 0.0,
                        "{ctx}: line width must be > 0"
                    );
                    assert!(
                        s[5] == 0.0 || s[5] == 1.0,
                        "{ctx}: line soft flag must be 0/1"
                    );
                    assert!(color_ok(&s[6..10]));
                }
            }
            KIND_POLY => {
                assert!(
                    count_u > 0 && count_u % 3 == 0,
                    "{ctx} cmd {ci}: poly count must be triples"
                );
                let end = base_u
                    .checked_add(count_u * STRIDE_POLY)
                    .unwrap_or(usize::MAX);
                assert!(end <= data.len(), "{ctx} cmd {ci}: poly batch OOB");
                for k in 0..count_u {
                    let o = base_u + k * STRIDE_POLY;
                    let s = &data[o..o + STRIDE_POLY];
                    assert!(s[0].is_finite() && s[1].is_finite());
                    assert!(color_ok(&s[2..6]));
                }
            }
            KIND_TEXT => {
                assert!(count_u > 0, "{ctx} cmd {ci}: empty text batch");
                let end = base_u
                    .checked_add(count_u * STRIDE_TEXT)
                    .unwrap_or(usize::MAX);
                assert!(end <= data.len(), "{ctx} cmd {ci}: text batch OOB");
                for k in 0..count_u {
                    let o = base_u + k * STRIDE_TEXT;
                    let s = &data[o..o + STRIDE_TEXT];
                    assert!(s[0].is_finite() && s[1].is_finite());
                    assert!(s[2].is_finite() && s[2] > 0.0);
                    assert!(s[3].is_finite() && s[3] > 0.0);
                    let cs = s[4];
                    let sn = s[5];
                    assert!(cs.is_finite() && sn.is_finite());
                    assert!(
                        (cs * cs + sn * sn - 1.0).abs() < 1e-3,
                        "{ctx}: text rotation non-unit"
                    );
                    for uv in &s[6..10] {
                        assert!(
                            uv.is_finite() && (0.0..=1.0).contains(uv),
                            "{ctx}: text uv out of range"
                        );
                    }
                    assert!(
                        s[6] < s[8] && s[7] < s[9],
                        "{ctx}: text uv rectangle invalid"
                    );
                    // Decoder relies on atlas grid alignment: u0 = col/16, v0 = row/9.
                    let col = (s[6] * 16.0).round();
                    let row = (s[7] * 9.0).round();
                    assert!(
                        (s[6] * 16.0 - col).abs() < 1e-4,
                        "{ctx}: glyph u0 not on 16-column grid"
                    );
                    assert!(
                        (s[7] * 9.0 - row).abs() < 1e-4,
                        "{ctx}: glyph v0 not on 9-row grid"
                    );
                    assert!((0.0..16.0).contains(&col) && (0.0..9.0).contains(&row));
                    assert!(col + row * 16.0 < 144.0);
                    assert!(color_ok(&s[10..14]));
                }
            }
            KIND_FIELD => {
                field_count += 1;
                assert_eq!(count, 1, "{ctx} cmd {ci}: field count must be 1");
                let end = base_u.checked_add(9).unwrap_or(usize::MAX);
                assert!(end <= data.len(), "{ctx} cmd {ci}: field data OOB");
                let s = &data[base_u..base_u + 9];
                assert!(s[0].is_finite() && s[1].is_finite());
                assert!(s[2].is_finite() && s[2] > 0.0);
                assert!(s[3].is_finite() && s[3] > 0.0);
                assert!(s[4].is_finite() && s[4] >= 0.0);
                assert!(s[5..9].iter().all(|v| v.is_finite()));
                let tex_off = c[8];
                let fw = c[9];
                let fh = c[10];
                let mode = c[11];
                assert!(tex_off >= 0, "{ctx} cmd {ci}: negative tex offset");
                assert!((1..=1024).contains(&fw) && (1..=1024).contains(&fh));
                assert!(
                    (0..=7).contains(&mode),
                    "{ctx} cmd {ci}: unknown field mode {mode}"
                );
                let rgba = (flags & 2) != 0;
                assert_eq!(
                    rgba,
                    matches!(mode, 4 | 5 | 6 | 7),
                    "{ctx} cmd {ci}: field format flag mismatch for mode {mode}"
                );
                assert!(
                    matches!(mode, 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7),
                    "{ctx} cmd {ci}: unexpected field mode {mode}"
                );
                let channels = if rgba { 4usize } else { 1usize };
                let bytes = fw as usize * fh as usize * channels;
                let tex_end = (tex_off as usize).checked_add(bytes).unwrap_or(usize::MAX);
                assert!(
                    tex_end <= tex.len(),
                    "{ctx} cmd {ci}: field texture OOB {tex_end} > {}",
                    tex.len()
                );
            }
            KIND_BG => {
                assert!(count_u <= 4, "{ctx} cmd {ci}: too many bg glows");
                let end = base_u.checked_add(10 + count_u * 8).unwrap_or(usize::MAX);
                assert!(end <= data.len(), "{ctx} cmd {ci}: bg data OOB");
                let s = &data[base_u..base_u + 10];
                assert!(color_ok(&s[0..4]) && color_ok(&s[4..8]));
                assert!(s[8].is_finite() && s[8] >= 0.0 && s[8] <= 1.0);
                for g in 0..count_u {
                    let o = base_u + 10 + g * 8;
                    let gs = &data[o..o + 8];
                    assert!(gs[0..4].iter().all(|v| v.is_finite()));
                    assert!(gs[2] >= 0.0 && gs[3] >= 0.0);
                    assert!(color_ok(&gs[4..8]));
                }
            }
            other => panic!("{ctx} cmd {ci}: unknown paint kind {other}"),
        }
    }
    (n_cmds, field_count)
}

fn assert_world_paint_ok(world: &World, ctx: &str) -> (usize, usize) {
    let (stage_cmds, stage_fields) = validate_paint_list(world.stage(), &format!("{ctx} stage"));
    let (scope_cmds, _) = validate_paint_list(world.scope_painter(), &format!("{ctx} scope"));
    let stats = world.stats();
    let stage_cmd_count = stats.stage_cmds_len.max(0) as usize / CMD_LEN;
    let scope_cmd_count = stats.scope_cmds_len.max(0) as usize / CMD_LEN;
    assert_eq!(stats.stage_cmds_len as usize, world.stage().cmds().len());
    assert_eq!(stats.stage_data_len as usize, world.stage().data().len());
    assert_eq!(stats.stage_tex_len as usize, world.stage().tex().len());
    assert_eq!(
        stats.scope_cmds_len as usize,
        world.scope_painter().cmds().len()
    );
    assert_eq!(
        stats.scope_data_len as usize,
        world.scope_painter().data().len()
    );
    assert_eq!(
        stats.scope_tex_len as usize,
        world.scope_painter().tex().len()
    );
    assert_eq!(stats.stage_draw_calls as usize, stage_cmd_count);
    assert_eq!(stats.scope_draw_calls as usize, scope_cmd_count);
    assert_eq!(stats.field_count as usize, stage_fields);
    assert!(stage_cmds > 0 && scope_cmds > 0);
    // descriptor YAML mirrors field commands and stays valid YAML
    let fields: Vec<serde_yaml_ng::Value> = serde_yaml_ng::from_str(&world.fields_yaml()).unwrap();
    assert_eq!(fields.len(), stage_fields, "{ctx}: fields_yaml mismatch");
    (stage_cmds, stage_fields)
}

#[test]
fn catalog_metadata_complete_and_yaml_matches() {
    let cat = catalog();
    assert_eq!(cat.len(), 20, "expected 20 catalog models");
    let mut ids = BTreeSet::new();
    let mut categories = BTreeSet::new();
    for (i, m) in cat.iter().enumerate() {
        assert_eq!(m.index, i, "{} index mismatch", m.id);
        assert!(ids.insert(m.id), "duplicate model id {}", m.id);
        assert!(model_by_id(m.id).is_some());
        assert_eq!(model_at(i).unwrap().id, m.id);
        categories.insert(m.category);
        assert!(!m.category.is_empty() && !m.category_label.is_empty());
        assert!(m.accent.starts_with('#') && m.accent.len() == 7);
        assert!(m.accent[1..].chars().all(|c| c.is_ascii_hexdigit()));
        for text in [
            m.title_plain,
            m.title_serif,
            m.kicker,
            m.description,
            m.hint,
            m.formula,
            m.scope_title,
        ] {
            assert!(!text.trim().is_empty(), "{} has empty metadata field", m.id);
        }
        assert!(!m.paper_title.trim().is_empty() || m.paper_tag.is_empty());
        if !m.paper_url.is_empty() {
            assert!(
                m.paper_url.starts_with("http"),
                "{} paper url {}",
                m.id,
                m.paper_url
            );
        }
        assert!(!m.scope_legend.is_empty(), "{} scope legend", m.id);
        assert!(!m.params.is_empty(), "{} params", m.id);
        let mut pkeys = BTreeSet::new();
        for p in &m.params {
            assert!(pkeys.insert(p.key), "{} duplicate param {}", m.id, p.key);
            assert!(!p.key.is_empty() && !p.label.is_empty());
            assert!(
                p.min.is_finite()
                    && p.max.is_finite()
                    && p.step.is_finite()
                    && p.default.is_finite()
            );
            assert!(p.min < p.max && p.step > 0.0);
            assert!(p.default >= p.min && p.default <= p.max);
            assert!(p.decimals <= 6);
            assert!(!p.unit.contains("NaN"));
        }
        assert!(!m.presets.is_empty(), "{} has no presets", m.id);
        let mut pnames = BTreeSet::new();
        for preset in &m.presets {
            assert!(
                pnames.insert(preset.name),
                "{} duplicate preset {}",
                m.id,
                preset.name
            );
            assert!(!preset.name.is_empty());
            assert!(!preset.values.is_empty());
            for (k, v) in &preset.values {
                let p = m
                    .params
                    .iter()
                    .find(|p| p.key == *k)
                    .unwrap_or_else(|| panic!("{} preset references unknown param {k}", m.id));
                assert!(
                    v.is_finite() && *v >= p.min && *v <= p.max,
                    "{} preset {k} out of range",
                    m.id
                );
            }
        }
        let mut akeys = BTreeSet::new();
        for a in &m.actions {
            assert!(akeys.insert(a.key), "{} duplicate action {}", m.id, a.key);
            assert!(!a.key.is_empty() && !a.label.is_empty());
        }
        if m.category == "frontier" {
            assert!(
                !m.paper_tag.is_empty() && !m.paper_title.is_empty() && !m.paper_url.is_empty()
            );
        }
    }
    assert!(categories.len() >= 6);
    for cat in [
        "orbits",
        "mechanics",
        "engineering",
        "fluids",
        "emergent",
        "frontier",
    ] {
        assert!(categories.contains(cat), "missing category {cat}");
    }
    // YAML catalog mirrors the Rust metadata without duplicating it by hand.
    let catalog_yaml_rows: Vec<serde_yaml_ng::Value> =
        serde_yaml_ng::from_str(&catalog_yaml()).unwrap();
    assert_eq!(catalog_yaml_rows.len(), catalog().len());
    for (j, m) in catalog_yaml_rows.iter().zip(cat.iter()) {
        assert_eq!(j.get("id").and_then(|v| v.as_str()), Some(m.id));
        assert_eq!(j.get("category").and_then(|v| v.as_str()), Some(m.category));
        assert_eq!(j.get("formula").and_then(|v| v.as_str()), Some(m.formula));
        assert_eq!(
            j.get("params")
                .and_then(|v| v.as_sequence())
                .map(|a| a.len()),
            Some(m.params.len())
        );
        assert_eq!(
            j.get("presets")
                .and_then(|v| v.as_sequence())
                .map(|a| a.len()),
            Some(m.presets.len())
        );
        assert_eq!(
            j.get("actions")
                .and_then(|v| v.as_sequence())
                .map(|a| a.len()),
            Some(m.actions.len())
        );
    }
}

#[test]
fn deterministic_fixed_step_presets_actions_pointer_and_resize() {
    for m in catalog() {
        let run = |id: &str, meta: &mathnx_sim::ModelMeta| -> World {
            let mut w = World::new(id, 720.0, 480.0).unwrap();
            for _ in 0..6 {
                w.advance(1.0 / 60.0).unwrap();
            }
            w.apply_preset_index(0).unwrap();
            if let Some(a) = meta.actions.first() {
                w.action(a.key).unwrap();
            }
            w.pointer_down(200.0, 180.0);
            w.pointer_move(260.0, 220.0);
            w.pointer_up(260.0, 220.0);
            w.wheel(-120.0);
            let pkey = meta.params[0].key;
            let mid = 0.5 * (meta.params[0].min + meta.params[0].max);
            w.set_param(pkey, mid).unwrap();
            w.resize(640.0, 420.0).unwrap();
            for _ in 0..3 {
                w.advance(1.0 / 60.0).unwrap();
            }
            w
        };
        let a = run(m.id, &m);
        let b = run(m.id, &m);
        let sa = a.stats();
        let sb = b.stats();
        assert_eq!(sa.ticks, sb.ticks, "{} deterministic ticks", m.id);
        assert!(
            (sa.sim_time - sb.sim_time).abs() < 1e-12,
            "{} deterministic sim time",
            m.id
        );
        assert_eq!(
            a.telemetry_yaml(),
            b.telemetry_yaml(),
            "{} deterministic telemetry",
            m.id
        );
        assert_eq!(
            a.stage().cmds(),
            b.stage().cmds(),
            "{} deterministic stage cmds",
            m.id
        );
        assert_eq!(
            a.stage().data(),
            b.stage().data(),
            "{} deterministic stage data",
            m.id
        );
        assert_eq!(
            a.stage().tex(),
            b.stage().tex(),
            "{} deterministic stage tex",
            m.id
        );
        assert_eq!(
            a.scope_painter().cmds(),
            b.scope_painter().cmds(),
            "{} deterministic scope cmds",
            m.id
        );
        assert_eq!(
            a.scope_painter().data(),
            b.scope_painter().data(),
            "{} deterministic scope data",
            m.id
        );
        assert_world_paint_ok(&a, &format!("{} deterministic", m.id));
        assert_finite_telemetry(&a, &format!("{} deterministic", m.id));
        assert!((a.width() - 640.0).abs() < 1e-9 && (a.height() - 420.0).abs() < 1e-9);
        assert!(a.sim_time() < 0.2, "{} resize should reset sim clock", m.id);
        for p in &m.params {
            let v = a.param_value(p.key).unwrap();
            assert!(v >= p.min && v <= p.max, "{} param clamped", m.id);
        }
    }
}

#[test]
fn stress_all_models_presets_actions_params_pointer_resize() {
    let field_models = [
        "wave_tank",
        "ising",
        "reaction_diffusion",
        "mixwell",
        "geotransport",
        "mpm_lite",
    ];
    for m in catalog() {
        let mut w = World::new(m.id, 640.0, 420.0).unwrap();
        let ctx = m.id.to_string();
        assert_world_paint_ok(&w, &format!("{ctx} initial"));
        assert_finite_telemetry(&w, &format!("{ctx} initial"));
        if field_models.contains(&m.id) {
            let (_, fields) = assert_world_paint_ok(&w, &format!("{ctx} initial fields"));
            assert!(fields >= 1, "{ctx} should emit at least one field texture");
        }

        // pause / single-step / fixed-step contract
        w.set_paused(true);
        let t0 = w.stats().ticks;
        assert_eq!(w.advance(1.0).unwrap(), 0);
        assert_eq!(w.stats().ticks, t0);
        w.step_once().unwrap();
        assert_eq!(w.stats().ticks, t0 + 1);
        w.set_paused(false);
        w.set_time_scale(2.0).unwrap();
        let n = w.advance(1.0 / 60.0).unwrap();
        assert!((1..=2).contains(&n), "{ctx} time scale 2 ticks={n}");
        w.set_time_scale(0.0).unwrap();
        assert_eq!(w.advance(1.0 / 60.0).unwrap(), 0);
        w.set_time_scale(1.0).unwrap();
        w.set_tick_rate(120.0).unwrap();
        assert_eq!(w.advance(1.0 / 60.0).unwrap(), 2);
        w.set_tick_rate(60.0).unwrap();
        assert_world_paint_ok(&w, &format!("{ctx} transport"));

        // every parameter extreme / default
        for p in &m.params {
            for v in [p.min, p.max, p.default] {
                let applied = w.set_param(p.key, v).unwrap();
                assert!(
                    (applied - v).abs() < 1e-9,
                    "{ctx} param {} clamp {v} -> {applied}",
                    p.key
                );
                let got = w.get_param(p.key).unwrap();
                assert!((got - v).abs() < 1e-9);
                assert_world_paint_ok(&w, &format!("{ctx} param {}={v}", p.key));
                assert_finite_telemetry(&w, &format!("{ctx} param {}={v}", p.key));
            }
            // out-of-range values must clamp, not panic
            assert!((w.set_param(p.key, p.min - 1e6).unwrap() - p.min).abs() < 1e-9);
            assert!((w.set_param(p.key, p.max + 1e6).unwrap() - p.max).abs() < 1e-9);
            w.set_param(p.key, p.default).unwrap();
        }
        w.step(1.0 / 60.0).unwrap();
        assert_world_paint_ok(&w, &format!("{ctx} params"));

        // every preset
        for (pi, preset) in m.presets.iter().enumerate() {
            w.apply_preset_index(pi).unwrap();
            for (k, v) in &preset.values {
                assert!(
                    (w.param_value(k).unwrap() - v).abs() < 1e-9,
                    "{ctx} preset {}",
                    preset.name
                );
            }
            w.step(1.0 / 60.0).unwrap();
            assert_world_paint_ok(&w, &format!("{ctx} preset {}", preset.name));
            assert_finite_telemetry(&w, &format!("{ctx} preset {}", preset.name));
        }
        // apply by name as well
        let first_name = m.presets[0].name;
        w.apply_preset(first_name).unwrap();
        assert!(w.apply_preset("definitely-not-a-preset").is_err());

        // every action
        for a in &m.actions {
            w.action(a.key).unwrap();
            w.step(1.0 / 60.0).unwrap();
            assert_world_paint_ok(&w, &format!("{ctx} action {}", a.key));
            assert_finite_telemetry(&w, &format!("{ctx} action {}", a.key));
        }
        assert!(w.action("definitely-not-an-action").is_err());

        // pointer drag / hover / wheel + step consumption
        w.pointer_down(220.0, 160.0);
        w.pointer_move(280.0, 230.0);
        w.wheel(140.0);
        w.step(1.0 / 60.0).unwrap();
        w.pointer_move(300.0, 250.0);
        w.pointer_up(300.0, 250.0);
        w.step(1.0 / 60.0).unwrap();
        w.clear_input();
        assert_world_paint_ok(&w, &format!("{ctx} pointer"));
        assert_finite_telemetry(&w, &format!("{ctx} pointer"));

        // resize + scope size + paint
        w.resize(480.0, 320.0).unwrap();
        assert!((w.width() - 480.0).abs() < 1e-9 && (w.height() - 320.0).abs() < 1e-9);
        assert_eq!(w.sim_time(), 0.0);
        w.set_scope_size(260.0, 110.0).unwrap();
        assert_eq!(w.scope_size(), (260.0, 110.0));
        assert!((w.scope_painter().w - 260.0).abs() < 1e-6);
        assert!((w.scope_painter().h - 110.0).abs() < 1e-6);
        w.step(1.0 / 60.0).unwrap();
        assert_world_paint_ok(&w, &format!("{ctx} resize small"));
        w.resize(900.0, 560.0).unwrap();
        for _ in 0..2 {
            w.step(1.0 / 60.0).unwrap();
        }
        assert_world_paint_ok(&w, &format!("{ctx} resize large"));
        assert_finite_telemetry(&w, &format!("{ctx} final"));

        let s = w.stats();
        for val in [
            s.fixed_hz,
            s.fixed_dt,
            s.time_scale,
            s.accumulator,
            s.sim_time,
            s.wall_time,
            s.width,
            s.height,
            s.scope_width,
            s.scope_height,
        ] {
            assert!(val.is_finite(), "{ctx} non-finite stat");
            assert!(val.abs() < 1e9, "{ctx} runaway stat {val}");
        }
        assert!(s.ticks < 100_000);
        assert!(s.stage_draw_calls < 30_000 && s.scope_draw_calls < 30_000);
    }
}

#[test]
fn world_runtime_errors_scene_and_fields_contract() {
    assert!(matches!(
        World::new("nope", 640.0, 480.0),
        Err(WorldError::UnknownModel(_))
    ));
    assert!(matches!(
        World::new("orrery", 0.0, 480.0),
        Err(WorldError::InvalidArgument(_))
    ));
    assert!(matches!(
        World::new("orrery", 640.0, f64::NAN),
        Err(WorldError::InvalidArgument(_))
    ));
    assert!(World::from_index(catalog().len(), 640.0, 480.0).is_err());
    assert_eq!(
        World::from_index(0, 640.0, 480.0).unwrap().model_id(),
        "orrery"
    );

    let mut w = World::new("orrery", 640.0, 480.0).unwrap();
    assert_eq!(w.model_id(), "orrery");
    assert_eq!(w.model_index(), 0);
    assert_eq!(w.meta().id, "orrery");
    assert_eq!(w.stats().abi_version, mathnx_runtime::ABI_VERSION);
    assert!(matches!(
        w.set_param("missing", 1.0),
        Err(WorldError::UnknownParam(_))
    ));
    assert!(matches!(
        w.get_param("missing"),
        Err(WorldError::UnknownParam(_))
    ));
    assert!(matches!(
        w.set_param("tilt", f64::INFINITY),
        Err(WorldError::InvalidValue(_))
    ));
    assert!(matches!(
        w.apply_preset("nope"),
        Err(WorldError::UnknownPreset(_))
    ));
    assert!(matches!(
        w.action("nope"),
        Err(WorldError::UnknownAction(_))
    ));
    assert!(matches!(w.step(0.0), Err(WorldError::InvalidValue(_))));
    assert!(matches!(w.step(-1.0), Err(WorldError::InvalidValue(_))));
    assert!(matches!(w.step(1.0), Err(WorldError::InvalidValue(_))));
    assert!(matches!(w.advance(-1.0), Err(WorldError::InvalidValue(_))));
    assert!(matches!(
        w.advance(f64::NAN),
        Err(WorldError::InvalidValue(_))
    ));
    assert!(matches!(
        w.set_time_scale(f64::NAN),
        Err(WorldError::InvalidValue(_))
    ));
    assert_eq!(
        w.set_time_scale(999.0).unwrap(),
        mathnx_runtime::MAX_TIME_SCALE
    );
    assert_eq!(w.set_time_scale(1.0).unwrap(), 1.0);
    assert!(matches!(
        w.set_tick_rate(f64::INFINITY),
        Err(WorldError::InvalidValue(_))
    ));
    assert_eq!(w.set_tick_rate(1.0).unwrap(), mathnx_runtime::MIN_TICK_RATE);
    assert_eq!(
        w.set_tick_rate(9999.0).unwrap(),
        mathnx_runtime::MAX_TICK_RATE
    );
    w.set_tick_rate(60.0).unwrap();
    assert!(matches!(
        w.set_max_substeps(0),
        Err(WorldError::InvalidValue(_))
    ));
    assert!(matches!(
        w.set_max_substeps(999),
        Err(WorldError::InvalidValue(_))
    ));
    assert_eq!(w.set_max_substeps(4).unwrap(), 4);
    assert!(matches!(
        w.resize(1.0, 100.0),
        Err(WorldError::InvalidArgument(_))
    ));
    assert!(matches!(
        w.set_scope_size(0.0, 100.0),
        Err(WorldError::InvalidArgument(_))
    ));

    // scene YAML round-trip and transactional failure
    w.set_param("tilt", 42.0).unwrap();
    w.set_time_scale(1.5).unwrap();
    w.set_tick_rate(90.0).unwrap();
    w.set_paused(true);
    let scene = w.scene_yaml();
    let mut w2 = World::new("three_body", 500.0, 400.0).unwrap();
    w2.load_scene_yaml(&scene).unwrap();
    assert_eq!(w2.model_id(), "orrery");
    assert_eq!(w2.param_value("tilt").unwrap(), 42.0);
    assert!((w2.time_scale() - 1.5).abs() < 1e-9);
    assert!((w2.tick_rate_hz() - 90.0).abs() < 1e-9);
    assert!(w2.is_paused());
    // scene YAML stores the viewport size but loading keeps the host size.
    assert_eq!(w2.width(), 500.0);
    assert_eq!(w2.height(), 400.0);
    for bad in [
        ":",
        "[]",
        "model: unknown\n",
        "paused: maybe\n",
        "params:\n  tilt: nope\n",
        "time_scale: fast\n",
    ] {
        let before = w2.scene_yaml();
        assert!(
            w2.load_scene_yaml(bad).is_err(),
            "bad scene accepted: {bad}"
        );
        assert_eq!(w2.scene_yaml(), before, "failed scene load mutated world");
    }
    // params_yaml mirrors clamp state
    let pj: serde_yaml_ng::Value = serde_yaml_ng::from_str(&w2.params_yaml()).unwrap();
    assert_eq!(pj.get("tilt").and_then(|v| v.as_f64()), Some(42.0));
    // resizing preserves parameter values but resets clock
    w2.resize(700.0, 500.0).unwrap();
    assert_eq!(w2.param_value("tilt").unwrap(), 42.0);
    assert_eq!(w2.sim_time(), 0.0);
    assert_eq!(w2.wall_time(), 0.0);

    // switching models and resetting
    w2.set_paused(false);
    w2.load_model("ising").unwrap();
    assert_eq!(w2.model_id(), "ising");
    assert_eq!(w2.stats().ticks, 0);
    assert_world_paint_ok(&w2, "loaded ising");
    w2.reset();
    assert_world_paint_ok(&w2, "reset ising");

    // fields descriptor for a field model
    let mut fw = World::new("wave_tank", 640.0, 480.0).unwrap();
    fw.step(1.0 / 60.0).unwrap();
    let fields: Vec<serde_yaml_ng::Value> = serde_yaml_ng::from_str(&fw.fields_yaml()).unwrap();
    assert_eq!(fields.len(), fw.stats().field_count as usize);
    assert!(!fields.is_empty());
    for f in fields {
        assert_eq!(f.get("format").and_then(|v| v.as_str()), Some("r8"));
        assert_eq!(f.get("channels").and_then(|v| v.as_u64()), Some(1));
        assert_eq!(
            f.get("mode").and_then(|v| v.as_i64()),
            Some(FIELD_WAVE as i64)
        );
        let w_ = f.get("width").and_then(|v| v.as_u64()).unwrap();
        let h_ = f.get("height").and_then(|v| v.as_u64()).unwrap();
        let bytes = f.get("tex_bytes").and_then(|v| v.as_u64()).unwrap();
        assert_eq!(bytes, w_ * h_);
    }
    let mut mw = World::new("mixwell", 640.0, 480.0).unwrap();
    mw.step(1.0 / 60.0).unwrap();
    let fields: Vec<serde_yaml_ng::Value> = serde_yaml_ng::from_str(&mw.fields_yaml()).unwrap();
    assert!(!fields.is_empty());
    for f in fields {
        assert_eq!(f.get("format").and_then(|v| v.as_str()), Some("rgba8"));
        assert_eq!(f.get("channels").and_then(|v| v.as_u64()), Some(4));
        assert_eq!(
            f.get("mode").and_then(|v| v.as_i64()),
            Some(FIELD_MIXWELL as i64)
        );
    }
}

#[test]
fn fixed_step_advance_catches_up_and_drops_backlog() {
    let mut w = World::new("orrery", 640.0, 480.0).unwrap();
    w.set_tick_rate(60.0).unwrap();
    w.set_max_substeps(8).unwrap();
    assert_eq!(w.advance(1.0 / 60.0).unwrap(), 1);
    assert_eq!(w.advance(1.0 / 120.0).unwrap(), 0);
    assert_eq!(w.advance(1.0 / 120.0).unwrap(), 1);
    // half-second frame produces at most max_substeps and drops backlog
    assert_eq!(w.advance(0.5).unwrap(), 8);
    assert_eq!(w.advance(0.0).unwrap(), 0);
    w.set_tick_rate(10.0).unwrap();
    assert_eq!(w.advance(0.15).unwrap(), 1);
    w.set_tick_rate(240.0).unwrap();
    assert_eq!(w.advance(1.0 / 60.0).unwrap(), 4);
    // paused advance still renders and consumes input but executes no ticks
    w.set_paused(true);
    let t = w.stats().ticks;
    assert_eq!(w.advance(1.0).unwrap(), 0);
    assert_eq!(w.stats().ticks, t);
    assert!(w.stats().frames > 0);
    assert_world_paint_ok(&w, "catch-up");
}

#[test]
fn paint_stream_covers_every_renderer_command_and_field_mode() {
    let mut kinds = BTreeSet::new();
    let mut modes = BTreeSet::new();
    let mut saw_soft_line = false;
    let mut saw_poly_gradient = false;
    for m in catalog() {
        let mut w = World::new(m.id, 720.0, 480.0).unwrap();
        for _ in 0..2 {
            w.step(1.0 / 60.0).unwrap();
        }
        let cmds = w.stage().cmds();
        assert_eq!(cmds.len() % CMD_LEN, 0);
        for c in cmds.chunks_exact(CMD_LEN) {
            kinds.insert(c[0]);
            if c[0] == KIND_FIELD {
                modes.insert(c[11]);
            }
            if c[0] == KIND_LINE {
                let base = c[2] as usize;
                let n = c[3] as usize;
                for k in 0..n {
                    let o = base + k * STRIDE_LINE;
                    if w.stage().data().get(o + 5).copied().unwrap_or(0.0) > 0.5 {
                        saw_soft_line = true;
                    }
                }
            }
            if c[0] == KIND_POLY {
                let base = c[2] as usize;
                let n = c[3] as usize;
                for t in 0..(n / 3) {
                    let o = base + t * 3 * STRIDE_POLY;
                    let d = w.stage().data();
                    let c0 = &d[o + 2..o + 6];
                    let c1 = &d[o + STRIDE_POLY + 2..o + STRIDE_POLY + 6];
                    let c2 = &d[o + 2 * STRIDE_POLY + 2..o + 2 * STRIDE_POLY + 6];
                    let diff = |a: &[f32], b: &[f32]| -> f32 {
                        a.iter()
                            .zip(b.iter())
                            .map(|(x, y)| (x - y).abs())
                            .fold(0.0, f32::max)
                    };
                    if diff(c0, c1) > 0.16 || diff(c1, c2) > 0.16 || diff(c2, c0) > 0.16 {
                        saw_poly_gradient = true;
                    }
                }
            }
        }
        assert_world_paint_ok(&w, &format!("coverage {}", m.id));
    }
    for k in [
        KIND_SHAPE, KIND_LINE, KIND_POLY, KIND_TEXT, KIND_FIELD, KIND_BG,
    ] {
        assert!(
            kinds.contains(&k),
            "paint stream never emitted command kind {k}"
        );
    }
    for mode in [0, 2, 3, 4, 5, 6, 7] {
        assert!(
            modes.contains(&mode),
            "paint stream never emitted field mode {mode}"
        );
    }
    assert!(
        saw_soft_line,
        "paint stream never exercised soft bloom lines"
    );
    assert!(
        saw_poly_gradient,
        "paint stream never exercised vertex-colour gradients"
    );
}

#[test]
fn paused_pointer_interaction_is_live_without_advancing_time() {
    let mut orrery = World::new("orrery", 800.0, 600.0).unwrap();
    orrery.advance(1.0 / 60.0).unwrap();
    orrery.set_paused(true);
    let ticks = orrery.stats().ticks;
    let before = orrery.stage().data().to_vec();
    orrery.pointer_down(400.0, 300.0);
    orrery.advance(1.0 / 60.0).unwrap();
    orrery.pointer_move(500.0, 330.0);
    orrery.advance(1.0 / 60.0).unwrap();
    orrery.pointer_up(500.0, 330.0);
    orrery.advance(1.0 / 60.0).unwrap();
    assert_ne!(
        before,
        orrery.stage().data(),
        "paused orbit drag must repaint"
    );
    assert_eq!(
        orrery.stats().ticks,
        ticks,
        "paused drag must not step physics"
    );

    let mut sling = World::new("slingshot", 800.0, 600.0).unwrap();
    sling.set_paused(true);
    sling.advance(1.0 / 60.0).unwrap();
    let before = sling.stage().data().to_vec();
    sling.pointer_down(430.0, 300.0);
    sling.advance(1.0 / 60.0).unwrap();
    sling.pointer_move(520.0, 350.0);
    sling.advance(1.0 / 60.0).unwrap();
    assert_ne!(
        before,
        sling.stage().data(),
        "paused aim drag must update prediction"
    );
    assert_eq!(sling.stats().ticks, 0);

    let mut cloth = World::new("cloth3d", 800.0, 600.0).unwrap();
    cloth.set_paused(true);
    cloth.advance(1.0 / 60.0).unwrap();
    let before = cloth.stage().data().to_vec();
    cloth.pointer_down(400.0, 320.0);
    cloth.advance(1.0 / 60.0).unwrap();
    cloth.pointer_move(480.0, 380.0);
    cloth.advance(1.0 / 60.0).unwrap();
    assert_ne!(
        before,
        cloth.stage().data(),
        "paused cloth drag/camera must repaint"
    );
    assert_eq!(cloth.stats().ticks, 0);
}
