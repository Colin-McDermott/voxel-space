// Item builder - Create-style kinetic machine building
// Build small machines that become placeable items in ships

use super::components::{Component, PlacedComponent};
use super::crafting::{analyze_item, CraftedItem, ItemGrid};
use super::kinetics::RotationAxis;
use bevy::prelude::*;

/// Size of item voxels for final items (4x finer than ship voxels)
pub const ITEM_VOXEL_SIZE: f32 = 0.0625;

/// Visual scale for fabricator display (larger for visibility during building)
pub const FABRICATOR_DISPLAY_SCALE: f32 = 0.15;

/// Resource for item builder mode
#[derive(Resource)]
pub struct ItemBuildMode {
    /// The grid being edited
    pub grid: ItemGrid,
    /// Current cursor position
    pub cursor_pos: IVec3,
    /// Currently selected component index
    pub selected_index: usize,
    /// Current axis for kinetic components
    pub current_axis: RotationAxis,
    /// Current rotation around axis
    pub current_rotation: u8,
    /// World position where item builder was opened
    pub world_pos: Vec3,
    /// Cached analysis of current build
    pub analysis: CraftedItem,
    /// Whether to show kinetic visualization
    pub show_kinetics: bool,
}

impl ItemBuildMode {
    pub fn new(world_pos: Vec3) -> Self {
        let grid = ItemGrid::new(16);
        let analysis = analyze_item(&grid);

        Self {
            grid,
            cursor_pos: IVec3::new(8, 0, 8), // Start at center bottom
            selected_index: 0,
            current_axis: RotationAxis::Y,
            current_rotation: 0,
            world_pos,
            analysis,
            show_kinetics: true,
        }
    }

    /// Get the currently selected component
    pub fn selected_component(&self) -> Component {
        let components = Component::all();
        components[self.selected_index % components.len()]
    }

    /// Cycle to next component
    pub fn cycle_component(&mut self) {
        let components = Component::all();
        self.selected_index = (self.selected_index + 1) % components.len();
    }

    /// Cycle to previous component
    pub fn cycle_component_back(&mut self) {
        let components = Component::all();
        if self.selected_index == 0 {
            self.selected_index = components.len() - 1;
        } else {
            self.selected_index -= 1;
        }
    }

    /// Cycle rotation axis
    pub fn cycle_axis(&mut self) {
        self.current_axis = match self.current_axis {
            RotationAxis::X => RotationAxis::Y,
            RotationAxis::Y => RotationAxis::Z,
            RotationAxis::Z => RotationAxis::X,
        };
    }

    /// Rotate around current axis
    pub fn rotate(&mut self) {
        self.current_rotation = (self.current_rotation + 1) % 4;
    }

    /// Place component at cursor
    pub fn place_component(&mut self) {
        let component = self.selected_component();
        let placed = PlacedComponent::new(component)
            .with_axis(self.current_axis)
            .with_rotation(self.current_rotation);

        self.grid.set(self.cursor_pos, Some(placed));
        self.update_analysis();
    }

    /// Delete component at cursor
    pub fn delete_component(&mut self) {
        self.grid.set(self.cursor_pos, None);
        self.update_analysis();
    }

    /// Move cursor
    pub fn move_cursor(&mut self, delta: IVec3) {
        let new_pos = self.cursor_pos + delta;
        let size = self.grid.size as i32;
        if new_pos.x >= 0
            && new_pos.x < size
            && new_pos.y >= 0
            && new_pos.y < size
            && new_pos.z >= 0
            && new_pos.z < size
        {
            self.cursor_pos = new_pos;
        }
    }

    /// Clear the entire grid
    pub fn clear_grid(&mut self) {
        self.grid.clear();
        self.update_analysis();
    }

    /// Update the cached analysis
    pub fn update_analysis(&mut self) {
        self.analysis = analyze_item(&self.grid);
    }

    /// Get component at cursor
    pub fn component_at_cursor(&self) -> Option<&PlacedComponent> {
        self.grid.get(self.cursor_pos)
    }

    /// Check if build is valid and can be crafted
    pub fn can_craft(&self) -> bool {
        self.analysis.is_valid
    }

    /// Get the item that would be crafted
    pub fn crafted_item(&self) -> &CraftedItem {
        &self.analysis
    }
}

/// Convert item grid position to world position (for final items)
pub fn grid_to_world(grid_pos: IVec3, builder_origin: Vec3) -> Vec3 {
    builder_origin + grid_pos.as_vec3() * ITEM_VOXEL_SIZE
}

/// Convert item grid position to world position for fabricator display (larger scale)
pub fn grid_to_world_display(grid_pos: IVec3, builder_origin: Vec3, grid_size: u32) -> Vec3 {
    // Center the grid around the origin
    let offset = grid_size as f32 / 2.0;
    let centered_pos = grid_pos.as_vec3() - Vec3::new(offset, 0.0, offset);
    builder_origin + centered_pos * FABRICATOR_DISPLAY_SCALE
}

/// Convert world position to item grid position
pub fn world_to_grid(world_pos: Vec3, builder_origin: Vec3) -> IVec3 {
    ((world_pos - builder_origin) / ITEM_VOXEL_SIZE).as_ivec3()
}

// Re-export key types for convenience
pub use super::crafting::CraftedItemType;
pub use super::kinetics::{RotationDirection, StressUnits, RPM};
