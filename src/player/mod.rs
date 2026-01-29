use bevy::prelude::*;

use crate::AppState;

pub mod controller;
pub mod interaction;
pub mod inventory;

pub use controller::*;
pub use interaction::{InteractionTarget, OpenItemFabricatorEvent, OpenShopEvent, ToggleDoorEvent};
pub use inventory::{Inventory, InventoryItem, Blueprint};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Inventory::new_with_starting_materials())
            .init_resource::<InteractionTarget>()
            .add_event::<OpenItemFabricatorEvent>()
            .add_event::<OpenShopEvent>()
            .add_event::<ToggleDoorEvent>()
            // Note: GasUpdateEvent is registered by SimulationPlugin
            // Player spawns when entering Gameplay state
            .add_systems(OnEnter(AppState::Gameplay), spawn_player)
            .add_systems(OnExit(AppState::Gameplay), despawn_player)
            .add_systems(
                Update,
                (
                    player_movement_system,
                    player_look_system,
                    interaction::detect_interaction_target,
                    interaction::handle_interaction_input,
                    interaction::handle_door_toggle,
                    interaction::interaction_prompt_ui,
                )
                    .run_if(in_state(AppState::Gameplay)),
            );
    }
}

/// Marker component for the player entity
#[derive(Component)]
pub struct Player;

/// Player camera
#[derive(Component)]
pub struct PlayerCamera;

/// Player state
#[derive(Component)]
pub struct PlayerState {
    pub fly_mode: bool,
    pub speed: f32,
    pub look_sensitivity: f32,
    pub pitch: f32,
    pub yaw: f32,
    pub vertical_velocity: f32,
    pub on_ground: bool,
}

/// Gravity constant (m/s^2)
pub const GRAVITY: f32 = 20.0;
/// Jump velocity
pub const JUMP_VELOCITY: f32 = 7.0;

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            fly_mode: false,
            speed: 5.0,
            look_sensitivity: 0.002,
            pitch: 0.0,
            yaw: 0.0,
            vertical_velocity: 0.0,
            on_ground: false,
        }
    }
}

fn spawn_player(mut commands: Commands) {
    // Spawn player inside the ship (24x24 blocks = 6x6 world units)
    // Center at x=12, z=12 blocks = 3.0, 3.0 world units
    // Floor blocks at y=0 (occupies y=0.0 to y=0.25), spawn standing on floor
    // Ground check at (y - 0.05), so y=0.3 checks voxel y=1... need y=0.26 to check y=0
    let start_pos = Vec3::new(3.0, 0.26, 3.0); // Just above floor block top
    let yaw = 0.0;

    info!("Spawning player at {:?}", start_pos);

    commands.spawn((
        Player,
        PlayerState::default(),
        Transform::from_translation(start_pos)
            .with_rotation(Quat::from_rotation_y(yaw)),
        GlobalTransform::default(),
        Visibility::default(),
        InheritedVisibility::default(),
        ViewVisibility::default(),
    )).with_children(|parent| {
        // Spawn camera as child of player
        parent.spawn((
            PlayerCamera,
            Camera3d::default(),
            Transform::from_xyz(0.0, 0.0, 0.0),
            GlobalTransform::default(),
            Visibility::default(),
            InheritedVisibility::default(),
            ViewVisibility::default(),
        ));
    });
}

fn despawn_player(mut commands: Commands, query: Query<Entity, With<Player>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
