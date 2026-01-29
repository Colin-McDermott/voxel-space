use bevy::prelude::*;
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin, EntityCountDiagnosticsPlugin};
use bevy::window::{CursorGrabMode, PrimaryWindow};
use bevy_egui::{egui, EguiContexts};

use crate::AppState;

pub mod atmosphere;
pub mod fabricator;
pub mod main_menu;
pub mod ship_selection;

pub use fabricator::FabricatorOpen;
pub use ship_selection::SelectedShip;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        // Note: EguiPlugin is added by BuilderPlugin
        app.add_plugins(FrameTimeDiagnosticsPlugin::default())
            .add_plugins(EntityCountDiagnosticsPlugin)
            .init_resource::<GameState>()
            // Main Menu state
            .add_systems(OnEnter(AppState::MainMenu), main_menu::setup_main_menu)
            .add_systems(OnExit(AppState::MainMenu), main_menu::cleanup_main_menu)
            .add_systems(
                Update,
                main_menu::draw_main_menu.run_if(in_state(AppState::MainMenu)),
            )
            // Ship Selection state
            .add_systems(OnEnter(AppState::ShipSelection), ship_selection::setup_ship_selection)
            .add_systems(OnExit(AppState::ShipSelection), ship_selection::cleanup_ship_selection)
            .add_systems(
                Update,
                (
                    ship_selection::scan_ships,
                    (
                        ship_selection::draw_ship_selection,
                        ship_selection::ship_selection_input,
                    ).after(ship_selection::scan_ships),
                )
                    .run_if(in_state(AppState::ShipSelection)),
            )
            // Settings state (placeholder)
            .add_systems(OnEnter(AppState::Settings), setup_settings)
            .add_systems(OnExit(AppState::Settings), cleanup_settings)
            .add_systems(
                Update,
                draw_settings.run_if(in_state(AppState::Settings)),
            )
            // Gameplay state
            .add_systems(OnEnter(AppState::Gameplay), setup_gameplay_ui)
            .add_systems(OnExit(AppState::Gameplay), cleanup_gameplay_ui)
            .add_systems(
                Update,
                (
                    handle_window_focus,
                    toggle_pause_menu,
                    draw_crosshair,
                    draw_fps_counter,
                    draw_pause_menu,
                    fabricator::fabricator_ui_system,
                    atmosphere::atmosphere_hud_system,
                    log_fps,
                )
                    .run_if(in_state(AppState::Gameplay)),
            );
    }
}

/// Marker for settings camera
#[derive(Component)]
struct SettingsCamera;

/// Setup settings screen
fn setup_settings(
    mut commands: Commands,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor_options.grab_mode = CursorGrabMode::None;
        window.cursor_options.visible = true;
    }

    // Spawn camera for UI
    commands.spawn((Camera2d, SettingsCamera));
}

/// Cleanup settings screen
fn cleanup_settings(
    mut commands: Commands,
    camera_query: Query<Entity, With<SettingsCamera>>,
) {
    for entity in camera_query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

/// Draw settings screen (placeholder)
fn draw_settings(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<GameState>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::MainMenu);
    }

    let ctx = contexts.ctx_mut();

    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(egui::Color32::from_rgb(15, 18, 28)))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(50.0);

                ui.label(
                    egui::RichText::new("SETTINGS")
                        .size(42.0)
                        .color(egui::Color32::from_rgb(200, 220, 255))
                        .strong(),
                );

                ui.add_space(30.0);

                ui.checkbox(&mut game_state.show_fps, "Show FPS Counter");

                ui.add_space(30.0);

                if ui.button("Back").clicked() {
                    next_state.set(AppState::MainMenu);
                }
            });
        });
}

/// Setup gameplay UI (cursor lock, etc.)
fn setup_gameplay_ui(mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor_options.grab_mode = CursorGrabMode::Confined;
        window.cursor_options.visible = false;
    }
}

/// Cleanup gameplay UI
fn cleanup_gameplay_ui() {
    // Nothing specific to clean up currently
}

/// Game state for pause menu
#[derive(Resource, Default)]
pub struct GameState {
    pub paused: bool,
    pub show_fps: bool,
}

impl GameState {
    fn new() -> Self {
        Self {
            paused: false,
            show_fps: true,
        }
    }
}

/// System to handle window focus changes - release cursor when window loses focus
fn handle_window_focus(
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut focus_events: EventReader<bevy::window::WindowFocused>,
    game_state: Res<GameState>,
) {
    for event in focus_events.read() {
        if let Ok(mut window) = windows.get_single_mut() {
            if event.focused {
                // Window gained focus - re-grab cursor if not paused
                if !game_state.paused {
                    window.cursor_options.grab_mode = CursorGrabMode::Confined;
                    window.cursor_options.visible = false;
                }
            } else {
                // Window lost focus - release cursor
                window.cursor_options.grab_mode = CursorGrabMode::None;
                window.cursor_options.visible = true;
            }
        }
    }
}

fn toggle_pause_menu(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<GameState>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    build_mode: Option<Res<crate::builder::BuildMode>>,
    fabricator_open: Option<Res<FabricatorOpen>>,
) {
    // Don't handle ESC if in build mode or fabricator (they handle their own ESC)
    if build_mode.is_some() || fabricator_open.is_some() {
        return;
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        game_state.paused = !game_state.paused;

        if let Ok(mut window) = windows.get_single_mut() {
            if game_state.paused {
                window.cursor_options.grab_mode = CursorGrabMode::None;
                window.cursor_options.visible = true;
            } else {
                window.cursor_options.grab_mode = CursorGrabMode::Confined;
                window.cursor_options.visible = false;
            }
        }
    }
}

