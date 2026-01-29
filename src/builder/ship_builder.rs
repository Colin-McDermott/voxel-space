//! Legacy ship builder - voxel-based building using VoxelWorld
//!
//! **DEPRECATED**: This module is being phased out in favor of the Ship + PlacedBlock
//! system in `blocks/ship_builder.rs`. When `ShipBuildMode` exists (new system),
//! this module's input system is skipped.
//!
//! The new system provides:
//! - Per-ship gas simulation (Ship.gas instead of global GasWorld)
//! - Block-based building with health and damage states
//! - Ship save/load (planned)
//!
//! This module is kept for backwards compatibility with VoxelWorld-based collision
//! and for VOX item placement.

use super::BuildMode;
use crate::items::registry::ImportedItemRegistry;
use crate::machines::vox_items::{spawn_vox_item, VoxItemRegistry};
use crate::simulation::GasUpdateEvent;
use crate::world::{BlockType, Voxel, VoxelWorld};
use bevy::prelude::*;

/// System that handles build mode keyboard input
/// NOTE: When ShipBuildMode exists, input is handled by blocks::ship_builder instead
pub fn build_mode_input_system(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut build_mode: ResMut<BuildMode>,
    mut world: ResMut<VoxelWorld>,
    mut gas_events: EventWriter<GasUpdateEvent>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    vox_registry: Res<VoxItemRegistry>,
    imported_registry: Res<ImportedItemRegistry>,
    ship_build_mode: Option<Res<crate::blocks::ShipBuildMode>>,
) {
    // If the new ship build mode is active, let that system handle input
    if ship_build_mode.is_some() {
        return;
    }
    // Movement controls
    if keyboard.just_pressed(KeyCode::KeyW) {
        move_cursor(&mut build_mode, IVec3::NEG_Z);
    }
    if keyboard.just_pressed(KeyCode::KeyS) {
        move_cursor(&mut build_mode, IVec3::Z);
    }
    if keyboard.just_pressed(KeyCode::KeyA) {
        move_cursor(&mut build_mode, IVec3::NEG_X);
    }
    if keyboard.just_pressed(KeyCode::KeyD) {
        move_cursor(&mut build_mode, IVec3::X);
    }
    if keyboard.just_pressed(KeyCode::KeyQ) {
        move_cursor(&mut build_mode, IVec3::NEG_Y);
    }
    if keyboard.just_pressed(KeyCode::KeyE) {
        move_cursor(&mut build_mode, IVec3::Y);
    }

    // Place with Space
    if keyboard.just_pressed(KeyCode::Space) {
        if build_mode.item_mode {
            // Place VOX item
            if let Some(item_name) = get_selected_item_name(&build_mode, &vox_registry) {
                let world_pos = VoxelWorld::voxel_to_world(build_mode.cursor_pos);
                spawn_vox_item(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &vox_registry,
                    &imported_registry,
                    &item_name,
                    world_pos,
                    0.125, // Standard item scale
                );
                info!("Placed VOX item '{}' at {:?}", item_name, world_pos);
            }
        } else {
            // Place block
            if place_block(&build_mode, &mut world) {
                gas_events.send(GasUpdateEvent { position: build_mode.cursor_pos });
            }
        }
    }

    // Delete block with Backspace
    if keyboard.just_pressed(KeyCode::Backspace) {
        if delete_block(&build_mode, &mut world) {
            // Trigger gas simulation update - air can now flow through
            gas_events.send(GasUpdateEvent { position: build_mode.cursor_pos });
        }
    }

    // Cycle selection with Tab
    if keyboard.just_pressed(KeyCode::Tab) {
        if build_mode.item_mode {
            // Cycle VOX items
            let item_count = vox_registry.items.len();
            if item_count > 0 {
                build_mode.selected_item_index = (build_mode.selected_item_index + 1) % item_count;
                if let Some(name) = get_selected_item_name(&build_mode, &vox_registry) {
                    info!("Selected VOX item: {}", name);
                }
            }
        } else {
            // Cycle block types
            build_mode.cycle_block_type();
        }
    }

    // Rotate block with R
    if keyboard.just_pressed(KeyCode::KeyR) {
        build_mode.rotate_block();
    }

    // Pressurize sealed areas with P
    // NOTE: Now handled automatically by Ship.pressurize() when ship is finalized
    if keyboard.just_pressed(KeyCode::KeyP) {
        info!("Pressurization is automatic in Ship-based building (blocks/ship_builder.rs)");
    }

    // Toggle pressure overlay with V
    if keyboard.just_pressed(KeyCode::KeyV) {
        build_mode.show_pressure = !build_mode.show_pressure;
        info!("Pressure overlay: {}", if build_mode.show_pressure { "ON" } else { "OFF" });
    }

    // Toggle item placement mode with F
    if keyboard.just_pressed(KeyCode::KeyF) {
        build_mode.item_mode = !build_mode.item_mode;
        if build_mode.item_mode {
            if let Some(name) = get_selected_item_name(&build_mode, &vox_registry) {
                info!("Item mode: placing '{}'", name);
            } else {
                info!("Item mode: no VOX items loaded");
            }
        } else {
            info!("Block mode: placing {:?}", build_mode.selected_block_type());
        }
    }
}

/// Get the name of the currently selected VOX item
fn get_selected_item_name(build_mode: &BuildMode, registry: &VoxItemRegistry) -> Option<String> {
    registry.items.get(build_mode.selected_item_index).map(|i| i.name.clone())
}

fn move_cursor(build_mode: &mut BuildMode, direction: IVec3) {
    let new_pos = build_mode.cursor_pos + direction;
    if build_mode.is_in_build_area(new_pos) {
        build_mode.cursor_pos = new_pos;
    }
}

fn place_block(build_mode: &BuildMode, world: &mut VoxelWorld) -> bool {
    let pos = build_mode.cursor_pos;

    // Don't place if already occupied
    if world.is_solid(pos) {
        return false;
    }

    let block_type = build_mode.selected_block_type();
    let voxel = Voxel::new(block_type).with_orientation(build_mode.orientation);
    world.set_voxel(pos, Some(voxel));
    true
}

fn delete_block(build_mode: &BuildMode, world: &mut VoxelWorld) -> bool {
    let pos = build_mode.cursor_pos;
    if world.get_voxel(pos).is_none() {
        return false;
    }
    world.set_voxel(pos, None);
    true
}

/// Calculate ship statistics from placed voxels
pub fn calculate_ship_stats(world: &VoxelWorld, build_area_center: IVec3, build_size: i32) -> ShipStats {
    let mut stats = ShipStats::default();

    for x in -build_size..=build_size {
        for y in 0..=build_size {
            for z in -build_size..=build_size {
                let pos = build_area_center + IVec3::new(x, y, z);
                if let Some(voxel) = world.get_voxel(pos) {
                    stats.voxel_count += 1;
                    stats.mass += voxel.block_type.mass();

                    match voxel.block_type {
                        BlockType::Pipe => stats.pipe_count += 1,
                        BlockType::Wire => stats.wire_count += 1,
                        _ => {}
                    }
                }
            }
        }
    }

    // TODO: Check connectivity and sealed status
    stats.all_connected = true;
    stats.is_sealed = false;

    stats
}

#[derive(Default, Debug)]
pub struct ShipStats {
    pub voxel_count: u32,
    pub mass: f32,
    pub pipe_count: u32,
    pub wire_count: u32,
    pub all_connected: bool,
    pub is_sealed: bool,
}

// NOTE: pressurize_sealed_areas removed - now handled by Ship.pressurize() in blocks/placement.rs
