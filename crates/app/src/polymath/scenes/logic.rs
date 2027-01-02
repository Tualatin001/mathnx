use super::common::*;
use dioxus::prelude::*;
use mathnx_content::polymath::{cfg_i64, cfg_string};

const GATES: [&str; 6] = ["AND", "OR", "XOR", "NAND", "NOR", "XNOR"];

fn gate_eval(gate: &str, a: u8, b: u8) -> u8 {
    match gate {
        "AND" => a & b,
        "OR" => a | b,
        "XOR" => a ^ b,
        "NAND" => {
            if (a & b) != 0 {
                0
            } else {
                1
            }
        }
        "NOR" => {
            if (a | b) != 0 {
                0
            } else {
                1
            }
        }
        "XNOR" => {
            if (a ^ b) != 0 {
                0
            } else {
                1
            }
        }
        _ => 0,
    }
}

fn gate_hint(gate: &str) -> &'static str {
    match gate {
        "AND" => "1 only when both inputs are 1",
        "OR" => "1 when at least one input is 1",
        "XOR" => "1 only when inputs differ",
        "NAND" => "opposite of AND",
        "NOR" => "1 only when both inputs are 0",
        "XNOR" => "1 only when inputs match",
        _ => "",
    }
}

#[component]
pub fn LogicScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "gates".into());
    let target_gate = cfg_string(cfg, "targetGate");
    let target_bits = cfg_i64(cfg, "target", 42) as u32;
    let accent_c = if accent.is_empty() {
        C_VIOLET.to_string()
    } else {
        accent.clone()
    };
    let is_bits = mode == "bits";

    let mut value = use_signal(|| 0u32);
    let mut a = use_signal(|| 1u8);
    let mut b = use_signal(|| 0u8);
    let gate_init = if target_gate.is_some() || mode == "explore" {
        "AND".to_string()
    } else {
        "OR".to_string()
    };
    let mut gate = use_signal(|| gate_init);
    let mut picked = use_signal(|| false);
    let mut solved = use_signal(|| false);
    let target_gate_eff = target_gate.clone();

    use_effect(move || {
        let hit = if is_bits {
            value() == target_bits
        } else if let Some(t) = &target_gate_eff {
            gate() == *t
        } else {
            false
        };
        if hit && !solved() {
            solved.set(true);
            on_solve.call(());
        }
    });

    if is_bits {
        let val = value();
        let bits_list: Vec<u32> = (0..8).rev().map(|i| 1u32 << i).collect();
        let bin = format!("{:08b}", val);
        let bin_spaced = format!("{} {}", &bin[..4], &bin[4..]);
        let hex = format!("0x{:02X}", val);
        let (status_text, status_kind) = if val == target_bits {
            (
                format!("● {} = {}₂ — target reached", target_bits, bin),
                "is-ok".to_string(),
            )
        } else {
            let diff = target_bits as i64 - val as i64;
            (
                format!(
                    "Goal: {} · currently {} ({}{})",
                    target_bits,
                    val,
                    if diff > 0 { "+" } else { "" },
                    diff
                ),
                String::new(),
            )
        };
        return rsx! {
            div { class: "sim", style: "--accent:{accent_c};",
                div { class: "bits-stage",
                    for bit in bits_list {
                        {
                            let on = (val & bit) != 0;
                            rsx! {
                                button {
                                    r#type: "button",
                                    class: if on { "bit is-on" } else { "bit" },
                                    aria_pressed: if on { "true" } else { "false" },
                                    aria_label: format!("Bit {}, value {}, currently {}", bit.trailing_zeros(), bit, if on { 1 } else { 0 }),
                                    onclick: move |_| value.set(value() ^ bit),
                                    span { class: "bit-weight", "{bit}" }
                                    strong { class: "bit-val", if on { "1" } else { "0" } }
                                    span { class: "bit-idx", "bit {bit.trailing_zeros()}" }
                                }
                            }
                        }
                    }
                }
                div { class: "sim-controls",
                    div { class: "sim-actions",
                        SimButton {
                            label: "↺ Clear bits".to_string(),
                            on_click: move |_| value.set(0),
                        }
                    }
                }
                div { class: "sim-readouts",
                    SimReadout { label: "decimal".to_string(), value: val.to_string() }
                    SimReadout { label: "hexadecimal".to_string(), value: hex }
                    SimReadout { label: "binary".to_string(), value: bin_spaced, wide: true }
                }
                SimStatus { text: status_text, kind: status_kind }
            }
        };
    }

    // gates mode
    let av = a();
    let bv = b();
    let gate_v = gate();
    let out = gate_eval(&gate_v, av, bv);
    let stroke_on = &accent_c;
    let wire_a = if av != 0 {
        stroke_on.as_str()
    } else {
        "rgba(205,228,221,.3)"
    };
    let wire_b = if bv != 0 {
        stroke_on.as_str()
    } else {
        "rgba(205,228,221,.3)"
    };
    let fill_a = if av != 0 {
        stroke_on.as_str()
    } else {
        "rgba(205,228,221,.1)"
    };
    let fill_b = if bv != 0 {
        stroke_on.as_str()
    } else {
        "rgba(205,228,221,.1)"
    };
    let text_a = if av != 0 { "#0A0F12" } else { "#F4EFE4" };
    let text_b = if bv != 0 { "#0A0F12" } else { "#F4EFE4" };
    let out_wire = if out != 0 {
        stroke_on.as_str()
    } else {
        "rgba(205,228,221,.3)"
    };
    let out_fill = if out != 0 {
        stroke_on.as_str()
    } else {
        "rgba(205,228,221,.08)"
    };
    let out_stroke = if out != 0 {
        "#F4EFE4"
    } else {
        "rgba(205,228,221,.32)"
    };
    let out_text = if out != 0 { "#0A0F12" } else { "#7E918B" };
    let mut svg = String::from("<svg class=\"logic-svg\" viewBox=\"0 0 500 170\" role=\"img\" aria-label=\"Logic circuit\" xmlns=\"http://www.w3.org/2000/svg\">");
    svg.push_str("<defs><filter id=\"lampglow\"><feGaussianBlur stdDeviation=\"7\" result=\"b\"/><feMerge><feMergeNode in=\"b\"/><feMergeNode in=\"SourceGraphic\"/></feMerge></filter></defs>");
    svg.push_str(&format!(
        "<line x1=\"58\" y1=\"55\" x2=\"188\" y2=\"55\" stroke=\"{wire_a}\" stroke-width=\"{}\"/>",
        if av != 0 { 3 } else { 2 }
    ));
    svg.push_str(&format!(
        "<line x1=\"58\" y1=\"115\" x2=\"188\" y2=\"115\" stroke=\"{wire_b}\" stroke-width=\"{}\"/>",
        if bv != 0 { 3 } else { 2 }
    ));
    svg.push_str(&format!(
        "<circle cx=\"52\" cy=\"55\" r=\"18\" fill=\"{fill_a}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
        if av != 0 { accent_c.as_str() } else { "rgba(205,228,221,.35)" }
    ));
    svg.push_str(&format!("<text x=\"52\" y=\"61\" text-anchor=\"middle\" font-size=\"15\" font-weight=\"800\" fill=\"{text_a}\">{av}</text>"));
    svg.push_str("<text x=\"52\" y=\"24\" text-anchor=\"middle\" font-size=\"11\" font-family=\"JetBrains Mono, monospace\" fill=\"#7E918B\">A</text>");
    svg.push_str(&format!(
        "<circle cx=\"52\" cy=\"115\" r=\"18\" fill=\"{fill_b}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
        if bv != 0 { accent_c.as_str() } else { "rgba(205,228,221,.35)" }
    ));
    svg.push_str(&format!("<text x=\"52\" y=\"121\" text-anchor=\"middle\" font-size=\"15\" font-weight=\"800\" fill=\"{text_b}\">{bv}</text>"));
    svg.push_str("<text x=\"52\" y=\"152\" text-anchor=\"middle\" font-size=\"11\" font-family=\"JetBrains Mono, monospace\" fill=\"#7E918B\">B</text>");
    svg.push_str(&format!(
        "<rect x=\"188\" y=\"42\" width=\"142\" height=\"86\" rx=\"20\" fill=\"#142126\" stroke=\"{accent_c}\" stroke-width=\"2\"/>"
    ));
    svg.push_str(&format!(
        "<text x=\"259\" y=\"82\" text-anchor=\"middle\" font-size=\"22\" font-weight=\"800\" font-family=\"JetBrains Mono, monospace\" fill=\"#F4EFE4\">{}</text>",
        esc(&gate_v)
    ));
    svg.push_str(&format!(
        "<text x=\"259\" y=\"104\" text-anchor=\"middle\" font-size=\"10\" font-family=\"JetBrains Mono, monospace\" fill=\"#7E918B\">{av} , {bv} → {out}</text>"
    ));
    svg.push_str(&format!(
        "<line x1=\"330\" y1=\"85\" x2=\"410\" y2=\"85\" stroke=\"{out_wire}\" stroke-width=\"{}\"/>",
        if out != 0 { 3 } else { 2 }
    ));
    svg.push_str(&format!(
        "<circle cx=\"442\" cy=\"85\" r=\"25\" fill=\"{out_fill}\" stroke=\"{out_stroke}\" stroke-width=\"2\"{} />",
        if out != 0 { " filter=\"url(#lampglow)\"" } else { "" }
    ));
    svg.push_str(&format!(
        "<text x=\"442\" y=\"91\" text-anchor=\"middle\" font-size=\"18\" font-weight=\"800\" font-family=\"JetBrains Mono, monospace\" fill=\"{out_text}\">{out}</text>"
    ));
    svg.push_str("<text x=\"442\" y=\"132\" text-anchor=\"middle\" font-size=\"10\" font-family=\"JetBrains Mono, monospace\" fill=\"#7E918B\">OUTPUT</text></svg>");

    let gate_tabs: Vec<TabItem> = GATES.iter().map(|g| TabItem::new(*g, *g)).collect();
    let truth_rows = [(0u8, 0u8), (0, 1), (1, 0), (1, 1)];
    let (status_text, status_kind) = if let Some(t) = &target_gate {
        if gate_v == *t {
            (
                format!(
                    "● {} matches the rule — output 0 only when both inputs are 1",
                    gate_v
                ),
                "is-ok".to_string(),
            )
        } else if picked() {
            (
                format!(
                    "That is {}: {}. Keep searching for {}'s rule.",
                    gate_v,
                    gate_hint(&gate_v),
                    t
                ),
                "is-warn".to_string(),
            )
        } else {
            (
                "Goal: select the gate that outputs 0 only when A=1 and B=1".to_string(),
                String::new(),
            )
        }
    } else {
        (
            "Flip inputs and switch gates — watch the truth table".to_string(),
            String::new(),
        )
    };

    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sim-controls logic-controls",
                div { class: "logic-inputs",
                    button {
                        r#type: "button",
                        class: if av != 0 { "logic-input is-on" } else { "logic-input" },
                        aria_pressed: if av != 0 { "true" } else { "false" },
                        onclick: move |_| a.set(if a() == 1 { 0 } else { 1 }),
                        span { "A" }
                        strong { "{av}" }
                    }
                    button {
                        r#type: "button",
                        class: if bv != 0 { "logic-input is-on" } else { "logic-input" },
                        aria_pressed: if bv != 0 { "true" } else { "false" },
                        onclick: move |_| b.set(if b() == 1 { 0 } else { 1 }),
                        span { "B" }
                        strong { "{bv}" }
                    }
                }
                div { class: "logic-gates",
                    SimTabs {
                        items: gate_tabs,
                        active: gate_v.clone(),
                        on_pick: move |g: String| {
                            gate.set(g);
                            picked.set(true);
                        },
                    }
                }
            }
            div { class: "logic-stage",
                div { dangerous_inner_html: "{svg}" }
                div { class: "truth-table", role: "table",
                    div { class: "tt-row tt-head",
                        span { "A" }
                        span { "B" }
                        span { "{gate_v}" }
                    }
                    for (x, y) in truth_rows {
                        {
                            let o = gate_eval(&gate_v, x, y);
                            let cur = x == av && y == bv;
                            let row_cls = if cur { "tt-row is-current" } else { "tt-row" };
                            let out_cls = if o != 0 { "tt-out is-on" } else { "tt-out" };
                            rsx! {
                                div { class: "{row_cls}",
                                    span { "{x}" }
                                    span { "{y}" }
                                    span { class: "{out_cls}", "{o}" }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: "output".to_string(), value: out.to_string() }
                SimReadout { label: "rule".to_string(), value: gate_hint(&gate_v).to_string(), wide: true }
            }
            SimStatus { text: status_text, kind: status_kind }
        }
    }
}
