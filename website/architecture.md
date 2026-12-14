# TRI-FORGE Website Architecture and Design

## Approved product direction

A concise research/product site for developers evaluating TRI-FORGE. Its most important trust signal is accurate project status: the working GLB/glTF structural inspector and Unreal plugin scaffold are real; mesh compilation, `.tsp`, rendering and performance results remain unfinished.

## Design choice

Three low-prior alternatives considered: laboratory instrument panel (0.06), archival engineering field manual (0.04), and luminous triangulated topography (0.03). Choose **laboratory instrument panel**, with the field-manual's concise annotations.

- **Design movement:** Contemporary industrial instrumentation with editorial technical documentation.
- **Core principles:** Evidence over claims; hierarchy through typography and whitespace; make status legible at a glance; keep visual decoration derived from triangle geometry.
- **Color philosophy:** Near-black graphite for a workbench feel, warm off-white for readable surfaces, electric chartreuse for the TRI-FORGE identity, and muted amber for research/attention states. Green is never used to imply a benchmark passed.
- **Layout paradigm:** A left-aligned, asymmetric technical dossier with a narrow vertical section index, staggered content bands, tactile process panels, and full-width benchmark/status areas rather than a centered card grid.
- **Signature elements:** A three-edge triangle glyph; fine measurement ticks and hairline rules; compact status stamps (`IMPLEMENTED`, `SCAFFOLD`, `PLANNED`, `NOT MEASURED`).
- **Interaction philosophy:** Native anchor navigation and small progressive-enhancement controls only; every important detail remains available without JavaScript.
- **Animation:** Restrained hover lifts and underline transitions only; honor `prefers-reduced-motion`; no animated graphs implying live performance.
- **Typography:** System sans-serif for editorial copy with monospace labels and metrics; no external font dependency.
- **Brand essence:** A measurement-first asset-compilation research project for real-time graphics developers. Personality: exacting, experimental, direct.
- **Brand voice:** Specific, cautious, technically literate. Examples: “A working inspector. A rendering hypothesis.” and “No result is better than a made-up result.”
- **Wordmark:** TRI-FORGE wordmark with an open triangular outline mark, built as inline vector markup/CSS.
- **Signature brand color:** Electric chartreuse.

## Architecture

- Static HTML, CSS, and vanilla JavaScript; no backend or external runtime dependency.
- `index.html` is the page entry, with fragment links for sections.
- `app.js` loads `data/benchmarks.json`, validates its `status`, and renders either verified records or the explicit no-results state.
- `data/project.json` is the factual feature/roadmap source.
- `data/benchmarks.json` is the future benchmark-report contract; currently `status: not_measured`, `runs: []`.
- `manus-routes.json` lists `/` for Preview diagnostics.
- `/website` in the TRI-FORGE Git repository mirrors the finished static output for GitHub Pages. All production assets and links must be relative to support `/tri-forge/` project URLs.
- `.github/workflows/pages.yml` deploys the static `website/` folder through GitHub Actions; repository visibility is now public with the owner's explicit approval.
- The visual system uses a graphite, warm-paper and electric-chartreuse palette, fine dot-grid texture, crisp technical labels, restrained transitions, and clearly bounded panels. Responsive layouts and reduced-motion preferences remain first-class.

## Benchmark integrity

The repository has no benchmark targets or recorded performance runs. Existing functional/unit tests are not speed measurements. The dashboard must state this plainly and must not render placeholder values as results. Candidate comparisons are future protocol only; once a suitable pipeline exists, they should record timestamp, commit, source asset/dataset, device/GPU/driver, browser/runtime, resolution, camera/lighting/quality settings, warm-up and measurement interval, then report comparable per-representation metrics (asset bytes, first-frame/load time, FPS, GPU frame-time p50/p95, CPU time, GPU memory, and documented image-quality/error score).
