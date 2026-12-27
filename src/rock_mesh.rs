use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::rock::Geometry;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shading {
    #[default]
    Flat,
    Smooth,
}

pub fn mesh(geometry: &Geometry, shading: Shading) -> Mesh {
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    match shading {
        Shading::Flat => {
            let count = geometry.triangles.len() * 3;
            let mut positions = Vec::with_capacity(count);
            let mut normals = Vec::with_capacity(count);
            for &triangle in &geometry.triangles {
                let normal = geometry.face_normal(triangle).normalize().to_array();
                positions
                    .extend(triangle.map(|index| geometry.positions[index as usize].to_array()));
                normals.extend([normal; 3]);
            }
            mesh.with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        }
        Shading::Smooth => {
            let mut normals = vec![Vec3::ZERO; geometry.positions.len()];
            for &triangle in &geometry.triangles {
                // The cross product weights the contribution by twice the face area.
                let normal = geometry.face_normal(triangle);
                for index in triangle {
                    normals[index as usize] += normal;
                }
            }
            let normals: Vec<_> = normals
                .into_iter()
                .map(|normal| normal.normalize().to_array())
                .collect();
            let positions: Vec<_> = geometry
                .positions
                .iter()
                .map(|position| position.to_array())
                .collect();
            let indices = geometry.triangles.iter().flatten().copied().collect();
            mesh.with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
                .with_inserted_indices(Indices::U32(indices))
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;
    use crate::rock::{Parameters, generate};

    fn vectors(mesh: &Mesh, attribute: bevy::mesh::MeshVertexAttribute) -> &[[f32; 3]] {
        let Some(VertexAttributeValues::Float32x3(values)) = mesh.attribute(attribute) else {
            panic!("expected a three-component mesh attribute");
        };
        values
    }

    #[test]
    fn shading_preserves_triangles_and_sets_unit_outward_normals() {
        for (subdivision, seed) in [(1, 0), (2, 43), (3, u64::MAX)] {
            let geometry = generate(Parameters {
                seed,
                dimensions: Vec3::new(0.25, 1.1, 3.0),
                subdivision,
                roughness: 1.0,
            })
            .unwrap();
            let flat = mesh(&geometry, Shading::Flat);
            let smooth = mesh(&geometry, Shading::Smooth);
            let flat_positions = vectors(&flat, Mesh::ATTRIBUTE_POSITION);
            let flat_normals = vectors(&flat, Mesh::ATTRIBUTE_NORMAL);
            let smooth_positions = vectors(&smooth, Mesh::ATTRIBUTE_POSITION);
            let smooth_normals = vectors(&smooth, Mesh::ATTRIBUTE_NORMAL);
            let indices: Vec<_> = smooth.indices().unwrap().iter().collect();
            assert!(flat.indices().is_none());
            assert_eq!(flat_positions.len(), geometry.triangles.len() * 3);
            assert_eq!(flat_positions.len(), indices.len());
            assert_eq!(smooth_positions.len(), geometry.positions.len());
            assert_eq!(flat_normals.len(), flat_positions.len());
            assert_eq!(smooth_normals.len(), smooth_positions.len());
            let interior = (geometry.positions[0] + geometry.positions[3]) * 0.5;
            for (slot, &index) in indices.iter().enumerate() {
                let triangle = geometry.triangles[slot / 3];
                assert_eq!(index, triangle[slot % 3] as usize);
                assert_eq!(flat_positions[slot], smooth_positions[index]);
                assert_eq!(
                    smooth_positions[index],
                    geometry.positions[index].to_array()
                );
                let flat = Vec3::from_array(flat_normals[slot]);
                let smooth = Vec3::from_array(smooth_normals[index]);
                for normal in [flat, smooth] {
                    assert!(normal.is_finite());
                    assert!((normal.length() - 1.0).abs() < 1e-6);
                    assert!(normal.dot(geometry.positions[index] - interior) > 0.0);
                }
                assert!(flat.abs_diff_eq(geometry.face_normal(triangle).normalize(), 1e-6));
            }
        }
    }
}
