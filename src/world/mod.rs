use bevy::prelude::*;

pub mod chunk;
pub mod generation;
pub mod voxel;

pub use chunk::*;
pub use voxel::*;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VoxelWorld>()
            .add_systems(Update, chunk_management_system);
    }
}

/// Central resource managing all voxel chunks
#[derive(Resource, Default)]
pub struct VoxelWorld {
    pub chunks: bevy::utils::HashMap<IVec3, SolidChunk>,
}

impl VoxelWorld {
    /// Get a voxel at world position (in voxel coordinates)
    pub fn get_voxel(&self, pos: IVec3) -> Option<&Voxel> {
        let chunk_pos = Self::world_to_chunk(pos);
        let local_pos = Self::world_to_local(pos);
        self.chunks
            .get(&chunk_pos)
            .and_then(|chunk| chunk.get_voxel(local_pos))
    }

    /// Set a voxel at world position
    pub fn set_voxel(&mut self, pos: IVec3, voxel: Option<Voxel>) {
        let chunk_pos = Self::world_to_chunk(pos);
        let local_pos = Self::world_to_local(pos);

        let chunk = self.chunks.entry(chunk_pos).or_insert_with(SolidChunk::new);
        chunk.set_voxel(local_pos, voxel);
    }

    /// Convert world voxel position to chunk position
    pub fn world_to_chunk(pos: IVec3) -> IVec3 {
        IVec3::new(
            pos.x.div_euclid(CHUNK_SIZE as i32),
            pos.y.div_euclid(CHUNK_SIZE as i32),
            pos.z.div_euclid(CHUNK_SIZE as i32),
        )
    }

    /// Convert world voxel position to local chunk position
    pub fn world_to_local(pos: IVec3) -> UVec3 {
        UVec3::new(
            pos.x.rem_euclid(CHUNK_SIZE as i32) as u32,
            pos.y.rem_euclid(CHUNK_SIZE as i32) as u32,
            pos.z.rem_euclid(CHUNK_SIZE as i32) as u32,
        )
    }

    /// Convert voxel position to world units (accounting for voxel size)
    pub fn voxel_to_world(pos: IVec3) -> Vec3 {
        Vec3::new(
            pos.x as f32 * VOXEL_SIZE,
            pos.y as f32 * VOXEL_SIZE,
            pos.z as f32 * VOXEL_SIZE,
        )
    }

    /// Convert world position to voxel position
    pub fn world_to_voxel(pos: Vec3) -> IVec3 {
        IVec3::new(
            (pos.x / VOXEL_SIZE).floor() as i32,
            (pos.y / VOXEL_SIZE).floor() as i32,
            (pos.z / VOXEL_SIZE).floor() as i32,
        )
    }

    /// Check if a voxel position is solid (has a block)
    pub fn is_solid(&self, pos: IVec3) -> bool {
        self.get_voxel(pos).is_some()
    }

    /// Get all dirty chunks that need mesh regeneration
    pub fn get_dirty_chunks(&self) -> Vec<IVec3> {
        self.chunks
            .iter()
            .filter(|(_, chunk)| chunk.mesh_dirty)
            .map(|(pos, _)| *pos)
            .collect()
    }

    /// Mark a chunk as clean (mesh regenerated)
    pub fn mark_chunk_clean(&mut self, pos: IVec3) {
        if let Some(chunk) = self.chunks.get_mut(&pos) {
            chunk.mesh_dirty = false;
        }
    }
}

fn chunk_management_system(
    // Future: handle chunk loading/unloading based on player position
) {
}
