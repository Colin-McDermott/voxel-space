use super::{BlockType, Voxel, VoxelWorld};
use bevy::prelude::*;

/// Generate a simple test platform for the ship builder
pub fn generate_build_platform(world: &mut VoxelWorld, center: IVec3, size: i32) {
    // Create a flat floor
    for x in -size..=size {
        for z in -size..=size {
            let pos = center + IVec3::new(x, 0, z);
            world.set_voxel(pos, Some(Voxel::new(BlockType::Floor)));
        }
    }
}

/// Ship dimensions
const SHIP_LENGTH: i32 = 50;  // Z axis (front to back)
const SHIP_WIDTH: i32 = 20;   // X axis
const FLOOR_HEIGHT: i32 = 4;  // Height per floor (interior)
const NUM_FLOORS: i32 = 4;

/// Generate a large multi-story spaceship
pub fn generate_space_station(world: &mut VoxelWorld) {
    let origin = IVec3::ZERO;

    // Ship bounds
    let x_min = -SHIP_WIDTH / 2;
    let x_max = SHIP_WIDTH / 2;
    let z_min = -SHIP_LENGTH / 2;  // Front
    let z_max = SHIP_LENGTH / 2;   // Back (hangar)

    // First, create the entire ship as a solid hull shell
    generate_ship_shell(world, origin, x_min, x_max, z_min, z_max);

    // Then carve out each floor's interior
    for floor in 0..NUM_FLOORS {
        let floor_y = floor * (FLOOR_HEIGHT + 1);
        carve_floor_interior(world, origin, floor, floor_y, x_min, x_max, z_min, z_max);
    }

    // Add hangar bay (cuts through floors 0-1)
    generate_hangar(world, origin, x_min, x_max, z_max);

    // No airlock for now - player builds their own
}

/// Create the solid outer shell of the ship
fn generate_ship_shell(world: &mut VoxelWorld, origin: IVec3,
                       x_min: i32, x_max: i32, z_min: i32, z_max: i32) {
    let total_height = NUM_FLOORS * (FLOOR_HEIGHT + 1) + 1;

    // Floors and ceilings for each level
    for floor in 0..=NUM_FLOORS {
        let y = floor * (FLOOR_HEIGHT + 1);
        for x in x_min..=x_max {
            for z in z_min..=z_max {
                let block = if floor == 0 || floor == NUM_FLOORS {
                    BlockType::HullReinforced
                } else {
                    BlockType::Floor
                };
                world.set_voxel(origin + IVec3::new(x, y, z), Some(Voxel::new(block)));
            }
        }
    }

    // Exterior walls
    for y in 1..total_height {
        // Side walls (X boundaries)
        for z in z_min..=z_max {
            world.set_voxel(origin + IVec3::new(x_min, y, z), Some(Voxel::new(BlockType::Hull)));
            world.set_voxel(origin + IVec3::new(x_max, y, z), Some(Voxel::new(BlockType::Hull)));
        }
        // Front and back walls (Z boundaries)
        for x in x_min..=x_max {
            world.set_voxel(origin + IVec3::new(x, y, z_min), Some(Voxel::new(BlockType::Hull)));
            world.set_voxel(origin + IVec3::new(x, y, z_max), Some(Voxel::new(BlockType::Hull)));
        }
    }
}

/// Carve out interior space and add room features for a floor
fn carve_floor_interior(world: &mut VoxelWorld, origin: IVec3, floor: i32, floor_y: i32,
                        x_min: i32, x_max: i32, z_min: i32, z_max: i32) {
    let y_start = floor_y + 1;
    let y_end = floor_y + FLOOR_HEIGHT;

    // Carve out the interior (leave 1-block thick walls)
    for y in y_start..=y_end {
        for x in (x_min + 1)..x_max {
            for z in (z_min + 1)..z_max {
                world.set_voxel(origin + IVec3::new(x, y, z), None); // Air
            }
        }
    }

    // Add floor-specific features
    match floor {
        0 => add_floor_0_features(world, origin, floor_y, x_min, x_max, z_min, z_max),
        1 => add_floor_1_features(world, origin, floor_y, x_min, x_max, z_min, z_max),
        2 => add_floor_2_features(world, origin, floor_y, x_min, x_max, z_min, z_max),
        3 => add_floor_3_features(world, origin, floor_y, x_min, x_max, z_min, z_max),
        _ => {}
    }
}

