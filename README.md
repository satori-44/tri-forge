# TRI-FORGE

TRI-FORGE is an experimental 3D asset compiler project with an Unreal Engine plugin integration target. Its long-term goal is to evaluate compact, surface-oriented triangle representations for real-time game assets. This repository is an early foundation—not a completed compiler, `.tsp` implementation, or renderer.

## Current status

The Rust workspace contains shared asset-summary types, a glTF/GLB structural inspector, a CLI, and tests. The `unreal/TriForge` directory contains a UE5 plugin scaffold with Runtime and Editor modules, a Blueprint-visible metadata asset type, and an Editor status-menu entry. The inspector reads glTF accessor metadata; it does not decode geometry buffers, optimize meshes, generate `.tsp` files, or render assets. The Unreal plugin is not yet connected to the Rust CLI or an asset import/compiler pipeline.

## Build and test

Requires Rust 1.85 or newer.

```sh
cargo test --workspace
cargo run -p triforge -- inspect path/to/model.glb
cargo run -p triforge -- inspect path/to/model.glb --json
```

Supported Rust inspector documents: `.glb` and `.gltf`. OBJ/FBX ingestion is not implemented yet.

## Unreal Engine plugin

See [Unreal plugin setup and limitations](unreal/README.md). Copy `unreal/TriForge` into your Unreal project's `Plugins/TriForge` directory and build it with the project's engine version. Unreal Engine is not installed in this development environment, so the plugin has not been compiled here.

## Workspace

- `triforge-core`: shared types independent of graphics backends.
- `triforge-import`: source asset parsing and structural inspection.
- `triforge` (`triforge-cli` package): command-line entry point.

## Engineering principles

- Keep the deterministic compiler path separate from optional research training.
- Preserve source mesh/material/animation data unless a transformation explicitly documents loss.
- Compare against optimized conventional meshes at matched image quality.
- Record real tests and measurements; do not claim unverified performance.
- Treat the `.tsp` layout as a proposal until a versioned specification and round-trip tests exist.

## Roadmap

See [ROADMAP.md](ROADMAP.md), [ARCHITECTURE.md](ARCHITECTURE.md), [TESTING.md](TESTING.md), and [Unreal integration plan](docs/UNREAL_PLUGIN.md).
