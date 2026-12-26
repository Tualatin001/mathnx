# Terminal visuals with Braille — optional extension

The original brief asked for *visual* math: see any function graph, curve, shape, coordinates and
transform the way GeoGebra/Desmos show them. The web canvas was removed in the TUI rewrite; the
result is lean and scriptable, but function/geometry/Argand-plane visuals disappeared from the
frontend. Unicode Braille brings a useful slice of them back **without dependencies, colours or
terminal graphics protocols**.

Each character cell is one Braille glyph (U+2800–U+28FF) holding a 2×4 dot grid. A 72×18 region
of the existing TUI becomes a 144×72-dot canvas — plenty for:

- function plots (`y = f(x)`) sampled across the viewport, with axes;
- implicit curves (`x²/16 + y²/9 = 1`, circles, level sets) via marching squares;
- complex plane: unit circle, roots of unity, polygons/paths;
- geometry sketches: triangles, circumcircles, vectors, translated/rotated shapes;
- linear-map intuition: transformed grid, unit square (small 2D grid).

`aux/tools/braille_plot.py` is a standalone prototype (Python stdlib only; run it with
`python3 aux/tools/braille_plot.py --preview`). Sample renders are in
`aux/prototypes/samples/`:

- `function_damped_sine.txt` — sampled curve with axes
- `complex_roots.txt` — fifth roots of unity on the unit circle
- `geometry_triangle_circle.txt` — triangle + circumcircle (the lc6 exam figure)
- `conic_ellipse.txt` — implicit ellipse + line + shaded region

## Minimal Rust integration sketch

The Python maps directly to ~120 lines of Rust in `src/tui.rs` (or a new `src/plot.rs`):

```rust
struct BrailleCanvas {
    cols: usize, rows: usize,
    xmin: f64, xmax: f64, ymin: f64, ymax: f64,
    cells: Vec<u8>, // cols * rows, each a Braille bitmask
}

// Dot offsets: (dx, dy) -> bit
const BITS: [[u8; 4]; 2] = [
    [0x01, 0x02, 0x04, 0x40], // left column,  rows 0..3
    [0x08, 0x10, 0x20, 0x80], // right column, rows 0..3
];

// world -> dot: dot_x = round((x-xmin)/(xmax-xmin) * (cols*2-1))
//               dot_y = round((1 - (y-ymin)/(ymax-ymin)) * (rows*4-1))
// world y grows upward; dot rows grow downward.
// Render: chr(0x2800 | bits) per cell, spaces for empty cells.
```

Primitives: `set_dot`, world `line` (integer step loop, no Bresenham needed at this resolution),
`plot(fn)` (sample ~4×dot width), `contour(|x,y| f)` (marching squares over dot grid),
`fill_region(pred, stride)` (checked shading), `axes()`. Text labels/ticks/legend stay outside the
canvas as ordinary TUI lines (`axes: x ∈ [-1, 11] | y ∈ [-2.5, 9.5]`), avoiding wide-glyph width
issues inside the dot grid.

## Where it could live (keep it small)

1. **Visual reference pager** in Reference / Labs: a few static figures (unit circle, trig wave,
   Argand plane, quaternion rotation projection, triangle centres, conic sections, planar graph
   examples). Each is a pure function returning `Vec<String>`; `PgUp/PgDn` already pages content.
2. **One interactive "Graph" lab or `lattice plot` CLI verb**: take a small set of safe
   expressions (sin/cos/exp/poly/implicit) or preset curves with parameter slider keys `[`/`]` and
   redraw on keypress; reuse existing `poll_key`/`draw_lines`. No parser needed at first: presets
   plus a tiny `f(x)` parser would be enough.
3. **Exam/lab figures**: `Question.figure` exists in the schema and is currently printed as text;
   a `figure` id could select a Braille sketch below the prompt.

## References worth borrowing ideas from

- Ratatui `Canvas` + `Marker::Braille`: <https://ratatui.rs/examples/widgets/canvas/> (MIT)
- `textplots`: <https://github.com/loony-bean/textplots-rs>
- `termplot-rs` (Braille, 3D projections): <https://github.com/sabbat-cloud/termplot>
- `malevich` (terminal plotting grammar, axes): <https://github.com/shergin/malevich>
- `textcanvas`: <https://github.com/qrichert/textcanvas>

Debloat check: the prototype adds **zero crates**, ~10 lines of ANSI/terminal code and one
self-contained module; it does not require colour or alternate graphics modes. It is optional and
orthogonal to the CLI/data/test foundation. If the team decides terminal visuals are out of scope,
the prototype still serves as a design reference and a quick way to generate text figures for the
README or exam prompts.
