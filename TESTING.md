# Testing

## Current checks

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

The import crate has a generated minimal GLB unit fixture. The core crate tests triangle-count estimation. Expand this into checked-in fixtures and tests for malformed headers, missing buffers, external URIs, accessor bounds, primitive modes, and transforms before treating importer output as production-safe.

## Benchmark discipline

Any performance report must record source asset, compiler revision, hardware/GPU, driver, browser/runtime, resolution, camera, quality target, warm-up and measurement interval. Compare quality-matched outputs and report frame-time percentiles, memory and load size alongside FPS.
