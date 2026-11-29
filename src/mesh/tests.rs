use crate::{ColumnMeshBuilder, HeightMapMeshBuilder, Hex, HexLayout, MeshInfo, PlaneMeshBuilder};
use glam::{Vec2, Vec3};
use std::collections::HashMap;

fn mesh_integrity(mesh: MeshInfo, expected_len: usize) {
    assert_eq!(mesh.vertices.len(), expected_len);
    assert_eq!(mesh.normals.len(), expected_len);
    assert_eq!(mesh.uvs.len(), expected_len);
    for normal in mesh.normals {
        assert!(normal.is_normalized());
    }
    for uv in mesh.uvs {
        assert!(uv.x >= 0.0);
        assert!(uv.y >= 0.0);
        assert!(uv.x <= 1.0);
        assert!(uv.y <= 1.0);
    }
}

#[test]
fn plane_integrity() {
    let mesh = PlaneMeshBuilder::new(&HexLayout::default()).build();
    mesh_integrity(mesh, 6);
}

#[test]
fn column_integrity() {
    let layout = HexLayout::default();
    let mesh = ColumnMeshBuilder::new(&layout, 10.0)
        .without_top_face()
        .without_bottom_face()
        .build();
    mesh_integrity(mesh, 6 * 4);
    let mesh = ColumnMeshBuilder::new(&layout, 10.0)
        .without_bottom_face()
        .build();
    mesh_integrity(mesh, 6 * 4 + 6);
    let mesh = ColumnMeshBuilder::new(&layout, 10.0).build();
    mesh_integrity(mesh, 6 * 4 + 12);
}

/// Asserts every vertex normal is parallel to the geometric normal of the
/// triangles using it (all test meshes have flat shaded faces)
fn assert_normals_match_faces(mesh: &MeshInfo) {
    for tri in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[usize::from(i)]);
        let face_normal = (b - a).cross(c - a).normalize();
        for i in tri {
            let normal = mesh.normals[usize::from(*i)];
            assert!(normal.is_normalized(), "{normal}");
            let alignment = normal.dot(face_normal).abs();
            assert!(alignment > 0.999, "{normal} vs face {face_normal}");
        }
    }
}

#[test]
fn non_uniform_scale_fixes_normals() {
    let layout = HexLayout::default();
    let mesh = ColumnMeshBuilder::new(&layout, 10.0).build();
    assert_normals_match_faces(&mesh);
    let mesh = mesh.with_scale(Vec3::new(4.0, 1.0, 0.5));
    assert_normals_match_faces(&mesh);
}

#[test]
fn heightmap_uniform_heights_no_nan() {
    // A uniform heightmap gives an empty height range: side quad UVs must
    // stay finite
    let layout = HexLayout::default();
    let map: HashMap<Hex, f32> = [
        (Hex::new(0, 0), 2.0),
        (Hex::new(1, 0), 2.0),
        (Hex::new(0, 1), 2.0),
    ]
    .into();
    let mesh = HeightMapMeshBuilder::new(&layout, &map)
        .with_default_height(0.0)
        .build();
    // Side quads must have been generated for the fringe
    assert!(mesh.normals.iter().any(|n| n.y.abs() < 0.5));
    for uv in mesh.uvs {
        assert!(uv.is_finite(), "{uv}");
    }
    for normal in mesh.normals {
        assert!(normal.is_finite());
    }
}

#[test]
fn heightmap_closures_can_borrow_locals() {
    let layout = HexLayout::default();
    let map: HashMap<Hex, f32> = [(Hex::ZERO, 2.0)].into();
    // Non-'static data borrowed by the closure
    let fringe: HashMap<Hex, f32> = Hex::ZERO.ring(1).map(|h| (h, 1.0)).collect();
    let mut builder = HeightMapMeshBuilder::new(&layout, &map);
    // Conditionally set closures must outlive the statement that sets them
    if !fringe.is_empty() {
        builder = builder.with_fringe_heights(|h| fringe.get(&h).copied().unwrap_or(0.0));
    }
    let mesh = builder.build();
    // 6 side quads of 4 vertices on top of the 6 cap vertices
    assert_eq!(mesh.vertices.len(), 6 + 6 * 4);
}

#[test]
fn heightmap_layout_origin_applied_once() {
    let map: HashMap<Hex, f32> = [
        (Hex::new(0, 0), 2.0),
        (Hex::new(1, 0), 1.0),
        (Hex::new(3, -2), 3.0),
    ]
    .into();
    let origin = Vec2::new(10.0, -3.0);
    let build = |layout: &HexLayout| {
        HeightMapMeshBuilder::new(layout, &map)
            .with_default_height(0.0)
            .build()
    };
    let base = build(&HexLayout::default());
    let moved = build(&HexLayout::default().with_origin(origin));
    // Same map instance, so same iteration order and vertex layout
    assert_eq!(base.vertices.len(), moved.vertices.len());
    let offset = Vec3::new(origin.x, 0.0, origin.y);
    for (a, b) in base.vertices.iter().zip(&moved.vertices) {
        assert!((*a + offset).abs_diff_eq(*b, 1e-4), "{a} + {offset} != {b}");
    }
}

#[test]
fn heightmap_side_normals_point_outward() {
    // A single column far from the world origin
    let hex = Hex::new(3, -2);
    let map: HashMap<Hex, f32> = [(hex, 2.0)].into();
    let layout = HexLayout::default().with_origin(Vec2::new(10.0, 5.0));
    let mesh = HeightMapMeshBuilder::new(&layout, &map)
        .with_default_height(0.0)
        .build();
    let center = layout.hex_to_world_pos(hex);
    let mut sides = 0;
    for (v, n) in mesh.vertices.iter().zip(&mesh.normals) {
        let to_vertex = Vec2::new(v.x, v.z) - center;
        // Every vertex lies on the hexagon around its own center
        assert!(
            to_vertex.length() <= 1.0 + 1e-4,
            "{v} too far from {center}"
        );
        if n.y.abs() < 0.5 {
            sides += 1;
            assert!(Vec2::new(n.x, n.z).dot(to_vertex) > 0.0, "{n} at {v}");
        }
    }
    // 6 side quads of 4 vertices
    assert_eq!(sides, 6 * 4);
    assert_normals_match_faces(&mesh);
}
