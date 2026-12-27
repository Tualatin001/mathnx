/** Provenance, web datasets, learning-science notes and credits. */
export const SOURCES = [
  {
    group: 'Real-world datasets used in the simulations',
    items: [
      {
        title: 'NASA NSSDCA — Planetary Fact Sheet (Metric)',
        url: 'https://nssdc.gsfc.nasa.gov/planetary/factsheet/',
        note: 'Mass, distance, orbital period, orbital velocity, rotation, gravity and eccentricity for the eight planets. Also NASA Solar System Planet Compare for equatorial radii. Values embedded in data/planets.json and drive the Kepler’s Clockwork lesson.',
      },
      {
        title: 'NOAA Global Monitoring Laboratory — Trends in Atmospheric CO₂',
        url: 'https://gml.noaa.gov/ccgg/trends/data.html',
        note: 'Mauna Loa annual mean CO₂ mole fractions, 1959–2025 (annual mean CSV). Embedded in data/co2.json; citation: Thoning, Crotwell & Mund (2025), NOAA GML.',
      },
      {
        title: 'Periodic-Table-JSON — Bowserinator (GitHub)',
        url: 'https://github.com/Bowserinator/Periodic-Table-JSON',
        note: 'Factual element properties for all 118 elements (atomic number, mass, group, period, phase, density, melting/boiling point, Pauling electronegativity, electron configuration). Trimmed to data/elements.json.',
      },
    ],
  },
  {
    group: 'Learning design & interactive inspiration',
    items: [
      {
        title: 'Brilliant.org — learning by doing',
        url: 'https://brilliant.org/faq/',
        note: 'Product inspiration: active, problem-first interactive lessons with immediate feedback. No Brilliant content, branding or assets are used — all lessons and simulations here are original.',
      },
      {
        title: 'Retrieval practice, spacing and corrective feedback',
        url: 'https://www.retrievalpractice.org/strategies/2018/11/14/snapshot-stem',
        note: 'Design principles: short active recall checks, immediate explanatory feedback and interleaving across topics (Daily Spark mixes all seven worlds).',
      },
      {
        title: 'PhET Interactive Simulations — design values',
        url: 'https://phet.colorado.edu/',
        note: 'Inspiration for manipulable variables, live readouts and quick what-if experimentation inside every scene.',
      },
    ],
  },
  {
    group: 'Original project assets reused',
    items: [
      {
        title: 'Lattice project fonts',
        url: '../README.md',
        note: 'Self-hosted Fraunces, Manrope and JetBrains Mono (SIL OFL) reused from the repository’s assets/fonts.',
      },
      {
        title: 'TeX-subset renderer',
        url: '../js/math/tex.js',
        note: 'The compact TeX-subset to readable HTML renderer was adapted from the original Lattice project and reused in js/tex.js.',
      },
    ],
  },
];

export const LEARNING_NOTES = [
  { label: 'Active first', text: 'Every exploration asks you to predict, adjust or build before the explanation arrives.' },
  { label: 'Immediate, specific feedback', text: 'Wrong choices explain the misconception instead of simply saying “no”.' },
  { label: 'Interleaving', text: 'Daily Spark rotates across all seven worlds; paths deliberately cross disciplinary borders.' },
  { label: 'Low friction, high agency', text: 'No sign-up, no network needed at runtime: progress persists locally and every simulation runs in your browser.' },
];
