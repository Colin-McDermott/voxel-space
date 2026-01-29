//! Editor tools for block placement and manipulation
//!
//! Controls:
//! - WASD: Move cursor on XZ plane
//! - Q/E: Move cursor on Y axis
//! - LMB: Place block
//! - X/Delete: Delete block
//! - Tab: Cycle block type
//! - R: Rotate block
//! - Ctrl+S: Save ship
//! - Escape: Exit to menu

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use std::collections::HashMap;

use crate::blocks::{
    BlockMeshes, BlockRegistry, ShipSchematic, BLOCK_SIZE,
};
use crate::AppState;

use super::EditorEntity;

/// Marker component for the editor cursor visual
#[derive(Component)]
pub struct EditorCursor;

/// Marker for blocks placed in the editor (not yet part of a ship)
#[derive(Component)]
pub struct EditorBlock;

/// Editor state resource
#[derive(Resource)]
pub struct EditorState {
    /// Current cursor position in block coordinates
    pub cursor_pos: IVec3,
    /// Selected block type index
    pub selected_block_index: usize,
    /// Block rotation (0-3)
    pub rotation: u8,
    /// Ship name for saving
    pub ship_name: String,
    /// Blocks placed in the editor (position -> block_id)
    pub placed_blocks: HashMap<IVec3, PlacedBlockData>,
    /// Whether the editor has unsaved changes
    pub unsaved_changes: bool,
    /// Show save dialog
    pub show_save_dialog: bool,
    /// Grid size for building (half-extent)
    pub grid_half_size: i32,
}

/// Data for a placed block in the editor
#[derive(Clone)]
pub struct PlacedBlockData {
    pub block_id: String,
    pub rotation: u8,
    pub entity: Entity,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            cursor_pos: IVec3::ZERO,
            selected_block_index: 0,
            rotation: 0,
            ship_name: "My Ship".to_string(),
            placed_blocks: HashMap::new(),
            unsaved_changes: false,
            show_save_dialog: false,
            grid_half_size: 64, // 128x128x128 grid centered at origin
        }
    }
}

/// Handle cursor movement input
pub fn editor_cursor_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<EditorState>,
    registry: Res<BlockRegistry>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let half = state.grid_half_size;

    // Cursor movement
    if keyboard.just_pressed(KeyCode::KeyW) {
        state.cursor_pos.z -= 1;
    }
    if keyboard.just_pressed(KeyCode::KeyS) {
        state.cursor_pos.z += 1;
    }
    if keyboard.just_pressed(KeyCode::KeyA) {
        state.cursor_pos.x -= 1;
    }
    if keyboard.just_pressed(KeyCode::KeyD) {
        state.cursor_pos.x += 1;
    }
    if keyboard.just_pressed(KeyCode::KeyQ) {
        state.cursor_pos.y -= 1;
    }
    if keyboard.just_pressed(KeyCode::KeyE) {
        state.cursor_pos.y += 1;
    }

    // Clamp to grid bounds
    state.cursor_pos = state.cursor_pos.clamp(IVec3::splat(-half), IVec3::splat(half - 1));

    // Cycle block type
    if keyboard.just_pressed(KeyCode::Tab) {
        let count = registry.build_order.len();
        if count > 0 {
            if keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight) {
                state.selected_block_index =
                    (state.selected_block_index + count - 1) % count;
            } else {
                state.selected_block_index = (state.selected_block_index + 1) % count;
            }
        }
    }

    // Rotate block
    if keyboard.just_pressed(KeyCode::KeyR) {
        state.rotation = (state.rotation + 1) % 4;
    }

    // Exit to menu (with save prompt if unsaved)
    if keyboard.just_pressed(KeyCode::Escape) {
        if state.unsaved_changes {
            state.show_save_dialog = true;
        } else {
            next_state.set(AppState::MainMenu);
        }
    }
}

/// Update cursor visual position
pub fn update_cursor_visual(
    state: Res<EditorState>,
    mut cursor_query: Query<&mut Transform, With<EditorCursor>>,
) {
    for mut transform in cursor_query.iter_mut() {
        let world_pos = Vec3::new(
            state.cursor_pos.x as f32 * BLOCK_SIZE + BLOCK_SIZE * 0.5,
            state.cursor_pos.y as f32 * BLOCK_SIZE + BLOCK_SIZE * 0.5,
            state.cursor_pos.z as f32 * BLOCK_SIZE + BLOCK_SIZE * 0.5,
        );
        transform.translation = world_pos;
    }
}

/// Handle block placement and deletion
pub fn editor_block_placement(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<EditorState>,
    registry: Res<BlockRegistry>,
    meshes: Res<BlockMeshes>,
) {
    let pos = state.cursor_pos;

    // Place block (LMB)
    if mouse.just_pressed(MouseButton::Left) {
        // Don't place if already occupied
        if state.placed_blocks.contains_key(&pos) {
            return;
        }

        // Get selected block type
        let Some(block_id) = registry.build_order.get(state.selected_block_index) else {
            return;
        };

        let Some(mesh) = meshes.meshes.get(block_id) else {
            return;
        };
        let Some(material) = meshes.materials.get(block_id) else {
            return;
        };

        // Calculate world position
        let world_pos = Vec3::new(
            pos.x as f32 * BLOCK_SIZE + BLOCK_SIZE * 0.5,
            pos.y as f32 * BLOCK_SIZE + BLOCK_SIZE * 0.5,
            pos.z as f32 * BLOCK_SIZE + BLOCK_SIZE * 0.5,
        );

        // Spawn block entity
        let rotation = state.rotation;
        let rotation_quat = Quat::from_rotation_y(rotation as f32 * std::f32::consts::FRAC_PI_2);
        let entity = commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(world_pos).with_rotation(rotation_quat),
                EditorBlock,
                EditorEntity,
            ))
            .id();

        state.placed_blocks.insert(
            pos,
            PlacedBlockData {
                block_id: block_id.clone(),
                rotation,
                entity,
            },
        );
        state.unsaved_changes = true;
    }

    // Delete block (X or Delete)
    if keyboard.just_pressed(KeyCode::KeyX) || keyboard.just_pressed(KeyCode::Delete) {
        if let Some(block) = state.placed_blocks.remove(&pos) {
            commands.entity(block.entity).despawn_recursive();
            state.unsaved_changes = true;
        }
    }
}

