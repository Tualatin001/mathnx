// Auto-generated from extra_lessons.json — canonical content for the MathNX lessons UI.
export const EXTRA_LESSONS = {
  "id": "extra-topics",
  "title": "Beyond Calculus — visual topic lessons",
  "subtitle": "Number theory, complex numbers, linear algebra, quaternions, geometry and planar graphs, each matched to a lab and an animation where available",
  "level": "Cross-topic enrichment",
  "estimatedHours": "3–4 hours",
  "accent": "#855CF8",
  "outcomes": [
    "See connections between calculus and the rest of the math studio.",
    "Use a visual/animation first, then formal algebra, then drill practice."
  ],
  "howToUse": [
    "Pick a lesson after or alongside the matching lab.",
    "Predict the animation prompt, then play with the sliders.",
    "Try 3–5 procedural tasks and 1–2 interesting problems per lesson."
  ],
  "modules": [
    {
      "id": "extra-nt",
      "title": "Number theory",
      "blurb": "Modular cycles and inverses.",
      "lessons": [
        "nt-modular"
      ]
    },
    {
      "id": "extra-complex",
      "title": "Complex numbers",
      "blurb": "Euler's formula and waves from rotation.",
      "lessons": [
        "complex-euler"
      ]
    },
    {
      "id": "extra-la",
      "title": "Linear algebra",
      "blurb": "Eigenvectors and invariants.",
      "lessons": [
        "la-eigen"
      ]
    },
    {
      "id": "extra-quat",
      "title": "Quaternions",
      "blurb": "4D numbers for 3D rotation.",
      "lessons": [
        "quaternion-rotation"
      ]
    },
    {
      "id": "extra-geo",
      "title": "Geometry",
      "blurb": "Visual proofs, centres and conics.",
      "lessons": [
        "geometry-pythagoras"
      ]
    },
    {
      "id": "extra-graphs",
      "title": "Graph theory",
      "blurb": "Euler's formula and planarity.",
      "lessons": [
        "graphs-euler"
      ]
    }
  ],
  "lessons": [
    {
      "id": "nt-modular",
      "order": 1,
      "module": "extra-nt",
      "title": "Modular arithmetic: clocks, cycles and inverses",
      "subtitle": "Work with remainders like a number theorist",
      "minutes": 30,
      "level": "Core",
      "hook": "A clock is arithmetic with the 12s thrown away. Modular arithmetic turns that everyday observation into a power tool for remainders, divisibility, cryptography and huge powers — no giant calculator required.",
      "objectives": [
        "Reduce numbers and powers modulo m efficiently.",
        "Use divisibility rules and modular cycles.",
        "Find modular inverses and solve linear congruences.",
        "Apply Fermat's little theorem and Euler's theorem.",
        "Combine congruences with the Chinese Remainder Theorem."
      ],
      "sections": [
        {
          "kind": "concept",
          "heading": "Arithmetic on a clock",
          "body": "$a\\equiv b\\pmod m$ means $m$ divides $a-b$. Only the remainder matters, so you may reduce at every step: $(a+b)c\\equiv((a+b)\\bmod m)c\\pmod m$. Multiplication by $k$ on a clock of size $N$ sends position $n$ to $kn\\bmod N$; cycles of that permutation are the orbits in the animation."
        },
        {
          "kind": "formula",
          "heading": "Power tools",
          "body": "Fermat: for prime $p$ and $p\\nmid a$, $a^{p-1}\\equiv1\\pmod p$. Euler: $a^{\\varphi(m)}\\equiv1\\pmod m$ when $\\gcd(a,m)=1$. A linear congruence $ax\\equiv b\\pmod m$ has solutions iff $\\gcd(a,m)\\mid b$; then there are $\\gcd(a,m)$ solutions mod $m$.",
          "bullets": [
            "$\\varphi(p^k)=p^k-p^{k-1}$; $\\varphi$ is multiplicative on coprime factors.",
            "CRT: if $\\gcd(m,n)=1$, the pair $x\\equiv a\\pmod m$, $x\\equiv b\\pmod n$ has a unique solution mod $mn$.",
            "Divisibility: 9 by digit sum, 11 by alternating digit sum, 4 by last two digits, 8 by last three."
          ]
        },
        {
          "kind": "procedure",
          "heading": "Taming a huge power mod m",
          "body": "1. Reduce the base modulo m. 2. Compute a few powers until the pattern repeats (or use Fermat/Euler to reduce the exponent). 3. Reduce the exponent modulo the cycle length. 4. Read off the residue and sanity-check with a small computation."
        },
        {
          "kind": "insight",
          "heading": "Why gcd(k, N) decides everything",
          "body": "If $\\gcd(k,N)=1$, multiplication by $k$ has an inverse mod $N$, so the map is a permutation: no two residues collide. If $\\gcd(k,N)>1$, the map is not injective and its orbits are uneven. The modular clock makes this visible before any algebra."
        },
        {
          "kind": "caution",
          "heading": "Division needs care",
          "body": "You cannot blindly divide by a number not coprime to the modulus. From $6x\\equiv4\\pmod8$, dividing by 2 gives $3x\\equiv2\\pmod4$ (one solution mod4, two mod8: x=2,6), but dividing by 6 is invalid because 3 is not invertible mod8. Always check $\\gcd$ first."
        }
      ],
      "animation": {
        "id": "modular-clock",
        "note": "Slide N and k: coprime k gives a permutation; otherwise orbits merge."
      },
      "examples": [
        {
          "title": "Last two digits of a huge power",
          "problem": "Find $7^{2026}\\bmod100$.",
          "steps": [
            "$7^4=2401\\equiv1\\pmod{100}$.",
            "$2026=4\\cdot506+2$, so $7^{2026}\\equiv7^2=49\\pmod{100}$."
          ],
          "answer": "49",
          "takeaway": "Reduce the exponent modulo the cycle length."
        },
        {
          "title": "A modular inverse",
          "problem": "Solve $3x\\equiv1\\pmod7$.",
          "steps": [
            "$3\\cdot5=15\\equiv1\\pmod7$, so $x\\equiv5\\pmod7$."
          ],
          "answer": "5",
          "takeaway": "Inverses exist exactly when gcd(3,7)=1."
        },
        {
          "title": "Chinese Remainder Theorem",
          "problem": "Find $x$ with $x\\equiv2\\pmod3$, $x\\equiv3\\pmod5$, $x\\equiv2\\pmod7$ with $0\\le x<105$.",
          "steps": [
            "Combine mod3 and mod5: candidates 8,23,38,...; mod7 check: $23\\equiv2\\pmod7$.",
            "Since moduli are coprime, the solution is unique mod 105: $x=23$."
          ],
          "answer": "23",
          "takeaway": "Sunzi's classic problem: independent clocks combine by CRT."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Dividing a congruence when gcd > 1",
          "why": "Non-invertible multipliers create multiple/no solutions.",
          "fix": "Reduce only by gcd of coefficient and modulus, and adjust the number of solutions."
        },
        {
          "mistake": "Reducing the exponent modulo m instead of the cycle length",
          "why": "Fermat/Euler reduce exponents modulo p−1 or φ(m), not modulo p or m.",
          "fix": "Use Fermat for prime bases coprime to p: exponent mod p−1."
        },
        {
          "mistake": "Sign errors in residues",
          "why": "Negative residues should be shifted into 0..m−1.",
          "fix": "Add multiples of m until the residue lies in the requested range."
        }
      ],
      "practice": {
        "generators": [
          "nt-power-cycle",
          "nt-mod-inverse",
          "nt-crt"
        ],
        "interesting": [
          "last-two-7",
          "frobenius-5-7",
          "squares-mod-24",
          "crt-2521"
        ],
        "target": 8,
        "mastery": "Solve 6 of 8 modular tasks; reduce exponents using cycles or Fermat."
      },
      "recap": [
        "Congruences preserve sums and products; reduce at every step.",
        "Power cycles, Fermat/Euler and CRT turn huge arithmetic into small cycles.",
        "Check gcd before dividing; count solutions when non-coprime."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Contemporary Mathematics, Ch. Real Number Systems & Number Theory",
          "note": "Modular arithmetic and number theory chapter."
        },
        {
          "label": "AoPS Wiki: Modular arithmetic",
          "note": "Competition-style modular tricks and examples."
        }
      ],
      "tools": [
        {
          "label": "Number Theory Lab (aux extension)",
          "href": "#/labs/numbertheory",
          "note": "If the auxiliary Number Theory Lab is merged: modular, divisibility and congruence drills."
        },
        {
          "label": "Graph Studio",
          "href": "#/studio",
          "note": "Plot periodic cycles as functions to connect with waves."
        }
      ]
    },
    {
      "id": "complex-euler",
      "order": 2,
      "module": "extra-complex",
      "title": "Euler's formula: where rotations become waves",
      "subtitle": "Complex numbers, polar multiplication and the most beautiful equation",
      "minutes": 30,
      "level": "Core",
      "hook": "Multiply by $i$ twice and you turn around: $i^2=-1$. That is a quarter-turn rotation. Once complex numbers are understood as rotations and scalings, Euler's formula $e^{i\\theta}=\\cos\\theta+i\\sin\\theta$ becomes inevitable.",
      "objectives": [
        "Represent complex numbers in rectangular and polar form.",
        "Multiply, divide and raise complex numbers using moduli and arguments.",
        "Use De Moivre's theorem and understand roots of unity.",
        "Interpret Euler's formula geometrically and connect it to trig identities.",
        "Explain why $e^{i\\pi}=-1$ and what $i^i$ means."
      ],
      "sections": [
        {
          "kind": "concept",
          "heading": "The Argand plane",
          "body": "$z=a+bi$ is a point $(a,b)$ and a vector from the origin. Its modulus $|z|=r=\\sqrt{a^2+b^2}$ is length; its argument $\\theta$ is direction. Adding complex numbers adds vectors; multiplying multiplies lengths and adds angles: $(re^{i\\alpha})(se^{i\\beta})=rse^{i(\\alpha+\\beta)}$."
        },
        {
          "kind": "formula",
          "heading": "Euler & De Moivre",
          "body": "$$e^{i\\theta}=\\cos\\theta+i\\sin\\theta,\\qquad (re^{i\\theta})^n=r^ne^{in\\theta}.$$",
          "bullets": [
            "$|z|^2=zz^*=a^2+b^2$; division: $\\frac{z}{w}=\\frac{zw^*}{|w|^2}$.",
            "Euler's identity: $e^{i\\pi}+1=0$ (a half-turn lands at −1).",
            "Roots of unity: $z^n=1$ has $n$ roots $e^{2\\pi ik/n}$ spaced around the unit circle.",
            "Since $e^{i\\theta}=\\cos\\theta+i\\sin\\theta$, trig identities follow by comparing real/imaginary parts of exponentials."
          ]
        },
        {
          "kind": "insight",
          "heading": "Rotation is multiplication",
          "body": "Multiplying every point in the plane by $e^{i\\theta}$ rotates the whole plane by $\\theta$. Applying it twice gives $e^{2i\\theta}$. The animation's rotating point casts shadows: the real-coordinate shadow traces $\\cos\\theta$, the imaginary one traces $\\sin\\theta$. Waves are rotating phasors viewed from the side."
        },
        {
          "kind": "caution",
          "heading": "Angles and branches",
          "body": "Arguments are defined modulo $2\\pi$; writing $z=re^{i\\theta}$ needs a chosen branch. When taking $n$th roots, forgetting the $n$ different angles loses solutions. Also $|z|$ is always nonnegative, and $z^*=a-bi$ reflects across the real axis."
        }
      ],
      "animation": {
        "id": "phasor-euler",
        "note": "Rotate e^{iθ} and watch its projections draw cos θ and sin θ."
      },
      "examples": [
        {
          "title": "Multiply in polar form",
          "problem": "Compute $(1+i)^8$.",
          "steps": [
            "$1+i=\\sqrt2e^{i\\pi/4}$.",
            "$(\\sqrt2e^{i\\pi/4})^8=(\\sqrt2)^8e^{2i\\pi}=16$."
          ],
          "answer": "16",
          "takeaway": "Polar form turns powers into exponent multiplication."
        },
        {
          "title": "Roots of unity",
          "problem": "How many distinct complex solutions does $z^6=1$ have, and which are non-real?",
          "steps": [
            "Six roots $e^{2\\pi ik/6}$, $k=0,\\ldots,5$.",
            "Real roots: $k=0$ ($1$) and $k=3$ ($-1$).",
            "Non-real count: 4."
          ],
          "answer": "4 non-real roots",
          "takeaway": "Roots of unity form a regular n-gon on the unit circle."
        },
        {
          "title": "What is $i^i$?",
          "problem": "Evaluate $i^i$ using the principal branch.",
          "steps": [
            "Write $i=e^{i\\pi/2}$.",
            "$i^i=(e^{i\\pi/2})^i=e^{-\\pi/2}$.",
            "It is real and about 0.20788."
          ],
          "answer": "$e^{-\\pi/2}\\approx0.2079$",
          "takeaway": "Complex exponents can produce surprising real values; branch choice adds multiples."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Adding arguments when multiplying without checking moduli",
          "why": "Multiplication multiplies moduli and adds arguments.",
          "fix": "Use polar form $(r,\\theta)$: output $(rs,\\alpha+\\beta)$."
        },
        {
          "mistake": "Ignoring multiple roots",
          "why": "A degree-n polynomial has n complex roots counted with multiplicity.",
          "fix": "For $z^n=w$, include all n angles $\\theta+2\\pi k$ over $n$."
        },
        {
          "mistake": "Treating $e^{i\\theta}$ as a real exponential",
          "why": "Its value lies on the unit circle.",
          "fix": "Expand via Euler: real part $\\cos\\theta$, imaginary $\\sin\\theta$."
        }
      ],
      "practice": {
        "generators": [
          "complex-power",
          "complex-roots-unity",
          "complex-modulus"
        ],
        "interesting": [
          "i-to-i",
          "rotation-eigen-sum",
          "taylor-sin-degree"
        ],
        "target": 8,
        "mastery": "Solve 6 of 8 complex-number tasks; convert fluidly between forms."
      },
      "recap": [
        "Complex multiplication = scale + rotate; Euler's formula packages this as e^{iθ}.",
        "De Moivre powers/roots; roots of unity lie on the unit circle.",
        "Comparing real and imaginary parts of exponentials yields trig identities."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Precalculus, Polar & Complex sections",
          "note": "Polar form, De Moivre and roots."
        },
        {
          "label": "3Blue1Brown, Euler/Fourier visual series",
          "note": "Visual phasor intuition."
        }
      ],
      "tools": [
        {
          "label": "Complex Lab",
          "href": "#/labs/complex",
          "note": "Drag z and w on the Argand plane to see products, quotients and powers."
        }
      ]
    },
    {
      "id": "la-eigen",
      "order": 3,
      "module": "extra-la",
      "title": "Eigenvectors: directions that refuse to turn",
      "subtitle": "Read linear maps through determinants, traces and invariant lines",
      "minutes": 30,
      "level": "Core",
      "hook": "Most vectors get knocked off their line by a matrix. An eigenvector is special: the matrix only stretches or flips it. Finding these invariant directions explains matrix powers, stability, vibrations and quantum observables.",
      "objectives": [
        "Compute determinants, traces and eigenvalues of 2×2 matrices.",
        "Find eigenvectors and interpret them geometrically.",
        "Use eigenvalues to compute matrix powers elegantly.",
        "Connect rotation matrices to complex eigenvalues.",
        "Explain determinant as area scale and trace as sum of eigenvalues."
      ],
      "sections": [
        {
          "kind": "formula",
          "heading": "The eigen equation",
          "body": "$A\\mathbf v=\\lambda\\mathbf v$ with $\\mathbf v\\ne\\mathbf0$. Rewrite $(A-\\lambda I)\\mathbf v=\\mathbf0$; nonzero solutions exist exactly when $\\det(A-\\lambda I)=0$. For a 2×2 matrix this is $\\lambda^2-(\\operatorname{tr}A)\\lambda+\\det A=0$.",
          "bullets": [
            "$\\det A=ad-bc$ is the signed area scaling factor; $\\det A=0$ collapses the plane.",
            "$\\operatorname{tr}A=\\lambda_1+\\lambda_2$, $\\det A=\\lambda_1\\lambda_2$ (for 2×2).",
            "Distinct eigenvalues → eigenvectors form a basis, so $A=PDP^{-1}$.",
            "A rotation by $90^\\circ$ has $\\lambda^2+1=0$: complex eigenvalues $\\pm i$."
          ]
        },
        {
          "kind": "procedure",
          "heading": "Finding eigenvalues and eigenvectors",
          "body": "1. Form the characteristic equation $\\det(A-\\lambda I)=0$ and solve for $\\lambda$. 2. For each eigenvalue, solve $(A-\\lambda I)\\mathbf v=0$ (one free parameter gives an eigenline). 3. Check at least one eigenpair by multiplying $A\\mathbf v$."
        },
        {
          "kind": "insight",
          "heading": "Powers and Fibonacci",
          "body": "If $A=PDP^{-1}$ with diagonal $D$ holding eigenvalues, then $A^n=PD^nP^{-1}$: raising to a huge power just raises each eigenvalue to that power. The Fibonacci matrix $\\begin{pmatrix}1&1\\\\1&0\\end{pmatrix}$ has eigenvalues $\\frac{1\\pm\\sqrt5}{2}$, so Fibonacci numbers inherit the golden ratio."
        },
        {
          "kind": "caution",
          "heading": "Real matrices can have complex eigenvalues",
          "body": "A 90° rotation has no real eigenvector because every real direction turns. Complex eigenvalues still control rotation-plus-scaling and link directly to Euler's formula. Also, an eigenvalue can be repeated without giving two independent eigenvectors (shear matrices)."
        }
      ],
      "animation": null,
      "examples": [
        {
          "title": "Eigenvalues of a symmetric matrix",
          "problem": "Find eigenvalues and eigenvectors of $A=\\begin{pmatrix}2&1\\\\1&2\\end{pmatrix}$.",
          "steps": [
            "$\\det(A-\\lambda I)=(2-\\lambda)^2-1=\\lambda^2-4\\lambda+3=0$.",
            "$\\lambda=1$ or $\\lambda=3$.",
            "For $\\lambda=1$: $(A-I)v=0$ gives $v\\propto(1,-1)$. For $\\lambda=3$: $v\\propto(1,1)$."
          ],
          "answer": "$\\lambda=1$ along $(1,-1)$; $\\lambda=3$ along $(1,1)$",
          "takeaway": "Symmetric matrices have orthogonal eigenvectors — the map stretches along perpendicular axes."
        },
        {
          "title": "A rotation with complex eigenvalues",
          "problem": "Find the eigenvalues of $R=\\begin{pmatrix}0&-1\\\\1&0\\end{pmatrix}$ and interpret them.",
          "steps": [
            "Characteristic equation $\\lambda^2+1=0$, so $\\lambda=\\pm i$.",
            "No real eigenvectors; the map is a 90° rotation (modulus 1, angle ±π/2)."
          ],
          "answer": "$\\lambda=\\pm i$",
          "takeaway": "Complex eigenvalues encode rotation; modulus gives scaling, argument gives angle."
        },
        {
          "title": "Determinant and area",
          "problem": "A matrix sends $(1,0)$ to $(3,1)$ and $(0,1)$ to $(1,2)$. Find its determinant and whether orientation flips.",
          "steps": [
            "Columns give $A=\\begin{pmatrix}3&1\\\\1&2\\end{pmatrix}$.",
            "$\\det=6-1=5>0$: area scales by 5, orientation preserved."
          ],
          "answer": "det = 5, orientation preserved",
          "takeaway": "Determinant = signed area of the parallelogram spanned by the columns."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Forgetting to subtract λI before taking determinant",
          "why": "The eigen equation uses A−λI, not A.",
          "fix": "Write $(A-\\lambda I)$ explicitly before computing the determinant."
        },
        {
          "mistake": "Assuming every matrix is diagonalizable",
          "why": "Repeated eigenvalues may yield only one eigenvector.",
          "fix": "Check for two independent eigenvectors; otherwise use Jordan form or matrix functions."
        },
        {
          "mistake": "Sign error in determinant ad−bc",
          "why": "Swapped off-diagonal terms change the sign.",
          "fix": "Use $ad-bc$; test with a reflection matrix whose determinant must be −1."
        }
      ],
      "practice": {
        "generators": [
          "la-det-2x2",
          "la-eigen-trace"
        ],
        "interesting": [
          "matrix-fibonacci",
          "rotation-eigen-sum"
        ],
        "target": 8,
        "mastery": "Solve 6 of 8 matrix/eigen tasks; connect determinant, trace and geometry."
      },
      "recap": [
        "Eigenvalues solve det(A−λI)=0; eigenvectors are invariant directions.",
        "Trace = sum of eigenvalues; determinant = product = signed area scale.",
        "Matrix powers via diagonalization; complex eigenvalues = rotations."
      ],
      "furtherReading": [
        {
          "label": "Interactive Linear Algebra (Margalit & Rabinoff-Goldman)",
          "note": "Free interactive textbook with eigen-visualisations."
        },
        {
          "label": "Immersive Math, Ch. 5–7",
          "note": "Visual chapters on determinants, eigenvalues and eigenvectors."
        }
      ],
      "tools": [
        {
          "label": "Transform Lab",
          "href": "#/transform",
          "note": "Morph a 2×2 matrix and watch grid lines, area and orientation change live."
        },
        {
          "label": "Matrix Forge",
          "href": "#/practice?mode=matrix",
          "note": "Read matrices from transformed planes."
        }
      ]
    },
    {
      "id": "quaternion-rotation",
      "order": 4,
      "module": "extra-quat",
      "title": "Quaternions: 4D numbers that rotate 3D space",
      "subtitle": "Hamilton products, the double cover and the half-angle sandwich",
      "minutes": 25,
      "level": "Core",
      "hook": "Three-dimensional rotations are awkward with Euler angles (gimbal lock!) and messy with matrices. Quaternions encode a rotation with four numbers and one axis–angle formula — and compose by simple multiplication.",
      "objectives": [
        "Multiply quaternions using the Hamilton rules.",
        "Compute sums, conjugates, norms and inverses.",
        "Apply the half-angle sandwich $qvq^*$ to rotate a vector.",
        "Read the rotation angle and axis from a unit quaternion.",
        "Explain why S³ double-covers rotations and where quaternions are used."
      ],
      "sections": [
        {
          "kind": "formula",
          "heading": "Hamilton's rules",
          "body": "$q=a+bi+cj+dk$ with $i^2=j^2=k^2=ijk=-1$ and $ij=k$, $ji=-k$ (cyclic $i\\to j\\to k\\to i$). Multiplication is **not** commutative: $ij\\ne ji$.",
          "bullets": [
            "Product: $(a+\\mathbf u)(b+\\mathbf v)=(ab-\\mathbf u\\cdot\\mathbf v)+(a\\mathbf v+b\\mathbf u+\\mathbf u\\times\\mathbf v)$.",
            "Conjugate $q^*=a-bi-cj-dk$; norm $|q|^2=q q^*=a^2+b^2+c^2+d^2$.",
            "Unit quaternion: $|q|=1$; inverse $q^{-1}=q^*/|q|^2$.",
            "Rotation: $v\\to qvq^*$ for $q=\\cos(\\theta/2)+\\mathbf u\\sin(\\theta/2)$ rotates by $\\theta$ about unit axis $\\mathbf u$."
          ]
        },
        {
          "kind": "insight",
          "heading": "Half the angle, double the cover",
          "body": "The quaternion angle is $\\theta/2$, not $\\theta$: that is why $q$ and $-q$ describe the same rotation, and why the unit quaternions $S^3$ double-cover the rotation group $SO(3)$. The Quaternion Lab shows the axis, arc and rotated vector; composing two rotations corresponds to one quaternion multiplication."
        },
        {
          "kind": "procedure",
          "heading": "Rotating a vector",
          "body": "1. Write the rotation as unit $q=\\cos(\\theta/2)+\\mathbf u\\sin(\\theta/2)$. 2. Treat the vector $v$ as pure quaternion $0+\\mathbf v$. 3. Compute $qvq^*$ using Hamilton multiplication. 4. Read off the vector part. Check: lengths are preserved and the component along $\\mathbf u$ is unchanged."
        },
        {
          "kind": "caution",
          "heading": "Order matters and conjugate order matters",
          "body": "Rotations compose left-to-right differently from matrices; $q$ and $-q$ represent the same rotation; and $qvq^*$ is not the same as $q^*vq$ (which rotates the opposite way). Keep track of which quaternion acts first."
        }
      ],
      "animation": null,
      "examples": [
        {
          "title": "A basis product",
          "problem": "Compute $ij$ and $ji$.",
          "steps": [
            "Hamilton rules: $ij=k$.",
            "$ji=-k$ (anticommutation of distinct imaginary units)."
          ],
          "answer": "$ij=k$, $ji=-k$",
          "takeaway": "Non-commutativity is the price — and the feature — of 3D rotations."
        },
        {
          "title": "A 120° rotation",
          "problem": "Let $q=\\frac{1+i+j+k}{2}$. Find its rotation angle and axis, and where $i$ lands.",
          "steps": [
            "$|q|=\\frac12\\sqrt{1+1+1+1}=1$.",
            "$\\cos(\\theta/2)=\\frac12\\Rightarrow\\theta/2=60^\\circ\\Rightarrow\\theta=120^\\circ$.",
            "Axis direction $(1,1,1)$; rotation cycles $i\\to j\\to k\\to i$."
          ],
          "answer": "120° about $(1,1,1)$; $i\\to j$",
          "takeaway": "A cube's body-diagonal symmetry is a single quaternion."
        },
        {
          "title": "Quaternion product norm",
          "problem": "If $|q|=2$ and $|r|=3$, what is $|qr|$?",
          "steps": [
            "Quaternion norm is multiplicative: $|qr|=|q||r|=6$."
          ],
          "answer": "6",
          "takeaway": "Multiplicativity makes unit quaternions a group under multiplication."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Multiplying quaternions component-wise",
          "why": "Imaginary units anticommute and cross terms add vector cross products.",
          "fix": "Use the full Hamilton formula or the scalar/vector dot–cross form."
        },
        {
          "mistake": "Using the rotation angle directly in cos/sin",
          "why": "The sandwich qvq* applies twice the quaternion angle.",
          "fix": "For rotation θ, use cos(θ/2)+u sin(θ/2)."
        },
        {
          "mistake": "Forgetting to normalize q",
          "why": "A non-unit quaternion scales vectors by |q|².",
          "fix": "Divide by the norm (or use q^{-1} form $qvq^{-1}$)."
        }
      ],
      "practice": {
        "generators": [
          "quat-rotation-angle"
        ],
        "interesting": [
          "quaternion-body-diagonal"
        ],
        "target": 6,
        "mastery": "Solve 4 of 6 quaternion tasks, including one sandwich rotation."
      },
      "recap": [
        "Quaternions extend complex numbers with three imaginary units; multiplication is non-commutative.",
        "q = cos(θ/2)+u sin(θ/2) rotates by θ about u via qvq*.",
        "Unit quaternions double-cover SO(3) and are standard in graphics, robotics and navigation."
      ],
      "furtherReading": [
        {
          "label": "Quaternion Lab fact cards",
          "note": "S³ double cover, Hopf fibration and Apollo/GPS use cases."
        },
        {
          "label": "3Blue1Brown, 'Quaternions and 3D rotation' series",
          "note": "Visual explanation of half-angle and double cover."
        }
      ],
      "tools": [
        {
          "label": "Quaternion Lab",
          "href": "#/labs/quaternion",
          "note": "Orbit the 3D stage and drag the axis/angle controls to see qvq* live."
        }
      ]
    },
    {
      "id": "geometry-pythagoras",
      "order": 5,
      "module": "extra-geo",
      "title": "Geometry: proofs, centres and the 3–4–5 triangle",
      "subtitle": "See why theorems are true, then compute with triangle centres and curves",
      "minutes": 30,
      "level": "Core",
      "hook": "Geometry is where algebra becomes pictures. A proof without words can convince in seconds; a coordinate calculation can answer precisely. This lesson pairs both — starting with Pythagoras and moving through triangle centres and conics.",
      "objectives": [
        "Explain a visual proof of the Pythagorean theorem via rearrangement.",
        "Use the law of sines/cosines and Heron's formula.",
        "Locate centroid, circumcenter, orthocenter and incenter; use their radii/ratios.",
        "Recognise conic sections from equations and extract their defining features.",
        "Use reflection and symmetry to shorten computation."
      ],
      "sections": [
        {
          "kind": "concept",
          "heading": "Proof by rearrangement",
          "body": "Two arrangements of four congruent right triangles inside the same $(a+b)\\times(a+b)$ square leave different empty regions: two squares $a^2$ and $b^2$, or one tilted square $c^2$. Because the triangles and outer square are unchanged, the empty areas must match: $a^2+b^2=c^2$. The animation lets you slide between the two configurations."
        },
        {
          "kind": "formula",
          "heading": "Triangle toolkit",
          "body": "Law of cosines: $c^2=a^2+b^2-2ab\\cos C$. Law of sines: $\\frac{a}{\\sin A}=\\frac{b}{\\sin B}=\\frac{c}{\\sin C}=2R$ (circumradius). Area $\\Delta=\\frac12ab\\sin C=rs=\\frac{abc}{4R}$ where $r$ is inradius and $s$ semiperimeter. Heron: $\\Delta=\\sqrt{s(s-a)(s-b)(s-c)}$.",
          "bullets": [
            "Centroid $G=(A+B+C)/3$; divides medians $2:1$.",
            "Circumcenter: intersection of perpendicular bisectors, equidistant from vertices.",
            "Incenter: angle-bisector intersection; equidistant from sides (radius $r=\\Delta/s$).",
            "Euler line: centroid, circumcenter and orthocenter are collinear."
          ]
        },
        {
          "kind": "procedure",
          "heading": "Decoding a conic",
          "body": "Complete the square in $x$ and $y$ to rewrite $Ax^2+Cy^2+Dx+Ey+F=0$ in centre form. Compare squared coefficients: equal positive → circle; positive unequal → ellipse; opposite signs → hyperbola; only one squared variable → parabola. Extract centre, axes, foci using $c^2=|a^2-b^2|$ (with the appropriate sign) and eccentricity $e=c/a$."
        },
        {
          "kind": "insight",
          "heading": "Reflection shortcuts",
          "body": "To find the shortest broken path from $A$ to a line and then to $B$, reflect $B$ across the line and draw a straight segment: the straight line is shortest, and symmetry restores the true path. The same idea explains why a billiard ball bounces with equal angles and why the ellipse's foci have equal total path length."
        },
        {
          "kind": "caution",
          "heading": "Centres are not interchangeable",
          "body": "The circumcenter can lie outside an obtuse triangle; the incenter is always inside; the orthocenter coincides with the circumcenter only in equilateral triangles. Check which distances/ratios a problem asks for: $R$ uses $abc/(4\\Delta)$, $r$ uses $\\Delta/s$."
        }
      ],
      "animation": {
        "id": "pythagoras-pieces",
        "note": "Slide the rearrange control: 9 + 16 in the left arrangement becomes 25 in the tilted square."
      },
      "examples": [
        {
          "title": "Heron and radii of 13–14–15",
          "problem": "A triangle has sides $13,14,15$. Find its area, inradius and circumradius.",
          "steps": [
            "$s=(13+14+15)/2=21$.",
            "Heron: $\\sqrt{21\\cdot8\\cdot7\\cdot6}=\\sqrt{7056}=84$.",
            "$r=\\Delta/s=84/21=4$.",
            "$R=abc/(4\\Delta)=2730/336=65/8=8.125$."
          ],
          "answer": "area 84, r = 4, R = 65/8",
          "takeaway": "The 13–14–15 triangle is the classic Heronian example with integer area and inradius."
        },
        {
          "title": "Circumradius from a side and angle",
          "problem": "A triangle has side $c=10$ opposite angle $C=30^\\circ$. Find its circumradius.",
          "steps": [
            "Extended law of sines: $c/\\sin C=2R$.",
            "$2R=10/(1/2)=20\\Rightarrow R=10$."
          ],
          "answer": "10",
          "takeaway": "One side and its opposite angle determine the circumcircle."
        },
        {
          "title": "Shortest reflected path",
          "problem": "Find the shortest path from $A(1,1)$ to the x-axis and then to $B(5,3)$.",
          "steps": [
            "Reflect $B$ across the x-axis to $B'(5,-3)$.",
            "Distance $AB'=\\sqrt{4^2+4^2}=4\\sqrt2$.",
            "The crossing point is where segment $AB'$ meets $y=0$: parameter $t=1/(1+3)=1/4$, x=1+4(1/4)=2, so touch at $(2,0)$."
          ],
          "answer": "$4\\sqrt2\\approx5.657$",
          "takeaway": "Unfold the reflection to replace a bent path by a straight line."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Using diameter instead of radius in area formulas",
          "why": "Area is $\\pi r^2$, circumference is $2\\pi r$.",
          "fix": "Convert diameter to radius first; write $r=d/2$ explicitly."
        },
        {
          "mistake": "Confusing circumradius and inradius",
          "why": "Circumradius uses vertices, inradius uses sides.",
          "fix": "$R=abc/(4\\Delta)$; $r=\\Delta/s$."
        },
        {
          "mistake": "Forgetting the obtuse case in SSA",
          "why": "Two triangles may satisfy side-side-angle data.",
          "fix": "Check whether the supplementary angle also produces a valid triangle."
        },
        {
          "mistake": "Swapping a and b in conic denominators",
          "why": "The larger denominator is the semi-major axis squared.",
          "fix": "Identify which variable has the larger denominator; for a vertical ellipse, x and y swap roles."
        }
      ],
      "practice": {
        "generators": [
          "geo-point-plane"
        ],
        "interesting": [
          "golden-diagonal",
          "circle-lens",
          "heron-13-14-15",
          "reflection-path"
        ],
        "target": 8,
        "mastery": "Solve 6 of 8 geometry tasks with a diagram or reflection sketch."
      },
      "recap": [
        "Rearrangement proves a²+b²=c²; law of sines/cosines + Heron cover triangle computation.",
        "Triangle centres have distinct roles; know R, r, centroid and Euler line.",
        "Conics are classified by completing the square; reflection turns broken paths into straight lines."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Contemporary Mathematics, Geometry chapter",
          "note": "Visual geometry and proofs."
        },
        {
          "label": "Geometry Lab reference cards",
          "note": "Triangle centres, section formula, conics and plane normal form."
        }
      ],
      "tools": [
        {
          "label": "Geometry Lab",
          "href": "#/labs/geometry",
          "note": "Drag a triangle to see all four centres, circumcircle, incircle and Euler line live."
        }
      ]
    },
    {
      "id": "graphs-euler",
      "order": 6,
      "module": "extra-graphs",
      "title": "Planar graphs & Euler's formula",
      "subtitle": "Why V − E + F = 2 — and what it forbids",
      "minutes": 25,
      "level": "Core",
      "hook": "Draw points and connect some pairs without crossing edges. Count vertices, edges and regions. For any connected planar drawing, $V-E+F=2$ — a simple invariant that rules out wiring diagrams, constrains Platonic solids and powers map colouring.",
      "objectives": [
        "Count vertices, edges and faces of a connected planar graph.",
        "Use Euler's formula for graphs with multiple components and for polyhedra.",
        "Apply the face-length inequality to bound edges and prove non-planarity.",
        "Classify the five Platonic solids and their duals.",
        "Explain how adding an edge that closes a cycle creates a new face."
      ],
      "sections": [
        {
          "kind": "formula",
          "heading": "Euler's formula and its consequences",
          "body": "For a connected planar graph drawn without crossings, $V-E+F=2$, where $F$ counts the outer face too. For a graph with $C$ components, $V-E+F=1+C$. Trees: $E=V-1$, $F=1$.",
          "bullets": [
            "If every face has length at least $k\\ge3$, then $kF\\le2E$; combine with Euler to bound $E\\le\\frac{k}{k-2}(V-2)$. For simple graphs $k=3$: $E\\le3V-6$; for bipartite/quadrangulations $k=4$: $E\\le2V-4$.",
            "$K_5$ and $K_{3,3}$ violate these bounds, so they are non-planar (Kuratowski's theorem says these are the two obstructions).",
            "Platonic solids: $(V,E,F)$ are $(4,6,4)$, $(8,12,6)$, $(6,12,8)$, $(20,30,12)$, $(12,30,20)$; dual swaps $V$ and $F$."
          ]
        },
        {
          "kind": "concept",
          "heading": "Build a graph edge by edge",
          "body": "Start with a spanning tree: $V$ vertices, $V-1$ edges, one outer face. Each extra edge joins two vertices already connected, closing a cycle and splitting one face into two: $E$ increases by 1 and $F$ increases by 1 together. Therefore $V-E+F$ never changes — its value is $V-(V-1)+1=2$. The animation builds $K_4$ this way."
        },
        {
          "kind": "procedure",
          "heading": "Counting faces safely",
          "body": "1. Check the drawing is planar (no crossings; redraw if needed). 2. Count $V$ and $E$ carefully (parallel edges count separately; loops add 1 edge and may add a face). 3. Use $F=2-V+E$ rather than trying to count every region, especially with nested components. 4. For disconnected graphs use $F=1+C-V+E$."
        },
        {
          "kind": "caution",
          "heading": "The outer face counts — and components shift the constant",
          "body": "Forgetting the unbounded outer face gives $F$ one too small. Adding an isolated vertex or a separate component changes the formula to $1+C$: test with two disjoint trees ($V=6,E=4$: $F=1$, and $1+2-6+4=1$). Face-length inequalities require each face boundary to have at least $k$ edges; bridges traversed twice can break that assumption in multigraphs."
        }
      ],
      "animation": {
        "id": "euler-characteristic",
        "note": "Add the three remaining K₄ edges: each new edge adds one face, keeping V−E+F=2."
      },
      "examples": [
        {
          "title": "Missing faces",
          "problem": "A connected planar graph has $V=9$ and $E=14$. How many faces including the outer face?",
          "steps": [
            "$F=2-V+E=2-9+14=7$."
          ],
          "answer": "7",
          "takeaway": "Rearrange Euler instead of drawing every region."
        },
        {
          "title": "Bipartite planar bound",
          "problem": "A simple planar graph has $V=10$ and all faces (including the outer) have length at least 4. What is the maximum number of edges?",
          "steps": [
            "Every face length ≥4 gives $4F\\le2E\\Rightarrow F\\le E/2$.",
            "Euler: $V-E+F=2\\Rightarrow F=E-8$.",
            "$E-8\\le E/2\\Rightarrow E\\le16$. Achievable (e.g. $K_{2,8}$ is planar)."
          ],
          "answer": "16",
          "takeaway": "Face-length inequalities turn a local constraint into a global edge bound."
        },
        {
          "title": "Platonic dual",
          "problem": "The cube has $V=8,E=12,F=6$. What are $(V,E,F)$ of its dual?",
          "steps": [
            "The dual swaps vertices and faces while keeping edges: $(V',E',F')=(F,E,V)=(6,12,8)$, the octahedron."
          ],
          "answer": "$(6,12,8)$",
          "takeaway": "Duality swaps the roles of vertices and faces."
        }
      ],
      "commonMistakes": [
        {
          "mistake": "Forgetting the outer face",
          "why": "Euler's F includes the unbounded region.",
          "fix": "Always add 1 for the outer face when counting manually."
        },
        {
          "mistake": "Using V−E+F=2 for disconnected graphs",
          "why": "The constant depends on the number of components.",
          "fix": "Use $V-E+F=1+C$; reduce or add components carefully."
        },
        {
          "mistake": "Applying E≤3V−6 to low-face-length multigraphs",
          "why": "The derivation assumes each face has length at least 3.",
          "fix": "Check simple/no bridges or use the appropriate face-length bound."
        }
      ],
      "practice": {
        "generators": [
          "graph-euler-count"
        ],
        "interesting": [
          "planar-bipartite-max",
          "k5-nonplanar"
        ],
        "target": 8,
        "mastery": "Solve 6 of 8 Euler/planarity counts correctly."
      },
      "recap": [
        "Connected planar: V − E + F = 2 (outer face included); components: 1 + C.",
        "Each cycle-closing edge adds one face; face-length bounds prove non-planarity.",
        "Platonic solids are the five regular planar polyhedra; duals swap V and F."
      ],
      "furtherReading": [
        {
          "label": "OpenStax Contemporary Mathematics, Graph Theory chapter",
          "note": "Planar graphs, Euler and graph applications."
        },
        {
          "label": "Graph Lab reference cards",
          "note": "Euler, duality, Steinitz and Platonic solids."
        }
      ],
      "tools": [
        {
          "label": "Graph Lab",
          "href": "#/labs/graphs",
          "note": "Edit a planar graph, drag vertices, colour faces and inspect the dual."
        }
      ]
    }
  ]
};
export default EXTRA_LESSONS;
