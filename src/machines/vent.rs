//! Vent machine
//!
//! TODO: Update to work with Ship.gas when machines are placed in ships.

use bevy::prelude::*;
use super::Machine;

/// Vent that releases gas from pipes into a room
#[derive(Component)]
pub struct Vent {
    /// Flow rate in moles per second
    pub flow_rate: f32,
    /// Position in ship-local coordinates
    pub output_pos: IVec3,
    /// Target pressure in kPa (stops venting if exceeded)
    pub target_pressure: f32,
    /// Whether this is an intake (pulls in) or exhaust (pushes out)
    pub is_intake: bool,
}

impl Default for Vent {
    fn default() -> Self {
        Self {
            flow_rate: 0.5,
            output_pos: IVec3::ZERO,
            target_pressure: 101.0, // 1 atm
            is_intake: false,
        }
    }
}

/// System for vents - currently a no-op
/// TODO: Update to work with Ship.gas instead of removed GasWorld
pub fn vent_system(
    _vents: Query<(&Vent, &Machine)>,
) {
    // No-op until machines work with Ship.gas
}
