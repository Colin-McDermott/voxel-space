//! Text-based monitor display system
//!
//! Efficient text monitors that update only when data changes.
//! Uses 3D text rendering for status displays showing O2 levels, pressure, power, ship status.

use crate::blocks::{Ship, BLOCK_SIZE};
use crate::world::VoxelWorld;
use bevy::prelude::*;

/// Component for text-based monitors
#[derive(Component)]
pub struct TextMonitor {
    /// Type of content displayed
    pub monitor_type: TextMonitorType,
    /// Voxel position of this monitor
    pub voxel_pos: IVec3,
    /// Direction the monitor faces (normal of the screen)
    pub facing: Vec3,
    /// Last displayed data hash (for change detection)
    pub last_data_hash: u64,
}

/// Type of content displayed on the text monitor
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum TextMonitorType {
    #[default]
    Static,
    LifeSupport,
    Power,
    ShipStatus,
}

/// Marker that text monitor has had its display entity spawned
#[derive(Component)]
pub struct TextMonitorDisplaySpawned;

/// Links display entity to its monitor
#[derive(Component)]
pub struct TextMonitorDisplay {
    pub monitor_entity: Entity,
}

/// Cached display data to detect changes
#[derive(Default, Clone)]
pub struct MonitorDisplayData {
    pub lines: Vec<(String, Color)>,
}

impl MonitorDisplayData {
    /// Generate a simple hash for change detection
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0;
        for (text, color) in &self.lines {
            for byte in text.bytes() {
                h = h.wrapping_mul(31).wrapping_add(byte as u64);
            }
            let rgba = color.to_linear();
            h = h.wrapping_mul(31).wrapping_add((rgba.red * 255.0) as u64);
            h = h.wrapping_mul(31).wrapping_add((rgba.green * 255.0) as u64);
            h = h.wrapping_mul(31).wrapping_add((rgba.blue * 255.0) as u64);
        }
        h
    }
}

/// Screen positioning constants
const SCREEN_OFFSET: f32 = BLOCK_SIZE * 0.501;
const LINE_HEIGHT: f32 = BLOCK_SIZE * 0.1;
const FONT_SIZE: f32 = 0.015;

/// System to spawn 3D text displays for new text monitors
pub fn spawn_text_monitor_displays(
    mut commands: Commands,
    monitors: Query<(Entity, &TextMonitor, &Transform), Without<TextMonitorDisplaySpawned>>,
) {
    for (monitor_entity, monitor, transform) in monitors.iter() {
        commands.entity(monitor_entity).insert(TextMonitorDisplaySpawned);

        let screen_pos = transform.translation + monitor.facing * SCREEN_OFFSET;
        let screen_rotation = rotation_from_facing(monitor.facing);

        commands.spawn((
            Transform::from_translation(screen_pos).with_rotation(screen_rotation),
            Visibility::default(),
            TextMonitorDisplay { monitor_entity },
        ));

        info!("Spawned text monitor display at {:?}", screen_pos);
    }
}

/// System to update text monitor content (only when data changes)
pub fn update_text_monitor_content(
    mut monitors: Query<(Entity, &mut TextMonitor)>,
    displays: Query<(Entity, &TextMonitorDisplay)>,
    ships: Query<&Ship>,
    mut commands: Commands,
) {
    for (monitor_entity, mut monitor) in monitors.iter_mut() {
        let data = generate_display_data(&monitor, &ships);
        let new_hash = data.hash();

        if new_hash == monitor.last_data_hash {
            continue;
        }
        monitor.last_data_hash = new_hash;

        for (display_entity, display) in displays.iter() {
            if display.monitor_entity == monitor_entity {
                commands.entity(display_entity).despawn_descendants();

                for (i, (text, color)) in data.lines.iter().enumerate() {
                    let y_offset = -(i as f32) * LINE_HEIGHT + LINE_HEIGHT * 3.0;

                    commands.entity(display_entity).with_children(|parent| {
                        parent.spawn((
                            Text2d::new(text.clone()),
                            TextFont {
                                font_size: FONT_SIZE * 1000.0,
                                ..default()
                            },
                            TextColor(*color),
                            Transform::from_translation(Vec3::new(0.0, y_offset, 0.001))
                                .with_scale(Vec3::splat(0.001)),
                        ));
                    });
                }
                break;
            }
        }
    }
}

