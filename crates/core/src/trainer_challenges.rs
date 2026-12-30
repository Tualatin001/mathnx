#![allow(clippy::all)]
//! Canonical trainer challenge bank loaded from `data/trainer_challenges.yaml`.
//!
//! Forge, Systems, Matrix and Number Line puzzles were migrated from the original
//! interactive trainer definitions into canonical YAML. This module is the single typed Rust view of
//! the full canonical challenge bank, including metadata, validation and the
//! pure-Rust solver/check helpers shared by the Dioxus components and tests.

use crate::eval::eval_expr;
use crate::expr::{build_scene, normalize_expr, parse_line, GraphLine, GraphScene};
use crate::model::PresetItem;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

pub const SCHEMA: &str = "lattice.trainer_challenges";
pub const VERSION: u32 = 1;
pub const RAW_YAML: &str = include_str!("../../../data/trainer_challenges.yaml");

// ── Shared geometry ──────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct TrainerView {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
}

impl TrainerView {
    pub fn is_valid(&self) -> bool {
        [self.x_min, self.x_max, self.y_min, self.y_max]
            .iter()
            .all(|v| v.is_finite())
            && self.x_min < self.x_max
            && self.y_min < self.y_max
    }
    pub fn tuple(&self) -> (f64, f64, f64, f64) {
        (self.x_min, self.x_max, self.y_min, self.y_max)
    }
}

