// Atmosphere HUD - displays O2, pressure, etc.
// Now reads from Ship.gas (per-ship gas simulation) instead of global GasWorld

use crate::blocks::Ship;
use crate::player::Player;
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

/// Atmosphere status at player's position
pub struct AtmosphereStatus {
    pub pressure: f32,
    pub o2_percent: f32,
    pub co2_percent: f32,
    pub temperature: f32,
    pub breathable: bool,
}

impl Default for AtmosphereStatus {
    fn default() -> Self {
        Self {
            pressure: 0.0,
            o2_percent: 0.0,
            co2_percent: 0.0,
            temperature: 2.7, // Space background temp
            breathable: false,
        }
    }
}

/// Get atmosphere status from ship's gas at player position
fn get_ship_atmosphere(ships: &Query<&Ship>, player_pos: Vec3) -> AtmosphereStatus {
    for ship in ships.iter() {
        // Convert player world position to ship-local voxel position
        let local_pos = ship.world_to_local(player_pos);

        // Check if player is within ship bounds
        if local_pos.x >= ship.bounds.0.x && local_pos.x <= ship.bounds.1.x
            && local_pos.y >= ship.bounds.0.y && local_pos.y <= ship.bounds.1.y
            && local_pos.z >= ship.bounds.0.z && local_pos.z <= ship.bounds.1.z
        {
            // Get gas state at this position
            if let Some(gas) = ship.gas.get(&local_pos) {
                let total_moles = gas.oxygen + gas.nitrogen;
                let o2_percent = if total_moles > 0.0 {
                    (gas.oxygen / total_moles) * 100.0
                } else {
                    0.0
                };

                let pressure = gas.pressure();
                let breathable = pressure > 80.0 && pressure < 120.0
                    && o2_percent > 16.0 && o2_percent < 25.0;

                return AtmosphereStatus {
                    pressure,
                    o2_percent,
                    co2_percent: 0.0, // GasState doesn't track CO2 yet
                    temperature: gas.temperature,
                    breathable,
                };
            }

            // Player in ship bounds but no gas cell = vacuum pocket
            return AtmosphereStatus::default();
        }
    }

    // Player not in any ship = space vacuum
    AtmosphereStatus::default()
}

/// System to display atmosphere status HUD
pub fn atmosphere_hud_system(
    mut contexts: EguiContexts,
    ships: Query<&Ship>,
    player_query: Query<&Transform, With<Player>>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };

    let status = get_ship_atmosphere(&ships, player_transform.translation);

    egui::Window::new("Atmosphere")
        .anchor(egui::Align2::RIGHT_BOTTOM, [-10.0, -10.0])
        .resizable(false)
        .collapsible(false)
        .title_bar(false)
        .frame(egui::Frame::none()
            .fill(egui::Color32::from_rgba_unmultiplied(20, 20, 30, 220))
            .inner_margin(10.0)
            .rounding(4.0))
        .show(contexts.ctx_mut(), |ui| {
            ui.set_min_width(150.0);

            // Status indicator
            let (status_text, status_color) = if status.breathable {
                ("NOMINAL", egui::Color32::from_rgb(80, 255, 80))
            } else if status.pressure > 0.0 {
                ("WARNING", egui::Color32::from_rgb(255, 200, 80))
            } else {
                ("VACUUM", egui::Color32::from_rgb(255, 80, 80))
            };

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("●").color(status_color).size(14.0));
                ui.label(egui::RichText::new(status_text).color(status_color).size(14.0).strong());
            });

            ui.separator();

            // Pressure
            let pressure_color = if status.pressure > 80.0 && status.pressure < 120.0 {
                egui::Color32::from_rgb(80, 255, 80)
            } else if status.pressure > 50.0 {
                egui::Color32::from_rgb(255, 200, 80)
            } else {
                egui::Color32::from_rgb(255, 80, 80)
            };

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Pressure").color(egui::Color32::GRAY).size(11.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{:.1} kPa", status.pressure))
                        .color(pressure_color).size(12.0));
                });
            });

            // Oxygen
            let o2_color = if status.o2_percent > 19.0 && status.o2_percent < 25.0 {
                egui::Color32::from_rgb(80, 200, 255)
            } else if status.o2_percent > 16.0 {
                egui::Color32::from_rgb(255, 200, 80)
            } else {
                egui::Color32::from_rgb(255, 80, 80)
            };

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Oxygen").color(egui::Color32::GRAY).size(11.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{:.1}%", status.o2_percent))
                        .color(o2_color).size(12.0));
                });
            });

            // CO2 (placeholder - not tracked in GasState yet)
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("CO₂").color(egui::Color32::GRAY).size(11.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{:.2}%", status.co2_percent))
                        .color(egui::Color32::from_rgb(80, 255, 80)).size(12.0));
                });
            });

            // Temperature
            let temp_c = status.temperature - 273.15;
            let temp_color = if temp_c > 15.0 && temp_c < 30.0 {
                egui::Color32::from_rgb(200, 200, 200)
            } else if temp_c > 0.0 && temp_c < 40.0 {
                egui::Color32::from_rgb(255, 200, 80)
            } else {
                egui::Color32::from_rgb(255, 80, 80)
            };

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Temp").color(egui::Color32::GRAY).size(11.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{:.0}°C", temp_c))
                        .color(temp_color).size(12.0));
                });
            });
        });
}
