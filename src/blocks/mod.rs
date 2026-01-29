//! VOX-based block system
//!
//! Replaces the old BlockType enum with data-driven VOX blocks.
//! Each block is a small VOX model (4x4x4 voxels = 0.25 world units).
//! Blocks have properties like blocks_gas, health, mass, and damage states.

use bevy::prelude::*;

use crate::AppState;

pub mod instancing;
pub mod meshes;
pub mod placement;
pub mod registry;
pub mod schematic;
pub mod ship_builder;

pub use instancing::{batch_ship_blocks, BatchedBlockMesh};
pub use meshes::BlockMeshes;
pub use placement::{BlockDestroyedEvent, GasState, PlacedBlock, Ship};
pub use registry::{BlockCategory, BlockDef, BlockRegistry, DamageState};
pub use schematic::{ShipSchematic, ShipPersistence};
pub use ship_builder::{ShipBuildMode, ShipBuildCursor};

/// Size of one block in world units (matches old ship voxel size)
pub const BLOCK_SIZE: f32 = 0.25;

/// Size of VOX model that fills one block (4x4x4 at scale 0.0625 = 0.25 units)
pub const BLOCK_VOX_SIZE: u32 = 4;

/// Scale to apply to 4x4x4 VOX models to get 0.25 world units
pub const BLOCK_VOX_SCALE: f32 = 0.0625;

pub struct BlocksPlugin;

impl Plugin for BlocksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BlockRegistry>()
            .init_resource::<ActiveShip>()
            .add_event::<BlockDestroyedEvent>()
            .add_systems(Startup, registry::load_block_definitions)
            .add_systems(
                Startup,
                meshes::generate_block_meshes.after(registry::load_block_definitions),
            )
            // Spawn ship when entering Gameplay state
            .add_systems(OnEnter(AppState::Gameplay), spawn_ship_for_gameplay)
            .add_systems(OnExit(AppState::Gameplay), cleanup_gameplay_ship)
            .add_systems(
                Update,
                (
                    placement::update_damaged_blocks,
                    handle_block_destroyed,
                    ship_gas_simulation,
                    finalize_ship,
                    // Batch blocks after ship is finalized for better GPU performance
                    instancing::batch_ship_blocks.after(finalize_ship),
                    // Ship builder systems (only run when ShipBuildMode exists)
                    ship_builder::ship_build_input.run_if(resource_exists::<ShipBuildMode>),
                    ship_builder::render_ship_build_cursor.run_if(resource_exists::<ShipBuildMode>),
                    ship_builder::render_ship_pressure_overlay.run_if(resource_exists::<ShipBuildMode>),
                    // Ship save/load (Ctrl+S to save)
                    schematic::ship_save_load_input,
                )
                    .run_if(in_state(AppState::Gameplay)),
            );
    }
}

/// Resource tracking the currently active ship being built/edited
#[derive(Resource, Default)]
pub struct ActiveShip {
    pub ship_entity: Option<Entity>,
}

/// Handle block destruction events - trigger decompression if needed
fn handle_block_destroyed(
    mut events: EventReader<BlockDestroyedEvent>,
    mut ships: Query<&mut Ship>,
) {
    for event in events.read() {
        if let Some(ship_id) = event.ship_id {
            if let Ok(mut ship) = ships.get_mut(ship_id) {
                if event.was_seal_block {
                    ship.on_seal_block_destroyed(event.position);
                }
            }
        }
    }
}