/// Generate display data based on monitor type (now uses Ship.gas)
fn generate_display_data(
    monitor: &TextMonitor,
    ships: &Query<&Ship>,
) -> MonitorDisplayData {
    match monitor.monitor_type {
        TextMonitorType::LifeSupport => {
            // Find ship containing this monitor and get gas status
            let world_pos = VoxelWorld::voxel_to_world(monitor.voxel_pos);

            for ship in ships.iter() {
                let local_pos = ship.world_to_local(world_pos);
                if let Some(gas) = ship.gas.get(&local_pos) {
                    let total_moles = gas.oxygen + gas.nitrogen;
                    let o2_percent = if total_moles > 0.0 {
                        (gas.oxygen / total_moles) * 100.0
                    } else {
                        0.0
                    };
                    let pressure = gas.pressure();
                    let breathable = pressure > 80.0 && o2_percent > 16.0;

                    let status_color = if breathable {
                        Color::srgb(0.0, 1.0, 0.4)
                    } else if pressure > 0.0 {
                        Color::srgb(1.0, 0.8, 0.0)
                    } else {
                        Color::srgb(1.0, 0.2, 0.2)
                    };

                    let status_text = if breathable { "OK" } else if pressure > 0.0 { "WARN" } else { "VACUUM" };

                    return MonitorDisplayData {
                        lines: vec![
                            ("LIFE SUPPORT".to_string(), Color::srgb(0.4, 0.8, 1.0)),
                            (format!("STATUS: {}", status_text), status_color),
                            (format!("PRESS: {:.0} kPa", pressure), Color::srgb(0.0, 1.0, 0.4)),
                            (format!("O2: {:.0}%", o2_percent), Color::srgb(0.0, 1.0, 0.4)),
                            (format!("TEMP: {:.0}K", gas.temperature), Color::srgb(0.0, 1.0, 0.4)),
                        ],
                    };
                }
            }

            // Not in any ship = vacuum
            MonitorDisplayData {
                lines: vec![
                    ("LIFE SUPPORT".to_string(), Color::srgb(0.4, 0.8, 1.0)),
                    ("STATUS: VACUUM".to_string(), Color::srgb(1.0, 0.2, 0.2)),
                    ("PRESS: 0 kPa".to_string(), Color::srgb(1.0, 0.2, 0.2)),
                    ("O2: 0%".to_string(), Color::srgb(1.0, 0.2, 0.2)),
                ],
            }
        }
        TextMonitorType::Power => {
            MonitorDisplayData {
                lines: vec![
                    ("POWER GRID".to_string(), Color::srgb(0.4, 0.8, 1.0)),
                    ("STATUS: OK".to_string(), Color::srgb(0.0, 1.0, 0.4)),
                    ("OUTPUT: 0 kW".to_string(), Color::srgb(0.0, 1.0, 0.4)),
                    ("LOAD: 0 kW".to_string(), Color::srgb(0.0, 1.0, 0.4)),
                    ("RESERVE: 100%".to_string(), Color::srgb(0.0, 1.0, 0.4)),
                ],
            }
        }
        TextMonitorType::ShipStatus => {
            let mut lines = vec![
                ("SHIP STATUS".to_string(), Color::srgb(0.4, 0.8, 1.0)),
            ];

            if let Some(ship) = ships.iter().next() {
                lines.push((format!("NAME: {}", ship.name), Color::srgb(0.0, 1.0, 0.4)));
                lines.push((format!("BLOCKS: {}", ship.blocks.len()), Color::srgb(0.0, 1.0, 0.4)));

                let avg_pressure = if !ship.gas.is_empty() {
                    ship.gas.values().map(|g| g.pressure()).sum::<f32>() / ship.gas.len() as f32
                } else {
                    0.0
                };
                lines.push((format!("PRESS: {:.0} kPa", avg_pressure), Color::srgb(0.0, 1.0, 0.4)));

                let sealed = if ship.finalized { "YES" } else { "NO" };
                lines.push((format!("SEALED: {}", sealed), Color::srgb(0.0, 1.0, 0.4)));
            } else {
                lines.push(("NO SHIP FOUND".to_string(), Color::srgb(1.0, 0.8, 0.0)));
            }

            MonitorDisplayData { lines }
        }
        TextMonitorType::Static => {
            MonitorDisplayData {
                lines: vec![
                    ("MONITOR".to_string(), Color::srgb(0.4, 0.8, 1.0)),
                    ("ONLINE".to_string(), Color::srgb(0.0, 1.0, 0.4)),
                    ("READY".to_string(), Color::srgb(0.0, 1.0, 0.4)),
                ],
            }
        }
    }
}

/// Calculate rotation quaternion from facing direction
fn rotation_from_facing(facing: Vec3) -> Quat {
    if facing.abs_diff_eq(Vec3::Y, 0.01) {
        Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)
    } else if facing.abs_diff_eq(Vec3::NEG_Y, 0.01) {
        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)
    } else if facing.abs_diff_eq(Vec3::Z, 0.01) {
        Quat::IDENTITY
    } else if facing.abs_diff_eq(Vec3::NEG_Z, 0.01) {
        Quat::from_rotation_y(std::f32::consts::PI)
    } else if facing.abs_diff_eq(Vec3::X, 0.01) {
        Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)
    } else if facing.abs_diff_eq(Vec3::NEG_X, 0.01) {
        Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
    } else {
        Quat::from_rotation_arc(Vec3::Z, facing)
    }
}
