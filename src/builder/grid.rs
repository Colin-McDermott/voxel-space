use super::BuildMode;
use crate::blocks::ShipBuildMode;
use crate::world::VOXEL_SIZE;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

/// Marker component for the build grid
#[derive(Component)]
pub struct BuildGrid;

/// Spawn the floor grid when entering build mode
pub fn spawn_build_grid(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    build_mode: Res<BuildMode>,
) {
    let grid_mesh = create_grid_mesh(build_mode.build_size as u32);
    let mesh_handle = meshes.add(grid_mesh);

    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.3, 0.5, 0.8, 0.3),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });

    let center_world = crate::world::VoxelWorld::voxel_to_world(build_mode.build_center);

    commands.spawn((
        BuildGrid,
        Mesh3d(mesh_handle),
        MeshMaterial3d(material),
        Transform::from_translation(center_world + Vec3::Y * 0.01), // Slightly above floor
    ));
}

/// Update grid position/visibility based on build mode
pub fn update_build_grid(
    build_mode: Res<BuildMode>,
    ship_build_mode: Option<Res<ShipBuildMode>>,
    mut grid_query: Query<&mut Transform, With<BuildGrid>>,
) {
    // Use ShipBuildMode cursor if available, otherwise use BuildMode cursor
    let cursor_y = if let Some(ref sbm) = ship_build_mode {
        sbm.cursor_pos.y as f32 * VOXEL_SIZE
    } else {
        build_mode.cursor_pos.y as f32 * VOXEL_SIZE
    };

    let center = crate::world::VoxelWorld::voxel_to_world(
        IVec3::new(build_mode.build_center.x, 0, build_mode.build_center.z)
    );

    for mut transform in grid_query.iter_mut() {
        transform.translation = center + Vec3::Y * (cursor_y + 0.01);
    }
}

/// Create a grid mesh for the build area
fn create_grid_mesh(half_size: u32) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let size = half_size as i32;
    let y = 0.0;

    // Create grid lines
    for i in -size..=size {
        let x = i as f32 * VOXEL_SIZE;

        // Lines parallel to Z axis
        let idx = positions.len() as u32;
        positions.push([x, y, -size as f32 * VOXEL_SIZE]);
        positions.push([x, y, size as f32 * VOXEL_SIZE]);
        indices.push(idx);
        indices.push(idx + 1);
    }

    for i in -size..=size {
        let z = i as f32 * VOXEL_SIZE;

        // Lines parallel to X axis
        let idx = positions.len() as u32;
        positions.push([-size as f32 * VOXEL_SIZE, y, z]);
        positions.push([size as f32 * VOXEL_SIZE, y, z]);
        indices.push(idx);
        indices.push(idx + 1);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::LineList,
        bevy::render::render_asset::RenderAssetUsages::RENDER_WORLD,
    );

    let vertex_count = positions.len();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, 1.0, 0.0]; vertex_count],
    );
    mesh.insert_indices(Indices::U32(indices));

    mesh
}
