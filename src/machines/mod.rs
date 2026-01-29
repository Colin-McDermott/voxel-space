use bevy::prelude::*;

pub mod item_defs;
pub mod life_support;
pub mod oxygen_generator;
pub mod power_generator;
pub mod pump;
pub mod vent;
pub mod vox_items;
pub mod vox_validation;

// New monitor systems (Phase 3)
pub mod text_monitor;
pub mod camera;
pub mod camera_monitor;

pub use item_defs::{ItemDefinition, ItemDefRegistry, ItemCategory};
pub use life_support::CO2Scrubber;
pub use oxygen_generator::OxygenGenerator;
pub use vox_items::VoxItemRegistry;
pub use vox_validation::{validate_ship, ShipValidation, print_validation_report};

// New monitor exports
pub use text_monitor::{TextMonitor, TextMonitorType};
pub use camera::{ShipCamera, CameraUpdateTimer};
pub use camera_monitor::CameraMonitor;

pub struct MachinesPlugin;

impl Plugin for MachinesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ItemDefRegistry>()
            .init_resource::<CameraUpdateTimer>()
            // Initialize VoxItemRegistry (used by builder) but don't run the full VoxItemsPlugin
            .init_resource::<VoxItemRegistry>()
            .add_systems(
                Startup,
                (item_defs::create_example_definitions, item_defs::load_item_definitions).chain(),
            )
            .add_systems(
                Update,
                (
                    life_support::initialize_life_support,
                    // New text monitor system (updates only when data changes)
                    text_monitor::spawn_text_monitor_displays,
                    text_monitor::update_text_monitor_content,
                    // Camera monitor system (render-to-texture at reduced FPS)
                    camera::update_ship_cameras,
                    camera_monitor::update_camera_monitors,
                ),
            )
            .add_systems(
                FixedUpdate,
                (
                    oxygen_generator::oxygen_generator_system,
                    life_support::co2_scrubber_system,
                    pump::pump_system,
                    vent::vent_system,
                    power_generator::power_generator_system,
                ),
            );
    }
}

/// Common component for all machines
#[derive(Component)]
pub struct Machine {
    pub powered: bool,
    pub power_consumption: f32,  // Watts
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            powered: false,
            power_consumption: 100.0,
        }
    }
}