/// Floor 0: Cargo deck - open space with some cargo
fn add_floor_0_features(world: &mut VoxelWorld, origin: IVec3, floor_y: i32,
                        x_min: i32, x_max: i32, z_min: i32, z_max: i32) {
    let y = floor_y + 1;
    let ceiling_y = floor_y + FLOOR_HEIGHT;

    // Dense ceiling light grid
    for x in (x_min + 3..=x_max - 3).step_by(4) {
        for z in (z_min + 3..z_max - 14).step_by(4) {
            world.set_voxel(origin + IVec3::new(x, ceiling_y, z), Some(Voxel::new(BlockType::Light)));
        }
    }

    // Some cargo tanks along walls
    for x in [x_min + 2, x_max - 2] {
        for z in (z_min + 6..z_max - 16).step_by(6) {
            world.set_voxel(origin + IVec3::new(x, y, z), Some(Voxel::new(BlockType::Tank)));
        }
    }

    // Terminal
    world.set_voxel(origin + IVec3::new(0, y, z_min + 3), Some(Voxel::new(BlockType::Terminal)));
}

/// Floor 1: Engineering - power and life support
fn add_floor_1_features(world: &mut VoxelWorld, origin: IVec3, floor_y: i32,
                        x_min: i32, x_max: i32, z_min: i32, z_max: i32) {
    let y = floor_y + 1;
    let ceiling_y = floor_y + FLOOR_HEIGHT;

    // Dense ceiling light grid
    for x in (x_min + 3..=x_max - 3).step_by(4) {
        for z in (z_min + 3..=z_max - 3).step_by(4) {
            world.set_voxel(origin + IVec3::new(x, ceiling_y, z), Some(Voxel::new(BlockType::Light)));
        }
    }

    // Power generators on left side
    world.set_voxel(origin + IVec3::new(x_min + 3, y, 0), Some(Voxel::new(BlockType::PowerGenerator)));
    world.set_voxel(origin + IVec3::new(x_min + 3, y, -4), Some(Voxel::new(BlockType::PowerGenerator)));
    world.set_voxel(origin + IVec3::new(x_min + 3, y, -8), Some(Voxel::new(BlockType::PowerGenerator)));

    // Life support on right side
    world.set_voxel(origin + IVec3::new(x_max - 3, y, 0), Some(Voxel::new(BlockType::OxygenatorMachine)));
    world.set_voxel(origin + IVec3::new(x_max - 3, y, -4), Some(Voxel::new(BlockType::CO2Scrubber)));
    world.set_voxel(origin + IVec3::new(x_max - 3, y, -8), Some(Voxel::new(BlockType::OxygenatorMachine)));

    // Vents spread around
    world.set_voxel(origin + IVec3::new(x_max - 5, y, -2), Some(Voxel::new(BlockType::Vent)));
    world.set_voxel(origin + IVec3::new(x_min + 5, y, -2), Some(Voxel::new(BlockType::Vent)));
    world.set_voxel(origin + IVec3::new(0, y, z_max - 5), Some(Voxel::new(BlockType::Vent)));

    // Terminal
    world.set_voxel(origin + IVec3::new(0, y, z_min + 3), Some(Voxel::new(BlockType::Terminal)));
}

