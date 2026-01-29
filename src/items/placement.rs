//! Item placement and spawning
//!
//! Spawns imported items in the world with proper mesh setup for
//! static and movable parts.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::collections::HashMap;

use super::movable::{MovableGroup, MovableGroupLink, MovableGroupState, VoxelSelection};
use super::ports::is_port_index;
use super::registry::ImportedItemDef;
use crate::machines::vox_items::VoxelData;

/// Component for placed imported items
#[derive(Component)]
pub struct PlacedImportedItem {
    /// ID of the item definition
    pub item_id: String,
    /// Current state of data inputs (port index -> value 0.0-1.0)
    pub data_inputs: HashMap<usize, f32>,
    /// Current state of data outputs (port index -> value 0.0-1.0)
    pub data_outputs: HashMap<usize, f32>,
}

impl PlacedImportedItem {
    /// Get the value of a data input port
    pub fn get_data_input(&self, port_index: usize) -> f32 {
        self.data_inputs.get(&port_index).copied().unwrap_or(0.0)
    }

    /// Set the value of a data output port
    pub fn set_data_output(&mut self, port_index: usize, value: f32) {
        self.data_outputs.insert(port_index, value.clamp(0.0, 1.0));
    }

    /// Check if any data input is active (> 0.5)
    pub fn any_data_input_active(&self) -> bool {
        self.data_inputs.values().any(|&v| v > 0.5)
    }
}

/// Default voxel size for items (matches item builder)
pub const ITEM_VOXEL_SIZE: f32 = 0.0625;

/// Spawn an imported item at the given position
pub fn spawn_imported_item(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    def: &ImportedItemDef,
    position: Vec3,
    rotation: Quat,
) -> Entity {
    let voxel_size = ITEM_VOXEL_SIZE;

    // Determine which voxels go into static mesh vs movable groups
    let movable_indices: std::collections::HashSet<usize> = def
        .movable_groups
        .iter()
        .flat_map(|g| get_movable_indices(g, &def.voxels, &def.palette))
        .collect();

    // Build static mesh (all voxels not in movable groups)
    let static_voxels: Vec<&VoxelData> = def
        .voxels
        .iter()
        .enumerate()
        .filter(|(i, _)| !movable_indices.contains(i))
        .map(|(_, v)| v)
        .collect();

    let static_mesh = build_item_mesh(&static_voxels, &def.palette, voxel_size);
    let mesh_handle = meshes.add(static_mesh);

    let material = StandardMaterial {
        base_color: Color::WHITE,
        ..default()
    };
    let material_handle = materials.add(material);

    // Calculate center offset for proper positioning
    let center_offset = Vec3::new(
        def.size.x as f32 * voxel_size / 2.0,
        0.0,
        def.size.z as f32 * voxel_size / 2.0,
    );

    // Spawn parent entity with static mesh
    let parent = commands
        .spawn((
            Mesh3d(mesh_handle),
            MeshMaterial3d(material_handle.clone()),
            Transform::from_translation(position - center_offset).with_rotation(rotation),
            PlacedImportedItem {
                item_id: def.id.clone(),
                data_inputs: HashMap::new(),
                data_outputs: HashMap::new(),
            },
        ))
        .id();

    // Spawn child entities for each movable group
    for group in &def.movable_groups {
        let group_indices = get_movable_indices(group, &def.voxels, &def.palette);
        let group_voxels: Vec<&VoxelData> = group_indices
            .iter()
            .filter_map(|&i| def.voxels.get(i))
            .collect();

        if group_voxels.is_empty() {
            warn!(
                "Movable group '{}' has no voxels in item '{}'",
                group.id, def.id
            );
            continue;
        }

        let group_mesh = build_item_mesh(&group_voxels, &def.palette, voxel_size);
        let group_mesh_handle = meshes.add(group_mesh);

        let state = MovableGroupState::from_definition(group, voxel_size);

        commands.entity(parent).with_children(|parent_commands| {
            parent_commands.spawn((
                Mesh3d(group_mesh_handle),
                MeshMaterial3d(material_handle.clone()),
                Transform::default(),
                state,
                MovableGroupLink {
                    group_id: group.id.clone(),
                    parent_item: parent,
                },
            ));
        });
    }

    parent
}

/// Get the voxel indices for a movable group
fn get_movable_indices(
    group: &MovableGroup,
    voxels: &[VoxelData],
    _palette: &[Color],
) -> Vec<usize> {
    match &group.voxel_indices {
        VoxelSelection::Indices(indices) => indices.clone(),
        VoxelSelection::ColorRange { start, end } => voxels
            .iter()
            .enumerate()
            .filter(|(_, v)| v.color_index >= *start && v.color_index <= *end)
            .map(|(i, _)| i)
            .collect(),
        VoxelSelection::Auto => {
            // Auto-detection: could use connected component analysis
            // For now, this requires explicit indices
            warn!(
                "Auto voxel selection not yet implemented for group '{}'",
                group.id
            );
            vec![]
        }
    }
}

