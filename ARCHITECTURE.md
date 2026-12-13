# Architecture

## Current vertical slice

`triforge` CLI → `triforge-import` → `gltf` document parser → `triforge-core::AssetSummary`.

The parser currently reports document counts and accessor counts. It deliberately does not claim a full import pipeline: external buffer validation, data decoding, transforms, material texture loading, skinning, and topology validation remain future work.

## Intended layers

1. **Ingestion:** format-specific adapters normalize source assets while retaining provenance.
2. **Core representation:** renderer-agnostic geometry, materials, transforms, animation, and diagnostics.
3. **Optimization:** conventional mesh baseline first; research reconstruction remains isolated.
4. **Packaging:** a versioned, chunked `.tsp` spec with explicit bounds, offsets, alignment, compression, and compatibility rules.
5. **Runtime:** native wgpu and browser WebGPU; feature detection and explicit fallback behavior.
6. **Validation:** deterministic fixtures, round-trip checks, image comparisons, and reproducible benchmarks.

Before committing to an independent triangle-splat runtime, benchmark the representation against meshoptimizer-processed meshes with matched image quality, hardware, scene and camera.
