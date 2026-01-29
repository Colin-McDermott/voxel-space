//! Ship selection screen for Stellar Drift
//!
//! Allows players to select a ship before starting gameplay.
//! Scans saves/ships/*.json for saved ships and assets/vox/*.vox for templates.

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, PrimaryWindow};
use bevy_egui::{egui, EguiContexts};
use std::path::PathBuf;

use crate::blocks::schematic::{list_saved_ships, ShipSchematic};
use crate::AppState;

/// Marker for the ship selection camera
#[derive(Component)]
pub struct ShipSelectionCamera;

/// Resource tracking available ships and selection state
#[derive(Resource)]
pub struct ShipSelectionState {
    /// List of available ship files (JSON schematics)
    pub saved_ships: Vec<ShipEntry>,
    /// List of VOX template files
    pub vox_templates: Vec<VoxEntry>,
    /// Currently selected index (-1 if none)
    pub selected_index: i32,
    /// Whether we're showing saved ships (true) or VOX templates (false)
    pub showing_saved: bool,
    /// Needs refresh
    pub needs_scan: bool,
}

impl Default for ShipSelectionState {
    fn default() -> Self {
        Self {
            saved_ships: Vec::new(),
            vox_templates: Vec::new(),
            selected_index: -1,
            showing_saved: true,
            needs_scan: true,
        }
    }
}

/// Entry for a saved ship schematic
#[derive(Clone)]
pub struct ShipEntry {
    pub path: PathBuf,
    pub name: String,
    pub block_count: usize,
}

/// Entry for a VOX template file
#[derive(Clone)]
pub struct VoxEntry {
    pub path: PathBuf,
    pub name: String,
}

/// Selected ship to load into gameplay
#[derive(Resource)]
pub struct SelectedShip {
    pub schematic: Option<ShipSchematic>,
    pub vox_path: Option<PathBuf>,
}

impl Default for SelectedShip {
    fn default() -> Self {
        Self {
            schematic: None,
            vox_path: None,
        }
    }
}

/// Setup ship selection screen
pub fn setup_ship_selection(
    mut commands: Commands,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    info!("Setting up ship selection");
    // Ensure cursor is visible
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor_options.grab_mode = CursorGrabMode::None;
        window.cursor_options.visible = true;
    }

    // Initialize selection state
    commands.insert_resource(ShipSelectionState::default());
    commands.insert_resource(SelectedShip::default());
}

/// Cleanup ship selection state
pub fn cleanup_ship_selection(
    mut commands: Commands,
) {
    info!("Cleaning up ship selection");
    commands.remove_resource::<ShipSelectionState>();
    // Keep SelectedShip for gameplay to use
}

/// Scan for available ships
pub fn scan_ships(mut state: ResMut<ShipSelectionState>) {
    if !state.needs_scan {
        return;
    }
    state.needs_scan = false;

    // Scan saved ships
    state.saved_ships.clear();
    for path in list_saved_ships() {
        if let Ok(schematic) = ShipSchematic::load(&path) {
            state.saved_ships.push(ShipEntry {
                path: path.clone(),
                name: schematic.name,
                block_count: schematic.blocks.len(),
            });
        }
    }

    // Scan VOX templates
    state.vox_templates.clear();
    let vox_dir = std::path::Path::new("assets/vox");
    if vox_dir.exists() {
        if let Ok(entries) = std::fs::read_dir(vox_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.extension().map(|e| e == "vox").unwrap_or(false) {
                    let name = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Unknown")
                        .to_string();
                    state.vox_templates.push(VoxEntry { path, name });
                }
            }
        }
    }

    info!(
        "Found {} saved ships, {} VOX templates",
        state.saved_ships.len(),
        state.vox_templates.len()
    );
}