fn draw_crosshair(
    mut contexts: EguiContexts,
    game_state: Res<GameState>,
) {
    if game_state.paused {
        return;
    }

    let ctx = contexts.ctx_mut();

    // Draw crosshair in center of screen
    egui::Area::new(egui::Id::new("crosshair"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .show(ctx, |ui| {
            let screen_rect = ctx.screen_rect();
            let center = screen_rect.center();

            let painter = ui.painter();

            // Crosshair settings
            let size = 12.0;
            let thickness = 2.0;
            let gap = 4.0;
            let color = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 200);

            // Horizontal lines
            painter.line_segment(
                [egui::pos2(center.x - size, center.y), egui::pos2(center.x - gap, center.y)],
                egui::Stroke::new(thickness, color),
            );
            painter.line_segment(
                [egui::pos2(center.x + gap, center.y), egui::pos2(center.x + size, center.y)],
                egui::Stroke::new(thickness, color),
            );

            // Vertical lines
            painter.line_segment(
                [egui::pos2(center.x, center.y - size), egui::pos2(center.x, center.y - gap)],
                egui::Stroke::new(thickness, color),
            );
            painter.line_segment(
                [egui::pos2(center.x, center.y + gap), egui::pos2(center.x, center.y + size)],
                egui::Stroke::new(thickness, color),
            );

            // Center dot
            painter.circle_filled(center, 2.0, color);
        });
}

/// Log FPS to console periodically (for debugging)
fn log_fps(
    diagnostics: Res<DiagnosticsStore>,
    time: Res<Time>,
    mut timer: Local<f32>,
) {
    *timer += time.delta_secs();
    if *timer >= 3.0 {
        *timer = 0.0;
        if let Some(fps) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS).and_then(|d| d.smoothed()) {
            let entities = diagnostics.get(&EntityCountDiagnosticsPlugin::ENTITY_COUNT).and_then(|d| d.value()).unwrap_or(0.0);
            info!("FPS: {:.1}, Entities: {:.0}", fps, entities);
        }
    }
}

fn draw_fps_counter(
    mut contexts: EguiContexts,
    diagnostics: Res<DiagnosticsStore>,
    game_state: Res<GameState>,
) {
    if !game_state.show_fps {
        return;
    }

    let ctx = contexts.ctx_mut();

    // Get values first
    let fps_value = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed());
    let frame_time = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FRAME_TIME)
        .and_then(|d| d.smoothed());
    let entity_count = diagnostics
        .get(&EntityCountDiagnosticsPlugin::ENTITY_COUNT)
        .and_then(|d| d.value());

    egui::Window::new("Stats")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .fixed_pos(egui::pos2(10.0, 10.0))
        .frame(egui::Frame::none()
            .fill(egui::Color32::from_rgba_unmultiplied(20, 20, 30, 220))
            .inner_margin(10.0)
            .rounding(4.0))
        .show(ctx, |ui| {
            ui.set_min_width(120.0);

            // FPS
            if let Some(fps) = fps_value {
                let color = if fps >= 60.0 {
                    egui::Color32::from_rgb(80, 255, 80)
                } else if fps >= 30.0 {
                    egui::Color32::from_rgb(255, 255, 80)
                } else {
                    egui::Color32::from_rgb(255, 80, 80)
                };
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("FPS").color(egui::Color32::GRAY).size(12.0));
                    ui.label(egui::RichText::new(format!("{:.0}", fps)).color(color).size(16.0).strong());
                });
            }

            // Frame time
            if let Some(ms) = frame_time {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Frame").color(egui::Color32::GRAY).size(12.0));
                    ui.label(egui::RichText::new(format!("{:.1}ms", ms * 1000.0))
                        .color(egui::Color32::from_rgb(200, 200, 200)).size(12.0));
                });
            }

            // Entities
            if let Some(count) = entity_count {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Entities").color(egui::Color32::GRAY).size(12.0));
                    ui.label(egui::RichText::new(format!("{:.0}", count))
                        .color(egui::Color32::from_rgb(180, 180, 220)).size(12.0));
                });
            }
        });
}

fn draw_pause_menu(
    mut contexts: EguiContexts,
    mut game_state: ResMut<GameState>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: EventWriter<AppExit>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !game_state.paused {
        return;
    }

    let ctx = contexts.ctx_mut();

    // Darken background
    egui::Area::new(egui::Id::new("pause_overlay"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            let screen_rect = ctx.screen_rect();
            ui.painter().rect_filled(
                screen_rect,
                0.0,
                egui::Color32::from_rgba_unmultiplied(0, 0, 0, 150),
            );
        });

    // Pause menu window
    egui::Window::new("PAUSED")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.set_min_width(200.0);

            ui.vertical_centered(|ui| {
                ui.add_space(10.0);

                if ui.button("Resume").clicked() {
                    game_state.paused = false;
                    if let Ok(mut window) = windows.get_single_mut() {
                        window.cursor_options.grab_mode = CursorGrabMode::Confined;
                        window.cursor_options.visible = false;
                    }
                }

                ui.add_space(10.0);

                // Settings section
                ui.separator();
                ui.label("Settings");

                ui.checkbox(&mut game_state.show_fps, "Show FPS Counter");

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(10.0);

                if ui.button("Return to Menu").clicked() {
                    game_state.paused = false;
                    next_state.set(AppState::MainMenu);
                }

                ui.add_space(10.0);

                if ui.button("Quit to Desktop").clicked() {
                    exit.send(AppExit::Success);
                }

                ui.add_space(10.0);
            });
        });
}
