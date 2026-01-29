// Create-style components for the item builder
// Simple vocabulary: shafts, cogs, motors, machine heads

use super::kinetics::{ConnectionType, KineticProperties, RotationAxis, StressUnits, RPM};
use bevy::prelude::*;

/// All component types available in the item builder
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Component {
    // === KINETIC TRANSFER ===
    /// Transfers rotation along its axis
    Shaft,
    /// Small cogwheel - meshes with adjacent cogs
    Cogwheel,
    /// Large cogwheel - 2x speed change when meshing with small
    LargeCog,
    /// Changes rotation axis by 90°
    Gearbox,
    /// Allows free rotation, attachment point for contraptions
    Bearing,

    // === POWER SOURCES ===
    /// Manual power - low SU, player operated
    HandCrank,
    /// Electric motor - requires power, high SU
    Motor,
    /// Powered by fluid/gas flow
    Turbine,

    // === MACHINE HEADS ===
    /// Moves fluids when rotated
    PumpHead,
    /// Moves gas when rotated
    FanBlade,
    /// Linear motion from rotation
    Piston,

    // === STRUCTURE ===
    /// Structural housing
    Casing,
    /// Connects to ship pipe network
    PipePort,
    /// Connects to ship wire network
    WirePort,

    // === SENSORS & CONTROL ===
    /// Detects gas pressure
    PressureSensor,
    /// Physical contact switch
    ContactSwitch,
    /// Manual toggle
    Lever,
    /// Signal wire
    SignalWire,
}

