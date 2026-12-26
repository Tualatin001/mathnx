#!/usr/bin/env python3
"""Convenience launcher: starts the Rust Lattice server (API + static host).

Usage: python3 serve.py [port]        (default 4173)

If the release binary has not been built yet this falls back to
`cargo run --release --offline`, so the first launch may compile for ~20s.
"""
import os
import shutil
import subprocess
import sys


def main():
    root = os.path.dirname(os.path.abspath(__file__))
    port = sys.argv[1] if len(sys.argv) > 1 else "4173"
    server_dir = os.path.join(root, "server")
    release_bin = os.path.join(server_dir, "target", "release", "lattice-server")
    debug_bin = os.path.join(server_dir, "target", "debug", "lattice-server")

    env = os.environ.copy()
    env.setdefault("LATTICE_STATIC", root)

    if os.path.isfile(release_bin) and os.access(release_bin, os.X_OK):
        os.execve(release_bin, [release_bin, port], env)

    if os.path.isfile(debug_bin) and os.access(debug_bin, os.X_OK):
        os.execve(debug_bin, [debug_bin, port], env)

    cargo = shutil.which("cargo")
    if not cargo:
        sys.stderr.write("Lattice needs Rust (cargo) to run its API. Install Rust or run the prebuilt binary in server/target/release/.\n")
        sys.exit(1)
    manifest = os.path.join(server_dir, "Cargo.toml")
    cmd = [cargo, "run", "--release", "--offline", "--manifest-path", manifest, "--", port]
    os.execvpe(cargo, cmd, env)


if __name__ == "__main__":
    main()
