//! Orbital camera for the Ship Builder editor
//!
//! Controls:
//! - RMB drag: Rotate camera around focus point
//! - Scroll: Zoom in/out
//! - MMB drag: Pan focus point

use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

/// Orbital camera component for the editor
#[derive(Component)]
pub struct EditorCamera {
    /// Distance from focus point
    pub distance: f32,
    /// Horizontal rotation (radians)
    pub yaw: f32,
    /// Vertical rotation (radians, clamped)
    pub pitch: f32,
    /// Point the camera orbits around
    pub focus: Vec3,
}

impl Default for EditorCamera {
    fn default() -> Self {
        Self {
            distance: 12.0,
            yaw: std::f32::consts::FRAC_PI_4,
            pitch: 0.4,
            focus: Vec3::ZERO,
        }
    }
}

/// Handle camera input (rotation, zoom, pan)
pub fn editor_camera_input(
    mouse_button: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: EventReader<MouseMotion>,
    mut scroll_events: EventReader<MouseWheel>,
    mut camera_query: Query<&mut EditorCamera>,
) {
    let Ok(mut camera) = camera_query.get_single_mut() else {
        return;
    };

    // Sensitivity settings
    let rotate_sensitivity = 0.005;
    let pan_sensitivity = 0.02;
    let zoom_sensitivity = 1.0;

    // Handle mouse motion
    for motion in mouse_motion.read() {
        // RMB: Rotate camera
        if mouse_button.pressed(MouseButton::Right) {
            camera.yaw -= motion.delta.x * rotate_sensitivity;
            camera.pitch -= motion.delta.y * rotate_sensitivity;

            // Clamp pitch to avoid gimbal lock
            camera.pitch = camera.pitch.clamp(-1.4, 1.4);
        }

        // MMB: Pan focus point
        if mouse_button.pressed(MouseButton::Middle) {
            // Calculate camera right and up vectors
            let cos_pitch = camera.pitch.cos();
            let sin_pitch = camera.pitch.sin();
            let cos_yaw = camera.yaw.cos();
            let sin_yaw = camera.yaw.sin();

            // Camera forward direction (from focus to camera)
            let forward = Vec3::new(cos_pitch * sin_yaw, sin_pitch, cos_pitch * cos_yaw);

            // Right vector (perpendicular to forward and up)
            let right = forward.cross(Vec3::Y).normalize();
            // Up vector relative to camera
            let up = right.cross(forward).normalize();

            // Pan in screen space
            let pan_x = -motion.delta.x * pan_sensitivity;
            let pan_y = motion.delta.y * pan_sensitivity;

            camera.focus += right * pan_x + up * pan_y;
        }
    }

    // Handle scroll for zoom
    for scroll in scroll_events.read() {
        let delta = match scroll.unit {
            MouseScrollUnit::Line => scroll.y * zoom_sensitivity,
            MouseScrollUnit::Pixel => scroll.y * 0.01 * zoom_sensitivity,
        };

        camera.distance -= delta;
        camera.distance = camera.distance.clamp(2.0, 50.0);
    }
}

/// Update camera transform based on orbital parameters
pub fn update_editor_camera(mut query: Query<(&EditorCamera, &mut Transform)>) {
    for (camera, mut transform) in query.iter_mut() {
        // Calculate camera position from spherical coordinates
        let cos_pitch = camera.pitch.cos();
        let sin_pitch = camera.pitch.sin();
        let cos_yaw = camera.yaw.cos();
        let sin_yaw = camera.yaw.sin();

        // Position relative to focus
        let offset = Vec3::new(
            cos_pitch * sin_yaw * camera.distance,
            sin_pitch * camera.distance,
            cos_pitch * cos_yaw * camera.distance,
        );

        transform.translation = camera.focus + offset;
        transform.look_at(camera.focus, Vec3::Y);
    }
}
