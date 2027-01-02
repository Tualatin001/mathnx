use super::common::*;
use dioxus::prelude::*;
use mathnx_content::polymath::{cfg_f64_vec, cfg_string};

fn combos(p1: &str, p2: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for x in p1.chars() {
        for y in p2.chars() {
            let mut alleles = vec![x, y];
            alleles.sort();
            let g: String = alleles.into_iter().collect();
            let purple = g.contains('A');
            out.push((g, purple));
        }
    }
    out
}

fn gcd(a: usize, b: usize) -> usize {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    if a == 0 {
        1
    } else {
        a
    }
}

fn ratio_str(purple: usize, white: usize) -> String {
    if purple == 0 {
        return "0 : 1".into();
    }
    if white == 0 {
        return "1 : 0".into();
    }
    let g = gcd(purple, white);
    format!("{} : {}", purple / g, white / g)
}

#[component]
pub fn GeneticsScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let target = {
        let v = cfg_f64_vec(cfg, "ratio");
        if v.len() == 2 {
            Some([v[0], v[1]])
        } else {
            None
        }
    };
    let init_p1 = cfg_string(cfg, "p1").unwrap_or_else(|| {
        if mode == "target" {
            "AA".into()
        } else {
            "Aa".into()
        }
    });
    let init_p2 = cfg_string(cfg, "p2").unwrap_or_else(|| {
        if mode == "target" {
            "AA".into()
        } else {
            "Aa".into()
        }
    });
    let accent_c = if accent.is_empty() {
        C_GREEN.to_string()
    } else {
        accent.clone()
    };
    let is_target = mode == "target";

    let mut p1 = use_signal(|| init_p1);
    let mut p2 = use_signal(|| init_p2);
    let mut solved = use_signal(|| false);

    let p1v = p1();
    let p2v = p2();
    let cells = combos(&p1v, &p2v);
    let purple = cells.iter().filter(|(_, p)| *p).count();
    let white = 4usize.saturating_sub(purple);
    let ratio_now = ratio_str(purple, white);
    let ok = target
        .map(|r| {
            let sum = r[0] + r[1];
            sum > 0.0 && (purple as f64) * sum == 4.0 * r[0] && (white as f64) * sum == 4.0 * r[1]
        })
        .unwrap_or(false);

    use_effect(move || {
        let p1v = p1();
        let p2v = p2();
        let cells = combos(&p1v, &p2v);
        let purple = cells.iter().filter(|(_, p)| *p).count();
        let white = 4usize.saturating_sub(purple);
        let ok = target
            .map(|r| {
                let sum = r[0] + r[1];
                sum > 0.0
                    && (purple as f64) * sum == 4.0 * r[0]
                    && (white as f64) * sum == 4.0 * r[1]
            })
            .unwrap_or(false);
        if is_target && ok && !solved() {
            solved.set(true);
            on_solve.call(());
        }
    });

    let mut counts: Vec<(String, usize)> = Vec::new();
    for (g, _) in &cells {
        if let Some(entry) = counts.iter_mut().find(|(k, _)| k == g) {
            entry.1 += 1;
        } else {
            counts.push((g.clone(), 1));
        }
    }
    let genotypes_str = counts
        .iter()
        .map(|(g, n)| format!("{} {}", n, g))
        .collect::<Vec<_>>()
        .join(" · ");
    let target_ratio_str = target
        .map(|r| ratio_str(r[0] as usize, r[1] as usize))
        .unwrap_or_default();
    let status = if is_target && target.is_some() {
        if ok {
            (
                format!("● {} × {} gives {} — target reached", p1v, p2v, ratio_now),
                "is-ok".to_string(),
            )
        } else {
            (
                format!(
                    "Current {} × {} = {} · need {}",
                    p1v, p2v, ratio_now, target_ratio_str
                ),
                String::new(),
            )
        }
    } else {
        (
            "Choose parent genotypes to shuffle the alleles".to_string(),
            String::new(),
        )
    };
    let a1: Vec<char> = p1v.chars().collect();
    let a2: Vec<char> = p2v.chars().collect();
    let allele_tabs: Vec<TabItem> = ["AA", "Aa", "aa"]
        .iter()
        .map(|g| TabItem::new(*g, *g))
        .collect();
    let punnett_label = format!("Punnett square for {p1v} and {p2v}");

    rsx! {
        div { class: "sim sim-genetics", style: "--accent:{accent_c};",
            div { class: "sim-controls sim-gen-controls",
                div { class: "gen-parents",
                    div { class: "gen-parent",
                        div { class: "eyebrow", "Parent 1" }
                        SimTabs {
                            items: allele_tabs.clone(),
                            active: p1v.clone(),
                            on_pick: move |g: String| p1.set(g),
                        }
                    }
                    div { class: "gen-parent",
                        div { class: "eyebrow", "Parent 2" }
                        SimTabs {
                            items: allele_tabs,
                            active: p2v.clone(),
                            on_pick: move |g: String| p2.set(g),
                        }
                    }
                }
            }
            div { class: "gen-board",
                div {
                    class: "punnett",
                    role: "img",
                    aria_label: "{punnett_label}",
                    div { class: "pn-corner" }
                    for a in a2.iter() {
                        div { class: "pn-head", "{a}" }
                    }
                    for (r, a) in a1.iter().enumerate() {
                        div { class: "pn-head pn-side", "{a}" }
                        for (g, purple_c) in cells.iter().skip(r * 2).take(2) {
                            div { class: if *purple_c { "pn-cell is-purple" } else { "pn-cell is-white" },
                                span { class: "pn-flower", "✿" }
                                strong { "{g}" }
                                small { if *purple_c { "purple" } else { "white" } }
                            }
                        }
                    }
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: "genotypes".to_string(), value: genotypes_str, wide: true }
                SimReadout { label: "purple : white".to_string(), value: format!("{} : {}  ({})", purple, white, ratio_now) }
                SimReadout { label: "purple share".to_string(), value: format!("{}%", (purple * 25) as i32) }
            }
            SimStatus { text: status.0, kind: status.1 }
        }
    }
}
