#!/usr/bin/env bash
# Compatibility wrapper: the single build path is `cargo xtask build`.
set -euo pipefail
cd "$(dirname "$0")/.."
exec cargo xtask build "$@"
