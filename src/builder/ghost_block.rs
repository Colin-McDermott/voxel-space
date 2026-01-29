use super::BuildMode;
use crate::blocks::ShipBuildMode;
use crate::world::{VoxelWorld, VOXEL_SIZE};
use bevy::prelude::*;

/// Marker component for the ghost block preview
#[derive(Component)]
pub struct GhostBlock;

/// Spawn the ghost block when entering build mode
pub fn spawn_build_mode_visuals(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Create ghost block mesh (slightly smaller cube)
    let ghost_size = VOXEL_SIZE * 0.95;
    let mesh = meshes.add(Cuboid::new(ghost_size, ghost_size, ghost_size));

    // Semi-transparent material
    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.2, 0.8, 0.2, 0.5),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    commands.spawn((
        GhostBlock,
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::default(),
    ));
}

/// Despawn build mode visuals when exiting
pub fn despawn_build_mode_visuals(
    mut commands: Commands,
    ghost_blocks: Query<Entity, With<GhostBlock>>,
    grids: Query<Entity, With<super::BuildGrid>>,
) {
    for entity in ghost_blocks.iter() {
        commands.entity(entity).despawn();
    }
    for entity in grids.iter() {
        commands.entity(entity).despawn();
    }
}

/// Update ghost block position and appearance
pub fn update_ghost_block(
    build_mode: Res<BuildMode>,
    ship_build_mode: Option<Res<ShipBuildMode>>,
    world: Res<VoxelWorld>,
    ships: Query<&crate::blocks::Ship>,
    block_registry: Res<crate::blocks::BlockRegistry>,
    mut ghost_query: Query<(&mut Transform, &MeshMaterial3d<StandardMaterial>), With<GhostBlock>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok((mut transform, material_handle)) = ghost_query.get_single_mut() else {
        return;
    };

    // Use ShipBuildMode cursor if available, otherwise use BuildMode cursor
    let cursor_pos = if let Some(ref sbm) = ship_build_mode {
        sbm.cursor_pos
    } else {
        build_mode.cursor_pos
    };

    // Update position
    let world_pos = VoxelWorld::voxel_to_world(cursor_pos);
    transform.translation = world_pos;

    // Update rotation
    transform.rotation = build_mode.orientation.to_quat();

    // Determine if placement is valid and get block color
    let (can_place, block_color) = if let Some(ref sbm) = ship_build_mode {
        // New ship build mode
        let occupied = ships
            .get(sbm.ship_entity)
            .map(|s| s.blocks.contains_key(&cursor_pos))
            .unwrap_or(false);
        let color = block_registry
            .get(&sbm.selected_block)
            .map(|def| match def.id.as_str() {
                "hull" => Color::srgb(0.4, 0.4, 0.45),
                "hull_reinforced" => Color::srgb(0.5, 0.5, 0.55),
                "interior" => Color::srgb(0.6, 0.55, 0.5),
                "floor" => Color::srgb(0.35, 0.35, 0.4),
                "glass" => Color::srgba(0.7, 0.8, 0.9, 0.3),
                "light" => Color::srgb(1.0, 0.95, 0.8),
                _ => Color::srgb(0.5, 0.5, 0.5),
            })
            .unwrap_or(Color::srgb(0.5, 0.5, 0.5));
        (!occupied, color)
    } else {
        // Old build mode
        (!world.is_solid(cursor_pos), build_mode.selected_block_type().color())
    };

    if let Some(material) = materials.get_mut(&material_handle.0) {
        if can_place {
            // Tint with block type color, semi-transparent
            material.base_color = Color::srgba(
                block_color.to_linear().red,
                block_color.to_linear().green,
                block_color.to_linear().blue,
                0.5,
            );
        } else {
            // Red tint for invalid placement
            material.base_color = Color::srgba(1.0, 0.2, 0.2, 0.5);
        }
    }
}
