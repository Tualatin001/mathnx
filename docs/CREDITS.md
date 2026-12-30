# Credits & reused open-source code

Lattice is a pure **Rust + Dioxus + YAML + WebAssembly** workspace. Proven algorithms, simulation cores and framework patterns are reused from adjacent reference repositories and open-source projects instead of being re-implemented from scratch.

| Source | License | What was reused / adapted |
| --- | --- | --- |
| **KINETICA** (`/opt/goinfre/julianal/new`) | MIT (see `crates/sim/LICENSE-KINETICA`) | The complete 21-model computational-physics core, deterministic fixed-step `World` runtime, catalog/parameters/presets/actions, paint-list protocol (`Painter`), software 3D helpers and legacy test suite are copied/adapted into `crates/sim`. The browser stage replays the paint list in pure Rust through `web-sys` Canvas 2D (no JavaScript engine). |
| **MathViz** (`/opt/goinfre/julianal/RE/mathviz`) | MIT | Orbiting 3D perspective camera/vector helpers (`platform/gfx3d.rs`) adapted into `crates/core/src/gfx3d.rs` for the Rust Transform Lab; matrix formatting/parsing and the matrix-multiplication grid UI served as the reference for the unified matrix component. |
| **complex-systems-rs** (`/opt/goinfre/julianal/CS/complex-systems-rs`) | CC-BY-4.0 content / Rust port | Reusable framework patterns: compile-time YAML content embedding with Serde + `OnceLock`, Dioxus/WASM + Canvas 2D figure lifecycle, pure-Rust build/test/static-server pipeline and native math typesetting approach. |
| **lattices** (`/opt/goinfre/julianal/RE/lattices`) | ISC | Reviewed as reference for square/hex lattice coordinates and neighbourhood conventions; the pure-Rust lab/graph presets and simulation core are self-contained. |
| **The Prisoner's Kaleidoscope** (`/opt/goinfre/julianal/RE/prisoners_kaleidoscope`) | CC-BY-4.0 | Reviewed as a reusable STEM-explorable reference; not bundled into the current build. |
| **Lattice legacy content** | Original project content | All quiz generators, curated problems, courses, deep lessons, labs/drills, exams, blitz modes, paths, trainer challenges, recipes, animations, and Polymath lessons/datasets were migrated to canonical YAML and/or native Rust generators. |
| **Polymath real datasets** | Factual data / credited in `data/polymath/sources.yaml` | Periodic table (Bowserinator/Periodic-Table-JSON), NASA NSSDCA planetary fact sheet, NOAA GML Mauna Loa CO₂ annual means. |
| **Fonts** | SIL OFL | Fraunces, Manrope, JetBrains Mono — self-hosted in `assets/fonts/`. |

The adjacent reference folders (`/opt/goinfre/julianal/RE`, `/opt/goinfre/julianal/CS`, `/opt/goinfre/julianal/new`) were read-only inputs; nothing in them was modified.
