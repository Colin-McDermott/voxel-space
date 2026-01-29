//! Ship builder - place blocks to construct ships
//!
//! Replaces the old voxel-based builder with the new Ship + PlacedBlock system.

use super::{
    ActiveShip, BlockMeshes, BlockRegistry, PlacedBlock, Ship, BLOCK_SIZE,
};
use bevy::prelude::*;

/// Marker component for block visual entities
#[derive(Component)]
pub struct BlockVisual {
    pub block_entity: Entity,
}

/// System to place a block in the active ship
pub fn place_block_in_ship(
    commands: &mut Commands,
    ship: &mut Ship,
    ship_entity: Entity,
    registry: &BlockRegistry,
    meshes: &BlockMeshes,
    block_id: &str,
    position: IVec3,
) -> Option<Entity> {
    // Check if position is already occupied
    if ship.blocks.contains_key(&position) {
        return None;
    }

    let Some(def) = registry.get(block_id) else {
        warn!("Unknown block type: {}", block_id);
        return None;
    };

    // Create the placed block component
    let placed_block = PlacedBlock::new(block_id, position, def.max_health);

    // Get mesh and material
    let mesh_handle = meshes.meshes.get(block_id)?.clone();
    let material_handle = meshes.materials.get(block_id)?.clone();

    // Calculate world position
    let world_pos = ship.local_to_world(position);

    // Spawn the block entity
    let block_entity = commands
        .spawn((
            Mesh3d(mesh_handle),
            MeshMaterial3d(material_handle),
            Transform::from_translation(world_pos),
            PlacedBlock {
                ship_id: Some(ship_entity),
                ..placed_block
            },
        ))
        .id();

    // Add to ship
    ship.add_block(position, block_entity);

    info!("Placed {} at {:?}", block_id, position);
    Some(block_entity)
}

/// System to remove a block from the active ship
pub fn remove_block_from_ship(
    commands: &mut Commands,
    ship: &mut Ship,
    position: IVec3,
) -> bool {
    if let Some(entity) = ship.remove_block(position) {
        commands.entity(entity).despawn_recursive();
        info!("Removed block at {:?}", position);
        true
    } else {
        false
    }
}

/// System to spawn a new empty ship
pub fn spawn_new_ship(
    commands: &mut Commands,
    name: &str,
    world_position: Vec3,
) -> Entity {
    let ship = Ship {
        name: name.to_string(),
        world_position,
        ..Ship::new(name)
    };

    let entity = commands.spawn(ship).id();
    info!("Created new ship '{}' at {:?}", name, world_position);
    entity
}

/// System to finalize a ship and compute interior
pub fn finalize_ship(
    ship: &mut Ship,
    block_query: &Query<&PlacedBlock>,
    registry: &BlockRegistry,
) {
    ship.finalize(block_query, registry);
}

/// System to pressurize a ship's interior
pub fn pressurize_ship(ship: &mut Ship) {
    if !ship.finalized {
        warn!("Cannot pressurize - ship not finalized");
        return;
    }
    ship.pressurize();
}

/// Component for the build cursor ghost block
#[derive(Component)]
pub struct ShipBuildCursor;

/// Resource for ship build mode state
#[derive(Resource)]
pub struct ShipBuildMode {
    /// Ship being edited
    pub ship_entity: Entity,
    /// Current cursor position in ship-local coordinates
    pub cursor_pos: IVec3,
    /// Selected block type
    pub selected_block: String,
    /// Block selection index (for cycling)
    pub selected_index: usize,
    /// Show pressure overlay
    pub show_pressure: bool,
}

impl ShipBuildMode {
    pub fn new(ship_entity: Entity) -> Self {
        Self {
            ship_entity,
            cursor_pos: IVec3::ZERO,
            selected_block: "hull".to_string(),
            selected_index: 0,
            show_pressure: false,
        }
    }

    pub fn cycle_block(&mut self, registry: &BlockRegistry) {
        if registry.build_order.is_empty() {
            return;
        }
        self.selected_index = (self.selected_index + 1) % registry.build_order.len();
        self.selected_block = registry.build_order[self.selected_index].clone();
        info!("Selected block: {}", self.selected_block);
    }

    pub fn move_cursor(&mut self, dir: IVec3) {
        self.cursor_pos += dir;
    }
}