/// Simple gas simulation within ships
fn ship_gas_simulation(
    mut ships: Query<&mut Ship>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    let diffusion_rate = 0.5; // How fast gas equalizes

    for mut ship in &mut ships {
        if !ship.finalized || ship.interior_cells.is_empty() {
            continue;
        }

        // Collect cells to process
        let cells: Vec<IVec3> = ship.gas.keys().cloned().collect();

        // Calculate pressure transfers
        let mut transfers: Vec<(IVec3, IVec3, f32, f32)> = Vec::new(); // (from, to, o2, n2)

        for pos in &cells {
            let Some(cell) = ship.gas.get(pos) else { continue };
            let pressure = cell.pressure();

            // Check neighbors
            for dir in &DIRECTIONS {
                let neighbor_pos = *pos + *dir;

                // Is neighbor inside the ship?
                let neighbor_pressure = if let Some(neighbor) = ship.gas.get(&neighbor_pos) {
                    neighbor.pressure()
                } else if ship.seal_blocks.contains(&neighbor_pos) {
                    continue; // Blocked by seal block
                } else if !ship.interior_cells.contains(&neighbor_pos) && !ship.blocks.contains_key(&neighbor_pos) {
                    0.0 // Vacuum (outside ship or destroyed seal)
                } else {
                    continue;
                };

                let pressure_diff = pressure - neighbor_pressure;
                if pressure_diff > 0.1 {
                    // Transfer gas proportionally
                    let flow = pressure_diff * diffusion_rate * dt;
                    let total = cell.oxygen + cell.nitrogen;
                    if total > 0.01 {
                        let o2_ratio = cell.oxygen / total;
                        let n2_ratio = cell.nitrogen / total;
                        transfers.push((*pos, neighbor_pos, flow * o2_ratio, flow * n2_ratio));
                    }
                }
            }
        }

        // Apply transfers
        for (from, to, o2, n2) in transfers {
            if let Some(from_cell) = ship.gas.get_mut(&from) {
                from_cell.oxygen = (from_cell.oxygen - o2).max(0.0);
                from_cell.nitrogen = (from_cell.nitrogen - n2).max(0.0);
            }

            // Add to destination (create if needed for vacuum leak)
            let to_cell = ship.gas.entry(to).or_insert(GasState::vacuum());
            to_cell.oxygen += o2;
            to_cell.nitrogen += n2;
        }
    }
}

const DIRECTIONS: [IVec3; 6] = [
    IVec3::X, IVec3::NEG_X,
    IVec3::Y, IVec3::NEG_Y,
    IVec3::Z, IVec3::NEG_Z,
];

