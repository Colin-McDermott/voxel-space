//! Ship camera system
//!
//! Cameras that render to texture at reduced resolution and frame rate.
//! Used for security cameras, external hull views, engine room monitoring, etc.

use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::camera::RenderTarget;

/// Default camera resolution (reduced for performance)
pub const CAMERA_WIDTH: u32 = 256;
pub const CAMERA_HEIGHT: u32 = 256;

/// Default update rate in Hz (much lower than 60 FPS for performance)
pub const CAMERA_UPDATE_HZ: f32 = 10.0;

/// Component for cameras that render to texture
#[derive(Component)]
pub struct ShipCamera {
    /// Resolution of the render target
    pub resolution: (u32, u32),
    /// Update frequency in Hz (e.g., 10.0 = 10 FPS)
    pub update_hz: f32,
    /// Handle to the render target image
    pub render_target: Handle<Image>,
    /// Time since last update
    pub time_since_update: f32,
    /// Camera name for identification
    pub name: String,
    /// Is this camera enabled?
    pub enabled: bool,
}

impl ShipCamera {
    /// Create a new ship camera with default settings
    pub fn new(name: &str, images: &mut Assets<Image>) -> Self {
        Self::with_resolution(name, CAMERA_WIDTH, CAMERA_HEIGHT, CAMERA_UPDATE_HZ, images)
    }

    /// Create a new ship camera with custom resolution and update rate
    pub fn with_resolution(
        name: &str,
        width: u32,
        height: u32,
        update_hz: f32,
        images: &mut Assets<Image>,
    ) -> Self {
        // Create render target image
        let size = Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };

        let mut image = Image {
            texture_descriptor: bevy::render::render_resource::TextureDescriptor {
                label: Some("ship_camera_render_target"),
                size,
                dimension: TextureDimension::D2,
                format: TextureFormat::Bgra8UnormSrgb,
                mip_level_count: 1,
                sample_count: 1,
                usage: TextureUsages::TEXTURE_BINDING
                    | TextureUsages::COPY_DST
                    | TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            },
            ..default()
        };
        image.resize(size);

        let render_target = images.add(image);

        Self {
            resolution: (width, height),
            update_hz,
            render_target,
            time_since_update: 0.0,
            name: name.to_string(),
            enabled: true,
        }
    }

    /// Check if camera should update this frame
    pub fn should_update(&self, dt: f32) -> bool {
        self.enabled && (self.time_since_update + dt) >= (1.0 / self.update_hz)
    }
}

/// Resource for global camera update timing
#[derive(Resource)]
pub struct CameraUpdateTimer {
    /// Time accumulator for rate limiting
    pub accumulator: f32,
    /// Global update rate limit
    pub max_hz: f32,
}

impl Default for CameraUpdateTimer {
    fn default() -> Self {
        Self {
            accumulator: 0.0,
            max_hz: 30.0, // Maximum total camera updates per second
        }
    }
}

/// Marker component for camera entity (the actual Bevy camera)
#[derive(Component)]
pub struct ShipCameraEntity {
    pub camera_component: Entity,
}

/// System to update ship cameras at their configured frame rate
pub fn update_ship_cameras(
    time: Res<Time>,
    mut timer: ResMut<CameraUpdateTimer>,
    mut cameras: Query<(&mut ShipCamera, &mut Camera)>,
) {
    let dt = time.delta_secs();
    timer.accumulator += dt;

    // Rate limit total camera updates
    let update_interval = 1.0 / timer.max_hz;
    if timer.accumulator < update_interval {
        return;
    }
    timer.accumulator = 0.0;

    for (mut ship_camera, mut camera) in cameras.iter_mut() {
        ship_camera.time_since_update += dt;

        if ship_camera.should_update(0.0) {
            // Enable camera rendering for this frame
            camera.is_active = ship_camera.enabled;
            ship_camera.time_since_update = 0.0;
        } else {
            // Disable camera rendering to save performance
            camera.is_active = false;
        }
    }
}

/// Spawn a new ship camera at a given position
pub fn spawn_ship_camera(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    name: &str,
    position: Vec3,
    looking_at: Vec3,
) -> Entity {
    let ship_camera = ShipCamera::new(name, images);
    let render_target = ship_camera.render_target.clone();

    commands.spawn((
        Camera3d::default(),
        Camera {
            target: RenderTarget::Image(render_target),
            is_active: true,
            ..default()
        },
        Transform::from_translation(position).looking_at(looking_at, Vec3::Y),
        ship_camera,
    )).id()
}

/// Spawn a ship camera with custom settings
pub fn spawn_ship_camera_custom(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    name: &str,
    position: Vec3,
    looking_at: Vec3,
    width: u32,
    height: u32,
    update_hz: f32,
) -> Entity {
    let ship_camera = ShipCamera::with_resolution(name, width, height, update_hz, images);
    let render_target = ship_camera.render_target.clone();

    commands.spawn((
        Camera3d::default(),
        Camera {
            target: RenderTarget::Image(render_target),
            is_active: true,
            ..default()
        },
        Transform::from_translation(position).looking_at(looking_at, Vec3::Y),
        ship_camera,
    )).id()
}
