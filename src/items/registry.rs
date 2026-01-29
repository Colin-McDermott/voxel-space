//! Item registry for imported items
//!
//! Combines voxel data, ports, movable groups, and inferred type into
//! a complete item definition ready for placement.

use bevy::prelude::*;
use std::path::PathBuf;

use super::inference::{infer_item_type, InferredItemType};
use super::movable::{load_sidecar, MovableGroup};
use super::ports::Port;
use crate::machines::vox_items::{VoxItemRegistry, VoxelData};

/// Complete definition of an imported item
#[derive(Clone, Debug)]
pub struct ImportedItemDef {
    /// Unique identifier (typically the filename without extension)
    pub id: String,
    /// Display name
    pub name: String,
    /// Size in voxels
    pub size: UVec3,
    /// All voxel data
    pub voxels: Vec<VoxelData>,
    /// Color palette
    pub palette: Vec<Color>,
    /// Detected ports from reserved palette indices
    pub ports: Vec<Port>,
    /// Movable groups from JSON sidecar
    pub movable_groups: Vec<MovableGroup>,
    /// Inferred item type based on ports and materials
    pub inferred_type: InferredItemType,
    /// Path to the original .vox file
    pub source_path: Option<PathBuf>,
}

impl ImportedItemDef {
    /// Get voxels that are NOT part of any movable group (static mesh)
    pub fn static_voxels(&self) -> Vec<&VoxelData> {
        if self.movable_groups.is_empty() {
            return self.voxels.iter().collect();
        }

        self.voxels
            .iter()
            .enumerate()
            .filter(|(i, v)| !self.is_voxel_movable(*i, v))
            .map(|(_, v)| v)
            .collect()
    }

    /// Check if a voxel belongs to any movable group
    fn is_voxel_movable(&self, index: usize, voxel: &VoxelData) -> bool {
        for group in &self.movable_groups {
            match &group.voxel_indices {
                super::movable::VoxelSelection::Indices(indices) => {
                    if indices.contains(&index) {
                        return true;
                    }
                }
                super::movable::VoxelSelection::ColorRange { start, end } => {
                    if voxel.color_index >= *start && voxel.color_index <= *end {
                        return true;
                    }
                }
                super::movable::VoxelSelection::Auto => {
                    // Auto not handled here
                }
            }
        }
        false
    }

    /// Get voxels that belong to a specific movable group
    pub fn movable_voxels(&self, group: &MovableGroup) -> Vec<&VoxelData> {
        match &group.voxel_indices {
            super::movable::VoxelSelection::Indices(indices) => indices
                .iter()
                .filter_map(|&i| self.voxels.get(i))
                .collect(),
            super::movable::VoxelSelection::ColorRange { start, end } => self
                .voxels
                .iter()
                .filter(|v| v.color_index >= *start && v.color_index <= *end)
                .collect(),
            super::movable::VoxelSelection::Auto => {
                // For auto, we'd need more sophisticated detection
                // For now, return empty - users should specify indices
                vec![]
            }
        }
    }

    /// Check if this item has any ports of the given type
    pub fn has_port_type(&self, port_type: super::ports::PortType) -> bool {
        self.ports.iter().any(|p| p.port_type == port_type)
    }

    /// Get all ports of a specific type
    pub fn ports_of_type(&self, port_type: super::ports::PortType) -> Vec<&Port> {
        self.ports
            .iter()
            .filter(|p| p.port_type == port_type)
            .collect()
    }
}

/// Registry of all imported item definitions
#[derive(Resource, Default)]
pub struct ImportedItemRegistry {
    /// All loaded item definitions
    pub items: Vec<ImportedItemDef>,
}

impl ImportedItemRegistry {
    /// Find an item by ID
    pub fn get(&self, id: &str) -> Option<&ImportedItemDef> {
        self.items.iter().find(|item| item.id == id)
    }

    /// Get all item IDs
    pub fn item_ids(&self) -> Vec<&str> {
        self.items.iter().map(|i| i.id.as_str()).collect()
    }

    /// Get items that can accept data input (doors, displays, etc.)
    pub fn data_receivers(&self) -> Vec<&ImportedItemDef> {
        self.items
            .iter()
            .filter(|i| i.has_port_type(super::ports::PortType::DataIn))
            .collect()
    }

    /// Get items that can send data output (buttons, sensors, etc.)
    pub fn data_senders(&self) -> Vec<&ImportedItemDef> {
        self.items
            .iter()
            .filter(|i| i.has_port_type(super::ports::PortType::DataOut))
            .collect()
    }
}

/// System to process loaded VOX items into ImportedItemDef
pub fn process_loaded_vox_items(
    vox_registry: Res<VoxItemRegistry>,
    mut imported_registry: ResMut<ImportedItemRegistry>,
) {
    info!("Processing {} VOX items into imported item definitions", vox_registry.items.len());

    for vox_item in &vox_registry.items {
        // Try to load sidecar JSON
        let sidecar_path = PathBuf::from(format!("assets/items/{}.vox", vox_item.name));
        let sidecar = load_sidecar(&sidecar_path);

        let movable_groups = sidecar
            .as_ref()
            .map(|s| s.movable_groups.clone())
            .unwrap_or_default();

        // Infer the item type
        let inferred_type = infer_item_type(
            &vox_item.ports,
            &vox_item.palette,
            &vox_item.voxels,
            &movable_groups,
        );

        let def = ImportedItemDef {
            id: vox_item.name.clone(),
            name: format_item_name(&vox_item.name),
            size: vox_item.size,
            voxels: vox_item.voxels.clone(),
            palette: vox_item.palette.clone(),
            ports: vox_item.ports.clone(),
            movable_groups,
            inferred_type: inferred_type.clone(),
            source_path: Some(sidecar_path),
        };

        info!(
            "  Processed '{}': {:?} with {} ports, {} movable groups",
            def.id,
            inferred_type,
            def.ports.len(),
            def.movable_groups.len()
        );

        imported_registry.items.push(def);
    }

    info!(
        "Imported item registry now has {} items",
        imported_registry.items.len()
    );
}

/// Convert a snake_case or kebab-case filename to a display name
fn format_item_name(id: &str) -> String {
    id.replace('_', " ")
        .replace('-', " ")
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().chain(chars).collect(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_item_name() {
        assert_eq!(format_item_name("simple_door"), "Simple Door");
        assert_eq!(format_item_name("battery-pack"), "Battery Pack");
        assert_eq!(format_item_name("monitor"), "Monitor");
    }
}
