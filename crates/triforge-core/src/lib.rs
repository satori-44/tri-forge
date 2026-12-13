//! Shared, renderer-independent TRI-FORGE data types.

use serde::{Deserialize, Serialize};

/// Summary of a source asset, suitable for CLI output and future compiler stages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetSummary {
    pub source: String,
    pub format: String,
    pub scene_count: usize,
    pub node_count: usize,
    pub mesh_count: usize,
    pub primitive_count: usize,
    pub vertex_count: usize,
    pub index_count: usize,
    pub material_count: usize,
}

impl AssetSummary {
    /// Return the total number of triangle faces inferred from indexed or unindexed triangles.
    pub fn triangle_count(&self) -> usize {
        self.index_count.max(self.vertex_count) / 3
    }
}

#[cfg(test)]
mod tests {
    use super::AssetSummary;

    #[test]
    fn triangle_count_uses_the_larger_index_or_vertex_count() {
        let summary = AssetSummary {
            source: "model.glb".into(),
            format: "glb".into(),
            scene_count: 1,
            node_count: 1,
            mesh_count: 1,
            primitive_count: 1,
            vertex_count: 9,
            index_count: 6,
            material_count: 0,
        };
        assert_eq!(summary.triangle_count(), 3);
    }
}
