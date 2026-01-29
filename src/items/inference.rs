//! Type inference for imported items
//!
//! Analyzes ports and materials to determine what an item is and how it behaves.
//! A battery IS a battery because it has energy-storage material + power-out port,
//! not because you labeled it "battery."

use bevy::prelude::*;

use super::movable::MovableGroup;
use super::ports::{Port, PortType};
use crate::machines::vox_items::VoxelData;

/// Inferred item type based on ports and materials
#[derive(Clone, Debug, Default)]
pub enum InferredItemType {
    /// Item with DataIn + movable voxels - responds to control signals
    Door,
    /// Item with DataOut - sends control signals when activated
    Button,
    /// Item with DataOut + detects environment (pressure, etc.)
    Sensor,
    /// PowerOut + energy material + no PowerIn
    Battery {
        /// Estimated capacity in watt-hours based on energy voxel count
        capacity_wh: f32,
    },
    /// PowerIn + PowerOut - transforms power
    Generator,
    /// PipeIn + PipeOut - moves fluids
    Pump,
    /// PipeIn + PipeOut with valve-like behavior
    Valve,
    /// DataIn + emissive/screen material
    Display,
    /// Has light-emitting voxels
    Light,
    /// No ports - purely visual item
    Decoration,
    /// Has ports but doesn't match known patterns
    #[default]
    Unknown,
}

impl InferredItemType {
    /// Get a human-readable description of this type
    pub fn description(&self) -> &'static str {
        match self {
            InferredItemType::Door => "Door/Actuator - responds to data signals",
            InferredItemType::Button => "Button - sends data signal when pressed",
            InferredItemType::Sensor => "Sensor - detects environment conditions",
            InferredItemType::Battery { .. } => "Battery - stores and provides power",
            InferredItemType::Generator => "Generator - produces power",
            InferredItemType::Pump => "Pump - moves fluids through pipes",
            InferredItemType::Valve => "Valve - controls fluid flow",
            InferredItemType::Display => "Display - shows information",
            InferredItemType::Light => "Light - emits light",
            InferredItemType::Decoration => "Decoration - visual only",
            InferredItemType::Unknown => "Unknown - has ports but no recognized pattern",
        }
    }
}

/// Material characteristics that can be detected from palette colors
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialHint {
    /// Cyan/blue glowing - energy storage
    Energy,
    /// Bright emissive colors - light/screen
    Emissive,
    /// Gray metallic - conductive/structural
    Metallic,
    /// Transparent/glass-like
    Transparent,
}

/// Infer the item type from its ports, palette, and voxels
pub fn infer_item_type(
    ports: &[Port],
    palette: &[Color],
    voxels: &[VoxelData],
    movable_groups: &[MovableGroup],
) -> InferredItemType {
    // Analyze port configuration
    let has_data_in = ports.iter().any(|p| p.port_type == PortType::DataIn);
    let has_data_out = ports.iter().any(|p| p.port_type == PortType::DataOut);
    let has_power_in = ports.iter().any(|p| p.port_type == PortType::PowerIn);
    let has_power_out = ports.iter().any(|p| p.port_type == PortType::PowerOut);
    let has_pipe_in = ports.iter().any(|p| p.port_type == PortType::PipeIn);
    let has_pipe_out = ports.iter().any(|p| p.port_type == PortType::PipeOut);

    // Check material characteristics
    let has_energy_material = has_material_hint(palette, voxels, MaterialHint::Energy);
    let has_emissive_material = has_material_hint(palette, voxels, MaterialHint::Emissive);

    // Battery: PowerOut + energy material + no PowerIn
    if has_power_out && has_energy_material && !has_power_in {
        let energy_voxel_count = count_material_voxels(palette, voxels, MaterialHint::Energy);
        return InferredItemType::Battery {
            capacity_wh: energy_voxel_count as f32 * 100.0,
        };
    }

    // Generator: PowerIn + PowerOut (or just PowerOut with mechanical parts)
    if has_power_in && has_power_out {
        return InferredItemType::Generator;
    }

    // Door/Actuator: DataIn + movable voxels (checked before Display)
    if has_data_in && !movable_groups.is_empty() {
        return InferredItemType::Door;
    }

    // Display: DataIn + emissive material (like a screen, but no movable parts)
    if has_data_in && has_emissive_material {
        return InferredItemType::Display;
    }

    // Button: DataOut only (user-activated)
    if has_data_out && !has_data_in && ports.len() == 1 {
        return InferredItemType::Button;
    }

    // Sensor: DataOut (environment-activated)
    if has_data_out && !has_data_in {
        return InferredItemType::Sensor;
    }

    // Pump: PipeIn + PipeOut + some form of power or mechanical indication
    if has_pipe_in && has_pipe_out {
        return InferredItemType::Pump;
    }

    // Light: Emissive material but no data ports
    if has_emissive_material && !has_data_in && !has_data_out {
        return InferredItemType::Light;
    }

    // No ports = decoration
    if ports.is_empty() {
        return InferredItemType::Decoration;
    }

    InferredItemType::Unknown
}

