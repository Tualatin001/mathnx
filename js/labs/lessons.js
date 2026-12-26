/**
 * Mini-lessons for the six interactive labs (from the aux/newversion pack),
 * rendered as a collapsible fold beneath each lab header.
 */
import { icon } from '../icons.js';
import { renderMathText, renderInlineMathText } from '../math/tex.js';

/* Auto-generated lab lesson cards adapted from aux/newversion/course/extra_lessons.js.
 * Shape matches the lesson object in js/quiz/calculus.js (intro, bigIdeas,
 * formulas, example, pitfalls) so the course lesson renderer can be reused.
 */
export const LAB_LESSONS = {
  "trig": {
    "labId": "trig",
    "title": "Trigonometry: the unit circle is a wave machine",
    "intro": "Where do sin, cos and tan actually live? Spin a point around a unit circle and its height and width trace the wave graphs — identities become statements about one rotating point.",
    "bigIdeas": [
      "Coordinates on the unit circle are (cos θ, sin θ); the Pythagorean identity is just x²+y²=1.",
      "Tan is the slope sin θ / cos θ; signs follow the ASTC quadrant pattern.",
      "Periodic waves y = A sin(B(x−C)) + D are scaled, shifted and translated copies of the unit-circle motion."
    ],
    "formulas": [
      "$\\sin^2\\theta + \\cos^2\\theta = 1$",
      "$\\sin(\\alpha\\pm\\beta) = \\sin\\alpha\\cos\\beta \\pm \\cos\\alpha\\sin\\beta$",
      "$\\cos 2\\theta = 1 - 2\\sin^2\\theta = 2\\cos^2\\theta - 1$",
      "Small-angle limit: $\\lim_{\\theta\\to0} \\frac{\\sin\\theta}{\\theta}=1$ (radians)"
    ],
    "example": {
      "title": "Solve sin(2θ) = 1/2 on [0°, 360°)",
      "steps": [
        "Let u = 2θ. sin u = 1/2 has u = 30° or 150° plus multiples of 360°.",
        "Since θ ∈ [0°, 360°), u ∈ [0°, 720°): u = 30°, 150°, 390°, 510°.",
        "Divide by 2: θ = 15°, 75°, 195°, 255° — four solutions."
      ]
    },
    "pitfalls": [
      "Forgetting the period when solving trig equations — double-angle equations need all solutions for 2θ before dividing.",
      "Using degrees inside the sin θ / θ limit; calculus trig formulas assume radians.",
      "Losing a sign when taking a square root (e.g. sin²θ = 1/4 gives sin θ = ±1/2)."
    ],
    "animation": null,
    "lessonId": "lab-trig"
  },
  "complex": {
    "labId": "complex-euler",
    "title": "Complex numbers: Euler's formula & waves from rotation",
    "intro": "Multiply by $i$ twice and you turn around: $i^2=-1$. That is a quarter-turn rotation. Once complex numbers are understood as rotations and scalings, Euler's formula $e^{i\\theta}=\\cos\\theta+i\\sin\\theta$ becomes inevitable.",
    "bigIdeas": [
      "Represent complex numbers in rectangular and polar form.",
      "Multiply, divide and raise complex numbers using moduli and arguments.",
      "Use De Moivre's theorem and understand roots of unity.",
      "Interpret Euler's formula geometrically and connect it to trig identities."
    ],
    "formulas": [
      "$e^{i\\theta}=\\cos\\theta+i\\sin\\theta$",
      "$(re^{i\\theta})^n=r^n e^{in\\theta}$ (De Moivre)",
      "$|zw|=|z||w|$, $\\arg(zw)=\\arg z+\\arg w$",
      "$z^n=1$ has $n$ roots $e^{2\\pi ik/n}$ on the unit circle"
    ],
    "example": {
      "title": "Multiply in polar form",
      "steps": [
        "Compute $(1+i)^8$.",
        "$1+i=\\sqrt2e^{i\\pi/4}$.",
        "$(\\sqrt2e^{i\\pi/4})^8=(\\sqrt2)^8e^{2i\\pi}=16$.",
        "Answer: 16"
      ]
    },
    "pitfalls": [
      "Adding arguments when multiplying without checking moduli — Use polar form $(r,\\theta)$: output $(rs,\\alpha+\\beta)$.",
      "Ignoring multiple roots — For $z^n=w$, include all n angles $\\theta+2\\pi k$ over $n$.",
      "Treating $e^{i\\theta}$ as a real exponential — Expand via Euler: real part $\\cos\\theta$, imaginary $\\sin\\theta$."
    ],
    "animation": "phasor-euler",
    "lessonId": "complex-euler"
  },
  "quaternion": {
    "labId": "quaternion-rotation",
    "title": "Quaternions: four numbers for one 3D rotation",
    "intro": "Three-dimensional rotations are awkward with Euler angles (gimbal lock!) and messy with matrices. Quaternions encode a rotation with four numbers and one axis–angle formula — and compose by simple multiplication.",
    "bigIdeas": [
      "Multiply quaternions using the Hamilton rules.",
      "Compute sums, conjugates, norms and inverses.",
      "Apply the half-angle sandwich $qvq^*$ to rotate a vector.",
      "Read the rotation angle and axis from a unit quaternion."
    ],
    "formulas": [
      "$i^2=j^2=k^2=ijk=-1$, $ij=k$, $ji=-k$",
      "$q=\\cos(\\theta/2)+u\\sin(\\theta/2)$ rotates by θ about unit axis u",
      "$qvq^*$ rotates pure vector v; $|q|^2=a^2+b^2+c^2+d^2$",
      "$q$ and $-q$ give the same rotation ($S^3$ double-covers $SO(3)$)"
    ],
    "example": {
      "title": "A basis product",
      "steps": [
        "Compute $ij$ and $ji$.",
        "Hamilton rules: $ij=k$.",
        "$ji=-k$ (anticommutation of distinct imaginary units).",
        "Answer: $ij=k$, $ji=-k$"
      ]
    },
    "pitfalls": [
      "Multiplying quaternions component-wise — Use the full Hamilton formula or the scalar/vector dot–cross form.",
      "Using the rotation angle directly in cos/sin — For rotation θ, use cos(θ/2)+u sin(θ/2).",
      "Forgetting to normalize q — Divide by the norm (or use q^{-1} form $qvq^{-1}$)."
    ],
    "animation": null,
    "lessonId": "quaternion-rotation"
  },
  "geometry": {
    "labId": "geometry-pythagoras",
    "title": "Geometry: proofs, centres and the 3–4–5 triangle",
    "intro": "Geometry is where algebra becomes pictures. A proof without words can convince in seconds; a coordinate calculation can answer precisely. This lesson pairs both — starting with Pythagoras and moving through triangle centres and conics.",
    "bigIdeas": [
      "Explain a visual proof of the Pythagorean theorem via rearrangement.",
      "Use the law of sines/cosines and Heron's formula.",
      "Locate centroid, circumcenter, orthocenter and incenter; use their radii/ratios.",
      "Recognise conic sections from equations and extract their defining features."
    ],
    "formulas": [
      "Rearrangement proof: $a^2+b^2=c^2$",
      "Law of cosines $c^2=a^2+b^2-2ab\\cos C$; law of sines $\\frac{a}{\\sin A}=2R$",
      "Heron: $\\Delta=\\sqrt{s(s-a)(s-b)(s-c)}$",
      "$R=\\frac{abc}{4\\Delta}$ and $r=\\frac{\\Delta}{s}$"
    ],
    "example": {
      "title": "Heron and radii of 13–14–15",
      "steps": [
        "A triangle has sides $13,14,15$. Find its area, inradius and circumradius.",
        "$s=(13+14+15)/2=21$.",
        "Heron: $\\sqrt{21\\cdot8\\cdot7\\cdot6}=\\sqrt{7056}=84$.",
        "$r=\\Delta/s=84/21=4$.",
        "$R=abc/(4\\Delta)=2730/336=65/8=8.125$.",
        "Answer: area 84, r = 4, R = 65/8"
      ]
    },
    "pitfalls": [
      "Using diameter instead of radius in area formulas — Convert diameter to radius first; write $r=d/2$ explicitly.",
      "Confusing circumradius and inradius — $R=abc/(4\\Delta)$; $r=\\Delta/s$.",
      "Forgetting the obtuse case in SSA — Check whether the supplementary angle also produces a valid triangle.",
      "Swapping a and b in conic denominators — Identify which variable has the larger denominator; for a vertical ellipse, x and y swap roles."
    ],
    "animation": "pythagoras-pieces",
    "lessonId": "geometry-pythagoras"
  },
  "graphs": {
    "labId": "graphs-euler",
    "title": "Planar graphs: why V − E + F = 2",
    "intro": "Draw points and connect some pairs without crossing edges. Count vertices, edges and regions. For any connected planar drawing, $V-E+F=2$ — a simple invariant that rules out wiring diagrams, constrains Platonic solids and powers map colouring.",
    "bigIdeas": [
      "Count vertices, edges and faces of a connected planar graph.",
      "Use Euler's formula for graphs with multiple components and for polyhedra.",
      "Apply the face-length inequality to bound edges and prove non-planarity.",
      "Classify the five Platonic solids and their duals."
    ],
    "formulas": [
      "Connected planar: $V-E+F=2$ (outer face included)",
      "With C components: $V-E+F=1+C$",
      "Simple planar: $E\\le 3V-6$; bipartite planar: $E\\le 2V-4$",
      "Platonic duals swap $V$ and $F$ while keeping $E$"
    ],
    "example": {
      "title": "Missing faces",
      "steps": [
        "A connected planar graph has $V=9$ and $E=14$. How many faces including the outer face?",
        "$F=2-V+E=2-9+14=7$.",
        "Answer: 7"
      ]
    },
    "pitfalls": [
      "Forgetting the outer face — Always add 1 for the outer face when counting manually.",
      "Using V−E+F=2 for disconnected graphs — Use $V-E+F=1+C$; reduce or add components carefully.",
      "Applying E≤3V−6 to low-face-length multigraphs — Check simple/no bridges or use the appropriate face-length bound."
    ],
    "animation": "euler-characteristic",
    "lessonId": "graphs-euler"
  },
  "numbertheory": {
    "labId": "nt-modular",
    "title": "Modular arithmetic: clocks, cycles and inverses",
    "intro": "A clock is arithmetic with the 12s thrown away. Modular arithmetic turns that everyday observation into a power tool for remainders, divisibility, cryptography and huge powers — no giant calculator required.",
    "bigIdeas": [
      "Reduce numbers and powers modulo m efficiently.",
      "Use divisibility rules and modular cycles.",
      "Find modular inverses and solve linear congruences.",
      "Apply Fermat's little theorem and Euler's theorem."
    ],
    "formulas": [
      "$a\\equiv b\\pmod m$ means $m\\mid(a-b)$",
      "Fermat: $a^{p-1}\\equiv1\\pmod p$ for prime $p\\nmid a$",
      "Euler: $a^{\\varphi(m)}\\equiv1\\pmod m$ when $\\gcd(a,m)=1$",
      "$ax\\equiv b\\pmod m$ solvable iff $\\gcd(a,m)\\mid b$"
    ],
    "example": {
      "title": "Last two digits of a huge power",
      "steps": [
        "Find $7^{2026}\\bmod100$.",
        "$7^4=2401\\equiv1\\pmod{100}$.",
        "$2026=4\\cdot506+2$, so $7^{2026}\\equiv7^2=49\\pmod{100}$.",
        "Answer: 49"
      ]
    },
    "pitfalls": [
      "Dividing a congruence when gcd > 1 — Reduce only by gcd of coefficient and modulus, and adjust the number of solutions.",
      "Reducing the exponent modulo m instead of the cycle length — Use Fermat for prime bases coprime to p: exponent mod p−1.",
      "Sign errors in residues — Add multiples of m until the residue lies in the requested range."
    ],
    "animation": "modular-clock",
    "lessonId": "nt-modular"
  }
};

