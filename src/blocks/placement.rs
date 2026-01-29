//! Block placement and Ship management
//!
//! Handles placing blocks in the world and managing ships with bounded gas simulation.

use super::{BlockDef, BlockRegistry, BLOCK_SIZE};
use bevy::prelude::*;
use std::collections::{HashMap, HashSet};

/// A block placed in the world
#[derive(Component, Clone, Debug)]
pub struct PlacedBlock {
    /// Block type ID (references BlockRegistry)
    pub block_id: String,

    /// Position in ship-local voxel coordinates
    pub position: IVec3,

    /// Current health (0.0 to max_health)
    pub health: f32,

    /// Rotation/orientation
    pub rotation: u8, // 0-3 for 90° increments

    /// Which ship this block belongs to (None = world/station)
    pub ship_id: Option<Entity>,
}

impl PlacedBlock {
    pub fn new(block_id: &str, position: IVec3, max_health: f32) -> Self {
        Self {
            block_id: block_id.to_string(),
            position,
            health: max_health,
            rotation: 0,
            ship_id: None,
        }
    }

    /// Get health as percentage (0-100)
    pub fn health_percent(&self, registry: &BlockRegistry) -> f32 {
        if let Some(def) = registry.get(&self.block_id) {
            (self.health / def.max_health * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        }
    }

    /// Apply damage to this block, returns true if destroyed
    pub fn damage(&mut self, amount: f32) -> bool {
        self.health = (self.health - amount).max(0.0);
        self.health <= 0.0
    }

    /// Check if this block currently seals gas
    pub fn blocks_gas(&self, registry: &BlockRegistry) -> bool {
        if let Some(def) = registry.get(&self.block_id) {
            def.blocks_gas_at_health(self.health_percent(registry))
        } else {
            false
        }
    }
}

/// Gas cell state (simplified for 1:1 voxel mapping)
#[derive(Clone, Debug, Default)]
pub struct GasState {
    /// Oxygen in moles
    pub oxygen: f32,
    /// Nitrogen in moles
    pub nitrogen: f32,
    /// Temperature in Kelvin
    pub temperature: f32,
}

impl GasState {
    /// Standard Earth-like atmosphere
    pub fn atmosphere() -> Self {
        Self {
            oxygen: 8.7,      // ~21% at 1 atm
            nitrogen: 32.5,   // ~78% at 1 atm
            temperature: 293.0, // ~20°C
        }
    }

    /// Vacuum
    pub fn vacuum() -> Self {
        Self::default()
    }

    /// Total pressure in kPa
    pub fn pressure(&self) -> f32 {
        let total_moles = self.oxygen + self.nitrogen;
        total_moles * 8.314 * self.temperature / 1000.0
    }

    /// Is this cell pressurized?
    pub fn is_pressurized(&self) -> bool {
        self.pressure() > 10.0 // > 10 kPa considered pressurized
    }
}

/// A ship or station with bounded gas simulation
#[derive(Component)]
pub struct Ship {
    /// Unique name
    pub name: String,

    /// All blocks in this ship (position -> entity)
    pub blocks: HashMap<IVec3, Entity>,

    /// Gas state per cell (1:1 with block positions, plus interior air cells)
    pub gas: HashMap<IVec3, GasState>,

    /// Bounding box (min, max) in local coordinates
    pub bounds: (IVec3, IVec3),

    /// Cells that are interior (sealed from vacuum)
    pub interior_cells: HashSet<IVec3>,

    /// Cells that are "seal blocks" - touching both vacuum and pressurized interior
    pub seal_blocks: HashSet<IVec3>,

    /// World position of ship origin
    pub world_position: Vec3,

