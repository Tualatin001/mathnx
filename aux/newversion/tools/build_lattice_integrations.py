#!/usr/bin/env python3
"""Generate integration-ready modules for the main Lattice app's quiz schema.

Inputs (canonical in aux/newversion/):
  problems/interesting_problems.json
  course/extra_lessons.json

Outputs:
  integrations/curated_bank.js  — 32 curated interesting problems as generator
                                  objects compatible with js/quiz/core.js
                                  (numericQuestion / choiceQuestion).
  integrations/lab_lessons.js  — concise lab lesson cards keyed by lab id in the
                                  same lesson shape as js/quiz/calculus.js units.

Run:
  python3 aux/newversion/tools/build_lattice_integrations.py
"""
from __future__ import annotations

import json
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
PROBLEMS = HERE / "problems" / "interesting_problems.json"
EXTRA = HERE / "course" / "extra_lessons.json"
OUT = HERE / "integrations"

TOPIC_MAP = {
    "Calculus": "calculus",
    "Differential equations": "calculus",
    "Number theory": "numbertheory",
    "Combinatorics": "patterns",
    "Probability": "patterns",
    "Geometry": "geometry",
    "Complex numbers": "complex",
    "Quaternions": "quaternion",
    "Linear algebra": "patterns",
    "Trigonometry": "trig",
    "Graphs": "graphs",
}


def js_str(value: str) -> str:
    return json.dumps(value, ensure_ascii=False)


def build_curated_bank() -> None:
    data = json.loads(PROBLEMS.read_text(encoding="utf-8"))
    problems = data["problems"]
    lines = [
        "/* Auto-generated curated “interesting problems” bank in Lattice's quiz schema.",
        " * Source: aux/newversion/problems/interesting_problems.json (32 original problems).",
        " * Drop this file in js/quiz/curated.js (adjust the core import) and append the",
        " * defs to BANKS or pick from getCuratedPool() in daily mix / Auto Quiz.",
        " */",
        "import { numericQuestion, choiceQuestion } from '../../../js/quiz/core.js';",
        "",
        "function curatedMeta(p) {",
        "  return { curated: true, problemId: p.id, minutes: p.minutes, animation: p.animation || null, tags: p.tags || [] };",
        "}",
        "",
        "export const CURATED_BANK_DEFS = [",
    ]
    for p in problems:
        topic = TOPIC_MAP.get(p["topic"], "patterns")
        diff = {"Warm": 1, "Core": 2, "Challenge": 3, "Olympiad": 3}.get(p["difficulty"], 2)
        hints = ", ".join(js_str(h) for h in p["hints"])
        lines.append("  {")
        lines.append(f"    id: {js_str('curated-' + p['id'])}, topic: {js_str(topic)}, unit: null, subtopic: {js_str(p['id'])}, curated: true,")
        lines.append("    gen(rng, level) {")
        lines.append(f"      const difficulty = {diff};")
        lines.append(f"      const title = {js_str(p['title'])};")
        lines.append(f"      const prompt = {js_str(p['prompt'])};")
        lines.append(f"      const solution = {js_str(p['solution'])};")
        lines.append(f"      const insight = {js_str(p['insight'])};")
        lines.append(f"      const hints = [{hints}];")
        if p["type"] == "choice":
            opts = []
            for i, opt in enumerate(p["options"]):
                reason = (p.get("optionFeedback") or [""] * len(p["options"]))[i] if p.get("optionFeedback") else ""
                if i == p["answer"]:
                    reason = p["insight"]
                opts.append(f"{{ text: {js_str(opt)}, correct: {'true' if i == p['answer'] else 'false'}, reason: {js_str(reason)} }}")
            lines.append(f"      return choiceQuestion({{ topic: {js_str(topic)}, unit: null, subtopic: {js_str(p['id'])}, title, prompt, difficulty, "
                         f"options: [{', '.join(opts)}], hints, solution, explain: insight, meta: curatedMeta({{ id: {js_str(p['id'])}, minutes: {p['minutes']}, animation: {js_str(p.get('animation') or '')}, tags: {json.dumps(p.get('tags', []), ensure_ascii=False)} }}) }});")
        else:
            mistakes = []
            for m in p.get("mistakes", []):
                mistakes.append(
                    f"{{ value: {repr(float(m['value']))}, tag: {js_str(m['label'])}, reason: {js_str(m['feedback'])}, hint: {js_str(m.get('hint', ''))} }}"
                )
            tol = p.get("tolerance", 1e-5)
            lines.append(
                f"      return numericQuestion({{ topic: {js_str(topic)}, unit: null, subtopic: {js_str(p['id'])}, title, prompt, "
                f"answer: {repr(float(p['answer']))}, answerDisplay: {js_str(p['display'])}, tolerance: {tol}, difficulty, hints, "
                f"solution, explain: insight, mistakes: [{', '.join(mistakes)}], "
                f"meta: curatedMeta({{ id: {js_str(p['id'])}, minutes: {p['minutes']}, animation: {js_str(p.get('animation') or '')}, tags: {json.dumps(p.get('tags', []), ensure_ascii=False)} }}) }});"
            )
        lines.append("    },")
        lines.append("  },")
    lines += [
        "];",
        "",
        "export const CURATED_BY_TOPIC = CURATED_BANK_DEFS.reduce((acc, def) => {",
        "  (acc[def.topic] ||= []).push(def);",
        "  return acc;",
        "}, {});",
        "",
        "export function getCuratedPool(topic = null) {",
        "  return topic && topic !== 'mixed' ? (CURATED_BY_TOPIC[topic] || []) : CURATED_BANK_DEFS;",
        "}",
        "",
        "export default CURATED_BANK_DEFS;",
        "",
    ]
    (OUT / "curated_bank.js").write_text("\n".join(lines), encoding="utf-8")


