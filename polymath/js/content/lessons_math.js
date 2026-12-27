export const MATH_LESSONS = [
  {
    id: 'shape-of-change',
    world: 'math',
    order: 1,
    title: 'The Shape of Change',
    subtitle: 'Derivatives, integrals, and the trick of zooming in',
    minutes: 7,
    level: 'Foundation',
    hook: 'Zoom in far enough on any smooth curve and it looks straight. That single trick lets us measure change at an instant — and then add it back up.',
    outcomes: ['Read a derivative as an instant rate of change', 'See an integral as accumulated area', 'Use the Fundamental Theorem to connect slopes and totals'],
    steps: [
      {
        type: 'explore',
        scene: 'curve',
        config: { mode: 'secant', fn: 'square' },
        title: 'A curve, under a microscope',
        body: String.raw`Drag the point $a$ and shrink the gap $h$. The dashed **secant** joins two nearby points on $y=\frac{x^2}{4}$. Its slope is $\frac{f(a+h)-f(a)}{h}$.

As $h$ shrinks, something remarkable happens: the secant settles onto a single line — the **tangent**. That limiting slope is the derivative $f'(a)$.`,
      },
      {
        type: 'challenge',
        scene: 'curve',
        config: { mode: 'tangent', targetSlope: 2, tol: 0.08 },
        title: 'Find where the slope is 2',
        body: String.raw`For $f(x)=\frac{x^2}{4}$, the tangent slope at $x=a$ is $f'(a)=\frac{a}{2}$. Move the point until the tangent has slope exactly **2**.

This is what a derivative measures: the slope of the curve at one instant.`,
        goal: 'Set the tangent slope to 2.00',
        hint: String.raw`Differentiate $f(x)=\frac{x^2}{4}$ to get $f'(x)=\frac{x}{2}$. Set that equal to 2.`,
        success: 'At $a=4$, the tangent slope is exactly 2. A limiting process just measured an instantaneous rate.',
      },
      {
        type: 'choice',
        panel: { label: 'Derivative as a rate', formula: String.raw`s'(t)=\lim_{h\to0}\frac{s(t+h)-s(t)}{h}`, caption: 'The slope of the tangent to a position-time graph is instantaneous velocity.' },
        title: 'What does a derivative mean?',
        question: "A car's position is $s(t)$. What does $s'(5)$ tell you?",
        options: [
          { text: 'How far the car has travelled by $t=5$', wrong: "That's $s(5)$ — a position, not a rate. The derivative keeps the instantaneous speed." },
          { text: "The car's speed at the instant $t=5$", correct: true, feedback: 'Exactly: the derivative of position with respect to time is instantaneous velocity.' },
          { text: 'The average speed over the first 5 seconds', wrong: String.raw`That is $\frac{s(5)-s(0)}{5}$ — a secant slope. The derivative is the tangent slope at one instant.` },
          { text: "The car's acceleration at $t=5$", wrong: "Acceleration is the derivative of velocity, so it would be $s''(5)$." },
        ],
        explain: 'A derivative gives the slope of the tangent — how fast the output changes at a single instant.',
      },
      {
        type: 'challenge',
        scene: 'curve',
        config: { mode: 'riemann', tolerance: 0.015 },
        title: 'Accumulate the area',
        body: String.raw`Derivatives shrink a gap to zero. Integrals do the opposite: add up infinitely many thin slices. Here rectangles approximate the area under $f(x)=0.25x^2+1$ from $x=0$ to $x=4$.

Increase the number of slices until the estimate is within **1.5%** of the exact integral.`,
        goal: 'Error ≤ 1.5%',
        hint: String.raw`More rectangles means less missed area. The exact value is $\int_0^4(0.25x^2+1)\,dx=\frac{16}{3}+4\approx9.33$.`,
        success: String.raw`As the slices get thinner, the sum converges to the integral: $9.33\ldots$`,
      },
      {
        type: 'insight',
        title: 'Two sides of one coin',
        body: String.raw`Differentiation and integration are inverse operations. If $A(x)$ is the area accumulated under $f$ up to $x$, then $A'(x)=f(x)$ — the rate at which area grows is the height of the curve.

This **Fundamental Theorem of Calculus** turns hard area problems into antiderivative bookkeeping.`,
        insight: {
          label: 'The big idea',
          formula: String.raw`\int_a^b f(x)\,dx = F(b)-F(a) \quad\text{where}\quad F'=f`,
          text: 'Zoom in to find the slope; add up slices to find the total; then jump between them with the Fundamental Theorem.',
          remember: 'Derivative = instant slope. Integral = accumulated area. FTC links them.',
        },
      },
    ],
  },
  {
    id: 'maps-of-space',
    world: 'math',
    order: 2,
    title: 'Maps of Stretch & Spin',
    subtitle: 'Matrices as machines that reshape the plane',
    minutes: 7,
    level: 'Foundation',
    hook: 'A matrix is not a grid of numbers to memorize. It is a verb: a machine that stretches, shears, rotates and reflects the plane.',
    outcomes: ['Read matrix columns as images of basis vectors', 'Interpret determinant as area scale and orientation', 'Recognize rotations and singular maps'],
    steps: [
      {
        type: 'explore',
        scene: 'matrix',
        config: { mode: 'explore' },
        title: 'A machine for space',
        body: String.raw`Drag the entries of $A=\begin{pmatrix}a&b\\c&d\end{pmatrix}$. The grid shears and stretches; the glowing parallelogram is the image of the unit square.

Its area is $|\det A|=|ad-bc|$ — the **determinant** tells you how much the map scales area. Try the preset buttons to feel familiar moves.`,
      },
      {
        type: 'challenge',
        scene: 'matrix',
        config: { mode: 'determinant', target: 6, tol: 0.2 },
        title: 'Set the area scale to 6',
        body: String.raw`Tune the four entries until $|\det A|=6$. There are infinitely many answers — find one that stretches space without flipping orientation (keep $\det A$ positive).`,
        goal: 'det(A) = +6.00',
        hint: String.raw`Start from the stretch preset $a=3, d=2, b=c=0$: the determinant is $3\cdot2-0=6$.`,
        success: 'Stretch the axes by 3 and 2: area multiplies by 6. Any matrix with determinant 6 does the same.',
      },
      {
        type: 'choice',
        panel: { label: 'Zero area', formula: String.raw`\det A = 0 \;\Longleftrightarrow\; \text{columns are linearly dependent}`, caption: 'A map that collapses area loses a dimension and cannot be undone.' },
        title: 'When a map collapses',
        question: String.raw`A linear map has $\det A=0$. What must be true?`,
        options: [
          { text: 'The map rotates the plane by 90°', wrong: String.raw`That is a rigid rotation with $\det=1$ — area and orientation are preserved.` },
          { text: 'It collapses the whole plane onto a line or a point', correct: true, feedback: 'Yes — determinant zero means the columns are dependent, so the image has zero area and the map is not invertible.' },
          { text: 'It doubles every area', wrong: String.raw`Area scale is $|\det A|$; doubling would need $|\det A|=2$.` },
          { text: 'It is the identity map', wrong: String.raw`The identity has $\det=1$ and leaves every vector unchanged.` },
        ],
        explain: 'Zero determinant = zero area scale = lost dimension = no inverse.',
      },
      {
        type: 'challenge',
        scene: 'matrix',
        config: { mode: 'matrix', target: [0, -1, 1, 0], tol: 0.12 },
        title: 'Rotate the plane a quarter turn',
        body: String.raw`Set the entries so the basis vectors land exactly where a $90^\circ$ counterclockwise rotation sends them: $e_1=(1,0)\mapsto(0,1)$ and $e_2=(0,1)\mapsto(-1,0)$.`,
        goal: 'Match e₁→(0,1) and e₂→(-1,0)',
        hint: 'The columns of a matrix are the images of the basis vectors — the first column is $(a,c)$, the second is $(b,d)$.',
        success: String.raw`The rotation matrix is $\begin{pmatrix}0&-1\\1&0\end{pmatrix}$: determinant 1, trace 0, area preserved.`,
      },
      {
        type: 'insight',
        title: 'Columns are destinations',
        body: String.raw`Read a matrix column by column: each column tells you where a basis vector lands. Composition becomes matrix multiplication, invertibility means $\det A\ne0$, and eigenvectors are the special directions that emerge unchanged — stretched by an eigenvalue $\lambda$.`,
        insight: {
          label: 'The geometry of A',
          formula: String.raw`A\mathbf{x}=\lambda\mathbf{x},\qquad \det(A-\lambda I)=0`,
          text: 'Determinant scales area; trace is the sum of eigenvalues; eigenvectors name the directions a map does not turn.',
          remember: 'Columns = images of basis vectors. det = area scale. Av = λv = pure stretch.',
        },
      },
    ],
  },
];
