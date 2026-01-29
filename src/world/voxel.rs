use bevy::prelude::*;

/// Size of a ship-building voxel in world units
pub const VOXEL_SIZE: f32 = 0.25;

/// Size of an item-crafting voxel (4x finer)
pub const ITEM_VOXEL_SIZE: f32 = 0.0625;

/// Size of a gas simulation cell in world units (now 1:1 with ship voxels)
pub const GAS_CELL_SIZE: f32 = 0.25;

/// Number of ship voxels per gas cell (per axis) - now 1:1
pub const VOXELS_PER_GAS_CELL: u32 = 1;

/// A single voxel in the world
#[derive(Clone, Copy, Debug)]
pub struct Voxel {
    pub block_type: BlockType,
    pub orientation: Orientation,
    pub damage: f32,
    pub network_id: Option<u32>,
}

impl Voxel {
    pub fn new(block_type: BlockType) -> Self {
        Self {
            block_type,
            orientation: Orientation::default(),
            damage: 0.0,
            network_id: None,
        }
    }

    pub fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }
}

/// Types of blocks that can be placed
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum BlockType {
    // Structural
    #[default]
    Hull,
    HullReinforced,
    Glass,
    Floor,

    // Functional
    Pipe,
    Wire,
    Vent,

    // Machines (occupy multiple voxels but stored as single type)
    OxygenGenerator,
    PowerGenerator,
    Pump,
    Tank,

    // Decorative
    Light,
    Terminal,

    // Workstations
    ItemFabricator,
    ShopKiosk,

    // Life Support Machines
    OxygenatorMachine,
    CO2Scrubber,

    // Display
    Monitor,

    // Doors
    DoorClosed,
    DoorOpen,
    HangarDoorClosed,
    HangarDoorOpen,
}

