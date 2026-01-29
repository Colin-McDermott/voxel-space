//! Block definition registry
//!
//! Loads block definitions from JSON files in assets/blocks/

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Definition of a block type (loaded from JSON)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlockDef {
    /// Unique identifier (e.g., "hull", "interior", "glass")
    pub id: String,

    /// Display name
    pub name: String,

    /// Does this block seal atmosphere? (Hull = true, Interior = false)
    pub blocks_gas: bool,

    /// Is this block structural? (affects ship integrity)
    pub is_structural: bool,

    /// Maximum health points
    pub max_health: f32,

    /// Mass in kg
    pub mass: f32,

    /// Damage states - maps health percentage to VOX model
    /// e.g., { 100: "hull.vox", 75: "hull_dmg1.vox", 25: "hull_dmg2.vox", 0: "hull_destroyed.vox" }
    pub damage_states: Vec<DamageState>,

    /// Category for UI grouping
    #[serde(default)]
    pub category: BlockCategory,

    /// Optional ports on this block (for machines)
    #[serde(default)]
    pub ports: Vec<String>,
}

/// A damage state with health threshold and model
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DamageState {
    /// Health percentage threshold (100 = pristine, 0 = destroyed)
    pub health_percent: u8,

    /// VOX model file for this state
    pub model: String,

    /// Does this state still block gas? (destroyed usually = false)
    #[serde(default = "default_true")]
    pub blocks_gas: bool,
}

fn default_true() -> bool { true }

/// Block categories for UI organization
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum BlockCategory {
    #[default]
    Structure,
    Interior,
    Utility,
    Machine,
    Decoration,
}

impl BlockDef {
    /// Get the VOX model for the current health level
    pub fn model_for_health(&self, health_percent: f32) -> &str {
        for state in &self.damage_states {
            if health_percent >= state.health_percent as f32 {
                return &state.model;
            }
        }
        // Fallback to last state (destroyed)
        self.damage_states.last()
            .map(|s| s.model.as_str())
            .unwrap_or("")
    }

    /// Check if block still seals gas at current health
    pub fn blocks_gas_at_health(&self, health_percent: f32) -> bool {
        for state in &self.damage_states {
            if health_percent >= state.health_percent as f32 {
                return state.blocks_gas;
            }
        }
        false
    }
}

/// Registry of all block definitions
#[derive(Resource, Default)]
pub struct BlockRegistry {
    /// Block definitions by ID
    pub blocks: HashMap<String, BlockDef>,

    /// Ordered list of block IDs for cycling in build mode
    pub build_order: Vec<String>,
}

impl BlockRegistry {
    /// Get a block definition by ID
    pub fn get(&self, id: &str) -> Option<&BlockDef> {
        self.blocks.get(id)
    }

    /// Get all blocks in a category
    pub fn by_category(&self, category: BlockCategory) -> Vec<&BlockDef> {
        self.blocks.values()
            .filter(|b| b.category == category)
            .collect()
    }

    /// Get the next block ID in build order
    pub fn next_block(&self, current: &str) -> Option<&str> {
        let current_idx = self.build_order.iter().position(|id| id == current)?;
        let next_idx = (current_idx + 1) % self.build_order.len();
        self.build_order.get(next_idx).map(|s| s.as_str())
    }
}

/// System to load block definitions on startup
pub fn load_block_definitions(mut registry: ResMut<BlockRegistry>) {
    let blocks_path = Path::new("assets/blocks");

    // Create default blocks if directory doesn't exist
    if !blocks_path.exists() {
        info!("Creating default block definitions...");
        create_default_blocks(&mut registry);
        return;
    }

    // Load from JSON files
    if let Ok(entries) = fs::read_dir(blocks_path) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.extension().map(|e| e == "json").unwrap_or(false) {
                if let Ok(content) = fs::read_to_string(&path) {
                    match serde_json::from_str::<BlockDef>(&content) {
                        Ok(block) => {
                            info!("Loaded block definition: {}", block.id);
                            registry.build_order.push(block.id.clone());
                            registry.blocks.insert(block.id.clone(), block);
                        }
                        Err(e) => {
                            warn!("Failed to parse {:?}: {}", path, e);
                        }
                    }
                }
            }
        }
    }

    // If no blocks loaded, create defaults
    if registry.blocks.is_empty() {
        info!("No block definitions found, creating defaults...");
        create_default_blocks(&mut registry);
    }

    info!("Block registry: {} blocks loaded", registry.blocks.len());
}