def build_lab_lessons() -> None:
    extra = json.loads(EXTRA.read_text(encoding="utf-8"))
    by_id = {l["id"]: l for l in extra["lessons"]}

    def from_lesson(lesson_id: str, title: str, formulas: list[str], animation: str | None) -> dict:
        l = by_id[lesson_id]
        ex = l["examples"][0]
        return {
            "labId": lesson_id,
            "title": title,
            "intro": l["hook"],
            "bigIdeas": l["objectives"][:4],
            "formulas": formulas,
            "example": {
                "title": ex["title"],
                "steps": [ex["problem"], *ex["steps"], f"Answer: {ex['answer']}"],
            },
            "pitfalls": [f"{m['mistake']} — {m['fix']}" for m in l["commonMistakes"]],
            "animation": animation,
            "lessonId": lesson_id,
        }

    trig = {
        "labId": "trig", "title": "Trigonometry: the unit circle is a wave machine",
        "intro": "Where do sin, cos and tan actually live? Spin a point around a unit circle and its height and width trace the wave graphs — identities become statements about one rotating point.",
        "bigIdeas": [
            "Coordinates on the unit circle are (cos θ, sin θ); the Pythagorean identity is just x²+y²=1.",
            "Tan is the slope sin θ / cos θ; signs follow the ASTC quadrant pattern.",
            "Periodic waves y = A sin(B(x−C)) + D are scaled, shifted and translated copies of the unit-circle motion.",
        ],
        "formulas": [
            "$\\sin^2\\theta + \\cos^2\\theta = 1$",
            "$\\sin(\\alpha\\pm\\beta) = \\sin\\alpha\\cos\\beta \\pm \\cos\\alpha\\sin\\beta$",
            "$\\cos 2\\theta = 1 - 2\\sin^2\\theta = 2\\cos^2\\theta - 1$",
            "Small-angle limit: $\\lim_{\\theta\\to0} \\frac{\\sin\\theta}{\\theta}=1$ (radians)",
        ],
        "example": {
            "title": "Solve sin(2θ) = 1/2 on [0°, 360°)",
            "steps": [
                "Let u = 2θ. sin u = 1/2 has u = 30° or 150° plus multiples of 360°.",
                "Since θ ∈ [0°, 360°), u ∈ [0°, 720°): u = 30°, 150°, 390°, 510°.",
                "Divide by 2: θ = 15°, 75°, 195°, 255° — four solutions.",
            ],
        },
        "pitfalls": [
            "Forgetting the period when solving trig equations — double-angle equations need all solutions for 2θ before dividing.",
            "Using degrees inside the sin θ / θ limit; calculus trig formulas assume radians.",
            "Losing a sign when taking a square root (e.g. sin²θ = 1/4 gives sin θ = ±1/2).",
        ],
        "animation": None,
        "lessonId": "lab-trig",
    }
    lessons = {
        "trig": trig,
        "complex": from_lesson("complex-euler", "Complex numbers: Euler's formula & waves from rotation",
                              ["$e^{i\\theta}=\\cos\\theta+i\\sin\\theta$",
                               "$(re^{i\\theta})^n=r^n e^{in\\theta}$ (De Moivre)",
                               "$|zw|=|z||w|$, $\\arg(zw)=\\arg z+\\arg w$",
                               "$z^n=1$ has $n$ roots $e^{2\\pi ik/n}$ on the unit circle"], "phasor-euler"),
        "quaternion": from_lesson("quaternion-rotation", "Quaternions: four numbers for one 3D rotation",
                                  ["$i^2=j^2=k^2=ijk=-1$, $ij=k$, $ji=-k$",
                                   "$q=\\cos(\\theta/2)+u\\sin(\\theta/2)$ rotates by θ about unit axis u",
                                   "$qvq^*$ rotates pure vector v; $|q|^2=a^2+b^2+c^2+d^2$",
                                   "$q$ and $-q$ give the same rotation ($S^3$ double-covers $SO(3)$)"], None),
        "geometry": from_lesson("geometry-pythagoras", "Geometry: proofs, centres and the 3–4–5 triangle",
                                ["Rearrangement proof: $a^2+b^2=c^2$",
                                 "Law of cosines $c^2=a^2+b^2-2ab\\cos C$; law of sines $\\frac{a}{\\sin A}=2R$",
                                 "Heron: $\\Delta=\\sqrt{s(s-a)(s-b)(s-c)}$",
                                 "$R=\\frac{abc}{4\\Delta}$ and $r=\\frac{\\Delta}{s}$"], "pythagoras-pieces"),
        "graphs": from_lesson("graphs-euler", "Planar graphs: why V − E + F = 2",
                              ["Connected planar: $V-E+F=2$ (outer face included)",
                               "With C components: $V-E+F=1+C$",
                               "Simple planar: $E\\le 3V-6$; bipartite planar: $E\\le 2V-4$",
                               "Platonic duals swap $V$ and $F$ while keeping $E$"], "euler-characteristic"),
        "numbertheory": from_lesson("nt-modular", "Modular arithmetic: clocks, cycles and inverses",
                                    ["$a\\equiv b\\pmod m$ means $m\\mid(a-b)$",
                                     "Fermat: $a^{p-1}\\equiv1\\pmod p$ for prime $p\\nmid a$",
                                     "Euler: $a^{\\varphi(m)}\\equiv1\\pmod m$ when $\\gcd(a,m)=1$",
                                     "$ax\\equiv b\\pmod m$ solvable iff $\\gcd(a,m)\\mid b$"], "modular-clock"),
    }
    lines = [
        "/* Auto-generated lab lesson cards adapted from aux/newversion/course/extra_lessons.js.",
        " * Shape matches the lesson object in js/quiz/calculus.js (intro, bigIdeas,",
        " * formulas, example, pitfalls) so the course lesson renderer can be reused.",
        " */",
        "export const LAB_LESSONS = " + json.dumps(lessons, ensure_ascii=False, indent=2) + ";",
        "",
        "export const LAB_ANIMATIONS = {",
        "  complex: 'phasor-euler',",
        "  geometry: 'pythagoras-pieces',",
        "  graphs: 'euler-characteristic',",
        "  numbertheory: 'modular-clock',",
        "};",
        "",
        "export default LAB_LESSONS;",
        "",
    ]
    # Also an extra transform/eigen card (not a lab lesson, useful for Transform Lab)
    (OUT / "lab_lessons.js").write_text("\n".join(lines), encoding="utf-8")


