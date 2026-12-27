#!/usr/bin/env python3
"""Tiny zero-dependency dev server for Polymath.

Usage:
    python3 serve.py [port]      # default 4174

Serves this directory over HTTP with caching disabled so edits to ES modules
show up immediately. Any static host works too (the app is plain HTML/CSS/ESM).
"""
from __future__ import annotations

import functools
import http.server
import os
import sys


class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self) -> None:  # noqa: D401
        self.send_header("Cache-Control", "no-store, max-age=0")
        self.send_header("X-Content-Type-Options", "nosniff")
        super().end_headers()

    def log_message(self, fmt: str, *args) -> None:
        if os.environ.get("POLYMATH_QUIET"):
            return
        super().log_message(fmt, *args)


def main() -> None:
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 4174
    root = os.path.dirname(os.path.abspath(__file__))
    handler = functools.partial(Handler, directory=root)
    class Server(http.server.ThreadingHTTPServer):
        allow_reuse_address = True
    with Server(("127.0.0.1", port), handler) as httpd:
        print(f"Polymath running at http://127.0.0.1:{port}/  (Ctrl+C to stop)")
        try:
            httpd.serve_forever()
        except KeyboardInterrupt:
            print("\nStopped.")


if __name__ == "__main__":
    main()