// ── Metadata ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct TrainerMode {
    pub mode: String,
    pub title: String,
    pub eyebrow: String,
    pub icon: String,
    pub color: String,
    pub total: usize,
    pub xp: u32,
    pub desc: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct TrackMeta {
    pub mode: String,
    pub title: String,
    pub tag: String,
    pub icon: String,
    pub color: String,
    pub desc: String,
    pub meta: String,
    pub preview: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BaseShape {
    pub id: String,
    pub label: String,
    pub expr: String,
    pub display: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BlockDef {
    pub label: String,
    pub arrow: String,
    pub group: String,
    pub has_value: bool,
    pub default: Option<f64>,
    pub min: Option<f64>,
    pub verb: String,
}

// ── Forge / Systems / Matrix / Number Line challenges ────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct ForgeBlock {
    #[serde(rename = "type")]
    pub kind: String,
    pub value: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct ForgeChallenge {
    pub id: String,
    pub title: String,
    pub brief: String,
    pub hint: String,
    pub base: String,
    pub blocks: Vec<ForgeBlock>,
    pub target_expr: String,
    pub view: TrainerView,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct SystemChallenge {
    pub id: String,
    pub title: String,
    pub tag: String,
    pub intro: String,
    pub formula: String,
    pub question: String,
    pub options: Vec<String>,
    pub correct: usize,
    pub explanation: String,
    pub view: TrainerView,
    pub items: Vec<PresetItem>,
    pub autoplay: bool,
    pub lock_sliders: bool,
}

impl SystemChallenge {
    pub fn system_lines(&self) -> Vec<GraphLine> {
        self.items.iter().map(parse_line).collect()
    }
    pub fn default_sliders(&self) -> BTreeMap<String, f64> {
        self.system_lines()
            .iter()
            .filter_map(|l| l.slider.as_ref().map(|s| (s.name.clone(), s.value)))
            .collect()
    }
    pub fn scene(&self, sliders: &BTreeMap<String, f64>) -> GraphScene {
        build_scene(&self.system_lines(), sliders, self.view.tuple())
    }
    pub fn check_choice(&self, choice: usize) -> bool {
        choice == self.correct
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct MatrixChallenge {
    pub id: String,
    pub title: String,
    pub prompt: String,
    pub hint: String,
    pub target: [[f64; 2]; 2],
    pub explanation: String,
    pub verdict: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct NumberLinePoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct NumberLineTarget {
    pub a: NumberLinePoint,
    pub b: NumberLinePoint,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct NumberLineChallenge {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub prompt: String,
    pub hint: String,
    pub start: NumberLinePoint,
    pub end: NumberLinePoint,
    pub target: NumberLineTarget,
    pub explanation: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct TrainerChallengesFile {
    pub schema: String,
    pub version: u32,
    pub modes: BTreeMap<String, TrainerMode>,
    pub tracks: Vec<TrackMeta>,
    pub base_shapes: Vec<BaseShape>,
    pub block_defs: BTreeMap<String, BlockDef>,
    pub forge: Vec<ForgeChallenge>,
    pub systems: Vec<SystemChallenge>,
    pub matrix: Vec<MatrixChallenge>,
    pub numberline: Vec<NumberLineChallenge>,
}

// ── Loader / validation ──────────────────────────────────────────────────────

pub fn file() -> &'static TrainerChallengesFile {
    static CELL: OnceLock<TrainerChallengesFile> = OnceLock::new();
    CELL.get_or_init(|| {
        parse(RAW_YAML)
            .unwrap_or_else(|e| panic!("data/trainer_challenges.yaml failed validation: {e}"))
    })
}

/// Validate the YAML envelope, deserialize and run semantic validation.
pub fn parse(raw: &str) -> Result<TrainerChallengesFile, String> {
    crate::schema::validate_envelope(raw, SCHEMA, VERSION)?;
    let file: TrainerChallengesFile =
        serde_yaml_ng::from_str(raw).map_err(|e| format!("parse failed: {e}"))?;
    if file.schema != SCHEMA {
        return Err(format!(
            "unsupported schema '{}' (expected '{SCHEMA}')",
            file.schema
        ));
    }
    if file.version != VERSION {
        return Err(format!(
            "unsupported schema version {} (supported: {VERSION})",
            file.version
        ));
    }
    validate(&file).map_err(|errs| errs.join("; "))?;
    Ok(file)
}

pub fn validate(file: &TrainerChallengesFile) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let mut push = |msg: String| errors.push(msg);

    // Metadata: all six trainer modes and matching track cards.
    for mode in [
        "mental",
        "numbertheory",
        "forge",
        "systems",
        "matrix",
        "numberline",
    ] {
        match file.modes.get(mode) {
            Some(m) => {
                if m.mode != mode {
                    push(format!("modes.{mode}: mode field is '{}'", m.mode));
                }
                if m.title.is_empty() || m.eyebrow.is_empty() || m.icon.is_empty() {
                    push(format!("modes.{mode}: missing title/eyebrow/icon"));
                }
                if m.total == 0 || m.xp == 0 {
                    push(format!("modes.{mode}: total and xp must be positive"));
                }
                if !valid_color(&m.color) {
                    push(format!("modes.{mode}: invalid color '{}'", m.color));
                }
            }
            None => push(format!("missing mode metadata '{mode}'")),
        }
    }
    if file.modes.len() != 6 {
        push(format!(
            "expected 6 trainer modes, found {}",
            file.modes.len()
        ));
    }
    {
        let mut seen = BTreeSet::new();
        for t in &file.tracks {
            if !seen.insert(t.mode.clone()) {
                push(format!("duplicate track mode '{}'", t.mode));
            }
            if t.title.is_empty() || t.tag.is_empty() || t.desc.is_empty() {
                push(format!("tracks.{}: missing title/tag/desc", t.mode));
            }
            if !file.modes.contains_key(&t.mode) {
                push(format!("tracks.{}: unknown mode", t.mode));
            }
        }
        if file.tracks.len() != 6 {
            push(format!(
                "expected 6 trainer tracks, found {}",
                file.tracks.len()
            ));
        }
    }
    if file.base_shapes.is_empty() {
        push("base_shapes must not be empty".into());
    }
    {
        let mut ids = BTreeSet::new();
        for b in &file.base_shapes {
            if b.id.is_empty() || b.label.is_empty() || b.expr.is_empty() {
                push(format!("base_shapes.{}: missing id/label/expr", b.id));
            }
            if !ids.insert(b.id.clone()) {
                push(format!("duplicate base shape '{}'", b.id));
            }
        }
    }
    if file.block_defs.is_empty() {
        push("block_defs must not be empty".into());
    }
    for (id, d) in &file.block_defs {
        if d.label.is_empty() || d.arrow.is_empty() || d.group.is_empty() {
            push(format!("block_defs.{id}: missing label/arrow/group"));
        }
        if d.has_value {
            match d.default {
                Some(v) if v.is_finite() => {}
                _ => push(format!(
                    "block_defs.{id}: valued block needs finite default"
                )),
            }
            if d.group == "scale" {
                if let Some(min) = d.min {
                    if !(min > 0.0) {
                        push(format!("block_defs.{id}: scale min must be positive"));
                    }
                }
            }
        }
    }

    let base_lookup: BTreeMap<&str, &str> = file
        .base_shapes
        .iter()
        .map(|b| (b.id.as_str(), b.expr.as_str()))
        .collect();

    // Forge challenges.
    {
        let mut ids = BTreeSet::new();
        for ch in &file.forge {
            if ch.id.is_empty() || ch.title.is_empty() || ch.brief.is_empty() || ch.hint.is_empty()
            {
                push(format!("forge.{}: missing id/title/brief/hint", ch.id));
            }
            if !ids.insert(ch.id.clone()) {
                push(format!("duplicate forge challenge '{}'", ch.id));
            }
            if !ch.view.is_valid() {
                push(format!("forge.{}: invalid view", ch.id));
            }
            if ch.target_expr.trim().is_empty() {
                push(format!("forge.{}: missing target_expr", ch.id));
            }
            let Some(base_expr) = base_lookup.get(ch.base.as_str()).copied() else {
                push(format!("forge.{}: unknown base '{}'", ch.id, ch.base));
                continue;
            };
            for b in &ch.blocks {
                let Some(def) = file.block_defs.get(&b.kind) else {
                    push(format!("forge.{}: unknown block '{}'", ch.id, b.kind));
                    continue;
                };
                if def.has_value {
                    match b.value {
                        Some(v) if v.is_finite() => {
                            if def.group == "scale" {
                                let min = def.min.unwrap_or(0.05);
                                if v < min {
                                    push(format!(
                                        "forge.{}: scale value {v} below min {min}",
                                        ch.id
                                    ));
                                }
                            } else if v < 0.0 {
                                push(format!(
                                    "forge.{}: shift value {v} must be non-negative",
                                    ch.id
                                ));
                            }
                        }
                        _ => push(format!(
                            "forge.{}: valued block '{}' needs a finite value",
                            ch.id, b.kind
                        )),
                    }
                }
            }
            let built =
                build_forge_expression_from_base(base_expr, ch.blocks.as_slice(), &file.block_defs);
            if !ch.target_expr.trim().is_empty() && built != ch.target_expr.trim() {
                push(format!(
                    "forge.{}: target_expr '{}' does not match compiled '{}'",
                    ch.id, ch.target_expr, built
                ));
            }
        }
        if file.forge.is_empty() {
            push("forge challenges must not be empty".into());
        }
    }

    // System Detective challenges.
    {
        let mut ids = BTreeSet::new();
        for ch in &file.systems {
            if ch.id.is_empty() || ch.title.is_empty() || ch.question.is_empty() {
                push(format!("systems.{}: missing id/title/question", ch.id));
            }
            if !ids.insert(ch.id.clone()) {
                push(format!("duplicate system challenge '{}'", ch.id));
            }
            if ch.options.len() < 2 {
                push(format!("systems.{}: needs at least 2 options", ch.id));
            }
            if ch.correct >= ch.options.len() {
                push(format!("systems.{}: correct index out of bounds", ch.id));
            }
            if ch.options.iter().any(|o| o.trim().is_empty()) {
                push(format!("systems.{}: empty option", ch.id));
            }
            if !ch.view.is_valid() {
                push(format!("systems.{}: invalid view", ch.id));
            }
            if ch.items.is_empty() {
                push(format!("systems.{}: no world items", ch.id));
            }
            for it in &ch.items {
                if it.text.trim().is_empty() {
                    push(format!("systems.{}: empty item text", ch.id));
                }
                if !valid_color(&it.color) {
                    push(format!(
                        "systems.{}: invalid item color '{}'",
                        ch.id, it.color
                    ));
                }
                if let Some(sl) = &it.slider {
                    if !(sl.max >= sl.min)
                        || !(sl.step > 0.0)
                        || !sl.value.is_finite()
                        || sl.value < sl.min - 1e-9
                        || sl.value > sl.max + 1e-9
                    {
                        push(format!(
                            "systems.{}: invalid slider on '{}'",
                            ch.id, it.text
                        ));
                    }
                }
            }
        }
        if file.systems.is_empty() {
            push("system challenges must not be empty".into());
        }
    }

    // Matrix challenges.
    {
        let mut ids = BTreeSet::new();
        for ch in &file.matrix {
            if ch.id.is_empty() || ch.title.is_empty() || ch.prompt.is_empty() {
                push(format!("matrix.{}: missing id/title/prompt", ch.id));
            }
            if !ids.insert(ch.id.clone()) {
                push(format!("duplicate matrix challenge '{}'", ch.id));
            }
            if ch.target.iter().flatten().any(|v| !v.is_finite()) {
                push(format!("matrix.{}: non-finite target entry", ch.id));
            }
            if ch.explanation.trim().is_empty() {
                push(format!("matrix.{}: missing explanation", ch.id));
            }
        }
        if file.matrix.is_empty() {
            push("matrix challenges must not be empty".into());
        }
    }

    // Number line challenges.
    {
        let mut ids = BTreeSet::new();
        for ch in &file.numberline {
            if ch.id.is_empty() || ch.title.is_empty() || ch.kind.is_empty() || ch.prompt.is_empty()
            {
                push(format!(
                    "numberline.{}: missing id/title/kind/prompt",
                    ch.id
                ));
            }
            if !ids.insert(ch.id.clone()) {
                push(format!("duplicate numberline challenge '{}'", ch.id));
            }
            let coords = [
                ch.start.x,
                ch.start.y,
                ch.end.x,
                ch.end.y,
                ch.target.a.x,
                ch.target.a.y,
                ch.target.b.x,
                ch.target.b.y,
            ];
            if coords.iter().any(|v| !v.is_finite()) {
                push(format!("numberline.{}: non-finite coordinate", ch.id));
            }
            if (ch.start.x - ch.end.x).abs() < 1e-9 && (ch.start.y - ch.end.y).abs() < 1e-9 {
                push(format!("numberline.{}: start and end coincide", ch.id));
            }
            if (ch.target.a.x - ch.target.b.x).abs() < 1e-9
                && (ch.target.a.y - ch.target.b.y).abs() < 1e-9
            {
                push(format!("numberline.{}: target endpoints coincide", ch.id));
            }
            if ch.explanation.trim().is_empty() {
                push(format!("numberline.{}: missing explanation", ch.id));
            }
        }
        if file.numberline.is_empty() {
            push("numberline challenges must not be empty".into());
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn valid_color(color: &str) -> bool {
    let c = color.trim();
    c.starts_with('#')
        && (c.len() == 4 || c.len() == 7)
        && c[1..].chars().all(|ch| ch.is_ascii_hexdigit())
}

// ── Lookups ──────────────────────────────────────────────────────────────────

pub fn modes() -> &'static BTreeMap<String, TrainerMode> {
    &file().modes
}
pub fn mode(id: &str) -> Option<&'static TrainerMode> {
    file().modes.get(id)
}
pub fn tracks() -> &'static [TrackMeta] {
    &file().tracks
}
pub fn base_shapes() -> &'static [BaseShape] {
    &file().base_shapes
}
pub fn base_shape(id: &str) -> Option<&'static BaseShape> {
    base_shapes().iter().find(|b| b.id == id)
}
pub fn block_defs() -> &'static BTreeMap<String, BlockDef> {
    &file().block_defs
}
pub fn block_def(id: &str) -> Option<&'static BlockDef> {
    file().block_defs.get(id)
}
pub fn forge_challenges() -> &'static [ForgeChallenge] {
    &file().forge
}
pub fn system_challenges() -> &'static [SystemChallenge] {
    &file().systems
}
pub fn matrix_challenges() -> &'static [MatrixChallenge] {
    &file().matrix
}
pub fn numberline_challenges() -> &'static [NumberLineChallenge] {
    &file().numberline
}
pub fn forge_challenge(id: &str) -> Option<&'static ForgeChallenge> {
    forge_challenges().iter().find(|c| c.id == id)
}
pub fn system_challenge(id: &str) -> Option<&'static SystemChallenge> {
    system_challenges().iter().find(|c| c.id == id)
}
pub fn matrix_challenge(id: &str) -> Option<&'static MatrixChallenge> {
    matrix_challenges().iter().find(|c| c.id == id)
}
pub fn numberline_challenge(id: &str) -> Option<&'static NumberLineChallenge> {
    numberline_challenges().iter().find(|c| c.id == id)
}

