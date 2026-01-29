//! Camera monitor display system
//!
//! Monitors that display camera feeds on their surface.
//! Connects ShipCamera render targets to monitor display quads.

use crate::blocks::BLOCK_SIZE;
use crate::machines::camera::ShipCamera;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;

/// Component for monitors that display camera feeds
#[derive(Component)]
pub struct CameraMonitor {
    /// Entity of the camera this monitor displays
    pub camera_entity: Entity,
    /// Position of the monitor in voxel coordinates
    pub voxel_pos: IVec3,
    /// Direction the monitor faces
    pub facing: Vec3,
}

/// Marker that monitor has had its display mesh spawned
#[derive(Component)]
pub struct CameraMonitorDisplaySpawned;

/// Links display mesh to its monitor
#[derive(Component)]
pub struct CameraMonitorDisplay {
    pub monitor_entity: Entity,
}

/// Screen positioning constants
const SCREEN_MARGIN: f32 = BLOCK_SIZE * 0.05;
const SCREEN_OFFSET: f32 = BLOCK_SIZE * 0.501;

/// System to spawn display meshes for camera monitors
pub fn spawn_camera_monitor_displays(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    monitors: Query<(Entity, &CameraMonitor, &Transform), Without<CameraMonitorDisplaySpawned>>,
    cameras: Query<&ShipCamera>,
) {
    for (monitor_entity, monitor, transform) in monitors.iter() {
        // Get the camera's render target texture
        let Ok(camera) = cameras.get(monitor.camera_entity) else {
            warn!("CameraMonitor references invalid camera entity");
            continue;
        };

        // Mark as spawned
        commands.entity(monitor_entity).insert(CameraMonitorDisplaySpawned);

        // Calculate screen position and rotation
        let screen_size = BLOCK_SIZE - SCREEN_MARGIN * 2.0;
        let screen_pos = transform.translation + monitor.facing * SCREEN_OFFSET;
        let screen_rotation = rotation_from_facing(monitor.facing);

        // Create screen mesh
        let mesh = create_screen_mesh(screen_size, screen_size);

        // Create material with camera's render target as texture
        let material = StandardMaterial {
            base_color_texture: Some(camera.render_target.clone()),
            unlit: true,
            emissive: LinearRgba::rgb(0.1, 0.1, 0.1), // Slight glow
            alpha_mode: AlphaMode::Opaque,
            ..default()
        };

        // Spawn the display mesh
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(material)),
            Transform::from_translation(screen_pos).with_rotation(screen_rotation),
            CameraMonitorDisplay { monitor_entity },
        ));

        info!("Spawned camera monitor display for camera '{}'", camera.name);
    }
}

/// System to update camera monitor materials when camera changes
pub fn update_camera_monitors(
    monitors: Query<&CameraMonitor>,
    displays: Query<(&CameraMonitorDisplay, &MeshMaterial3d<StandardMaterial>)>,
    cameras: Query<&ShipCamera, Changed<ShipCamera>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Only process if any cameras changed
    if cameras.is_empty() {
        return;
    }

    for (display, material_handle) in displays.iter() {
        let Ok(monitor) = monitors.get(display.monitor_entity) else {
            continue;
        };

        let Ok(camera) = cameras.get(monitor.camera_entity) else {
            continue;
        };

        // Update material with new render target if it changed
        if let Some(material) = materials.get_mut(&material_handle.0) {
            material.base_color_texture = Some(camera.render_target.clone());
        }
    }
}

/// Create a simple quad mesh for the screen
fn create_screen_mesh(width: f32, height: f32) -> Mesh {
    let hw = width / 2.0;
    let hh = height / 2.0;

    let vertices = vec![
        [-hw, -hh, 0.0],
        [hw, -hh, 0.0],
        [hw, hh, 0.0],
        [-hw, hh, 0.0],
    ];

    let normals = vec![[0.0, 0.0, 1.0]; 4];
    // Flip UVs vertically for correct camera image orientation
    let uvs = vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let indices = vec![0, 1, 2, 0, 2, 3];

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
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

/// Helper to create a camera monitor connected to an existing camera
pub fn spawn_camera_monitor(
    commands: &mut Commands,
    camera_entity: Entity,
    position: Vec3,
    facing: Vec3,
    voxel_pos: IVec3,
) -> Entity {
    commands.spawn((
        CameraMonitor {
            camera_entity,
            voxel_pos,
            facing,
        },
        Transform::from_translation(position),
        Visibility::default(),
    )).id()
}
