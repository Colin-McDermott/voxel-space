use super::voxel::Voxel;
use bevy::prelude::*;

/// Number of voxels per chunk axis
pub const CHUNK_SIZE: usize = 16;

/// A chunk of solid voxels
#[derive(Clone)]
pub struct SolidChunk {
    /// 3D array of voxels, indexed [x][y][z]
    voxels: Box<[[[Option<Voxel>; CHUNK_SIZE]; CHUNK_SIZE]; CHUNK_SIZE]>,
    /// Whether the mesh needs to be regenerated
    pub mesh_dirty: bool,
    /// Number of non-empty voxels in this chunk
    pub voxel_count: u32,
}

impl Default for SolidChunk {
    fn default() -> Self {
        Self::new()
    }
}

impl SolidChunk {
    pub fn new() -> Self {
        Self {
            voxels: Box::new([[[None; CHUNK_SIZE]; CHUNK_SIZE]; CHUNK_SIZE]),
            mesh_dirty: true,
            voxel_count: 0,
        }
    }

    /// Get a voxel at local chunk coordinates
    pub fn get_voxel(&self, pos: UVec3) -> Option<&Voxel> {
        if pos.x >= CHUNK_SIZE as u32 || pos.y >= CHUNK_SIZE as u32 || pos.z >= CHUNK_SIZE as u32 {
            return None;
        }
        self.voxels[pos.x as usize][pos.y as usize][pos.z as usize].as_ref()
    }

    /// Set a voxel at local chunk coordinates
    pub fn set_voxel(&mut self, pos: UVec3, voxel: Option<Voxel>) {
        if pos.x >= CHUNK_SIZE as u32 || pos.y >= CHUNK_SIZE as u32 || pos.z >= CHUNK_SIZE as u32 {
            return;
        }

        let old = &self.voxels[pos.x as usize][pos.y as usize][pos.z as usize];

        // Update voxel count
        match (old.is_some(), voxel.is_some()) {
            (false, true) => self.voxel_count += 1,
            (true, false) => self.voxel_count -= 1,
            _ => {}
        }

        self.voxels[pos.x as usize][pos.y as usize][pos.z as usize] = voxel;
        self.mesh_dirty = true;
    }

    /// Check if this chunk is empty
    pub fn is_empty(&self) -> bool {
        self.voxel_count == 0
    }

    /// Iterate over all non-empty voxels with their positions
    pub fn iter_voxels(&self) -> impl Iterator<Item = (UVec3, &Voxel)> {
        (0..CHUNK_SIZE).flat_map(move |x| {
            (0..CHUNK_SIZE).flat_map(move |y| {
                (0..CHUNK_SIZE).filter_map(move |z| {
                    self.voxels[x][y][z]
                        .as_ref()
                        .map(|v| (UVec3::new(x as u32, y as u32, z as u32), v))
                })
            })
        })
    }
}

/// Component for chunk entities
#[derive(Component)]
pub struct ChunkEntity {
    pub position: IVec3,
}