/// Handle save input (Ctrl+S)
pub fn editor_save_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<EditorState>,
) {
    if keyboard.just_pressed(KeyCode::KeyS)
        && (keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight))
    {
        state.show_save_dialog = true;
    }
}

/// Save the current ship to a schematic file
fn save_ship(state: &mut EditorState) -> Result<(), String> {
    if state.placed_blocks.is_empty() {
        return Err("No blocks placed!".to_string());
    }

    // Calculate bounds
    let mut min = IVec3::splat(i32::MAX);
    let mut max = IVec3::splat(i32::MIN);
    for pos in state.placed_blocks.keys() {
        min = min.min(*pos);
        max = max.max(*pos);
    }

    // Create schematic
    let blocks: Vec<crate::blocks::schematic::SchematicBlock> = state
        .placed_blocks
        .iter()
        .map(|(pos, data)| crate::blocks::schematic::SchematicBlock {
            position: *pos,
            block_id: data.block_id.clone(),
            rotation: data.rotation,
        })
        .collect();

    let schematic = ShipSchematic {
        version: ShipSchematic::VERSION,
        name: state.ship_name.clone(),
        blocks,
        bounds: (min, max),
        metadata: crate::blocks::schematic::SchematicMetadata {
            block_count: state.placed_blocks.len(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            ..default()
        },
    };

    let path = schematic.default_save_path();
    schematic.save(&path).map_err(|e| e.to_string())?;

    state.unsaved_changes = false;
    info!("Ship saved to {:?}", path);

    Ok(())
}

/// Draw editor UI (block palette, info, save dialog)
pub fn editor_ui(
    mut contexts: EguiContexts,
    mut state: ResMut<EditorState>,
    registry: Res<BlockRegistry>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let ctx = contexts.ctx_mut();

    // Block palette window (left side)
    egui::Window::new("Block Palette")
        .fixed_pos(egui::pos2(10.0, 10.0))
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.set_min_width(200.0);

            ui.label(
                egui::RichText::new("Ship Builder")
                    .size(18.0)
                    .color(egui::Color32::from_rgb(200, 220, 255))
                    .strong(),
            );

            ui.separator();

            // Current block
            if let Some(block_id) = registry.build_order.get(state.selected_block_index) {
                if let Some(def) = registry.get(block_id) {
                    ui.label(format!("Selected: {}", def.name));
                }
            }

            ui.label(format!("Rotation: {}°", state.rotation * 90));

            ui.separator();

            // Block list
            ui.label("Blocks (Tab to cycle):");
            egui::ScrollArea::vertical()
                .max_height(300.0)
                .show(ui, |ui| {
                    for (i, block_id) in registry.build_order.iter().enumerate() {
                        if let Some(def) = registry.get(block_id) {
                            let is_selected = i == state.selected_block_index;
                            let text = if is_selected {
                                egui::RichText::new(&def.name)
                                    .color(egui::Color32::WHITE)
                                    .strong()
                            } else {
                                egui::RichText::new(&def.name).color(egui::Color32::GRAY)
                            };

                            if ui.selectable_label(is_selected, text).clicked() {
                                state.selected_block_index = i;
                            }
                        }
                    }
                });
        });

    // Info window (bottom left)
    egui::Window::new("Info")
        .fixed_pos(egui::pos2(10.0, 400.0))
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label(format!(
                "Cursor: ({}, {}, {})",
                state.cursor_pos.x, state.cursor_pos.y, state.cursor_pos.z
            ));
            ui.label(format!("Blocks: {}", state.placed_blocks.len()));

            if state.unsaved_changes {
                ui.label(
                    egui::RichText::new("Unsaved changes")
                        .color(egui::Color32::from_rgb(255, 200, 100)),
                );
            }

            ui.separator();
            ui.label("Controls:");
            ui.label("WASD - Move XZ");
            ui.label("Q/E - Move Y");
            ui.label("LMB - Place");
            ui.label("X - Delete");
            ui.label("Tab - Cycle block");
            ui.label("R - Rotate");
            ui.label("Ctrl+S - Save");
            ui.label("ESC - Exit");
        });

    // Save dialog
    if state.show_save_dialog {
        egui::Window::new("Save Ship")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Ship name:");
                    ui.text_edit_singleline(&mut state.ship_name);
                });

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        match save_ship(&mut state) {
                            Ok(()) => {
                                state.show_save_dialog = false;
                            }
                            Err(e) => {
                                error!("Failed to save ship: {}", e);
                            }
                        }
                    }

                    if ui.button("Cancel").clicked() {
                        state.show_save_dialog = false;
                    }

                    if state.unsaved_changes {
                        if ui.button("Discard & Exit").clicked() {
                            state.show_save_dialog = false;
                            next_state.set(AppState::MainMenu);
                        }
                    }
                });
            });
    }
}