/// Legacy `pickForgeChallenges`: always start on the parabola, then 3 random
/// distinct challenges from the remaining bank.
pub fn pick_forge_challenges(seed: &str) -> Vec<&'static ForgeChallenge> {
    let all = forge_challenges();
    let Some(first) = all.first() else {
        return Vec::new();
    };
    if all.len() <= 4 {
        return all.iter().collect();
    }
    let mut rest: Vec<&'static ForgeChallenge> = all[1..].iter().collect();
    let mut rng = Rng::from_str(seed);
    rng.shuffle(&mut rest);
    let mut out = vec![first];
    out.extend(rest.into_iter().take(3));
    out
}

// ── Forge solver helpers ─────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForgeMatch {
    pub pct: i32,
    pub pass: bool,
}

/// JS `numStr`: round to 3 decimals and strip negative zero.
pub fn format_forge_num(v: f64) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    let r = (v * 1000.0).round() / 1000.0;
    if r == 0.0 {
        "0".into()
    } else {
        format!("{r}")
    }
}

fn replace_standalone_x(expr: &str, rep: &str) -> String {
    let chars: Vec<char> = expr.chars().collect();
    let is_word = |c: Option<char>| {
        c.map(|ch| ch.is_ascii_alphanumeric() || ch == '_')
            .unwrap_or(false)
    };
    let mut out = String::with_capacity(expr.len() + rep.len());
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == 'x' {
            let prev = if i == 0 { None } else { Some(chars[i - 1]) };
            let next = chars.get(i + 1).copied();
            if !is_word(prev) && !is_word(next) {
                out.push_str(rep);
                i += 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn has_top_level_add_sub(s: &str) -> bool {
    let mut depth = 0i32;
    for c in s.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = (depth - 1).max(0),
            '+' | '-' if depth == 0 => return true,
            _ => {}
        }
    }
    false
}

fn wrap_low(s: &str) -> String {
    if has_top_level_add_sub(s) {
        format!("({s})")
    } else {
        s.to_string()
    }
}

fn collapse_double_parens(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'(' && bytes[i + 1] == b'(' {
            let mut j = i + 2;
            let mut close = None;
            while j < bytes.len() {
                if bytes[j] == b'(' {
                    break;
                }
                if bytes[j] == b')' {
                    close = Some(j);
                    break;
                }
                j += 1;
            }
            if let Some(j) = close {
                if j > i + 2 && j + 1 < bytes.len() && bytes[j + 1] == b')' {
                    out.push('(');
                    out.push_str(&s[i + 2..j]);
                    out.push(')');
                    i = j + 2;
                    continue;
                }
            }
        }
        // Expressions produced by Forge are ASCII; this preserves any stray
        // UTF-8 safely as characters.
        let ch = s[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn tidy_parens(expr: &str) -> String {
    let mut s = expr.to_string();
    for _ in 0..5 {
        let next = collapse_double_parens(&s);
        if next == s {
            break;
        }
        s = next;
    }
    s
}

/// Compile visual transformation blocks into an expression in `x`, mirroring
/// legacy `buildForgeExpression` exactly (including its tidy-parens pass).
pub fn build_forge_expression_from_base(
    base_expr: &str,
    blocks: &[ForgeBlock],
    defs: &BTreeMap<String, BlockDef>,
) -> String {
    let mut s = base_expr.to_string();
    for block in blocks {
        let def_group = defs.get(&block.kind).map(|d| d.group.as_str());
        let k = format_forge_num(block.value.unwrap_or(0.0).abs());
        match block.kind.as_str() {
            "shiftR" => {
                if k != "0" {
                    s = replace_standalone_x(&s, &format!("(x - {k})"));
                }
            }
            "shiftL" => {
                if k != "0" {
                    s = replace_standalone_x(&s, &format!("(x + {k})"));
                }
            }
            "shiftU" => {
                if k != "0" {
                    s = format!("{} + {k}", wrap_low(&s));
                }
            }
            "shiftD" => {
                if k != "0" {
                    s = format!("{} - {k}", wrap_low(&s));
                }
            }
            "scaleV" => {
                if k != "1" {
                    s = format!("{k} * {}", wrap_low(&s));
                }
            }
            "scaleH" => {
                if k != "1" {
                    s = replace_standalone_x(&s, &format!("(x / {k})"));
                }
            }
            "reflectX" => {
                s = format!("-{}", wrap_low(&s));
            }
            "reflectY" => {
                s = replace_standalone_x(&s, "(-x)");
            }
            other if def_group.is_some() && !other.is_empty() => {
                // Unknown block types are validated separately; keep no-op.
            }
            _ => {}
        }
        s = tidy_parens(&s);
    }
    tidy_parens(&s)
}

/// Public compiler using the canonical base shapes/block definitions.
pub fn build_forge_expression(base_id: &str, blocks: &[ForgeBlock]) -> String {
    let file = file();
    let base_expr = file
        .base_shapes
        .iter()
        .find(|b| b.id == base_id)
        .or_else(|| file.base_shapes.first())
        .map(|b| b.expr.as_str())
        .unwrap_or("x^2");
    build_forge_expression_from_base(base_expr, blocks, &file.block_defs)
}

/// Compare a candidate Forge expression against a challenge target, mirroring
/// legacy `computeMatch` sampling (241 points across the challenge view).
pub fn compute_forge_match(user_expr: &str, target_expr: &str, view: &TrainerView) -> ForgeMatch {
    let u_norm = normalize_expr(user_expr);
    let t_norm = normalize_expr(target_expr);
    let n = 241usize;
    let x0 = view.x_min;
    let x1 = view.x_max;
    let mut vars = BTreeMap::new();
    let mut total = 0usize;
    let mut penalty = 0.0f64;
    let mut good = 0usize;
    let mut both_finite = 0usize;
    for i in 0..=n {
        let x = x0 + ((x1 - x0) * i as f64) / n as f64;
        vars.insert("x".to_string(), x);
        let u = eval_expr(&u_norm, &vars).ok().filter(|v| v.is_finite());
        let t = eval_expr(&t_norm, &vars).ok().filter(|v| v.is_finite());
        match (u, t) {
            (None, None) => continue,
            (Some(u), Some(t)) => {
                total += 1;
                both_finite += 1;
                let diff = (u - t).abs();
                let denom = 0.2 + 0.055 * t.abs();
                penalty += (diff / denom).min(1.0);
                if diff <= 0.05 + 0.02 * t.abs() {
                    good += 1;
                }
            }
            _ => {
                total += 1;
                penalty += 1.0;
            }
        }
    }
    let pct = if total > 0 {
        (((1.0 - penalty / total as f64) * 100.0).round()).clamp(0.0, 100.0) as i32
    } else {
        0
    };
    let pass = total >= 40 && both_finite == total && good == total;
    ForgeMatch {
        pct: if pass { 100 } else { pct.min(99) },
        pass,
    }
}

/// Lightweight Unicode pretty-printer for Forge expressions.
pub fn pretty_forge_expr(raw: &str) -> String {
    let mut s = raw.to_string();
    s = s.replace("sqrt(", "√(");
    // abs(x) -> |x| (handles simple nested parentheses).
    while let Some(start) = s.find("abs(") {
        let after = start + 4;
        let bytes = s.as_bytes();
        let mut depth = 1i32;
        let mut end = after;
        while end < bytes.len() {
            match bytes[end] {
                b'(' => depth += 1,
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            end += 1;
        }
        if end < bytes.len() {
            let inner = s[after..end].to_string();
            s = format!("{}|{inner}|{}", &s[..start], &s[end + 1..]);
        } else {
            break;
        }
    }
    s = s.replace(" * ", " · ");
    s = s.replace("^2", "²").replace("^3", "³");
    s = s.replace(" - ", " − ");
    s
}

// ── Matrix solver helpers ────────────────────────────────────────────────────

pub const MATRIX_TOL: f64 = 0.011;

pub fn matrix_close(a: &[[f64; 2]; 2], b: &[[f64; 2]; 2]) -> bool {
    for r in 0..2 {
        for c in 0..2 {
            if !a[r][c].is_finite() || !b[r][c].is_finite() {
                return false;
            }
            if (a[r][c] - b[r][c]).abs() > MATRIX_TOL {
                return false;
            }
        }
    }
    true
}

pub fn matrix_det(m: &[[f64; 2]; 2]) -> f64 {
    m[0][0] * m[1][1] - m[0][1] * m[1][0]
}

pub fn matrix_area(m: &[[f64; 2]; 2]) -> f64 {
    matrix_det(m).abs()
}

pub fn matrix_orientation(det: f64) -> &'static str {
    if det > 1e-9 {
        "preserved"
    } else if det < -1e-9 {
        "flipped"
    } else {
        "collapsed"
    }
}

pub fn matrix_apply(m: &[[f64; 2]; 2], x: f64, y: f64) -> (f64, f64) {
    (m[0][0] * x + m[0][1] * y, m[1][0] * x + m[1][1] * y)
}

impl MatrixChallenge {
    pub fn check(&self, actual: &[[f64; 2]; 2]) -> bool {
        matrix_close(actual, &self.target)
    }
    pub fn det(&self) -> f64 {
        matrix_det(&self.target)
    }
    pub fn area(&self) -> f64 {
        matrix_area(&self.target)
    }
    pub fn orientation(&self) -> &'static str {
        matrix_orientation(self.det())
    }
}

// ── Number line solver helpers ───────────────────────────────────────────────

pub const NUMBERLINE_STEPS: usize = 4;
pub const NUMBERLINE_TOL: f64 = 0.22;
pub const NUMBERLINE_SNAP: f64 = 0.25;
pub const NUMBERLINE_MAGNET: f64 = 0.38;

pub fn numberline_markers(a: (f64, f64), b: (f64, f64)) -> [(f64, f64); 5] {
    let mut out = [(0.0, 0.0); 5];
    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f64 / NUMBERLINE_STEPS as f64;
        *slot = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    }
    out
}

pub fn numberline_target_markers(ch: &NumberLineChallenge) -> [(f64, f64); 5] {
    numberline_markers(
        (ch.target.a.x, ch.target.a.y),
        (ch.target.b.x, ch.target.b.y),
    )
}

pub fn numberline_alignment(
    start: (f64, f64),
    end: (f64, f64),
    target: &NumberLineTarget,
) -> usize {
    let cur = numberline_markers(start, end);
    let tar = numberline_markers((target.a.x, target.a.y), (target.b.x, target.b.y));
    cur.iter()
        .zip(tar.iter())
        .filter(|((x1, y1), (x2, y2))| {
            let dx = x1 - x2;
            let dy = y1 - y2;
            (dx * dx + dy * dy).sqrt() <= NUMBERLINE_TOL
        })
        .count()
}

pub fn numberline_solved(start: (f64, f64), end: (f64, f64), target: &NumberLineTarget) -> bool {
    numberline_alignment(start, end, target) == NUMBERLINE_STEPS + 1
}

pub fn snap_numberline(value: f64) -> f64 {
    (value / NUMBERLINE_SNAP).round() * NUMBERLINE_SNAP
}

/// Snap a dragged endpoint to the quarter grid, then magnetise it to its
/// target when inside the legacy 0.38-unit radius.
pub fn snap_numberline_endpoint(raw_x: f64, raw_y: f64, target: (f64, f64)) -> (f64, f64) {
    let x = snap_numberline(raw_x);
    let y = snap_numberline(raw_y);
    let dx = x - target.0;
    let dy = y - target.1;
    if (dx * dx + dy * dy).sqrt() <= NUMBERLINE_MAGNET {
        target
    } else {
        (x, y)
    }
}

pub fn fmt_numberline(v: f64) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    let r = (v * 100.0).round() / 100.0;
    if r == 0.0 {
        "0".into()
    } else {
        format!("{r}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_yaml_loads_with_all_challenges_and_metadata() {
        let f = file();
        assert_eq!(f.schema, SCHEMA);
        assert_eq!(f.version, VERSION);
        assert_eq!(f.modes.len(), 6);
        assert_eq!(f.tracks.len(), 6);
        assert_eq!(f.base_shapes.len(), 8);
        assert_eq!(f.block_defs.len(), 8);
        assert_eq!(
            f.forge.len(),
            8,
            "all legacy forge challenges are preserved"
        );
        assert_eq!(f.systems.len(), 5);
        assert_eq!(f.matrix.len(), 5);
        assert_eq!(f.numberline.len(), 5);
        assert_eq!(mode("forge").unwrap().total, 4);
        assert_eq!(mode("mental").unwrap().total, 10);
        assert_eq!(mode("numbertheory").unwrap().total, 8);
        assert_eq!(forge_challenges()[0].id, "parabola");
        assert_eq!(
            system_challenges()
                .iter()
                .map(|c| c.id.as_str())
                .collect::<Vec<_>>(),
            vec!["orbit", "symmetry", "tangent", "parabola", "rose"]
        );
        assert_eq!(
            matrix_challenges()
                .iter()
                .map(|c| c.id.as_str())
                .collect::<Vec<_>>(),
            vec!["rot90", "stretch", "shearx", "reflect", "diag"]
        );
        assert_eq!(
            numberline_challenges()
                .iter()
                .map(|c| c.id.as_str())
                .collect::<Vec<_>>(),
            vec!["reposition", "stretch", "reflect", "shear", "composite"]
        );
        // System worlds preserve the original interactive trainer definitions.
        assert_eq!(system_challenge("orbit").unwrap().items.len(), 8);
        assert_eq!(system_challenge("symmetry").unwrap().items.len(), 16);
        assert_eq!(system_challenge("tangent").unwrap().items.len(), 6);
        assert_eq!(system_challenge("parabola").unwrap().items.len(), 2);
        assert_eq!(system_challenge("rose").unwrap().items.len(), 6);
        assert!(system_challenge("orbit").unwrap().autoplay);
        assert!(system_challenge("rose").unwrap().lock_sliders);
        assert_eq!(system_challenge("rose").unwrap().correct, 2);
    }

    #[test]
    fn parse_rejects_bad_headers_and_semantic_errors() {
        assert!(parse("schema: wrong\nversion: 1\n").is_err());
        let raw = RAW_YAML.replacen("version: 1", "version: 9", 1);
        assert!(parse(&raw).is_err());

        let mut bad = file().clone();
        bad.forge[0].base = "nope".into();
        let errs = validate(&bad).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("unknown base")));

        let mut bad = file().clone();
        bad.systems[0].correct = 99;
        assert!(validate(&bad).is_err());

        let mut bad = file().clone();
        bad.matrix[0].target[0][0] = f64::NAN;
        assert!(validate(&bad).is_err());
    }

    #[test]
    fn forge_compiler_matches_every_stored_target() {
        for ch in forge_challenges() {
            let built = build_forge_expression(&ch.base, &ch.blocks);
            assert_eq!(built, ch.target_expr, "forge target mismatch for {}", ch.id);
            let exact = compute_forge_match(&built, &ch.target_expr, &ch.view);
            assert!(exact.pass, "{} should self-match", ch.id);
            assert_eq!(exact.pct, 100);
            // Plain base shape should not pass any transformed challenge except
            // if the transformation is effectively identity (none are).
            let base_only = build_forge_expression(&ch.base, &[]);
            let not_exact = compute_forge_match(&base_only, &ch.target_expr, &ch.view);
            assert!(
                !not_exact.pass,
                "base {} should not solve {}",
                ch.base, ch.id
            );
        }
        // Known legacy expression outputs.
        let arch = forge_challenge("arch").unwrap();
        assert_eq!(
            build_forge_expression("square", &arch.blocks),
            "(-(x + 1)^2) + 4"
        );
        let hyper = forge_challenge("hyperbola").unwrap();
        assert_eq!(
            build_forge_expression("recip", &hyper.blocks),
            "2 * 1/(x + 1) + 1"
        );
        assert_eq!(pretty_forge_expr("3 * abs(x - 1) - 2"), "3 · |x − 1| − 2");
        assert_eq!(format_forge_num(-0.0004), "0");
        assert_eq!(format_forge_num(0.25), "0.25");
    }

    #[test]
    fn pick_forge_always_starts_with_parabola_and_returns_four_unique() {
        for seed in ["a", "b", "seed-42", "rs-1234"] {
            let set = pick_forge_challenges(seed);
            assert_eq!(set.len(), 4);
            assert_eq!(set[0].id, "parabola");
            let ids: BTreeSet<_> = set.iter().map(|c| c.id.as_str()).collect();
            assert_eq!(ids.len(), 4);
        }
        assert_eq!(
            pick_forge_challenges("same")
                .iter()
                .map(|c| c.id.as_str())
                .collect::<Vec<_>>(),
            pick_forge_challenges("same")
                .iter()
                .map(|c| c.id.as_str())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn system_scenes_render_and_choice_check_works() {
        for ch in system_challenges() {
            assert!(ch.check_choice(ch.correct));
            assert!(!ch.check_choice((ch.correct + 1) % ch.options.len()));
            let sliders = ch.default_sliders();
            let scene = ch.scene(&sliders);
            assert!(
                scene.errors.is_empty(),
                "system {} render errors: {:?}",
                ch.id,
                scene.errors
            );
            assert!(
                !scene.draws.is_empty()
                    || !scene.extras_back.is_empty()
                    || !scene.extras_front.is_empty(),
                "system {} produced no drawable geometry",
                ch.id
            );
        }
        // The tangent circles are implicit equations; they must be emitted as
        // drawable contour geometry by the Rust expression engine.
        let tangent = system_challenge("tangent").unwrap();
        let tangent_scene = tangent.scene(&tangent.default_sliders());
        assert!(
            tangent_scene.draws.len()
                + tangent_scene.extras_back.len()
                + tangent_scene.extras_front.len()
                >= 4,
            "tangent circles + points should render geometry"
        );
    }

    #[test]
    fn matrix_check_helpers() {
        let rot = matrix_challenge("rot90").unwrap();
        assert!(rot.check(&[[0.0, -1.0], [1.0, 0.0]]));
        assert!(!rot.check(&[[1.0, 0.0], [0.0, 1.0]]));
        assert!(matrix_close(
            &[[0.0, -1.005], [1.005, 0.0]],
            &[[0.0, -1.0], [1.0, 0.0]]
        ));
        assert!(!matrix_close(
            &[[0.0, -1.02], [1.0, 0.0]],
            &[[0.0, -1.0], [1.0, 0.0]]
        ));
        assert_eq!(rot.det(), 1.0);
        assert_eq!(rot.area(), 1.0);
        assert_eq!(rot.orientation(), "preserved");
        let refl = matrix_challenge("reflect").unwrap();
        assert_eq!(refl.det(), -1.0);
        assert_eq!(refl.orientation(), "flipped");
        assert_eq!(matrix_orientation(0.0), "collapsed");
        let diag = matrix_challenge("diag").unwrap();
        assert_eq!(diag.area(), 2.0);
        assert_eq!(matrix_apply(&diag.target, 1.0, 0.0), (1.0, 1.0));
        assert_eq!(matrix_apply(&diag.target, 0.0, 1.0), (-1.0, 1.0));
    }

    #[test]
    fn numberline_alignment_snap_and_magnet() {
        assert_eq!(fmt_numberline(-0.0), "0");
        assert_eq!(fmt_numberline(0.75), "0.75");

        let reposition = numberline_challenge("reposition").unwrap();
        assert_eq!(
            numberline_alignment(
                (reposition.start.x, reposition.start.y),
                (reposition.end.x, reposition.end.y),
                &reposition.target
            ),
            0
        );
        assert!(numberline_solved(
            (2.0, 0.0),
            (6.0, 0.0),
            &reposition.target
        ));
        assert_eq!(
            numberline_markers((0.0, 0.0), (4.0, 0.0)),
            [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0), (4.0, 0.0)]
        );

        let stretch = numberline_challenge("stretch").unwrap();
        assert_eq!(
            numberline_alignment(
                (stretch.start.x, stretch.start.y),
                (stretch.end.x, stretch.end.y),
                &stretch.target
            ),
            1
        );

        let composite = numberline_challenge("composite").unwrap();
        assert_eq!(
            numberline_target_markers(composite),
            [
                (-1.5, -0.5),
                (-0.75, 0.0),
                (0.0, 0.5),
                (0.75, 1.0),
                (1.5, 1.5)
            ]
        );
        assert!(numberline_solved(
            (composite.target.a.x, composite.target.a.y),
            (composite.target.b.x, composite.target.b.y),
            &composite.target
        ));
        assert_eq!(snap_numberline(1.13), 1.25);
        assert_eq!(snap_numberline(-0.12), 0.0);
        // Within 0.38 of target after snapping -> exact target magnet.
        assert_eq!(snap_numberline_endpoint(6.1, 0.1, (6.0, 0.0)), (6.0, 0.0));
        assert_eq!(snap_numberline_endpoint(2.0, 2.0, (6.0, 0.0)), (2.0, 2.0));
    }
}
