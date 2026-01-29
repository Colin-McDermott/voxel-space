//! Block mesh generation
//!
//! Generates simple cube meshes for blocks until VOX models are created.

use super::{BlockRegistry, BLOCK_SIZE};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use std::collections::HashMap;

/// Resource containing pre-generated meshes for each block type
#[derive(Resource, Default)]
pub struct BlockMeshes {
    /// Mesh handles by block_id
    pub meshes: HashMap<String, Handle<Mesh>>,
    /// Material handles by block_id
    pub materials: HashMap<String, Handle<StandardMaterial>>,
}

/// System to generate block meshes on startup
pub fn generate_block_meshes(
    mut commands: Commands,
    registry: Res<BlockRegistry>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut block_meshes = BlockMeshes::default();

    for (id, def) in &registry.blocks {
        // Generate a simple cube mesh
        let mesh = create_block_mesh();
        let mesh_handle = meshes.add(mesh);
        block_meshes.meshes.insert(id.clone(), mesh_handle);

        // Generate material based on block type
        let material = create_block_material(id, def);
        let material_handle = materials.add(material);
        block_meshes.materials.insert(id.clone(), material_handle);

        // Also create damaged variants
        for (i, state) in def.damage_states.iter().enumerate() {
            let damaged_id = format!("{}_{}", id, i);
            let damaged_mesh = create_block_mesh();
            let damaged_mesh_handle = meshes.add(damaged_mesh);
            block_meshes.meshes.insert(damaged_id.clone(), damaged_mesh_handle);

            let damaged_material = create_damaged_material(id, def, state.health_percent);
            let damaged_material_handle = materials.add(damaged_material);
            block_meshes.materials.insert(damaged_id, damaged_material_handle);
        }
    }

    info!("Generated {} block meshes", block_meshes.meshes.len());
    commands.insert_resource(block_meshes);
}

/// Create a simple cube mesh for a block
fn create_block_mesh() -> Mesh {
    let size = BLOCK_SIZE * 0.98; // Slightly smaller for visual gaps
    let half = size / 2.0;

    // Vertices for a cube centered at origin
    let vertices = vec![
        // Front face
        [-half, -half,  half], [ half, -half,  half], [ half,  half,  half], [-half,  half,  half],
        // Back face
        [-half, -half, -half], [-half,  half, -half], [ half,  half, -half], [ half, -half, -half],
        // Top face
        [-half,  half, -half], [-half,  half,  half], [ half,  half,  half], [ half,  half, -half],
        // Bottom face
        [-half, -half, -half], [ half, -half, -half], [ half, -half,  half], [-half, -half,  half],
        // Right face
        [ half, -half, -half], [ half,  half, -half], [ half,  half,  half], [ half, -half,  half],
        // Left face
        [-half, -half, -half], [-half, -half,  half], [-half,  half,  half], [-half,  half, -half],
    ];

    let normals = vec![
        // Front
        [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0],
        // Back
        [0.0, 0.0, -1.0], [0.0, 0.0, -1.0], [0.0, 0.0, -1.0], [0.0, 0.0, -1.0],
        // Top
        [0.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 1.0, 0.0],
        // Bottom
        [0.0, -1.0, 0.0], [0.0, -1.0, 0.0], [0.0, -1.0, 0.0], [0.0, -1.0, 0.0],
        // Right
        [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0],
        // Left
        [-1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [-1.0, 0.0, 0.0],
    ];

    let indices = vec![
        0, 1, 2, 2, 3, 0,       // Front
        4, 5, 6, 6, 7, 4,       // Back
        8, 9, 10, 10, 11, 8,    // Top
        12, 13, 14, 14, 15, 12, // Bottom
        16, 17, 18, 18, 19, 16, // Right
        20, 21, 22, 22, 23, 20, // Left
    ];

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, bevy::render::render_asset::RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Create material for a block type
fn create_block_material(id: &str, _def: &super::BlockDef) -> StandardMaterial {
    let (base_color, emissive) = match id {
        "hull" => (Color::srgb(0.4, 0.4, 0.45), LinearRgba::BLACK),
        "hull_reinforced" => (Color::srgb(0.5, 0.5, 0.55), LinearRgba::BLACK),
        "interior" => (Color::srgb(0.6, 0.55, 0.5), LinearRgba::BLACK),
        "floor" => (Color::srgb(0.35, 0.35, 0.4), LinearRgba::BLACK),
        "glass" => (Color::srgba(0.7, 0.8, 0.9, 0.3), LinearRgba::BLACK),
        "light" => (Color::srgb(1.0, 0.95, 0.8), LinearRgba::new(1.0, 0.9, 0.7, 1.0)),
        _ => (Color::srgb(0.5, 0.5, 0.5), LinearRgba::BLACK),
    };

    StandardMaterial {
        base_color,
        emissive,
        alpha_mode: if id == "glass" { AlphaMode::Blend } else { AlphaMode::Opaque },
        ..default()
    }
}

/// Create damaged material variant
fn create_damaged_material(id: &str, _def: &super::BlockDef, health_percent: u8) -> StandardMaterial {
    let mut mat = create_block_material(id, _def);

    // Darken and redden based on damage
    let damage_factor = 1.0 - (health_percent as f32 / 100.0);
    let base = mat.base_color.to_linear();

    mat.base_color = Color::linear_rgb(
        (base.red * (1.0 - damage_factor * 0.5) + damage_factor * 0.3).min(1.0),
        base.green * (1.0 - damage_factor * 0.7),
        base.blue * (1.0 - damage_factor * 0.7),
    );

    // Destroyed blocks are very dark
    if health_percent == 0 {
        mat.base_color = Color::srgb(0.1, 0.1, 0.1);
    }

    mat
}
