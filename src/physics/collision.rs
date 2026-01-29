// Voxel collision detection
// Phase 1 basic implementation

use crate::world::{VoxelWorld, VOXEL_SIZE};
use bevy::prelude::*;

/// Component for entities with collision
#[derive(Component)]
pub struct VoxelCollider {
    /// Half-extents of the AABB
    pub half_extents: Vec3,
    /// Offset from entity transform
    pub offset: Vec3,
}

impl Default for VoxelCollider {
    fn default() -> Self {
        Self {
            half_extents: Vec3::splat(0.4), // Slightly smaller than 1 unit
            offset: Vec3::ZERO,
        }
    }
}

/// Result of a collision check
#[derive(Debug)]
pub struct CollisionResult {
    pub collided: bool,
    pub push_vector: Vec3,
    pub contacted_voxels: Vec<IVec3>,
}

/// Check if an AABB collides with voxels
pub fn check_collision(
    world: &VoxelWorld,
    center: Vec3,
    half_extents: Vec3,
) -> CollisionResult {
    let mut result = CollisionResult {
        collided: false,
        push_vector: Vec3::ZERO,
        contacted_voxels: Vec::new(),
    };

    // Get AABB bounds in voxel coordinates
    let min = VoxelWorld::world_to_voxel(center - half_extents);
    let max = VoxelWorld::world_to_voxel(center + half_extents);

    // Check all voxels that might intersect
    for x in min.x..=max.x {
        for y in min.y..=max.y {
            for z in min.z..=max.z {
                let voxel_pos = IVec3::new(x, y, z);

                if world.is_solid(voxel_pos) {
                    // Calculate voxel AABB
                    let voxel_center = VoxelWorld::voxel_to_world(voxel_pos);
                    let voxel_half = Vec3::splat(VOXEL_SIZE / 2.0);

                    // AABB vs AABB intersection
                    if let Some(push) = aabb_intersection(
                        center, half_extents,
                        voxel_center, voxel_half,
                    ) {
                        result.collided = true;
                        result.contacted_voxels.push(voxel_pos);

                        // Accumulate push vector (take the smallest penetration)
                        if result.push_vector.length_squared() == 0.0
                            || push.length_squared() < result.push_vector.length_squared()
                        {
                            result.push_vector = push;
                        }
                    }
                }
            }
        }
    }

    result
}

/// Calculate push vector for AABB intersection
fn aabb_intersection(
    center_a: Vec3, half_a: Vec3,
    center_b: Vec3, half_b: Vec3,
) -> Option<Vec3> {
    let diff = center_a - center_b;
    let overlap = half_a + half_b - diff.abs();

    if overlap.x <= 0.0 || overlap.y <= 0.0 || overlap.z <= 0.0 {
        return None; // No intersection
    }

    // Find minimum penetration axis
    let push = if overlap.x <= overlap.y && overlap.x <= overlap.z {
        Vec3::new(overlap.x * diff.x.signum(), 0.0, 0.0)
    } else if overlap.y <= overlap.x && overlap.y <= overlap.z {
        Vec3::new(0.0, overlap.y * diff.y.signum(), 0.0)
    } else {
        Vec3::new(0.0, 0.0, overlap.z * diff.z.signum())
    };

    Some(push)
}

/// Raycast against voxels
pub fn raycast(
    world: &VoxelWorld,
    origin: Vec3,
    direction: Vec3,
    max_distance: f32,
) -> Option<RaycastHit> {
    let direction = direction.normalize();

    // DDA algorithm
    let step = direction.signum().as_ivec3();
    let mut current = VoxelWorld::world_to_voxel(origin);

    // Calculate t values for each axis
    let t_delta = Vec3::new(
        if direction.x != 0.0 { VOXEL_SIZE / direction.x.abs() } else { f32::MAX },
        if direction.y != 0.0 { VOXEL_SIZE / direction.y.abs() } else { f32::MAX },
        if direction.z != 0.0 { VOXEL_SIZE / direction.z.abs() } else { f32::MAX },
    );

    let voxel_boundary = |pos: i32, step: i32| -> f32 {
        (pos as f32 + if step > 0 { 1.0 } else { 0.0 }) * VOXEL_SIZE
    };

    let mut t_max = Vec3::new(
        if direction.x != 0.0 {
            (voxel_boundary(current.x, step.x) - origin.x) / direction.x
        } else {
            f32::MAX
        },
        if direction.y != 0.0 {
            (voxel_boundary(current.y, step.y) - origin.y) / direction.y
        } else {
            f32::MAX
        },
        if direction.z != 0.0 {
            (voxel_boundary(current.z, step.z) - origin.z) / direction.z
        } else {
            f32::MAX
        },
    );

    let mut distance = 0.0;
    let mut last_normal = Vec3::ZERO;

    while distance < max_distance {
        // Check current voxel
        if world.is_solid(current) {
            let hit_point = origin + direction * distance;
            return Some(RaycastHit {
                position: hit_point,
                voxel_pos: current,
                normal: last_normal,
                distance,
            });
        }

        // Step to next voxel
        if t_max.x < t_max.y && t_max.x < t_max.z {
            distance = t_max.x;
            t_max.x += t_delta.x;
            current.x += step.x;
            last_normal = Vec3::new(-step.x as f32, 0.0, 0.0);
        } else if t_max.y < t_max.z {
            distance = t_max.y;
            t_max.y += t_delta.y;
            current.y += step.y;
            last_normal = Vec3::new(0.0, -step.y as f32, 0.0);
        } else {
            distance = t_max.z;
            t_max.z += t_delta.z;
            current.z += step.z;
            last_normal = Vec3::new(0.0, 0.0, -step.z as f32);
        }
    }

    None
}

#[derive(Debug)]
pub struct RaycastHit {
    pub position: Vec3,
    pub voxel_pos: IVec3,
    pub normal: Vec3,
    pub distance: f32,
}
