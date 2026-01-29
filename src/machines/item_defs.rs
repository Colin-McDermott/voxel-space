// Item Definition System
// Combines voxel models (.vox) with behavior definitions (.json)
//
// Example: An airlock would have:
//   - airlock.vox (visual model)
//   - airlock.json (behavior: door positions, pressure sealing, etc.)

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Item definition loaded from JSON
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemDefinition {
    /// Display name
    pub name: String,

    /// Item category
    #[serde(default)]
    pub category: ItemCategory,

    /// Size in ship voxels (0.25 units each)
    /// e.g., [4, 4, 4] = 1x1x1 meter block
    pub ship_size: [u32; 3],

    /// Scale of the vox model relative to ship voxels
    /// e.g., 4.0 means 4 vox voxels = 1 ship voxel
    #[serde(default = "default_vox_scale")]
    pub vox_scale: f32,

    /// Functional components
    #[serde(default)]
    pub components: Vec<ItemComponent>,

    /// Connection points for pipes, wires, etc.
    #[serde(default)]
    pub connections: Vec<ConnectionPoint>,

    /// Interaction points (where player can press E)
    #[serde(default)]
    pub interactions: Vec<InteractionPoint>,

    /// States for animated/stateful items
    #[serde(default)]
    pub states: Vec<ItemState>,

    /// Tags for filtering/searching
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_vox_scale() -> f32 {
    4.0
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ItemCategory {
    #[default]
    Decoration,
    Structure,
    Door,
    Airlock,
    Machine,
    Storage,
    LifeSupport,
    Power,
    Control,
}

/// Functional component attached to an item
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ItemComponent {
    /// A door that can open/close
    Door {
        /// Voxel positions that move when door opens
        voxels: Vec<[i32; 3]>,
        /// Direction door moves when opening
        open_direction: [f32; 3],
        /// How far it moves (in vox voxels)
        open_distance: f32,
    },

    /// Pressure seal - prevents gas flow when closed
    PressureSeal {
        /// Which face is sealed ("+x", "-x", "+y", "-y", "+z", "-z")
        face: String,
    },

    /// Light source
    Light {
        position: [f32; 3],
        color: [f32; 3],
        intensity: f32,
    },

    /// Tank for storing fluids/gases
    Tank {
        capacity: f32,
        contents: String, // "oxygen", "nitrogen", etc.
    },

    /// Machine that processes something
    Processor {
        power_required: f32,
        input: String,
        output: String,
        rate: f32,
    },
}

/// Connection point for pipes, wires, etc.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionPoint {
    /// Position relative to item origin (in ship voxels)
    pub position: [f32; 3],

    /// Direction the connection faces
    pub direction: [f32; 3],

    /// Type of connection
    #[serde(rename = "type")]
    pub conn_type: ConnectionType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionType {
    Pipe,       // Fluid/gas transfer
    Wire,       // Power
    Data,       // Control signals
    Structural, // Physical attachment
}

/// Player interaction point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InteractionPoint {
    /// Position relative to item origin
    pub position: [f32; 3],

    /// What happens on interaction
    pub action: InteractionAction,

    /// Text shown to player
    #[serde(default)]
    pub prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InteractionAction {
    Toggle,           // Toggle state (door open/close)
    Cycle,            // Cycle through states
    OpenMenu,         // Open a menu/UI
    Activate,         // One-shot activation
}

/// State for animated items
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemState {
    pub name: String,
    /// Duration to transition to this state (seconds)
    #[serde(default)]
    pub transition_time: f32,
}

/// Registry of all item definitions
#[derive(Resource, Default)]
pub struct ItemDefRegistry {
    pub definitions: HashMap<String, ItemDefinition>,
}

/// Load item definitions from assets/items/*.json
pub fn load_item_definitions(mut registry: ResMut<ItemDefRegistry>) {
    let items_path = std::path::Path::new("assets/items");

    if !items_path.exists() {
        return;
    }

    if let Ok(entries) = std::fs::read_dir(items_path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map_or(false, |ext| ext == "json") {
                if let Some(def) = load_definition_file(&path) {
                    let name = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("unknown")
                        .to_string();
                    info!("Loaded item definition '{}': {:?}", name, def.category);
                    registry.definitions.insert(name, def);
                }
            }
        }
    }

    info!("Loaded {} item definitions", registry.definitions.len());
}

fn load_definition_file(path: &PathBuf) -> Option<ItemDefinition> {
    let content = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str(&content) {
        Ok(def) => Some(def),
        Err(e) => {
            warn!("Failed to parse item definition {:?}: {}", path, e);
            None
        }
    }
}

/// Create example item definitions
pub fn create_example_definitions() {
    let items_path = std::path::Path::new("assets/items");

    // Airlock definition
    let airlock_def = ItemDefinition {
        name: "Standard Airlock".to_string(),
        category: ItemCategory::Airlock,
        ship_size: [4, 4, 8], // 1x1x2 meters
        vox_scale: 4.0,
        components: vec![
            ItemComponent::Door {
                voxels: vec![[6, 0, 2], [6, 1, 2], [6, 2, 2], [6, 3, 2],
                            [7, 0, 2], [7, 1, 2], [7, 2, 2], [7, 3, 2]],
                open_direction: [0.0, 1.0, 0.0],
                open_distance: 4.0,
            },
            ItemComponent::Door {
                voxels: vec![[6, 0, 5], [6, 1, 5], [6, 2, 5], [6, 3, 5],
                            [7, 0, 5], [7, 1, 5], [7, 2, 5], [7, 3, 5]],
                open_direction: [0.0, 1.0, 0.0],
                open_distance: 4.0,
            },
            ItemComponent::PressureSeal { face: "-z".to_string() },
            ItemComponent::PressureSeal { face: "+z".to_string() },
            ItemComponent::Light {
                position: [0.5, 0.9, 0.5],
                color: [1.0, 0.3, 0.3],
                intensity: 2.0,
            },
        ],
        connections: vec![
            ConnectionPoint {
                position: [0.5, 0.5, 0.0],
                direction: [0.0, 0.0, -1.0],
                conn_type: ConnectionType::Structural,
            },
            ConnectionPoint {
                position: [0.5, 0.5, 2.0],
                direction: [0.0, 0.0, 1.0],
                conn_type: ConnectionType::Structural,
            },
        ],
        interactions: vec![
            InteractionPoint {
                position: [0.0, 0.5, 0.25],
                action: InteractionAction::Cycle,
                prompt: "Cycle Airlock".to_string(),
            },
            InteractionPoint {
                position: [0.0, 0.5, 1.75],
                action: InteractionAction::Cycle,
                prompt: "Cycle Airlock".to_string(),
            },
        ],
        states: vec![
            ItemState { name: "inner_open".to_string(), transition_time: 1.0 },
            ItemState { name: "cycling".to_string(), transition_time: 3.0 },
            ItemState { name: "outer_open".to_string(), transition_time: 1.0 },
            ItemState { name: "sealed".to_string(), transition_time: 1.0 },
        ],
        tags: vec!["door".to_string(), "airlock".to_string(), "pressure".to_string()],
    };

    // Simple door definition
    let door_def = ItemDefinition {
        name: "Sliding Door".to_string(),
        category: ItemCategory::Door,
        ship_size: [4, 4, 1], // 1x1x0.25 meters
        vox_scale: 4.0,
        components: vec![
            ItemComponent::Door {
                voxels: vec![], // All voxels move
                open_direction: [0.0, 1.0, 0.0],
                open_distance: 4.0,
            },
        ],
        connections: vec![],
        interactions: vec![
            InteractionPoint {
                position: [0.0, 0.5, 0.0],
                action: InteractionAction::Toggle,
                prompt: "Open/Close Door".to_string(),
            },
        ],
        states: vec![
            ItemState { name: "closed".to_string(), transition_time: 0.0 },
            ItemState { name: "open".to_string(), transition_time: 0.5 },
        ],
        tags: vec!["door".to_string()],
    };

    // Write examples
    let _ = std::fs::write(
        items_path.join("airlock.json"),
        serde_json::to_string_pretty(&airlock_def).unwrap(),
    );
    let _ = std::fs::write(
        items_path.join("sliding_door_def.json"),
        serde_json::to_string_pretty(&door_def).unwrap(),
    );

    info!("Created example item definitions");
}
