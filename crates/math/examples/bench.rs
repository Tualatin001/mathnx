//! Deterministic micro-benchmarks for the hot numerical kernels.
//! Run with: `cargo run --release -p mathnx-math --example bench`

use mathnx_math::fields::{Boundary, GrayScott, GrayScottParams, WaveFdtd};
use mathnx_math::ode::{rk4_step, OdeScratch};
use mathnx_math::signal::FftPlan;
use mathnx_math::Complex64;
use std::hint::black_box;
use std::time::Instant;

fn bench_gray_scott() {
    let (w, h) = (160usize, 100usize);
    let mut sim = GrayScott::new(w, h);
    sim.seed_blob(80.0, 50.0, 8.0);
    let params = GrayScottParams::default();
    for _ in 0..10 {
        sim.step(params, Boundary::Periodic);
    }
    let iters = 200;
    let start = Instant::now();
    for _ in 0..iters {
        sim.step(params, Boundary::Periodic);
    }
    let dt = start.elapsed().as_secs_f64();
    let cells = (w * h * iters) as f64 / 1e6;
    println!(
        "gray_scott  {w}x{h}: {:.3} ms/step, {:.1} Mcell/s ({:.3}s total)",
        dt * 1000.0 / iters as f64,
        cells / dt,
        dt
    );
    black_box(sim.total_v());
}

fn bench_fft() {
    let n = 4096usize;
    let mut plan = FftPlan::new(n);
    let mut buf: Vec<Complex64> = (0..n)
        .map(|i| {
            Complex64::new(
                (i as f64 * 0.013).sin() + 0.25 * (i as f64 * 0.071).cos(),
                (i as f64 * 0.017).cos(),
            )
        })
        .collect();
    for _ in 0..50 {
        plan.forward_in_place(&mut buf);
        plan.inverse_in_place(&mut buf);
    }
    let iters = 1000;
    let start = Instant::now();
    for _ in 0..iters {
        plan.forward_in_place(&mut buf);
        plan.inverse_in_place(&mut buf);
    }
    let dt = start.elapsed().as_secs_f64();
    println!(
        "fft         n={n}: {:.1} ktransform/s, {:.2} us/transform-pair ({:.3}s total)",
        iters as f64 / dt / 1000.0,
        dt * 1e6 / iters as f64,
        dt
    );
    black_box(buf[0].re);
}

fn bench_rk4() {
    // 6-DOF coupled oscillators exercising stage scratch reuse.
    let n = 6usize;
    let mut rhs = |_t: f64, y: &[f64], out: &mut [f64]| {
        for i in 0..n / 2 {
            out[2 * i] = y[2 * i + 1];
            let k = 1.0 + i as f64 * 0.25;
            out[2 * i + 1] = -k * y[2 * i] + 0.15 * (y[(2 * i + 2) % n] - y[2 * i]);
        }
    };
    let mut y = [1.0, 0.0, 0.5, -0.2, 0.0, 0.3];
    let mut next = [0.0; 6];
    let mut scratch = OdeScratch::new(n);
    let iters = 200_000;
    let start = Instant::now();
    for i in 0..iters {
        rk4_step(
            &mut rhs,
            i as f64 * 0.001,
            &y,
            0.001,
            &mut next,
            &mut scratch,
        )
        .unwrap();
        y = next;
    }
    let dt = start.elapsed().as_secs_f64();
    println!(
        "rk4         n={n}: {:.2} Mstep/s, {:.1} ns/step ({:.3}s total)",
        iters as f64 / dt / 1e6,
        dt * 1e9 / iters as f64,
        dt
    );
    black_box(y[0]);
}

fn bench_laplacian_and_wave() {
    use mathnx_math::fields::laplacian5;
    let (w, h) = (256usize, 256usize);
    let src: Vec<f64> = (0..w * h).map(|i| ((i % w) as f64 * 0.05).sin()).collect();
    let mut dst = vec![0.0; w * h];
    for _ in 0..20 {
        laplacian5(&src, &mut dst, w, h, 1.0, Boundary::Periodic);
    }
    let iters = 200;
    let start = Instant::now();
    for _ in 0..iters {
        laplacian5(&src, &mut dst, w, h, 1.0, Boundary::Periodic);
    }
    let dt = start.elapsed().as_secs_f64();
    println!(
        "lap5        {w}x{h}: {:.1} Mcell/s, {:.3} ms/grid ({:.3}s total)",
        (w * h * iters) as f64 / dt / 1e6,
        dt * 1000.0 / iters as f64,
        dt
    );
    black_box(dst[0]);

    let mut wave = WaveFdtd::new(128, 128, 1.0, 1.0);
    wave.excite(64.0, 64.0, 4.0, 1.0);
    let iters = 500;
    let start = Instant::now();
    for _ in 0..iters {
        wave.step(0.4, Boundary::Clamp).unwrap();
    }
    let dt = start.elapsed().as_secs_f64();
    println!(
        "wave_fdtd   128x128: {:.3} ms/step, {:.1} Mcell/s ({:.3}s total)",
        dt * 1000.0 / iters as f64,
        (128.0 * 128.0 * iters as f64) / dt / 1e6,
        dt
    );
    black_box(wave.energy());
}

fn main() {
    println!("mathnx-math representative kernels (release build)");
    bench_gray_scott();
    bench_fft();
    bench_rk4();
    bench_laplacian_and_wave();
}
