#!/usr/bin/env python3
"""Merge Lattice's core exercise banks with the auxiliary extensions.

Files produced in ``out/`` (all three are required by Lattice's DataSet):
  exams.json     core data/exams.json + extensions/content/exams_extra.json
  labs.json      core data/labs.json  + extensions/content/labs_extra.json
  playbooks.json copied from core data/playbooks.json

The merge is additive and refuses to overwrite duplicate ids, so it is safe to
re-run whenever the core banks change.  Pass ``--validate`` (or ``--bin PATH``)
to run Lattice's own ``data validate`` and ``selftest`` against the result.

Usage:
  python3 aux/extensions/build_data.py
  python3 aux/extensions/build_data.py --validate
  python3 aux/extensions/build_data.py --bin ./target/release/lattice --validate
"""
from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CORE = ROOT / "tools" / "lattice-tui" / "data"
if not CORE.is_dir():
    CORE = ROOT / "data"
CONTENT = HERE / "content"


def load(path: Path):
    with path.open(encoding="utf-8") as fh:
        return json.load(fh)


def dump(path: Path, data) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8") as fh:
        json.dump(data, fh, ensure_ascii=False, indent=2)
        fh.write("\n")


def find_binary(explicit: str | None) -> Path | None:
    if explicit:
        p = Path(explicit).expanduser().resolve()
        return p if p.is_file() else None
    for rel in ("target/release/lattice", "target/debug/lattice"):
        p = ROOT / rel
        if p.is_file():
            return p
    found = shutil.which("lattice")
    return Path(found) if found else None


def merge_bank(core_path: Path, extra_path: Path, key: str, id_field: str) -> dict:
    core = load(core_path)
    extra = load(extra_path)
    items = list(core.get(key, []))
    seen = {item[id_field] for item in items}
    for item in extra.get(key, []):
        if item[id_field] in seen:
            raise SystemExit(f"duplicate {key} id '{item[id_field]}' in {extra_path}")
        seen.add(item[id_field])
        items.append(item)
    merged = dict(core)
    merged[key] = items
    return merged


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", default=str(HERE / "out"), help="output data directory (default: aux/extensions/out)")
    ap.add_argument("--validate", action="store_true", help="run the lattice binary against the output")
    ap.add_argument("--bin", default=None, help="lattice binary for --validate")
    ap.add_argument("--seeds", type=int, default=3, help="seed count for selftest validation")
    args = ap.parse_args()

    out = Path(args.out).resolve()
    out.mkdir(parents=True, exist_ok=True)

    exams = merge_bank(CORE / "exams.json", CONTENT / "exams_extra.json", "exams", "id")
    labs = merge_bank(CORE / "labs.json", CONTENT / "labs_extra.json", "labs", "id")
    dump(out / "exams.json", exams)
    dump(out / "labs.json", labs)
    shutil.copyfile(CORE / "playbooks.json", out / "playbooks.json")

    n_exams = len(exams["exams"])
    n_questions = sum(len(e["questions"]) for e in exams["exams"])
    n_labs = len(labs["labs"])
    n_tasks = sum(len(c["tasks"]) for lab in labs["labs"] for c in lab["categories"])
    print(f"wrote {out}: {n_exams} papers / {n_questions} questions, {n_labs} labs / {n_tasks} drills, playbooks copied")

    if args.validate:
        binary = find_binary(args.bin)
        if binary is None:
            print("warning: no lattice binary found; skipping validation (build with `cargo build --offline`)", file=sys.stderr)
            return 0
        print(f"validating with {binary}")
        env_state = out / ".aux-selftest-state.json"
        for cmd in (
            [str(binary), "--data", str(out), "data", "validate"],
            [str(binary), "--data", str(out), "--state", str(env_state), "selftest", "--seeds", str(args.seeds)],
        ):
            res = subprocess.run(cmd)
            if res.returncode != 0:
                print(f"validation failed: {' '.join(cmd)}", file=sys.stderr)
                return res.returncode
        env_state.unlink(missing_ok=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
