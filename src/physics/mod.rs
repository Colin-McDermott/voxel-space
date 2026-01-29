use bevy::prelude::*;

pub mod collision;
pub mod gravity;
pub mod orbital;

pub use gravity::*;
pub use orbital::*;

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CelestialBodies>()
            .add_systems(
                FixedUpdate,
                (
                    orbital_system,
                    local_gravity_system,
                ),
            );
    }
}
