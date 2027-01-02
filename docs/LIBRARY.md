# MathNX shared libraries — `mathnx-math`, `mathnx-gfx`, `mathnx-viz`

Pure-Rust, platform-independent crates extracted from the MathViz core, the
complex-systems figure helpers and the KINETICA paint-list/3D code. None of
these three crates depends on `web-sys`, `wasm-bindgen` or Dioxus; the Dioxus
app and native runtime are the only consumers of the web/native stacks.

## `mathnx-math` (`crates/math`)

| Module | Responsibility |
| --- | --- |
| `linalg` | Exact `Frac`/Bareiss/rref utilities plus `Vec2/3/4`, `Mat2/3/4`, `Complex`, dense `Dense` LU/QR/Cholesky/Jacobi symmetric eigen, 2×2 analytic eigen, GF(2) rank/rref/solve/nullspace/inverse/multiply. |
| `ode` | Scratch-reusing `rk4_step`, adaptive `Dopri5` (FSAL Dormand–Prince 5(4)), symplectic `Verlet`, seeded `EulerMaruyama` and substep splitting. |
| `fields` | `Grid2D`, `Boundary` modes, 5/9-point Laplacians, double-buffered `GrayScott`, CFL-checked `WaveFdtd`, checkerboard `IsingGrid` and Metropolis `XyGrid` sweeps. |
| `signal` | `FftPlan` (reusable rustfft plans), `fft`/`ifft`/`rfft`/`irfft`, `frfft1d`-backed `FractionalDft`, windows, allocation-free `StftPlan`, `stft`/`istft`, plus the original MathViz FFT-cube `Signal`. |
| `stats` | Deterministic `Rng`/streams and `XorShift64`, normal/uniform/exponential/Bernoulli/categorical distributions, summaries, `Histogram`, KDE + Silverman bandwidth, QR least squares/`polyfit`/`linear_regression`, covariance PCA. |
| `geometry` | Quadratic/cubic Bézier evaluation, derivatives/subdivision/flattening, SVG path parser/flattener/serialiser (`M/L/H/V/Q/T/C/S/Z`), convex hull, polygon area/centroid/point-in-poly, segment intersection, quad→ellipse re-exports and perspective/orthographic projections. |
| `astro` | Re-exports `astronomy` (solar system, planisphere, horizon) plus Kepler solver, orbit position and vis-viva speed. |
| `number` | Re-exports `sieve`/`float_exposed` plus gcd/lcm, modular exponentiation, deterministic Miller–Rabin, continued fractions, grouped formatting. |
| `graph` | Adjacency-list graph, BFS/DFS, unweighted and Dijkstra paths, components, topological sort, Kruskal MST, adjacency matrix and PageRank iteration. |
| `expr` | Pure expression parser/evaluator (moved from the content crate), templates, Unicode/implicit-multiplication normalisation and free-variable collection. |
| Existing ports | `astronomy`, `config` (+ `config/*.yaml`), `ellipse`, `fft`, `float_exposed`, `gaussian`, `lattices`, `matrix`, `mind`, `prisoners`, `rng`, `sieve` and all original MathViz tests remain in place. |

## `mathnx-gfx` (`crates/gfx`)

* `Col` + `Painter` paint-list wire format (moved unchanged from KINETICA),
  including `FIELD` R8/RGBA8 commands and scissor clips.
* `palette`: `Palette`, `ColorRamp`, sorted colour stops and the shared
  `wave_palette` matching the KINETICA GPU wave shader.
* `camera3`: canonical `Vec3` (re-exported from `mathnx-math::linalg`),
  `Camera3`, `Ray`, `Camera2`, `shade_surface`.
* `field_texture`: `FieldTexture` / `FieldFormat` with bilinear R8/RGBA sampling.
* `text`: explicit `TextMetrics`, glyph slots and atlas UV helpers.
* Shared `Rng`, `fmt`, `wrap_pi` are re-exported from `mathnx-math` (no local
  duplicate implementations).

## `mathnx-viz` (`crates/viz`)

* `axes`: `Rect`, `PlotTheme` (dark/light), nice ticks, `Axes` mapping and
  paint-list grid/labels.
* `plot2d`: `Plot2D` line/scatter/bar series with clipping and glow strokes.
* `heatmap`: `HeatmapView` with palette cells, colour bar and field conversion.
* `lattice`: square and hex `LatticeView`.
* `network`: `NetworkView`, circular layout and deterministic spring layout.
* `phase`: `PhasePortrait` direction field and trajectories.
* `hud`: `Hud`, `Legend`, `ControlDescriptor`/`ControlKind`/`ControlPanel`.
* `figure`: pure SVG figure helpers moved out of the app's Polymath scene
  helper module (single copy, re-exported by the app).
* `engine3d`: now re-exports the canonical `mathnx-gfx::camera3`; `gfx3d` uses
  the shared `Vec3` and still hosts the MathViz orbit-camera adapter.
* `tex` / `tex_html`: existing TeX-subset renderers.

## Verification

```bash
cargo test -p mathnx-math -p mathnx-gfx -p mathnx-viz --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo run --release -p mathnx-math --example bench
cargo run --release -p mathnx-gfx --example bench
```

The pure math tests include all original 47 MathViz core tests plus the new
kernel tests; doc examples are compiled as doctests. `cargo tree -p mathnx-math
-p mathnx-gfx -p mathnx-viz` confirms there are no `web-sys`, `wasm-bindgen` or
Dioxus dependencies.

## Recorded performance (this host, `release`, measured 2026-12-30)

`cargo run --release -p mathnx-math --example bench`:

| Kernel | Workload | Result |
| --- | --- | --- |
| Gray–Scott double-buffer step | 160×100 cells, periodic | 0.485 ms/step, 33.0 Mcell/s |
| FFT | n = 4096 forward+inverse pair | 22.64 µs/pair, 44.2 ktransform/s |
| RK4 | 6-DOF coupled oscillators | 33.8 ns/step, 29.6 Mstep/s |
| Laplacian 5-point | 256×256 grid | 0.899 ms/grid, 72.9 Mcell/s |
| Wave FDTD | 128×128, dt = 0.4 | 0.036 ms/step, 452.6 Mcell/s |

`cargo run --release -p mathnx-gfx --example bench`:

| Kernel | Workload | Result |
| --- | --- | --- |
| `ColorRamp` lookup | 20 M samples | 5.54 ns/lookup, 180.4 Mlookup/s |
| `wave_palette` | 10 M samples | 26.27 ns/lookup, 38.1 Mlookup/s |
| `FieldTexture` bilinear RGBA | 5 M samples | 25.2 ns/sample, 39.6 Msample/s |
| `TextMetrics::measure` | 31-char label | 22.8 ns/measure |

Host: Linux x86-64, `rustc 1.100.1`, release profile (`opt-level = "s"`, LTO);
timings are single-threaded wall-clock measurements and vary with CPU/load.
