// Pipe and wire routing tool
// Placeholder for Phase 1 - will be expanded in Phase 4 (Networks)

use crate::world::{BlockType, VoxelWorld};
use bevy::prelude::*;

/// State for pipe/wire routing
pub struct PipeToolState {
    pub is_active: bool,
    pub routing_type: RoutingType,
    pub start_point: Option<IVec3>,
    pub path_preview: Vec<IVec3>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RoutingType {
    Pipe,
    Wire,
}

impl Default for PipeToolState {
    fn default() -> Self {
        Self {
            is_active: false,
            routing_type: RoutingType::Pipe,
            start_point: None,
            path_preview: Vec::new(),
        }
    }
}

impl PipeToolState {
    /// Calculate auto-route path between two points
    pub fn calculate_route(&mut self, world: &VoxelWorld, start: IVec3, end: IVec3) {
        self.path_preview.clear();

        // Simple L-shaped routing for now (will be improved with A* later)
        let mut current = start;

        // Move in X first
        while current.x != end.x {
            current.x += (end.x - current.x).signum();
            if !world.is_solid(current) {
                self.path_preview.push(current);
            }
        }

        // Then move in Y
        while current.y != end.y {
            current.y += (end.y - current.y).signum();
            if !world.is_solid(current) {
                self.path_preview.push(current);
            }
        }

        // Finally move in Z
        while current.z != end.z {
            current.z += (end.z - current.z).signum();
            if !world.is_solid(current) {
                self.path_preview.push(current);
            }
        }
    }

    /// Apply the calculated route to the world
    pub fn apply_route(&self, world: &mut VoxelWorld) {
        let block_type = match self.routing_type {
            RoutingType::Pipe => BlockType::Pipe,
            RoutingType::Wire => BlockType::Wire,
        };

        for &pos in &self.path_preview {
            if !world.is_solid(pos) {
                world.set_voxel(pos, Some(crate::world::Voxel::new(block_type)));
            }
        }
    }
}