/// System to handle ship build input
pub fn ship_build_input(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut build_mode: ResMut<ShipBuildMode>,
    mut ships: Query<&mut Ship>,
    blocks: Query<&PlacedBlock>,
    registry: Res<BlockRegistry>,
    meshes: Res<BlockMeshes>,
) {
    let Ok(mut ship) = ships.get_mut(build_mode.ship_entity) else {
        return;
    };

    // Movement
    if keyboard.just_pressed(KeyCode::KeyW) {
        build_mode.move_cursor(IVec3::NEG_Z);
    }
    if keyboard.just_pressed(KeyCode::KeyS) {
        build_mode.move_cursor(IVec3::Z);
    }
    if keyboard.just_pressed(KeyCode::KeyA) {
        build_mode.move_cursor(IVec3::NEG_X);
    }
    if keyboard.just_pressed(KeyCode::KeyD) {
        build_mode.move_cursor(IVec3::X);
    }
    if keyboard.just_pressed(KeyCode::KeyQ) {
        build_mode.move_cursor(IVec3::NEG_Y);
    }
    if keyboard.just_pressed(KeyCode::KeyE) {
        build_mode.move_cursor(IVec3::Y);
    }

    // Place block
    if keyboard.just_pressed(KeyCode::Space) {
        place_block_in_ship(
            &mut commands,
            &mut ship,
            build_mode.ship_entity,
            &registry,
            &meshes,
            &build_mode.selected_block,
            build_mode.cursor_pos,
        );
    }

    // Remove block
    if keyboard.just_pressed(KeyCode::Backspace) {
        remove_block_from_ship(&mut commands, &mut ship, build_mode.cursor_pos);
    }

    // Cycle block type
    if keyboard.just_pressed(KeyCode::Tab) {
        build_mode.cycle_block(&registry);
    }

    // Finalize ship (compute interior)
    if keyboard.just_pressed(KeyCode::KeyP) {
        finalize_ship(&mut ship, &blocks, &registry);
        pressurize_ship(&mut ship);
    }

    // Toggle pressure overlay
    if keyboard.just_pressed(KeyCode::KeyV) {
        build_mode.show_pressure = !build_mode.show_pressure;
        info!("Pressure overlay: {}", build_mode.show_pressure);
    }
}

/// System to render the build cursor
pub fn render_ship_build_cursor(
    build_mode: Option<Res<ShipBuildMode>>,
    ships: Query<&Ship>,
    mut gizmos: Gizmos,
) {
    let Some(build_mode) = build_mode else { return };
    let Ok(ship) = ships.get(build_mode.ship_entity) else { return };

    let world_pos = ship.local_to_world(build_mode.cursor_pos);

    // Draw cursor cube
    gizmos.cuboid(
        Transform::from_translation(world_pos).with_scale(Vec3::splat(BLOCK_SIZE)),
        Color::srgba(0.0, 1.0, 0.0, 0.5),
    );
}

/// System to render pressure overlay for ship
pub fn render_ship_pressure_overlay(
    build_mode: Option<Res<ShipBuildMode>>,
    ships: Query<&Ship>,
    mut gizmos: Gizmos,
) {
    let Some(build_mode) = build_mode else { return };
    if !build_mode.show_pressure {
        return;
    }

    let Ok(ship) = ships.get(build_mode.ship_entity) else { return };

    // Draw interior cells
    for pos in &ship.interior_cells {
        let world_pos = ship.local_to_world(*pos);
        let pressure = ship.gas.get(pos).map(|g| g.pressure()).unwrap_or(0.0);

        let color = if pressure > 90.0 {
            Color::srgba(0.0, 0.8, 0.2, 0.15) // Green - good
        } else if pressure > 50.0 {
            Color::srgba(0.8, 0.8, 0.0, 0.2) // Yellow - low
        } else if pressure > 10.0 {
            Color::srgba(0.8, 0.4, 0.0, 0.2) // Orange - very low
        } else {
            Color::srgba(0.1, 0.1, 0.3, 0.1) // Dark - vacuum
        };

        gizmos.cuboid(
            Transform::from_translation(world_pos).with_scale(Vec3::splat(BLOCK_SIZE * 0.9)),
            color,
        );
    }

    // Highlight seal blocks in cyan
    for pos in &ship.seal_blocks {
        let world_pos = ship.local_to_world(*pos);
        gizmos.cuboid(
            Transform::from_translation(world_pos).with_scale(Vec3::splat(BLOCK_SIZE * 1.02)),
            Color::srgba(0.0, 0.8, 0.8, 0.3),
        );
    }
}