/// Draw ship selection UI
pub fn draw_ship_selection(
    mut contexts: EguiContexts,
    mut state: ResMut<ShipSelectionState>,
    mut selected_ship: ResMut<SelectedShip>,
    mut next_state: ResMut<NextState<AppState>>,
    mut logged: Local<bool>,
) {
    if !*logged {
        info!("Drawing ship selection UI, {} ships available", state.saved_ships.len());
        *logged = true;
    }
    let ctx = contexts.ctx_mut();

    // Use a Window instead of CentralPanel for better visibility
    egui::Window::new("Ship Selection")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .min_width(500.0)
        .show(ctx, |ui| {
            let screen_rect = ctx.screen_rect();

            ui.vertical_centered(|ui| {
                ui.add_space(30.0);

                // Title
                ui.label(
                    egui::RichText::new("SELECT YOUR SHIP")
                        .size(42.0)
                        .color(egui::Color32::from_rgb(200, 220, 255))
                        .strong(),
                );

                ui.add_space(20.0);

                // Tab buttons for switching between saved and VOX
                ui.horizontal(|ui| {
                    let saved_btn = egui::Button::new(
                        egui::RichText::new("Saved Ships")
                            .size(16.0)
                            .color(if state.showing_saved {
                                egui::Color32::WHITE
                            } else {
                                egui::Color32::GRAY
                            }),
                    )
                    .fill(if state.showing_saved {
                        egui::Color32::from_rgb(50, 60, 90)
                    } else {
                        egui::Color32::from_rgb(30, 35, 50)
                    })
                    .min_size(egui::vec2(150.0, 35.0));

                    let vox_btn = egui::Button::new(
                        egui::RichText::new("VOX Templates")
                            .size(16.0)
                            .color(if !state.showing_saved {
                                egui::Color32::WHITE
                            } else {
                                egui::Color32::GRAY
                            }),
                    )
                    .fill(if !state.showing_saved {
                        egui::Color32::from_rgb(50, 60, 90)
                    } else {
                        egui::Color32::from_rgb(30, 35, 50)
                    })
                    .min_size(egui::vec2(150.0, 35.0));

                    if ui.add(saved_btn).clicked() {
                        state.showing_saved = true;
                        state.selected_index = -1;
                    }
                    if ui.add(vox_btn).clicked() {
                        state.showing_saved = false;
                        state.selected_index = -1;
                    }
                });

                ui.add_space(20.0);

                // Ship list area
                let list_height = screen_rect.height() * 0.5;
                egui::ScrollArea::vertical()
                    .max_height(list_height)
                    .show(ui, |ui| {
                        ui.set_min_width(400.0);

                        if state.showing_saved {
                            // Debug: show count
                            ui.label(
                                egui::RichText::new(format!("Saved ships: {}", state.saved_ships.len()))
                                    .size(14.0)
                                    .color(egui::Color32::YELLOW),
                            );

                            if state.saved_ships.is_empty() {
                                ui.label(
                                    egui::RichText::new("No saved ships found.")
                                        .size(16.0)
                                        .color(egui::Color32::GRAY),
                                );
                                ui.label(
                                    egui::RichText::new("Build a ship in Ship Builder first!")
                                        .size(14.0)
                                        .color(egui::Color32::from_rgb(100, 100, 120)),
                                );
                            } else {
                                // Copy data to avoid borrow issues
                                let ships: Vec<_> = state.saved_ships.iter()
                                    .map(|s| (s.name.clone(), s.block_count))
                                    .collect();
                                let selected = state.selected_index;
                                let mut new_selection = selected;

                                for (i, (name, block_count)) in ships.iter().enumerate() {
                                    let is_selected = selected == i as i32;
                                    let btn = egui::Button::new(
                                        egui::RichText::new(format!(
                                            "{} ({} blocks)",
                                            name, block_count
                                        ))
                                        .size(16.0)
                                        .color(egui::Color32::WHITE),
                                    )
                                    .fill(if is_selected {
                                        egui::Color32::from_rgb(70, 90, 130)
                                    } else {
                                        egui::Color32::from_rgb(40, 45, 60)
                                    })
                                    .min_size(egui::vec2(380.0, 40.0));

                                    if ui.add(btn).clicked() {
                                        new_selection = i as i32;
                                    }
                                }
                                state.selected_index = new_selection;
                            }
                        } else {
                            if state.vox_templates.is_empty() {
                                ui.label(
                                    egui::RichText::new("No VOX templates found.")
                                        .size(16.0)
                                        .color(egui::Color32::GRAY),
                                );
                                ui.label(
                                    egui::RichText::new("Place .vox files in assets/vox/")
                                        .size(14.0)
                                        .color(egui::Color32::from_rgb(100, 100, 120)),
                                );
                            } else {
                                // Copy data to avoid borrow issues
                                let templates: Vec<_> = state.vox_templates.iter()
                                    .map(|v| v.name.clone())
                                    .collect();
                                let selected = state.selected_index;
                                let mut new_selection = selected;

                                for (i, name) in templates.iter().enumerate() {
                                    let is_selected = selected == i as i32;
                                    let btn = egui::Button::new(
                                        egui::RichText::new(name)
                                            .size(16.0)
                                            .color(egui::Color32::WHITE),
                                    )
                                    .fill(if is_selected {
                                        egui::Color32::from_rgb(70, 90, 130)
                                    } else {
                                        egui::Color32::from_rgb(40, 45, 60)
                                    })
                                    .min_size(egui::vec2(380.0, 40.0));

                                    if ui.add(btn).clicked() {
                                        new_selection = i as i32;
                                    }
                                }
                                state.selected_index = new_selection;
                            }
                        }
                    });

                ui.add_space(30.0);

                // Action buttons
                ui.horizontal(|ui| {
                    // Back button
                    let back_btn = egui::Button::new(
                        egui::RichText::new("Back")
                            .size(18.0)
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(60, 50, 50))
                    .min_size(egui::vec2(120.0, 45.0));

                    if ui.add(back_btn).clicked() {
                        next_state.set(AppState::MainMenu);
                    }

                    ui.add_space(20.0);

                    // Launch button (only enabled if ship selected)
                    let has_selection = state.selected_index >= 0;
                    let launch_btn = egui::Button::new(
                        egui::RichText::new("Launch")
                            .size(18.0)
                            .color(if has_selection {
                                egui::Color32::WHITE
                            } else {
                                egui::Color32::GRAY
                            }),
                    )
                    .fill(if has_selection {
                        egui::Color32::from_rgb(50, 80, 60)
                    } else {
                        egui::Color32::from_rgb(35, 40, 45)
                    })
                    .min_size(egui::vec2(150.0, 45.0));

                    if ui.add(launch_btn).clicked() && has_selection {
                        // Load selected ship
                        if state.showing_saved {
                            if let Some(ship) = state.saved_ships.get(state.selected_index as usize)
                            {
                                if let Ok(schematic) = ShipSchematic::load(&ship.path) {
                                    selected_ship.schematic = Some(schematic);
                                    selected_ship.vox_path = None;
                                    next_state.set(AppState::Gameplay);
                                }
                            }
                        } else {
                            if let Some(vox) =
                                state.vox_templates.get(state.selected_index as usize)
                            {
                                selected_ship.schematic = None;
                                selected_ship.vox_path = Some(vox.path.clone());
                                next_state.set(AppState::Gameplay);
                            }
                        }
                    }
                });
            });
        });
}

/// Handle ESC to go back
pub fn ship_selection_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::MainMenu);
    }
}
