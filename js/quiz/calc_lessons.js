/* Auto-generated deep-dive lesson objects matching js/quiz/calculus.js unit.lesson shape.
 * Merge into CALC_UNITS[].lesson or render alongside the existing tight lessons.
 * Source: aux/newversion/course/calculus_course.json (12 worked-example lessons).
 */
export const CALC_UNIT_LESSON_ENHANCEMENTS = {
  "limits": {
    "title": "Limits: the art of getting close",
    "intro": "Zeno's arrow seems impossible: at every instant it is somewhere, yet motion happens. Calculus begins by refusing to evaluate a changing quantity at a single frozen instant and asking **where it is heading** instead.",
    "bigIdeas": [
      "Explain a limit as a two-sided approach, not a value at a point.",
      "Evaluate algebraic limits by factoring, conjugates and limit laws.",
      "Recognise indeterminate forms such as 0/0 and know they require more work.",
      "Use the special limits $\\frac{\\sin x}{x}\\to1$ and $(1+\\frac1x)^x\\to e$ correctly.",
      "Connect one-sided limits, continuity and the Intermediate Value Theorem."
    ],
    "formulas": [
      "$\\lim_{x\\to a}\\frac{f(x)}{g(x)}=\\frac{L}{M}$ when $M\\ne0$",
      "$\\lim_{x\\to0}\\frac{\\sin x}{x}=1$ (radians)",
      "$\\lim_{x\\to\\infty}(1+\\frac1x)^x=e$",
      "$f$ continuous at $a$ $\\iff$ $\\lim_{x\\to a}f(x)=f(a)$"
    ],
    "example": {
      "title": "A removable hole",
      "steps": [
        "Evaluate $\\lim_{x\\to3}\\frac{x^2-9}{x-3}$.",
        "Substitution gives $0/0$ — indeterminate.",
        "Factor: $x^2-9=(x-3)(x+3)$.",
        "For $x\\ne3$, the fraction is $x+3$.",
        "Now substitute: $3+3=6$.",
        "Answer: 6"
      ]
    },
    "pitfalls": [
      "Substituting and declaring 'undefined' or DNE — If the form is $0/0$, try factoring, a conjugate, or a common denominator. DNE is reserved for genuine mismatch (e.g. jump or different infinities).",
      "Cancelling across a plus sign — $\\frac{x+3}{x}$ cannot be simplified to $3$; $x$ divides only the first term. Write $\\frac{x+3}{x}=1+\\frac3x$ instead.",
      "Forgetting radians in $\\sin x/x$ — Convert degrees to radians first: $\\sin x^\\circ=\\sin(\\frac{\\pi}{180}x)$; its small-angle limit is $\\pi/180$, not 1."
    ],
    "animations": [
      "limit-approach"
    ],
    "deepDiveLessons": [
      "calc-limits"
    ]
  },
  "derivatives": {
    "title": "Derivatives: change you can see",
    "intro": "Your car's speedometer never divides by zero — yet it reports speed *right now*. The derivative is the rigorous version of that magic trick: average rates over ever-shorter intervals, then take the limit.",
    "bigIdeas": [
      "Define the derivative as the limit of a difference quotient.",
      "Interpret $f'(a)$ as instantaneous rate and as tangent slope.",
      "Compute derivatives from the definition and with basic rules.",
      "Write the tangent line and use it for linear approximation.",
      "Explain why differentiability implies continuity but not conversely."
    ],
    "formulas": [
      "Leibniz: $\\frac{dy}{dx}$ or $\\frac{df}{dx}$ suggests a ratio of tiny changes.",
      "Prime: $f'(x)$, $y'$, $s'(t)$ for time rates.",
      "Tangent line at $a$: $y=f(a)+f'(a)(x-a)$.",
      "Linear approximation: $f(a+h)\\approx f(a)+f'(a)h$ for small $h$.",
      "Power: $\\frac{d}{dx}x^n=nx^{n-1}$.",
      "Product: $(fg)'=f'g+fg'$ — both terms matter.",
      "Quotient: $\\left(\\frac fg\\right)'=\\frac{f'g-fg'}{g^2}$ — numerator order matters.",
      "Chain: $\\frac{d}{dx}f(g(x))=f'(g(x))\\,g'(x)$.",
      "Trig/exp/log: $(\\sin x)'=\\cos x$, $(\\cos x)'=-\\sin x$, $(e^x)'=e^x$, $(\\ln x)'=\\frac1x$."
    ],
    "example": {
      "title": "Derivative from the definition",
      "steps": [
        "Use the limit definition to differentiate $f(x)=x^2$ at $x=3$.",
        "$f(3+h)-f(3)=(9+6h+h^2)-9=6h+h^2$.",
        "Divide by $h$: $6+h$ for $h\\ne0$.",
        "Let $h\\to0$: the limit is 6.",
        "Answer: $f'(3)=6$"
      ]
    },
    "pitfalls": [
      "Using the average rate instead of the limit — For instantaneous rate, simplify the quotient first, then take the limit as $h\\to0$.",
      "Treating a derivative as a fraction of finished numbers — In the chain rule or separable differential equations it behaves like a fraction because of the chain rule theorem — justify it, don't assume it.",
      "Confusing $f(a)$ with $f'(a)$ — Write the point and slope explicitly before assembling $y-f(a)=f'(a)(x-a)$.",
      "Using $(fg)'=f'g'$ — Write the product rule explicitly and verify with $x\\cdot x$ or $x^2\\sin x$.",
      "Forgetting the inner derivative (chain rule) — Name the inside $u=g(x)$, write $f'(u)\\cdot u'$, then substitute back.",
      "Reversing the quotient numerator — Use $u'v-uv'$ with $u$ on top; check with a simple function like $1/x$: derivative should be negative."
    ],
    "animations": [
      "secant-to-tangent",
      "chain-reaction"
    ],
    "deepDiveLessons": [
      "calc-derivatives",
      "calc-rules"
    ]
  },
  "applications": {
    "title": "Optimization, related rates & motion",
    "intro": "How fast is a shadow lengthening? What rectangle gives the largest garden for 100 m of fence? Calculus answers practical questions by translating words into a function or an equation linking rates.",
    "bigIdeas": [
      "Use position, velocity and acceleration derivatives with correct units.",
      "Set up and solve related-rates problems via the chain rule in time.",
      "Solve optimization problems using constraints and derivative tests.",
      "Check endpoints, domain restrictions and reasonableness of answers.",
      "Recognise when an approximation or L'Hôpital's rule is appropriate."
    ],
    "formulas": [
      "Constant acceleration: $v=v_0+at$, $s=s_0+v_0t+\\frac12at^2$.",
      "Max/min on a closed interval: check critical points and endpoints.",
      "Second derivative test: $f''>0$ local min, $f''<0$ local max.",
      "Concave up when $f''>0$ (tangents turn upwards); concave down when $f''<0$.",
      "Point of inflection where concavity changes (provided $f''$ changes sign).",
      "Mean Value Theorem: if $f$ is continuous on $[a,b]$ and differentiable on $(a,b)$, some $c$ has $f'(c)=\\frac{f(b)-f(a)}{b-a}$.",
      "Rolle's theorem is the special case $f(a)=f(b)$."
    ],
    "example": {
      "title": "Ladder sliding down a wall",
      "steps": [
        "A 5 m ladder leans against a wall. The bottom slides away at 2 m/s. When the bottom is 3 m from the wall, how fast is the top sliding down?",
        "Let $x$ and $y$ be the distances from the corner: $x^2+y^2=25$.",
        "At $x=3$: $9+y^2=25\\Rightarrow y=4$ (positive).",
        "Differentiate in time: $2x\\frac{dx}{dt}+2y\\frac{dy}{dt}=0$.",
        "$\\frac{dy}{dt}=-\\frac{x}{y}\\frac{dx}{dt}=-\\frac34\\cdot2=-\\frac32$ m/s. Speed is $\\frac32$ m/s downward.",
        "Answer: $\\frac32$ m/s"
      ]
    },
    "pitfalls": [
      "Treating a time-varying quantity as a constant — Differentiate every variable with respect to $t$: $\\frac{dA}{dt}=2\\pi r\\frac{dr}{dt}$.",
      "Optimizing without using the constraint — Use the constraint to eliminate one variable and state the domain before differentiating.",
      "Skipping endpoint checks — Compare all critical points and both endpoints before declaring the answer.",
      "Assuming $f'(c)=0$ means an extremum — Check the sign change of $f'$ across $c$.",
      "Calling every $f''=0$ point an inflection — Verify $f''$ changes sign; $x^4$ has $f''(0)=0$ but stays concave up.",
      "Combining intervals across a discontinuity — Split at vertical asymptotes and holes before writing increasing/decreasing intervals."
    ],
    "animations": [
      "related-rates-ripple",
      "derivative-walk"
    ],
    "deepDiveLessons": [
      "calc-applications",
      "calc-curve-analysis"
    ]
  },
  "integrals": {
    "title": "Integrals: accumulation from pieces",
    "intro": "How do you measure a curved region whose boundary you cannot tile with rectangles? Approximate with many thin rectangles, then let the number of slices go to infinity. The limit is the definite integral.",
    "bigIdeas": [
      "Interpret a definite integral as signed area and as a limit of Riemann sums.",
      "Read and write summation notation.",
      "Estimate integrals with left, right and midpoint sums.",
      "Find basic antiderivatives and check them by differentiation.",
      "Use properties of definite integrals (splitting, linearity, order)."
    ],
    "formulas": [
      "Linearity: $\\int(f+g)=\\int f+\\int g$ and $\\int cf=c\\int f$.",
      "Split: $\\int_a^b f+\\int_b^c f=\\int_a^c f$.",
      "Reverse bounds flip sign: $\\int_b^a f=-\\int_a^b f$; equal bounds give 0.",
      "Area below the axis contributes a negative signed integral.",
      "The derivative of accumulated area equals the height of the curve.",
      "Evaluation turns an infinite limit into evaluating an antiderivative at two endpoints.",
      "With a variable upper limit $g(x)$: $\\frac{d}{dx}\\int_a^{g(x)}f(t)\\,dt=f(g(x))\\,g'(x)$."
    ],
    "example": {
      "title": "A polynomial area",
      "steps": [
        "Evaluate $\\int_0^3 (0.4x^2+0.8)\\,dx$.",
        "Antiderivative: $0.4\\frac{x^3}{3}+0.8x$.",
        "At 3: $0.4\\cdot9+2.4=6$; at 0: 0.",
        "Result: $6$.",
        "Answer: 6"
      ]
    },
    "pitfalls": [
      "Forgetting $+C$ on indefinite integrals — Write $+C$ unless you are evaluating a definite integral (where it cancels).",
      "Confusing integration with differentiation — $\\int x^2\\,dx=\\frac{x^3}{3}+C$, not $2x$; always differentiate your candidate to verify.",
      "Ignoring signed area below the axis — If the graph dips below the x-axis, the integral subtracts that region; use symmetry or split the interval for geometric area.",
      "Using the wrong bounds or variable — $\\int_0^1 t^2\\,dt$ is fine; $\\int_0^1 x^2\\,dt$ has an extra $x$ that is constant in $t$.",
      "Forgetting the chain rule in variable upper limits — Use $f(g(x))\\,g'(x)$; write the inner derivative explicitly.",
      "Treating $A(x)$ as if it were $f(x)$ — Plot or inspect both: $A'=f$, not $A=f$."
    ],
    "animations": [
      "riemann-sums",
      "ftc-sweep"
    ],
    "deepDiveLessons": [
      "calc-integrals",
      "calc-ftc"
    ]
  },
  "techniques": {
    "title": "Integration techniques: substitution & parts",
    "intro": "Not every integrand announces its antiderivative. Two pattern-recognition tools — u-substitution and integration by parts — handle most of first-year calculus by recognizing a derivative that is already hiding inside.",
    "bigIdeas": [
      "Choose and apply u-substitution, including changing bounds for definite integrals.",
      "Use integration by parts and choose $u$ and $dv$ strategically.",
      "Handle basic trigonometric integrals with identities.",
      "Recognize improper integrals and interpret convergence.",
      "Decide which technique fits an integrand instead of guessing."
    ],
    "formulas": [
      "$\\int f(g(x))g'(x)\\,dx=\\int f(u)\\,du$ with $u=g(x)$",
      "$\\int_a^b f(g(x))g'(x)\\,dx=\\int_{g(a)}^{g(b)} f(u)\\,du$",
      "$\\int u\\,dv=uv-\\int v\\,du$",
      "$\\int_0^1\\ln x\\,dx=-1$ (improper, convergent)",
      "$\\int_1^\\infty x^{-p}dx$ converges iff $p>1$"
    ],
    "example": {
      "title": "Substitution with a constant factor",
      "steps": [
        "Evaluate $\\int x\\cos(x^2)\\,dx$.",
        "Let $u=x^2$, so $du=2x\\,dx$ and $x\\,dx=\\frac12 du$.",
        "Integral becomes $\\frac12\\int\\cos u\\,du=\\frac12\\sin u+C$.",
        "Back-substitute: $\\frac12\\sin(x^2)+C$.",
        "Answer: $\\frac12\\sin(x^2)+C$"
      ]
    },
    "pitfalls": [
      "Forgetting $du$ or the outside constant — Explicitly write $u$ and $du$; if you have $x\\,dx$ and $du=2x\\,dx$, move the $\\frac12$ outside.",
      "Mixing old bounds with new variable — Either transform bounds or back-substitute to $x$ before evaluating.",
      "Sign error in integration by parts — Write the template explicitly before substituting; differentiate the final answer as a check.",
      "Treating $\\infty$ as a number — Write $\\lim_{b\\to\\infty}$ and evaluate the finite integral first.",
      "Forgetting π or squaring the radius — Write $dV=\\pi R^2dx$ before integrating; check units (length³).",
      "Reversing top and bottom — Test a sample x between intersection points to determine which curve is larger."
    ],
    "animations": [
      "chain-reaction",
      "solid-revolution"
    ],
    "deepDiveLessons": [
      "calc-techniques",
      "calc-integration-apps"
    ]
  },
  "series": {
    "title": "Taylor series: polynomials that impersonate functions",
    "intro": "Your calculator computes $\\sin(1)$ without a triangle. It adds finitely many terms of an infinite polynomial and bounds the error. Series turn hard functions into manageable sums — and reveal deep identities like $e^{i\\pi}=-1$.",
    "bigIdeas": [
      "Distinguish sequences from series and compute partial sums.",
      "Sum geometric series and recognise telescoping series.",
      "Apply the divergence, ratio, alternating and simple comparison tests.",
      "Find Taylor/Maclaurin polynomials and coefficients.",
      "Estimate error with alternating-series bounds and radius intuition."
    ],
    "formulas": [
      "Divergence test: if $a_n\\not\\to0$, the series diverges.",
      "Telescoping: $\\sum_{n=1}^\\infty\\left(\\frac1n-\\frac1{n+1}\\right)=1$.",
      "p-series: $\\sum\\frac1{n^p}$ converges iff $p>1$.",
      "Taylor's theorem: $f(x)=P_n(x)+R_n(x)$; the remainder $R_n$ measures the error.",
      "Alternating series error: $|f(x)-P_n(x)|\\le$ next omitted term's size when terms alternate and shrink.",
      "Radius of convergence is the half-width of x-values where the power series converges."
    ],
    "example": {
      "title": "A geometric sum",
      "steps": [
        "Evaluate $\\sum_{n=0}^{\\infty}3(1/4)^n$.",
        "First term $a=3$, ratio $r=1/4$, $|r|<1$.",
        "$S=\\frac{a}{1-r}=\\frac{3}{3/4}=4$.",
        "Answer: 4"
      ]
    },
    "pitfalls": [
      "Starting index off by one in geometric sums — Write out the first two terms before applying $a/(1-r)$.",
      "Thinking $a_n\\to0$ means convergence — Use an appropriate test; the divergence test only detects non-zero limits.",
      "Inverting the ratio test — Remember geometric intuition: ratios smaller than 1 shrink terms fast enough.",
      "Forgetting factorials or alternating signs in Taylor coefficients — $\\sin x$ has only odd powers and alternating signs $(-1)^k$."
    ],
    "animations": [
      "taylor-sine"
    ],
    "deepDiveLessons": [
      "calc-series"
    ]
  },
  "odes": {
    "title": "Differential equations: equations about change",
    "intro": "Many laws of nature describe not where something is, but how fast it changes: cooling, population growth, compounding, radioactive decay. A differential equation is an equation whose unknown is a function, constrained by its derivative.",
    "bigIdeas": [
      "Verify a proposed solution of a differential equation.",
      "Sketch and interpret a slope field.",
      "Solve separable equations with initial conditions.",
      "Model exponential growth/decay and logistic growth.",
      "Approximate solutions with Euler's method and understand equilibria."
    ],
    "formulas": [
      "$y'=ky \\implies y(t)=y(0)e^{kt}$",
      "$T'=-k(T-T_{\\text{room}})$: shifted exponential decay",
      "Logistic: $y'=ry(1-y/K)$ has stable equilibrium $y=K$",
      "Separable: $\\frac{dy}{h(y)}=g(t)\\,dt$",
      "Euler step: $y_{n+1}=y_n+h\\,F(t_n,y_n)$"
    ],
    "example": {
      "title": "Exponential growth with initial condition",
      "steps": [
        "Solve $y'=3y$ with $y(0)=2$.",
        "Separate: $\\frac{dy}{y}=3\\,dt$.",
        "Integrate: $\\ln|y|=3t+C\\Rightarrow y=Ae^{3t}$.",
        "At $t=0$, $y=2$, so $A=2$.",
        "$y(t)=2e^{3t}$.",
        "Answer: $y(t)=2e^{3t}$"
      ]
    },
    "pitfalls": [
      "Forgetting the constant / applying initial condition too late — Solve generally, then plug $t_0,y_0$ to determine $C/A$ before answering.",
      "Mis-separating signs in cooling — Set $u=T-T_r$; then $u'=-ku$ — a clean exponential decay to 0.",
      "Losing constant solutions — Check $y=0$ (or other zeros of $h$) separately as an equilibrium solution.",
      "Overshooting Euler's method — Halve h and compare; use smaller steps near rapid change."
    ],
    "animations": [
      "slope-field"
    ],
    "deepDiveLessons": [
      "calc-diffeq"
    ]
  }
};

export default CALC_UNIT_LESSON_ENHANCEMENTS;
