// VOX ship validation system
//
// Validates imported VOX files to ensure they meet ship requirements:
// - Connectivity: All voxels must be connected (no floating pieces)
// - Sealed hull: Interior must be enclosed for pressurization
// - Port requirements: Ships need certain ports (power, data, etc.)
// - Mass calculation: For physics simulation

use bevy::prelude::*;
use std::collections::{HashSet, VecDeque};

use super::vox_items::{LoadedVoxItem, VoxelData};
use crate::items::ports::PortType;

/// Validation result for a VOX ship
#[derive(Debug, Clone)]
pub struct ShipValidation {
    /// Is the ship valid for use?
    pub is_valid: bool,
    /// All voxels connected?
    pub is_connected: bool,
    /// Hull is sealed (can pressurize)?
    pub is_sealed: bool,
    /// Total voxel count
    pub voxel_count: usize,
    /// Interior volume (empty space inside)
    pub interior_volume: usize,
    /// Estimated mass in kg (1 voxel = 10kg)
    pub mass_kg: f32,
    /// List of validation issues
    pub issues: Vec<String>,
    /// List of detected ports
    pub ports: Vec<PortType>,
    /// Missing required ports
    pub missing_ports: Vec<PortType>,
}

impl Default for ShipValidation {
    fn default() -> Self {
        Self {
            is_valid: false,
            is_connected: false,
            is_sealed: false,
            voxel_count: 0,
            interior_volume: 0,
            mass_kg: 0.0,
            issues: Vec::new(),
            ports: Vec::new(),
            missing_ports: Vec::new(),
        }
    }
}

/// Validate a loaded VOX item as a ship
pub fn validate_ship(item: &LoadedVoxItem) -> ShipValidation {
    let mut result = ShipValidation::default();

    result.voxel_count = item.voxels.len();
    result.mass_kg = item.voxels.len() as f32 * 10.0; // 10kg per voxel

    // Build occupied set for fast lookups
    let occupied: HashSet<UVec3> = item.voxels.iter().map(|v| v.position).collect();

    // Check connectivity
    result.is_connected = check_connectivity(&item.voxels, &occupied);
    if !result.is_connected {
        result.issues.push("Ship has disconnected voxels - all pieces must be connected".to_string());
    }

    // Check if hull is sealed
    let (is_sealed, interior) = check_sealed_hull(item.size, &occupied);
    result.is_sealed = is_sealed;
    result.interior_volume = interior;
    if !result.is_sealed {
        result.issues.push("Hull is not sealed - has holes or gaps".to_string());
    }

    // Check ports
    result.ports = item.ports.iter().map(|p| p.port_type).collect();

    // Ships should have at least power capability
    let has_power_in = result.ports.iter().any(|p| *p == PortType::PowerIn);
    if !has_power_in {
        result.missing_ports.push(PortType::PowerIn);
        result.issues.push("Ship has no PowerIn port - won't be able to receive power".to_string());
    }

    // Overall validity
    result.is_valid = result.is_connected; // Sealed is optional for now

    result
}

/// Check if all voxels are connected using flood fill
fn check_connectivity(voxels: &[VoxelData], occupied: &HashSet<UVec3>) -> bool {
    if voxels.is_empty() {
        return true;
    }

    let mut visited: HashSet<UVec3> = HashSet::new();
    let mut queue: VecDeque<UVec3> = VecDeque::new();

    // Start from first voxel
    queue.push_back(voxels[0].position);
    visited.insert(voxels[0].position);

    // 6-directional neighbors
    let dirs = [
        IVec3::new(1, 0, 0),
        IVec3::new(-1, 0, 0),
        IVec3::new(0, 1, 0),
        IVec3::new(0, -1, 0),
        IVec3::new(0, 0, 1),
        IVec3::new(0, 0, -1),
    ];

    while let Some(pos) = queue.pop_front() {
        for dir in &dirs {
            let neighbor = (pos.as_ivec3() + *dir).as_uvec3();
            if occupied.contains(&neighbor) && !visited.contains(&neighbor) {
                visited.insert(neighbor);
                queue.push_back(neighbor);
            }
        }
    }

    // All voxels should be visited
    visited.len() == voxels.len()
}