/// Build a mesh from a subset of voxels
fn build_item_mesh(voxels: &[&VoxelData], palette: &[Color], voxel_size: f32) -> Mesh {
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // Build occupied set for culling
    let occupied: std::collections::HashSet<UVec3> = voxels.iter().map(|v| v.position).collect();

    let is_occupied = |pos: IVec3| -> bool {
        if pos.x < 0 || pos.y < 0 || pos.z < 0 {
            return false;
        }
        occupied.contains(&pos.as_uvec3())
    };

    for voxel in voxels {
        // Skip port voxels in the visual mesh (they're connection points, not visible)
        if is_port_index(voxel.color_index) {
            continue;
        }

        let x = voxel.position.x as i32;
        let y = voxel.position.y as i32;
        let z = voxel.position.z as i32;

        let color = palette
            .get(voxel.color_index as usize)
            .copied()
            .unwrap_or(Color::srgb(1.0, 0.0, 1.0));
        let color_arr = color.to_linear().to_f32_array();

        let fx = x as f32 * voxel_size;
        let fy = y as f32 * voxel_size;
        let fz = z as f32 * voxel_size;
        let s = voxel_size;

        // Define faces: (normal, vertices, neighbor offset)
        let faces: [([f32; 3], [[f32; 3]; 4], IVec3); 6] = [
            (
                [1.0, 0.0, 0.0],
                [
                    [fx + s, fy, fz],
                    [fx + s, fy + s, fz],
                    [fx + s, fy + s, fz + s],
                    [fx + s, fy, fz + s],
                ],
                IVec3::new(1, 0, 0),
            ),
            (
                [-1.0, 0.0, 0.0],
                [
                    [fx, fy, fz + s],
                    [fx, fy + s, fz + s],
                    [fx, fy + s, fz],
                    [fx, fy, fz],
                ],
                IVec3::new(-1, 0, 0),
            ),
            (
                [0.0, 1.0, 0.0],
                [
                    [fx, fy + s, fz],
                    [fx, fy + s, fz + s],
                    [fx + s, fy + s, fz + s],
                    [fx + s, fy + s, fz],
                ],
                IVec3::new(0, 1, 0),
            ),
            (
                [0.0, -1.0, 0.0],
                [
                    [fx, fy, fz + s],
                    [fx, fy, fz],
                    [fx + s, fy, fz],
                    [fx + s, fy, fz + s],
                ],
                IVec3::new(0, -1, 0),
            ),
            (
                [0.0, 0.0, 1.0],
                [
                    [fx, fy, fz + s],
                    [fx + s, fy, fz + s],
                    [fx + s, fy + s, fz + s],
                    [fx, fy + s, fz + s],
                ],
                IVec3::new(0, 0, 1),
            ),
            (
                [0.0, 0.0, -1.0],
                [
                    [fx + s, fy, fz],
                    [fx, fy, fz],
                    [fx, fy + s, fz],
                    [fx + s, fy + s, fz],
                ],
                IVec3::new(0, 0, -1),
            ),
        ];

        for (normal, verts, offset) in faces {
            let neighbor = IVec3::new(x, y, z) + offset;
            if !is_occupied(neighbor) {
                let base = vertices.len() as u32;
                for v in verts {
                    vertices.push(v);
                    normals.push(normal);
                    colors.push(color_arr);
                }
                indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// System to update movable group targets based on data inputs
pub fn update_item_state_from_data_inputs(
    items: Query<(&PlacedImportedItem, &Children)>,
    mut movable_groups: Query<&mut MovableGroupState>,
) {
    for (item, children) in &items {
        // Check if any data input is active
        let active = item.any_data_input_active();
        let target = if active { 1.0 } else { 0.0 };

        // Update all movable groups for this item
        for &child in children.iter() {
            if let Ok(mut state) = movable_groups.get_mut(child) {
                state.target = target;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_placed_item_data_input() {
        let mut item = PlacedImportedItem {
            item_id: "test".to_string(),
            data_inputs: HashMap::new(),
            data_outputs: HashMap::new(),
        };

        assert!(!item.any_data_input_active());

        item.data_inputs.insert(0, 0.7);
        assert!(item.any_data_input_active());

        item.data_inputs.insert(0, 0.3);
        assert!(!item.any_data_input_active());
    }
}
