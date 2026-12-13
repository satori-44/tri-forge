//! Source-asset inspection and import adapters.

use std::path::Path;

use anyhow::{Context, Result, bail};
use triforge_core::AssetSummary;

/// Parse a GLB/ glTF document and report structural geometry counts.
///
/// This initial inspector uses accessor metadata, so it does not decode vertex/index buffers.
pub fn inspect_gltf(path: impl AsRef<Path>) -> Result<AssetSummary> {
    let path = path.as_ref();
    let document = gltf::Gltf::open(path)
        .with_context(|| format!("failed to parse glTF asset {}", path.display()))?;
    let format = match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "glb" => "glb",
        "gltf" => "gltf",
        ext => bail!("unsupported input extension .{ext}; supported: .glb, .gltf"),
    };

    let mut summary = AssetSummary {
        source: path.display().to_string(),
        format: format.to_string(),
        scene_count: document.scenes().count(),
        node_count: document.nodes().count(),
        mesh_count: document.meshes().count(),
        primitive_count: 0,
        vertex_count: 0,
        index_count: 0,
        material_count: document.materials().count(),
    };

    for mesh in document.meshes() {
        for primitive in mesh.primitives() {
            summary.primitive_count += 1;
            if let Some(position) = primitive.attributes().find_map(|(semantic, accessor)| {
                (semantic == gltf::Semantic::Positions).then_some(accessor)
            }) {
                summary.vertex_count += position.count();
            }
            if let Some(indices) = primitive.indices() {
                summary.index_count += indices.count();
            }
        }
    }

    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::inspect_gltf;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn inspects_minimal_glb_document() {
        let json = br#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],"buffers":[{"byteLength":36}],"bufferViews":[{"buffer":0,"byteLength":36,"byteOffset":0,"target":34962}]}"#;
        let padded_len = (json.len() + 3) & !3;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"glTF");
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&(12 + 8 + padded_len as u32).to_le_bytes());
        bytes.extend_from_slice(&(padded_len as u32).to_le_bytes());
        bytes.extend_from_slice(&0x4E4F534Au32.to_le_bytes());
        bytes.extend_from_slice(json);
        bytes.resize(20 + padded_len, b' ');
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("triforge-{unique}.glb"));
        fs::write(&path, bytes).unwrap();
        let result = inspect_gltf(&path).unwrap();
        fs::remove_file(path).unwrap();
        assert_eq!(result.format, "glb");
        assert_eq!(result.scene_count, 1);
        assert_eq!(result.primitive_count, 1);
        assert_eq!(result.vertex_count, 3);
        assert_eq!(result.triangle_count(), 1);
    }
}