/// Check if hull is sealed (no path from interior to exterior)
/// Returns (is_sealed, interior_volume)
fn check_sealed_hull(size: UVec3, occupied: &HashSet<UVec3>) -> (bool, usize) {
    // Flood fill from outside the bounding box
    // If we can reach any position inside the bounds that's not occupied,
    // that's interior space. If we can't reach the "outside", it's sealed.

    // Expand bounds by 1 for exterior flood
    let min = IVec3::new(-1, -1, -1);
    let max = IVec3::new(size.x as i32 + 1, size.y as i32 + 1, size.z as i32 + 1);

    let mut exterior: HashSet<IVec3> = HashSet::new();
    let mut queue: VecDeque<IVec3> = VecDeque::new();

    // Start flood from corner outside the model
    queue.push_back(min);
    exterior.insert(min);

    let dirs = [
        IVec3::new(1, 0, 0),
        IVec3::new(-1, 0, 0),
        IVec3::new(0, 1, 0),
        IVec3::new(0, -1, 0),
        IVec3::new(0, 0, 1),
        IVec3::new(0, 0, -1),
    ];

    while let Some(pos) = queue.pop_front() {
        for dir in &dirs {
            let neighbor = pos + *dir;

            // Stay within expanded bounds
            if neighbor.x < min.x || neighbor.x > max.x
                || neighbor.y < min.y || neighbor.y > max.y
                || neighbor.z < min.z || neighbor.z > max.z
            {
                continue;
            }

            // Don't pass through occupied voxels
            let upos = neighbor.as_uvec3();
            if occupied.contains(&upos) {
                continue;
            }

            if !exterior.contains(&neighbor) {
                exterior.insert(neighbor);
                queue.push_back(neighbor);
            }
        }
    }

    // Count interior cells (inside bounds, not occupied, not exterior)
    let mut interior_count = 0;
    for x in 0..size.x {
        for y in 0..size.y {
            for z in 0..size.z {
                let pos = UVec3::new(x, y, z);
                let ipos = pos.as_ivec3();
                if !occupied.contains(&pos) && !exterior.contains(&ipos) {
                    interior_count += 1;
                }
            }
        }
    }

    // Sealed if there's interior space that exterior flood couldn't reach
    let is_sealed = interior_count > 0;

    (is_sealed, interior_count)
}

/// Print validation report
pub fn print_validation_report(item: &LoadedVoxItem, validation: &ShipValidation) {
    info!("=== Ship Validation: {} ===", item.name);
    info!("  Size: {}x{}x{}", item.size.x, item.size.y, item.size.z);
    info!("  Voxels: {}", validation.voxel_count);
    info!("  Mass: {:.1} kg", validation.mass_kg);
    info!("  Connected: {}", if validation.is_connected { "✓" } else { "✗" });
    info!("  Sealed hull: {}", if validation.is_sealed { "✓" } else { "✗" });
    if validation.is_sealed {
        info!("  Interior volume: {} voxels", validation.interior_volume);
    }
    info!("  Ports: {:?}", validation.ports);

    if !validation.issues.is_empty() {
        warn!("  Issues:");
        for issue in &validation.issues {
            warn!("    - {}", issue);
        }
    }

    info!("  Overall: {}", if validation.is_valid { "VALID ✓" } else { "INVALID ✗" });
    info!("==============================");
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::Color;

    fn make_test_item(voxels: Vec<(u32, u32, u32)>) -> LoadedVoxItem {
        let max_x = voxels.iter().map(|v| v.0).max().unwrap_or(0) + 1;
        let max_y = voxels.iter().map(|v| v.1).max().unwrap_or(0) + 1;
        let max_z = voxels.iter().map(|v| v.2).max().unwrap_or(0) + 1;

        LoadedVoxItem {
            name: "test".to_string(),
            size: UVec3::new(max_x, max_y, max_z),
            voxels: voxels.into_iter().map(|(x, y, z)| VoxelData {
                position: UVec3::new(x, y, z),
                color_index: 1,
            }).collect(),
            palette: vec![Color::WHITE; 256],
            ports: vec![],
        }
    }

    #[test]
    fn test_connected_ship() {
        // Simple 2x2x2 cube - all connected
        let item = make_test_item(vec![
            (0, 0, 0), (1, 0, 0),
            (0, 1, 0), (1, 1, 0),
            (0, 0, 1), (1, 0, 1),
            (0, 1, 1), (1, 1, 1),
        ]);
        let validation = validate_ship(&item);
        assert!(validation.is_connected);
    }

    #[test]
    fn test_disconnected_ship() {
        // Two separate pieces
        let item = make_test_item(vec![
            (0, 0, 0), (1, 0, 0),  // Piece 1
            (5, 5, 5), (6, 5, 5),  // Piece 2 - disconnected
        ]);
        let validation = validate_ship(&item);
        assert!(!validation.is_connected);
    }

    #[test]
    fn test_sealed_hull() {
        // 3x3x3 hollow cube (walls only)
        let mut voxels = vec![];
        for x in 0..3 {
            for y in 0..3 {
                for z in 0..3 {
                    // Only walls, not interior
                    if x == 0 || x == 2 || y == 0 || y == 2 || z == 0 || z == 2 {
                        voxels.push((x, y, z));
                    }
                }
            }
        }
        let item = make_test_item(voxels);
        let validation = validate_ship(&item);
        assert!(validation.is_sealed);
        assert_eq!(validation.interior_volume, 1); // 1x1x1 center
    }
}
