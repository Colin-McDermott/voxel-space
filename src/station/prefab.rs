// Pre-built station layouts
// Placeholder for more complex prefab system

use crate::world::{BlockType, Voxel, VoxelWorld};
use bevy::prelude::*;

/// Station room types
#[derive(Clone, Copy, Debug)]
pub enum RoomType {
    ShipBay,
    CraftingArea,
    LivingQuarters,
    Storage,
    Corridor,
    Airlock,
}

/// A prefab room definition
pub struct RoomPrefab {
    pub room_type: RoomType,
    pub size: IVec3,        // Interior size in voxels
    pub wall_material: BlockType,
    pub floor_material: BlockType,
}

impl RoomPrefab {
    /// Generate this room at a position
    pub fn generate(&self, world: &mut VoxelWorld, origin: IVec3) {
        let size = self.size;

        // Floor
        for x in 0..size.x {
            for z in 0..size.z {
                world.set_voxel(
                    origin + IVec3::new(x, 0, z),
                    Some(Voxel::new(self.floor_material)),
                );
            }
        }

        // Walls
        for y in 1..=size.y {
            for x in 0..size.x {
                // Front/back walls
                world.set_voxel(
                    origin + IVec3::new(x, y, -1),
                    Some(Voxel::new(self.wall_material)),
                );
                world.set_voxel(
                    origin + IVec3::new(x, y, size.z),
                    Some(Voxel::new(self.wall_material)),
                );
            }
            for z in -1..=size.z {
                // Side walls
                world.set_voxel(
                    origin + IVec3::new(-1, y, z),
                    Some(Voxel::new(self.wall_material)),
                );
                world.set_voxel(
                    origin + IVec3::new(size.x, y, z),
                    Some(Voxel::new(self.wall_material)),
                );
            }
        }

        // Ceiling
        for x in -1..=size.x {
            for z in -1..=size.z {
                world.set_voxel(
                    origin + IVec3::new(x, size.y + 1, z),
                    Some(Voxel::new(self.wall_material)),
                );
            }
        }
    }
}

/// Create a standard ship bay prefab
pub fn ship_bay_prefab() -> RoomPrefab {
    RoomPrefab {
        room_type: RoomType::ShipBay,
        size: IVec3::new(20, 15, 20),
        wall_material: BlockType::Hull,
        floor_material: BlockType::HullReinforced,
    }
}

/// Create a standard living quarters prefab
pub fn living_quarters_prefab() -> RoomPrefab {
    RoomPrefab {
        room_type: RoomType::LivingQuarters,
        size: IVec3::new(8, 8, 10),
        wall_material: BlockType::Hull,
        floor_material: BlockType::Floor,
    }
}
