#!/usr/bin/env python3
"""Extract numeric-answer candidates from the public MATH benchmark.

The MATH dataset (Hendrycks et al., 2021; MIT license) is distributed through
Hugging Face as `qwedsacf/competition_math`.  This tool uses the public
datasets-server rows API (no giant parquet download, no third-party packages)
to sample problems, keep those whose final `\\boxed{...}` answer is an integer
or simple fraction, and emit a compact JSON list ready for curation.

Example:
  python3 aux/tools/import_math_dataset.py --out /tmp/math_numeric.json
  python3 aux/tools/import_math_dataset.py --level 4 --level 5 --topic "Number Theory" --limit 30

The `math-level5-challenge` exam in `aux/extensions/content/exams_extra.json`
was curated from rows 3077, 5052, 5059, 5062, 9002, 9063, 12013 and 12092 of
the same dataset.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

API = "https://datasets-server.huggingface.co/rows"
DATASET = "qwedsacf/competition_math"
TOTAL_ROWS = 12500


def fetch_rows(offset: int, length: int, timeout: float) -> list[dict]:
    query = urllib.parse.urlencode({
        "dataset": DATASET, "config": "default", "split": "train",
        "offset": offset, "length": length,
    })
    req = urllib.request.Request(f"{API}?{query}", headers={"User-Agent": "lattice-aux-research/1.0"})
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        payload = json.loads(resp.read().decode("utf-8"))
    return payload.get("rows", [])


def parse_boxed_answer(solution: str) -> str | None:
    matches = re.findall(r"\\boxed\{([^{}]*)\}", solution)
    if not matches:
        return None
    return matches[-1].strip()


def numeric_answer(answer: str) -> tuple[str, float] | None:
    """Return (kind, value) for integers, decimals and simple fractions."""
    if re.fullmatch(r"-?\d+", answer):
        return "integer", float(int(answer))
    if re.fullmatch(r"-?\d+\.\d+", answer):
        return "decimal", float(answer)
    m = re.fullmatch(r"(-?\d+)\s*/\s*(\d+)", answer)
    if m and int(m.group(2)) != 0:
        return "fraction", int(m.group(1)) / int(m.group(2))
    m = re.fullmatch(r"\\frac\{(-?\d+)\}\{(\d+)\}", answer)
    if m and int(m.group(2)) != 0:
        return "fraction", int(m.group(1)) / int(m.group(2))
    return None


def level_number(level: str) -> int | None:
    m = re.search(r"(\d+)", level)
    return int(m.group(1)) if m else None


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--offset", type=int, default=0, help="starting row (used with --length)")
    ap.add_argument("--length", type=int, default=0, help="fetch one contiguous chunk of this size; 0 = spread sample")
    ap.add_argument("--chunks", type=int, default=13, help="number of 100-row chunks for spread sample")
    ap.add_argument("--level", type=int, action="append", default=[], help="keep only this level (repeatable, e.g. --level 4)")
    ap.add_argument("--topic", action="append", default=[], help="keep only this type/subject (repeatable, e.g. --topic 'Number Theory')")
    ap.add_argument("--limit", type=int, default=100, help="maximum number of candidates to emit")
    ap.add_argument("--max-problem-len", type=int, default=520)
    ap.add_argument("--max-solution-len", type=int, default=1100)
    ap.add_argument("--skip-asy", action="store_true", default=True, help="skip problems with Asymptote diagrams (default)")
    ap.add_argument("--timeout", type=float, default=40.0)
    ap.add_argument("--out", default="-", help="output JSON path, or - for stdout")
    args = ap.parse_args()

    if args.length > 0:
        chunks = [(args.offset, min(args.length, 100))]
    else:
        step = max(TOTAL_ROWS // max(args.chunks, 1), 1)
        chunks = [(offset, 100) for offset in range(0, TOTAL_ROWS, step)]
    topics = {t.lower() for t in args.topic}
    levels = set(args.level)

    raw_rows: list[dict] = []
    for offset, length in chunks:
        if length <= 0:
            continue
        try:
            raw_rows.extend(fetch_rows(offset, length, args.timeout))
        except (urllib.error.URLError, TimeoutError, json.JSONDecodeError) as exc:
            print(f"warning: offset {offset}: {exc}", file=sys.stderr)
        time.sleep(0.05)

    candidates = []
    for entry in raw_rows:
        row = entry.get("row", {})
        problem = row.get("problem", "")
        solution = row.get("solution", "")
        if args.skip_asy and "[asy]" in problem:
            continue
        if len(problem) > args.max_problem_len or len(solution) > args.max_solution_len:
            continue
        if levels and level_number(row.get("level", "")) not in levels:
            continue
        if topics and row.get("type", "").lower() not in topics:
            continue
        answer = parse_boxed_answer(solution)
        if answer is None:
            continue
        parsed = numeric_answer(answer)
        if parsed is None:
            continue
        candidates.append({
            "row_idx": entry.get("row_idx"),
            "level": row.get("level"),
            "type": row.get("type"),
            "answer": answer,
            "answer_kind": parsed[0],
            "answer_value": parsed[1],
            "problem": problem,
            "solution": solution,
        })
        if len(candidates) >= args.limit:
            break

    text = json.dumps(candidates, ensure_ascii=False, indent=2) + "\n"
    if args.out == "-":
        sys.stdout.write(text)
    else:
        out = Path(args.out)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(text, encoding="utf-8")
        print(f"wrote {len(candidates)} candidates from {len(raw_rows)} rows to {out}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