/// Check if the item has voxels with a particular material hint
fn has_material_hint(palette: &[Color], voxels: &[VoxelData], hint: MaterialHint) -> bool {
    voxels.iter().any(|v| {
        if let Some(color) = palette.get(v.color_index as usize) {
            matches_material_hint(color, hint)
        } else {
            false
        }
    })
}

/// Count voxels with a particular material hint
fn count_material_voxels(palette: &[Color], voxels: &[VoxelData], hint: MaterialHint) -> usize {
    voxels
        .iter()
        .filter(|v| {
            if let Some(color) = palette.get(v.color_index as usize) {
                matches_material_hint(color, hint)
            } else {
                false
            }
        })
        .count()
}

/// Check if a color matches a material hint
fn matches_material_hint(color: &Color, hint: MaterialHint) -> bool {
    let srgba = color.to_srgba();
    let r = srgba.red;
    let g = srgba.green;
    let b = srgba.blue;

    match hint {
        MaterialHint::Energy => {
            // Cyan/blue colors with high saturation
            (b > 0.7 && g > 0.5 && r < 0.3) || // Cyan-ish
            (b > 0.7 && r < 0.3 && g < 0.5)    // Blue
        }
        MaterialHint::Emissive => {
            // Bright, saturated colors (high value, high saturation)
            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            let saturation = if max > 0.0 { (max - min) / max } else { 0.0 };
            max > 0.8 && saturation > 0.5
        }
        MaterialHint::Metallic => {
            // Gray colors with low saturation
            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            let diff = max - min;
            diff < 0.15 && max > 0.3 && max < 0.8
        }
        MaterialHint::Transparent => {
            // Low alpha or very bright with low saturation
            let alpha = srgba.alpha;
            alpha < 0.9
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decoration_inference() {
        let ports = vec![];
        let palette = vec![Color::srgb(0.5, 0.5, 0.5)];
        let voxels = vec![VoxelData {
            position: UVec3::ZERO,
            color_index: 0,
        }];
        let movable = vec![];

        let inferred = infer_item_type(&ports, &palette, &voxels, &movable);
        assert!(matches!(inferred, InferredItemType::Decoration));
    }

    #[test]
    fn test_button_inference() {
        let ports = vec![Port {
            port_type: PortType::DataOut,
            local_position: IVec3::ZERO,
            direction: IVec3::Y,
        }];
        let palette = vec![Color::srgb(0.5, 0.5, 0.5)];
        let voxels = vec![VoxelData {
            position: UVec3::ZERO,
            color_index: 0,
        }];
        let movable = vec![];

        let inferred = infer_item_type(&ports, &palette, &voxels, &movable);
        assert!(matches!(inferred, InferredItemType::Button));
    }
}