export const LAB_ANIMATIONS = {
  complex: 'phasor-euler',
  geometry: 'pythagoras-pieces',
  graphs: 'euler-characteristic',
  numbertheory: 'modular-clock',
};

export default LAB_LESSONS;


const FULL_LESSON_BY_LAB = {
  complex: 'complex-euler',
  quaternion: 'quaternion-rotation',
  geometry: 'geometry-pythagoras',
  graphs: 'graphs-euler',
  numbertheory: 'nt-modular',
  linearalgebra: 'la-eigen',
};

LAB_LESSONS.linearalgebra = {
  labId: 'linearalgebra',
  lessonId: 'la-eigen',
  title: 'Linear algebra: eigenvectors are directions that refuse to turn',
  intro: 'A matrix moves the whole plane at once. Most vectors change direction, but special eigen-directions only stretch or shrink. Reading a matrix through its trace, determinant and eigenvectors turns messy multiplication into geometry.',
  bigIdeas: [
    'Columns of A are the images of the basis vectors; the unit square maps to a parallelogram of signed area det A.',
    'Eigenvectors satisfy Av = λv: the matrix acts on them by a pure scaling λ.',
    'Trace = sum of eigenvalues and determinant = product of eigenvalues, so λ₁,λ₂ solve λ² − (tr A)λ + det A = 0.',
    'Real eigenvalues give invariant directions; complex conjugate eigenvalues signal a rotation-scaling.',
  ],
  formulas: [
    'A = [[a, b], [c, d]],  det A = ad − bc,  tr A = a + d',
    'char. poly: λ² − (tr A)λ + det A = 0',
    'λ = (tr A ± √(tr² − 4 det A)) / 2',
    'A⁻¹ = (1/det A) [[d, −b], [−c, a]]',
  ],
  example: {
    title: 'Eigenvalues of a symmetric matrix',
    steps: [
      'For A = [[1.5, 1], [1, 1.5]], trace = 3 and determinant = 1.25.',
      'Solve λ² − 3λ + 1.25 = 0: λ = (3 ± √(9 − 5))/2 = 2.5 or 0.5.',
      'The eigen-directions are (1, 1) for λ = 2.5 and (1, −1) for λ = 0.5.',
    ],
  },
  pitfalls: [
    'Thinking det(2A) = 2 det A for a 2×2 matrix — each of the 2 dimensions scales, so det(2A) = 4 det A.',
    'Forgetting the sign in det = ad − bc; subtracting a negative product adds.',
    'Confusing trace (sum of eigenvalues) with determinant (product of eigenvalues).',
  ],
};