/// Floor 2: Crew quarters and mess hall
fn add_floor_2_features(world: &mut VoxelWorld, origin: IVec3, floor_y: i32,
                        x_min: i32, x_max: i32, z_min: i32, z_max: i32) {
    let y = floor_y + 1;
    let ceiling_y = floor_y + FLOOR_HEIGHT;

    // Dense ceiling light grid
    for x in (x_min + 3..=x_max - 3).step_by(4) {
        for z in (z_min + 3..=z_max - 3).step_by(4) {
            world.set_voxel(origin + IVec3::new(x, ceiling_y, z), Some(Voxel::new(BlockType::Light)));
        }
    }

    // Item fabricator
    world.set_voxel(origin + IVec3::new(x_max - 3, y, 0), Some(Voxel::new(BlockType::ItemFabricator)));

    // Second fabricator on other side
    world.set_voxel(origin + IVec3::new(x_min + 3, y, 0), Some(Voxel::new(BlockType::ItemFabricator)));

    // Terminals
    world.set_voxel(origin + IVec3::new(0, y, z_min + 3), Some(Voxel::new(BlockType::Terminal)));
    world.set_voxel(origin + IVec3::new(0, y, z_max - 5), Some(Voxel::new(BlockType::Terminal)));
}

/// Floor 3: Bridge/command deck
fn add_floor_3_features(world: &mut VoxelWorld, origin: IVec3, floor_y: i32,
                        x_min: i32, x_max: i32, z_min: i32, z_max: i32) {
    let y = floor_y + 1;
    let ceiling_y = floor_y + FLOOR_HEIGHT;

    // Replace front wall with windows
    for x in (x_min + 3)..=(x_max - 3) {
        for h in 1..FLOOR_HEIGHT {
            world.set_voxel(origin + IVec3::new(x, y + h - 1, z_min), Some(Voxel::new(BlockType::Glass)));
        }
    }

    // Dense ceiling light grid for bridge
    for x in (x_min + 3..=x_max - 3).step_by(3) {
        for z in (z_min + 3..=z_max - 3).step_by(3) {
            world.set_voxel(origin + IVec3::new(x, ceiling_y, z), Some(Voxel::new(BlockType::Light)));
        }
    }

    // Command terminals at front (row of consoles)
    for x in (-5..=5).step_by(2) {
        world.set_voxel(origin + IVec3::new(x, y, z_min + 2), Some(Voxel::new(BlockType::Terminal)));
    }

    // Monitors on side walls
    world.set_voxel(origin + IVec3::new(x_min + 1, y + 1, z_min + 6), Some(Voxel::new(BlockType::Monitor)));
    world.set_voxel(origin + IVec3::new(x_min + 1, y + 1, z_min + 12), Some(Voxel::new(BlockType::Monitor)));
    world.set_voxel(origin + IVec3::new(x_max - 1, y + 1, z_min + 6), Some(Voxel::new(BlockType::Monitor)));
    world.set_voxel(origin + IVec3::new(x_max - 1, y + 1, z_min + 12), Some(Voxel::new(BlockType::Monitor)));
}

/// Generate the hangar bay at the back of the ship (spans floors 0-1)
fn generate_hangar(world: &mut VoxelWorld, origin: IVec3, x_min: i32, x_max: i32, z_max: i32) {
    let hangar_z_min = z_max - 12;
    let hangar_height = (FLOOR_HEIGHT + 1) * 2; // Two floors tall

    // Clear the hangar interior (remove floor 1's floor in the hangar area)
    let floor_1_y = FLOOR_HEIGHT + 1;
    for x in (x_min + 2)..=(x_max - 2) {
        for z in (hangar_z_min + 1)..=(z_max - 1) {
            // Remove floor between levels
            world.set_voxel(origin + IVec3::new(x, floor_1_y, z), None);
            // Clear any cargo from floor 0 in this area
            for h in 1..hangar_height {
                world.set_voxel(origin + IVec3::new(x, h, z), None);
            }
        }
    }

    // Hangar door at back (large opening in rear wall)
    let door_half_width = 5;
    for x in -door_half_width..=door_half_width {
        for h in 1..(hangar_height - 1) {
            world.set_voxel(origin + IVec3::new(x, h, z_max), Some(Voxel::new(BlockType::HangarDoorClosed)));
        }
    }

    // Internal wall separating hangar from rest of ship
    for x in (x_min + 2)..=(x_max - 2) {
        for h in 1..hangar_height {
            world.set_voxel(origin + IVec3::new(x, h, hangar_z_min), Some(Voxel::new(BlockType::Hull)));
        }
    }

    // Door to access hangar from inside (centered)
    for h in 1..4 {
        world.set_voxel(origin + IVec3::new(0, h, hangar_z_min), Some(Voxel::new(BlockType::DoorClosed)));
    }

    // Dense hangar ceiling lights
    for x in (x_min + 4..=x_max - 4).step_by(3) {
        for z in (hangar_z_min + 2..=z_max - 2).step_by(3) {
            world.set_voxel(origin + IVec3::new(x, hangar_height - 1, z), Some(Voxel::new(BlockType::Light)));
        }
    }

    // Landing pad marking (cross pattern)
    for x in -3..=3 {
        world.set_voxel(origin + IVec3::new(x, 0, z_max - 6), Some(Voxel::new(BlockType::HullReinforced)));
    }
    for z in (z_max - 9)..=(z_max - 3) {
        world.set_voxel(origin + IVec3::new(0, 0, z), Some(Voxel::new(BlockType::HullReinforced)));
    }
}

