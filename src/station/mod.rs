use bevy::prelude::*;

pub mod prefab;
pub mod terminals;

pub use prefab::*;

pub struct StationPlugin;

impl Plugin for StationPlugin {
    fn build(&self, _app: &mut App) {
        // Station generation disabled for performance
        // The example ship in blocks/mod.rs provides initial gameplay area
    }
}

// NOTE: Station generation removed for performance
// The old system spawned a massive 74k block station that killed FPS
// Ships are now the primary gameplay area, spawned via blocks/mod.rs
