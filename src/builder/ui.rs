// Builder UI systems
use super::components::Component;
use super::kinetics::RotationAxis;
use super::{BuildMode, ItemBuildMode};
use crate::blocks::{BlockRegistry, ShipBuildMode, Ship};
use crate::world::VoxelWorld;
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

/// System to render ship build mode UI
pub fn build_mode_ui_system(
    mut contexts: EguiContexts,
    build_mode: Option<Res<BuildMode>>,
    ship_build_mode: Option<Res<ShipBuildMode>>,
    item_build_mode: Option<Res<ItemBuildMode>>,
    world: Res<VoxelWorld>,
    block_registry: Res<BlockRegistry>,
    ships: Query<&Ship>,
) {
    // Don't show ship builder hints if in item builder
    if item_build_mode.is_some() {
        return;
    }

    let Some(build_mode) = build_mode else {
        // Show hints when not in any build mode
        egui::Window::new("Controls")
            .anchor(egui::Align2::LEFT_BOTTOM, [10.0, -10.0])
            .resizable(false)
            .collapsible(false)
            .title_bar(false)
            .show(contexts.ctx_mut(), |ui| {
                ui.label("Press B for Ship Builder");
                ui.label("Press I for Item Builder");
                ui.label("Right-click to look around");
                ui.label("WASD + Space/Shift to fly");
            });
        return;
    };

    // Get block name and cursor position from the appropriate mode
    let (block_name, cursor_pos) = if let Some(ref sbm) = ship_build_mode {
        let name = block_registry
            .get(&sbm.selected_block)
            .map(|d| d.name.as_str())
            .unwrap_or(&sbm.selected_block);
        (name.to_string(), sbm.cursor_pos)
    } else {
        (build_mode.selected_block_type().name().to_string(), build_mode.cursor_pos)
    };

    // Ship build mode UI
    egui::Window::new("Ship Builder")
        .anchor(egui::Align2::LEFT_TOP, [10.0, 10.0])
        .resizable(false)
        .collapsible(false)
        .show(contexts.ctx_mut(), |ui| {
            ui.heading("Ship Builder");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Block:");
                ui.strong(&block_name);
            });

            ui.horizontal(|ui| {
                ui.label("Position:");
                ui.monospace(format!(
                    "({}, {}, {})",
                    cursor_pos.x, cursor_pos.y, cursor_pos.z
                ));
            });

            // Show additional info when in new ship build mode
            if let Some(ref sbm) = ship_build_mode {
                if let Ok(ship) = ships.get(sbm.ship_entity) {
                    ui.horizontal(|ui| {
                        ui.label("Blocks:");
                        ui.strong(format!("{}", ship.blocks.len()));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Finalized:");
                        if ship.finalized {
                            ui.colored_label(egui::Color32::GREEN, "Yes");
                        } else {
                            ui.colored_label(egui::Color32::YELLOW, "No");
                        }
                    });
                }
            }

            ui.separator();
            ui.label("Controls:");
            ui.monospace("WASD  - Move XZ");
            ui.monospace("Q/E   - Move Y");
            ui.monospace("Space - Place");
            ui.monospace("Bksp  - Delete");
            ui.monospace("Tab   - Cycle block");
            ui.monospace("P     - Pressurize");
            ui.monospace("V     - Pressure overlay");
            ui.monospace("B/Esc - Exit");
        });

    // Ship stats
    egui::Window::new("Ship Status")
        .anchor(egui::Align2::RIGHT_TOP, [-10.0, 10.0])
        .resizable(false)
        .collapsible(false)
        .show(contexts.ctx_mut(), |ui| {
            if let Some(ref sbm) = ship_build_mode {
                // Show stats from Ship struct
                if let Ok(ship) = ships.get(sbm.ship_entity) {
                    ui.horizontal(|ui| {
                        ui.label("Name:");
                        ui.strong(&ship.name);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Blocks:");
                        ui.strong(format!("{}", ship.blocks.len()));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Interior:");
                        ui.strong(format!("{} cells", ship.interior_cells.len()));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Seal blocks:");
                        ui.strong(format!("{}", ship.seal_blocks.len()));
                    });

                    // Pressure status
                    let avg_pressure = if !ship.gas.is_empty() {
                        ship.gas.values().map(|g| g.pressure()).sum::<f32>() / ship.gas.len() as f32
                    } else {
                        0.0
                    };
                    ui.horizontal(|ui| {
                        ui.label("Avg Pressure:");
                        let color = if avg_pressure > 90.0 {
                            egui::Color32::GREEN
                        } else if avg_pressure > 50.0 {
                            egui::Color32::YELLOW
                        } else {
                            egui::Color32::RED
                        };
                        ui.colored_label(color, format!("{:.1} kPa", avg_pressure));
                    });
                }
            } else {
                // Show old VoxelWorld stats
                let stats = super::ship_builder::calculate_ship_stats(
                    &world,
                    build_mode.build_center,
                    build_mode.build_size,
                );

                ui.horizontal(|ui| {
                    ui.label("Voxels:");
                    ui.strong(format!("{}", stats.voxel_count));
                });
                ui.horizontal(|ui| {
                    ui.label("Mass:");
                    ui.strong(format!("{:.1} kg", stats.mass));
                });
                ui.horizontal(|ui| {
                    ui.label("Connected:");
                    if stats.all_connected {
                        ui.colored_label(egui::Color32::GREEN, "Yes");
                    } else {
                        ui.colored_label(egui::Color32::RED, "No");
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Sealed:");
                    if stats.is_sealed {
                        ui.colored_label(egui::Color32::GREEN, "Yes");
                    } else {
                        ui.colored_label(egui::Color32::YELLOW, "?");
                    }
                });
            }
        });

    // Block palette - show from BlockRegistry when in new ship build mode
    egui::Window::new("Materials")
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -10.0])
        .resizable(false)
        .collapsible(false)
        .title_bar(false)
        .show(contexts.ctx_mut(), |ui| {
            ui.horizontal(|ui| {
                if let Some(ref sbm) = ship_build_mode {
                    // Show blocks from registry
                    for (i, block_id) in block_registry.build_order.iter().enumerate() {
                        let selected = i == sbm.selected_index;
                        let def = block_registry.get(block_id);
                        let (color, name) = def
                            .map(|d| (block_color(&d.id), d.name.as_str()))
                            .unwrap_or((Color::srgb(0.5, 0.5, 0.5), block_id.as_str()));
                        let egui_color = color_to_egui(color);

                        let (rect, response) =
                            ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::hover());

                        ui.painter().rect_filled(rect, 4.0, egui_color);

                        if selected {
                            ui.painter()
                                .rect_stroke(rect, 4.0, egui::Stroke::new(2.0, egui::Color32::WHITE));
                        }

                        response.on_hover_text(name);
                    }
                } else {
                    // Show old block types
                    for (i, block_type) in crate::world::BlockType::all_placeable().iter().enumerate() {
                        let selected = i == build_mode.selected_block_index;
                        let color = block_type.color();
                        let egui_color = color_to_egui(color);

                        let (rect, response) =
                            ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::hover());

                        ui.painter().rect_filled(rect, 4.0, egui_color);

                        if selected {
                            ui.painter()
                                .rect_stroke(rect, 4.0, egui::Stroke::new(2.0, egui::Color32::WHITE));
                        }

                        response.on_hover_text(block_type.name());
                    }
                }
            });
        });
}