    /// Is the ship finalized (interior computed)?
    pub finalized: bool,
}

impl Ship {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            blocks: HashMap::new(),
            gas: HashMap::new(),
            bounds: (IVec3::ZERO, IVec3::ZERO),
            interior_cells: HashSet::new(),
            seal_blocks: HashSet::new(),
            world_position: Vec3::ZERO,
            finalized: false,
        }
    }

    /// Add a block to the ship
    pub fn add_block(&mut self, position: IVec3, entity: Entity) {
        self.blocks.insert(position, entity);
        self.update_bounds(position);
        self.finalized = false; // Need to recompute interior
    }

    /// Remove a block from the ship
    pub fn remove_block(&mut self, position: IVec3) -> Option<Entity> {
        self.finalized = false;
        self.blocks.remove(&position)
    }

    /// Update bounding box
    fn update_bounds(&mut self, pos: IVec3) {
        if self.blocks.len() == 1 {
            self.bounds = (pos, pos);
        } else {
            self.bounds.0 = self.bounds.0.min(pos);
            self.bounds.1 = self.bounds.1.max(pos);
        }
    }

    /// Convert local position to world position
    pub fn local_to_world(&self, local: IVec3) -> Vec3 {
        self.world_position + local.as_vec3() * BLOCK_SIZE
    }

    /// Convert world position to local position
    pub fn world_to_local(&self, world: Vec3) -> IVec3 {
        ((world - self.world_position) / BLOCK_SIZE).as_ivec3()
    }

    /// Finalize ship - compute interior cells and seal blocks
    pub fn finalize(&mut self, block_query: &Query<&PlacedBlock>, registry: &BlockRegistry) {
        // Clear previous computation
        self.interior_cells.clear();
        self.seal_blocks.clear();

        // Expand bounds by 1 for flood fill
        let min = self.bounds.0 - IVec3::ONE;
        let max = self.bounds.1 + IVec3::ONE;

        // Collect all cells in bounds
        let mut all_cells: HashSet<IVec3> = HashSet::new();
        for x in min.x..=max.x {
            for y in min.y..=max.y {
                for z in min.z..=max.z {
                    all_cells.insert(IVec3::new(x, y, z));
                }
            }
        }

        // Flood fill from exterior to find cells reachable from outside
        let mut exterior: HashSet<IVec3> = HashSet::new();
        let mut queue: Vec<IVec3> = Vec::new();

        // Start from all boundary cells
        for x in min.x..=max.x {
            for y in min.y..=max.y {
                queue.push(IVec3::new(x, y, min.z));
                queue.push(IVec3::new(x, y, max.z));
            }
            for z in min.z..=max.z {
                queue.push(IVec3::new(x, min.y, z));
                queue.push(IVec3::new(x, max.y, z));
            }
        }
        for y in min.y..=max.y {
            for z in min.z..=max.z {
                queue.push(IVec3::new(min.x, y, z));
                queue.push(IVec3::new(max.x, y, z));
            }
        }

        // Flood fill
        while let Some(pos) = queue.pop() {
            if !all_cells.contains(&pos) || exterior.contains(&pos) {
                continue;
            }

            // Check if this cell is blocked by a gas-sealing block
            if let Some(&entity) = self.blocks.get(&pos) {
                if let Ok(block) = block_query.get(entity) {
                    if block.blocks_gas(registry) {
                        continue; // Blocked, can't pass through
                    }
                }
            }

            exterior.insert(pos);

            // Add neighbors
            for dir in &DIRECTIONS {
                let neighbor = pos + *dir;
                if all_cells.contains(&neighbor) && !exterior.contains(&neighbor) {
                    queue.push(neighbor);
                }
            }
        }

        // Interior = all cells - exterior - solid blocks
        for cell in &all_cells {
            if !exterior.contains(cell) {
                // Check if it's a block position
                if let Some(&entity) = self.blocks.get(cell) {
                    if let Ok(block) = block_query.get(entity) {
                        if block.blocks_gas(registry) {
                            // This is a seal block if it touches exterior
                            for dir in &DIRECTIONS {
                                if exterior.contains(&(*cell + *dir)) {
                                    self.seal_blocks.insert(*cell);
                                    break;
                                }
                            }
                        } else {
                            // Non-sealing block in interior
                            self.interior_cells.insert(*cell);
                        }
                    }
                } else {
                    // Empty cell in interior = air
                    self.interior_cells.insert(*cell);
                }
            }
        }

        // Initialize gas in interior cells
        for cell in &self.interior_cells {
            if !self.gas.contains_key(cell) {
                self.gas.insert(*cell, GasState::vacuum());
            }
        }

        self.finalized = true;
        info!(
            "Ship '{}' finalized: {} interior cells, {} seal blocks",
            self.name,
            self.interior_cells.len(),
            self.seal_blocks.len()
        );
    }

    /// Pressurize all interior cells with atmosphere
    pub fn pressurize(&mut self) {
        for cell in &self.interior_cells {
            self.gas.insert(*cell, GasState::atmosphere());
        }
        info!("Ship '{}' pressurized: {} cells", self.name, self.interior_cells.len());
    }

    /// Handle a seal block being destroyed - triggers decompression
    pub fn on_seal_block_destroyed(&mut self, position: IVec3) {
        if self.seal_blocks.remove(&position) {
            info!("DECOMPRESSION at {:?}! Gas escaping...", position);
            // The cell is now open to vacuum
            // Gas simulation will handle the outflow
            self.gas.insert(position, GasState::vacuum());
        }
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

/// System to update block visuals when damaged
pub fn update_damaged_blocks(
    mut commands: Commands,
    registry: Res<BlockRegistry>,
    changed_blocks: Query<(Entity, &PlacedBlock), Changed<PlacedBlock>>,
    // TODO: Update mesh based on damage state
) {
    for (entity, block) in &changed_blocks {
        let health_pct = block.health_percent(&registry);
        if let Some(def) = registry.get(&block.block_id) {
            let model = def.model_for_health(health_pct);
            // TODO: Swap mesh to damage state model
            if health_pct <= 0.0 {
                info!("Block {:?} destroyed at {:?}", block.block_id, block.position);
            }
        }
    }
}

/// Event when a block is destroyed
#[derive(Event)]
pub struct BlockDestroyedEvent {
    pub position: IVec3,
    pub block_id: String,
    pub ship_id: Option<Entity>,
    pub was_seal_block: bool,
}
