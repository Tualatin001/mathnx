/** Daily Spark question bank — interleaved across every world. */
export const SPARKS = [
  {
    id: 'spark-secant', world: 'math', lessonId: 'shape-of-change',
    prompt: 'As the gap $h$ shrinks, the slope of a secant line approaches…',
    options: [
      { text: 'the slope of the tangent line', correct: true, feedback: 'Yes — the derivative is the limit of secant slopes.' },
      { text: 'zero', wrong: 'Only for a horizontal curve. In general the secant settles to the local slope.' },
      { text: 'the area under the curve', wrong: 'Area comes from accumulation, not from slope.' },
      { text: 'the y-intercept', wrong: 'That is the value at x=0, not a rate of change.' },
    ],
  },
  {
    id: 'spark-det', world: 'math', lessonId: 'maps-of-space',
    prompt: 'A $2\\times2$ matrix has determinant $-3$. What does it do to areas?',
    options: [
      { text: 'Scales area by 3 and flips orientation', correct: true, feedback: 'Correct — absolute value is the area scale; the sign tracks orientation.' },
      { text: 'Scales area by −3', wrong: 'Area scale is $|\\det A|=3$; a negative determinant flips orientation.' },
      { text: 'Collapses area to zero', wrong: 'Zero determinant collapses area; $|-3|=3$ does not.' },
      { text: 'Leaves area unchanged', wrong: 'Determinant $\\pm1$ preserves area; $-3$ triples it.' },
    ],
  },
  {
    id: 'spark-range', world: 'physics', lessonId: 'art-of-the-throw',
    prompt: 'Ignoring air resistance, which pair of launch angles gives the same range at the same speed?',
    options: [
      { text: '30° and 60°', correct: true, feedback: 'Yes — $\\sin(2\\theta)$ is the same at $60^\\circ$ and $120^\\circ$.' },
      { text: '20° and 30°', wrong: 'Their $\\sin(2\\theta)$ values differ; complement pairs sum to 90°.' },
      { text: '45° and 60°', wrong: '45° gives maximum range; 60° has the same range as 30°.' },
      { text: '10° and 20°', wrong: 'Their $\\sin(2\\theta)$ values differ; complement pairs sum to 90°.' },
    ],
  },
  {
    id: 'spark-kepler', world: 'physics', lessonId: 'keplers-clockwork',
    prompt: 'An asteroid orbits at 9 AU. Using $T^2=a^3$ (years, AU), its period is…',
    options: [
      { text: '27 years', correct: true, feedback: 'Yes — $\\sqrt{9^3}=\\sqrt{729}=27$.' },
      { text: '9 years', wrong: 'Distance and period are not equal; cube then square-root.' },
      { text: '81 years', wrong: '$9^3=729$, and $\\sqrt{729}=27$.' },
      { text: '3 years', wrong: 'That is $\\sqrt{9}$; you need $\\sqrt{9^3}$.' },
    ],
  },
  {
    id: 'spark-electroneg', world: 'chemistry', lessonId: 'periodic-landscape',
    prompt: 'Which pair is ordered correctly from lower to higher electronegativity?',
    options: [
      { text: 'Na < Cl', correct: true, feedback: 'Yes — electronegativity increases across a period.' },
      { text: 'F < O', wrong: 'Fluorine is the most electronegative element, higher than oxygen.' },
      { text: 'Cl < Na', wrong: 'Sodium is a metal on the left; chlorine is a nonmetal on the right.' },
      { text: 'Li < H', wrong: 'Hydrogen (2.20) is more electronegative than lithium (0.98).' },
    ],
  },
  {
    id: 'spark-buffer', world: 'chemistry', lessonId: 'equilibrium-push-pull',
    prompt: 'In a weak-acid buffer, $[A^-]=[HA]$. What is the pH?',
    options: [
      { text: 'Equal to pKa', correct: true, feedback: 'Yes: $pH=pK_a+\\log_{10}(1)=pK_a$.' },
      { text: 'Always 7', wrong: 'Neutrality is not guaranteed; pH depends on the acid’s $pK_a$.' },
      { text: 'Equal to 14', wrong: 'That is strongly basic; a buffer near equal concentrations sits near $pK_a$.' },
      { text: 'Zero', wrong: 'That is strongly acidic; $\\log(1)=0$ leaves $pH=pK_a$.' },
    ],
  },
  {
    id: 'spark-herd', world: 'biology', lessonId: 'contagion-curves',
    prompt: 'For a disease with $R_0=2$, the herd-immunity threshold $1-1/R_0$ is…',
    options: [
      { text: '50%', correct: true, feedback: 'Yes: $1-1/2=0.5$.' },
      { text: '25%', wrong: 'That is $1-1/4$ (for $R_0=4$) or $1/4$; check $1-1/2$.' },
      { text: '75%', wrong: 'That is the threshold for $R_0=4$.' },
      { text: '100%', wrong: 'Not everyone needs immunity — once $R_{\\text{eff}}<1$, spread fades.' },
    ],
  },
  {
    id: 'spark-punnett', world: 'biology', lessonId: 'genetic-shuffle',
    prompt: 'Cross $AA \\times aa$. What fraction of offspring show the dominant phenotype?',
    options: [
      { text: '100%', correct: true, feedback: 'Yes — every offspring receives $A$ from the first parent and is $Aa$.' },
      { text: '75%', wrong: 'That is $Aa\\times Aa$. Here every offspring gets a dominant $A$.' },
      { text: '50%', wrong: 'That would require a heterozygous parent crossing with $aa$.' },
      { text: '0%', wrong: 'Only $aa\\times aa$ gives all recessive offspring.' },
    ],
  },
  {
    id: 'spark-binary', world: 'cs', lessonId: 'logic-of-bits',
    prompt: 'What decimal number is $1101_2$?',
    options: [
      { text: '13', correct: true, feedback: 'Yes — $8+4+0+1=13$.' },
      { text: '11', wrong: '$1011_2=11$; carefully sum $8+4+0+1$.' },
      { text: '17', wrong: 'That would be $10001_2$ (16+1).' },
      { text: '9', wrong: 'That is $1001_2$ (8+1).' },
    ],
  },
  {
    id: 'spark-bigo', world: 'cs', lessonId: 'order-from-chaos',
    prompt: 'Which performance grows most slowly as $n$ becomes huge?',
    options: [
      { text: '$O(\\log n)$', correct: true, feedback: 'Yes — logarithmic growth beats every polynomial and exponential listed.' },
      { text: '$O(n)$', wrong: 'Linear growth is slower than $O(n^2)$ but faster than $O(\\log n)$.' },
      { text: '$O(n\\log n)$', wrong: 'This beats $O(n^2)$ but still grows faster than $O(\\log n)$.' },
      { text: '$O(n^2)$', wrong: 'Quadratic growth is much faster than $O(\\log n)$.' },
    ],
  },
  {
    id: 'spark-bayes', world: 'data', lessonId: 'reading-evidence',
    prompt: 'A condition is very rare. A test with a 5% false-positive rate is given to everyone. A positive result is…',
    options: [
      { text: 'often a false alarm', correct: true, feedback: 'Yes — when few people have the condition, false positives can outnumber true positives.' },
      { text: 'almost certainly a true positive', wrong: 'Base rate matters: the healthy population is much larger.' },
      { text: 'impossible to interpret', wrong: 'It can be interpreted with Bayes’ rule and the base rate.' },
      { text: 'proof the test is broken', wrong: 'The test can work well for sensitivity yet still have low positive predictive value when prevalence is low.' },
    ],
  },
  {
    id: 'spark-correlation', world: 'data', lessonId: 'finding-signal',
    prompt: 'After fitting a straight line to scatter data, the residuals form a clear U-shape. This suggests…',
    options: [
      { text: 'a curved model may fit better', correct: true, feedback: 'Yes — systematic curvature in residuals means the straight line misses structure.' },
      { text: 'the data are random noise', wrong: 'A systematic pattern is the opposite of noise.' },
      { text: 'the slope must be negative', wrong: 'Residual shape does not determine slope sign.' },
      { text: 'the correlation is exactly zero', wrong: 'A strong curved relationship can still have a clear trend lining the cloud.' },
    ],
  },
  {
    id: 'spark-fourier', world: 'engineering', lessonId: 'drawing-with-waves',
    prompt: 'A square wave is built from sine waves at…',
    options: [
      { text: 'odd harmonics with amplitudes $\\propto 1/n$', correct: true, feedback: 'Yes — $1, \\frac13, \\frac15, \\dots$ odd harmonics.' },
      { text: 'all harmonics with equal amplitude', wrong: 'Equal amplitudes give sharp clicks, not the square series; even harmonics cancel.' },
      { text: 'only the fundamental', wrong: 'A single sine is smooth, not square.' },
      { text: 'even harmonics only', wrong: 'The square wave uses odd harmonics; even ones would change the shape.' },
    ],
  },
  {
    id: 'spark-feedback', world: 'engineering', lessonId: 'systems-that-correct',
    prompt: 'A proportional-only controller leaves the room consistently 2°C below target. What fixes the steady-state error?',
    options: [
      { text: 'Add integral action', correct: true, feedback: 'Yes — the integral term accumulates persistent error and pushes the actuator further.' },
      { text: 'Turn the sensor off', wrong: 'Without feedback the system cannot correct at all.' },
      { text: 'Reduce the target to 2°C', wrong: 'That changes the goal rather than removing error.' },
      { text: 'Remove the heater', wrong: 'No heating means no correction.' },
    ],
  },
  // Extra mixed sparks (20 total) so daily rotation stays varied.
  {
    id: 'spark-derivative', world: 'math', lessonId: 'shape-of-change',
    prompt: 'If $f(x)=\\frac{x^2}{4}$, what is $f\'(4)$?',
    options: [
      { text: '2', correct: true, feedback: 'Yes — $f\'(x)=x/2$, so $f\'(4)=2$.' },
      { text: '4', wrong: 'That is the function value $f(4)$, not the slope $f\'(4)$.' },
      { text: '8', wrong: 'You multiplied instead of differentiating: $f\'(x)=x/2$.' },
      { text: '0', wrong: 'The curve is not flat at $x=4$.' },
    ],
  },
  {
    id: 'spark-projectile-g', world: 'physics', lessonId: 'art-of-the-throw',
    prompt: 'In projectile motion without air resistance, which quantity stays constant horizontally?',
    options: [
      { text: 'Horizontal velocity', correct: true, feedback: 'Yes — no horizontal force means constant horizontal velocity.' },
      { text: 'Vertical velocity', wrong: 'Gravity changes vertical velocity continuously.' },
      { text: 'Speed', wrong: 'The direction changes, so speed changes even without air drag.' },
      { text: 'Height', wrong: 'Height rises then falls along a parabola.' },
    ],
  },
  {
    id: 'spark-periodic-pull', world: 'chemistry', lessonId: 'periodic-landscape',
    prompt: 'Moving down a group on the periodic table, electronegativity generally…',
    options: [
      { text: 'decreases', correct: true, feedback: 'Yes — more shells shield the nucleus, weakening the pull on shared electrons.' },
      { text: 'increases', wrong: 'It increases across a period, not down a group.' },
      { text: 'stays exactly constant', wrong: 'There is a clear downward trend within groups.' },
      { text: 'becomes undefined', wrong: 'Most main-group elements have defined Pauling values; the trend is decreasing.' },
    ],
  },
  {
    id: 'spark-sir', world: 'biology', lessonId: 'contagion-curves',
    prompt: 'In the SIR model, what does vaccination mainly reduce?',
    options: [
      { text: 'The susceptible fraction', correct: true, feedback: 'Yes — vaccinated people are removed from the susceptible pool, lowering $R_{\\text{eff}}$.' },
      { text: 'The recovery rate of every infected person', wrong: 'Vaccines mainly prevent infection in susceptible people; they do not directly change $\\gamma$ in this model.' },
      { text: 'The total population', wrong: 'The population size stays essentially the same.' },
      { text: 'The speed of light', wrong: 'Not a factor in the SIR model!' },
    ],
  },
  {
    id: 'spark-sexpr', world: 'cs', lessonId: 'logic-of-bits',
    prompt: 'Which gate outputs 1 only when its two inputs are different?',
    options: [
      { text: 'XOR', correct: true, feedback: 'Yes — exclusive OR is true when exactly one input is true.' },
      { text: 'AND', wrong: 'AND is 1 only when both inputs are 1.' },
      { text: 'OR', wrong: 'OR is 1 when at least one input is 1, including both.' },
      { text: 'NOR', wrong: 'NOR is the opposite: 1 only when both inputs are 0.' },
    ],
  },
  {
    id: 'spark-regression-slope', world: 'data', lessonId: 'finding-signal',
    prompt: 'If a regression line has slope $+1.7$ ppm/year, what does that mean?',
    options: [
      { text: 'CO₂ rises by about 1.7 ppm per year on average', correct: true, feedback: 'Yes — slope is the average change in y per one-unit increase in x.' },
      { text: 'CO₂ rises by 1.7 ppm in total', wrong: 'Slope is a rate per year, not a total change.' },
      { text: 'The correlation is 1.7', wrong: 'Correlation is between −1 and 1; 1.7 is the slope.' },
      { text: 'Each year adds exactly 1.7 ppm with no noise', wrong: 'A fitted slope is an average trend; actual yearly changes vary around it.' },
    ],
  },
];
