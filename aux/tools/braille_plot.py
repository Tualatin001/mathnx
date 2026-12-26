#!/usr/bin/env python3
"""Dependency-free Unicode Braille plotting prototype for Lattice.

The TUI currently renders text, tables and bars.  Braille cells (U+2800–U+28FF)
give every character cell a 2×4 sub-pixel grid, so a 72×18 terminal region is a
144×72 dot canvas — enough for function graphs, implicit curves, the complex
plane and geometry sketches.  No crates, no colours, no terminal graphics
protocols required.  Everything here maps 1:1 onto a small Rust module.

Run:
  python3 aux/tools/braille_plot.py            # writes samples to aux/prototypes/samples
  python3 aux/tools/braille_plot.py --preview  # also prints the geometry sample
"""
from __future__ import annotations

import argparse
import math
from pathlib import Path
from typing import Callable, Iterable

# Braille dot bit masks: (dx in 0..2, dy in 0..4) -> bit in the 8-dot cell.
DOT_BITS = {
    (0, 0): 0x01, (0, 1): 0x02, (0, 2): 0x04, (0, 3): 0x40,
    (1, 0): 0x08, (1, 1): 0x10, (1, 2): 0x20, (1, 3): 0x80,
}


class BrailleCanvas:
    """A 2D braille canvas mapped to world coordinates ``[xmin,xmax]×[ymin,ymax]``."""

    def __init__(self, cols: int, rows: int, bounds: tuple[float, float, float, float]):
        self.cols = cols
        self.rows = rows
        self.xmin, self.xmax, self.ymin, self.ymax = bounds
        self.w = cols * 2
        self.h = rows * 4
        self.cells = [[0] * cols for _ in range(rows)]

    # -- coordinate mapping -------------------------------------------------
    def _to_dot(self, x: float, y: float) -> tuple[int, int]:
        fx = (x - self.xmin) / (self.xmax - self.xmin)
        fy = (y - self.ymin) / (self.ymax - self.ymin)
        # World y grows upward; dot rows grow downward.
        cx = int(round(fx * (self.w - 1)))
        cy = int(round((1.0 - fy) * (self.h - 1)))
        return cx, cy

    def _world_at(self, cx: int, cy: int) -> tuple[float, float]:
        x = self.xmin + cx / (self.w - 1) * (self.xmax - self.xmin)
        y = self.ymin + (1.0 - cy / (self.h - 1)) * (self.ymax - self.ymin)
        return x, y

    def dot(self, cx: int, cy: int) -> None:
        if 0 <= cx < self.w and 0 <= cy < self.h:
            self.cells[cy // 4][cx // 2] |= DOT_BITS[(cx % 2, cy % 4)]

    def point(self, x: float, y: float) -> None:
        cx, cy = self._to_dot(x, y)
        self.dot(cx, cy)

    # -- primitives ---------------------------------------------------------
    def line(self, x0: float, y0: float, x1: float, y1: float) -> None:
        a = self._to_dot(x0, y0)
        b = self._to_dot(x1, y1)
        steps = max(abs(b[0] - a[0]), abs(b[1] - a[1]), 1)
        for i in range(steps + 1):
            t = i / steps
            self.dot(round(a[0] + (b[0] - a[0]) * t), round(a[1] + (b[1] - a[1]) * t))

    def polyline(self, pts: Iterable[tuple[float, float]], closed: bool = False) -> None:
        pts = list(pts)
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            self.line(x0, y0, x1, y1)
        if closed and len(pts) > 2:
            self.line(pts[-1][0], pts[-1][1], pts[0][0], pts[0][1])

    def axes(self) -> None:
        if self.ymin <= 0 <= self.ymax:
            self.line(self.xmin, 0, self.xmax, 0)
        if self.xmin <= 0 <= self.xmax:
            self.line(0, self.ymin, 0, self.ymax)

    def plot(self, fn: Callable[[float], float], samples: int | None = None) -> None:
        samples = samples or self.w * 4
        prev: tuple[float, float] | None = None
        for i in range(samples + 1):
            x = self.xmin + (self.xmax - self.xmin) * i / samples
            try:
                y = fn(x)
            except (ValueError, ZeroDivisionError, OverflowError):
                prev = None
                continue
            if y is None or not math.isfinite(y) or y < self.ymin - (self.ymax - self.ymin) * 3 or y > self.ymax + (self.ymax - self.ymin) * 3:
                prev = None
                continue
            if prev is not None and self.ymin <= y <= self.ymax:
                self.line(prev[0], prev[1], x, y)
            prev = (x, y)

    def contour(self, fn: Callable[[float, float], float]) -> None:
        """Draw the zero set of ``fn`` with marching squares on the dot grid."""
        vals = [[0.0] * self.w for _ in range(self.h)]
        for cy in range(self.h):
            for cx in range(self.w):
                x, y = self._world_at(cx, cy)
                try:
                    vals[cy][cx] = fn(x, y)
                except (ValueError, ZeroDivisionError, OverflowError):
                    vals[cy][cx] = float("nan")

        def interp(cx0: int, cy0: int, cx1: int, cy1: int) -> tuple[float, float]:
            v0, v1 = vals[cy0][cx0], vals[cy1][cx1]
            t = 0.5 if not math.isfinite(v0 + v1) or v0 == v1 else -v0 / (v1 - v0)
            t = max(0.0, min(1.0, t))
            return (cx0 + (cx1 - cx0) * t, cy0 + (cy1 - cy0) * t)

        for cy in range(self.h - 1):
            for cx in range(self.w - 1):
                corners = [(cx, cy), (cx + 1, cy), (cx + 1, cy + 1), (cx, cy + 1)]
                v = [vals[y][x] for x, y in corners]
                if any(not math.isfinite(t) for t in v) or all(t == 0 for t in v):
                    continue
                crossings = []
                edges = [(0, 1), (1, 2), (2, 3), (3, 0)]
                for a, b in edges:
                    va, vb = v[a], v[b]
                    if (va <= 0 < vb) or (vb <= 0 < va) or (va >= 0 > vb) or (vb >= 0 > va):
                        p0, p1 = corners[a], corners[b]
                        crossings.append(interp(p0[0], p0[1], p1[0], p1[1]))
                if len(crossings) == 2:
                    self.line_dot(*crossings[0], *crossings[1])
                elif len(crossings) == 4:
                    # Saddle: connect pairs; either pairing gives the same visual level set here.
                    self.line_dot(*crossings[0], *crossings[1])
                    self.line_dot(*crossings[2], *crossings[3])

    def line_dot(self, x0: float, y0: float, x1: float, y1: float) -> None:
        steps = max(int(abs(x1 - x0)), int(abs(y1 - y0)), 1)
        for i in range(steps + 1):
            t = i / steps
            self.dot(round(x0 + (x1 - x0) * t), round(y0 + (y1 - y0) * t))

    def fill_region(self, fn: Callable[[float, float], bool], step: int = 2) -> None:
        for cy in range(0, self.h, step):
            for cx in range(0, self.w, step):
                x, y = self._world_at(cx, cy)
                if fn(x, y):
                    self.dot(cx, cy)

    # -- render -------------------------------------------------------------
    def render(self, trim: bool = True) -> list[str]:
        out = []
        for row in self.cells:
            line = "".join(" " if bits == 0 else chr(0x2800 | bits) for bits in row)
            out.append(line.rstrip() if trim else line)
        return out


def frame(title: str, canvas: BrailleCanvas, xlabel: str, ylabel: str, samples: list[str] | None = None) -> str:
    lines = [title, "┄" * len(title)]
    lines.extend(canvas.render())
    lines.append(f"axes: {xlabel}  |  {ylabel}")
    if samples:
        lines.extend(samples)
    return "\n".join(lines) + "\n"


def demo_function() -> str:
    c = BrailleCanvas(72, 15, (-0.5, 14.5, -1.25, 1.25))
    c.axes()
    c.plot(lambda x: math.sin(x) * math.exp(-x / 6))
    c.point(0, 0)
    return frame("Damped wave  y = sin(x) · e^(−x/6)   x ∈ [−0.5, 14.5]", c,
                 "−0.5 … 14.5", "y ∈ [−1.25, 1.25]",
                 ["  Every glyph is one braille cell = 2×4 dots (144×60 dot grid)."])


def demo_complex_roots() -> str:
    c = BrailleCanvas(62, 17, (-1.35, 1.35, -1.35, 1.35))
    c.axes()
    c.contour(lambda x, y: x * x + y * y - 1.0)
    n = 5
    pts = [(math.cos(2 * math.pi * k / n), math.sin(2 * math.pi * k / n)) for k in range(n)]
    c.polyline(pts, closed=True)
    c.axes()
    return frame("5th roots of unity  z^5 = 1  (unit circle + pentagon)", c,
                 "Re z ∈ [−1.35, 1.35]", "Im z ∈ [−1.35, 1.35]",
                 ["  Roots: 1, e^(2πi/5), e^(4πi/5), e^(6πi/5), e^(8πi/5)."])


def demo_geometry() -> str:
    c = BrailleCanvas(66, 18, (-1.0, 11.0, -2.5, 9.5))
    c.axes()
    A, B, C = (0.0, 0.0), (8.0, 0.0), (2.0, 6.0)
    # circumcircle: centre (4, 2), R² = 20
    c.contour(lambda x, y: (x - 4) ** 2 + (y - 2) ** 2 - 20.0)
    c.polyline([A, B, C], closed=True)
    c.axes()
    return frame("Triangle A(0,0), B(8,0), C(2,6) with circumcircle  O(4,2), R² = 20", c,
                 "x ∈ [−1, 11]", "y ∈ [−2.5, 9.5]",
                 ["  The same figure as question lc6 in the auxiliary labs-checkpoint exam."])


def demo_conic() -> str:
    c = BrailleCanvas(64, 16, (-5.5, 5.5, -3.6, 3.6))
    c.axes()
    c.contour(lambda x, y: x * x / 16.0 + y * y / 9.0 - 1.0)
    c.polyline([(-5, -2.5), (5, 2.5)])
    c.fill_region(lambda x, y: x * x / 16.0 + y * y / 9.0 <= 1.0 and (x * x + y * y) % 1.7 < 0.35, step=2)
    c.axes()
    return frame("Ellipse x²/16 + y²/9 = 1 and line y = x/2", c,
                 "x ∈ [−5.5, 5.5]", "y ∈ [−3.6, 3.6]",
                 ["  Contour = marching squares; shading = sampled predicate."])


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", default=str(Path(__file__).resolve().parents[1] / "prototypes" / "samples"))
    ap.add_argument("--preview", action="store_true", help="print the geometry sample to stdout")
    args = ap.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    demos = {
        "function_damped_sine.txt": demo_function(),
        "complex_roots.txt": demo_complex_roots(),
        "geometry_triangle_circle.txt": demo_geometry(),
        "conic_ellipse.txt": demo_conic(),
    }
    for name, text in demos.items():
        (out / name).write_text(text, encoding="utf-8")
    print(f"wrote {len(demos)} samples to {out}")
    if args.preview:
        print()
        print(demos["geometry_triangle_circle.txt"])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
