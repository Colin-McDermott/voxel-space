//! Life support systems
//!
//! Gas simulation is now handled per-ship via Ship.gas.
//! Machines will be updated to work with Ship.gas when placed in ships.

use bevy::prelude::*;
use super::Machine;

/// Marker for initialized life support
#[derive(Resource)]
pub struct LifeSupportInitialized;

/// CO2 Scrubber component
#[derive(Component)]
pub struct CO2Scrubber {
    /// CO2 removal rate in moles per second
    pub removal_rate: f32,
    /// Position in ship-local coordinates
    pub ship_pos: IVec3,
}

impl Default for CO2Scrubber {
    fn default() -> Self {
        Self {
            removal_rate: 0.3,
            ship_pos: IVec3::ZERO,
        }
    }
}

/// System to initialize life support - now just marks as initialized
pub fn initialize_life_support(
    mut commands: Commands,
    initialized: Option<Res<LifeSupportInitialized>>,
) {
    if initialized.is_some() {
        return;
    }

    info!("Life support initialized (per-ship gas via Ship.gas)");
    commands.insert_resource(LifeSupportInitialized);
}

/// System for CO2 scrubber - currently a no-op
/// TODO: Update to work with Ship.gas instead of removed GasWorld
pub fn co2_scrubber_system(
    _scrubbers: Query<(&CO2Scrubber, &Machine)>,
) {
    // No-op until machines work with Ship.gas
}