impl Component {
    /// Get all components for UI display
    pub fn all() -> &'static [Component] {
        &[
            // Kinetic
            Component::Shaft,
            Component::Cogwheel,
            Component::LargeCog,
            Component::Gearbox,
            Component::Bearing,
            // Power
            Component::HandCrank,
            Component::Motor,
            Component::Turbine,
            // Machines
            Component::PumpHead,
            Component::FanBlade,
            Component::Piston,
            // Structure
            Component::Casing,
            Component::PipePort,
            Component::WirePort,
            // Control
            Component::PressureSensor,
            Component::ContactSwitch,
            Component::Lever,
            Component::SignalWire,
        ]
    }

    /// Get display name
    pub fn name(&self) -> &'static str {
        match self {
            Component::Shaft => "Shaft",
            Component::Cogwheel => "Cogwheel",
            Component::LargeCog => "Large Cog",
            Component::Gearbox => "Gearbox",
            Component::Bearing => "Bearing",
            Component::HandCrank => "Hand Crank",
            Component::Motor => "Motor",
            Component::Turbine => "Turbine",
            Component::PumpHead => "Pump Head",
            Component::FanBlade => "Fan Blade",
            Component::Piston => "Piston",
            Component::Casing => "Casing",
            Component::PipePort => "Pipe Port",
            Component::WirePort => "Wire Port",
            Component::PressureSensor => "Pressure Sensor",
            Component::ContactSwitch => "Contact Switch",
            Component::Lever => "Lever",
            Component::SignalWire => "Signal Wire",
        }
    }

    /// Get category for UI grouping
    pub fn category(&self) -> &'static str {
        match self {
            Component::Shaft
            | Component::Cogwheel
            | Component::LargeCog
            | Component::Gearbox
            | Component::Bearing => "Kinetic",

            Component::HandCrank | Component::Motor | Component::Turbine => "Power",

            Component::PumpHead | Component::FanBlade | Component::Piston => "Machines",

            Component::Casing | Component::PipePort | Component::WirePort => "Structure",

            Component::PressureSensor
            | Component::ContactSwitch
            | Component::Lever
            | Component::SignalWire => "Control",
        }
    }

    /// Get display color
    pub fn color(&self) -> Color {
        match self {
            // Kinetic - metallic grays
            Component::Shaft => Color::srgb(0.6, 0.6, 0.65),
            Component::Cogwheel => Color::srgb(0.55, 0.55, 0.6),
            Component::LargeCog => Color::srgb(0.5, 0.5, 0.55),
            Component::Gearbox => Color::srgb(0.45, 0.45, 0.5),
            Component::Bearing => Color::srgb(0.7, 0.7, 0.75),

            // Power - copper/orange
            Component::HandCrank => Color::srgb(0.7, 0.5, 0.3),
            Component::Motor => Color::srgb(0.8, 0.5, 0.2),
            Component::Turbine => Color::srgb(0.6, 0.7, 0.8),

            // Machines - blue/teal
            Component::PumpHead => Color::srgb(0.3, 0.6, 0.7),
            Component::FanBlade => Color::srgb(0.4, 0.7, 0.6),
            Component::Piston => Color::srgb(0.5, 0.5, 0.6),

            // Structure - dark gray
            Component::Casing => Color::srgb(0.35, 0.35, 0.4),
            Component::PipePort => Color::srgb(0.6, 0.5, 0.3),
            Component::WirePort => Color::srgb(0.7, 0.3, 0.3),

            // Control - green/yellow
            Component::PressureSensor => Color::srgb(0.4, 0.7, 0.4),
            Component::ContactSwitch => Color::srgb(0.7, 0.7, 0.4),
            Component::Lever => Color::srgb(0.6, 0.5, 0.4),
            Component::SignalWire => Color::srgb(0.8, 0.2, 0.2),
        }
    }

    /// Get kinetic properties (if this is a kinetic component)
    pub fn kinetic_properties(&self, axis: RotationAxis) -> Option<KineticProperties> {
        match self {
            Component::Shaft => Some(KineticProperties {
                connection: ConnectionType::Axial,
                axis,
                ..default()
            }),

            Component::Cogwheel => Some(KineticProperties {
                connection: ConnectionType::Cog,
                axis,
                ..default()
            }),

            Component::LargeCog => Some(KineticProperties {
                connection: ConnectionType::LargeCog,
                axis,
                ..default()
            }),

            Component::Gearbox => Some(KineticProperties {
                connection: ConnectionType::Gearbox,
                axis,
                ..default()
            }),

            Component::Bearing => Some(KineticProperties {
                connection: ConnectionType::Bearing,
                axis,
                ..default()
            }),

            Component::HandCrank => Some(KineticProperties {
                connection: ConnectionType::Axial,
                axis,
                su_provided: 32.0,
                source_rpm: Some(16.0),
                ..default()
            }),

            Component::Motor => Some(KineticProperties {
                connection: ConnectionType::Axial,
                axis,
                su_provided: 256.0,
                source_rpm: Some(32.0),
                ..default()
            }),

            Component::Turbine => Some(KineticProperties {
                connection: ConnectionType::Axial,
                axis,
                su_provided: 128.0,
                source_rpm: Some(16.0), // Speed depends on flow
                ..default()
            }),

            Component::PumpHead => Some(KineticProperties {
                connection: ConnectionType::Axial,
                axis,
                su_consumed: 16.0,
                ..default()
            }),

            Component::FanBlade => Some(KineticProperties {
                connection: ConnectionType::Axial,
                axis,
                su_consumed: 8.0,
                ..default()
            }),

            Component::Piston => Some(KineticProperties {
                connection: ConnectionType::Axial,
                axis,
                su_consumed: 32.0,
                ..default()
            }),

            // Non-kinetic components
            _ => None,
        }
    }

    /// Whether this component is a kinetic component
    pub fn is_kinetic(&self) -> bool {
        self.kinetic_properties(RotationAxis::Y).is_some()
    }

    /// Whether this component is a power source
    pub fn is_power_source(&self) -> bool {
        matches!(self, Component::HandCrank | Component::Motor | Component::Turbine)
    }

    /// Whether this component is a machine (consumes power to do work)
    pub fn is_machine(&self) -> bool {
        matches!(self, Component::PumpHead | Component::FanBlade | Component::Piston)
    }

    /// SU provided by this component (if power source)
    pub fn su_provided(&self) -> StressUnits {
        match self {
            Component::HandCrank => 32.0,
            Component::Motor => 256.0,
            Component::Turbine => 128.0,
            _ => 0.0,
        }
    }

    /// SU consumed by this component (if machine)
    pub fn su_consumed(&self) -> StressUnits {
        match self {
            Component::PumpHead => 16.0,
            Component::FanBlade => 8.0,
            Component::Piston => 32.0,
            _ => 0.0,
        }
    }

    /// Base RPM for power sources
    pub fn base_rpm(&self) -> RPM {
        match self {
            Component::HandCrank => 16.0,
            Component::Motor => 32.0,
            Component::Turbine => 16.0,
            _ => 0.0,
        }
    }

    /// Description for UI
    pub fn description(&self) -> &'static str {
        match self {
            Component::Shaft => "Transfers rotation along its axis",
            Component::Cogwheel => "Meshes with adjacent cogwheels",
            Component::LargeCog => "2x speed change with small cogs",
            Component::Gearbox => "Changes rotation axis by 90°",
            Component::Bearing => "Free rotation point, attach contraptions",
            Component::HandCrank => "Manual power: 32 SU @ 16 RPM",
            Component::Motor => "Electric power: 256 SU @ 32 RPM",
            Component::Turbine => "Fluid-powered: 128 SU @ 16 RPM",
            Component::PumpHead => "Moves fluid: 16 SU",
            Component::FanBlade => "Moves gas: 8 SU",
            Component::Piston => "Linear motion: 32 SU",
            Component::Casing => "Structural housing",
            Component::PipePort => "Connects to ship pipes",
            Component::WirePort => "Connects to ship power",
            Component::PressureSensor => "Detects gas pressure",
            Component::ContactSwitch => "Physical contact trigger",
            Component::Lever => "Manual on/off toggle",
            Component::SignalWire => "Carries control signals",
        }
    }
}

/// A placed component in the item builder grid
#[derive(Clone, Copy, Debug)]
pub struct PlacedComponent {
    pub component: Component,
    pub axis: RotationAxis,
    /// Orientation around the axis (0-3, 90° increments)
    pub rotation: u8,
}

impl PlacedComponent {
    pub fn new(component: Component) -> Self {
        Self {
            component,
            axis: RotationAxis::Y,
            rotation: 0,
        }
    }

    pub fn with_axis(mut self, axis: RotationAxis) -> Self {
        self.axis = axis;
        self
    }

    pub fn with_rotation(mut self, rotation: u8) -> Self {
        self.rotation = rotation % 4;
        self
    }

    /// Rotate around the current axis
    pub fn rotate(&mut self) {
        self.rotation = (self.rotation + 1) % 4;
    }

    /// Cycle to next axis
    pub fn cycle_axis(&mut self) {
        self.axis = match self.axis {
            RotationAxis::X => RotationAxis::Y,
            RotationAxis::Y => RotationAxis::Z,
            RotationAxis::Z => RotationAxis::X,
        };
    }

    /// Get kinetic properties for this placed component
    pub fn kinetic_properties(&self) -> Option<KineticProperties> {
        self.component.kinetic_properties(self.axis)
    }
}

impl Default for PlacedComponent {
    fn default() -> Self {
        Self::new(Component::Shaft)
    }
}

fn default() -> KineticProperties {
    KineticProperties::default()
}