/// Get color for a block ID
fn block_color(id: &str) -> Color {
    match id {
        "hull" => Color::srgb(0.4, 0.4, 0.45),
        "hull_reinforced" => Color::srgb(0.5, 0.5, 0.55),
        "interior" => Color::srgb(0.6, 0.55, 0.5),
        "floor" => Color::srgb(0.35, 0.35, 0.4),
        "glass" => Color::srgba(0.7, 0.8, 0.9, 0.3),
        "light" => Color::srgb(1.0, 0.95, 0.8),
        _ => Color::srgb(0.5, 0.5, 0.5),
    }
}

/// System to render item build mode UI
pub fn item_build_mode_ui_system(
    mut contexts: EguiContexts,
    item_build_mode: Option<Res<ItemBuildMode>>,
) {
    let Some(mode) = item_build_mode else {
        return;
    };

    // Main controls panel
    egui::Window::new("Item Builder")
        .anchor(egui::Align2::LEFT_TOP, [10.0, 10.0])
        .resizable(false)
        .collapsible(false)
        .show(contexts.ctx_mut(), |ui| {
            ui.heading("Create-Style Builder");
            ui.separator();

            // Selected component
            let component = mode.selected_component();
            ui.horizontal(|ui| {
                ui.label("Component:");
                ui.strong(component.name());
            });
            ui.label(component.description());

            ui.horizontal(|ui| {
                ui.label("Category:");
                ui.label(component.category());
            });

            // Axis (for kinetic components)
            if component.is_kinetic() {
                ui.horizontal(|ui| {
                    ui.label("Axis:");
                    ui.strong(axis_name(mode.current_axis));
                });
            }

            // Stats for power/machines
            if component.is_power_source() {
                ui.horizontal(|ui| {
                    ui.label("Provides:");
                    ui.colored_label(
                        egui::Color32::GREEN,
                        format!("{:.0} SU @ {:.0} RPM", component.su_provided(), component.base_rpm()),
                    );
                });
            }
            if component.is_machine() {
                ui.horizontal(|ui| {
                    ui.label("Consumes:");
                    ui.colored_label(
                        egui::Color32::YELLOW,
                        format!("{:.0} SU", component.su_consumed()),
                    );
                });
            }

            // Cursor position
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Position:");
                ui.monospace(format!(
                    "({}, {}, {})",
                    mode.cursor_pos.x, mode.cursor_pos.y, mode.cursor_pos.z
                ));
            });

            // Controls
            ui.separator();
            ui.label("Controls:");
            ui.monospace("WASD   - Move XZ");
            ui.monospace("Q/E    - Move Y");
            ui.monospace("Space  - Place");
            ui.monospace("Bksp   - Delete");
            ui.monospace("Tab    - Next component");
            ui.monospace("R      - Rotate");
            ui.monospace("X      - Cycle axis");
            ui.monospace("V      - Toggle viz");
            ui.monospace("Ctrl+C - Clear all");
            ui.monospace("I/Esc  - Exit");
        });

    // Crafting result panel
    egui::Window::new("Crafted Item")
        .anchor(egui::Align2::RIGHT_TOP, [-10.0, 10.0])
        .resizable(false)
        .collapsible(false)
        .show(contexts.ctx_mut(), |ui| {
            let item = mode.crafted_item();

            // Item type with status
            ui.horizontal(|ui| {
                if item.is_valid {
                    ui.colored_label(egui::Color32::GREEN, "✓");
                } else {
                    ui.colored_label(egui::Color32::RED, "✗");
                }
                ui.strong(item.name.as_str());
            });

            ui.label(item.item_type.description());
            ui.separator();

            // Power stats
            if item.su_capacity > 0.0 || item.su_consumption > 0.0 {
                ui.horizontal(|ui| {
                    ui.label("Power:");
                    let utilization = if item.su_capacity > 0.0 {
                        (item.su_consumption / item.su_capacity * 100.0) as i32
                    } else {
                        100
                    };

                    let color = if utilization > 100 {
                        egui::Color32::RED
                    } else if utilization > 80 {
                        egui::Color32::YELLOW
                    } else {
                        egui::Color32::GREEN
                    };

                    ui.colored_label(
                        color,
                        format!("{:.0}/{:.0} SU ({}%)", item.su_consumption, item.su_capacity, utilization),
                    );
                });

                // Power bar
                let progress = if item.su_capacity > 0.0 {
                    (item.su_consumption / item.su_capacity).min(1.0)
                } else {
                    1.0
                };
                ui.add(egui::ProgressBar::new(progress).show_percentage());
            }

            if item.rpm > 0.0 {
                ui.horizontal(|ui| {
                    ui.label("Speed:");
                    ui.label(format!("{:.0} RPM", item.rpm));
                });
            }

            // Connection ports
            if item.has_pipe_port || item.has_wire_port || item.needs_external_power {
                ui.separator();
                ui.label("Connections:");
                if item.has_pipe_port {
                    ui.label("  • Pipe port");
                }
                if item.has_wire_port {
                    ui.label("  • Wire port");
                }
                if item.needs_external_power {
                    ui.label("  • External rotation input");
                }
            }

            // Issues
            if !item.issues.is_empty() {
                ui.separator();
                ui.colored_label(egui::Color32::YELLOW, "Issues:");
                for issue in &item.issues {
                    ui.label(format!("  • {}", issue));
                }
            }

            // Craft button (placeholder)
            ui.separator();
            ui.add_enabled_ui(item.is_valid, |ui| {
                if ui.button("Craft Item").clicked() {
                    // TODO: Add to inventory
                }
            });
        });

    // Component palette
    egui::Window::new("Components")
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -10.0])
        .resizable(false)
        .collapsible(false)
        .title_bar(false)
        .show(contexts.ctx_mut(), |ui| {
            let categories = ["Kinetic", "Power", "Machines", "Structure", "Control"];

            for category in categories {
                ui.horizontal(|ui| {
                    ui.label(format!("{}:", category));

                    for (i, component) in Component::all().iter().enumerate() {
                        if component.category() != category {
                            continue;
                        }

                        let selected = i == mode.selected_index;
                        let color = component.color();
                        let egui_color = color_to_egui(color);

                        let (rect, response) =
                            ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());

                        ui.painter().rect_filled(rect, 3.0, egui_color);

                        if selected {
                            ui.painter()
                                .rect_stroke(rect, 3.0, egui::Stroke::new(2.0, egui::Color32::WHITE));
                        }

                        response.on_hover_text(format!("{}\n{}", component.name(), component.description()));
                    }
                });
            }
        });
}

fn color_to_egui(color: Color) -> egui::Color32 {
    let linear = color.to_linear();
    egui::Color32::from_rgb(
        (linear.red * 255.0) as u8,
        (linear.green * 255.0) as u8,
        (linear.blue * 255.0) as u8,
    )
}

fn axis_name(axis: RotationAxis) -> &'static str {
    match axis {
        RotationAxis::X => "X (East-West)",
        RotationAxis::Y => "Y (Up-Down)",
        RotationAxis::Z => "Z (North-South)",
    }
}
