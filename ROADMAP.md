# Roadmap

## Unreal Engine integration (scaffold only)
- [x] Add UE Runtime and Editor plugin modules and descriptor.
- [x] Add Blueprint-visible `UTriForgeAsset` metadata type and Editor status menu item.
- [ ] Build and test in the target project's exact Unreal Engine version.
- [ ] Define an Editor compiler interface and create one populated asset from a test mesh.
- [ ] Specify `.tsp` and implement package import/runtime loading.
- [ ] Select and validate the Unreal rendering integration strategy.

## M1 — Foundation (in progress)
- [x] Rust workspace and shared core type.
- [x] CLI GLB/glTF structural inspection.
- [x] Unit tests and CI workflow.
- [ ] Add fixtures and test external-buffer error cases.

## M2 — Geometry ingestion
- Decode and validate accessors/buffers, node transforms, primitive modes, material/texture references.
- Add GLB and glTF fixtures with known output; document unsupported extensions.

## M3 — Deterministic mesh pipeline
- Normalize supported geometry and preserve scene/material boundaries.
- Add a simple, lossless intermediate representation and round-trip tests before any splat conversion.

## M4 — Renderer baseline
- Build conventional indexed-triangle rendering first, then measure native and browser paths.

## Later research
- LOD/compression and streaming after correctness baselines.
- Differentiable/reconstruction pipeline only after source import and renderer validation.
- Define `.tsp` via a versioned binary specification and robust malformed-input tests.
