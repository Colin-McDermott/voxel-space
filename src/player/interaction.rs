// Player interaction with terminals and objects

use crate::ui::FabricatorOpen;
use crate::world::{BlockType, Voxel, VoxelWorld};
use bevy::prelude::*;

/// Maximum distance for interaction (world units)
const INTERACTION_DISTANCE: f32 = 2.5;

/// Resource tracking what the player is looking at / near
#[derive(Resource, Default)]
pub struct InteractionTarget {
    /// The block type we can interact with
    pub block_type: Option<BlockType>,
    /// World position of the interactable
    pub position: Option<Vec3>,
    /// Voxel position
    pub voxel_pos: Option<IVec3>,
}

/// Event when player interacts with item fabricator
#[derive(Event)]
pub struct OpenItemFabricatorEvent {
    pub position: Vec3,
}

/// Event when player interacts with shop kiosk
#[derive(Event)]
pub struct OpenShopEvent {
    pub position: Vec3,
}

/// Event when player toggles a door
#[derive(Event)]
pub struct ToggleDoorEvent {
    pub voxel_pos: IVec3,
}

/// System to detect nearby interactable blocks
pub fn detect_interaction_target(
    player_query: Query<&Transform, With<super::Player>>,
    world: Res<VoxelWorld>,
    mut target: ResMut<InteractionTarget>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };

    let player_pos = player_transform.translation;

    // Debug: Log player position periodically (every ~60 frames based on position changes)
    static mut LAST_LOG_POS: Option<Vec3> = None;
    unsafe {
        if LAST_LOG_POS.is_none() || LAST_LOG_POS.unwrap().distance(player_pos) > 2.0 {
            info!("Player at world pos: {:?}, voxel pos: {:?}", player_pos, VoxelWorld::world_to_voxel(player_pos));
            LAST_LOG_POS = Some(player_pos);
        }
    }

    // Check voxels in a small radius around the player
    let check_radius = (INTERACTION_DISTANCE / 0.25) as i32 + 1;
    let player_voxel = VoxelWorld::world_to_voxel(player_pos);

    let mut closest_dist = f32::MAX;
    let mut closest_target: Option<(BlockType, Vec3, IVec3)> = None;

    // Search range: wider in Y to catch doors at different heights
    // Player eye level is about 0.85 above feet, doors can be 1-5 voxels high
    for dx in -check_radius..=check_radius {
        for dy in -4..=8 {
            for dz in -check_radius..=check_radius {
                let voxel_pos = player_voxel + IVec3::new(dx, dy, dz);
                if let Some(voxel) = world.get_voxel(voxel_pos) {
                    if voxel.block_type.is_interactable() {
                        let world_pos = VoxelWorld::voxel_to_world(voxel_pos);
                        let dist = player_pos.distance(world_pos);

                        if dist < INTERACTION_DISTANCE && dist < closest_dist {
                            closest_dist = dist;
                            closest_target = Some((voxel.block_type, world_pos, voxel_pos));
                        }
                    }
                }
            }
        }
    }

    if let Some((block_type, pos, voxel_pos)) = closest_target {
        // Debug: log when target changes
        if target.block_type != Some(block_type) {
            info!("Interaction target changed to {:?} at voxel {:?} (world {:?})", block_type, voxel_pos, pos);
        }
        target.block_type = Some(block_type);
        target.position = Some(pos);
        target.voxel_pos = Some(voxel_pos);
    } else {
        if target.block_type.is_some() {
            info!("Interaction target cleared");
        }
        target.block_type = None;
        target.position = None;
        target.voxel_pos = None;
    }
}

/// System to handle interaction input
pub fn handle_interaction_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    target: Res<InteractionTarget>,
    fabricator_open: Option<Res<FabricatorOpen>>,
    mut commands: Commands,
    mut fabricator_events: EventWriter<OpenItemFabricatorEvent>,
    mut shop_events: EventWriter<OpenShopEvent>,
    mut door_events: EventWriter<ToggleDoorEvent>,
) {
    // E key to interact
    if !keyboard.just_pressed(KeyCode::KeyE) {
        return;
    }

    info!("E key pressed, target: {:?}", target.block_type);

    // If fabricator is open, E closes it (handled by fabricator UI)
    if fabricator_open.is_some() {
        info!("Fabricator is open, ignoring");
        return;
    }

    // Check what we're targeting
    let Some(block_type) = target.block_type else {
        info!("No target block type");
        return;
    };
    let Some(position) = target.position else {
        info!("No target position");
        return;
    };

    info!("Interacting with {:?} at {:?}", block_type, position);

    match block_type {
        BlockType::ItemFabricator => {
            // Open fabricator crafting UI
            commands.insert_resource(FabricatorOpen);
            fabricator_events.send(OpenItemFabricatorEvent { position });
        }
        BlockType::ShopKiosk => {
            shop_events.send(OpenShopEvent { position });
        }
        BlockType::Terminal => {
            // Terminal interaction - could open ship builder or other menu
        }
        BlockType::DoorClosed | BlockType::DoorOpen | BlockType::HangarDoorClosed | BlockType::HangarDoorOpen => {
            // Toggle the door
            if let Some(voxel_pos) = target.voxel_pos {
                info!("Sending door toggle event for {:?}", voxel_pos);
                door_events.send(ToggleDoorEvent { voxel_pos });
            }
        }
        _ => {}
    }
}

