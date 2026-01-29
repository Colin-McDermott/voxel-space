//! Oxygen generator machine
//!
//! TODO: Update to work with Ship.gas when machines are placed in ships.

use bevy::prelude::*;
use super::Machine;

/// Oxygen generator that produces O2 from power
#[derive(Component)]
pub struct OxygenGenerator {
    /// O2 production rate in moles per second
    pub production_rate: f32,
    /// Position in ship-local coordinates
    pub ship_pos: IVec3,
}

impl Default for OxygenGenerator {
    fn default() -> Self {
        Self {
            production_rate: 0.5,
            ship_pos: IVec3::ZERO,
        }
    }
}

/// System for oxygen generation - currently a no-op
/// TODO: Update to modify Ship.gas instead of removed GasWorld
pub fn oxygen_generator_system(
    _generators: Query<(&OxygenGenerator, &Machine)>,
) {
    // No-op until machines work with Ship.gas
}
