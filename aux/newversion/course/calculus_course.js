// Auto-generated from calculus_course.json — canonical content for the MathNX lessons UI.
export const CALCULUS_COURSE = {
  "id": "calculus",
  "title": "Calculus, Made Visible",
  "subtitle": "A complete first course — limits, derivatives, integration, series and differential equations — with animated intuition, procedural drills and interesting problems",
  "level": "Calculus I–II · AP Calculus BC · first-year university",
  "estimatedHours": "9–12 hours of guided lessons + practice",
  "accent": "#3B63F6",
  "outcomes": [
    "Explain and compute limits, derivatives and integrals with confidence.",
    "Choose the right representation — graph, algebra, series or differential equation — for unfamiliar problems.",
    "Solve timed procedural drills and classic interesting problems without formula panic.",
    "Connect single-variable calculus to complex numbers, geometry, graphs and linear algebra."
  ],
  "howToUse": [
    "Read the hook and predict the animation prompt before pressing Play.",
    "Work the two or three worked examples with the solution covered, then compare.",
    "Run the practice set: procedural tasks adapt to your mistakes; interesting problems mix in non-routine ideas.",
    "Finish with the recap and revisit any missed misconception in the lessons or labs."
  ],
  "modules": [
    {
      "id": "calc-start",
      "title": "Limits & derivatives",
      "blurb": "From approach to instantaneous change and the differentiation rulebook.",
      "lessons": [
        "calc-limits",
        "calc-derivatives",
        "calc-rules"
      ]
    },
    {
      "id": "calc-use",
      "title": "Using derivatives",
      "blurb": "Optimization, related rates, motion and reading curves.",
      "lessons": [
        "calc-applications",
        "calc-curve-analysis"
      ]
    },
    {
      "id": "calc-integrate",
      "title": "Integration",
      "blurb": "Riemann sums, the Fundamental Theorem, techniques and geometric applications.",
      "lessons": [
        "calc-integrals",
        "calc-ftc",
        "calc-techniques",
        "calc-integration-apps"
      ]
    },
    {
      "id": "calc-series-de",
      "title": "Series & differential equations",
      "blurb": "Taylor approximations, convergence, and modelling change over time.",
      "lessons": [
        "calc-series",
        "calc-diffeq",
        "calc-capstone"
      ]
    }
  ],
  "lessons": [
    {
      "id": "calc-limits",
      "order": 1,
      "module": "calc-start",
      "title": "Limits: the art of getting close",
      "subtitle": "Why 0/0 can still have a destination — and the rules that make it precise",
      "minutes": 35,
      "level": "Core",
      "hook": "Zeno's arrow seems impossible: at every instant it is somewhere, yet motion happens. Calculus begins by refusing to evaluate a changing quantity at a single frozen instant and asking **where it is heading** instead.",
      "objectives": [
        "Explain a limit as a two-sided approach, not a value at a point.",
        "Evaluate algebraic limits by factoring, conjugates and limit laws.",
        "Recognise indeterminate forms such as 0/0 and know they require more work.",
        "Use the special limits $\\frac{\\sin x}{x}\\to1$ and $(1+\\frac1x)^x\\to e$ correctly.",
        "Connect one-sided limits, continuity and the Intermediate Value Theorem."
      ],
      "sections": [
        {
          "kind": "concept",
          "heading": "The central question: where is it heading?",
          "body": "Look at $f(x)=\\frac{x^2-1}{x-1}$. At $x=1$ the formula gives $0/0$, so $f(1)$ is undefined. But near $x=1$ the function behaves like $x+1$: at $x=0.99$ it is $1.99$, at $x=1.01$ it is $2.01$. The **limit** $\\lim_{x\\to1}f(x)=2$ ignores the hole and records the destination.\n\nA limit only makes sense once values approach from *both* sides in the same way (or when we explicitly take a one-sided limit)."
        },
        {
          "kind": "formula",
          "heading": "Limit laws & the continuity shortcut",
          "body": "If $\\lim f=L$ and $\\lim g=M$, then sums, differences, products, quotients (with $M\\ne0$) and constant multiples combine the limits directly. If $f$ is built from polynomials, roots, exponentials, logs or trig functions and $a$ is in its domain, then $\\lim_{x\\to a}f(x)=f(a)$ — just substitute.",
          "bullets": [
            "$\\lim_{x\\to a}[f(x)\\pm g(x)]=L\\pm M$ and $\\lim_{x\\to a}cf(x)=cL$.",
            "$\\lim_{x\\to a}\\frac{f(x)}{g(x)}=\\frac{L}{M}$ when $M\\ne0$.",
            "Squeeze theorem: if $g\\le f\\le h$ and $\\lim g=\\lim h=L$, then $\\lim f=L$.",
            "One-sided limits agree $\\iff$ the two-sided limit exists."
          ]
        },
        {
          "kind": "procedure",
          "heading": "Three moves for algebraic limits",
          "body": "When direct substitution works, you are done. When it produces $0/0$ or $\\infty/\\infty$, rewrite before evaluating.",
          "bullets": [
            "**Factor & cancel:** $\\frac{x^2-9}{x-3}=\\frac{(x-3)(x+3)}{x-3}=x+3\\to6$ for $x\\ne3$.",
            "**Multiply by the conjugate:** multiply top and bottom by $\\sqrt{A}+\\sqrt{B}$ to remove a difference of roots.",
            "**Explore at infinity:** divide every term by the highest power of $x$ in the denominator.",
            "**Check the sides** when absolute values, piecewise rules or square-root domains break symmetry."
          ]
        },
        {
          "kind": "insight",
          "heading": "Two limits you will use forever",
          "body": "$\\lim_{x\\to0}\\frac{\\sin x}{x}=1$ is the engine behind every trig derivative — and it only holds when $x$ is measured in **radians**. (In degrees the limit is $\\pi/180$.)\n\n$\\lim_{x\\to\\infty}\\left(1+\\frac1x\\right)^x=e$ defines the special number $e\\approx2.71828$ as the limit of compound interest with ever-faster compounding."
        },
        {
          "kind": "caution",
          "heading": "$0/0$ is a verb, not an answer",
          "body": "An indeterminate form means the two competing pieces (numerator and denominator) both vanish; the outcome depends on how fast each vanishes. Never write `= 0/0` as a final answer. And never cancel terms across a sum: $\\frac{x+2}{x}\\ne 1+2$; only **factors** common to the entire numerator and denominator may cancel."
        },
        {
          "kind": "history",
          "heading": "From fluxions to epsilon",
          "body": "Newton called changing quantities *fluxions* and Leibniz worked with infinitesimals, to the delight of physicists and the alarm of philosophers. Bolzano, Cauchy and Weierstrass made limits rigorous in the 19th century with the $\\varepsilon$–$\\delta$ definition: for every tolerance $\\varepsilon$ there is a window $\\delta$ around $a$ keeping $f(x)$ within $\\varepsilon$ of $L$."
        }
      ],
      "animation": {
        "id": "limit-approach",
        "note": "Shrink ε and watch both sides of the hole converge to the same value."
      },
      "examples": [
        {
          "title": "A removable hole",
          "problem": "Evaluate $\\lim_{x\\to3}\\frac{x^2-9}{x-3}$.",
          "steps": [
            "Substitution gives $0/0$ — indeterminate.",
            "Factor: $x^2-9=(x-3)(x+3)$.",
            "For $x\\ne3$, the fraction is $x+3$.",
            "Now substitute: $3+3=6$."
          ],
          "answer": "6",
          "takeaway": "0/0 often means a common factor is hiding; cancel it before substituting."
        },
        {
          "title": "A radical disguise",
          "problem": "Evaluate $\\lim_{x\\to0}\\frac{\\sqrt{x+4}-2}{x}$.",
          "steps": [
            "Substitution gives $0/0$.",
            "Multiply numerator and denominator by $\\sqrt{x+4}+2$.",
            "The numerator becomes $(x+4)-4=x$.",
            "Cancel $x$ (valid for $x\\ne0$) and substitute: $\\frac{1}{2+2}=\\frac14$."
          ],
          "answer": "$\\frac14$",
          "takeaway": "Conjugates turn differences of square roots into factorable expressions."
        },
        {
          "title": "Behaviour at infinity",
          "problem": "Evaluate $\\lim_{x\\to\\infty}\\frac{3x^2+2x-1}{2x^2-5}$.",
          "steps": [
            "Divide numerator and denominator by $x^2$.",
            "$\\frac{3+2/x-1/x^2}{2-5/x^2}$.",
            "As $x\\to\\infty$, $1/x\\to0$ and $1/x^2\\to0$.",
            "The limit is $\\frac32$."
          ],
          "answer": "$\\frac32$",
          "takeaway": "At infinity only the leading terms survive; compare their degrees."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Substituting and declaring 'undefined' or DNE",
          "why": "Because the formula fails at $a$, students stop before simplifying.",
          "fix": "If the form is $0/0$, try factoring, a conjugate, or a common denominator. DNE is reserved for genuine mismatch (e.g. jump or different infinities)."
        },
        {
          "mistake": "Cancelling across a plus sign",
          "why": "Cancellation is only legal for common factors of the whole numerator and denominator.",
          "fix": "$\\frac{x+3}{x}$ cannot be simplified to $3$; $x$ divides only the first term. Write $\\frac{x+3}{x}=1+\\frac3x$ instead."
        },
        {
          "mistake": "Forgetting radians in $\\sin x/x$",
          "why": "Derivative formulas assume radian measure.",
          "fix": "Convert degrees to radians first: $\\sin x^\\circ=\\sin(\\frac{\\pi}{180}x)$; its small-angle limit is $\\pi/180$, not 1."
        }
      ],
      "practice": {
        "generators": [
          "limit-factor",
          "limit-conjugate",
          "limit-sinc",
          "limit-exp-inf",
          "limit-lhopital"
        ],
        "interesting": [
          "x-x-derivative"
        ],
        "target": 8,
        "mastery": "Solve 6 of 8 mixed limit tasks with at least two first-try exact answers."
      },
      "recap": [
        "A limit describes approach, not equality at the point.",
        "Factor/conjugate/divide-by-highest-power resolves algebraic indeterminate forms.",
        "Continuity lets you substitute; one-sided limits must agree.",
        "Two special limits power trig and exponential calculus."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Calculus Vol. 1, Ch. 2",
          "note": "Limits, continuity, squeeze theorem and IVT."
        },
        {
          "label": "3Blue1Brown, 'Essence of Calculus' Ch. 1",
          "note": "Visual intuition for limits and derivatives."
        },
        {
          "label": "Paul's Online Math Notes: Limits",
          "note": "Worked practice with one-sided and infinite limits."
        }
      ],
      "tools": [
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Plot a rational function and zoom into a hole or asymptote."
        },
        {
          "label": "Trig Lab",
          "href": "#/labs/trig",
          "note": "See unit-circle and wave limits in motion."
        }
      ]
    },
    {
      "id": "calc-derivatives",
      "order": 2,
      "module": "calc-start",
      "title": "Derivatives: change you can see",
      "subtitle": "From average speed to the slope of a single instant",
      "minutes": 40,
      "level": "Core",
      "hook": "Your car's speedometer never divides by zero — yet it reports speed *right now*. The derivative is the rigorous version of that magic trick: average rates over ever-shorter intervals, then take the limit.",
      "objectives": [
        "Define the derivative as the limit of a difference quotient.",
        "Interpret $f'(a)$ as instantaneous rate and as tangent slope.",
        "Compute derivatives from the definition and with basic rules.",
        "Write the tangent line and use it for linear approximation.",
        "Explain why differentiability implies continuity but not conversely."
      ],
      "sections": [
        {
          "kind": "concept",
          "heading": "Average versus instantaneous rate",
          "body": "For a function $f$, the average rate between $a$ and $a+h$ is $\\frac{f(a+h)-f(a)}{h}$: rise over run across a secant line. Shrinking $h$ slides the second point toward the first. If the secant slopes settle at a number, that number is the **derivative** $f'(a)$ — the slope of the tangent at $a$."
        },
        {
          "kind": "formula",
          "heading": "The definition, in every notation",
          "body": "$$f'(a)=\\lim_{h\\to0}\\frac{f(a+h)-f(a)}{h}=\\lim_{x\\to a}\\frac{f(x)-f(a)}{x-a}$$",
          "bullets": [
            "Leibniz: $\\frac{dy}{dx}$ or $\\frac{df}{dx}$ suggests a ratio of tiny changes.",
            "Prime: $f'(x)$, $y'$, $s'(t)$ for time rates.",
            "Tangent line at $a$: $y=f(a)+f'(a)(x-a)$.",
            "Linear approximation: $f(a+h)\\approx f(a)+f'(a)h$ for small $h$."
          ]
        },
        {
          "kind": "insight",
          "heading": "Zoom in: every smooth curve looks straight",
          "body": "If you magnify the graph of a differentiable function at a point, the curve flattens into its tangent line. That is why the tangent is the best linear model of $f$ near $a$: the error shrinks faster than $h$. Physics, economics and machine learning all linearise locally, then solve, then correct."
        },
        {
          "kind": "procedure",
          "heading": "Differentiating from first principles",
          "body": "1. Write $f(a+h)$ and subtract $f(a)$. 2. Expand and simplify; the constant terms cancel. 3. Factor $h$ out of the numerator and cancel $h$ (legal because $h\\ne0$ in the limit). 4. Let $h\\to0$.",
          "bullets": [
            "Power rule (from the definition): $\\frac{d}{dx}x^n=nx^{n-1}$ for constants $n$.",
            "Constant and linear cases: $\\frac{d}{dx}c=0$, $\\frac{d}{dx}x=1$.",
            "Square root: $\\frac{d}{dx}\\sqrt x=\\frac{1}{2\\sqrt x}$ for $x>0$."
          ]
        },
        {
          "kind": "caution",
          "heading": "Differentiable ⇒ continuous, but not the reverse",
          "body": "A corner (like $|x|$ at 0), a cusp ($x^{2/3}$ at 0) or a vertical tangent ($\\sqrt[3]{x}$ at 0) is continuous yet has no derivative there: left and right slopes disagree or blow up. A jump is not even continuous, so it cannot be differentiable."
        },
        {
          "kind": "history",
          "heading": "Newton, Leibniz and a 200-year argument",
          "body": "Newton needed instantaneous rates for mechanics; Leibniz built a flexible notation for differences. Their supporters quarrelled over priority while mathematicians worried about dividing by infinitesimals. Limits turned the intuition into a theorem, but Leibniz's $dy/dx$ notation remains the most useful shorthand in calculus."
        }
      ],
      "animation": {
        "id": "secant-to-tangent",
        "note": "Drag Q toward P and watch the secant slope tend to f′(a)."
      },
      "examples": [
        {
          "title": "Derivative from the definition",
          "problem": "Use the limit definition to differentiate $f(x)=x^2$ at $x=3$.",
          "steps": [
            "$f(3+h)-f(3)=(9+6h+h^2)-9=6h+h^2$.",
            "Divide by $h$: $6+h$ for $h\\ne0$.",
            "Let $h\\to0$: the limit is 6."
          ],
          "answer": "$f'(3)=6$",
          "takeaway": "The $h$ factor cancels only after subtracting and expanding."
        },
        {
          "title": "Tangent line to a root",
          "problem": "Find the tangent line to $y=\\sqrt{x}$ at $x=4$, and use it to estimate $\\sqrt{4.1}$.",
          "steps": [
            "$f(4)=2$ and $f'(x)=\\frac{1}{2\\sqrt x}$, so $f'(4)=\\frac14$.",
            "Tangent line: $y=2+\\frac14(x-4)$.",
            "At $x=4.1$: $2+\\frac14(0.1)=2.025$.",
            "The true value is about $2.02485$, so the tangent is excellent nearby."
          ],
          "answer": "$y=2+\\frac14(x-4)$; $\\sqrt{4.1}\\approx2.025$",
          "takeaway": "Linearisation trades a tiny, controllable error for an easy computation."
        },
        {
          "title": "A rate with units",
          "problem": "A particle's height is $s(t)=t^3-6t^2+9t$ metres at time $t$ seconds. Find its velocity and acceleration at $t=2$.",
          "steps": [
            "$v(t)=s'(t)=3t^2-12t+9$, so $v(2)=12-24+9=-3$ m/s.",
            "It is moving downward at $t=2$.",
            "$a(t)=v'(t)=6t-12$, so $a(2)=0$ m/s$^2$."
          ],
          "answer": "$v(2)=-3$ m/s, $a(2)=0$ m/s$^2$",
          "takeaway": "Signs carry direction; units carry meaning."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Using the average rate instead of the limit",
          "why": "The difference quotient without letting $h\\to0$ is only a secant slope.",
          "fix": "For instantaneous rate, simplify the quotient first, then take the limit as $h\\to0$."
        },
        {
          "mistake": "Treating a derivative as a fraction of finished numbers",
          "why": "$\\frac{dy}{dx}$ is notation for a limit, not the ratio $0/0$.",
          "fix": "In the chain rule or separable differential equations it behaves like a fraction because of the chain rule theorem — justify it, don't assume it."
        },
        {
          "mistake": "Confusing $f(a)$ with $f'(a)$",
          "why": "The tangent passes through $(a,f(a))$ with slope $f'(a)$.",
          "fix": "Write the point and slope explicitly before assembling $y-f(a)=f'(a)(x-a)$."
        }
      ],
      "practice": {
        "generators": [
          "deriv-poly",
          "tangent-line",
          "motion-velocity",
          "deriv-choice-rules"
        ],
        "interesting": [
          "x-x-derivative",
          "snowball-volume",
          "reflection-path"
        ],
        "target": 8,
        "mastery": "Reach 6 of 8, including one derivative from definition or tangent line."
      },
      "recap": [
        "$f'(a)=\\lim_{h\\to0}\\frac{f(a+h)-f(a)}{h}$ is an instantaneous rate and tangent slope.",
        "Linear approximation $f(a+h)\\approx f(a)+f'(a)h$ is local straightness.",
        "Differentiable functions are continuous; corners, jumps and vertical tangents fail."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Calculus Vol. 1, Ch. 3",
          "note": "Definition of derivative, tangent lines and linear approximation."
        },
        {
          "label": "3Blue1Brown, 'Essence of Calculus' Ch. 2–3",
          "note": "Geometric and motion intuition."
        }
      ],
      "tools": [
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Plot a function and an animated tangent line via a slider."
        },
        {
          "label": "Function Forge",
          "href": "#/practice?mode=forge",
          "note": "Build curves by shifting/scaling a base shape — every block is a tiny transformation."
        }
      ]
    },
    {
      "id": "calc-rules",
      "order": 3,
      "module": "calc-start",
      "title": "Rules that scale: product, quotient, chain",
      "subtitle": "Differentiate almost anything by breaking it into pieces",
      "minutes": 45,
      "level": "Core",
      "hook": "Real functions are rarely bare powers. They are products, quotients and nesting of simple parts. The differentiation rules let you differentiate the structure without re-deriving every limit.",
      "objectives": [
        "Apply the power, constant-multiple and sum rules fluently.",
        "Use the product and quotient rules correctly.",
        "Use the chain rule for compositions, including nested functions.",
        "Differentiate exponential, logarithmic and trigonometric functions.",
        "Use implicit and logarithmic differentiation when solving for $y$ is awkward."
      ],
      "sections": [
        {
          "kind": "formula",
          "heading": "The core rulebook",
          "body": "Learn these as patterns, not isolated formulas.",
          "bullets": [
            "Power: $\\frac{d}{dx}x^n=nx^{n-1}$.",
            "Product: $(fg)'=f'g+fg'$ — both terms matter.",
            "Quotient: $\\left(\\frac fg\\right)'=\\frac{f'g-fg'}{g^2}$ — numerator order matters.",
            "Chain: $\\frac{d}{dx}f(g(x))=f'(g(x))\\,g'(x)$.",
            "Trig/exp/log: $(\\sin x)'=\\cos x$, $(\\cos x)'=-\\sin x$, $(e^x)'=e^x$, $(\\ln x)'=\\frac1x$."
          ]
        },
        {
          "kind": "concept",
          "heading": "Why the chain rule multiplies",
          "body": "If $u=g(x)$ changes $k$ times as fast as $x$, and $y=f(u)$ changes $m$ times as fast as $u$, then $y$ changes $km$ times as fast as $x$. In symbols $\\frac{dy}{dx}=\\frac{dy}{du}\\frac{du}{dx}$. The animation shows two linked stages: a nudge in $x$ is converted to $u$ with factor $g'(x)$, then to $y$ with factor $f'(u)$."
        },
        {
          "kind": "procedure",
          "heading": "Implicit differentiation in four steps",
          "body": "When a curve is given by an equation in $x$ and $y$, you can still find $\\frac{dy}{dx}$ without solving for $y$.",
          "bullets": [
            "Differentiate both sides with respect to $x$.",
            "Every time you differentiate a $y$-term, multiply by $y'$ (chain rule).",
            "Collect all $y'$ terms on one side; move everything else to the other.",
            "Solve for $y'$; substitute the point $(x,y)$ last."
          ]
        },
        {
          "kind": "insight",
          "heading": "Logarithmic differentiation tames products and powers",
          "body": "For $f(x)=x^x$, rewrite $\\ln f=x\\ln x$ and differentiate implicitly: $\\frac{f'}{f}=\\ln x+1$, so $f'=x^x(\\ln x+1)$. The same trick handles long products: take logs, turn products into sums, then differentiate."
        },
        {
          "kind": "caution",
          "heading": "The three classic rule traps",
          "body": "The derivative of a product is **not** $f'g'$; test $x\\cdot x$: $(x^2)'=2x$, but $1\\cdot1=1$. The chain rule is **not** optional: $\\frac{d}{dx}\\sin(x^2)=2x\\cos(x^2)$, not $\\cos(x^2)$. And the quotient rule's numerator is $f'g-fg'$, not $fg'-f'g$ — a sign flip reverses the answer."
        }
      ],
      "animation": {
        "id": "chain-reaction",
        "note": "Watch u = x² stretch the rate before sin u transforms it."
      },
      "examples": [
        {
          "title": "Product rule with a trig factor",
          "problem": "Differentiate $f(x)=x^3\\sin x$.",
          "steps": [
            "Let $u=x^3$ and $v=\\sin x$: $u'=3x^2$, $v'=\\cos x$.",
            "Product rule: $f'=u'v+uv'=3x^2\\sin x+x^3\\cos x$."
          ],
          "answer": "$3x^2\\sin x+x^3\\cos x$",
          "takeaway": "Both factors contribute a term; neither may be dropped."
        },
        {
          "title": "Quotient rule",
          "problem": "Differentiate $f(x)=\\frac{x^2+1}{x-1}$.",
          "steps": [
            "$u=x^2+1$, $v=x-1$: $u'=2x$, $v'=1$.",
            "Numerator $u'v-uv'=2x(x-1)-(x^2+1)=x^2-2x-1$.",
            "Divide by $(x-1)^2$."
          ],
          "answer": "$\\frac{x^2-2x-1}{(x-1)^2}$",
          "takeaway": "Order in the numerator encodes which function is on the bottom."
        },
        {
          "title": "Chain rule with a power",
          "problem": "Differentiate $f(x)=\\sin(x^2)+e^{3x}$.",
          "steps": [
            "$\\frac{d}{dx}\\sin(x^2)=\\cos(x^2)\\cdot2x$.",
            "$\\frac{d}{dx}e^{3x}=e^{3x}\\cdot3$.",
            "Add: $2x\\cos(x^2)+3e^{3x}$."
          ],
          "answer": "$2x\\cos(x^2)+3e^{3x}$",
          "takeaway": "Differentiate the outside, keep the inside, multiply by the inside's derivative."
        },
        {
          "title": "Implicit circle",
          "problem": "Find $\\frac{dy}{dx}$ on $x^2+y^2=25$ and evaluate at $(3,4)$.",
          "steps": [
            "Differentiate: $2x+2y\\,y'=0$.",
            "Solve: $y'=-\\frac{x}{y}$.",
            "At $(3,4)$: $y'=-\\frac34$."
          ],
          "answer": "$y'=-\\frac{x}{y}$, at $(3,4)$ it is $-\\frac34$",
          "takeaway": "Geometrically the tangent is perpendicular to the radius."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Using $(fg)'=f'g'$",
          "why": "It forgets the two cross terms from expanding $f(x+h)g(x+h)$.",
          "fix": "Write the product rule explicitly and verify with $x\\cdot x$ or $x^2\\sin x$."
        },
        {
          "mistake": "Forgetting the inner derivative (chain rule)",
          "why": "$\\frac{d}{dx}f(g(x))$ needs $g'(x)$.",
          "fix": "Name the inside $u=g(x)$, write $f'(u)\\cdot u'$, then substitute back."
        },
        {
          "mistake": "Reversing the quotient numerator",
          "why": "The sign decides whether the derivative is sensible.",
          "fix": "Use $u'v-uv'$ with $u$ on top; check with a simple function like $1/x$: derivative should be negative."
        },
        {
          "mistake": "Assuming $\\frac{d}{dx}\\ln(x^2)=\\frac{1}{x^2}$",
          "why": "Missing the chain factor $2x$.",
          "fix": "$\\frac{d}{dx}\\ln(u)=\\frac{u'}{u}$, so here it is $\\frac{2x}{x^2}=\\frac2x$."
        }
      ],
      "practice": {
        "generators": [
          "deriv-product",
          "deriv-quotient",
          "deriv-chain",
          "deriv-implicit",
          "deriv-log",
          "deriv-choice-rules"
        ],
        "interesting": [
          "x-x-derivative",
          "optimize-x2y",
          "ftc-chain-rule"
        ],
        "target": 10,
        "mastery": "Solve 7 of 10 rule-mix tasks; distinguish product, quotient and chain at a glance."
      },
      "recap": [
        "Product, quotient, chain and implicit differentiation are structure rules.",
        "Logarithmic differentiation converts products/powers into sums.",
        "Always identify the outer function and the inner function before differentiating."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Calculus Vol. 1, Ch. 3.3–3.9",
          "note": "Product, quotient, chain, implicit and logarithmic differentiation."
        },
        {
          "label": "Paul's Online Math Notes: Derivatives",
          "note": "Rule-by-rule examples with worked practice."
        }
      ],
      "tools": [
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Plot f and approximate f′ with a secant slider to build rule intuition."
        },
        {
          "label": "Trig Lab",
          "href": "#/labs/trig",
          "note": "See how sin and cos derivatives swap amplitude and phase."
        }
      ]
    },
    {
      "id": "calc-applications",
      "order": 4,
      "module": "calc-use",
      "title": "Optimization, related rates & motion",
      "subtitle": "Turn rates and constraints into maximums, minimums and predictions",
      "minutes": 45,
      "level": "Core",
      "hook": "How fast is a shadow lengthening? What rectangle gives the largest garden for 100 m of fence? Calculus answers practical questions by translating words into a function or an equation linking rates.",
      "objectives": [
        "Use position, velocity and acceleration derivatives with correct units.",
        "Set up and solve related-rates problems via the chain rule in time.",
        "Solve optimization problems using constraints and derivative tests.",
        "Check endpoints, domain restrictions and reasonableness of answers.",
        "Recognise when an approximation or L'Hôpital's rule is appropriate."
      ],
      "sections": [
        {
          "kind": "procedure",
          "heading": "Related rates in four moves",
          "body": "When several quantities change with time $t$, their rates are linked by differentiating an equation that holds at every instant.",
          "bullets": [
            "Draw and label a snapshot with variables; constants get numbers.",
            "Write an equation relating the variables (Pythagoras, area, volume, similar triangles…).",
            "Differentiate both sides with respect to $t$ — every variable picks up a $d(\\cdot)/dt$ factor by the chain rule.",
            "Substitute the instantaneous values and solve for the requested rate. Include units."
          ]
        },
        {
          "kind": "procedure",
          "heading": "Optimization checklist",
          "body": "1. Name the quantity to optimize and draw a diagram. 2. Write it as a function of one variable using the constraint and the domain. 3. Differentiate and find critical points. 4. Compare critical points and endpoints; use the first or second derivative test if needed. 5. Answer the question that was asked (value, dimensions, units)."
        },
        {
          "kind": "formula",
          "heading": "Motion & accumulation",
          "body": "If $s(t)$ is position, then $v(t)=s'(t)$ and $a(t)=v'(t)=s''(t)$. Speed is $|v(t)|$. Total distance travelled over $[a,b]$ is the integral of $|v(t)|$ (coming in the integration modules); net displacement is $\\int_a^b v(t)\\,dt$.",
          "bullets": [
            "Constant acceleration: $v=v_0+at$, $s=s_0+v_0t+\\frac12at^2$.",
            "Max/min on a closed interval: check critical points and endpoints.",
            "Second derivative test: $f''>0$ local min, $f''<0$ local max."
          ]
        },
        {
          "kind": "insight",
          "heading": "Rates are local, constraints are global",
          "body": "Optimization loves boundary checks: a continuous function on $[a,b]$ attains its max and min at a critical point or an endpoint. Related rates love implicit equations: you rarely need to solve for one variable explicitly — differentiate the relation and substitute the snapshot."
        },
        {
          "kind": "caution",
          "heading": "Units and signs tell the story",
          "body": "If a ladder's top is moving down, $dy/dt$ is negative even though its *speed* is positive. If radius grows at 2 cm/s, area grows at $2\\pi r\\cdot2$ cm$^2$/s — the factor $dr/dt$ comes from the chain rule, not from differentiating $r$ as a constant."
        }
      ],
      "animation": {
        "id": "related-rates-ripple",
        "note": "See the thin annulus 2πr·dr become the area rate 2πr·dr/dt."
      },
      "examples": [
        {
          "title": "Ladder sliding down a wall",
          "problem": "A 5 m ladder leans against a wall. The bottom slides away at 2 m/s. When the bottom is 3 m from the wall, how fast is the top sliding down?",
          "steps": [
            "Let $x$ and $y$ be the distances from the corner: $x^2+y^2=25$.",
            "At $x=3$: $9+y^2=25\\Rightarrow y=4$ (positive).",
            "Differentiate in time: $2x\\frac{dx}{dt}+2y\\frac{dy}{dt}=0$.",
            "$\\frac{dy}{dt}=-\\frac{x}{y}\\frac{dx}{dt}=-\\frac34\\cdot2=-\\frac32$ m/s. Speed is $\\frac32$ m/s downward."
          ],
          "answer": "$\\frac32$ m/s",
          "takeaway": "The relation holds for all time; differentiate before plugging in the snapshot."
        },
        {
          "title": "Fence with a river on one side",
          "problem": "A rectangular pen against a straight river needs fencing on only three sides. With 100 m of fence, what is the maximum area?",
          "steps": [
            "Let sides perpendicular to river be $x$; parallel side is $y=100-2x$.",
            "Area $A=x(100-2x)=100x-2x^2$, with $0<x<50$.",
            "$A'(x)=100-4x=0\\Rightarrow x=25$, so $y=50$.",
            "$A''=-4<0$ confirms maximum; area $=25\\cdot50=1250$ m$^2$."
          ],
          "answer": "$1250$ m$^2$ (dimensions $25\\times50$ m)",
          "takeaway": "The river side is free — that is why the answer differs from the four-sided square formula."
        },
        {
          "title": "Motion with a sign change",
          "problem": "A particle has position $s(t)=t^3-6t^2+9t$. Find velocity, acceleration and when it turns around.",
          "steps": [
            "$v(t)=3(t-1)(t-3)$, $a(t)=6t-12$.",
            "Velocity is zero at $t=1,3$.",
            "Sign chart: $v>0$ on $(0,1)$, $v<0$ on $(1,3)$, $v>0$ after 3 — so it reverses direction at both times."
          ],
          "answer": "$v=3(t-1)(t-3)$; turns at $t=1$ and $t=3$",
          "takeaway": "A zero of velocity is a candidate turnaround; the sign change confirms it."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Treating a time-varying quantity as a constant",
          "why": "Differentiating $A=\\pi r^2$ to $2\\pi r$ forgets $dr/dt$.",
          "fix": "Differentiate every variable with respect to $t$: $\\frac{dA}{dt}=2\\pi r\\frac{dr}{dt}$."
        },
        {
          "mistake": "Optimizing without using the constraint",
          "why": "Two variables cannot be optimized by setting both derivatives to zero without a relation.",
          "fix": "Use the constraint to eliminate one variable and state the domain before differentiating."
        },
        {
          "mistake": "Skipping endpoint checks",
          "why": "The maximum on a closed interval can occur at an endpoint.",
          "fix": "Compare all critical points and both endpoints before declaring the answer."
        }
      ],
      "practice": {
        "generators": [
          "related-circle",
          "optimize-rect",
          "motion-velocity",
          "mvt-quadratic"
        ],
        "interesting": [
          "ladder-slide",
          "river-pen",
          "snowball-volume",
          "optimize-x2y"
        ],
        "target": 8,
        "mastery": "Solve 6 of 8 applied tasks with units and a diagram/equation sketch in mind."
      },
      "recap": [
        "Related rates = differentiate a relation in time (chain rule).",
        "Optimization = constraint + derivative test + endpoint check.",
        "Motion derivatives: position → velocity → acceleration; signs carry direction."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Calculus Vol. 1, Ch. 4.1, 4.7",
          "note": "Related rates and optimization."
        },
        {
          "label": "Paul's Online Math Notes: Applications of Derivatives",
          "note": "Ladder, shadow and fence classics."
        }
      ],
      "tools": [
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Plot area or motion models and animate a parameter slider."
        }
      ]
    },
    {
      "id": "calc-curve-analysis",
      "order": 5,
      "module": "calc-use",
      "title": "Reading a graph: signs, concavity, asymptotes",
      "subtitle": "Sketch any function from its derivatives and limits",
      "minutes": 40,
      "level": "Core",
      "hook": "A graph is a story told by two derivatives: the first says where the function rises and falls, the second says how it bends. With limits at the edges, you can sketch unfamiliar functions before touching a calculator.",
      "objectives": [
        "Find intervals of increase/decrease from the sign of $f'$.",
        "Classify local extrema with the first or second derivative test.",
        "Determine concavity and inflection points from $f''$.",
        "Find horizontal, vertical and oblique asymptotes using limits.",
        "Use the Mean Value Theorem and Rolle's theorem to connect averages to tangents."
      ],
      "sections": [
        {
          "kind": "procedure",
          "heading": "Sign-chart sketching",
          "body": "1. Domain and intercepts. 2. $f'$: critical points where $f'=0$ or fails; sign chart gives increasing/decreasing intervals. 3. $f''$: inflection candidates; sign chart gives concave up/down. 4. Limits at infinity and at domain edges. 5. Plot key points and connect respecting the signs."
        },
        {
          "kind": "formula",
          "heading": "Tests and theorems",
          "body": "First derivative test: if $f'$ changes $+\\to-$, local max; $-\\to+$, local min. Second derivative test: if $f'(c)=0$ and $f''(c)>0$, local min; $f''(c)<0$, local max; $f''(c)=0$ inconclusive.",
          "bullets": [
            "Concave up when $f''>0$ (tangents turn upwards); concave down when $f''<0$.",
            "Point of inflection where concavity changes (provided $f''$ changes sign).",
            "Mean Value Theorem: if $f$ is continuous on $[a,b]$ and differentiable on $(a,b)$, some $c$ has $f'(c)=\\frac{f(b)-f(a)}{b-a}$.",
            "Rolle's theorem is the special case $f(a)=f(b)$."
          ]
        },
        {
          "kind": "insight",
          "heading": "f′ = 0 is only a candidate",
          "body": "$f(x)=x^3$ has $f'(0)=0$, yet 0 is neither max nor min: the derivative does not change sign (it is $3x^2\\ge0$ on both sides). A horizontal tangent can be a turning point, a terrace point or part of a flat stretch — the sign chart decides."
        },
        {
          "kind": "caution",
          "heading": "Asymptotes are limit statements",
          "body": "A vertical asymptote $x=a$ occurs when $f(x)\\to\\pm\\infty$; check one-sided limits. A horizontal asymptote is the limit as $x\\to\\pm\\infty$. For rational functions, compare degrees; if the numerator degree is one higher, perform polynomial division to find an oblique asymptote. Never cross-check asymptotes by plugging a single large number only."
        },
        {
          "kind": "history",
          "heading": "Fermat's method and a theorem that powers mean-value thinking",
          "body": "Fermat noticed maxima and minima must have horizontal tangents; Lagrange's Mean Value Theorem made it a bridge between local slopes and global averages. It underpins error bounds, L'Hôpital's rule and the Fundamental Theorem of Calculus."
        }
      ],
      "animation": {
        "id": "derivative-walk",
        "note": "Walk x along x³ − 3x and watch the tangent colour follow the sign of f′."
      },
      "examples": [
        {
          "title": "A cubic with two turning points",
          "problem": "Analyse $f(x)=x^3-3x$.",
          "steps": [
            "$f'(x)=3x^2-3=3(x-1)(x+1)$; critical points $\\pm1$.",
            "Sign chart: $f'>0$ on $(-\\infty,-1)\\cup(1,\\infty)$, $f'<0$ on $(-1,1)$.",
            "$f(-1)=2$ is a local max; $f(1)=-2$ is a local min.",
            "$f''(x)=6x$: concave down for $x<0$, up for $x>0$; inflection at $(0,0)$."
          ],
          "answer": "Max $(-1,2)$, min $(1,-2)$, inflection $(0,0)$",
          "takeaway": "Combine the sign charts; do not rely on $f''=0$ alone for inflection."
        },
        {
          "title": "A rational function",
          "problem": "Sketch $f(x)=\\frac{2x}{x^2-1}$.",
          "steps": [
            "Domain $x\\ne\\pm1$; vertical asymptotes at $x=\\pm1$ (check signs).",
            "As $x\\to\\pm\\infty$, $f\\to0$: horizontal asymptote $y=0$.",
            "$f'(x)=\\frac{2(x^2-1)-2x(2x)}{(x^2-1)^2}=\\frac{-2(x^2+1)}{(x^2-1)^2}<0$ where defined.",
            "So the function decreases on each branch; odd symmetry about the origin."
          ],
          "answer": "Decreasing on both branches; vertical asymptotes $x=\\pm1$, horizontal $y=0$",
          "takeaway": "Keeping the branches separate matters: the function is not decreasing across $x=1$."
        },
        {
          "title": "Mean Value Theorem",
          "problem": "Find the value $c$ guaranteed by the MVT for $f(x)=x^3$ on $[0,3]$.",
          "steps": [
            "Average slope: $\\frac{27-0}{3-0}=9$.",
            "Set $f'(c)=3c^2=9$.",
            "$c=\\pm\\sqrt3$; only $c=\\sqrt3$ lies in $(0,3)$."
          ],
          "answer": "$c=\\sqrt3$",
          "takeaway": "An instantaneous slope must equal the average slope somewhere inside."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Assuming $f'(c)=0$ means an extremum",
          "why": "$x^3$ at 0 is the counterexample.",
          "fix": "Check the sign change of $f'$ across $c$."
        },
        {
          "mistake": "Calling every $f''=0$ point an inflection",
          "why": "Concavity must actually change.",
          "fix": "Verify $f''$ changes sign; $x^4$ has $f''(0)=0$ but stays concave up."
        },
        {
          "mistake": "Combining intervals across a discontinuity",
          "why": "Monotonicity is reported on intervals inside the domain.",
          "fix": "Split at vertical asymptotes and holes before writing increasing/decreasing intervals."
        }
      ],
      "practice": {
        "generators": [
          "deriv-poly",
          "deriv-choice-rules",
          "mvt-quadratic",
          "tangent-line"
        ],
        "interesting": [
          "x-x-derivative",
          "area-parabola-line"
        ],
        "target": 8,
        "mastery": "Classify 6 of 8 sketches/sign questions correctly and justify with derivative signs."
      },
      "recap": [
        "First derivative signs → increasing/decreasing and extrema.",
        "Second derivative signs → concavity and inflection points.",
        "Limits at edges → asymptotes; MVT links average slope to an instantaneous slope."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Calculus Vol. 1, Ch. 4.3–4.6",
          "note": "Derivative tests, asymptotes, graphing and MVT."
        },
        {
          "label": "Interactive Mathematics: Curve Sketching",
          "note": "Step-by-step sign-chart examples."
        }
      ],
      "tools": [
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Enter f(x) and compare the graph with its derivative by editing the expression."
        }
      ]
    },
    {
      "id": "calc-integrals",
      "order": 6,
      "module": "calc-integrate",
      "title": "Integrals: accumulation from pieces",
      "subtitle": "Area, distance and totals as limits of sums",
      "minutes": 40,
      "level": "Core",
      "hook": "How do you measure a curved region whose boundary you cannot tile with rectangles? Approximate with many thin rectangles, then let the number of slices go to infinity. The limit is the definite integral.",
      "objectives": [
        "Interpret a definite integral as signed area and as a limit of Riemann sums.",
        "Read and write summation notation.",
        "Estimate integrals with left, right and midpoint sums.",
        "Find basic antiderivatives and check them by differentiation.",
        "Use properties of definite integrals (splitting, linearity, order)."
      ],
      "sections": [
        {
          "kind": "concept",
          "heading": "Slice, approximate, sum, limit",
          "body": "Divide $[a,b]$ into $n$ strips of width $\\Delta x=(b-a)/n$. Choose a sample point $x_i^*$ in each strip, form a rectangle of height $f(x_i^*)$ and area $f(x_i^*)\\Delta x$, and add them: $\\sum f(x_i^*)\\Delta x$. As $n\\to\\infty$ (and $\\Delta x\\to0$), the staircase converges to the area under the curve — the **definite integral** $\\int_a^b f(x)\\,dx$."
        },
        {
          "kind": "formula",
          "heading": "Notation & properties",
          "body": "$$\\int_a^b f(x)\\,dx=\\lim_{n\\to\\infty}\\sum_{i=1}^n f(x_i^*)\\,\\Delta x$$",
          "bullets": [
            "Linearity: $\\int(f+g)=\\int f+\\int g$ and $\\int cf=c\\int f$.",
            "Split: $\\int_a^b f+\\int_b^c f=\\int_a^c f$.",
            "Reverse bounds flip sign: $\\int_b^a f=-\\int_a^b f$; equal bounds give 0.",
            "Area below the axis contributes a negative signed integral."
          ]
        },
        {
          "kind": "procedure",
          "heading": "Finding a basic antiderivative",
          "body": "Guess a function $F$ with $F'=f$; differentiate to check. Power rule reversed: $\\int x^n\\,dx=\\frac{x^{n+1}}{n+1}+C$ for $n\\ne-1$, while $\\int x^{-1}dx=\\ln|x|+C$.",
          "bullets": [
            "Polynomials: integrate term by term; constants become $cx$.",
            "Include $+C$ for an indefinite integral (a family of antiderivatives).",
            "For a definite integral, evaluate $F(b)-F(a)$ once you have an antiderivative."
          ]
        },
        {
          "kind": "insight",
          "heading": "Midpoints beat corners",
          "body": "For an increasing function, left endpoints overestimate and right endpoints underestimate; midpoint samples often cancel most of the first-order error. Double the rectangles and the error drops roughly by a factor of 4 for midpoint/trapezoid rules — a preview of numerical integration."
        },
        {
          "kind": "caution",
          "heading": "Area, antiderivative and variable of integration",
          "body": "The definite integral is a **number** determined by the integrand and the bounds; the dummy variable $x$ inside can be renamed ($\\int_a^b f(t)\\,dt$ is the same number). An indefinite integral is a **family of functions** and needs $+C$. Do not mix the two ideas."
        }
      ],
      "animation": {
        "id": "riemann-sums",
        "note": "Add rectangles and switch sample points; compare the sum with the exact area 6."
      },
      "examples": [
        {
          "title": "A polynomial area",
          "problem": "Evaluate $\\int_0^3 (0.4x^2+0.8)\\,dx$.",
          "steps": [
            "Antiderivative: $0.4\\frac{x^3}{3}+0.8x$.",
            "At 3: $0.4\\cdot9+2.4=6$; at 0: 0.",
            "Result: $6$."
          ],
          "answer": "6",
          "takeaway": "This is exactly the limit the Riemann-sum animation approaches."
        },
        {
          "title": "A quick Riemann estimate",
          "problem": "Estimate $\\int_0^2 x^2\\,dx$ with 4 right-endpoint rectangles, then compare with the exact value.",
          "steps": [
            "$\\Delta x=0.5$; sample points $0.5,1,1.5,2$.",
            "Sum $=0.5(0.25+1+2.25+4)=3.75$.",
            "Exact: $[x^3/3]_0^2=\\frac83\\approx2.667$.",
            "Right sums overestimate an increasing integrand."
          ],
          "answer": "Estimate 3.75 vs exact $\\frac83$",
          "takeaway": "The error shrinks as $\\Delta x$ shrinks; orientation of the error follows monotonicity."
        },
        {
          "title": "Checking an antiderivative",
          "problem": "Find $\\int(3x^2-4x+5)\\,dx$.",
          "steps": [
            "Integrate term by term: $x^3-2x^2+5x+C$.",
            "Differentiate: $3x^2-4x+5$ — matches."
          ],
          "answer": "$x^3-2x^2+5x+C$",
          "takeaway": "Differentiation is the built-in answer check for every indefinite integral."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Forgetting $+C$ on indefinite integrals",
          "why": "Antiderivatives are determined up to an additive constant.",
          "fix": "Write $+C$ unless you are evaluating a definite integral (where it cancels)."
        },
        {
          "mistake": "Confusing integration with differentiation",
          "why": "They are inverse operations but in the opposite direction.",
          "fix": "$\\int x^2\\,dx=\\frac{x^3}{3}+C$, not $2x$; always differentiate your candidate to verify."
        },
        {
          "mistake": "Ignoring signed area below the axis",
          "why": "The Riemann sum adds signed heights.",
          "fix": "If the graph dips below the x-axis, the integral subtracts that region; use symmetry or split the interval for geometric area."
        },
        {
          "mistake": "Using the wrong bounds or variable",
          "why": "The function inside the integral must be evaluated at the same variable as the bounds.",
          "fix": "$\\int_0^1 t^2\\,dt$ is fine; $\\int_0^1 x^2\\,dt$ has an extra $x$ that is constant in $t$."
        }
      ],
      "practice": {
        "generators": [
          "integral-poly",
          "riemann-estimate",
          "area-between"
        ],
        "interesting": [
          "average-sin",
          "ln-integral",
          "telescoping-sum"
        ],
        "target": 8,
        "mastery": "Evaluate 6 of 8 basic integrals/sums and explain the sign of an estimate."
      },
      "recap": [
        "A definite integral is a limit of Riemann sums — signed area.",
        "Antiderivatives reverse differentiation; check by differentiating.",
        "Midpoint/refinement reduces error; $+C$ belongs only to indefinite integrals."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Calculus Vol. 1, Ch. 5.1–5.2",
          "note": "Approximating areas and the definite integral."
        },
        {
          "label": "3Blue1Brown, 'Essence of Calculus' Ch. 7–8",
          "note": "Visual intuition for integration and area."
        }
      ],
      "tools": [
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Plot an integrand and regions like y <= x^2 to see signed area."
        }
      ]
    },
    {
      "id": "calc-ftc",
      "order": 7,
      "module": "calc-integrate",
      "title": "The Fundamental Theorem: the two calculuses meet",
      "subtitle": "Differentiation and integration are inverse processes",
      "minutes": 40,
      "level": "Core",
      "hook": "Integration began as a limit of sums; differentiation as a limit of slopes. The Fundamental Theorem reveals they are two sides of one coin — and gives a practical way to evaluate integrals without adding infinitely many rectangles.",
      "objectives": [
        "State both parts of the FTC and explain what each says geometrically.",
        "Differentiate an accumulation function $A(x)=\\int_a^x f(t)\\,dt$.",
        "Evaluate definite integrals using antiderivatives.",
        "Apply the net change theorem and compute average values.",
        "Handle variable limits with the chain rule."
      ],
      "sections": [
        {
          "kind": "formula",
          "heading": "Fundamental Theorem of Calculus",
          "body": "**Part 1 (accumulation):** if $f$ is continuous and $A(x)=\\int_a^x f(t)\\,dt$, then $A'(x)=f(x)$. **Part 2 (evaluation):** if $F'=f$ on $[a,b]$, then $\\int_a^b f(x)\\,dx=F(b)-F(a)$.",
          "bullets": [
            "The derivative of accumulated area equals the height of the curve.",
            "Evaluation turns an infinite limit into evaluating an antiderivative at two endpoints.",
            "With a variable upper limit $g(x)$: $\\frac{d}{dx}\\int_a^{g(x)}f(t)\\,dt=f(g(x))\\,g'(x)$."
          ]
        },
        {
          "kind": "concept",
          "heading": "Why area grows at rate f(x)",
          "body": "Increase $x$ by a tiny $\\Delta x$. The new area is a thin strip of height about $f(x)$ and width $\\Delta x$, so $\\Delta A\\approx f(x)\\Delta x$. Divide by $\\Delta x$ and let $\\Delta x\\to0$: the rate of change of accumulated area is exactly the height of the curve. In the animation, the tangent slope of $A(x)$ below matches the height of $f(x)$ above."
        },
        {
          "kind": "procedure",
          "heading": "Evaluating a definite integral",
          "body": "1. Find an antiderivative $F$ of the integrand (ignoring $+C$). 2. Check $F'=f$. 3. Evaluate $F(b)-F(a)$ carefully with signs and parentheses. 4. Sanity-check: positive integrand → positive result; units = height units $\\times$ input units."
        },
        {
          "kind": "insight",
          "heading": "Net change and average value",
          "body": "Integrating a rate gives total change: $\\int_a^b v(t)\\,dt=s(b)-s(a)$ (net displacement, not total distance unless $v\\ge0$). The average value of $f$ on $[a,b]$ is $\\frac{1}{b-a}\\int_a^b f(x)\\,dx$ — the height of a rectangle with the same area."
        },
        {
          "kind": "caution",
          "heading": "Variable limits need the chain rule",
          "body": "$\\frac{d}{dx}\\int_0^{x^2}\\cos t\\,dt=\\cos(x^2)\\cdot2x$, not just $\\cos(x^2)$. Also $\\int_a^b f$ is a number while $\\int_a^x f(t)\\,dt$ is a function of $x$ — keep track of which variable is free."
        }
      ],
      "animation": {
        "id": "ftc-sweep",
        "note": "Sweep x: the top height f(x) is always the tangent slope of the area graph below."
      },
      "examples": [
        {
          "title": "Evaluate with FTC",
          "problem": "Evaluate $\\int_0^{\\pi}\\sin x\\,dx$.",
          "steps": [
            "An antiderivative is $-\\cos x$.",
            "$[-\\cos x]_0^{\\pi}=-\\cos\\pi-(-\\cos0)=1+1=2$."
          ],
          "answer": "2",
          "takeaway": "The total area under one arch of sine is exactly 2."
        },
        {
          "title": "Accumulation with a variable limit",
          "problem": "Differentiate $A(x)=\\int_1^{x^2} e^{-t^2}\\,dt$.",
          "steps": [
            "Let $g(x)=x^2$; by FTC Part 1 plus chain rule, $A'(x)=e^{-(x^2)^2}\\cdot2x$.",
            "So $A'(x)=2x e^{-x^4}$."
          ],
          "answer": "$2x e^{-x^4}$",
          "takeaway": "The inside is evaluated at the upper limit, then multiplied by the limit's derivative."
        },
        {
          "title": "Average value",
          "problem": "Find the average value of $f(x)=\\sin x$ on $[0,\\pi]$.",
          "steps": [
            "Average $=\\frac{1}{\\pi-0}\\int_0^{\\pi}\\sin x\\,dx=\\frac{2}{\\pi}$."
          ],
          "answer": "$\\frac{2}{\\pi}\\approx0.637$",
          "takeaway": "The average height is the constant whose rectangle has the same area."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Forgetting the chain rule in variable upper limits",
          "why": "The upper limit $g(x)$ changes faster than $x$ when $g'(x)\\ne1$.",
          "fix": "Use $f(g(x))\\,g'(x)$; write the inner derivative explicitly."
        },
        {
          "mistake": "Treating $A(x)$ as if it were $f(x)$",
          "why": "Accumulation and integrand are different functions; their graphs differ by an integral.",
          "fix": "Plot or inspect both: $A'=f$, not $A=f$."
        },
        {
          "mistake": "Reversing bounds without changing sign",
          "why": "$\\int_b^a f=-\\int_a^b f$.",
          "fix": "Keep lower bound smaller or flip the sign explicitly; watch negative areas."
        },
        {
          "mistake": "Reporting net displacement as total distance",
          "why": "Negative velocity subtracts from displacement.",
          "fix": "Total distance integrates $|v(t)|$; split at velocity sign changes."
        }
      ],
      "practice": {
        "generators": [
          "deriv-ftc",
          "integral-poly",
          "area-between",
          "average-value"
        ],
        "interesting": [
          "ftc-chain-rule",
          "ln-integral",
          "average-sin"
        ],
        "target": 8,
        "mastery": "Solve 6 of 8 FTC/evaluation tasks with correct bounds and chain factors."
      },
      "recap": [
        "FTC Part 1: the derivative of accumulated area is the integrand.",
        "FTC Part 2: definite integral = antiderivative evaluated at bounds.",
        "Variable limits bring the chain rule; averages and net change are immediate corollaries."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Calculus Vol. 1, Ch. 5.3–5.4",
          "note": "FTC and net change."
        },
        {
          "label": "3Blue1Brown, 'Essence of Calculus' Ch. 8–9",
          "note": "Why area and slopes invert each other."
        }
      ],
      "tools": [
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Plot a(t) and compare with shaded area; try a slider for the upper limit."
        }
      ]
    },
    {
      "id": "calc-techniques",
      "order": 8,
      "module": "calc-integrate",
      "title": "Integration techniques: substitution & parts",
      "subtitle": "Reverse the chain rule and the product rule",
      "minutes": 45,
      "level": "Core",
      "hook": "Not every integrand announces its antiderivative. Two pattern-recognition tools — u-substitution and integration by parts — handle most of first-year calculus by recognizing a derivative that is already hiding inside.",
      "objectives": [
        "Choose and apply u-substitution, including changing bounds for definite integrals.",
        "Use integration by parts and choose $u$ and $dv$ strategically.",
        "Handle basic trigonometric integrals with identities.",
        "Recognize improper integrals and interpret convergence.",
        "Decide which technique fits an integrand instead of guessing."
      ],
      "sections": [
        {
          "kind": "procedure",
          "heading": "u-substitution = chain rule backwards",
          "body": "If an integrand contains $f(g(x))g'(x)$, let $u=g(x)$, $du=g'(x)\\,dx$, and integrate in $u$.",
          "bullets": [
            "Look for an inside function whose derivative (up to a constant) sits outside.",
            "For a definite integral, change the bounds to $u(a)$ and $u(b)$ — never mix old bounds with $u$.",
            "If a constant factor is off, adjust it outside the integral (e.g. $\\int x\\cos(x^2)\\,dx=\\frac12\\int 2x\\cos(x^2)\\,dx$)."
          ]
        },
        {
          "kind": "formula",
          "heading": "Integration by parts = product rule backwards",
          "body": "From $(uv)'=u'v+uv'$ we get $$\\int u\\,dv=uv-\\int v\\,du.$$ Choose $u$ to become simpler when differentiated, and $dv$ to be easy to integrate. A common order: logarithmic, inverse trig, algebraic, trig, exponential (LIATE).",
          "bullets": [
            "$\\int x e^x\\,dx$: take $u=x$, $dv=e^x dx$ → $(x-1)e^x+C$.",
            "For cyclic cases like $\\int e^x\\sin x\\,dx$, apply parts twice and solve for the integral.",
            "Sometimes substitution first simplifies before parts."
          ]
        },
        {
          "kind": "concept",
          "heading": "Trigonometric identities turn products into sums",
          "body": "Odd powers of sine/cosine: split off one factor and substitute. Even powers: use half-angle identities such as $\\sin^2 x=\\frac{1-\\cos2x}{2}$. For mixed products, product-to-sum identities reduce to basic integrals."
        },
        {
          "kind": "insight",
          "heading": "Improper integrals measure infinite regions",
          "body": "If an endpoint or interval is infinite, write the integral as a limit: $\\int_1^\\infty x^{-2}\\,dx=\\lim_{b\\to\\infty}(1-1/b)=1$ — the region is infinite in length yet has finite area. By contrast $\\int_1^\\infty x^{-1}\\,dx=\\lim\\ln b=\\infty$ diverges. The exponent threshold $p>1$ recurs in series."
        },
        {
          "kind": "caution",
          "heading": "The most expensive mistakes",
          "body": "Forgetting $du$ is not a detail — if the derivative of the inside is missing and cannot be supplied by a constant, substitution fails. In definite substitution, changing variables without changing bounds gives a wrong number. In improper integrals, never just plug in $\\infty$; take a limit."
        }
      ],
      "animation": {
        "id": "chain-reaction",
        "note": "Read the chain-rule animation backwards: spotting g(x) and g′(x) is exactly what u-substitution searches for."
      },
      "examples": [
        {
          "title": "Substitution with a constant factor",
          "problem": "Evaluate $\\int x\\cos(x^2)\\,dx$.",
          "steps": [
            "Let $u=x^2$, so $du=2x\\,dx$ and $x\\,dx=\\frac12 du$.",
            "Integral becomes $\\frac12\\int\\cos u\\,du=\\frac12\\sin u+C$.",
            "Back-substitute: $\\frac12\\sin(x^2)+C$."
          ],
          "answer": "$\\frac12\\sin(x^2)+C$",
          "takeaway": "Differentiate to check: $\\frac12\\cos(x^2)\\cdot2x=x\\cos(x^2)$."
        },
        {
          "title": "A definite substitution",
          "problem": "Evaluate $\\int_0^2 2x(x^2+1)^2\\,dx$.",
          "steps": [
            "$u=x^2+1$, $du=2x\\,dx$.",
            "Bounds: $x=0\\to u=1$; $x=2\\to u=5$.",
            "Integral $=\\int_1^5 u^2\\,du=[u^3/3]_1^5=\\frac{125-1}{3}=\\frac{124}{3}$."
          ],
          "answer": "$\\frac{124}{3}$",
          "takeaway": "Changing bounds with the variable keeps the computation clean."
        },
        {
          "title": "Integration by parts",
          "problem": "Evaluate $\\int x e^x\\,dx$.",
          "steps": [
            "Choose $u=x$, $dv=e^x dx$; then $du=dx$, $v=e^x$.",
            "$\\int x e^x dx=x e^x-\\int e^x dx=x e^x-e^x+C$."
          ],
          "answer": "$xe^x-e^x+C$",
          "takeaway": "Parts swaps a hard integral for an easier one; pick u so it simplifies."
        },
        {
          "title": "An improper integral",
          "problem": "Evaluate $\\int_0^1 \\ln x\\,dx$ if it converges.",
          "steps": [
            "Near 0, $\\ln x\\to-\\infty$; write $\\lim_{a\\to0^+}\\int_a^1\\ln x\\,dx$.",
            "Antiderivative $x\\ln x-x$.",
            "At 1: $-1$. As $a\\to0^+$, $a\\ln a-a\\to0$.",
            "Result: $-1$."
          ],
          "answer": "$-1$",
          "takeaway": "The region below the x-axis is infinite in depth near 0 yet has finite signed area."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Forgetting $du$ or the outside constant",
          "why": "The chain rule in reverse needs the derivative of the inside.",
          "fix": "Explicitly write $u$ and $du$; if you have $x\\,dx$ and $du=2x\\,dx$, move the $\\frac12$ outside."
        },
        {
          "mistake": "Mixing old bounds with new variable",
          "why": "A definite integral in $u$ must use $u$-bounds.",
          "fix": "Either transform bounds or back-substitute to $x$ before evaluating."
        },
        {
          "mistake": "Sign error in integration by parts",
          "why": "The formula has a minus: $uv-\\int v\\,du$.",
          "fix": "Write the template explicitly before substituting; differentiate the final answer as a check."
        },
        {
          "mistake": "Treating $\\infty$ as a number",
          "why": "Improper integrals are limits.",
          "fix": "Write $\\lim_{b\\to\\infty}$ and evaluate the finite integral first."
        }
      ],
      "practice": {
        "generators": [
          "integral-usub",
          "integral-poly",
          "area-between"
        ],
        "interesting": [
          "ln-integral",
          "telescoping-sum",
          "ftc-chain-rule"
        ],
        "target": 8,
        "mastery": "Choose the right technique on 6 of 8 and show the substitution or parts setup."
      },
      "recap": [
        "u-substitution reverses the chain rule; change bounds for definite integrals.",
        "Integration by parts reverses the product rule: $\\int u\\,dv=uv-\\int v\\,du$.",
        "Improper integrals are limits; finite area can live over an infinite interval."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Calculus Vol. 1, Ch. 5.5–5.7",
          "note": "Substitution, parts and other techniques."
        },
        {
          "label": "Paul's Online Math Notes: Integration Techniques",
          "note": "Patterns and worked examples for choosing u and dv."
        }
      ],
      "tools": [
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Plot an integrand and its antiderivative to see slope/area relationships."
        }
      ]
    },
    {
      "id": "calc-integration-apps",
      "order": 9,
      "module": "calc-integrate",
      "title": "Slicing the world: area, volume, averages",
      "subtitle": "Turn geometry and physics into integrals",
      "minutes": 40,
      "level": "Core",
      "hook": "Integrals do more than measure area under a graph. Slice any accumulated quantity into thin pieces, write the piece's contribution, and add them up: areas between curves, volumes of solids, work, and averages all follow one template.",
      "objectives": [
        "Set up integrals for area between two curves using top minus bottom.",
        "Compute volumes by disks and washers around an axis.",
        "Use the slice–approximate–integrate method for cross-sections.",
        "Apply integrals to average values, displacement and simple work.",
        "Choose the variable of integration to simplify the setup."
      ],
      "sections": [
        {
          "kind": "procedure",
          "heading": "The universal slicing recipe",
          "body": "1. Draw the region/solid and choose the slice direction. 2. Approximate one thin slice: its $dV$ or $dA$ in terms of the variable and thickness. 3. Find intersection points for the limits. 4. Integrate. Always check dimensions and positivity.",
          "bullets": [
            "Area between curves: $\\int_a^b (\\text{top}-\\text{bottom})\\,dx$ or integrate in $y$ with right minus left.",
            "Disk around the x-axis: radius $R(x)=f(x)$, $V=\\pi\\int_a^b R(x)^2\\,dx$.",
            "Washer: outer radius $R$, inner radius $r$: $V=\\pi\\int_a^b (R^2-r^2)\\,dx$."
          ]
        },
        {
          "kind": "formula",
          "heading": "Volume by revolution and average value",
          "body": "When $y=f(x)\\ge0$ on $[a,b]$ is revolved around the x-axis, each vertical slice becomes a disk of radius $f(x)$ and thickness $dx$, so $dV=\\pi f(x)^2dx$. For rotation about a horizontal line $y=L$, the radius is $f(x)-L$. Average value is $\\frac{1}{b-a}\\int_a^b f(x)\\,dx$."
        },
        {
          "kind": "insight",
          "heading": "Same idea, different slices",
          "body": "Rotating around the y-axis with horizontal slices gives disks/washers in $y$; using vertical slices instead gives cylindrical shells $2\\pi x\\,f(x)\\,dx$ (a preview of multivariable slicing). Choose the direction that makes radii simple. Work = $\\int F(x)\\,dx$ when force varies with position; hydrostatic force and centers of mass use the same weighted-sum logic."
        },
        {
          "kind": "caution",
          "heading": "Radius, radius squared, and bounds",
          "body": "Forgetting to square the radius, forgetting the $\\pi$, or squaring the whole difference $(R-r)^2$ instead of $R^2-r^2$ are the classic volume errors. For area between curves, find intersection points first; using $x=0$ as a bound when curves cross there is only valid if the region truly starts there."
        }
      ],
      "animation": {
        "id": "solid-revolution",
        "note": "Add disks: each has area π(f(x))² and the stack converges to 8π."
      },
      "examples": [
        {
          "title": "Area between a line and a parabola",
          "problem": "Find the area bounded by $y=x$ and $y=x^2$.",
          "steps": [
            "Intersections: $x=x^2\\Rightarrow x=0,1$.",
            "For $0<x<1$, $x>x^2$, so top minus bottom is $x-x^2$.",
            "$\\int_0^1(x-x^2)\\,dx=[\\frac{x^2}{2}-\\frac{x^3}{3}]_0^1=\\frac16$."
          ],
          "answer": "$\\frac16$",
          "takeaway": "Always identify which curve is on top before subtracting."
        },
        {
          "title": "Volume of a solid of revolution",
          "problem": "Rotate $y=\\sqrt x$ on $[0,4]$ around the x-axis. Find the volume.",
          "steps": [
            "Disk radius $R(x)=\\sqrt x$, so area $\\pi x$.",
            "$V=\\pi\\int_0^4 x\\,dx=\\pi[\\frac{x^2}{2}]_0^4=8\\pi$."
          ],
          "answer": "$8\\pi\\approx25.13$",
          "takeaway": "The animation approximates this with disks; as n grows the sum tends to $8\\pi$."
        },
        {
          "title": "Average value of a quadratic",
          "problem": "Find the average value of $f(x)=x^2$ on $[0,3]$.",
          "steps": [
            "$\\frac{1}{3}\\int_0^3 x^2\\,dx=\\frac{1}{3}\\cdot\\frac{27}{3}=3$."
          ],
          "answer": "3",
          "takeaway": "The average height is 3 even though the function reaches 9 at the endpoint."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Forgetting π or squaring the radius",
          "why": "Disk volume is $\\pi R^2dx$, not $\\pi Rdx$ or $2\\pi Rdx$.",
          "fix": "Write $dV=\\pi R^2dx$ before integrating; check units (length³)."
        },
        {
          "mistake": "Reversing top and bottom",
          "why": "The integral gives a negative area.",
          "fix": "Test a sample x between intersection points to determine which curve is larger."
        },
        {
          "mistake": "Using washer formula $(R-r)^2$",
          "why": "The hole is a smaller disk, so subtract its area $\\pi r^2$: $dV=\\pi(R^2-r^2)dx$.",
          "fix": "Square radii separately before subtracting."
        },
        {
          "mistake": "Ignoring intersections",
          "why": "Limits are not always the given endpoints.",
          "fix": "Solve $f(x)=g(x)$ to find where the region starts and ends."
        }
      ],
      "practice": {
        "generators": [
          "area-between",
          "volume-revolution",
          "average-value"
        ],
        "interesting": [
          "snowball-volume",
          "river-pen",
          "circle-lens"
        ],
        "target": 8,
        "mastery": "Set up and evaluate 6 of 8 area/volume tasks correctly; units match."
      },
      "recap": [
        "Slice → approximate → integrate is the master template.",
        "Area = top − bottom; volume of disks = $\\pi\\int R^2$; washers subtract inner disks.",
        "Average value = integral divided by interval length."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Calculus Vol. 1, Ch. 6.1–6.2, 6.5",
          "note": "Areas between curves and volumes by slicing."
        },
        {
          "label": "Paul's Online Math Notes: Applications of Integrals",
          "note": "Area, volume and average value examples."
        }
      ],
      "tools": [
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Plot two curves and shade the region between them."
        }
      ]
    },
    {
      "id": "calc-series",
      "order": 10,
      "module": "calc-series-de",
      "title": "Taylor series: polynomials that impersonate functions",
      "subtitle": "Infinite sums, convergence tests and local polynomial approximations",
      "minutes": 45,
      "level": "Core",
      "hook": "Your calculator computes $\\sin(1)$ without a triangle. It adds finitely many terms of an infinite polynomial and bounds the error. Series turn hard functions into manageable sums — and reveal deep identities like $e^{i\\pi}=-1$.",
      "objectives": [
        "Distinguish sequences from series and compute partial sums.",
        "Sum geometric series and recognise telescoping series.",
        "Apply the divergence, ratio, alternating and simple comparison tests.",
        "Find Taylor/Maclaurin polynomials and coefficients.",
        "Estimate error with alternating-series bounds and radius intuition."
      ],
      "sections": [
        {
          "kind": "formula",
          "heading": "Geometric series & convergence vocabulary",
          "body": "For $|r|<1$, $\\sum_{n=0}^{\\infty}ar^n=\\frac{a}{1-r}$; if $|r|\\ge1$, the series diverges (unless $a=0$). A series converges when its partial sums $S_N$ approach a finite limit. The terms must go to zero — necessary, not sufficient.",
          "bullets": [
            "Divergence test: if $a_n\\not\\to0$, the series diverges.",
            "Telescoping: $\\sum_{n=1}^\\infty\\left(\\frac1n-\\frac1{n+1}\\right)=1$.",
            "p-series: $\\sum\\frac1{n^p}$ converges iff $p>1$."
          ]
        },
        {
          "kind": "procedure",
          "heading": "Choosing a convergence test",
          "body": "1. Does the term go to 0? If not, diverge. 2. Ratio test: if $\\lim|a_{n+1}/a_n|=L<1$ it converges absolutely; $L>1$ diverges; $L=1$ inconclusive. 3. Alternating series: if $|a_n|$ decreases to 0 and signs alternate, it converges and the first omitted term bounds the error. 4. Compare with a geometric or p-series for positive terms; test absolute convergence when signs are mixed."
        },
        {
          "kind": "formula",
          "heading": "Taylor / Maclaurin polynomials",
          "body": "$$P_n(x)=\\sum_{k=0}^n \\frac{f^{(k)}(a)}{k!}(x-a)^k$$ matches $f$'s value and first $n$ derivatives at $a$. For $a=0$ it is the Maclaurin polynomial. Key expansions: $e^x=\\sum x^n/n!$, $\\sin x=\\sum (-1)^k x^{2k+1}/(2k+1)!$, $\\cos x=\\sum (-1)^k x^{2k}/(2k)!$, $\\frac1{1-x}=\\sum x^n$ ($|x|<1$).",
          "bullets": [
            "Taylor's theorem: $f(x)=P_n(x)+R_n(x)$; the remainder $R_n$ measures the error.",
            "Alternating series error: $|f(x)-P_n(x)|\\le$ next omitted term's size when terms alternate and shrink.",
            "Radius of convergence is the half-width of x-values where the power series converges."
          ]
        },
        {
          "kind": "insight",
          "heading": "Local information determines global values",
          "body": "Derivatives at a single point determine the entire Taylor series. Near $a$ the polynomial is extraordinarily accurate; outside its radius of convergence the same formula can blow up (see $\\frac1{1-x}$ at $x=2$). Truncating at the right degree is how computers, physics and engineering do numerical calculus."
        },
        {
          "kind": "caution",
          "heading": "Series traps",
          "body": "$a_n\\to0$ does **not** imply convergence (harmonic series $\\sum1/n$ diverges). For geometric series with index starting at $n=1$, the first term is $ar$, not $a$. The ratio test returning 1 tells you nothing. And a Taylor polynomial centered at 0 may be useless far from 0 — shift the center or add terms."
        }
      ],
      "animation": {
        "id": "taylor-sine",
        "note": "Add odd terms and watch the accurate window around 0 grow."
      },
      "examples": [
        {
          "title": "A geometric sum",
          "problem": "Evaluate $\\sum_{n=0}^{\\infty}3(1/4)^n$.",
          "steps": [
            "First term $a=3$, ratio $r=1/4$, $|r|<1$.",
            "$S=\\frac{a}{1-r}=\\frac{3}{3/4}=4$."
          ],
          "answer": "4",
          "takeaway": "Check the ratio lies strictly between −1 and 1 before using a/(1−r)."
        },
        {
          "title": "Telescoping",
          "problem": "Evaluate $\\sum_{n=1}^{\\infty}\\frac{1}{n(n+1)}$.",
          "steps": [
            "Partial fractions: $\\frac1{n(n+1)}=\\frac1n-\\frac1{n+1}$.",
            "Partial sum $S_N=1-\\frac1{N+1}$.",
            "As $N\\to\\infty$, $S_N\\to1$."
          ],
          "answer": "1",
          "takeaway": "Write the first few terms to see the cancellation."
        },
        {
          "title": "Taylor coefficient",
          "problem": "Find the coefficient of $x^5$ in the Maclaurin series of $\\sin x$.",
          "steps": [
            "$\\sin x=x-\\frac{x^3}{3!}+\\frac{x^5}{5!}-\\cdots$.",
            "Coefficient $=1/120$."
          ],
          "answer": "$\\frac1{120}$",
          "takeaway": "Factorials grow fast, so high-degree terms are tiny near 0."
        },
        {
          "title": "Alternating-series error",
          "problem": "How many nonzero terms of the Maclaurin series of $\\sin x$ guarantee error below $0.001$ at $x=1$?",
          "steps": [
            "The terms at x=1 have sizes $1, 1/3!, 1/5!, 1/7!, \\ldots$ = $1, 1/6, 1/120, 1/5040,\\ldots$.",
            "They alternate and decrease to 0, so the error after keeping through $x^5/5!$ is at most the next omitted term $1/7! = 1/5040 \\approx 0.000198$.",
            "Since $0.000198<0.001$, three nonzero terms ($x, -x^3/6, x^5/120$) suffice.",
            "Keeping only two terms leaves error up to $1/120\\approx0.0083>0.001$."
          ],
          "answer": "3 nonzero terms (degree 5): $1-\\frac16+\\frac1{120}$",
          "takeaway": "For alternating decreasing terms, the error is at most the first omitted term."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Starting index off by one in geometric sums",
          "why": "$\\sum_{n=1}^\\infty ar^n$ has first term $ar$, not $a$.",
          "fix": "Write out the first two terms before applying $a/(1-r)$."
        },
        {
          "mistake": "Thinking $a_n\\to0$ means convergence",
          "why": "The harmonic series diverges despite terms tending to 0.",
          "fix": "Use an appropriate test; the divergence test only detects non-zero limits."
        },
        {
          "mistake": "Inverting the ratio test",
          "why": "Convergence when $L<1$, divergence when $L>1$.",
          "fix": "Remember geometric intuition: ratios smaller than 1 shrink terms fast enough."
        },
        {
          "mistake": "Forgetting factorials or alternating signs in Taylor coefficients",
          "why": "The general term has $f^{(k)}(a)/k!$.",
          "fix": "$\\sin x$ has only odd powers and alternating signs $(-1)^k$."
        }
      ],
      "practice": {
        "generators": [
          "series-geometric",
          "series-taylor-coeff",
          "series-convergence"
        ],
        "interesting": [
          "telescoping-sum",
          "taylor-sin-degree",
          "i-to-i"
        ],
        "target": 8,
        "mastery": "Solve 6 of 8 series tasks; identify geometric/telescoping/Taylor patterns quickly."
      },
      "recap": [
        "Geometric series sum to $a/(1-r)$ for $|r|<1$; terms→0 is necessary but not sufficient.",
        "Ratio/alternating/comparison tests decide convergence; Taylor polynomials approximate locally.",
        "Alternating-series error is bounded by the first omitted term."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Calculus Vol. 2, Ch. 5–6",
          "note": "Sequences, series, convergence tests and Taylor polynomials."
        },
        {
          "label": "3Blue1Brown, 'Essence of Calculus' Ch. 11",
          "note": "Taylor series visual intuition."
        }
      ],
      "tools": [
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Add higher terms of a Taylor polynomial as new expression lines and compare with sin x."
        },
        {
          "label": "Complex Lab",
          "href": "#/labs/complex",
          "note": "Bridge Taylor series and Euler's formula on the Argand plane."
        }
      ]
    },
    {
      "id": "calc-diffeq",
      "order": 11,
      "module": "calc-series-de",
      "title": "Differential equations: equations about change",
      "subtitle": "Separable models, slope fields and the logistic curve",
      "minutes": 40,
      "level": "Core",
      "hook": "Many laws of nature describe not where something is, but how fast it changes: cooling, population growth, compounding, radioactive decay. A differential equation is an equation whose unknown is a function, constrained by its derivative.",
      "objectives": [
        "Verify a proposed solution of a differential equation.",
        "Sketch and interpret a slope field.",
        "Solve separable equations with initial conditions.",
        "Model exponential growth/decay and logistic growth.",
        "Approximate solutions with Euler's method and understand equilibria."
      ],
      "sections": [
        {
          "kind": "concept",
          "heading": "Slope fields: the equation as a direction map",
          "body": "For $y'=F(t,y)$, each point $(t,y)$ carries a small segment of slope $F(t,y)$. A solution is a curve everywhere tangent to this field. You can read long-term behaviour — stable equilibria, thresholds, oscillations — directly from the arrows before solving anything."
        },
        {
          "kind": "procedure",
          "heading": "Separating variables",
          "body": "For $\\frac{dy}{dt}=g(t)h(y)$: 1. Separate $\\frac{dy}{h(y)}=g(t)\\,dt$. 2. Integrate both sides, including one constant $C$. 3. Solve for $y$ if possible. 4. Use the initial condition $y(t_0)=y_0$ to find $C$. 5. Check the domain and any equilibrium solutions lost when dividing by $h(y)$.",
          "bullets": [
            "Linear growth/decay: $y'=ky\\Rightarrow y(t)=y(0)e^{kt}$.",
            "Newton cooling: $T'= -k(T-T_{\\text{room}})$ gives exponential approach to room temperature.",
            "Logistic: $y'=ry(1-y/K)$ has equilibria $0$ (unstable) and $K$ (stable) for $r>0$; solution $y=\\frac{K}{1+Ae^{-rt}}$."
          ]
        },
        {
          "kind": "formula",
          "heading": "Euler's method",
          "body": "Starting from $(t_0,y_0)$, step along the tangent: $y_{n+1}=y_n+h\\,F(t_n,y_n)$ with $t_{n+1}=t_n+h$. Smaller steps give better approximations; the error is second-order in $h$. Slope-field arrows are essentially infinitely many tiny Euler steps."
        },
        {
          "kind": "insight",
          "heading": "Equilibria and stability",
          "body": "An equilibrium is a constant solution where $y'=0$. In the logistic animation, below $y=1$ the slope is positive and above $y=1$ it is negative, so solutions are drawn toward the carrying capacity. At $y=0$, slopes push nearby positive solutions away — unstable. Stability is about signs just left and right of the equilibrium."
        },
        {
          "kind": "caution",
          "heading": "Don't lose equilibrium solutions",
          "body": "Dividing by $h(y)$ assumes $h(y)\\ne0$. If $h(y_0)=0$, then $y\\equiv y_0$ is a constant solution and often the one matching your initial condition. Also keep track of signs in cooling: $T-T_{\\text{room}}$ can be negative; write $-k(T-T_r)$ carefully."
        }
      ],
      "animation": {
        "id": "slope-field",
        "note": "Change y₀ and watch solutions converge to, or fall toward, y = 1."
      },
      "examples": [
        {
          "title": "Exponential growth with initial condition",
          "problem": "Solve $y'=3y$ with $y(0)=2$.",
          "steps": [
            "Separate: $\\frac{dy}{y}=3\\,dt$.",
            "Integrate: $\\ln|y|=3t+C\\Rightarrow y=Ae^{3t}$.",
            "At $t=0$, $y=2$, so $A=2$.",
            "$y(t)=2e^{3t}$."
          ],
          "answer": "$y(t)=2e^{3t}$",
          "takeaway": "The constant of integration is determined by the initial value."
        },
        {
          "title": "Logistic equilibrium",
          "problem": "For $y'=y(1-y)$, find the equilibria and classify their stability.",
          "steps": [
            "Set $y(1-y)=0$: $y=0$ or $y=1$.",
            "Just below 1, y'>0; just above 1, y'<0 → stable.",
            "Near 0 (positive side), y'>0 pushes away → unstable."
          ],
          "answer": "y=0 unstable, y=1 stable",
          "takeaway": "Sign of y' on either side tells the stability without solving."
        },
        {
          "title": "One Euler step",
          "problem": "Use Euler's method with $h=0.1$ to approximate $y(0.1)$ for $y'=y(1-y)$, $y(0)=0.2$.",
          "steps": [
            "$F(0,0.2)=0.2(0.8)=0.16$.",
            "$y_1=0.2+0.1(0.16)=0.216$."
          ],
          "answer": "$y(0.1)\\approx0.216$",
          "takeaway": "Euler follows the tangent line for a short step; smaller h reduces error."
        },
        {
          "title": "Cooling model",
          "problem": "A cup of coffee cools according to $T'=-k(T-20)$ with $T(0)=90$. Write its solution.",
          "steps": [
            "$T-20=Ae^{-kt}$; at $t=0$, $70=A$.",
            "$T(t)=20+70e^{-kt}$."
          ],
          "answer": "$T(t)=20+70e^{-kt}$",
          "takeaway": "The room temperature 20 is the shifted equilibrium — the exponential decays toward it."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Forgetting the constant / applying initial condition too late",
          "why": "The general solution has a free constant that the initial condition fixes.",
          "fix": "Solve generally, then plug $t_0,y_0$ to determine $C/A$ before answering."
        },
        {
          "mistake": "Mis-separating signs in cooling",
          "why": "Writing $T'=-kT$ when the model is $T'=-k(T-T_r)$ ignores the shifted equilibrium.",
          "fix": "Set $u=T-T_r$; then $u'=-ku$ — a clean exponential decay to 0."
        },
        {
          "mistake": "Losing constant solutions",
          "why": "Dividing by $y$ assumes $y\\ne0$.",
          "fix": "Check $y=0$ (or other zeros of $h$) separately as an equilibrium solution."
        },
        {
          "mistake": "Overshooting Euler's method",
          "why": "Euler's method is only first-order; big steps drift.",
          "fix": "Halve h and compare; use smaller steps near rapid change."
        }
      ],
      "practice": {
        "generators": [
          "diffeq-growth",
          "diffeq-separable"
        ],
        "interesting": [
          "cooling-coffee"
        ],
        "target": 8,
        "mastery": "Solve 6 of 8 separable/initial-value tasks and classify an equilibrium."
      },
      "recap": [
        "Slope fields turn a differential equation into arrows showing solution flow.",
        "Separable equations integrate both sides; initial conditions fix the constant.",
        "Exponential growth/decay and logistic models are the core examples; Euler's method steps along tangents."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Calculus Vol. 2, Ch. 4",
          "note": "Differential equations, direction fields and numerical methods."
        },
        {
          "label": "Paul's Online Math Notes: Differential Equations",
          "note": "Separable equations and modelling examples."
        }
      ],
      "tools": [
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Plot families of solution curves by varying the slider for the initial constant."
        }
      ]
    },
    {
      "id": "calc-capstone",
      "order": 12,
      "module": "calc-series-de",
      "title": "Calculus capstone: choose the right tool",
      "subtitle": "Mixed problems that combine limits, derivatives, integrals and series",
      "minutes": 35,
      "level": "Challenge",
      "hook": "Real questions rarely say 'use the chain rule'. They arrive as a shape, a rate or a sum, and you choose the representation. This capstone mixes all the tools — and connects calculus to the rest of the math studio.",
      "objectives": [
        "Choose between derivative, integral and series approaches for unfamiliar problems.",
        "Combine algebraic manipulation with calculus cleanly.",
        "Use estimation, symmetry and dimensional checks to catch errors.",
        "Explain a solution in words and connect it to a visual or geometric model.",
        "Identify when a problem is really about an invariant or a rate."
      ],
      "sections": [
        {
          "kind": "procedure",
          "heading": "A five-step attack for mixed problems",
          "body": "1. Restate what is given and what is asked (quantities, units, variable). 2. Name the object: function, relation, accumulation, series, differential equation. 3. Choose a representation — graph, formula, small cases, symmetry. 4. Execute the calculus with one new step per line and check units/sign/magnitude. 5. Reflect: does the answer make sense at endpoints and special cases?"
        },
        {
          "kind": "concept",
          "heading": "Three lenses on one idea",
          "body": "A derivative is a local ratio; an integral is a global accumulation; a Taylor series is a local polynomial model. Most hard problems are asking you to switch lenses: recognising that a limit is a derivative, that a sum is an integral, or that an integral equation differentiates into a differential equation. The animation gallery is a map of these switches."
        },
        {
          "kind": "insight",
          "heading": "The studio connects",
          "body": "Calculus is one room in a larger building. Complex numbers turn rotations into exponentials and waves into phasors (Complex Lab). Numerical and geometric structure appears in graph theory (Graph Lab), triangle centres and curves (Geometry Lab), and linear transformations (Transform Lab). Quaternions extend rotations to 3D, and series reappear as Euler's formula $e^{i\\theta}=\\cos\\theta+i\\sin\\theta$."
        },
        {
          "kind": "caution",
          "heading": "Top ten error sources",
          "body": "Algebra slips in fractions and signs; forgetting the chain rule; mixing bounds; dropping $+C$; confusing average with instantaneous; assuming $f'=0$ means extremum; forgetting radius squared in disks; index off by one in geometric series; ignoring domain/absolute values; and never doing a sanity check. Slow down at those exact junctions."
        },
        {
          "kind": "history",
          "heading": "From Newton's plague years to modern simulation",
          "body": "Calculus grew from motion, optics and gravitation in the 1660s–1680s, then powered Euler, Lagrange and Fourier's analysis of everything from planets to heat. Today the same ideas live inside numerical solvers, graphics, machine learning and physics engines — each using the same derivative/integral/series triangle."
        }
      ],
      "animation": {
        "id": "ftc-sweep",
        "note": "Revisit the FTC as a capstone synthesis: local height ↔ global area."
      },
      "examples": [
        {
          "title": "Minimise x^x",
          "problem": "For $x>0$, find the minimum of $f(x)=x^x$.",
          "steps": [
            "Write $f=e^{x\\ln x}$.",
            "$f'=x^x(\\ln x+1)=0\\Rightarrow x=e^{-1}$.",
            "$f''>0$ at $e^{-1}$ (or sign change −→+), so this is a minimum.",
            "Minimum value $(e^{-1})^{e^{-1}}=e^{-1/e}$."
          ],
          "answer": "at $x=1/e$, minimum $e^{-1/e}$",
          "takeaway": "Logarithmic differentiation turns a variable base/exponent into an easy derivative."
        },
        {
          "title": "Choose the lens: a mixed limit",
          "problem": "Evaluate $\\lim_{x\\to0}\\frac{e^{2x}-1}{x}$.",
          "steps": [
            "Recognize the derivative of $e^{2x}$ at 0: $\\frac{d}{dx}e^{2x}\\big|_0=2$.",
            "Or by series: $e^{2x}=1+2x+\\frac{(2x)^2}{2}+\\cdots$, so the quotient is $2+2x+\\cdots\\to2$."
          ],
          "answer": "2",
          "takeaway": "A limit that looks algebraic is often a derivative or the first Taylor term in disguise."
        },
        {
          "title": "A combined accumulation problem",
          "problem": "If $A(x)=\\int_0^{x^2}\\sin(t^2)\\,dt$, find $A'(1)$.",
          "steps": [
            "FTC + chain rule: $A'(x)=\\sin((x^2)^2)\\cdot2x=2x\\sin(x^4)$.",
            "At $x=1$: $2\\sin(1)$."
          ],
          "answer": "$2\\sin1$",
          "takeaway": "Variable upper limit ⇒ chain rule; evaluate at the point only after differentiating."
        },
        {
          "title": "Series meets complex numbers",
          "problem": "Use the Maclaurin series of $e^{i\\theta}$ to explain why $e^{i\\pi}=-1$.",
          "steps": [
            "$e^{i\\theta}=\\sum\\frac{(i\\theta)^n}{n!}$.",
            "Powers of $i$ cycle $1,i,-1,-i$: real terms form $\\cos\\theta$, imaginary terms form $i\\sin\\theta$.",
            "At $\\theta=\\pi$: $\\cos\\pi+i\\sin\\pi=-1$."
          ],
          "answer": "$e^{i\\pi}=-1$",
          "takeaway": "Two apparently separate worlds — exponentials and waves — are the same series."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Choosing the tool by habit rather than structure",
          "why": "A derivative problem disguised as a limit can waste time with algebraic expansion.",
          "fix": "Ask: is this asking for a rate, a total, or a local approximation? Match the lens to the question."
        },
        {
          "mistake": "Not checking the domain or endpoint",
          "why": "Optimization and improper integrals can hinge on endpoint behaviour.",
          "fix": "List domain/endpoints before differentiating or integrating; test signs."
        },
        {
          "mistake": "Dropping units and reasonableness checks",
          "why": "A sign or factor-of-two error survives algebra but fails dimensional analysis.",
          "fix": "Carry units through related-rates/volume problems and compare magnitudes at a simple point."
        },
        {
          "mistake": "Stopping at a formula without interpretation",
          "why": "Exams and real problems ask for meaning: max/min, when, how much, why.",
          "fix": "Finish with a sentence linking the answer back to the question and a sketch."
        }
      ],
      "practice": {
        "generators": [
          "limit-lhopital",
          "deriv-chain",
          "integral-usub",
          "area-between",
          "series-taylor-coeff",
          "diffeq-separable",
          "optimize-rect",
          "related-circle"
        ],
        "interesting": [
          "ladder-slide",
          "river-pen",
          "x-x-derivative",
          "ln-integral",
          "telescoping-sum",
          "taylor-sin-degree",
          "ftc-chain-rule",
          "i-to-i"
        ],
        "target": 10,
        "mastery": "Solve 7 of 10 mixed problems across at least four different chapters."
      },
      "recap": [
        "Match the question (rate, total, local model) to derivative, integral or series.",
        "Sanity-check signs, units, endpoints and special values.",
        "Calculus connects to complex numbers, geometry, graphs and differential equations across the studio."
      ],
      "furtherReading": [
        {
          "label": "MIT OCW 18.01 / 18.02",
          "note": "Full university calculus sequences with problem sets."
        },
        {
          "label": "Putnam archive",
          "note": "Advanced mixed problems with elegant solutions."
        },
        {
          "label": "3Blue1Brown, 'Essence of Calculus'",
          "note": "Whole-course visual synthesis."
        }
      ],
      "tools": [
        {
          "label": "Marathon Arena",
          "href": "#/marathons",
          "note": "Timed mixed algorithm practice for speed and accuracy."
        },
        {
          "label": "Exam Hall",
          "href": "#/exams",
          "note": "Apply the course under timed mock-paper conditions."
        }
      ]
    }
  ]
};
export default CALCULUS_COURSE;