/// System to handle door toggle events
pub fn handle_door_toggle(
    mut events: EventReader<ToggleDoorEvent>,
    mut world: ResMut<VoxelWorld>,
    mut gas_events: EventWriter<crate::simulation::GasUpdateEvent>,
) {
    for event in events.read() {
        info!("Processing ToggleDoorEvent at {:?}", event.voxel_pos);

        // Get the door type at this position
        let Some(voxel) = world.get_voxel(event.voxel_pos) else {
            info!("  No voxel found at position!");
            continue;
        };

        info!("  Found voxel type: {:?}", voxel.block_type);

        if !voxel.block_type.is_door() {
            info!("  Voxel is not a door, skipping");
            continue;
        }

        let original_type = voxel.block_type;
        let new_type = original_type.toggle_door();

        // Find all connected door voxels of the same type and toggle them
        // This handles multi-voxel doors
        let mut to_toggle = Vec::new();
        let mut checked = std::collections::HashSet::new();
        let mut queue = vec![event.voxel_pos];

        while let Some(pos) = queue.pop() {
            if checked.contains(&pos) {
                continue;
            }
            checked.insert(pos);

            if let Some(v) = world.get_voxel(pos) {
                if v.block_type == original_type {
                    to_toggle.push(pos);

                    // Check adjacent voxels (6-connected)
                    for offset in [
                        IVec3::X, IVec3::NEG_X,
                        IVec3::Y, IVec3::NEG_Y,
                        IVec3::Z, IVec3::NEG_Z,
                    ] {
                        let neighbor = pos + offset;
                        if !checked.contains(&neighbor) {
                            queue.push(neighbor);
                        }
                    }
                }
            }
        }

        // Toggle all connected door voxels (chunks auto-marked dirty by set_voxel)
        for pos in &to_toggle {
            if let Some(old_voxel) = world.get_voxel(*pos) {
                let mut new_voxel = Voxel::new(new_type);
                new_voxel.orientation = old_voxel.orientation;
                world.set_voxel(*pos, Some(new_voxel));
            }
        }

        // Trigger gas simulation update around the door
        if !to_toggle.is_empty() {
            gas_events.send(crate::simulation::GasUpdateEvent {
                position: to_toggle[0],
            });
        }

        info!("Toggled {} door voxels from {:?} to {:?}", to_toggle.len(), original_type, new_type);
    }
}

/// UI system to show interaction prompt
pub fn interaction_prompt_ui(
    mut contexts: bevy_egui::EguiContexts,
    target: Res<InteractionTarget>,
    fabricator_open: Option<Res<FabricatorOpen>>,
) {
    // Don't show prompt if fabricator is open
    if fabricator_open.is_some() {
        return;
    }

    let Some(block_type) = target.block_type else {
        return;
    };

    let prompt = match block_type {
        BlockType::ItemFabricator => "Press [E] to use Item Fabricator",
        BlockType::ShopKiosk => "Press [E] to open Shop",
        BlockType::Terminal => "Press [E] to use Terminal",
        BlockType::DoorClosed => "Press [E] to Open Door",
        BlockType::DoorOpen => "Press [E] to Close Door",
        BlockType::HangarDoorClosed => "Press [E] to Open Hangar Door",
        BlockType::HangarDoorOpen => "Press [E] to Close Hangar Door",
        _ => return,
    };

    bevy_egui::egui::Window::new("Interaction")
        .anchor(bevy_egui::egui::Align2::CENTER_CENTER, [0.0, 100.0])
        .resizable(false)
        .collapsible(false)
        .title_bar(false)
        .show(contexts.ctx_mut(), |ui| {
            ui.label(bevy_egui::egui::RichText::new(prompt).size(18.0));
        });
}
