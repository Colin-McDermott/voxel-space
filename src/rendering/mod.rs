use bevy::prelude::*;
use crate::world::{BlockType, VoxelWorld, VOXEL_SIZE};

pub mod meshing;
pub mod voxel_material;

pub use meshing::*;

pub struct RenderingPlugin;

impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LightSpawnState>()
            // NOTE: mesh_generation_system disabled - ship blocks use batching (instancing.rs)
            // VoxelWorld is now used only for collision detection, not rendering
            .add_systems(Update, spawn_voxel_lights)
            .add_systems(Startup, setup_lighting);
    }
}

/// Track whether we've spawned lights from voxels
#[derive(Resource, Default)]
struct LightSpawnState {
    lights_spawned: bool,
}

/// Marker component for voxel-generated lights
#[derive(Component)]
struct VoxelLight;

/// Spawn point lights at Light voxel positions
fn spawn_voxel_lights(
    mut commands: Commands,
    mut state: ResMut<LightSpawnState>,
    world: Res<VoxelWorld>,
) {
    // Only spawn lights once
    if state.lights_spawned {
        return;
    }

    // Need at least some chunks
    if world.chunks.len() < 50 {
        return;
    }

    info!("Spawning lights from Light voxels...");

    let mut light_count = 0;

    // Iterate all chunks and find Light voxels
    for (&chunk_pos, chunk) in world.chunks.iter() {
        for (local_pos, voxel) in chunk.iter_voxels() {
            if voxel.block_type == BlockType::Light {
                // Calculate world position
                let world_pos = Vec3::new(
                    (chunk_pos.x * 16 + local_pos.x as i32) as f32 * VOXEL_SIZE,
                    (chunk_pos.y * 16 + local_pos.y as i32) as f32 * VOXEL_SIZE,
                    (chunk_pos.z * 16 + local_pos.z as i32) as f32 * VOXEL_SIZE,
                );

                // Spawn a soft point light
                commands.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.95, 0.85), // Warm white
                        intensity: 8000.0, // Reduced from 150000 for better performance
                        range: 5.0, // Reduced from 12.0 to minimize light overlap
                        radius: 0.3, // Soft light source
                        shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_translation(world_pos + Vec3::new(0.0, -0.2, 0.0)),
                    VoxelLight,
                ));

                light_count += 1;
            }
        }
    }

    info!("Spawned {} point lights from Light voxels", light_count);
    state.lights_spawned = true;
}

fn setup_lighting(mut commands: Commands) {
    // Low ambient light - interior should be lit by voxel lights
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.05, 0.05, 0.08),
        brightness: 50.0,
    });

    // Weak directional light (distant stars/space background)
    commands.spawn((
        DirectionalLight {
            illuminance: 1000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.0)),
    ));
}
