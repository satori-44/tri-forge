# Product requirements

## Confirmed scope

Build a polished public-facing product/research website for TRI-FORGE. It must:

- Explain TRI-FORGE's purpose as an experimental 3D asset compiler and document the current implementation status.
- Distinguish implemented code, scaffolding, and planned work; do not imply a complete compiler, `.tsp` format, or renderer exists.
- Describe the Unreal Engine integration: Runtime and Editor modules, Blueprint-visible `UTriForgeAsset` metadata shell, and Editor status menu entry, while plainly stating that import/compile/render are not implemented and UE compilation has not been verified.
- Include a benchmark dashboard designed for reproducible future results. The empty state must say no TRI-FORGE performance results have been measured/published; do not invent or imply benchmark scores.
- Explain the benchmark protocol and show metrics/conditions intended for future comparison.
- Present the architecture, roadmap, and research direction.
- Link to the source repository and Unreal plugin setup documentation.

## Delivery constraints

- Use a static, dependency-light website suitable for GitHub Pages and a relative repository URL path.
- No private service, database, login, analytics, or backend is needed for this stage.
- Keep content factual to the repository and approved blueprint; identify aspirational or unverified items as planned/unverified.
- Accessible semantic markup, keyboard-visible focus, responsive design, and reduced-motion support.
- Benchmark JSON must have an explicit not-measured status and an empty run list until real test records are added.
- Do not publish generated or fabricated performance data.
