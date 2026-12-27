# Polymath — an interactive STEM studio

**Learn the universe by turning its dials.** Polymath is a self-contained, zero-build interactive STEM immersion: seven disciplines, fourteen hands-on explorations, twenty-one live challenges, and three real scientific datasets baked in. Every concept is introduced through a manipulable instrument — drag a matrix, launch a projectile, heat a room, tune a controller — then checked with immediate, misconception-specific feedback and condensed into a portable **Big Idea**.

No account, no tracking, no runtime network calls. Plain ES modules + Canvas/SVG + self-hosted fonts. Progress lives in the browser.

---

## Run it

```bash
python3 serve.py            # http://127.0.0.1:4174/
# or any static file server rooted at this directory
python3 -m http.server 4174
```

`serve.py` is a tiny zero-dependency dev server with caching disabled so edits to ES modules show up immediately. The app is pure static files — any web host (GitHub Pages, Netlify, nginx, etc.) works with no build step.

Validate content and datasets:

```bash
node scripts/audit.mjs      # content + dataset integrity audit (0 dependencies)
```

Tested in Chromium desktop + responsive widths, with a full 14-lesson end-to-end playthrough (all 70 steps, 21 challenges, 14 checks, 7 numeric prompts, completion, Atlas/Field Notes/Paths).

---

## What's inside

| | |
|---|---|
| **7 worlds** | Mathematics · Physics · Chemistry · Biology · Computer Science · Data & Probability · Engineering |
| **14 explorations** | 2 per world, each a 5-step sequence (~6–8 min) |
| **70 interactive steps** | Explore → Challenge → Check → Challenge/Numeric → Big Idea |
| **14 live instruments** | Canvas/SVG simulations with real sliders, presets, goals and readouts |
| **14 Big Ideas** | Collectible formulas + intuition cards in the Atlas and Field Notes |
| **4 Polymath paths** | Cross-disciplinary constellations linking lessons across worlds |
| **20 Daily Sparks** | Interleaved spaced-retrieval question bank; one featured per day |
| **3 real datasets** | 118 elements · 8 planets (NASA) · 67 years of Mauna Loa CO₂ (NOAA) |

### Worlds & explorations

1. **Mathematics** — *The Shape of Change* (secant → tangent → Riemann sums) · *Maps of Stretch & Spin* (matrices, determinant, rotations)
2. **Physics** — *The Art of the Throw* (projectile motion, twin arcs) · *Kepler's Clockwork* (real NASA planets, T² = a³)
3. **Chemistry** — *The Periodic Landscape* (all 118 elements, heatmaps, periodic trends) · *The Push and Pull* (acid–base titration curve, buffers)
4. **Biology** — *Contagion: Flattening the Curve* (SIR model, R₀, herd immunity) · *The Genetic Shuffle* (Punnett squares, test cross)
5. **Computer Science** — *Building with Bits* (logic gates, truth tables, binary switches) · *Order from Chaos* (bubble/insertion/selection/merge sort visualiser, Big-O)
6. **Data & Probability** — *Reading the Evidence* (Bayes, natural frequencies, 1,000-person dot grid) · *Finding the Signal* (least squares on real NOAA CO₂, residuals)
7. **Engineering** — *Drawing with Waves* (Fourier synthesis + Web Audio) · *Systems That Correct* (PI feedback thermostat, overshoot, steady-state error)

### Product surfaces

- **Home** — animated constellation of the seven worlds, today's interleaved Spark, progress summary, and cross-world paths.
- **Explore** — filterable curriculum map by discipline.
- **World overview** — outcomes, lesson hooks, Big Ideas, related paths.
- **Lesson player** — instrument stage + Socratic copy + field-note formulas + immediate feedback, with per-step XP, hint costs, completion orbit, and next-exploration routing.
- **Paths** — four guided constellations threading lessons across disciplines.
- **Atlas** — all 14 Big Ideas as collectible formula cards.
- **Field Notes** — commonplace book of collected ideas + full provenance/learning-design notes, progress export and reset.
- **About/Sources modal** — real-data credits, learning design, shortcut hints.

### Learning design

Built around **predict → manipulate → notice → explain**:

