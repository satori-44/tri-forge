# Unreal Engine plugin integration

## Current plugin shell

The installable plugin lives in `unreal/TriForge/`. It contains two Unreal modules:

- `TriForgeRuntime` for code/assets that may be referenced by packaged games.
- `TriForgeEditor` for editor-only tools and build workflows.

`UTriForgeAsset` is a Blueprint-visible `UPrimaryDataAsset` holding provisional package metadata. The Editor currently exposes a status menu item. Neither is connected to the Rust CLI or a `.tsp` reader yet.

## Intended pipeline

1. Editor module accepts supported Unreal assets (initially Static Meshes) and validates source data.
2. Editor module invokes a versioned compiler interface, initially a separate TRI-FORGE CLI process or library.
3. Compiler writes a documented, versioned `.tsp` package and a deterministic report.
4. An Unreal factory/import pipeline converts the package to a cooked runtime asset or stages it as a packaged resource.
5. Runtime module loads/cooks the package and renders through an Unreal-supported rendering path.

Do not tie packaged runtime code to Rust tooling, editor-only APIs, or a development-machine executable. Decide early whether the runtime representation should map to Unreal `UStaticMesh`/Nanite-compatible content or require a custom renderer; a custom WebGPU renderer cannot be assumed to integrate as an Unreal rendering backend.

## Next implementation gates

- Build and smoke-test this plugin in the project's actual UE version.
- Choose one static-mesh input path and define coordinate, material, collision, and LOD behavior.
- Define a versioned compiler request/result contract before linking or spawning the Rust tool.
- Specify `.tsp` bytes and add malformed-input, round-trip, and compatibility tests.
- Produce an importable Unreal asset from one small test mesh.
- Only then implement runtime loading/rendering and benchmark against ordinary Unreal static meshes.
