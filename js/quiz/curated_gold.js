/**
 * Additional curated “gold” problems from the aux/polish research pass
 * (shadow related-rates, open-box optimisation, washer volume, polar area).
 * Original variants cross-checked against CLP-1, Active Calculus and MIT OCW
 * topic outlines; no verbatim text copied (see aux/polish/web_gold_problems.json).
 */
import { numericQuestion, approx } from './core.js';

const RAW_DEFS = [
  {
    "id": "curated-shadow-tip",
    "topic": "calculus",
    "unit": null,
    "subtopic": "shadow-tip",
    "curated": true,
    "data": {
      "topic": "calculus",
      "unit": null,
      "subtopic": "shadow-tip",
      "title": "The lengthening shadow",
      "prompt": "A $6$ m lamppost stands beside a straight path. A $2$ m tall person walks directly away from the lamppost at $1.5$ m/s. How fast is the tip of the person's shadow moving away from the lamppost? Give the speed in m/s.",
      "answer": 2.25,
      "answerDisplay": "9/4 m/s = 2.25 m/s",
      "tolerance": 0.0001,
      "difficulty": 2,
      "hints": [
        "Let $x$ be the person's distance from the post and $s$ the length of their shadow. Similar triangles relate $6$, $2$, $x+s$ and $s$.",
        "$\\frac{2}{s}=\\frac{6}{x+s}$, so $2(x+s)=6s$ and therefore $s=x/2$.",
        "The shadow tip is at distance $t=x+s=\\frac32x$ from the post. Differentiate in time."
      ],
      "solution": "Let $x$ be the walker's distance from the lamppost and $s$ the length of the shadow beyond the walker. The small and large right triangles are similar, so $\\frac{2}{s}=\\frac{6}{x+s}$. Cross-multiplying gives $2x+2s=6s$, hence $s=\\frac{x}{2}$. Let $T=x+s=\\frac32x$ be the shadow tip's distance from the post. Differentiating with respect to time: $\\frac{dT}{dt}=\\frac32\\frac{dx}{dt}=\\frac32\\cdot1.5=2.25$ m/s.",
      "explain": "The shadow tip moves faster than the walker because it must also keep pace with the lengthening shadow.",
      "mistakes": [
        {
          "value": 0.75,
          "tag": "Gave the shadow's lengthening rate",
          "reason": "You found ds/dt = 0.75 m/s, the rate at which the shadow itself gets longer. The tip's distance from the post is x + s = 1.5x, so its speed is 1.5·1.5 = 2.25 m/s.",
          "hint": "Differentiate the position of the tip, not just the shadow length."
        },
        {
          "value": 1.5,
          "tag": "Copied the walker's speed",
          "reason": "The tip also moves as the shadow lengthens, so it must move faster than 1.5 m/s.",
          "hint": "The tip is at distance 3x/2 from the post."
        },
        {
          "value": 3.0,
          "tag": "Doubled instead of 3/2",
          "reason": "Similar triangles give s = x/2, so the tip distance is 3x/2, not 2x.",
          "hint": "Solve 2/(s) = 6/(x+s) again."
        }
      ],
      "meta": {
        "curated": true,
        "problemId": "shadow-tip",
        "minutes": 4,
        "animation": null,
        "tags": [
          "calculus",
          "related-rates",
          "geometry"
        ]
      }
    }
  },
  {
    "id": "curated-open-box",
    "topic": "calculus",
    "unit": null,
    "subtopic": "open-box",
    "curated": true,
    "data": {
      "topic": "calculus",
      "unit": null,
      "subtopic": "open-box",
      "title": "The open box from a square sheet",
      "prompt": "A $12\\text{ cm} \\times 12\\text{ cm}$ square sheet of cardboard has an $x\\text{ cm}$ square cut from each corner, and the sides are folded up to make an open box. What is the maximum possible volume of the box in cm³?",
      "answer": 128.0,
      "answerDisplay": "128 cm³",
      "tolerance": 0.0001,
      "difficulty": 2,
      "hints": [
        "After cutting the corners, the base is a $(12-2x)$ by $(12-2x)$ square and the height is $x$.",
        "Write $V(x)=x(12-2x)^2$ with $0<x<6$.",
        "Maximize: $V'(x)=(12-2x)(12-6x)=0$ gives $x=2$ (x=6 gives zero volume)."
      ],
      "solution": "The base of the box is $(12-2x)$ on each side and the height is $x$, so $V(x)=x(12-2x)^2$ with $0<x<6$. Differentiate: $V'(x)=(12-2x)^2 + x\\cdot2(12-2x)(-2)=(12-2x)(12-6x)$. The critical points are $x=2$ and $x=6$; $x=6$ gives volume 0, while $V''(2)<0$ confirms a maximum at $x=2$. Thus $V_{\\max}=2(12-4)^2=2\\cdot64=128$ cm³.",
      "explain": "The optimal cut is one-sixth of the sheet side, leaving the base side equal to two-thirds of the sheet (8 cm) and height 2 cm.",
      "mistakes": [
        {
          "value": 108.0,
          "tag": "Cut 3 cm squares",
          "reason": "Cutting 3 cm gives V = 3·6² = 108 cm³, but that is not the maximum. Solve V′(x) = (12−2x)(12−6x)=0 to get x=2.",
          "hint": "Set the derivative to zero; the valid root is x=2."
        },
        {
          "value": 100.0,
          "tag": "Cut 1 cm squares",
          "reason": "Cutting 1 cm gives V = 1·10² = 100 cm³, which is smaller than the maximum. Solve V′(x) = (12−2x)(12−6x)=0 for the best cut x=2.",
          "hint": "Set V′(x)=0; the valid root is x=2."
        },
        {
          "value": 1728.0,
          "tag": "Used the flat sheet area/volume",
          "reason": "1728 = 12³ is the cube of the sheet side, which ignores the cut corners and open top. Use V=x(12−2x)².",
          "hint": "Set up V(x) first."
        }
      ],
      "meta": {
        "curated": true,
        "problemId": "open-box",
        "minutes": 4,
        "animation": null,
        "tags": [
          "calculus",
          "optimization",
          "geometry"
        ]
      }
    }
  },
  {
    "id": "curated-washer-volume",
    "topic": "calculus",
    "unit": null,
    "subtopic": "washer-volume",
    "curated": true,
    "data": {
      "topic": "calculus",
      "unit": null,
      "subtopic": "washer-volume",
      "title": "The space between line and parabola, revolved",
      "prompt": "The bounded region between $y=x$ and $y=x^2$ is rotated about the x-axis. The resulting volume is $K\\pi$. Find $K$.",
      "answer": 0.13333333333333333,
      "answerDisplay": "2/15",
      "tolerance": 1e-05,
      "difficulty": 3,
      "hints": [
        "The curves meet at x=0 and x=1; on (0,1), the line y=x is farther from the axis than y=x².",
        "A vertical slice is a washer with outer radius R=x and inner radius r=x², so dV=π(R²−r²)dx.",
        "$V=\\pi\\int_0^1(x^2-x^4)\\,dx$. Integrate and read off K."
      ],
      "solution": "On $[0,1]$ the region lies between $y=x^2$ (lower) and $y=x$ (upper), and both lie above the x-axis. Revolving about the x-axis gives washers with outer radius $R=x$ and inner radius $r=x^2$, so $dV=\\pi(R^2-r^2)\\,dx=\\pi(x^2-x^4)\\,dx$. Therefore $V=\\pi\\int_0^1(x^2-x^4)\\,dx=\\pi\\left[\\frac{x^3}{3}-\\frac{x^5}{5}\\right]_0^1=\\pi\\left(\\frac13-\\frac15\\right)=\\frac{2\\pi}{15}$, so $K=\\frac{2}{15}$.",
      "explain": "For washers, subtract the squared inner radius from the squared outer radius before integrating.",
      "mistakes": [
        {
          "value": 0.16666666666666666,
          "tag": "Computed the planar area",
          "reason": "1/6 is the area between y=x and y=x². Revolving creates a volume; use π∫(R²−r²)dx, which gives 2π/15.",
          "hint": "Volume uses radii squared, not the gap between curves."
        },
        {
          "value": 0.3333333333333333,
          "tag": "Forgot the inner radius",
          "reason": "That is π∫₀¹x²dx = π/3, the solid under y=x alone. Subtract the hole made by the parabola: ∫x⁴ dx.",
          "hint": "Washer = outer disk minus inner disk."
        },
        {
          "value": 0.2,
          "tag": "Kept only the inner integral",
          "reason": "1/5 = ∫₀¹x⁴dx is the inner (parabola) contribution alone; subtract it from 1/3.",
          "hint": "1/3 − 1/5 = 2/15."
        }
      ],
      "meta": {
        "curated": true,
        "problemId": "washer-volume",
        "minutes": 5,
        "animation": null,
        "tags": [
          "calculus",
          "integrals",
          "volume"
        ]
      }
    }
  },
  {
    "id": "curated-polar-petal",
    "topic": "calculus",
    "unit": null,
    "subtopic": "polar-petal",
    "curated": true,
    "data": {
      "topic": "calculus",
      "unit": null,
      "subtopic": "polar-petal",
      "title": "Area of one rose petal",
      "prompt": "The polar curve $r=2\\cos(3\\theta)$ has three petals. The area of one petal is $K\\pi$. Find $K$.",
      "answer": 0.3333333333333333,
      "answerDisplay": "1/3",
      "tolerance": 1e-05,
      "difficulty": 3,
      "hints": [
        "A petal is traced while cos(3θ) ≥ 0; one choice is θ from -π/6 to π/6.",
        "Polar area is 1/2 ∫ r² dθ, so here 2∫ cos²(3θ) dθ over that interval.",
        "Use cos²(3θ) = (1+cos(6θ))/2; the cosine term integrates to zero over the symmetric interval."
      ],
      "solution": "One petal corresponds to $-\\frac{\\pi}{6}\\le\\theta\\le\\frac{\\pi}{6}$, where $r=2\\cos(3\\theta)\\ge0$. Its area is $\\frac12\\int_{-\\pi/6}^{\\pi/6} r^2\\,d\\theta=\\frac12\\int_{-\\pi/6}^{\\pi/6}4\\cos^2(3\\theta)\\,d\\theta=2\\int_{-\\pi/6}^{\\pi/6}\\frac{1+\\cos(6\\theta)}{2}\\,d\\theta=\\int_{-\\pi/6}^{\\pi/6}(1+\\cos6\\theta)\\,d\\theta=\\left[\\theta+\\frac{\\sin6\\theta}{6}\\right]_{-\\pi/6}^{\\pi/6}=\\frac{\\pi}{3}$. Hence $K=\\frac13$.",
      "explain": "For a symmetric petal, integrate over the half-angle interval and let the odd cosine terms cancel.",
      "mistakes": [
        {
          "value": 1,
          "tag": "Gave the total area of all 3 petals",
          "reason": "Total area is 3·(π/3)=π, so K=1 for all petals. One petal has K=1/3.",
          "hint": "Divide the total by 3, or integrate over one petal only."
        },
        {
          "value": 0.6666666666666666,
          "tag": "Forgot the 1/2 in polar area",
          "reason": "Polar area is (1/2)∫r²dθ. Omitting the 1/2 doubles π/3 to 2π/3.",
          "hint": "Include the factor 1/2 in 1/2∫r²dθ."
        },
        {
          "value": 0.16666666666666666,
          "tag": "Integrated over half a petal or used wrong amplitude",
          "reason": "The amplitude factor 2 squared gives 4, and the 1/2 factor gives 2; the symmetric petal runs from -π/6 to π/6, giving π/3, so K=1/3.",
          "hint": "Check the limits and r²=4cos²(3θ)."
        }
      ],
      "meta": {
        "curated": true,
        "problemId": "polar-petal",
        "minutes": 5,
        "animation": null,
        "tags": [
          "calculus",
          "polar",
          "integrals"
        ]
      }
    }
  }
];

function clean(list, answer) {
  const out = [];
  for (const m of list || []) {
    if (!m || !Number.isFinite(m.value) || !m.reason) continue;
    if (approx(m.value, answer, 1e-7)) continue;
    if (out.some((x) => approx(x.value, m.value, 1e-7))) continue;
    out.push(m);
  }
  return out;
}

export const CURATED_GOLD_DEFS = RAW_DEFS.map((def) => ({
  id: def.id,
  topic: def.topic,
  unit: def.unit,
  subtopic: def.subtopic,
  curated: true,
  gen(rng, level) {
    const d = def.data;
    return numericQuestion({
      topic: d.topic, unit: d.unit, subtopic: d.subtopic, title: d.title, prompt: d.prompt,
      answer: d.answer, answerDisplay: d.answerDisplay, tolerance: d.tolerance, difficulty: d.difficulty,
      hints: d.hints, solution: d.solution, explain: d.explain,
      mistakes: clean(d.mistakes, d.answer), meta: d.meta,
    });
  },
}));

export default CURATED_GOLD_DEFS;
