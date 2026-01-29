//! Simulation systems for data networks.
//!
//! Gas simulation is now handled per-ship via Ship.gas (see blocks/placement.rs).

use bevy::prelude::*;

pub mod data_network;
pub mod networks;

pub use data_network::{DataNetworkState, PortSignalEvent};

/// Event to trigger gas simulation update (e.g., when a door opens)
#[derive(Event)]
pub struct GasUpdateEvent {
    pub position: IVec3,
}

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DataNetworkState>()
            .add_event::<GasUpdateEvent>()
            .add_event::<PortSignalEvent>()
            .add_systems(
                FixedUpdate,
                data_network::propagate_data_signals,
            )
            .add_systems(
                Update,
                (
                    data_network::update_interactive_outputs,
                    data_network::handle_port_signal_events,
                ),
            );
    }
}
