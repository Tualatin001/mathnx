use super::common::*;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use mathnx_content::polymath::{cfg_i64, cfg_string, cfg_usize};

#[derive(Clone, Debug, PartialEq)]
struct SortFrame {
    arr: Vec<i64>,
    compare: Vec<usize>,
    swap: Vec<usize>,
    sorted: Vec<usize>,
    comparisons: u32,
    swaps: u32,
}

fn push_frame(
    frames: &mut Vec<SortFrame>,
    arr: &[i64],
    compare: &[usize],
    swap: &[usize],
    sorted: &[usize],
    comparisons: u32,
    swaps: u32,
) {
    frames.push(SortFrame {
        arr: arr.to_vec(),
        compare: compare.to_vec(),
        swap: swap.to_vec(),
        sorted: sorted.to_vec(),
        comparisons,
        swaps,
    });
}

fn merge_sort(
    a: &mut Vec<i64>,
    lo: usize,
    hi: usize,
    comps: &mut u32,
    swaps: &mut u32,
    frames: &mut Vec<SortFrame>,
) {
    if hi.saturating_sub(lo) <= 1 {
        return;
    }
    let mid = (lo + hi) / 2;
    merge_sort(a, lo, mid, comps, swaps, frames);
    merge_sort(a, mid, hi, comps, swaps, frames);
    let left = a[lo..mid].to_vec();
    let right = a[mid..hi].to_vec();
    let mut i = 0usize;
    let mut j = 0usize;
    let mut k = lo;
    while i < left.len() && j < right.len() {
        *comps += 1;
        if left[i] <= right[j] {
            a[k] = left[i];
            i += 1;
        } else {
            a[k] = right[j];
            j += 1;
        }
        *swaps += 1;
        let c1 = lo + i.min(left.len().saturating_sub(1));
        let c2 = mid + j.min(right.len().saturating_sub(1));
        push_frame(frames, a, &[c1, c2], &[k], &[], *comps, *swaps);
        k += 1;
    }
    while i < left.len() {
        a[k] = left[i];
        i += 1;
        *swaps += 1;
        push_frame(frames, a, &[], &[k], &[], *comps, *swaps);
        k += 1;
    }
    while j < right.len() {
        a[k] = right[j];
        j += 1;
        *swaps += 1;
        push_frame(frames, a, &[], &[k], &[], *comps, *swaps);
        k += 1;
    }
    let sorted: Vec<usize> = (lo..hi).collect();
    push_frame(frames, a, &[], &[], &sorted, *comps, *swaps);
}

fn build_frames(alg: &str, initial: &[i64]) -> Vec<SortFrame> {
    let mut frames = Vec::new();
    let mut a = initial.to_vec();
    let mut comps = 0u32;
    let mut swaps = 0u32;
    let n = a.len();
    match alg {
        "bubble" => {
            push_frame(&mut frames, &a, &[], &[], &[], 0, 0);
            if n > 1 {
                for i in 0..n - 1 {
                    for j in 0..(n - 1 - i) {
                        comps += 1;
                        let swapped = a[j] > a[j + 1];
                        if swapped {
                            a.swap(j, j + 1);
                            swaps += 1;
                        }
                        let sorted: Vec<usize> = (0..=i).map(|k| n - 1 - k).collect();
                        let cmp = vec![j, j + 1];
                        let sw = if swapped { vec![j, j + 1] } else { vec![] };
                        push_frame(&mut frames, &a, &cmp, &sw, &sorted, comps, swaps);
                    }
                }
            }
            let sorted: Vec<usize> = (0..n).collect();
            push_frame(&mut frames, &a, &[], &[], &sorted, comps, swaps);
        }
        "insertion" => {
            let first_sorted = if n > 0 { vec![0] } else { vec![] };
            push_frame(&mut frames, &a, &[], &[], &first_sorted, 0, 0);
            for i in 1..n {
                let mut j = i;
                while j > 0 {
                    comps += 1;
                    if a[j - 1] > a[j] {
                        a.swap(j - 1, j);
                        swaps += 1;
                        push_frame(
                            &mut frames,
                            &a,
                            &[j - 1, j],
                            &[j - 1, j],
                            &(0..=i).collect::<Vec<_>>(),
                            comps,
                            swaps,
                        );
                        j -= 1;
                    } else {
                        push_frame(
                            &mut frames,
                            &a,
                            &[j - 1, j],
                            &[],
                            &(0..=i).collect::<Vec<_>>(),
                            comps,
                            swaps,
                        );
                        break;
                    }
                }
            }
            let sorted: Vec<usize> = (0..n).collect();
            push_frame(&mut frames, &a, &[], &[], &sorted, comps, swaps);
        }
        "selection" => {
            push_frame(&mut frames, &a, &[], &[], &[], 0, 0);
            if n > 1 {
                for i in 0..n - 1 {
                    let mut min_idx = i;
                    for j in (i + 1)..n {
                        comps += 1;
                        if a[j] < a[min_idx] {
                            min_idx = j;
                        }
                        let sorted: Vec<usize> = (0..i).collect();
                        push_frame(&mut frames, &a, &[min_idx, j], &[], &sorted, comps, swaps);
                    }
                    if min_idx != i {
                        a.swap(i, min_idx);
                        swaps += 1;
                        let sorted: Vec<usize> = (0..=i).collect();
                        push_frame(
                            &mut frames,
                            &a,
                            &[i, min_idx],
                            &[i, min_idx],
                            &sorted,
                            comps,
                            swaps,
                        );
                    }
                }
            }
            let sorted: Vec<usize> = (0..n).collect();
            push_frame(&mut frames, &a, &[], &[], &sorted, comps, swaps);
        }
        _ => {
            push_frame(&mut frames, &a, &[], &[], &[], 0, 0);
            merge_sort(&mut a, 0, n, &mut comps, &mut swaps, &mut frames);
            let sorted: Vec<usize> = (0..n).collect();
            push_frame(&mut frames, &a, &[], &[], &sorted, comps, swaps);
        }
    }
    frames
}

