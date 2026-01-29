use crate::world::VoxelWorld;
use bevy::prelude::*;
use std::collections::{HashSet, VecDeque};

/// Check if all voxels in a build area are connected
pub fn check_connectivity(world: &VoxelWorld, center: IVec3, size: i32) -> ConnectivityResult {
    let mut all_voxels: HashSet<IVec3> = HashSet::new();

    // Collect all voxel positions
    for x in -size..=size {
        for y in 0..=size {
            for z in -size..=size {
                let pos = center + IVec3::new(x, y, z);
                if world.is_solid(pos) {
                    all_voxels.insert(pos);
                }
            }
        }
    }

    if all_voxels.is_empty() {
        return ConnectivityResult {
            all_connected: true,
            groups: vec![],
            floating_voxels: vec![],
        };
    }

    // Flood fill to find connected groups
    let mut visited: HashSet<IVec3> = HashSet::new();
    let mut groups: Vec<HashSet<IVec3>> = Vec::new();

    while visited.len() < all_voxels.len() {
        // Find an unvisited voxel
        let start = all_voxels.iter().find(|p| !visited.contains(*p)).cloned();
        let Some(start) = start else { break };

        // Flood fill from this voxel
        let mut group: HashSet<IVec3> = HashSet::new();
        let mut queue: VecDeque<IVec3> = VecDeque::new();
        queue.push_back(start);

        while let Some(pos) = queue.pop_front() {
            if !all_voxels.contains(&pos) || visited.contains(&pos) {
                continue;
            }

            visited.insert(pos);
            group.insert(pos);

            // Check 6 neighbors
            for dir in DIRECTIONS {
                let neighbor = pos + dir;
                if all_voxels.contains(&neighbor) && !visited.contains(&neighbor) {
                    queue.push_back(neighbor);
                }
            }
        }

        if !group.is_empty() {
            groups.push(group);
        }
    }

    // The largest group is considered the "main" structure
    // Smaller groups are floating
    groups.sort_by(|a, b| b.len().cmp(&a.len()));

    let floating_voxels: Vec<IVec3> = groups
        .iter()
        .skip(1)
        .flat_map(|g| g.iter().cloned())
        .collect();

    ConnectivityResult {
        all_connected: groups.len() <= 1,
        groups: groups.into_iter().map(|g| g.len()).collect(),
        floating_voxels,
    }
}

/// Check if an interior space is sealed (for atmosphere)
pub fn check_sealed(world: &VoxelWorld, interior_point: IVec3, max_search: i32) -> SealedResult {
    let mut visited: HashSet<IVec3> = HashSet::new();
    let mut queue: VecDeque<IVec3> = VecDeque::new();
    queue.push_back(interior_point);

    while let Some(pos) = queue.pop_front() {
        if visited.contains(&pos) {
            continue;
        }

        // Check if we've gone too far (reached edge of search area = unsealed)
        let dist = (pos - interior_point).abs();
        if dist.x > max_search || dist.y > max_search || dist.z > max_search {
            return SealedResult {
                is_sealed: false,
                interior_volume: visited.len(),
                breach_point: Some(pos),
            };
        }

        // If this cell is solid, it's a wall - don't continue through it
        if world.is_solid(pos) {
            // Check if this block allows gas through
            if let Some(voxel) = world.get_voxel(pos) {
                if voxel.block_type.blocks_gas() {
                    continue;
                }
            }
        }

        visited.insert(pos);

        // Expand to neighbors
        for dir in DIRECTIONS {
            let neighbor = pos + dir;
            if !visited.contains(&neighbor) {
                queue.push_back(neighbor);
            }
        }
    }

    SealedResult {
        is_sealed: true,
        interior_volume: visited.len(),
        breach_point: None,
    }
}

const DIRECTIONS: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];

#[derive(Debug)]
pub struct ConnectivityResult {
    pub all_connected: bool,
    pub groups: Vec<usize>,
    pub floating_voxels: Vec<IVec3>,
}

#[derive(Debug)]
pub struct SealedResult {
    pub is_sealed: bool,
    pub interior_volume: usize,
    pub breach_point: Option<IVec3>,
}
