use std::{env, process::ExitCode};

use anyhow::{Context, Result, bail};
use triforge_import::inspect_gltf;

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let command = args
        .next()
        .context("missing command; try `triforge inspect <asset.glb|asset.gltf> [--json]`")?;
    if command != "inspect" {
        bail!("unknown command `{command}`; supported command: inspect");
    }
    let path = args
        .next()
        .context("missing input path; usage: `triforge inspect <asset.glb|asset.gltf> [--json]`")?;
    let json = match args.next().as_deref() {
        None => false,
        Some("--json") => true,
        Some(option) => bail!("unknown option `{option}`; supported option: --json"),
    };
    if args.next().is_some() {
        bail!("too many arguments; usage: `triforge inspect <asset.glb|asset.gltf> [--json]`");
    }

    let summary = inspect_gltf(path)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&summary)?);
    } else {
        println!("TRI-FORGE asset inspection");
        println!("  Source:      {}", summary.source);
        println!("  Format:      {}", summary.format);
        println!("  Scenes:      {}", summary.scene_count);
        println!("  Nodes:       {}", summary.node_count);
        println!("  Meshes:      {}", summary.mesh_count);
        println!("  Primitives:  {}", summary.primitive_count);
        println!("  Vertices:    {}", summary.vertex_count);
        println!("  Indices:     {}", summary.index_count);
        println!("  Triangles*:  {}", summary.triangle_count());
        println!("  Materials:   {}", summary.material_count);
        println!(
            "* Triangle count is estimated from accessor counts; non-triangle topology is not yet reported."
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