def build_calc_lessons() -> None:
    """Adapt the 12 deep-dive calculus lessons to the main app's CALC_UNITS lesson shape."""
    calc = json.loads((HERE / "course" / "calculus_course.json").read_text(encoding="utf-8"))
    by_id = {l["id"]: l for l in calc["lessons"]}
    mapping = {
        "limits": ["calc-limits"],
        "derivatives": ["calc-derivatives", "calc-rules"],
        "applications": ["calc-applications", "calc-curve-analysis"],
        "integrals": ["calc-integrals", "calc-ftc"],
        "techniques": ["calc-techniques", "calc-integration-apps"],
        "series": ["calc-series"],
        "odes": ["calc-diffeq"],
    }
    out = {}
    for unit_id, lesson_ids in mapping.items():
        les = [by_id[i] for i in lesson_ids if i in by_id]
        if not les:
            continue
        primary = les[0]
        big = []
        for l in les:
            for o in l["objectives"]:
                if o not in big:
                    big.append(o)
        formulas = []
        for l in les:
            for sec in l["sections"]:
                if sec.get("kind") == "formula":
                    for b in sec.get("bullets", []):
                        if b not in formulas:
                            formulas.append(b)
        manual_formulas = {
            "limits": [
                "$\\lim_{x\\to a}\\frac{f(x)}{g(x)}=\\frac{L}{M}$ when $M\\ne0$",
                "$\\lim_{x\\to0}\\frac{\\sin x}{x}=1$ (radians)",
                "$\\lim_{x\\to\\infty}(1+\\frac1x)^x=e$",
                "$f$ continuous at $a$ $\\iff$ $\\lim_{x\\to a}f(x)=f(a)$",
            ],
            "techniques": [
                "$\\int f(g(x))g'(x)\\,dx=\\int f(u)\\,du$ with $u=g(x)$",
                "$\\int_a^b f(g(x))g'(x)\\,dx=\\int_{g(a)}^{g(b)} f(u)\\,du$",
                "$\\int u\\,dv=uv-\\int v\\,du$",
                "$\\int_0^1\\ln x\\,dx=-1$ (improper, convergent)",
                "$\\int_1^\\infty x^{-p}dx$ converges iff $p>1$",
            ],
            "odes": [
                "$y'=ky \\implies y(t)=y(0)e^{kt}$",
                "$T'=-k(T-T_{\\text{room}})$: shifted exponential decay",
                "Logistic: $y'=ry(1-y/K)$ has stable equilibrium $y=K$",
                "Separable: $\\frac{dy}{h(y)}=g(t)\\,dt$",
                "Euler step: $y_{n+1}=y_n+h\\,F(t_n,y_n)$",
            ],
        }
        if unit_id in manual_formulas:
            formulas = manual_formulas[unit_id]
        ex = primary["examples"][0]
        pitfalls = []
        for l in les:
            for m in l["commonMistakes"]:
                item = f"{m['mistake']} — {m['fix']}"
                if len(pitfalls) < 6:
                    pitfalls.append(item)
        out[unit_id] = {
            "title": primary["title"],
            "intro": primary["hook"],
            "bigIdeas": big[:5],
            "formulas": formulas[:10],
            "example": {"title": ex["title"], "steps": [ex["problem"], *ex["steps"], f"Answer: {ex['answer']}"]},
            "pitfalls": pitfalls,
            "animations": [l["animation"]["id"] for l in les if l.get("animation")],
            "deepDiveLessons": lesson_ids,
        }
    lines = [
        "/* Auto-generated deep-dive lesson objects matching js/quiz/calculus.js unit.lesson shape.",
        " * Merge into CALC_UNITS[].lesson or render alongside the existing tight lessons.",
        " * Source: aux/newversion/course/calculus_course.json (12 worked-example lessons).",
        " */",
        "export const CALC_UNIT_LESSON_ENHANCEMENTS = " + json.dumps(out, ensure_ascii=False, indent=2) + ";",
        "",
        "export default CALC_UNIT_LESSON_ENHANCEMENTS;",
        "",
    ]
    (OUT / "calc_lessons.js").write_text("\n".join(lines), encoding="utf-8")


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    build_curated_bank()
    build_lab_lessons()
    build_calc_lessons()
    print("wrote", OUT / "curated_bank.js")
    print("wrote", OUT / "lab_lessons.js")
    print("wrote", OUT / "calc_lessons.js")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