/// Create default block definitions
fn create_default_blocks(registry: &mut BlockRegistry) {
    // Hull - exterior structural block
    let hull = BlockDef {
        id: "hull".to_string(),
        name: "Hull".to_string(),
        blocks_gas: true,
        is_structural: true,
        max_health: 100.0,
        mass: 50.0,
        damage_states: vec![
            DamageState { health_percent: 75, model: "hull.vox".to_string(), blocks_gas: true },
            DamageState { health_percent: 25, model: "hull_dmg1.vox".to_string(), blocks_gas: true },
            DamageState { health_percent: 1, model: "hull_dmg2.vox".to_string(), blocks_gas: true },
            DamageState { health_percent: 0, model: "hull_destroyed.vox".to_string(), blocks_gas: false },
        ],
        category: BlockCategory::Structure,
        ports: vec![],
    };

    // Reinforced Hull - stronger exterior
    let hull_reinforced = BlockDef {
        id: "hull_reinforced".to_string(),
        name: "Reinforced Hull".to_string(),
        blocks_gas: true,
        is_structural: true,
        max_health: 200.0,
        mass: 100.0,
        damage_states: vec![
            DamageState { health_percent: 75, model: "hull_reinforced.vox".to_string(), blocks_gas: true },
            DamageState { health_percent: 25, model: "hull_reinforced_dmg1.vox".to_string(), blocks_gas: true },
            DamageState { health_percent: 1, model: "hull_reinforced_dmg2.vox".to_string(), blocks_gas: true },
            DamageState { health_percent: 0, model: "hull_destroyed.vox".to_string(), blocks_gas: false },
        ],
        category: BlockCategory::Structure,
        ports: vec![],
    };

    // Interior Wall - doesn't seal, safe to destroy
    let interior = BlockDef {
        id: "interior".to_string(),
        name: "Interior Wall".to_string(),
        blocks_gas: false,  // Key difference!
        is_structural: false,
        max_health: 50.0,
        mass: 20.0,
        damage_states: vec![
            DamageState { health_percent: 50, model: "interior.vox".to_string(), blocks_gas: false },
            DamageState { health_percent: 0, model: "interior_destroyed.vox".to_string(), blocks_gas: false },
        ],
        category: BlockCategory::Interior,
        ports: vec![],
    };

    // Floor - walkable surface
    let floor = BlockDef {
        id: "floor".to_string(),
        name: "Floor".to_string(),
        blocks_gas: false,
        is_structural: true,
        max_health: 75.0,
        mass: 30.0,
        damage_states: vec![
            DamageState { health_percent: 50, model: "floor.vox".to_string(), blocks_gas: false },
            DamageState { health_percent: 0, model: "floor_destroyed.vox".to_string(), blocks_gas: false },
        ],
        category: BlockCategory::Structure,
        ports: vec![],
    };

    // Glass - transparent, seals gas, fragile
    let glass = BlockDef {
        id: "glass".to_string(),
        name: "Glass".to_string(),
        blocks_gas: true,
        is_structural: false,
        max_health: 25.0,
        mass: 15.0,
        damage_states: vec![
            DamageState { health_percent: 50, model: "glass.vox".to_string(), blocks_gas: true },
            DamageState { health_percent: 0, model: "glass_destroyed.vox".to_string(), blocks_gas: false },
        ],
        category: BlockCategory::Structure,
        ports: vec![],
    };

    // Light - emissive block
    let light = BlockDef {
        id: "light".to_string(),
        name: "Light".to_string(),
        blocks_gas: false,
        is_structural: false,
        max_health: 20.0,
        mass: 5.0,
        damage_states: vec![
            DamageState { health_percent: 1, model: "light.vox".to_string(), blocks_gas: false },
            DamageState { health_percent: 0, model: "light_destroyed.vox".to_string(), blocks_gas: false },
        ],
        category: BlockCategory::Utility,
        ports: vec![],
    };

    // Add to registry in build order
    for block in [hull, hull_reinforced, interior, floor, glass, light] {
        registry.build_order.push(block.id.clone());
        registry.blocks.insert(block.id.clone(), block);
    }

    // Save defaults to disk for user to edit
    save_default_blocks(registry);
}

/// Save default block definitions to assets/blocks/
fn save_default_blocks(registry: &BlockRegistry) {
    let blocks_path = Path::new("assets/blocks");
    if fs::create_dir_all(blocks_path).is_err() {
        warn!("Could not create assets/blocks directory");
        return;
    }

    for block in registry.blocks.values() {
        let path = blocks_path.join(format!("{}.json", block.id));
        if let Ok(json) = serde_json::to_string_pretty(block) {
            if fs::write(&path, json).is_ok() {
                info!("Saved block definition: {:?}", path);
            }
        }
    }
}
