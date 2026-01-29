//! Main menu UI for Stellar Drift
//!
//! Displays the title screen with buttons for:
//! - Start Drift (Ship Selection)
//! - Ship Builder
//! - Settings
//! - Quit Game

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, PrimaryWindow};
use bevy_egui::{egui, EguiContexts};

use crate::AppState;

/// Marker for the menu camera
#[derive(Component)]
pub struct MenuCamera;

/// Setup system for main menu - ensures cursor is visible and spawns camera
pub fn setup_main_menu(
    mut commands: Commands,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    info!("Setting up main menu");
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor_options.grab_mode = CursorGrabMode::None;
        window.cursor_options.visible = true;
    }

    // Spawn a camera for rendering the UI
    commands.spawn((
        Camera2d,
        MenuCamera,
    ));
}

/// Cleanup when leaving main menu
/// Note: We keep the MenuCamera alive for other menu states to use
pub fn cleanup_main_menu() {
    info!("Cleaning up main menu");
}

/// Draw the main menu UI
pub fn draw_main_menu(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: EventWriter<AppExit>,
) {
    let ctx = contexts.ctx_mut();

    // Use CentralPanel with a dark fill for the background
    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(egui::Color32::from_rgb(10, 12, 20)))
        .show(ctx, |ui| {
            let screen_rect = ctx.screen_rect();

            // Draw stars on the background
            let painter = ui.painter();
            let mut rng_seed = 12345u32;
            for _ in 0..100 {
                rng_seed = rng_seed.wrapping_mul(1103515245).wrapping_add(12345);
                let x = (rng_seed % screen_rect.width() as u32) as f32;
                rng_seed = rng_seed.wrapping_mul(1103515245).wrapping_add(12345);
                let y = (rng_seed % screen_rect.height() as u32) as f32;
                rng_seed = rng_seed.wrapping_mul(1103515245).wrapping_add(12345);
                let brightness = 40 + (rng_seed % 60) as u8;
                painter.circle_filled(
                    egui::pos2(x, y),
                    1.0,
                    egui::Color32::from_rgb(brightness, brightness, brightness + 20),
                );
            }

            ui.vertical_centered(|ui| {
                // Top spacing
                ui.add_space(screen_rect.height() * 0.15);

                // Title
                ui.label(
                    egui::RichText::new("STELLAR DRIFT")
                        .size(72.0)
                        .color(egui::Color32::from_rgb(200, 220, 255))
                        .strong(),
                );

                // Subtitle
                ui.label(
                    egui::RichText::new("Build. Survive. Explore.")
                        .size(18.0)
                        .color(egui::Color32::from_rgb(120, 140, 180))
                        .italics(),
                );

                ui.add_space(60.0);

                // Menu buttons
                let button_width = 280.0;
                let button_height = 50.0;

                let button_style = |text: &str| {
                    egui::Button::new(
                        egui::RichText::new(text)
                            .size(20.0)
                            .color(egui::Color32::WHITE),
                    )
                    .min_size(egui::vec2(button_width, button_height))
                    .fill(egui::Color32::from_rgb(40, 50, 80))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 100, 140)))
                    .rounding(8.0)
                };

                // Start Drift button
                if ui.add(button_style("Start Drift")).clicked() {
                    next_state.set(AppState::ShipSelection);
                }

                ui.add_space(15.0);

                // Ship Builder button
                if ui.add(button_style("Ship Builder")).clicked() {
                    next_state.set(AppState::ShipBuilder);
                }

                ui.add_space(15.0);

                // Settings button
                if ui.add(button_style("Settings")).clicked() {
                    next_state.set(AppState::Settings);
                }

                ui.add_space(15.0);

                // Quit button
                if ui.add(button_style("Quit Game")).clicked() {
                    exit.send(AppExit::Success);
                }

                // Version info at bottom
                ui.add_space(screen_rect.height() * 0.2);
                ui.label(
                    egui::RichText::new("v0.1.0 - Early Development")
                        .size(12.0)
                        .color(egui::Color32::from_rgb(80, 80, 100)),
                );
            });
        });
}
