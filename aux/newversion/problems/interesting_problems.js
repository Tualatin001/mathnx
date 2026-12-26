// Auto-generated from interesting_problems.json — mixed non-routine problem bank.
export const INTERESTING_PROBLEMS = {
  "version": 1,
  "source": "Original MathNX auxiliary bank — worked problems inspired by classic calculus/olympiad/visual traditions; MATH dataset only for the separate exams_extra paper.",
  "problems": [
    {
      "id": "ladder-slide",
      "title": "The sliding ladder",
      "topic": "Calculus",
      "skill": "Related rates · Pythagoras",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "A 5 m ladder leans against a vertical wall. Its foot slides away from the wall at $2$ m/s. When the foot is $3$ m from the wall, how fast is the top sliding down? Give the speed in m/s.",
      "hints": [
        "Draw the ladder at one instant: let $x$ be the foot's distance from the wall and $y$ the top's height. Write $x^2+y^2=5^2$.",
        "At $x=3$, Pythagoras gives $y=4$.",
        "Differentiate the relation with respect to time $t$: $2x\\frac{dx}{dt}+2y\\frac{dy}{dt}=0$. Solve for the speed $|dy/dt|$."
      ],
      "display": "3/2 m/s = 1.5 m/s",
      "solution": "Let $x$ be the distance of the foot from the wall and $y$ the height of the top. Then $x^2+y^2=25$ at every instant. Differentiating in $t$: $2x\\frac{dx}{dt}+2y\\frac{dy}{dt}=0$, so $\\frac{dy}{dt}=-\\frac{x}{y}\\frac{dx}{dt}$. At the snapshot $x=3$, $y=\\sqrt{25-9}=4$, and $dx/dt=2$. Thus $\\frac{dy}{dt}=-\\frac34\\cdot2=-\\frac32$ m/s: the top moves downward at $\\frac32$ m/s, so its speed is $1.5$ m/s.",
      "insight": "The ratio of speeds is the ratio of the other sides: a steep ladder moves its top faster than its foot when $y<x$, slower when $y>x$.",
      "tags": [
        "calculus",
        "related-rates",
        "geometry"
      ],
      "animation": "related-rates-ripple",
      "answer": 1.5,
      "mistakes": [
        {
          "value": 2.6667,
          "label": "Inverted ratio",
          "feedback": "You used $dy/dt=-(y/x)\\,dx/dt$. Differentiate $x^2+y^2=25$ again: the coefficient of $dy/dt$ is $2y$, so $dy/dt=-(x/y)\\,dx/dt$.",
          "hint": "Solve $2x\\,x'+2y\\,y'=0$ for $y'$ carefully."
        },
        {
          "value": 2,
          "label": "Copied dx/dt as the answer",
          "feedback": "The foot moves at 2 m/s, but the top moves at a different rate determined by the angle of the ladder.",
          "hint": "Use the differentiated relation to find $dy/dt$; don't stop at the given rate."
        },
        {
          "value": 0.75,
          "label": "Lost a factor",
          "feedback": "Check the arithmetic: $(x/y)\\cdot dx/dt=(3/4)\\cdot 2=3/2$, not 3/4.",
          "hint": "Substitute $x=3$, $y=4$, $dx/dt=2$ into $|dy/dt|=(x/y)\\,dx/dt$."
        }
      ]
    },
    {
      "id": "river-pen",
      "title": "Fence along a river",
      "topic": "Calculus",
      "skill": "Optimization · constraints",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "A rectangular pen is built against a straight river. The river forms one side, so fencing is needed on only three sides. If you have $100$ m of fence, what is the maximum possible area of the pen (in m²)?",
      "hints": [
        "Let the two sides perpendicular to the river have length $x$. Then the side parallel to the river has length $100-2x$.",
        "Write the area $A(x)=x(100-2x)$ and state the domain: $0<x<50$.",
        "Maximize: set $A'(x)=0$, then check the second derivative or endpoints."
      ],
      "display": "1250 m² (25 m × 50 m)",
      "solution": "Let $x$ be the length of each side perpendicular to the river; then the parallel side is $y=100-2x$, so $A(x)=x(100-2x)=100x-2x^2$ on $0<x<50$. Differentiating gives $A'(x)=100-4x=0$, so $x=25$ and $y=50$. Since $A''(x)=-4<0$, this is a maximum. The maximum area is $A(25)=25\\cdot50=1250$ m².",
      "insight": "With a free side, the optimal pen is twice as long (along the river) as it is deep — not a square like the four-sided case.",
      "tags": [
        "calculus",
        "optimization",
        "geometry"
      ],
      "animation": null,
      "answer": 1250,
      "mistakes": [
        {
          "value": 625,
          "label": "Used the four-sided square formula",
          "feedback": "For fencing on all four sides, perimeter 100 gives a 25×25 square of area 625. Here one side is the river, so the constraint is $2x+y=100$, not $2x+2y=100$.",
          "hint": "The fence covers two widths and one length only."
        },
        {
          "value": 2500,
          "label": "Used 100 as a side",
          "feedback": "If the parallel side were 100, there would be no fence left for the other two sides. Use the constraint $2x+y=100$.",
          "hint": "Substitute $y=100-2x$ into the area before optimizing."
        },
        {
          "value": 5000,
          "label": "Forgot the constraint",
          "feedback": "Without the 100 m constraint, area could grow without bound. Use $y=100-2x$.",
          "hint": "Write one variable in terms of the other using the perimeter."
        }
      ]
    },
    {
      "id": "snowball-volume",
      "title": "Melting snowball",
      "topic": "Calculus",
      "skill": "Related rates · spheres",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "A spherical snowball has radius $r$ decreasing at $0.2$ cm/s. When $r=5$ cm, its volume changes at a rate of $-k\\pi$ cm³/s. Find $k$.",
      "hints": [
        "Volume of a sphere: $V=\\frac43\\pi r^3$.",
        "Differentiate with respect to time: $dV/dt=4\\pi r^2\\,dr/dt$.",
        "Substitute $r=5$ and $dr/dt=-0.2$; the coefficient of $\\pi$ is $k$."
      ],
      "display": "20 (so dV/dt = −20π cm³/s)",
      "solution": "$V=\\frac43\\pi r^3$, so $\\frac{dV}{dt}=4\\pi r^2\\frac{dr}{dt}$. At $r=5$ and $dr/dt=-0.2$, $\\frac{dV}{dt}=4\\pi(25)(-0.2)=-20\\pi$ cm³/s. Hence $k=20$.",
      "insight": "Surface area is $4\\pi r^2$: the rate of volume loss equals surface area times the inward speed of the surface.",
      "tags": [
        "calculus",
        "related-rates",
        "geometry"
      ],
      "animation": null,
      "answer": 20,
      "mistakes": [
        {
          "value": 100,
          "label": "Forgot dr/dt",
          "feedback": "You differentiated $V$ with respect to $r$ but forgot the chain rule factor $dr/dt$. Multiply by $-0.2$.",
          "hint": "Use $dV/dt=(dV/dr)(dr/dt)$."
        },
        {
          "value": 6.6667,
          "label": "Wrong power rule",
          "feedback": "The derivative of $\\frac43\\pi r^3$ is $4\\pi r^2$, not $\\frac43\\pi r^2$.",
          "hint": "Differentiate $r^3$ to get $3r^2$; the 3 cancels the 1/3."
        },
        {
          "value": 10,
          "label": "Lost a factor of 2",
          "feedback": "Recompute $4\\cdot r^2\\cdot 0.2=4\\cdot25\\cdot0.2=20$.",
          "hint": "Check the arithmetic at $r=5$."
        }
      ]
    },
    {
      "id": "x-x-derivative",
      "title": "Differentiating xˣ",
      "topic": "Calculus",
      "skill": "Logarithmic differentiation",
      "difficulty": "Challenge",
      "minutes": 4,
      "type": "numeric",
      "prompt": "For $f(x)=x^x$ ($x>0$), find $f'(2)$. Give a decimal answer to at least 4 decimal places.",
      "hints": [
        "Rewrite $x^x=e^{x\\ln x}$, or take $\\ln f=x\\ln x$.",
        "Differentiate implicitly: $f'/f=\\ln x+1$.",
        "Evaluate at $x=2$: $f(2)=4$, so $f'(2)=4(\\ln2+1)$."
      ],
      "display": "4(ln 2 + 1) ≈ 6.7726",
      "solution": "Write $f(x)=x^x=e^{x\\ln x}$. By the chain rule, $f'(x)=e^{x\\ln x}\\cdot\\frac{d}{dx}(x\\ln x)=x^x(\\ln x+1)$. At $x=2$: $f(2)=4$, so $f'(2)=4(\\ln2+1)\\approx4(1.693147)=6.772589$.",
      "insight": "A variable in both base and exponent is neither a power nor an exponential — logarithms turn it into a product.",
      "tags": [
        "calculus",
        "derivatives",
        "logarithm"
      ],
      "animation": null,
      "answer": 6.772588722239782,
      "tolerance": 0.001,
      "mistakes": [
        {
          "value": 2.7726,
          "label": "Forgot the +1",
          "feedback": "You wrote $4\\ln2$, forgetting the derivative of $x$ in the product $x\\ln x$: $(x\\ln x)'=\\ln x+1$.",
          "hint": "Differentiate $x\\ln x$ with the product rule."
        },
        {
          "value": 4,
          "label": "Answered f(2)",
          "feedback": "$f(2)=2^2=4$ is the function value, not the derivative. Multiply by $(\\ln2+1)$.",
          "hint": "The derivative of $x^x$ has the factor $(\\ln x+1)$."
        },
        {
          "value": 8,
          "label": "Treated as a power",
          "feedback": "$x^x$ is not $x^n$ with constant $n$; the power rule alone gives $x\\cdot x^{x-1}$ only if exponent is constant.",
          "hint": "Use $e^{x\\ln x}$ to handle the variable exponent."
        }
      ]
    },
    {
      "id": "ln-integral",
      "title": "An improper integral with a finite area",
      "topic": "Calculus",
      "skill": "Improper integrals · integration by parts",
      "difficulty": "Challenge",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Evaluate the improper integral $\\int_0^1\\ln x\\,dx$.",
      "hints": [
        "Near $x=0$, $\\ln x\\to-\\infty$, so write $\\lim_{a\\to0^+}\\int_a^1\\ln x\\,dx$.",
        "Integrate by parts: take $u=\\ln x$, $dv=dx$; an antiderivative is $x\\ln x-x$.",
        "Evaluate at 1 and take the limit as $a\\to0^+$; recall $a\\ln a\\to0$."
      ],
      "display": "-1",
      "solution": "Write the improper integral as $\\lim_{a\\to0^+}\\int_a^1\\ln x\\,dx$. With $u=\\ln x$, $dv=dx$, we get $du=dx/x$, $v=x$, so an antiderivative is $x\\ln x-\\int1\\,dx=x\\ln x-x$. Evaluating: $(1\\ln1-1)-(a\\ln a-a)=-1-a\\ln a+a$. As $a\\to0^+$, $a\\ln a\\to0$, leaving $-1$. The signed area below the axis is finite: $-1$.",
      "insight": "Integrable singularities can have finite area even when the integrand plunges to $-\\infty$; the threshold between convergence and divergence reappears in $\\int_0^1 x^{-p}dx$ and $\\int_1^\\infty x^{-p}dx$.",
      "tags": [
        "calculus",
        "integrals",
        "improper"
      ],
      "animation": null,
      "answer": -1,
      "mistakes": [
        {
          "value": 0,
          "label": "Assumed symmetry/cancelled",
          "feedback": "$\\ln x$ is negative throughout $(0,1)$, so the integral must be negative, not zero.",
          "hint": "On $(0,1)$, $\\ln x<0$: the area is signed below the axis."
        },
        {
          "value": 1,
          "label": "Dropped the negative sign",
          "feedback": "The result should be negative because the region lies below the x-axis.",
          "hint": "Evaluate $x\\ln x-x$ at 1: $0-1=-1$."
        },
        {
          "value": -2,
          "label": "Arithmetic slip",
          "feedback": "Check the evaluation: at $x=1$, $x\\ln x-x=-1$; at $x=a\\to0$, $a\\ln a-a\\to0$. Difference is $-1$.",
          "hint": "Plug carefully into $F(x)=x\\ln x-x$."
        }
      ]
    },
    {
      "id": "telescoping-sum",
      "title": "The telescoping series",
      "topic": "Calculus",
      "skill": "Series · partial fractions",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Evaluate $\\sum_{n=1}^{\\infty}\\frac{1}{n(n+1)}$.",
      "hints": [
        "Use partial fractions: $\\frac{1}{n(n+1)}=\\frac1n-\\frac1{n+1}$.",
        "Write the first few terms and the partial sum $S_N$; most terms cancel.",
        "Take the limit as $N\\to\\infty$."
      ],
      "display": "1",
      "solution": "Since $\\frac{1}{n(n+1)}=\\frac1n-\\frac1{n+1}$, the partial sum is $S_N=(1-\\frac12)+(\\frac12-\\frac13)+\\cdots+(\\frac1N-\\frac1{N+1})=1-\\frac1{N+1}$. As $N\\to\\infty$, this tends to $1$.",
      "insight": "Telescoping sums collapse because every interior term appears once with each sign; they are the discrete analogue of the Fundamental Theorem (net change).",
      "tags": [
        "calculus",
        "series",
        "telescoping"
      ],
      "animation": null,
      "answer": 1,
      "mistakes": [
        {
          "value": 0.5,
          "label": "Stopped after first term",
          "feedback": "The first term is 1/2, but infinitely many positive terms add to the total. Use the partial sum $S_N=1-1/(N+1)$.",
          "hint": "Compute $S_N$ before taking the limit."
        },
        {
          "value": 2,
          "label": "Doubled the sum",
          "feedback": "The partial sum $S_N=1-1/(N+1)$ approaches 1, not 2.",
          "hint": "Write out $S_1, S_2, S_3$: 1/2, 2/3, 3/4."
        },
        {
          "value": 0,
          "label": "Thought terms cancel to zero",
          "feedback": "All terms are positive, so the sum cannot be zero; the partial sums increase to 1.",
          "hint": "Check signs: $1/n-1/(n+1)>0$."
        }
      ]
    },
    {
      "id": "taylor-sin-degree",
      "title": "Taylor accuracy for sin 1",
      "topic": "Calculus",
      "skill": "Taylor series · alternating error",
      "difficulty": "Challenge",
      "minutes": 5,
      "type": "numeric",
      "prompt": "What is the smallest odd degree $n$ of the Maclaurin polynomial $P_n(x)$ for $\\sin x$ such that $|\\sin 1 - P_n(1)|<0.001$?",
      "hints": [
        "The Maclaurin series is $x-\\frac{x^3}{3!}+\\frac{x^5}{5!}-\\frac{x^7}{7!}+\\cdots$.",
        "At $x=1$ the terms alternate and decrease; the error after $P_n(1)$ is bounded by the next omitted term.",
        "Test $n=1,3,5$: next terms are $1/3!=0.1667$, $1/5!=0.00833$, $1/7!\\approx0.000198$."
      ],
      "display": "5",
      "solution": "At $x=1$ the Maclaurin series is $1-\\frac1{3!}+\\frac1{5!}-\\frac1{7!}+\\cdots$, an alternating decreasing series. After keeping through degree $n$, the error is at most the first omitted term. For $n=3$, the next term is $1/5!\\approx0.0083>0.001$, so $n=3$ is too small. For $n=5$, the next term is $1/7!=1/5040\\approx0.000198<0.001$. Therefore the smallest odd degree is $5$.",
      "insight": "Alternating-series error bounds are why calculators can guarantee digits: the first omitted term is a certified upper bound on the error.",
      "tags": [
        "calculus",
        "series",
        "taylor",
        "error"
      ],
      "animation": null,
      "answer": 5,
      "mistakes": [
        {
          "value": 3,
          "label": "Counted terms or misjudged 1/5!",
          "feedback": "With degree 3 the next omitted term is $1/5!\\approx0.0083>0.001$, so the error can be that large. Degree 5 leaves error bounded by $1/7!\\approx0.0002$.",
          "hint": "Check the magnitude of the first omitted term after $P_n$."
        },
        {
          "value": 7,
          "label": "One degree too high",
          "feedback": "Degree 5 already satisfies the bound since its next omitted term $1/7!<0.001$. You don't need the $x^7$ term.",
          "hint": "The error after $P_5$ is bounded by $1/7!$."
        },
        {
          "value": 1,
          "label": "Used only the linear term",
          "feedback": "$P_1(1)=1$ has error about $0.1585$, far above $0.001$.",
          "hint": "$|\\sin1-1|\\approx0.1585$."
        }
      ]
    },
    {
      "id": "average-sin",
      "title": "Average height of a sine arch",
      "topic": "Calculus",
      "skill": "Average value of a function",
      "difficulty": "Core",
      "minutes": 3,
      "type": "numeric",
      "prompt": "Find the average value of $f(x)=\\sin x$ on $[0,\\pi]$. Give a decimal to at least 4 decimal places.",
      "hints": [
        "Average value $=\\frac{1}{\\pi-0}\\int_0^\\pi\\sin x\\,dx$.",
        "The integral is $[-\\cos x]_0^\\pi=2$.",
        "Divide by the interval length $\\pi$."
      ],
      "display": "2/π ≈ 0.6366",
      "solution": "The average value is $\\frac{1}{\\pi-0}\\int_0^\\pi\\sin x\\,dx=\\frac{1}{\\pi}[-\\cos x]_0^\\pi=\\frac{1}{\\pi}(1+1)=\\frac{2}{\\pi}\\approx0.63662$.",
      "insight": "The average is about 64% of the peak 1 — the flat top of the sine arch spends more x-time above 0.6 than near the peak.",
      "tags": [
        "calculus",
        "integrals",
        "average"
      ],
      "animation": null,
      "answer": 0.6366197723675814,
      "tolerance": 0.0001,
      "mistakes": [
        {
          "value": 0,
          "label": "Assumed symmetric cancellation",
          "feedback": "$\\sin x\\ge0$ on $[0,\\pi]$, so the average cannot be zero.",
          "hint": "The integrand is positive throughout the interval."
        },
        {
          "value": 0.5,
          "label": "Guessed half the height",
          "feedback": "The shape of sine is not a straight triangle; evaluate $\\frac{1}{\\pi}\\int_0^\\pi\\sin x\\,dx$.",
          "hint": "The integral is 2; divide by $\\pi$."
        },
        {
          "value": 1,
          "label": "Gave the maximum",
          "feedback": "1 is the maximum height $\\sin(\\pi/2)$, not the average height.",
          "hint": "Average value is integral ÷ interval length."
        }
      ]
    },
    {
      "id": "optimize-x2y",
      "title": "Constrained product",
      "topic": "Calculus",
      "skill": "Optimization · substitution",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Positive numbers $x$ and $y$ satisfy $x+2y=12$. What is the maximum possible value of the product $xy$?",
      "hints": [
        "Use the constraint to eliminate $x$: $x=12-2y$.",
        "Maximize $P(y)=(12-2y)y=12y-2y^2$ for $y>0$ with $x>0$.",
        "Differentiate: $P'(y)=12-4y=0\\Rightarrow y=3$."
      ],
      "display": "18 (at x = 6, y = 3)",
      "solution": "From $x+2y=12$ we get $x=12-2y$, with $0<y<6$. Then $P(y)=xy=(12-2y)y=12y-2y^2$. Setting $P'(y)=12-4y=0$ gives $y=3$, hence $x=6$. Since $P''=-4<0$, this is a maximum, and $P=6\\cdot3=18$.",
      "insight": "The constraint weights $y$ twice, so the optimum does not split 12 evenly: $x$ gets twice as much as $y$.",
      "tags": [
        "calculus",
        "optimization",
        "algebra"
      ],
      "animation": null,
      "answer": 18,
      "mistakes": [
        {
          "value": 36,
          "label": "Ignored the coefficient 2",
          "feedback": "You optimized with $x+y=12$ (giving $6\\cdot6=36$). The constraint is $x+2y=12$: substituting gives $P=12y-2y^2$, whose maximum is 18.",
          "hint": "Solve the constraint for $x$: $x=12-2y$."
        },
        {
          "value": 12,
          "label": "Gave y (or x/2)",
          "feedback": "The optimal $y=3$ and $x=6$, but the question asks for the product $xy=18$.",
          "hint": "Multiply the optimal $x$ and $y$."
        },
        {
          "value": 9,
          "label": "Squared y",
          "feedback": "You computed $y^2=9$ instead of $x y=6\\cdot3$.",
          "hint": "Find $x=12-2(3)=6$, then $xy$."
        }
      ]
    },
    {
      "id": "lhopital-exp-ratio",
      "title": "A limit hiding a derivative",
      "topic": "Calculus",
      "skill": "Limits · L'Hôpital · derivative definition",
      "difficulty": "Core",
      "minutes": 3,
      "type": "numeric",
      "prompt": "Evaluate $\\lim_{x\\to0}\\frac{e^{3x}-1}{x}$.",
      "hints": [
        "Substitution gives $0/0$.",
        "Either apply L'Hôpital's rule (differentiate top and bottom) or recognise the derivative of $e^{3x}$ at 0.",
        "$(e^{3x})'=3e^{3x}$; at $x=0$ this is 3."
      ],
      "display": "3",
      "solution": "Both numerator and denominator tend to 0. L'Hôpital's rule gives $\\lim_{x\\to0}\\frac{3e^{3x}}{1}=3$. Alternatively, $\\frac{e^{3x}-1}{x}=\\frac{e^{3x}-e^0}{x-0}$ is exactly the difference quotient for the derivative of $e^{3x}$ at 0, which is $3e^0=3$.",
      "insight": "Every derivative is secretly a 0/0 limit; recognising the difference-quotient form can be faster than L'Hôpital.",
      "tags": [
        "calculus",
        "limits",
        "derivatives"
      ],
      "animation": null,
      "answer": 3,
      "mistakes": [
        {
          "value": 0,
          "label": "Stopped at 0/0",
          "feedback": "0/0 is indeterminate, not the limit. Cancel the zero by L'Hôpital or the derivative definition.",
          "hint": "Differentiate numerator and denominator."
        },
        {
          "value": 1,
          "label": "Forgot the chain factor 3",
          "feedback": "The derivative of $e^{3x}$ is $3e^{3x}$, not $e^{3x}$.",
          "hint": "Chain rule: derivative of $e^{u}$ is $e^u u'$."
        },
        {
          "value": 20.0855,
          "label": "Evaluated e³",
          "feedback": "$e^3$ is the value of the function at $x=1$ (if the exponent were $3x$ with x=1), not this limit.",
          "hint": "At $x=0$, $3e^{3x}=3$."
        }
      ]
    },
    {
      "id": "ftc-chain-rule",
      "title": "Differentiating an accumulation",
      "topic": "Calculus",
      "skill": "Fundamental Theorem · chain rule",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Let $A(x)=\\int_0^{x^2} e^{-t^2}\\,dt$. Find $A'(1)$ as a decimal (at least 4 decimal places).",
      "hints": [
        "FTC Part 1 with a variable upper limit $g(x)=x^2$: $A'(x)=e^{-(g(x))^2}g'(x)$.",
        "Here $g'(x)=2x$, so $A'(x)=e^{-x^4}\\cdot2x$.",
        "Evaluate at $x=1$: $2e^{-1}$."
      ],
      "display": "2/e ≈ 0.7358",
      "solution": "By the Fundamental Theorem of Calculus and the chain rule, $\\frac{d}{dx}\\int_0^{g(x)}f(t)\\,dt=f(g(x))\\,g'(x)$. With $f(t)=e^{-t^2}$ and $g(x)=x^2$, $A'(x)=e^{-(x^2)^2}\\cdot2x=2xe^{-x^4}$. At $x=1$ this is $2e^{-1}=\\frac{2}{e}\\approx0.73576$.",
      "insight": "The upper limit is a moving boundary; the chain factor accounts for how fast that boundary moves.",
      "tags": [
        "calculus",
        "ftc",
        "chain-rule"
      ],
      "animation": null,
      "answer": 0.7357588823428847,
      "tolerance": 0.001,
      "mistakes": [
        {
          "value": 0.36787944117144233,
          "label": "Forgot the chain factor g′(x)=2x",
          "feedback": "You evaluated $e^{-1}$ only. Since the upper limit is $x^2$ (not x), multiply by its derivative $2x$, which is 2 at x=1.",
          "hint": "Apply $f(g(x))\\,g'(x)$ with $g(x)=x^2$."
        },
        {
          "value": 0,
          "label": "Treated as a constant integral",
          "feedback": "The integral depends on x through its upper limit, so its derivative is not 0.",
          "hint": "FTC says the derivative of the accumulation is the integrand at the upper limit times the limit's derivative."
        },
        {
          "value": 0.03663127777746836,
          "label": "Used e^(−4) instead of e^(−1)",
          "feedback": "At x=1, the integrand $e^{-t^2}$ evaluated at the upper limit t=x²=1 gives $e^{-1}$, not $e^{-4}$.",
          "hint": "Upper limit is $x^2$; at x=1 it equals 1, so the exponent is $-1^2=-1$."
        }
      ]
    },
    {
      "id": "area-parabola-line",
      "title": "Area between a line and a parabola",
      "topic": "Calculus",
      "skill": "Area between curves",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Find the area of the bounded region between the line $y=2x$ and the parabola $y=x^2$.",
      "hints": [
        "Find intersections by setting $2x=x^2$: $x=0$ and $x=2$.",
        "Between 0 and 2, the line $2x$ lies above $x^2$ (check $x=1$: 2 > 1).",
        "Integrate top minus bottom: $\\int_0^2(2x-x^2)\\,dx$."
      ],
      "display": "4/3 ≈ 1.333",
      "solution": "Intersections: $2x=x^2\\Rightarrow x(x-2)=0$, so $x=0,2$. On $(0,2)$, $2x>x^2$. The area is $\\int_0^2(2x-x^2)\\,dx=[x^2-\\frac{x^3}{3}]_0^2=4-\\frac83=\\frac43$.",
      "insight": "The two curves enclose a parabolic segment; its area is one-third of the enclosing 2×2 rectangle's area? Here enclosing rectangle 2×2 has area 4; parabolic segment 4/3 is one-third of 4 — Archimedes knew this ratio.",
      "tags": [
        "calculus",
        "integrals",
        "area"
      ],
      "animation": null,
      "answer": 1.3333333333333333,
      "mistakes": [
        {
          "value": 2.6666666666666665,
          "label": "Forgot to halve / wrong integral",
          "feedback": "Check the antiderivative: $\\int2x\\,dx=x^2$ (not $2x^2$), giving $4-8/3=4/3$.",
          "hint": "Integrate term by term carefully."
        },
        {
          "value": 2,
          "label": "Used a triangle",
          "feedback": "The region is parabolic, not a triangle. Evaluate $\\int_0^2(2x-x^2)dx$.",
          "hint": "Top minus bottom is $2x-x^2$."
        },
        {
          "value": 4,
          "label": "Gave rectangle area",
          "feedback": "The 2×2 bounding rectangle has area 4; the region between the curves is smaller.",
          "hint": "Compute the integral of the difference."
        }
      ]
    },
    {
      "id": "last-two-7",
      "title": "Last two digits of 7^2026",
      "topic": "Number theory",
      "skill": "Modular exponent cycles",
      "difficulty": "Core",
      "minutes": 3,
      "type": "numeric",
      "prompt": "What are the last two digits of $7^{2026}$?",
      "hints": [
        "Last two digits means modulo 100.",
        "Compute powers of 7 mod 100 until a cycle appears: $7^2=49$, $7^3=43$, $7^4=1\\pmod{100}$.",
        "Reduce the exponent 2026 modulo the cycle length 4."
      ],
      "display": "49",
      "solution": "$7^2=49$ and $7^4=49^2=2401\\equiv1\\pmod{100}$. Since $2026=4\\cdot506+2$, $7^{2026}\\equiv(7^4)^{506}\\cdot7^2\\equiv1\\cdot49=49\\pmod{100}$. The last two digits are 49.",
      "insight": "Euler's theorem guarantees cycles modulo 100 because $\\gcd(7,100)=1$; the order of 7 is 4.",
      "tags": [
        "number-theory",
        "modular",
        "powers"
      ],
      "animation": null,
      "answer": 49,
      "mistakes": [
        {
          "value": 1,
          "label": "Used 2026 ≡ 0 mod 4?",
          "feedback": "$2026=4\\cdot506+2$, remainder 2, not 0. You need $7^2\\equiv49$.",
          "hint": "Divide 2026 by 4 with remainder."
        },
        {
          "value": 9,
          "label": "Last digit only",
          "feedback": "9 is only the units digit; the question asks for the last two digits (mod 100).",
          "hint": "Use $7^4\\equiv1\\pmod{100}$ and reduce mod 100."
        },
        {
          "value": 7,
          "label": "Assumed exponent 1",
          "feedback": "Check remaining exponent: 2026 mod 4 = 2, so it's $7^2$, not $7^1$.",
          "hint": "Compute 2026 mod 4."
        }
      ]
    },
    {
      "id": "frobenius-5-7",
      "title": "The chicken McNugget number",
      "topic": "Number theory",
      "skill": "Frobenius coin problem",
      "difficulty": "Challenge",
      "minutes": 5,
      "type": "numeric",
      "prompt": "What is the largest positive integer that cannot be written as $5a+7b$ with non-negative integers $a,b$?",
      "hints": [
        "List representable numbers systematically, or use the Frobenius formula for coprime $a,b$: $ab-a-b$.",
        "For 5 and 7 the formula gives $35-5-7=23$.",
        "Verify 23 cannot be made (try b=0,1,2,3: 0,7,14,21; remainders 23,16,9,2 are not multiples of 5), while 24..28 are all representable."
      ],
      "display": "23",
      "solution": "For coprime positive integers $a,b$, the largest non-representable value is $ab-a-b$. Here $a=5$, $b=7$, so $35-5-7=23$. Indeed, mod 5 we would need $7b\\equiv2b\\equiv3\\pmod5\\Rightarrow b\\equiv4\\pmod5$, and the smallest such $b=4$ gives $28>23$; so 23 is impossible. And 24..28 are $5\\cdot(4,?,?)$: 24=5·2+7·2? 10+14=24; 25=5·5; 26=5·1+7·3; 27=5·4+7; 28=7·4; every integer ≥24 is then reachable by adding 5s.",
      "insight": "The Frobenius number marks where the numerical semigroup generated by 5 and 7 becomes cofinite; there are exactly $(5-1)(7-1)/2=12$ gaps.",
      "tags": [
        "number-theory",
        "frobenius",
        "coins"
      ],
      "animation": null,
      "answer": 23,
      "mistakes": [
        {
          "value": 35,
          "label": "Gave the product",
          "feedback": "$5\\cdot7=35$ is representable (7 fives), and it's not the largest gap.",
          "hint": "Use the Frobenius formula $ab-a-b$."
        },
        {
          "value": 12,
          "label": "Gave the number of gaps",
          "feedback": "12 is the count of non-representable positive integers $(4\\cdot6/2)$, not the largest one.",
          "hint": "Formula for largest is $ab-a-b$."
        },
        {
          "value": 33,
          "label": "Off by a few",
          "feedback": "Check 33=5·1+7·4=5+28; it is representable. Try 23.",
          "hint": "Test b=4 gives 28, overshooting 23; so 23 cannot be made."
        }
      ]
    },
    {
      "id": "squares-mod-24",
      "title": "Squares that equal 1 mod 24",
      "topic": "Number theory",
      "skill": "Quadratic residues",
      "difficulty": "Challenge",
      "minutes": 5,
      "type": "numeric",
      "prompt": "How many integers $n$ with $1\\le n\\le100$ satisfy $n^2\\equiv1\\pmod{24}$?",
      "hints": [
        "$24=8\\cdot3$; $n^2\\equiv1\\pmod{24}$ iff $n^2\\equiv1\\pmod8$ and $\\pmod3$.",
        "Modulo 8, odd squares are 1 and even squares are 0 or 4, so n must be odd. Modulo 3, n must not be divisible by 3.",
        "So n is coprime to 6; count integers 1..100 not divisible by 2 or 3."
      ],
      "display": "33",
      "solution": "Since $24=8\\cdot3$, the congruence holds iff $n^2\\equiv1\\pmod8$ and $\\pmod3$. Modulo 8, odd squares are 1 and even squares are 0 or 4, so n is odd. Modulo 3, $n^2\\equiv1$ iff $3\\nmid n$. Thus we count $1\\le n\\le100$ coprime to 6: $100-\\lfloor100/2\\rfloor-\\lfloor100/3\\rfloor+\\lfloor100/6\\rfloor=100-50-33+16=33$.",
      "insight": "The unit group modulo 24 has size φ(24)=8 but square roots of 1 mod24 are more than ±1: every odd non-multiple of 3 works.",
      "tags": [
        "number-theory",
        "modular",
        "counting"
      ],
      "animation": null,
      "answer": 33,
      "mistakes": [
        {
          "value": 50,
          "label": "Counted all odds",
          "feedback": "Odd numbers divisible by 3 (like 9) have $n^2\\equiv9\\equiv0\\pmod3$, not 1. Exclude multiples of 3.",
          "hint": "Need n not divisible by 3 as well as odd."
        },
        {
          "value": 25,
          "label": "Only checked mod 4",
          "feedback": "Modulo 4 alone leaves too many; also require mod 8 and mod 3.",
          "hint": "Use CRT for 8 and 3."
        },
        {
          "value": 16,
          "label": "Counted divisibility by something else",
          "feedback": "Use inclusion-exclusion for multiples of 2 or 3 in 1..100.",
          "hint": "100−50−33+16=33."
        }
      ]
    },
    {
      "id": "crt-2521",
      "title": "Remainder 1 for every small divisor",
      "topic": "Number theory",
      "skill": "LCM · CRT",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "What is the least positive integer greater than 1 that leaves remainder 1 when divided by each of $2,3,4,5,6,7,8,9$?",
      "hints": [
        "Remainder 1 means $n-1$ is divisible by each of 2..9.",
        "So $n-1$ is a multiple of $\\operatorname{lcm}(2,3,4,5,6,7,8,9)$.",
        "Compute the lcm using highest prime powers: $2^3$, $3^2$, 5, 7."
      ],
      "display": "2521",
      "solution": "The condition says $n-1$ is divisible by every integer from 2 to 9, hence by their lcm. The highest prime powers are $2^3=8$, $3^2=9$, 5 and 7, so $\\operatorname{lcm}=8\\cdot9\\cdot5\\cdot7=2520$. The smallest $n>1$ is $2520+1=2521$.",
      "insight": "Taking $n-1$ turns simultaneous remainders into one divisibility condition — the CRT in disguise.",
      "tags": [
        "number-theory",
        "crt",
        "lcm"
      ],
      "animation": null,
      "answer": 2521,
      "mistakes": [
        {
          "value": 2520,
          "label": "Forgot the +1",
          "feedback": "2520 is divisible by all of 2..9 (remainder 0). Add 1 to get remainder 1.",
          "hint": "n−1 is the multiple of 2520; solve for n."
        },
        {
          "value": 841,
          "label": "Used lcm 1..8 only",
          "feedback": "lcm(1..8)=840, but 9 requires $3^2$, which forces 2520.",
          "hint": "Include $3^2=9$ in the lcm."
        },
        {
          "value": 361,
          "label": "Ignored composite divisors",
          "feedback": "lcm(2,3,5,7)=210, but 4, 8, 9 require higher prime powers.",
          "hint": "Use prime powers 8, 9, 5, 7."
        }
      ]
    },
    {
      "id": "derangements-4",
      "title": "Nobody gets their own hat",
      "topic": "Combinatorics",
      "skill": "Derangements · inclusion–exclusion",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Four people each leave a hat. In how many ways can the hats be returned so that nobody receives their own hat?",
      "hints": [
        "Count all permutations of 4 (24) and subtract those with fixed points using inclusion–exclusion.",
        "$!4=4!-\\binom41 3!+\\binom42 2!-\\binom43 1!+\\binom44 0!$.",
        "Compute: $24-24+12-4+1$."
      ],
      "display": "9",
      "solution": "The number of derangements is $!4=4!\\left(1-1+\\frac1{2!}-\\frac1{3!}+\\frac1{4!}\\right)=24-24+12-4+1=9$.",
      "insight": "The derangement ratio $!n/n!$ approaches $1/e\\approx0.3679$; roughly 37% of random permutations have no fixed point.",
      "tags": [
        "combinatorics",
        "counting",
        "inclusion-exclusion"
      ],
      "animation": null,
      "answer": 9,
      "mistakes": [
        {
          "value": 24,
          "label": "All permutations",
          "feedback": "24 counts every permutation, including those where someone gets their own hat. Exclude fixed points.",
          "hint": "Use inclusion–exclusion on fixed points."
        },
        {
          "value": 12,
          "label": "Subtracted only one overlap",
          "feedback": "You likely stopped after adding back pairs; include all inclusion–exclusion terms.",
          "hint": "Compute $24-24+12-4+1=9$."
        },
        {
          "value": 8,
          "label": "Missed one arrangement",
          "feedback": "Recompute carefully: derangements of 4 are 9 (e.g. two 2-cycles: 3 ways; one 4-cycle: 6 ways).",
          "hint": "Count by cycle type: 3 double transpositions + 6 four-cycles."
        }
      ]
    },
    {
      "id": "catalan-5",
      "title": "Paths that stay below the diagonal",
      "topic": "Combinatorics",
      "skill": "Catalan numbers · reflection principle",
      "difficulty": "Challenge",
      "minutes": 5,
      "type": "numeric",
      "prompt": "How many monotone lattice paths from $(0,0)$ to $(5,5)$ (steps right/up) never go above the line $y=x$?",
      "hints": [
        "The total number of monotone paths is $\\binom{10}{5}=252$.",
        "By the reflection principle, the bad paths correspond to paths from a reflected start, giving $\\binom{10}{4}=210$? Check: bad paths = $\\binom{10}{4}$? For n=5, Catalan = $\\frac{1}{6}\\binom{10}{5}=42$; bad = 210.",
        "Catalan formula: $C_n=\\frac{1}{n+1}\\binom{2n}{n}$."
      ],
      "display": "42",
      "solution": "The number of paths that never rise above $y=x$ is the Catalan number $C_5=\\frac{1}{5+1}\\binom{10}{5}=\\frac{252}{6}=42$. Equivalently, of the total $\\binom{10}{5}=252$ paths, exactly $\\binom{10}{4}=210$ cross above the diagonal (reflection principle), leaving $42$.",
      "insight": "Catalan numbers count balanced parentheses, binary trees, triangulations and Dyck paths — a recurring structure across combinatorics and computer science.",
      "tags": [
        "combinatorics",
        "catalan",
        "paths"
      ],
      "animation": null,
      "answer": 42,
      "mistakes": [
        {
          "value": 252,
          "label": "All paths",
          "feedback": "252 counts every path; the constraint that paths stay below y=x removes most of them.",
          "hint": "Use the Catalan formula or reflection principle."
        },
        {
          "value": 210,
          "label": "Counted bad paths",
          "feedback": "210 is the number of paths that cross above the diagonal; subtract from 252 to get 42.",
          "hint": "252 − 210 = 42."
        },
        {
          "value": 132,
          "label": "Used n = 6",
          "feedback": "132 = C_6. Here the endpoint is (5,5), so n = 5, giving C_5 = 42.",
          "hint": "Use $C_n=\\binom{2n}{n}/(n+1)$ with n=5."
        }
      ]
    },
    {
      "id": "expected-max-two-dice",
      "title": "Expected maximum of two dice",
      "topic": "Probability",
      "skill": "Expectation · distributions",
      "difficulty": "Challenge",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Two fair six-sided dice are rolled. What is the expected value of the larger of the two numbers? Give an exact fraction or a decimal to 4 places.",
      "hints": [
        "For a nonnegative integer-valued random variable on 1..6, $E[M]=\\sum_{k=1}^6 P(M\\ge k)$.",
        "$P(M<k)=((k-1)/6)^2$, so $P(M\\ge k)=1-((k-1)/6)^2$.",
        "Sum for k=1..6: $6-\\frac{0^2+1^2+\\cdots+5^2}{36}$."
      ],
      "display": "161/36 = 4.4722…",
      "solution": "Let $M=\\max(D_1,D_2)$. For integer values 1..6, $E[M]=\\sum_{k=1}^6 P(M\\ge k)$. Now $P(M<k)=((k-1)/6)^2$, so $E[M]=\\sum_{k=1}^6\\left(1-\\frac{(k-1)^2}{36}\\right)=6-\\frac{0+1+4+9+16+25}{36}=6-\\frac{55}{36}=\\frac{161}{36}\\approx4.4722$.",
      "insight": "The maximum of two dice is biased upward: 11 of 36 outcomes have a 6, so the expected max is near 4.47, far above the single-die mean 3.5.",
      "tags": [
        "probability",
        "expectation",
        "dice"
      ],
      "animation": null,
      "answer": 4.472222222222222,
      "tolerance": 0.001,
      "mistakes": [
        {
          "value": 3.5,
          "label": "Single-die mean",
          "feedback": "3.5 is the expected value of one die, not the maximum of two. The maximum is always at least each die, so its mean must be higher.",
          "hint": "Use $P(M<k)=((k-1)/6)^2$."
        },
        {
          "value": 4,
          "label": "Rough guess",
          "feedback": "Exact computation gives 161/36 ≈ 4.4722, not 4.",
          "hint": "Sum $1-((k-1)/6)^2$ for k=1..6."
        },
        {
          "value": 5,
          "label": "Overestimated",
          "feedback": "Check the distribution: P(M=6)=11/36, but smaller maxima also contribute. Use the tail-sum formula.",
          "hint": "Compute each $P(M\\ge k)$ and add."
        }
      ]
    },
    {
      "id": "coupon-6",
      "title": "Collecting all six faces",
      "topic": "Probability",
      "skill": "Coupon collector · expectation",
      "difficulty": "Challenge",
      "minutes": 4,
      "type": "numeric",
      "prompt": "A fair six-sided die is rolled until every face has appeared at least once. What is the expected number of rolls? Give a decimal to 3 places.",
      "hints": [
        "Break the process into stages: waiting for a new face when you already have k distinct faces is geometric with success probability $(6-k)/6$.",
        "The expected wait for a geometric with success probability p is $1/p$.",
        "Sum the waits for k=0,1,2,3,4,5: $\\sum_{k=0}^5\\frac{6}{6-k}=6H_6$."
      ],
      "display": "6H₆ = 147/10 = 14.7",
      "solution": "When $k$ distinct faces have been seen, the chance the next roll is new is $(6-k)/6$, so the expected wait is $6/(6-k)$. Summing over $k=0,\\ldots,5$ gives $6\\left(1+\\frac12+\\frac13+\\frac14+\\frac15+\\frac16\\right)=6\\cdot\\frac{49}{20}=\\frac{147}{10}=14.7$.",
      "insight": "The last missing face takes on average 6 rolls by itself — collection slows dramatically near the end.",
      "tags": [
        "probability",
        "expectation",
        "coupon-collector"
      ],
      "animation": null,
      "answer": 14.700000000000001,
      "tolerance": 0.01,
      "mistakes": [
        {
          "value": 6,
          "label": "One per face",
          "feedback": "Rolls repeat faces, so collecting all six takes much longer than 6. Use the coupon-collector sum.",
          "hint": "Each new face has probability (6−k)/6; sum 1/p."
        },
        {
          "value": 12,
          "label": "Rough doubling",
          "feedback": "The exact expectation is 6H₆ = 14.7.",
          "hint": "Compute $6(1+1/2+1/3+1/4+1/5+1/6)$."
        },
        {
          "value": 21,
          "label": "Overcounted",
          "feedback": "Check the harmonic sum: H₆ = 49/20 = 2.45; times 6 is 14.7.",
          "hint": "Be careful adding fractions."
        }
      ]
    },
    {
      "id": "birthday-23",
      "title": "The birthday surprise",
      "topic": "Probability",
      "skill": "Complement probability",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Assuming 365 equally likely birthdays and independence, what is the smallest number of people in a room so that the probability that at least two share a birthday exceeds $1/2$?",
      "hints": [
        "Compute the complement: all birthdays distinct is $\\prod_{k=0}^{n-1}\\frac{365-k}{365}$.",
        "Approximate with $e^{-n(n-1)/(2\\cdot365)}$ and test around 23.",
        "Check n=22 vs n=23: for 23 people, no-match probability is about 0.4927, so match probability is about 0.5073."
      ],
      "display": "23 people",
      "solution": "The probability all $n$ birthdays are distinct is $\\prod_{k=0}^{n-1}\\frac{365-k}{365}$. For $n=22$ this is about $0.5243$ (match probability $0.4757<0.5$); for $n=23$ it drops to about $0.4927$, giving a match probability $0.5073>0.5$. Hence 23 is the smallest number.",
      "insight": "Pairwise collisions grow like $n^2$: with 23 people there are $\\binom{23}{2}=253$ pairs, each matching with probability $1/365$.",
      "tags": [
        "probability",
        "complement",
        "birthday"
      ],
      "animation": null,
      "answer": 23,
      "mistakes": [
        {
          "value": 22,
          "label": "Just below half",
          "feedback": "At 22 people the shared-birthday probability is about 47.6%, still below 1/2.",
          "hint": "Compute the complement for n=22 and n=23."
        },
        {
          "value": 183,
          "label": "Halved the days",
          "feedback": "183 ≈ 365/2 ignores the many pairs; collisions are quadratic in n, so far fewer people are needed.",
          "hint": "Use the product formula or approximation exp(−n(n−1)/730)."
        },
        {
          "value": 365,
          "label": "Used pigeonhole bound",
          "feedback": "365 guarantees a match, but 23 already gives >50% probability.",
          "hint": "Exceed 50%, not 100%."
        }
      ]
    },
    {
      "id": "golden-diagonal",
      "title": "Diagonal of a regular pentagon",
      "topic": "Geometry",
      "skill": "Golden ratio · similar triangles",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "In a regular pentagon of side length $1$, what is the length of a diagonal? Give a decimal to at least 3 places.",
      "hints": [
        "Consider the isosceles triangle formed by three consecutive vertices: sides 1, 1, d (the diagonal), with apex angle 108°? Actually the triangle with sides 1,1 has apex at a vertex between two sides; base is a diagonal.",
        "The diagonal also forms a smaller similar golden triangle; or use law of cosines: $d^2=1^2+1^2-2\\cos108^\\circ$ and $\\cos108^\\circ=-\\cos72^\\circ=-\\frac{\\sqrt5-1}{4}$.",
        "Solve $d^2=\\frac{5+\\sqrt5}{2}$? Wait $2+2\\cos72^\\circ = 2 + (\\sqrt5-1)/2=(3+\\sqrt5)/2$? That's φ²? φ²=(3+√5)/2 yes, so d=φ=(1+√5)/2≈1.618."
      ],
      "display": "φ = (1+√5)/2 ≈ 1.618",
      "solution": "Take two sides of length 1 meeting at an interior angle $108^\\circ$; the segment joining their far endpoints is a diagonal $d$. By the law of cosines, $d^2=1+1-2\\cos108^\\circ=2+2\\cos72^\\circ=2+\\frac{\\sqrt5-1}{2}=\\frac{3+\\sqrt5}{2}$. But $\\varphi^2=\\left(\\frac{1+\\sqrt5}{2}\\right)^2=\\frac{3+\\sqrt5}{2}$, so $d=\\varphi=\\frac{1+\\sqrt5}{2}\\approx1.618$.",
      "insight": "The golden ratio is the positive root of $d^2=d+1$: a diagonal and a side of the pentagon satisfy the same self-similar proportion as the golden rectangle.",
      "tags": [
        "geometry",
        "golden-ratio",
        "pentagon"
      ],
      "animation": null,
      "answer": 1.618033988749895,
      "tolerance": 0.002,
      "mistakes": [
        {
          "value": 2,
          "label": "Long diagonal guess",
          "feedback": "The diagonal is shorter than 2; law of cosines gives $d^2=(3+\\sqrt5)/2\\approx2.618$, so $d\\approx1.618$.",
          "hint": "Compute $d^2=2+2\\cos72^\\circ$."
        },
        {
          "value": 1.414,
          "label": "Square diagonal √2",
          "feedback": "That's for a square; a regular pentagon has a different angle (108°), giving φ ≈ 1.618.",
          "hint": "Use the interior angle 108°."
        },
        {
          "value": 1.5,
          "label": "Rough ratio",
          "feedback": "The exact value is the golden ratio $(1+\\sqrt5)/2\\approx1.618$.",
          "hint": "Solve $d^2-d-1=0$."
        }
      ]
    },
    {
      "id": "circle-lens",
      "title": "Overlap of two unit circles",
      "topic": "Geometry",
      "skill": "Circular segments · sectors",
      "difficulty": "Challenge",
      "minutes": 5,
      "type": "numeric",
      "prompt": "Two unit circles have centres distance $1$ apart. Find the area of their overlap. Give a decimal to at least 3 places.",
      "hints": [
        "The two centres and either intersection point form an equilateral triangle of side 1.",
        "At each centre the overlapping wedge is a $120^\\circ$ sector ($\\theta=2\\pi/3$); subtract the isosceles triangle of area $\\frac12\\sin(120^\\circ)=\\frac{\\sqrt3}{4}$.",
        "Each circular segment has area $\\frac12 r^2(\\theta-\\sin\\theta)=\\frac12(\\frac{2\\pi}{3}-\\frac{\\sqrt3}{2})$; double it."
      ],
      "display": "2π/3 − √3/2 ≈ 1.2284",
      "solution": "The chord joining the intersection points subtends $120^\\circ=2\\pi/3$ at each centre. One circular segment has area $\\frac12 r^2(\\theta-\\sin\\theta)=\\frac12\\left(\\frac{2\\pi}{3}-\\frac{\\sqrt3}{2}\\right)=\\frac{\\pi}{3}-\\frac{\\sqrt3}{4}$. The lens is two such segments: $\\frac{2\\pi}{3}-\\frac{\\sqrt3}{2}\\approx2.0944-0.8660=1.2284$.",
      "insight": "The lens area is sector minus triangle, twice — a template for any two-circle overlap.",
      "tags": [
        "geometry",
        "circles",
        "area"
      ],
      "animation": null,
      "answer": 1.2283696986087567,
      "tolerance": 0.002,
      "mistakes": [
        {
          "value": 2.0944,
          "label": "Forgot to subtract the triangle",
          "feedback": "Two sectors of area π/3 each sum to 2π/3, but they double-count the kite formed by the two equilateral triangles. Subtract √3/2.",
          "hint": "Lens = 2 × (sector − triangle)."
        },
        {
          "value": 0.866,
          "label": "Gave the subtracted triangle area",
          "feedback": "√3/2 is the area removed from the two sectors (two equilateral triangles of area √3/4 each), not the lens itself. Subtract it from 2π/3.",
          "hint": "Lens = 2 × (sector − triangle) = 2π/3 − √3/2."
        },
        {
          "value": 1.0472,
          "label": "Used only one 60° sector",
          "feedback": "The overlap wedge at each centre spans 120°, not 60°. Sector area for θ=2π/3 is π/3 per circle; then subtract triangle.",
          "hint": "Check the central angle: centres and both intersection points form two equilateral triangles, giving 120°."
        }
      ]
    },
    {
      "id": "heron-13-14-15",
      "title": "Circumradius of the 13–14–15 triangle",
      "topic": "Geometry",
      "skill": "Heron · circumradius",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "A triangle has side lengths $13,14,15$. Find its circumradius. Give an exact fraction or decimal.",
      "hints": [
        "First find the area with Heron's formula: $s=(13+14+15)/2=21$, $\\Delta=\\sqrt{s(s-a)(s-b)(s-c)}$.",
        "Use $R=\\frac{abc}{4\\Delta}$.",
        "Compute $13\\cdot14\\cdot15$ and divide by $4\\Delta$."
      ],
      "display": "65/8 = 8.125",
      "solution": "The semiperimeter is $s=21$, so Heron gives $\\Delta=\\sqrt{21\\cdot8\\cdot7\\cdot6}=\\sqrt{7056}=84$. Then $R=\\frac{abc}{4\\Delta}=\\frac{13\\cdot14\\cdot15}{4\\cdot84}=\\frac{2730}{336}=\\frac{65}{8}=8.125$.",
      "insight": "The 13–14–15 triangle also has inradius 4 and area 84 — all integers, making it a favourite contest specimen.",
      "tags": [
        "geometry",
        "triangles",
        "heron"
      ],
      "animation": null,
      "answer": 8.125,
      "mistakes": [
        {
          "value": 4,
          "label": "Gave the inradius",
          "feedback": "$r=\\Delta/s=84/21=4$ is the inradius. The circumradius uses $abc/(4\\Delta)$.",
          "hint": "Use $R=abc/(4\\Delta)$."
        },
        {
          "value": 84,
          "label": "Gave the area",
          "feedback": "84 is the area, not the circumradius.",
          "hint": "Divide abc by 4 times the area."
        },
        {
          "value": 8,
          "label": "Rounded early",
          "feedback": "2730/336 = 65/8 = 8.125 exactly, not 8.",
          "hint": "Simplify the fraction 2730/336."
        }
      ]
    },
    {
      "id": "reflection-path",
      "title": "Shortest path via a mirror",
      "topic": "Geometry",
      "skill": "Reflection · shortest path",
      "difficulty": "Core",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Find the length of the shortest path from $A(2,3)$ to the x-axis and then to $B(6,1)$. Give a decimal to at least 3 places.",
      "hints": [
        "Reflect $B$ across the x-axis to $B'(6,-1)$.",
        "The shortest broken path corresponds to the straight segment from $A$ to $B'$.",
        "Compute the distance $|AB'|=\\sqrt{(6-2)^2+(-1-3)^2}$."
      ],
      "display": "4√2 ≈ 5.657",
      "solution": "Reflect $B(6,1)$ across the x-axis to $B'(6,-1)$. For any touch point $P$ on the x-axis, $|PB|=|PB'|$, so the path length is $|AP|+|PB'|\\ge|AB'|$ with equality when $A,P,B'$ are collinear. Thus the minimum is $|AB'|=\\sqrt{4^2+4^2}=\\sqrt{32}=4\\sqrt2\\approx5.657$.",
      "insight": "Unfolding a reflection turns a two-segment minimisation into a straight-line distance problem — Fermat's principle in optics uses the same trick.",
      "tags": [
        "geometry",
        "reflection",
        "optimization"
      ],
      "animation": null,
      "answer": 5.656854249492381,
      "tolerance": 0.002,
      "mistakes": [
        {
          "value": 4.4721,
          "label": "Direct distance AB",
          "feedback": "The direct line from A to B doesn't touch the x-axis. Reflect B and measure to B' instead.",
          "hint": "Reflect B to (6,−1); compute distance from A(2,3)."
        },
        {
          "value": 8,
          "label": "Added leg lengths",
          "feedback": "A Manhattan-style path isn't shortest; use the straight reflected segment.",
          "hint": "Use Euclidean distance $\\sqrt{(\\Delta x)^2+(\\Delta y)^2}$."
        },
        {
          "value": 5.0,
          "label": "Approximated",
          "feedback": "The exact distance is $\\sqrt{32}=4\\sqrt2\\approx5.657$.",
          "hint": "Compute $\\sqrt{16+16}$."
        }
      ]
    },
    {
      "id": "i-to-i",
      "title": "The real value of i^i",
      "topic": "Complex numbers",
      "skill": "Complex powers · Euler's formula",
      "difficulty": "Challenge",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Using the principal branch, compute the modulus $|i^i|$. Give a decimal to at least 3 places.",
      "hints": [
        "Write $i$ in polar form: $i=e^{i\\pi/2}$.",
        "Then $i^i=(e^{i\\pi/2})^i=e^{-\\pi/2}$.",
        "This is a positive real number, so its modulus is itself."
      ],
      "display": "e^(−π/2) ≈ 0.2079",
      "solution": "On the principal branch, $i=e^{i\\pi/2}$, so $i^i=\\exp(i\\ln i)=\\exp(i\\cdot i\\pi/2)=e^{-\\pi/2}$. This is real and approximately $0.20788$, so its modulus is $e^{-\\pi/2}\\approx0.2079$.",
      "insight": "Raising a unit complex number to a complex power can produce a real number because the exponent $i$ rotates the argument onto the negative real axis.",
      "tags": [
        "complex",
        "euler",
        "powers"
      ],
      "animation": null,
      "answer": 0.20787957635076193,
      "tolerance": 0.002,
      "mistakes": [
        {
          "value": 1,
          "label": "Assumed |i^i| = 1",
          "feedback": "|i|=1 does not imply $|i^w|=1$ for complex w. Taking logs turns the exponent into a rotation of magnitude factor $e^{-\\pi/2}$.",
          "hint": "Compute $e^{i\\ln i}=e^{i\\cdot i\\pi/2}$."
        },
        {
          "value": 4.8105,
          "label": "Sign error in exponent",
          "feedback": "$e^{+\\pi/2}\\approx4.81$ would come from using $-i\\pi/2$ in the exponent. $i\\cdot i\\pi/2=-\\pi/2$.",
          "hint": "Multiply the exponents: $i\\cdot(i\\pi/2)=-\\pi/2$."
        },
        {
          "value": 0.6065,
          "label": "Computed e^(−1/2)",
          "feedback": "The exponent is $-\\pi/2\\approx-1.5708$, not $-1/2$.",
          "hint": "Use $\\pi/2$, not $1/2$."
        }
      ]
    },
    {
      "id": "matrix-fibonacci",
      "title": "Fibonacci hidden in a matrix power",
      "topic": "Linear algebra",
      "skill": "Matrix powers · eigenvalues",
      "difficulty": "Challenge",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Let $A=\\begin{pmatrix}1&1\\\\1&0\\end{pmatrix}$. What is the top-right entry of $A^{10}$?",
      "hints": [
        "Compute the first few powers: $A^1=\\begin{pmatrix}1&1\\\\1&0\\end{pmatrix}$, $A^2=\\begin{pmatrix}2&1\\\\1&1\\end{pmatrix}$.",
        "Recognize $A^n=\\begin{pmatrix}F_{n+1}&F_n\\\\F_n&F_{n-1}\\end{pmatrix}$ with $F_0=0,F_1=1$.",
        "The top-right entry of $A^{10}$ is $F_{10}$."
      ],
      "display": "55 = F₁₀",
      "solution": "Multiplying by $A$ advances pairs of consecutive Fibonacci numbers. Inductively, $A^n=\\begin{pmatrix}F_{n+1}&F_n\\\\F_n&F_{n-1}\\end{pmatrix}$ with $F_0=0,F_1=1$. Therefore the top-right entry of $A^{10}$ is $F_{10}=55$.",
      "insight": "The eigenvalues of A are $\\varphi$ and $-1/\\varphi$, so Fibonacci numbers grow like the golden ratio — diagonalization explains the recurrence in closed form.",
      "tags": [
        "linear-algebra",
        "matrices",
        "fibonacci"
      ],
      "animation": null,
      "answer": 55,
      "mistakes": [
        {
          "value": 89,
          "label": "Used F₁₁",
          "feedback": "A^n's top-right entry is F_n, so A^10 has F_10 = 55, not F_11 = 89.",
          "hint": "Check A^2 top-right = 1 = F_2, matching the pattern."
        },
        {
          "value": 34,
          "label": "Used F₉",
          "feedback": "Off by one: A^10 top-right is F_10 = 55.",
          "hint": "Compute A^5 and count indices."
        },
        {
          "value": 144,
          "label": "Used F₁₂",
          "feedback": "Index is too high by 2; verify with small powers.",
          "hint": "F_10 = 55."
        }
      ]
    },
    {
      "id": "rotation-eigen-sum",
      "title": "Sum of squared complex eigenvalues",
      "topic": "Linear algebra",
      "skill": "Eigenvalues · rotation",
      "difficulty": "Challenge",
      "minutes": 4,
      "type": "numeric",
      "prompt": "Let $R=\\begin{pmatrix}0&-1\\\\1&0\\end{pmatrix}$ be the $90^\\circ$ rotation matrix. Its eigenvalues are complex. Find the sum $\\lambda_1^2+\\lambda_2^2$.",
      "hints": [
        "The characteristic equation is $\\det(R-\\lambda I)=\\lambda^2+1=0$.",
        "So the eigenvalues are $\\lambda=\\pm i$.",
        "Square each: $i^2=-1$ and $(-i)^2=-1$; add."
      ],
      "display": "−2",
      "solution": "The characteristic polynomial is $\\det\\begin{pmatrix}-\\lambda&-1\\\\1&-\\lambda\\end{pmatrix}=\\lambda^2+1$, so $\\lambda_{1,2}=\\pm i$. Squaring: $\\lambda_1^2=\\lambda_2^2=-1$, hence the sum is $-2$. (Equivalently, $\\lambda_1^2+\\lambda_2^2=(\\operatorname{tr}R)^2-2\\det R=0-2=-2$.)",
      "insight": "Real matrices can have complex eigenvalues; the rotation matrix's eigenvalues on the unit circle are exactly Euler's $e^{\\pm i\\pi/2}$.",
      "tags": [
        "linear-algebra",
        "eigenvalues",
        "complex"
      ],
      "animation": null,
      "answer": -2,
      "mistakes": [
        {
          "value": 0,
          "label": "Gave the trace",
          "feedback": "The trace is $\\lambda_1+\\lambda_2=0$, but the question asks for the sum of squares $\\lambda_1^2+\\lambda_2^2$.",
          "hint": "First find λ=±i, then square."
        },
        {
          "value": -1,
          "label": "Gave the determinant",
          "feedback": "The determinant is $\\lambda_1\\lambda_2=i(-i)=1$? Wait det R = 1; the sum of squares is -2.",
          "hint": "Compute $i^2+(-i)^2$."
        },
        {
          "value": 2,
          "label": "Sign error",
          "feedback": "$i^2=-1$, so two terms give −2, not +2.",
          "hint": "Recall $i^2=-1$."
        }
      ]
    },
    {
      "id": "quaternion-body-diagonal",
      "title": "Rotation by the quaternion (1+i+j+k)/2",
      "topic": "Quaternions",
      "skill": "Sandwich rotation · axis–angle",
      "difficulty": "Challenge",
      "minutes": 4,
      "type": "choice",
      "prompt": "Let $q=\\frac{1+i+j+k}{2}$. The map $v\\to qvq^*$ rotates 3D vectors about the axis $(1,1,1)$. Where does the basis vector $i$ land?",
      "hints": [
        "Check $|q|=1$ and write $q=\\cos\\alpha+u\\sin\\alpha$: here $\\alpha=60^\\circ$, axis $u=(1,1,1)/\\sqrt3$.",
        "The rotation angle is $2\\alpha=120^\\circ$ about $(1,1,1)$.",
        "A 120° rotation about the body diagonal cycles the coordinate axes: $i\\to j\\to k\\to i$."
      ],
      "display": "j",
      "solution": "Write $q=\\cos60^\\circ+\\frac{1}{\\sqrt3}(i+j+k)\\sin60^\\circ$, so it rotates by $2\\cdot60^\\circ=120^\\circ$ about the body diagonal $(1,1,1)$. Under a $+120^\\circ$ rotation about that axis the coordinate axes cycle: $i\\to j$, $j\\to k$, $k\\to i$. Therefore $i$ lands on $j$.",
      "insight": "This is the cube's 3-fold rotational symmetry; the same quaternion represents a $240^\\circ$ rotation in the opposite direction if negated/conjugated.",
      "tags": [
        "quaternions",
        "rotation",
        "3d"
      ],
      "animation": null,
      "options": [
        "$j$",
        "$k$",
        "$-i$",
        "$-j$"
      ],
      "answer": 0,
      "optionFeedback": [
        "Correct — a 120° rotation about (1,1,1) cycles i → j.",
        "k is two steps along the cycle from i; a 120° turn moves i to j first.",
        "−i would be a 180° flip about an axis perpendicular to i, which is not this rotation.",
        "−j is the opposite direction; check the sign of the rotation angle."
      ],
      "mistakes": [
        {
          "option": 1,
          "label": "Option B",
          "feedback": "k is two steps along the cycle from i; a 120° turn moves i to j first.",
          "hint": ""
        },
        {
          "option": 2,
          "label": "Option C",
          "feedback": "−i would be a 180° flip about an axis perpendicular to i, which is not this rotation.",
          "hint": ""
        },
        {
          "option": 3,
          "label": "Option D",
          "feedback": "−j is the opposite direction; check the sign of the rotation angle.",
          "hint": ""
        }
      ]
    },
    {
      "id": "planar-bipartite-max",
      "title": "Maximum edges with quadrilateral faces",
      "topic": "Graphs",
      "skill": "Euler's formula · face bounds",
      "difficulty": "Challenge",
      "minutes": 5,
      "type": "numeric",
      "prompt": "A simple planar graph has $V=10$ vertices and every face (including the outer face) has boundary length at least $4$. What is the maximum possible number of edges $E$?",
      "hints": [
        "Every face length $\\ge4$ means $4F\\le2E$ (each edge borders two faces), so $F\\le E/2$.",
        "Euler's formula for a connected planar graph: $V-E+F=2$. For $V=10$, $F=E-8$.",
        "Combine: $E-8\\le E/2\\Rightarrow E\\le16$."
      ],
      "display": "16",
      "solution": "Each face has at least 4 edge-sides, and each edge is counted twice when summing face lengths: $4F\\le2E$, so $F\\le E/2$. Euler gives $V-E+F=2$, hence $F=2-V+E=E-8$ when $V=10$. Therefore $E-8\\le E/2$, which yields $E\\le16$. The bound is achieved by planar bipartite graphs such as $K_{2,8}$.",
      "insight": "For bipartite planar graphs no triangles exist, so faces have length at least 4; the resulting bound $E\\le2V-4$ is tighter than $E\\le3V-6$.",
      "tags": [
        "graphs",
        "planar",
        "euler"
      ],
      "animation": null,
      "answer": 16,
      "mistakes": [
        {
          "value": 24,
          "label": "Used 3V−6 bound",
          "feedback": "24 is the general simple-planar bound $3V-6$, which assumes triangular faces are allowed. Face length ≥4 gives $2V-4=16$.",
          "hint": "Use $4F\\le2E$ instead of $3F\\le2E$."
        },
        {
          "value": 20,
          "label": "Forgot factor 2 in face-edge count",
          "feedback": "Each edge borders two faces, giving $2E\\ge4F\\Rightarrow F\\le E/2$, not $F\\le E/4$.",
          "hint": "Double-count edge–face incidences."
        },
        {
          "value": 15,
          "label": "One below the bound",
          "feedback": "The inequality allows $E=16$, and it is achievable (e.g. $K_{2,8}$ is planar with 10 vertices and 16 edges).",
          "hint": "Solve $E-8\\le E/2$ exactly."
        }
      ]
    },
    {
      "id": "k5-nonplanar",
      "title": "Edge bound for 5 vertices",
      "topic": "Graphs",
      "skill": "Planarity · E ≤ 3V−6",
      "difficulty": "Core",
      "minutes": 3,
      "type": "numeric",
      "prompt": "For a simple planar graph on $V=5$ vertices, the inequality $E\\le3V-6$ gives an upper bound. What is that upper bound?",
      "hints": [
        "Substitute $V=5$ into $E\\le3V-6$.",
        "$3\\cdot5-6=15-6$.",
        "Notice $K_5$ has 10 edges and exceeds this bound, which is why $K_5$ is non-planar."
      ],
      "display": "9",
      "solution": "The simple-planar edge bound is $E\\le3V-6$. For $V=5$: $E\\le3(5)-6=9$. The complete graph $K_5$ has $\\binom52=10$ edges, one above the bound, so $K_5$ cannot be planar.",
      "insight": "Removing any single edge of $K_5$ leaves 9 edges — exactly at the bound (and indeed planar), so the inequality is sharp.",
      "tags": [
        "graphs",
        "planar",
        "extremal"
      ],
      "animation": null,
      "answer": 9,
      "mistakes": [
        {
          "value": 10,
          "label": "Used K₅ edge count",
          "feedback": "$K_5$ has 10 edges but is not planar; the planar bound is 9.",
          "hint": "Substitute V=5 into 3V−6."
        },
        {
          "value": 6,
          "label": "Used V or something else",
          "feedback": "Check the formula: $E\\le3V-6=15-6=9$.",
          "hint": "Multiply 3 by 5, then subtract 6."
        },
        {
          "value": 12,
          "label": "Miscalculated",
          "feedback": "$3\\cdot5-6=9$, not 12.",
          "hint": "15−6=9."
        }
      ]
    },
    {
      "id": "cooling-coffee",
      "title": "Newton's law of cooling",
      "topic": "Differential equations",
      "skill": "Exponential decay · modelling",
      "difficulty": "Challenge",
      "minutes": 5,
      "type": "numeric",
      "prompt": "Coffee at $90^\\circ$C is placed in a $20^\\circ$C room. After $10$ minutes it has cooled to $70^\\circ$C. Assuming Newton's law of cooling, how many minutes until it reaches $40^\\circ$C? Round to one decimal place.",
      "hints": [
        "Newton's law gives $T(t)=T_{\\text{room}}+(T_0-T_{\\text{room}})e^{-kt}$.",
        "Use $T(10)=70$: $70=20+70e^{-10k}$, so $e^{-10k}=5/7$.",
        "Set $T(t)=40$: $40=20+70e^{-kt}$, so $e^{-kt}=2/7$; solve using $k=-\\ln(5/7)/10$."
      ],
      "display": "10 ln(2/7) / ln(5/7) ≈ 37.2 min",
      "solution": "Newton's law gives $T(t)=20+70e^{-kt}$. From $T(10)=70$, $50=70e^{-10k}\\Rightarrow e^{-10k}=5/7$, so $k=-\\frac{1}{10}\\ln(5/7)\\approx0.03365$. For $T=40$: $20=70e^{-kt}\\Rightarrow e^{-kt}=2/7$. Taking logs, $t=\\frac{-\\ln(2/7)}{k}=\\frac{10\\ln(2/7)}{\\ln(5/7)}\\approx\\frac{10(-1.25276)}{-0.33647}\\approx37.23$ minutes.",
      "insight": "Cooling slows as the coffee approaches room temperature: the temperature gap shrinks exponentially, so the last 30 degrees take longer than the first 20.",
      "tags": [
        "differential-equations",
        "cooling",
        "exponential"
      ],
      "animation": null,
      "answer": 37.232283444107125,
      "tolerance": 0.15,
      "mistakes": [
        {
          "value": 25,
          "label": "Linear cooling",
          "feedback": "Linear interpolation assumes a constant rate; Newton's law makes the rate proportional to temperature difference, so cooling slows down. It takes longer than 25 min.",
          "hint": "Use $T(t)=20+70e^{-kt}$."
        },
        {
          "value": 20,
          "label": "Halved the gap",
          "feedback": "The temperature gap halves from 70 to 35 in some time, but the gap to 40°C is 20, not 35; compute with $2/7$.",
          "hint": "$T-20=20$ gives ratio $2/7$."
        },
        {
          "value": 30,
          "label": "Rough guess",
          "feedback": "Solve the exponential equation; exact t≈37.23 min.",
          "hint": "Use the ratio $e^{-10k}=5/7$ to find t for ratio $2/7$."
        }
      ]
    }
  ]
};
export const PROBLEMS_BY_ID = Object.fromEntries(INTERESTING_PROBLEMS.problems.map((p) => [p.id, p]));
export default INTERESTING_PROBLEMS;