fn shuffled(n: usize, seed: u32) -> Vec<i64> {
    let mut arr: Vec<i64> = (1..=n as i64).collect();
    let mut s = seed;
    let mut rnd = move || -> f64 {
        s = s.wrapping_add(0x6D2B79F5);
        let mut t = s;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) as f64) / 4_294_967_296.0
    };
    if n > 1 {
        for i in (1..n).rev() {
            let j = ((rnd() * (i + 1) as f64).floor() as usize).min(i);
            arr.swap(i, j);
        }
    }
    arr
}

fn complexity(alg: &str) -> &'static str {
    match alg {
        "merge" => "O(n log n)",
        _ => "O(n²)",
    }
}

fn alg_label(alg: &str) -> &'static str {
    match alg {
        "insertion" => "Insertion",
        "selection" => "Selection",
        "merge" => "Merge",
        _ => "Bubble",
    }
}

#[component]
pub fn SortScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let is_solve = mode == "solve";
    let size = cfg_usize(cfg, "size", if is_solve { 8 } else { 9 }).clamp(2, 24);
    let seed0 = cfg_i64(cfg, "seed", 17) as u32;
    let accent_c = if accent.is_empty() {
        C_VIOLET.to_string()
    } else {
        accent.clone()
    };

    let mut arr = use_signal(|| shuffled(size, seed0));
    let mut alg = use_signal(|| "bubble".to_string());
    let mut frame_idx = use_signal(|| 0usize);
    let mut playing = use_signal(|| false);
    let mut speed = use_signal(|| 3usize);
    let mut seed = use_signal(|| seed0);
    let mut play_gen = use_signal(|| 0u32);
    let mut solved = use_signal(|| false);

    use_effect(move || {
        let frs = build_frames(&alg(), &arr());
        let fi = frame_idx();
        if is_solve && !frs.is_empty() && fi >= frs.len() - 1 && !solved() {
            solved.set(true);
            on_solve.call(());
        }
    });

    let alg_v = alg();
    let arr_v = arr();
    let frames = build_frames(&alg_v, &arr_v);
    let total = frames.len().saturating_sub(1);
    let idx = frame_idx().min(total);
    let frame = frames.get(idx).cloned().unwrap_or(SortFrame {
        arr: arr_v.clone(),
        compare: vec![],
        swap: vec![],
        sorted: vec![],
        comparisons: 0,
        swaps: 0,
    });
    let done = idx >= total;
    let max_v = frame.arr.iter().copied().max().unwrap_or(1).max(1) as f64;
    let playing_v = playing();
    let speed_v = speed();
    let speed_label = match speed_v {
        1 => "Slow",
        2 => "Calm",
        3 => "Steady",
        4 => "Quick",
        _ => "Fast",
    };
    let (status_text, status_kind) = if done {
        if is_solve {
            ("● All bars sorted".to_string(), "is-ok".to_string())
        } else {
            (
                format!(
                    "Sorted · {} comparisons · {} writes/swaps",
                    frame.comparisons, frame.swaps
                ),
                "is-ok".to_string(),
            )
        }
    } else if is_solve {
        (
            format!("Goal: sort the bars · {} / {} steps", idx, total),
            String::new(),
        )
    } else {
        (
            "Choose an algorithm, then press Play or Step".to_string(),
            String::new(),
        )
    };

    let alg_tabs: Vec<TabItem> = [
        ("bubble", "Bubble"),
        ("insertion", "Insertion"),
        ("selection", "Selection"),
        ("merge", "Merge"),
    ]
    .iter()
    .map(|(id, label)| TabItem::new(*id, *label))
    .collect();

    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sort-stage",
                div { class: "sort-bars",
                    for (i, v) in frame.arr.iter().enumerate() {
                        {
                            let mut cls = String::from("sort-bar");
                            if frame.sorted.contains(&i) { cls.push_str(" is-sorted"); }
                            if frame.compare.contains(&i) { cls.push_str(" is-compare"); }
                            if frame.swap.contains(&i) { cls.push_str(" is-swap"); }
                            let h_pct = (8.0f64).max((*v as f64 / max_v) * 88.0);
                            rsx! {
                                div { class: "{cls}", style: "height:{h_pct:.1}%;",
                                    span { "{v}" }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "sim-controls",
                SimTabs {
                    items: alg_tabs,
                    active: alg_v.clone(),
                    on_pick: move |id: String| {
                        playing.set(false);
                        play_gen.set(play_gen() + 1);
                        alg.set(id);
                        frame_idx.set(0);
                        solved.set(false);
                    },
                }
                div { class: "sim-actions",
                    SimButton {
                        label: if playing_v { "❚❚ Pause".to_string() } else { "▶ Play".to_string() },
                        primary: true,
                        on_click: move |_| {
                            if playing() {
                                playing.set(false);
                                play_gen.set(play_gen() + 1);
                            } else {
                                let frs = build_frames(&alg(), &arr());
                                let last = frs.len().saturating_sub(1);
                                if frame_idx() >= last {
                                    frame_idx.set(0);
                                }
                                playing.set(true);
                                let g = play_gen() + 1;
                                play_gen.set(g);
                                spawn(async move {
                                    loop {
                                        if !playing() || play_gen() != g {
                                            break;
                                        }
                                        let delay = match speed() {
                                            1 => 520u32,
                                            2 => 380,
                                            3 => 260,
                                            4 => 160,
                                            _ => 90,
                                        };
                                        TimeoutFuture::new(delay).await;
                                        if !playing() || play_gen() != g {
                                            break;
                                        }
                                        let frs = build_frames(&alg(), &arr());
                                        let fi = frame_idx();
                                        if fi + 1 < frs.len() {
                                            frame_idx.set(fi + 1);
                                        } else {
                                            playing.set(false);
                                            play_gen.set(play_gen() + 1);
                                            break;
                                        }
                                    }
                                });
                            }
                        },
                    }
                    SimButton {
                        label: "Step".to_string(),
                        on_click: move |_| {
                            playing.set(false);
                            play_gen.set(play_gen() + 1);
                            let frs = build_frames(&alg(), &arr());
                            let fi = frame_idx();
                            if fi + 1 < frs.len() {
                                frame_idx.set(fi + 1);
                            }
                        },
                    }
                    SimButton {
                        label: "Shuffle".to_string(),
                        on_click: move |_| {
                            playing.set(false);
                            play_gen.set(play_gen() + 1);
                            let ns = (seed() * 7 + 13) % 997;
                            seed.set(ns);
                            arr.set(shuffled(size, ns));
                            frame_idx.set(0);
                            solved.set(false);
                        },
                    }
                }
                SimSlider {
                    label: "speed".to_string(), min: 1.0, max: 5.0, step: 1.0,
                    value: speed_v as f64, display: speed_label.to_string(),
                    accent: accent_c.clone(),
                    on_input: move |v: f64| speed.set(v.round().clamp(1.0, 5.0) as usize),
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: "algorithm".to_string(), value: alg_label(&alg_v).to_string() }
                SimReadout { label: "comparisons".to_string(), value: frame.comparisons.to_string() }
                SimReadout { label: "writes / swaps".to_string(), value: frame.swaps.to_string() }
                SimReadout { label: "worst-case".to_string(), value: complexity(&alg_v).to_string() }
            }
            SimStatus { text: status_text, kind: status_kind }
        }
    }
}