- **Active first** — explore a working model before naming the rule.
- **Immediate, specific feedback** — distractors explain the misconception, not just "wrong".
- **Productive struggle + hints** — first-try XP bonus; hints are always available but cost a little XP; numeric prompts reveal a worked solution after two misses.
- **Retrieval & spacing** — each Daily Spark rotates across worlds; Paths interleave disciplines.
- **Big Ideas** — every exploration ends with one transferable formula + plain-language takeaway.
- **Low friction, high agency** — no sign-up, no runtime network, local persistence, keyboard support (`Esc` leaves a lesson, `Enter` advances/checks, `?` opens About).

Design inspiration: the active, visual spirit of Brilliant.org and PhET simulations. **No third-party lesson text, branding, or assets are reproduced** — all lessons, writing, simulation code, and visual design are original.

---

## Real datasets & provenance

Bundled as static JSON under `data/` and loaded at runtime by the relevant instruments:

| File | Contents | Source |
|---|---|---|
| `data/elements.json` | 118 elements: symbol, name, atomic mass, category, group/period/block, phase, density, melting/boiling points, Pauling electronegativity, electron shells/configuration | [Bowserinator / Periodic-Table-JSON](https://github.com/Bowserinator/Periodic-Table-JSON) — factual fields trimmed |
| `data/planets.json` | 8 planets: distance, mass, radius, gravity, rotation, orbital period, orbital velocity, eccentricity, derived AU/years | [NASA NSSDCA Planetary Fact Sheet (Metric)](https://nssdc.gsfc.nasa.gov/planetary/factsheet/) + NASA Solar System Planet Compare |
| `data/co2.json` | 67 annual mean CO₂ mole fractions at Mauna Loa, 1959–2025 | [NOAA Global Monitoring Laboratory — Trends in Atmospheric CO₂](https://gml.noaa.gov/ccgg/trends/data.html); Thoning, Crotwell & Mund (2025), NOAA GML |

Retrieved December 2026. Each file carries a `meta` block with title, source, URL, citation/note. The Field Notes page credits every source in-product.

Key facts the content relies on (also checked by `scripts/audit.mjs`):

- NOAA series: 1959 = 315.98 ppm → 2025 = 427.35 ppm; least-squares slope ≈ **1.67 ppm/yr**, RMSE ≈ **4.55 ppm**, R² ≈ 0.981.
- Kepler: Jupiter at 5.2 AU → T = 5.2^1.5 ≈ 11.86 years.
- Periodic table: O electronegativity 3.44 vs Cl 3.16; period-3 maximum Cl; all 118 cells clickable.

### Assets reused from the Lattice project

- **Fonts** — Fraunces (roman + italic), Manrope, JetBrains Mono (all SIL OFL), copied from the parent repository's `assets/fonts/` with the accompanying attribution in `sources.js`.
- **TeX-subset renderer** — `js/tex.js` is adapted from the parent repository's `js/math/tex.js` (compact fraction/root/matrix/cases/math-text renderer) and restyled for Polymath.

---

## Architecture

Zero build, no dependencies, ~7k lines of readable source.

```
polymath/
├── index.html                 single entry; loads css/polymath.css + js/app.js
├── serve.py                   no-cache static dev server
├── scripts/audit.mjs          content + dataset integrity audit
├── assets/fonts/*.woff2       self-hosted fonts (reused from Lattice)
├── data/
│   ├── elements.json          118 elements
│   ├── planets.json           8 planets (NASA)
│   └── co2.json               NOAA Mauna Loa annual means 1959–2025
├── css/
│   ├── base.css               design tokens, shell, home/explore/paths/atlas/notes/modal
│   └── polymath.css           imports base; lesson player, instruments, TeX, responsive
└── js/
    ├── app.js                 shell, hash router, topbar, shortcuts
    ├── ui.js                  escaping, rich text, icons, modal, toast, formatters
    ├── tex.js                 adapted Lattice TeX-subset renderer
    ├── data.js                lazy dataset loader with cache
    ├── store.js               localStorage progress (XP, streak, steps, sparks)
    ├── lesson.js              lesson player state machine
    ├── views.js               Home, Explore, World, Paths, Atlas, Field Notes
    ├── content/
    │   ├── worlds.js          7 world definitions
    │   ├── paths.js           4 cross-disciplinary paths
    │   ├── sparks.js          20 interleaved Daily Spark questions
    │   ├── sources.js         provenance, credits, learning design
    │   ├── lessons*.js        14 explorations (7 world files) + lessons.js index
    │   └── lessons.js         lookup, concepts, next/prev helpers
    └── scenes/
        ├── index.js           lazy registry of instruments
        ├── util.js            canvas HiDPI helper, sliders, tabs, readouts, status, axes
        ├── curve.js           secant/tangent/Riemann
        ├── matrix.js          2×2 linear maps + grid + determinant
        ├── projectile.js      launch, target flags, twin arcs
        ├── orbit.js           NASA orrery, log–log Kepler chart, balance challenge
        ├── periodic.js        118-element heatmap table + inspector + challenges
        ├── titration.js       beaker + pH curve + auto-titrate
        ├── sir.js             SIR integrator, capacity line, R_eff
        ├── genetics.js        Punnett square + ratio targets
        ├── logic.js           gate circuit + truth table + 8-bit switches
        ├── sort.js            step/play frame visualiser for 4 algorithms
        ├── bayes.js           1,000-dot natural-frequency grid
        ├── regression.js      NOAA scatter + residuals + least squares
        ├── waves.js           5-harmonic Fourier synthesis + Web Audio
        └── feedback.js        PI thermostat closed-loop simulation
```

### Routing

Hash routes in `js/app.js`:

- `#/` — Home
- `#/explore` — curriculum
- `#/world/<worldId>` — world overview
- `#/lesson/<lessonId>` — lesson player
- `#/paths` — Polymath constellations
- `#/atlas` — Big Ideas
- `#/notes` — Field Notes + provenance

### Progress model

`js/store.js` keeps one versioned JSON object in `localStorage` under `polymath.save.v1`:

```json
{
  "v": 1,
  "xp": 0,
  "streak": 0,
  "bestStreak": 0,
  "lastDay": null,
  "lessons": {
    "shape-of-change": {
      "completed": false,
      "step": 0,
      "steps": [false, false, false, false, false],
      "xp": 0,
      "startedAt": 0,
      "completedAt": null
    }
  },
  "sparks": { "2026-12-27": { "done": true, "at": 0 } },
  "lastLesson": null
}
```

- XP: Explore/Big Idea = 4; first-try challenge/check without hint = 10, otherwise 5; lesson completion bonus = 25; Daily Spark = 15. Replaying a completed step never duplicates XP; replaying a completed lesson still awards first-time step XP only.
- Streak advances once per calendar day on any step completion or Spark.
- Resuming: most recently started incomplete lesson first; otherwise next uncompleted lesson in curriculum order.

### Instrument contract

Every module in `js/scenes/` exports `mount(host, { config, accent, onSolve }) → { destroy() }`. Instruments are lazy-loaded via `scenes/index.js`; `onSolve` fires once per mount when the challenge goal is reached. All rendering is DPR-aware Canvas or accessible DOM/SVG; sliders are native range inputs with labels and live `<output>` readouts. `prefers-reduced-motion` is respected globally.

### Adding content

1. Add a lesson object to the relevant `js/content/lessons_*.js` (or a new file wired into `lessons.js`).
2. Steps may use `scene` + `config` (see existing examples) and types `explore`, `challenge`, `choice`, `numeric`, `insight`.
3. If adding a new instrument: create `js/scenes/<name>.js` with the `mount` contract and register it in `js/scenes/index.js`.
4. Run `node scripts/audit.mjs` — it checks world/lesson/path/spark wiring, choice correctness, numeric answers, scene files, dataset shapes, and key scientific invariants.

---

## Scope & notes

- **Offline/local-only by design** — no server, login, or sync; clearing site data resets progress. Field Notes offers progress JSON copy and a confirmation-gated reset.
- **Web Audio** (`Drawing with Waves`) starts only on an explicit "Hear it" press, per browser autoplay rules.
- **Simulation models** are deliberately compact and transparent for teaching: drag-free projectile motion, massless SIR with fixed 10-day infectious period, Henderson–Hasselbalch titration approximation, first-order room thermal model with PI control. They are qualitative/quantitative sketches, not research simulators.
- **Units & rounding** are displayed at teaching precision; exact formulas and constants are visible in source and in the audit script.
- **Browser support** — modern evergreen browsers with ES modules, Canvas 2D, `color-mix()` CSS, and `ResizeObserver` (Chromium/Firefox/Safari current versions).
- **Accessibility** — semantic headings/buttons, skip link, visible focus rings, ARIA labels on instruments/readouts, keyboard-operable gates/bits/Punnett/genetics tabs, native range sliders, reduced-motion support, high-contrast dark theme.

Inspired by the active-learning spirit of Brilliant.org and PhET; built as an original standalone studio in the Lattice repository.