/// Generate an airlock on the port (left) side of floor 0
fn generate_airlock(world: &mut VoxelWorld, origin: IVec3, x_min: i32) {
    let airlock_z = -5;  // Position along the ship
    let airlock_size = 3; // Interior size

    // Create opening in ship hull (inner door location)
    for h in 1..4 {
        world.set_voxel(origin + IVec3::new(x_min, h, airlock_z), Some(Voxel::new(BlockType::DoorClosed)));
        world.set_voxel(origin + IVec3::new(x_min, h, airlock_z + 1), Some(Voxel::new(BlockType::DoorClosed)));
    }

    // Airlock chamber extends outward from ship
    let airlock_x_outer = x_min - airlock_size;

    // Floor
    for x in airlock_x_outer..x_min {
        for z in (airlock_z - 1)..=(airlock_z + 2) {
            world.set_voxel(origin + IVec3::new(x, 0, z), Some(Voxel::new(BlockType::HullReinforced)));
        }
    }

    // Walls (sides and back)
    for h in 1..=4 {
        // Side walls
        for x in airlock_x_outer..=x_min {
            world.set_voxel(origin + IVec3::new(x, h, airlock_z - 1), Some(Voxel::new(BlockType::HullReinforced)));
            world.set_voxel(origin + IVec3::new(x, h, airlock_z + 2), Some(Voxel::new(BlockType::HullReinforced)));
        }
        // Outer wall
        for z in (airlock_z - 1)..=(airlock_z + 2) {
            world.set_voxel(origin + IVec3::new(airlock_x_outer, h, z), Some(Voxel::new(BlockType::HullReinforced)));
        }
    }

    // Ceiling
    for x in airlock_x_outer..=x_min {
        for z in (airlock_z - 1)..=(airlock_z + 2) {
            world.set_voxel(origin + IVec3::new(x, 5, z), Some(Voxel::new(BlockType::HullReinforced)));
        }
    }

    // Outer door (to space)
    for h in 1..4 {
        world.set_voxel(origin + IVec3::new(airlock_x_outer, h, airlock_z), Some(Voxel::new(BlockType::DoorClosed)));
        world.set_voxel(origin + IVec3::new(airlock_x_outer, h, airlock_z + 1), Some(Voxel::new(BlockType::DoorClosed)));
    }

    // Clear interior
    for x in (airlock_x_outer + 1)..x_min {
        for z in airlock_z..=(airlock_z + 1) {
            for h in 1..=4 {
                world.set_voxel(origin + IVec3::new(x, h, z), None);
            }
        }
    }

    // Light inside airlock
    world.set_voxel(origin + IVec3::new(x_min - 2, 4, airlock_z), Some(Voxel::new(BlockType::Light)));

    // Terminal inside airlock
    world.set_voxel(origin + IVec3::new(x_min - 1, 1, airlock_z - 1), Some(Voxel::new(BlockType::Terminal)));
}
