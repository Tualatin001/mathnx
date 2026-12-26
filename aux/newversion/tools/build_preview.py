#!/usr/bin/env python3
"""Build a standalone, offline `preview.html` for the MathNX animations gallery.

The module files stay the canonical source for the app; this script inlines
them into one self-contained HTML so the gallery opens with a double-click
(no server, no file:// CORS issue with ES modules).

Usage:
  python3 aux/newversion/tools/build_preview.py
"""
from __future__ import annotations

import re
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
ANIM = HERE / "animations"


def strip_module(code: str) -> str:
    # Drop import statements (single or multi-line).
    code = re.sub(r"^\s*import\s+[\s\S]*?from\s+['\"][^'\"]+['\"];?\s*$", "", code, flags=re.M)
    # Remove `export` keywords on declarations.
    code = re.sub(r"^\s*export\s+(?=(const|let|var|function|class|async)\b)", "", code, flags=re.M)
    code = re.sub(r"^\s*export\s*\{[^}]*\};?\s*$", "", code, flags=re.M)
    code = re.sub(r"^\s*export\s+default\s+[^;]+;\s*$", "", code, flags=re.M)
    return code


def main() -> int:
    css = (ANIM / "animations.css").read_text(encoding="utf-8")
    core = strip_module((ANIM / "core.js").read_text(encoding="utf-8"))
    calculus = strip_module((ANIM / "calculus.js").read_text(encoding="utf-8"))
    extra = strip_module((ANIM / "extra.js").read_text(encoding="utf-8"))
    index = strip_module((ANIM / "index.js").read_text(encoding="utf-8"))

    html = (ANIM / "index.html").read_text(encoding="utf-8")
    # Inline CSS link
    html = html.replace('<link rel="stylesheet" href="./animations.css">', f"<style>\n{css}\n</style>")
    # Inline module script
    bootstrap = """
    const gallery = document.getElementById('gallery');
    const cleanups = [];
    for (const anim of ANIMATION_LIST) {
      const card = document.createElement('div');
      card.dataset.animationCard = anim.id;
      gallery.appendChild(card);
      cleanups.push(mountAnimation(anim.id, card));
    }
    if (new URLSearchParams(location.search).get('theme') === 'midnight') {
      document.documentElement.dataset.theme = 'midnight';
      document.body.classList.add('nx-midnight');
    }
    document.getElementById('theme-toggle').addEventListener('click', () => {
      const dark = document.documentElement.dataset.theme === 'midnight';
      if (dark) delete document.documentElement.dataset.theme;
      else document.documentElement.dataset.theme = 'midnight';
    });
    window.addEventListener('beforeunload', () => cleanups.forEach((fn) => fn()));
"""
    inline = "\n".join([core, calculus, extra, index, bootstrap])
    pattern = re.compile(r"<script type=\"module\">[\s\S]*?</script>")
    html = pattern.sub(lambda _: f"<script type=\"module\">\n{inline}\n</script>", html, count=1)
    out = HERE / "animations" / "preview.html"
    out.write_text(html, encoding="utf-8")
    print(f"wrote {out} ({out.stat().st_size:,} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
