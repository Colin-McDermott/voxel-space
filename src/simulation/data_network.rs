//! Data network signal propagation
//!
//! Propagates signals through port connections:
//! - DataOut → DataIn: control signals (0.0 to 1.0)
//! - PowerOut → PowerIn: power flow
//! - PipeOut → PipeIn: fluid flow (handled by pipe network system)

use bevy::prelude::*;

use crate::items::placement::PlacedImportedItem;
use crate::tools::cabling::{ConnectionType, PortConnection};

/// Resource tracking the data network state
#[derive(Resource, Default)]
pub struct DataNetworkState {
    /// Number of active data connections
    pub data_connection_count: usize,
    /// Number of active power connections
    pub power_connection_count: usize,
    /// Number of active pipe connections
    pub pipe_connection_count: usize,
}

/// System to propagate data signals through connections
pub fn propagate_data_signals(
    connections: Query<&PortConnection>,
    mut items: Query<&mut PlacedImportedItem>,
    mut network_state: ResMut<DataNetworkState>,
) {
    let mut data_count = 0;
    let mut power_count = 0;
    let mut pipe_count = 0;

    for connection in &connections {
        match connection.connection_type {
            ConnectionType::Data => {
                data_count += 1;
                propagate_data_connection(connection, &mut items);
            }
            ConnectionType::Power => {
                power_count += 1;
                // Power propagation could be handled here or by the existing power system
            }
            ConnectionType::Pipe => {
                pipe_count += 1;
                // Pipe flow is handled by the existing pipe network system
            }
        }
    }

    network_state.data_connection_count = data_count;
    network_state.power_connection_count = power_count;
    network_state.pipe_connection_count = pipe_count;
}

/// Propagate a single data connection
fn propagate_data_connection(
    connection: &PortConnection,
    items: &mut Query<&mut PlacedImportedItem>,
) {
    // Get source output value
    let source_value = items
        .get(connection.source_item)
        .map(|item| {
            item.data_outputs
                .get(&connection.source_port)
                .copied()
                .unwrap_or(0.0)
        })
        .unwrap_or(0.0);

    // Set target input value
    if let Ok(mut target_item) = items.get_mut(connection.target_item) {
        target_item
            .data_inputs
            .insert(connection.target_port, source_value);
    }
}

/// System to update button/sensor outputs based on interaction
pub fn update_interactive_outputs(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut items: Query<&mut PlacedImportedItem>,
    // In a real implementation, you'd also check for physical interaction
    // using raycasting from the player camera
) {
    // This is a placeholder - in practice, buttons would be activated
    // through the player interaction system
    //
    // For testing, we could add a debug key to toggle all buttons
    if keyboard_input.just_pressed(KeyCode::KeyT) {
        for mut item in &mut items {
            // Toggle all data outputs
            for (_, value) in item.data_outputs.iter_mut() {
                *value = if *value > 0.5 { 0.0 } else { 1.0 };
            }
        }
    }
}

/// Event for when a button/sensor is activated
#[derive(Event)]
pub struct PortSignalEvent {
    /// The item entity
    pub item: Entity,
    /// The port index
    pub port_index: usize,
    /// The signal value (0.0 to 1.0)
    pub value: f32,
}

/// System to handle port signal events
pub fn handle_port_signal_events(
    mut events: EventReader<PortSignalEvent>,
    mut items: Query<&mut PlacedImportedItem>,
) {
    for event in events.read() {
        if let Ok(mut item) = items.get_mut(event.item) {
            item.data_outputs.insert(event.port_index, event.value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_signal_value_clamping() {
        let mut item = PlacedImportedItem {
            item_id: "test".to_string(),
            data_inputs: HashMap::new(),
            data_outputs: HashMap::new(),
        };

        item.set_data_output(0, 1.5);
        assert_eq!(item.data_outputs.get(&0), Some(&1.0));

        item.set_data_output(1, -0.5);
        assert_eq!(item.data_outputs.get(&1), Some(&0.0));
    }
}
