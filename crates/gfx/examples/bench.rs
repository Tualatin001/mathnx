//! Deterministic micro-benchmarks for palette lookup, field sampling and text
//! metrics. Run with: `cargo run --release -p mathnx-gfx --example bench`

use mathnx_gfx::field_texture::FieldTexture;
use mathnx_gfx::palette::{wave_palette, ColorRamp};
use mathnx_gfx::text::TextMetrics;
use mathnx_gfx::Face;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    println!("mathnx-gfx representative lookup kernels (release build)");

    let ramp = ColorRamp::reaction_diffusion();
    let iters = 20_000_000usize;
    let mut acc = 0.0_f32;
    let start = Instant::now();
    for i in 0..iters {
        let t = (i as f32 * 0.618_034) % 1.0;
        let c = ramp.sample(t);
        acc += c.r;
    }
    let dt = start.elapsed().as_secs_f64();
    println!(
        "color_ramp  lookup: {:.2} ns/lookup, {:.1} Mlookup/s ({:.3}s total)",
        dt * 1e9 / iters as f64,
        iters as f64 / dt / 1e6,
        dt
    );
    black_box(acc);

    let mut acc2 = 0.0_f64;
    let iters_w = 10_000_000usize;
    let start = Instant::now();
    for i in 0..iters_w {
        let s = ((i as f64 * 0.37) % 2.0) - 1.0;
        let c = wave_palette(s);
        acc2 += c.g as f64;
    }
    let dt = start.elapsed().as_secs_f64();
    println!(
        "wave_palette lookup: {:.2} ns/lookup, {:.1} Mlookup/s ({:.3}s total)",
        dt * 1e9 / iters_w as f64,
        iters_w as f64 / dt / 1e6,
        dt
    );
    black_box(acc2);

    let tex = FieldTexture::new_rgba(
        64,
        64,
        &(0..64 * 64 * 4)
            .map(|i| (i % 251) as u8)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let iters_t = 5_000_000usize;
    let mut sum = 0.0_f64;
    let start = Instant::now();
    for i in 0..iters_t {
        let u = (i % 997) as f64 / 997.0;
        let v = (i % 631) as f64 / 631.0;
        let p = tex.sample_rgba(u, v);
        sum += p[0] + p[3];
    }
    let dt = start.elapsed().as_secs_f64();
    println!(
        "field_sample bilinear: {:.1} ns/sample, {:.1} Msample/s ({:.3}s total)",
        dt * 1e9 / iters_t as f64,
        iters_t as f64 / dt / 1e6,
        dt
    );
    black_box(sum);

    let mut metrics = TextMetrics::default();
    for face in 0..5 {
        metrics.set_face(face, &[22.0; 144]);
    }
    let iters_m = 500_000usize;
    let mut total = 0.0_f64;
    let start = Instant::now();
    for _ in 0..iters_m {
        total += metrics.measure("KINETICA observatory 0123456789", Face::Mono, 9.0, 1.2);
    }
    let dt = start.elapsed().as_secs_f64();
    println!(
        "text_measure 31 chars: {:.1} ns/measure, {:.1} kmeasure/s ({:.3}s total)",
        dt * 1e9 / iters_m as f64,
        iters_m as f64 / dt / 1000.0,
        dt
    );
    black_box(total);
}
