//! Pump machine
//!
//! TODO: Update to work with Ship.gas/liquid when machines are placed in ships.

use bevy::prelude::*;
use super::Machine;

/// Pump that moves gas/liquid through pipes
#[derive(Component)]
pub struct Pump {
    /// Flow rate in moles per second (for gas) or liters per second (for liquid)
    pub flow_rate: f32,
    /// Input position in ship-local coordinates
    pub input_pos: IVec3,
    /// Output position in ship-local coordinates
    pub output_pos: IVec3,
    /// Whether to pump gas or liquid
    pub pump_mode: PumpMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PumpMode {
    #[default]
    Gas,
    Liquid,
}

impl Default for Pump {
    fn default() -> Self {
        Self {
            flow_rate: 1.0,
            input_pos: IVec3::ZERO,
            output_pos: IVec3::ZERO,
            pump_mode: PumpMode::Gas,
        }
    }
}

/// System for pumps - currently a no-op
/// TODO: Update to work with Ship.gas instead of removed GasWorld
pub fn pump_system(
    _pumps: Query<(&Pump, &Machine)>,
) {
    // No-op until machines work with Ship.gas
}