/// Spawn an example ship on startup
fn spawn_example_ship(
    mut commands: Commands,
    registry: Res<BlockRegistry>,
    meshes: Res<BlockMeshes>,
    mut active_ship: ResMut<ActiveShip>,
    mut voxel_world: ResMut<crate::world::VoxelWorld>,
) {
    info!("Spawning example ship...");

    // Create ship at origin
    let ship_pos = Vec3::new(0.0, 0.0, 0.0);
    let mut ship = Ship::new("Example Ship");
    ship.world_position = ship_pos;

    // Simple design: smaller main room + compact hangar
    // Reduced sizes for better FPS (was causing 48k+ blocks)
    let room_width = 24;   // 6 world units wide
    let room_length = 24;  // 6 world units long
    let room_height = 12;  // 3 world units tall

    // Compact hangar for testing (reduced from 120x120x60)
    let hangar_width = 40;   // 10 world units wide
    let hangar_length = 40;  // 10 world units deep
    let hangar_height = 24;  // 6 world units tall

    let mut blocks_to_place: Vec<(IVec3, &str)> = Vec::new();

    // === MAIN ROOM ===
    // Floor
    for x in 0..room_width {
        for z in 0..room_length {
            blocks_to_place.push((IVec3::new(x, 0, z), "floor"));
        }
    }

    // Ceiling
    for x in 0..room_width {
        for z in 0..room_length {
            blocks_to_place.push((IVec3::new(x, room_height, z), "hull"));
        }
    }

    // Walls (with glass windows on front)
    for y in 1..room_height {
        // Front wall (z=0) - large windows
        for x in 0..room_width {
            if x > 5 && x < room_width - 6 && y > 2 && y < room_height - 2 {
                blocks_to_place.push((IVec3::new(x, y, 0), "glass"));
            } else {
                blocks_to_place.push((IVec3::new(x, y, 0), "hull"));
            }
        }
        // Side walls
        for z in 1..room_length {
            blocks_to_place.push((IVec3::new(0, y, z), "hull"));
            blocks_to_place.push((IVec3::new(room_width - 1, y, z), "hull"));
        }
        // Back wall - but leave opening for hangar
        let hangar_start_x = (room_width - hangar_width) / 2;
        let hangar_end_x = hangar_start_x + hangar_width;
        for x in 0..room_width {
            if x < hangar_start_x || x >= hangar_end_x || y > hangar_height {
                blocks_to_place.push((IVec3::new(x, y, room_length - 1), "hull"));
            }
        }
    }

    // Ceiling lights - grid every 4 blocks
    for x in (3..room_width - 3).step_by(4) {
        for z in (3..room_length - 3).step_by(4) {
            blocks_to_place.push((IVec3::new(x, room_height - 1, z), "light"));
        }
    }

    // === HANGAR ===
    let hangar_start_x = (room_width - hangar_width) / 2;
    let hangar_start_z = room_length;

    // Hangar floor
    for x in hangar_start_x..(hangar_start_x + hangar_width) {
        for z in hangar_start_z..(hangar_start_z + hangar_length) {
            blocks_to_place.push((IVec3::new(x, 0, z), "floor"));
        }
    }

    // Hangar ceiling
    for x in hangar_start_x..(hangar_start_x + hangar_width) {
        for z in hangar_start_z..(hangar_start_z + hangar_length) {
            blocks_to_place.push((IVec3::new(x, hangar_height, z), "hull"));
        }
    }

    // Hangar walls (sides and back, open to space at the very back)
    for y in 1..hangar_height {
        // Side walls
        for z in hangar_start_z..(hangar_start_z + hangar_length - 1) {
            blocks_to_place.push((IVec3::new(hangar_start_x, y, z), "hull"));
            blocks_to_place.push((IVec3::new(hangar_start_x + hangar_width - 1, y, z), "hull"));
        }
        // Back wall with large hangar door opening (leave open for now)
        // Just the corners
        for x in hangar_start_x..(hangar_start_x + 3) {
            blocks_to_place.push((IVec3::new(x, y, hangar_start_z + hangar_length - 1), "hull"));
        }
        for x in (hangar_start_x + hangar_width - 3)..(hangar_start_x + hangar_width) {
            blocks_to_place.push((IVec3::new(x, y, hangar_start_z + hangar_length - 1), "hull"));
        }
    }

    // Hangar lights
    for x in (hangar_start_x + 3..(hangar_start_x + hangar_width - 3)).step_by(5) {
        for z in (hangar_start_z + 3..(hangar_start_z + hangar_length - 3)).step_by(5) {
            blocks_to_place.push((IVec3::new(x, hangar_height - 1, z), "light"));
        }
    }

    // Spawn all blocks and add them to the ship
    for (pos, block_id) in &blocks_to_place {
        let Some(def) = registry.get(block_id) else {
            warn!("Unknown block type: {}", block_id);
            continue;
        };

        let Some(mesh_handle) = meshes.meshes.get(*block_id) else { continue };
        let Some(material_handle) = meshes.materials.get(*block_id) else { continue };

        let world_pos = ship_pos + Vec3::new(
            pos.x as f32 * BLOCK_SIZE,
            pos.y as f32 * BLOCK_SIZE,
            pos.z as f32 * BLOCK_SIZE,
        );

        let block_entity = commands.spawn((
            Mesh3d(mesh_handle.clone()),
            MeshMaterial3d(material_handle.clone()),
            Transform::from_translation(world_pos),
            PlacedBlock::new(block_id, *pos, def.max_health),
        )).id();

        // Spawn actual point light for light blocks
        if *block_id == "light" {
            commands.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.95, 0.8), // Warm white light
                    intensity: 8000.0, // Reduced from 50000 for better performance
                    range: 5.0, // Reduced from 8.0 to minimize light overlap
                    shadows_enabled: false, // Disable for performance with many lights
                    ..default()
                },
                Transform::from_translation(world_pos - Vec3::Y * 0.1), // Slightly below the block
            ));
        }

        // Add block to ship's tracking (updates bounds)
        ship.add_block(*pos, block_entity);

        // Also add to VoxelWorld for collision detection
        let voxel_type = match *block_id {
            "floor" => crate::world::BlockType::Floor,
            "hull" => crate::world::BlockType::Hull,
            "hull_reinforced" => crate::world::BlockType::HullReinforced,
            "glass" => crate::world::BlockType::Glass,
            "light" => crate::world::BlockType::Light,
            _ => crate::world::BlockType::Hull,
        };
        voxel_world.set_voxel(*pos, Some(crate::world::Voxel::new(voxel_type)));
    }

    // Spawn the ship entity with visibility components
    let ship_entity = commands.spawn((
        ship,
        Transform::from_translation(ship_pos),
        Visibility::default(),
        InheritedVisibility::default(),
        ViewVisibility::default(),
    )).id();

    active_ship.ship_entity = Some(ship_entity);

    info!("Example ship created with {} blocks", blocks_to_place.len());
    info!("Fly to position (5, 1, 5) to see the ship");
}

