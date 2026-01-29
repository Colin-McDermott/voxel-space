// Block instancing for better GPU performance
//
// Instead of spawning each block as a separate entity (1 draw call each),
// this batches blocks by material type into combined meshes (1 draw call per type).
//
// This can take 82,808 draw calls down to ~6 (one per block type).

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::collections::HashMap;

use super::{BlockRegistry, PlacedBlock, Ship, BLOCK_SIZE};

/// Component marking a batched mesh for a block type
#[derive(Component)]
pub struct BatchedBlockMesh {
    pub block_type: String,
    pub ship_entity: Entity,
}

/// Generate a cube mesh at a specific position
fn cube_mesh_at(pos: Vec3, size: f32) -> (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<u32>) {
    let s = size / 2.0;
    let p = pos;

    // 8 vertices of cube
    let v = [
        [p.x - s, p.y - s, p.z + s], // 0: front-bottom-left
        [p.x + s, p.y - s, p.z + s], // 1: front-bottom-right
        [p.x + s, p.y + s, p.z + s], // 2: front-top-right
        [p.x - s, p.y + s, p.z + s], // 3: front-top-left
        [p.x - s, p.y - s, p.z - s], // 4: back-bottom-left
        [p.x + s, p.y - s, p.z - s], // 5: back-bottom-right
        [p.x + s, p.y + s, p.z - s], // 6: back-top-right
        [p.x - s, p.y + s, p.z - s], // 7: back-top-left
    ];

    // Vertices with normals for each face (24 vertices total)
    let vertices = vec![
        // Front (+Z)
        v[0], v[1], v[2], v[3],
        // Back (-Z)
        v[5], v[4], v[7], v[6],
        // Top (+Y)
        v[3], v[2], v[6], v[7],
        // Bottom (-Y)
        v[4], v[5], v[1], v[0],
        // Right (+X)
        v[1], v[5], v[6], v[2],
        // Left (-X)
        v[4], v[0], v[3], v[7],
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

    // Indices for 6 faces (2 triangles each)
    let indices = vec![
        0, 1, 2, 0, 2, 3,       // Front
        4, 5, 6, 4, 6, 7,       // Back
        8, 9, 10, 8, 10, 11,    // Top
        12, 13, 14, 12, 14, 15, // Bottom
        16, 17, 18, 16, 18, 19, // Right
        20, 21, 22, 20, 22, 23, // Left
    ];

    (vertices, normals, indices)
}

/// Build a batched mesh for blocks of a given type
pub fn build_batched_mesh(
    positions: &[Vec3],
) -> Mesh {
    let mut all_vertices: Vec<[f32; 3]> = Vec::with_capacity(positions.len() * 24);
    let mut all_normals: Vec<[f32; 3]> = Vec::with_capacity(positions.len() * 24);
    let mut all_indices: Vec<u32> = Vec::with_capacity(positions.len() * 36);

    for pos in positions {
        let (verts, norms, idxs) = cube_mesh_at(*pos, BLOCK_SIZE);
        let base = all_vertices.len() as u32;

        all_vertices.extend(verts);
        all_normals.extend(norms);
        all_indices.extend(idxs.iter().map(|i| i + base));
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, all_vertices);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, all_normals);
    mesh.insert_indices(Indices::U32(all_indices));
    mesh
}

/// Get material color for a block type (matches meshes.rs logic)
fn get_block_material(block_id: &str) -> StandardMaterial {
    let (base_color, emissive) = match block_id {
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
        alpha_mode: if block_id == "glass" { AlphaMode::Blend } else { AlphaMode::Opaque },
        ..default()
    }
}

/// System to batch ship blocks into combined meshes
/// Call this after ship is finalized for better performance
pub fn batch_ship_blocks(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    ships: Query<(Entity, &Ship)>,
    blocks: Query<(Entity, &PlacedBlock, &Transform)>,
    registry: Res<BlockRegistry>,
    existing_batches: Query<Entity, With<BatchedBlockMesh>>,
    mut ran: Local<bool>,
) {
    if *ran {
        return;
    }

    let ship_count = ships.iter().count();
    if ship_count == 0 {
        return; // No ships yet
    }

    for (ship_entity, ship) in &ships {
        if !ship.finalized {
            info!("Ship '{}' not finalized yet, waiting...", ship.name);
            return; // Wait for finalization
        }

        info!("Batching blocks for ship '{}'...", ship.name);

        // Group block positions by type
        let mut blocks_by_type: HashMap<String, Vec<Vec3>> = HashMap::new();

        for (block_entity, block, transform) in &blocks {
            if ship.blocks.values().any(|e| *e == block_entity) {
                blocks_by_type
                    .entry(block.block_id.clone())
                    .or_default()
                    .push(transform.translation);
            }
        }

        // Remove old individual block entities (keep the data but remove rendering)
        for (block_entity, block, _) in &blocks {
            if ship.blocks.values().any(|e| *e == block_entity) {
                // Remove mesh components but keep PlacedBlock for game logic
                commands.entity(block_entity).remove::<Mesh3d>();
                commands.entity(block_entity).remove::<MeshMaterial3d<StandardMaterial>>();
            }
        }

        // Create batched meshes
        for (block_id, positions) in &blocks_by_type {
            let batched_mesh = build_batched_mesh(positions);
            let mesh_handle = meshes.add(batched_mesh);

            let material = get_block_material(block_id);
            let material_handle = materials.add(material);

            commands.spawn((
                Mesh3d(mesh_handle),
                MeshMaterial3d(material_handle),
                Transform::default(),
                BatchedBlockMesh {
                    block_type: block_id.clone(),
                    ship_entity,
                },
            ));

            info!("  Batched {} '{}' blocks into 1 mesh", positions.len(), block_id);
        }

        *ran = true;
        info!("Block batching complete - reduced draw calls from {} to {}",
            ship.blocks.len(), blocks_by_type.len());
    }
}
