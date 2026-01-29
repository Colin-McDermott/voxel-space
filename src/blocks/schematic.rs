//! Ship schematic serialization for save/load functionality
//!
//! Schematics are JSON files that store a ship's blocks for persistence.
//! Ships can be saved to `assets/ships/` or `saves/` directories.

use super::{PlacedBlock, Ship, BLOCK_SIZE};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Serializable ship schematic
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ShipSchematic {
    /// Schematic format version
    pub version: u32,
    /// Ship name
    pub name: String,
    /// All blocks in the ship
    pub blocks: Vec<SchematicBlock>,
    /// Bounding box (min, max)
    pub bounds: (IVec3, IVec3),
    /// Additional metadata
    #[serde(default)]
    pub metadata: SchematicMetadata,
}

/// A single block in a schematic
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SchematicBlock {
    /// Position in ship-local coordinates
    pub position: IVec3,
    /// Block type ID
    pub block_id: String,
    /// Rotation (0-3)
    #[serde(default)]
    pub rotation: u8,
}

/// Optional metadata for schematics
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SchematicMetadata {
    /// Author name
    #[serde(default)]
    pub author: String,
    /// Description
    #[serde(default)]
    pub description: String,
    /// Creation timestamp (Unix epoch)
    #[serde(default)]
    pub created_at: u64,
    /// Total block count
    #[serde(default)]
    pub block_count: usize,
}

impl ShipSchematic {
    /// Current schematic format version
    pub const VERSION: u32 = 1;

    /// Create a schematic from a ship and its blocks
    pub fn from_ship(ship: &Ship, blocks: &Query<&PlacedBlock>) -> Self {
        let mut schematic_blocks = Vec::new();

        for (&position, &entity) in &ship.blocks {
            if let Ok(placed) = blocks.get(entity) {
                schematic_blocks.push(SchematicBlock {
                    position,
                    block_id: placed.block_id.clone(),
                    rotation: placed.rotation,
                });
            }
        }

        let block_count = schematic_blocks.len();

        Self {
            version: Self::VERSION,
            name: ship.name.clone(),
            blocks: schematic_blocks,
            bounds: ship.bounds,
            metadata: SchematicMetadata {
                block_count,
                created_at: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
                ..default()
            },
        }
    }

    /// Save schematic to a JSON file
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), SchematicError> {
        let path = path.as_ref();

        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;

        info!("Saved ship schematic to {:?}", path);
        Ok(())
    }

    /// Load schematic from a JSON file
    pub fn load(path: impl AsRef<Path>) -> Result<Self, SchematicError> {
        let path = path.as_ref();
        let json = fs::read_to_string(path)?;
        let schematic: Self = serde_json::from_str(&json)?;

        // Version check
        if schematic.version > Self::VERSION {
            return Err(SchematicError::VersionMismatch {
                file_version: schematic.version,
                max_supported: Self::VERSION,
            });
        }

        info!("Loaded ship schematic from {:?}: '{}' with {} blocks",
            path, schematic.name, schematic.blocks.len());
        Ok(schematic)
    }

    /// Get a default save path for this schematic
    pub fn default_save_path(&self) -> std::path::PathBuf {
        let sanitized_name = self.name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .collect::<String>();

        std::path::PathBuf::from("saves")
            .join("ships")
            .join(format!("{}.json", sanitized_name))
    }
}

/// Errors that can occur during schematic operations
#[derive(Debug)]
pub enum SchematicError {
    Io(std::io::Error),
    Json(serde_json::Error),
    VersionMismatch { file_version: u32, max_supported: u32 },
}

impl From<std::io::Error> for SchematicError {
    fn from(e: std::io::Error) -> Self {
        SchematicError::Io(e)
    }
}

impl From<serde_json::Error> for SchematicError {
    fn from(e: serde_json::Error) -> Self {
        SchematicError::Json(e)
    }
}

impl std::fmt::Display for SchematicError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SchematicError::Io(e) => write!(f, "IO error: {}", e),
            SchematicError::Json(e) => write!(f, "JSON error: {}", e),
            SchematicError::VersionMismatch { file_version, max_supported } => {
                write!(f, "Schematic version {} not supported (max {})", file_version, max_supported)
            }
        }
    }
}

impl std::error::Error for SchematicError {}

/// Extension trait for Ship to add save/load methods
pub trait ShipPersistence {
    /// Save this ship to a schematic file
    fn save_schematic(&self, path: impl AsRef<Path>, blocks: &Query<&PlacedBlock>) -> Result<(), SchematicError>;