/// Marker component for gameplay entities that should be cleaned up on exit
#[derive(Component)]
pub struct GameplayEntity;

/// Spawn ship when entering gameplay state
fn spawn_ship_for_gameplay(
    mut commands: Commands,
    registry: Res<BlockRegistry>,
    meshes: Res<BlockMeshes>,
    mut active_ship: ResMut<ActiveShip>,
    mut voxel_world: ResMut<crate::world::VoxelWorld>,
    selected_ship: Option<Res<crate::ui::SelectedShip>>,
) {
    // Check if we have a selected ship schematic to load
    if let Some(selected) = selected_ship {
        if let Some(ref schematic) = selected.schematic {
            info!("Loading selected ship: {}", schematic.name);
            if let Some(ship_entity) = schematic::spawn_ship_from_schematic(
                &mut commands,
                schematic,
                Vec3::ZERO,
                &registry,
                &meshes,
                Some(&mut voxel_world),
            ) {
                active_ship.ship_entity = Some(ship_entity);
                commands.entity(ship_entity).insert(GameplayEntity);
                return;
            }
        }
        // TODO: Handle VOX template loading
    }

    // Fall back to spawning example ship if no selection
    info!("No ship selected, spawning example ship");
    spawn_example_ship(commands, registry, meshes, active_ship, voxel_world);
}

/// Cleanup gameplay entities when leaving gameplay
fn cleanup_gameplay_ship(
    mut commands: Commands,
    query: Query<Entity, With<GameplayEntity>>,
    mut active_ship: ResMut<ActiveShip>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
    active_ship.ship_entity = None;
}

/// System to finalize ships after blocks are spawned
pub fn finalize_ship(
    mut ships: Query<(Entity, &mut Ship)>,
    blocks_only: Query<&PlacedBlock>,
    registry: Res<BlockRegistry>,
) {
    for (_ship_entity, mut ship) in &mut ships {
        if !ship.finalized && !ship.blocks.is_empty() {
            // Finalize and pressurize
            ship.finalize(&blocks_only, &registry);
            ship.pressurize();

            info!(
                "Ship '{}' finalized: {} blocks, {} interior cells, {} seal blocks, avg pressure {:.1} kPa",
                ship.name,
                ship.blocks.len(),
                ship.interior_cells.len(),
                ship.seal_blocks.len(),
                if !ship.gas.is_empty() { ship.gas.values().map(|g| g.pressure()).sum::<f32>() / ship.gas.len() as f32 } else { 0.0 }
            );
        }
    }
}
