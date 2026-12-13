# TRI-FORGE for Unreal Engine

This directory contains the first Unreal Engine plugin scaffold. It targets Unreal Engine 5.x and separates code into:

- `TriForgeRuntime`: runtime module plus a Blueprint-visible `UTriForgeAsset` metadata asset type.
- `TriForgeEditor`: Editor-only module that adds a `TRI-FORGE Status` item under the Level Editor **Window** menu.

## Install into an Unreal project

1. Copy the `TriForge` directory into `<YourProject>/Plugins/TriForge/`.
2. Regenerate project files if prompted.
3. Build the project using the Unreal Editor or your platform's Unreal build tools.
4. Enable **TRI-FORGE** in **Edit → Plugins**, then restart the Editor.
5. Confirm the **Window → TRI-FORGE Status** menu item appears.

The plugin descriptor is `TriForge/TriForge.uplugin`. `UTriForgeAsset` is available to Blueprints and can hold preliminary package metadata.

## Current limitations

This is a plugin scaffold, not yet an asset compiler. It does not import or compile meshes, decode `.tsp`, create populated `UTriForgeAsset` assets, render triangle splats, or call the Rust CLI. Package format version zero means unspecified. No Unreal Engine installation is present in the TRI-FORGE development environment, so the plugin has not been compiled against an engine version. Build and smoke-test in the target project's exact Unreal version before relying on it.
