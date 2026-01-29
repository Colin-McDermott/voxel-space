use super::Machine;
use bevy::prelude::*;

/// Power generator that provides electricity
#[derive(Component)]
pub struct PowerGenerator {
    /// Power output in Watts
    pub power_output: f32,
    /// Fuel consumption rate (units per second)
    pub fuel_consumption: f32,
    /// Current fuel level
    pub fuel_level: f32,
    /// Maximum fuel capacity
    pub fuel_capacity: f32,
    /// Position for network lookup
    pub voxel_pos: IVec3,
}

impl Default for PowerGenerator {
    fn default() -> Self {
        Self {
            power_output: 1000.0,      // 1 kW
            fuel_consumption: 0.01,
            fuel_level: 100.0,
            fuel_capacity: 100.0,
            voxel_pos: IVec3::ZERO,
        }
    }
}

pub fn power_generator_system(
    time: Res<Time>,
    mut generators: Query<(&mut PowerGenerator, &mut Machine)>,
    // network_manager: Res<NetworkManager>,  // For updating network power
) {
    let dt = time.delta_secs();

    for (mut generator, mut machine) in generators.iter_mut() {
        if generator.fuel_level > 0.0 {
            // Consume fuel
            generator.fuel_level -= generator.fuel_consumption * dt;
            generator.fuel_level = generator.fuel_level.max(0.0);
            machine.powered = true;

            // Power output would be added to the wire network
            // network_manager.add_power_supply(generator.voxel_pos, generator.power_output);
        } else {
            machine.powered = false;
        }
    }
}