impl BlockType {
    /// Get all placeable block types for the builder
    pub fn all_placeable() -> &'static [BlockType] {
        &[
            // Structural
            BlockType::Hull,
            BlockType::HullReinforced,
            BlockType::Glass,
            BlockType::Floor,
            // Utilities
            BlockType::Pipe,
            BlockType::Wire,
            BlockType::Vent,
            BlockType::Light,
            // Doors
            BlockType::DoorClosed,
            BlockType::HangarDoorClosed,
            // Control
            BlockType::Terminal,
            BlockType::Monitor,
        ]
    }

    /// Get the display name for this block type
    pub fn name(&self) -> &'static str {
        match self {
            BlockType::Hull => "Hull",
            BlockType::HullReinforced => "Reinforced Hull",
            BlockType::Glass => "Glass",
            BlockType::Floor => "Floor",
            BlockType::Pipe => "Pipe",
            BlockType::Wire => "Wire",
            BlockType::Vent => "Vent",
            BlockType::OxygenGenerator => "O2 Generator",
            BlockType::PowerGenerator => "Power Generator",
            BlockType::Pump => "Pump",
            BlockType::Tank => "Tank",
            BlockType::Light => "Light",
            BlockType::Terminal => "Terminal",
            BlockType::ItemFabricator => "Item Fabricator",
            BlockType::ShopKiosk => "Shop Kiosk",
            BlockType::OxygenatorMachine => "Oxygenator",
            BlockType::CO2Scrubber => "CO2 Scrubber",
            BlockType::Monitor => "Monitor",
            BlockType::DoorClosed => "Door (Closed)",
            BlockType::DoorOpen => "Door (Open)",
            BlockType::HangarDoorClosed => "Hangar Door (Closed)",
            BlockType::HangarDoorOpen => "Hangar Door (Open)",
        }
    }

    /// Get the color for this block type
    pub fn color(&self) -> Color {
        match self {
            BlockType::Hull => Color::srgb(0.5, 0.5, 0.55),
            BlockType::HullReinforced => Color::srgb(0.4, 0.4, 0.5),
            BlockType::Glass => Color::srgba(0.6, 0.8, 1.0, 0.3),
            BlockType::Floor => Color::srgb(0.3, 0.3, 0.35),
            BlockType::Pipe => Color::srgb(0.7, 0.5, 0.2),
            BlockType::Wire => Color::srgb(0.8, 0.2, 0.2),
            BlockType::Vent => Color::srgb(0.4, 0.6, 0.4),
            BlockType::OxygenGenerator => Color::srgb(0.2, 0.6, 0.8),
            BlockType::PowerGenerator => Color::srgb(0.8, 0.8, 0.2),
            BlockType::Pump => Color::srgb(0.3, 0.5, 0.7),
            BlockType::Tank => Color::srgb(0.5, 0.5, 0.6),
            BlockType::Light => Color::srgb(1.0, 1.0, 0.8),
            BlockType::Terminal => Color::srgb(0.2, 0.3, 0.4),
            BlockType::ItemFabricator => Color::srgb(0.3, 0.5, 0.6),
            BlockType::ShopKiosk => Color::srgb(0.2, 0.6, 0.3),
            BlockType::OxygenatorMachine => Color::srgb(0.2, 0.7, 0.9),
            BlockType::CO2Scrubber => Color::srgb(0.6, 0.8, 0.3),
            BlockType::Monitor => Color::srgb(0.1, 0.1, 0.15),
            BlockType::DoorClosed => Color::srgb(0.6, 0.4, 0.2),
            BlockType::DoorOpen => Color::srgba(0.6, 0.4, 0.2, 0.3),
            BlockType::HangarDoorClosed => Color::srgb(0.5, 0.5, 0.6),
            BlockType::HangarDoorOpen => Color::srgba(0.5, 0.5, 0.6, 0.1),
        }
    }

    /// Whether this block type is transparent
    pub fn is_transparent(&self) -> bool {
        matches!(self, BlockType::Glass)
    }

    /// Whether this block blocks gas flow
    pub fn blocks_gas(&self) -> bool {
        !matches!(self,
            BlockType::Vent |
            BlockType::Glass |
            BlockType::DoorOpen |
            BlockType::HangarDoorOpen
        )
    }

    /// Whether this block is a door that can be toggled
    pub fn is_door(&self) -> bool {
        matches!(self,
            BlockType::DoorClosed |
            BlockType::DoorOpen |
            BlockType::HangarDoorClosed |
            BlockType::HangarDoorOpen
        )
    }

    /// Get the toggled state of a door
    pub fn toggle_door(&self) -> BlockType {
        match self {
            BlockType::DoorClosed => BlockType::DoorOpen,
            BlockType::DoorOpen => BlockType::DoorClosed,
            BlockType::HangarDoorClosed => BlockType::HangarDoorOpen,
            BlockType::HangarDoorOpen => BlockType::HangarDoorClosed,
            other => *other,
        }
    }

    /// Mass of this block type in kg
    pub fn mass(&self) -> f32 {
        match self {
            BlockType::Hull => 10.0,
            BlockType::HullReinforced => 20.0,
            BlockType::Glass => 5.0,
            BlockType::Floor => 8.0,
            BlockType::Pipe => 3.0,
            BlockType::Wire => 0.5,
            BlockType::Vent => 2.0,
            BlockType::OxygenGenerator => 50.0,
            BlockType::PowerGenerator => 100.0,
            BlockType::Pump => 30.0,
            BlockType::Tank => 40.0,
            BlockType::Light => 1.0,
            BlockType::Terminal => 15.0,
            BlockType::ItemFabricator => 200.0,
            BlockType::ShopKiosk => 50.0,
            BlockType::OxygenatorMachine => 80.0,
            BlockType::CO2Scrubber => 60.0,
            BlockType::Monitor => 10.0,
            BlockType::DoorClosed => 25.0,
            BlockType::DoorOpen => 25.0,
            BlockType::HangarDoorClosed => 100.0,
            BlockType::HangarDoorOpen => 100.0,
        }
    }

    /// Whether this block is interactable
    pub fn is_interactable(&self) -> bool {
        matches!(
            self,
            BlockType::Terminal |
            BlockType::ItemFabricator |
            BlockType::ShopKiosk |
            BlockType::DoorClosed |
            BlockType::DoorOpen |
            BlockType::HangarDoorClosed |
            BlockType::HangarDoorOpen
        )
    }
}

/// Block orientation (24 possible orientations for a cube)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Orientation(pub u8);

impl Orientation {
    pub const IDENTITY: Self = Self(0);

    /// Get the next rotation around the Y axis
    pub fn rotate_y(&self) -> Self {
        Self((self.0 + 1) % 4)
    }

    /// Get the quaternion for this orientation
    pub fn to_quat(&self) -> Quat {
        // For now, just Y-axis rotations (90 degree increments)
        Quat::from_rotation_y((self.0 as f32) * std::f32::consts::FRAC_PI_2)
    }
}
