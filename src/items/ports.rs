//! Port detection system for imported items
//!
//! Ports are identified by reserved palette indices (250-255) in .vox files.
//! The port direction is automatically detected based on the exposed face of the port voxel.

use bevy::prelude::*;

/// Port types identified by palette index
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PortType {
    /// Receives control signals (palette index 250, Cyan #00FFFF)
    DataIn,
    /// Sends control signals (palette index 251, Blue #0000FF)
    DataOut,
    /// Receives power (palette index 252, Red #FF0000)
    PowerIn,
    /// Provides power (palette index 253, Orange #FF8000)
    PowerOut,
    /// Fluid/gas input (palette index 254, Brown #804000)
    PipeIn,
    /// Fluid/gas output (palette index 255, Green #00FF00)
    PipeOut,
}

impl PortType {
    /// Convert palette index to port type
    ///
    /// Note: MagicaVoxel uses 1-based color indices, but dot_vox converts to 0-based.
    /// So when a user sets color index 250 in MagicaVoxel, it loads as 249 here.
    /// We detect indices 249-254 which correspond to MagicaVoxel colors 250-255.
    pub fn from_palette_index(index: u8) -> Option<Self> {
        match index {
            249 => Some(PortType::DataIn),   // MagicaVoxel color 250
            250 => Some(PortType::DataOut),  // MagicaVoxel color 251
            251 => Some(PortType::PowerIn),  // MagicaVoxel color 252
            252 => Some(PortType::PowerOut), // MagicaVoxel color 253
            253 => Some(PortType::PipeIn),   // MagicaVoxel color 254
            254 => Some(PortType::PipeOut),  // MagicaVoxel color 255
            _ => None,
        }
    }

    /// Get the expected color for this port type (for validation/display)
    pub fn expected_color(&self) -> Color {
        match self {
            PortType::DataIn => Color::srgb(0.0, 1.0, 1.0),   // Cyan
            PortType::DataOut => Color::srgb(0.0, 0.0, 1.0),  // Blue
            PortType::PowerIn => Color::srgb(1.0, 0.0, 0.0),  // Red
            PortType::PowerOut => Color::srgb(1.0, 0.5, 0.0), // Orange
            PortType::PipeIn => Color::srgb(0.5, 0.25, 0.0),  // Brown
            PortType::PipeOut => Color::srgb(0.0, 1.0, 0.0),  // Green
        }
    }

    /// Check if this port can connect to another port type
    pub fn can_connect_to(&self, other: &PortType) -> bool {
        matches!(
            (self, other),
            (PortType::DataOut, PortType::DataIn)
                | (PortType::DataIn, PortType::DataOut)
                | (PortType::PowerOut, PortType::PowerIn)
                | (PortType::PowerIn, PortType::PowerOut)
                | (PortType::PipeOut, PortType::PipeIn)
                | (PortType::PipeIn, PortType::PipeOut)
        )
    }

    /// Returns true if this is an output port
    pub fn is_output(&self) -> bool {
        matches!(
            self,
            PortType::DataOut | PortType::PowerOut | PortType::PipeOut
        )
    }

    /// Returns true if this is an input port
    pub fn is_input(&self) -> bool {
        matches!(self, PortType::DataIn | PortType::PowerIn | PortType::PipeIn)
    }
}

/// A detected port on an item
#[derive(Clone, Debug)]
pub struct Port {
    /// Type of the port
    pub port_type: PortType,
    /// Position within the item's voxel grid
    pub local_position: IVec3,
    /// Direction the port faces (exposed face normal)
    pub direction: IVec3,
}

impl Port {
    /// Get the world position of this port given the item's transform
    pub fn world_position(&self, item_transform: &GlobalTransform, voxel_size: f32) -> Vec3 {
        let local = self.local_position.as_vec3() * voxel_size;
        item_transform.transform_point(local)
    }

    /// Get the world direction of this port given the item's transform
    pub fn world_direction(&self, item_transform: &GlobalTransform) -> Vec3 {
        item_transform.affine().matrix3 * self.direction.as_vec3()
    }
}

/// Reserved palette indices for ports (as loaded by dot_vox, which converts to 0-based)
/// In MagicaVoxel, users should use colors 250-255.
pub const PORT_PALETTE_START: u8 = 249;
pub const PORT_PALETTE_END: u8 = 254;

/// Check if a palette index is reserved for ports
pub fn is_port_index(index: u8) -> bool {
    index >= PORT_PALETTE_START && index <= PORT_PALETTE_END
}
