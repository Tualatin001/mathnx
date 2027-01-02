# MathNX Desktop (native EGUI app)

`mathnx-desktop` is the native, cross-platform visual application over the same
pure-Rust backend used by the browser and CLI. It uses the vendored EGUI
workspace (`vendor/egui`) through local path dependencies (`egui` + `eframe`,
glow renderer, X11/Wayland on Linux and the native backends on Windows/macOS).

## Run

```bash
# EGUI/eframe sources are vendored inside vendor/egui
cargo xtask desktop      # release build -> dist/desktop/mathnx-desktop + selftest
cargo run --release -p mathnx-desktop --locked
cargo run -p mathnx-desktop -- --model cloth3d
cargo run -p mathnx-desktop -- --smoke 30     # open, render 30 frames, exit
cargo run -p mathnx-desktop -- --selftest     # headless all-model replay + paused orbit test
```

## Feature parity with the browser simulation stage

* **Gallery/backdrop** — all 20 simulations (18 KINETICA physics models + MathNX
  Explorer and Prisoner's Kaleidoscope), grouped by category with live search and
  keyboard `←`/`→` switching.
* **Native paint-list canvas** — `EguiPaintRenderer` replays the unchanged KINETICA
  wire format directly into EGUI meshes, shapes, text and textures: BG gradients/
  glows, SDF SHAPE variants (rounded rects, gradients, ellipses, glows, orbs,
  rings), capsule LINEs, vertex-coloured POLY triangles, glyph TEXT quads, and
  R8/RGBA8 FIELD textures with debug-free CPU shading for modes 0–7.
* **Full backend controls** — Play/Pause, Reset, single tick (`Step`), time scale
  0–4×, tick rate 10–240 Hz, presets, actions, every catalog parameter with its
  units/decimals, telemetry observables, rolling scope canvas and runtime stats.
* **Interaction** — drag/drop and hover forwarded to `World` input events with
  pointer capture semantics (dragging continues outside the canvas) and wheel
  zoom. Interactions apply even while paused without advancing the simulation
  clock: orbit cameras (Orrery/Galaxy/Cloth3D), Three-Body dragging, gravity-assist
  aiming, cloth grab, pendulum bobs, Pendulum Wave, Galton bead dragging, St-FLIP
  stirring, Mixwell painting, Ising/Reaction-Diffusion painting, Aerofoil angle of
  attack, Wave Tank pebbles, seismic tower push and piston revving.
* **Scene YAML** — copy/edit/apply the `World::scene_yaml()` settings document
  used by the native API (legacy JSON scene APIs remain available for the web app).
* **Backend status** — live catalog/YAML/runtime diagnostics, embedded MathViz
  config counts and paint-list counters.
* **Headless audit** — `--selftest` replays all 20 models through the EGUI paint
  backend in an offscreen EGUI pass and verifies paused orbit interaction changes
  the paint list without incrementing ticks.

## Cross-platform notes

The app code uses only `std`, `egui`, `eframe` and MathNX crates. `eframe` with
the `glow` renderer builds on Linux (X11/Wayland), Windows and macOS; on Linux the
required system libraries are the usual winit/glutin set (`libxkbcommon`, X11/
Wayland client libs, OpenGL/EGL drivers). No platform-specific code is used in
`crates/desktop`.


## Release artifacts

`cargo xtask desktop` builds the optimized Linux release and writes:

- `dist/desktop/mathnx-desktop` — Linux x86-64 ELF (glow/OpenGL)
- `dist/desktop/mathnx-desktop.exe` — Windows x86-64 GUI PE (cross-built with
  `x86_64-pc-windows-gnu` + MinGW toolchain)

To cross-compile the Windows executable on Linux:

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release -p mathnx-desktop --locked --target x86_64-pc-windows-gnu
```

On Windows, build natively with `cargo build --release -p mathnx-desktop`.
Both binaries include all 20 simulations from the web interface (`18 KINETICA
physics models + MathNX Explorer + Prisoner's Kaleidoscope`), with the removed
Golden Line, 2D Cloth, Truss Bridge and SPH Fluid models excluded.
