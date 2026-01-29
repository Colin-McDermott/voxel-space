//! Ship Builder Editor Module
//!
//! 3D voxel editor with orbital camera for building ships.
//! NOT first-person - uses an orbital camera that rotates around the ship.

use bevy::prelude::*;

use crate::AppState;

pub mod camera;
pub mod tools;

pub use camera::EditorCamera;
pub use tools::{EditorCursor, EditorState};

pub struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::ShipBuilder), setup_editor)
            .add_systems(OnExit(AppState::ShipBuilder), cleanup_editor)
            .add_systems(
                Update,
                (
                    camera::editor_camera_input,
                    camera::update_editor_camera,
                    tools::editor_cursor_input,
                    tools::update_cursor_visual,
                    tools::editor_block_placement,
                    tools::editor_save_input,
                    tools::editor_ui,
                )
                    .run_if(in_state(AppState::ShipBuilder)),
            );
    }
}

/// Marker for editor-specific entities (cleaned up on exit)
#[derive(Component)]
pub struct EditorEntity;

/// Setup the ship builder editor
fn setup_editor(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut windows: Query<&mut Window>,
) {
    info!("Entering Ship Builder");

    // Release cursor for editor
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor_options.grab_mode = bevy::window::CursorGrabMode::None;
        window.cursor_options.visible = true;
    }

    // Initialize editor state
    commands.insert_resource(EditorState::default());

    // Spawn editor camera
    let camera_entity = commands
        .spawn((
            Camera3d::default(),
            Transform::from_xyz(8.0, 6.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
            EditorCamera {
                distance: 12.0,
                yaw: std::f32::consts::FRAC_PI_4,
                pitch: 0.4,
                focus: Vec3::ZERO,
            },
            EditorEntity,
        ))
        .id();

    // Ambient light for editor (AmbientLight is a resource in Bevy 0.15)
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 500.0,
    });

    // Directional light
    commands.spawn((
        DirectionalLight {
            illuminance: 3000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.0)),
        EditorEntity,
    ));

    // Grid floor
    let grid_size = 32.0;
    let grid_mesh = meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(grid_size)));
    let grid_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.2, 0.25, 0.3, 0.5),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    commands.spawn((
        Mesh3d(grid_mesh),
        MeshMaterial3d(grid_material),
        Transform::from_xyz(0.0, -0.01, 0.0),
        EditorEntity,
    ));

    // Grid lines (simple approach - spawn line entities)
    let line_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.4, 0.45, 0.5, 0.3),
        unlit: true,
        ..default()
    });

    // Spawn cursor visual
    let cursor_mesh = meshes.add(Cuboid::new(0.25, 0.25, 0.25));
    let cursor_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.3, 0.8, 0.3, 0.5),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    commands.spawn((
        Mesh3d(cursor_mesh),
        MeshMaterial3d(cursor_material),
        Transform::from_xyz(0.0, 0.125, 0.0),
        EditorCursor,
        EditorEntity,
    ));

    info!("Ship Builder initialized");
}

/// Cleanup editor when exiting
fn cleanup_editor(mut commands: Commands, query: Query<Entity, With<EditorEntity>>) {
    info!("Exiting Ship Builder");

    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }

    commands.remove_resource::<EditorState>();
}