export function labLessonFoldHTML(labId) {
  const lesson = LAB_LESSONS[labId];
  if (!lesson) return '';
  const fullId = FULL_LESSON_BY_LAB[labId];
  return `
    <details class="lab-lesson-fold" data-lab-lesson="${escAttr(labId)}">
      <summary>${icon('library', 14)} <span class="llf-label">Mini-lesson</span> <strong>${escAttr(lesson.title)}</strong><span class="llf-hint">open for intuition, formulas, a worked example &amp; pitfalls</span></summary>
      <div class="lab-lesson-body">
        <div class="llb-intro">${renderMathText(lesson.intro)}</div>
        <div class="llb-cols">
          <div class="llb-block">
            <div class="eyebrow">BIG IDEAS</div>
            <ul>${lesson.bigIdeas.map((x) => `<li>${renderInlineMathText(x)}</li>`).join('')}</ul>
          </div>
          <div class="llb-block">
            <div class="eyebrow">FORMULAS</div>
            <div class="llb-formulas">${lesson.formulas.map((f) => `<div class="llb-formula">${renderInlineMathText(f)}</div>`).join('')}</div>
          </div>
        </div>
        <div class="llb-cols">
          <div class="llb-block">
            <div class="eyebrow">WORKED EXAMPLE · ${escAttr(lesson.example.title)}</div>
            <ol class="llb-steps">${lesson.example.steps.map((st) => `<li>${renderInlineMathText(st)}</li>`).join('')}</ol>
          </div>
          <div class="llb-block">
            <div class="eyebrow">PITFALLS</div>
            <ul class="llb-pitfalls">${lesson.pitfalls.map((x) => `<li>${renderInlineMathText(x)}</li>`).join('')}</ul>
          </div>
        </div>
        ${fullId ? `<div class="llb-full-link"><a class="btn btn-dark btn-sm" href="#/calculus/lessons/${escAttr(fullId)}">${icon('library', 14)} Read the full deep-dive lesson (objectives, worked examples, recap) ${icon('arrowRight', 13)}</a></div>` : `<div class="llb-full-link"><span class="llb-full-note">${icon('check', 13, 2.4)} Lab lesson card · use the workbench and drills below to practise.</span></div>`}
      </div>
    </details>`;
}

function escAttr(value) {
  return String(value ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}