    /// Get the default save path for this ship
    fn default_save_path(&self) -> std::path::PathBuf;
}

impl ShipPersistence for Ship {
    fn save_schematic(&self, path: impl AsRef<Path>, blocks: &Query<&PlacedBlock>) -> Result<(), SchematicError> {
        let schematic = ShipSchematic::from_ship(self, blocks);
        schematic.save(path)
    }

    fn default_save_path(&self) -> std::path::PathBuf {
        let sanitized_name = self.name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .collect::<String>();

        std::path::PathBuf::from("saves")
            .join("ships")
            .join(format!("{}.json", sanitized_name))
    }
}

/// Spawn a ship from a schematic
pub fn spawn_ship_from_schematic(
    commands: &mut Commands,
    schematic: &ShipSchematic,
    world_position: Vec3,
    registry: &super::BlockRegistry,
    meshes: &super::BlockMeshes,
    mut voxel_world: Option<&mut crate::world::VoxelWorld>,
) -> Option<Entity> {
    let mut ship = Ship::new(&schematic.name);
    ship.world_position = world_position;
    ship.bounds = schematic.bounds;

    // Spawn all blocks
    for block in &schematic.blocks {
        let Some(def) = registry.get(&block.block_id) else {
            warn!("Unknown block type in schematic: {}", block.block_id);
            continue;
        };

        let Some(mesh_handle) = meshes.meshes.get(&block.block_id) else { continue };
        let Some(material_handle) = meshes.materials.get(&block.block_id) else { continue };

        let block_world_pos = world_position + Vec3::new(
            block.position.x as f32 * BLOCK_SIZE,
            block.position.y as f32 * BLOCK_SIZE,
            block.position.z as f32 * BLOCK_SIZE,
        );

        let block_entity = commands.spawn((
            Mesh3d(mesh_handle.clone()),
            MeshMaterial3d(material_handle.clone()),
            Transform::from_translation(block_world_pos),
            PlacedBlock {
                block_id: block.block_id.clone(),
                position: block.position,
                health: def.max_health,
                rotation: block.rotation,
                ship_id: None, // Will be set after ship entity is spawned
            },
        )).id();

        ship.add_block(block.position, block_entity);

        // Add to VoxelWorld for collision detection
        if let Some(ref mut vw) = voxel_world.as_deref_mut() {
            let voxel_type = match block.block_id.as_str() {
                "floor" => crate::world::BlockType::Floor,
                "hull" => crate::world::BlockType::Hull,
                "hull_reinforced" => crate::world::BlockType::HullReinforced,
                "glass" => crate::world::BlockType::Glass,
                "light" => crate::world::BlockType::Light,
                _ => crate::world::BlockType::Hull,
            };
            vw.set_voxel(block.position, Some(crate::world::Voxel::new(voxel_type)));
        }
    }

    // Log collision data for debugging
    if let Some(ref vw) = voxel_world {
        info!("Added {} blocks to VoxelWorld for collision", schematic.blocks.len());
    }

    if ship.blocks.is_empty() {
        warn!("No valid blocks in schematic, not spawning ship");
        return None;
    }

    // Spawn ship entity
    let ship_entity = commands.spawn((
        ship,
        Transform::from_translation(world_position),
        Visibility::default(),
    )).id();

    info!("Spawned ship '{}' from schematic with {} blocks",
        schematic.name, schematic.blocks.len());

    Some(ship_entity)
}

/// System to handle ship save/load hotkeys
pub fn ship_save_load_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    ships: Query<(&Ship, Entity)>,
    blocks: Query<&PlacedBlock>,
    active_ship: Res<super::ActiveShip>,
) {
    // Ctrl+S to save
    if keyboard.just_pressed(KeyCode::KeyS)
        && (keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight))
    {
        if let Some(ship_entity) = active_ship.ship_entity {
            if let Ok((ship, _)) = ships.get(ship_entity) {
                let path = ship.default_save_path();
                match ship.save_schematic(&path, &blocks) {
                    Ok(()) => info!("Ship saved to {:?}", path),
                    Err(e) => error!("Failed to save ship: {}", e),
                }
            }
        } else {
            info!("No active ship to save");
        }
    }
}

/// List available ship schematics in the saves directory
pub fn list_saved_ships() -> Vec<std::path::PathBuf> {
    let ships_dir = std::path::Path::new("saves/ships");
    if !ships_dir.exists() {
        return Vec::new();
    }

    fs::read_dir(ships_dir)
        .ok()
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().map(|e| e == "json").unwrap_or(false))
                .collect()
        })
        .unwrap_or_default()
}
