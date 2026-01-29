use crate::world::{ChunkEntity, SolidChunk, VoxelWorld, CHUNK_SIZE, VOXEL_SIZE};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::tasks::ComputeTaskPool;

/// Neighbor chunks for boundary face culling
#[derive(Clone, Default)]
struct NeighborChunks {
    pos_x: Option<SolidChunk>,
    neg_x: Option<SolidChunk>,
    pos_y: Option<SolidChunk>,
    neg_y: Option<SolidChunk>,
    pos_z: Option<SolidChunk>,
    neg_z: Option<SolidChunk>,
}

/// Max chunks to process per frame for smooth performance
const MAX_CHUNKS_PER_FRAME: usize = 8;

/// System that generates meshes for dirty chunks using parallel processing
pub fn mesh_generation_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut world: ResMut<VoxelWorld>,
    chunk_entities: Query<(Entity, &ChunkEntity, &Mesh3d)>,
) {
    let mut dirty_chunks = world.get_dirty_chunks();

    if dirty_chunks.is_empty() {
        return;
    }

    // Limit chunks per frame for smooth performance
    dirty_chunks.truncate(MAX_CHUNKS_PER_FRAME);

    // Collect chunk data with neighbors for parallel meshing
    let chunk_data: Vec<_> = dirty_chunks
        .iter()
        .filter_map(|&chunk_pos| {
            world.chunks.get(&chunk_pos).map(|chunk| {
                // Collect neighbor chunks for boundary checking
                let neighbors = NeighborChunks {
                    pos_x: world.chunks.get(&(chunk_pos + IVec3::X)).cloned(),
                    neg_x: world.chunks.get(&(chunk_pos - IVec3::X)).cloned(),
                    pos_y: world.chunks.get(&(chunk_pos + IVec3::Y)).cloned(),
                    neg_y: world.chunks.get(&(chunk_pos - IVec3::Y)).cloned(),
                    pos_z: world.chunks.get(&(chunk_pos + IVec3::Z)).cloned(),
                    neg_z: world.chunks.get(&(chunk_pos - IVec3::Z)).cloned(),
                };
                (chunk_pos, chunk.clone(), chunk.is_empty(), neighbors)
            })
        })
        .collect();

    // Generate meshes in parallel using compute task pool
    let task_pool = ComputeTaskPool::get();

    let generated_meshes: Vec<_> = task_pool.scope(|s| {
        for (chunk_pos, chunk, is_empty, neighbors) in &chunk_data {
            let chunk_pos = *chunk_pos;
            let is_empty = *is_empty;
            let neighbors = neighbors.clone();
            s.spawn(async move {
                if is_empty {
                    (chunk_pos, None)
                } else {
                    let mesh = generate_chunk_mesh_with_neighbors(chunk, &neighbors);
                    (chunk_pos, Some(mesh))
                }
            });
        }
    });

    // Apply results on main thread
    for (chunk_pos, mesh_opt) in generated_meshes {
        let existing_entity = chunk_entities
            .iter()
            .find(|(_, ce, _)| ce.position == chunk_pos)
            .map(|(e, _, _)| e);

        match mesh_opt {
            None => {
                // Remove empty chunk entity
                if let Some(entity) = existing_entity {
                    commands.entity(entity).despawn();
                }
            }
            Some(mesh) => {
                let mesh_handle = meshes.add(mesh);

                if let Some(entity) = existing_entity {
                    commands.entity(entity).insert(Mesh3d(mesh_handle));
                } else {
                    let world_pos = Vec3::new(
                        chunk_pos.x as f32 * CHUNK_SIZE as f32 * VOXEL_SIZE,
                        chunk_pos.y as f32 * CHUNK_SIZE as f32 * VOXEL_SIZE,
                        chunk_pos.z as f32 * CHUNK_SIZE as f32 * VOXEL_SIZE,
                    );

                    info!("Spawning chunk mesh at {:?} (world pos {:?})", chunk_pos, world_pos);

                    commands.spawn((
                        Mesh3d(mesh_handle),
                        MeshMaterial3d(materials.add(StandardMaterial {
                            base_color: Color::srgb(0.6, 0.6, 0.65),
                            perceptual_roughness: 0.8,
                            metallic: 0.2,
                            ..default()
                        })),
                        Transform::from_translation(world_pos),
                        ChunkEntity { position: chunk_pos },
                    ));
                }
            }
        }

        world.mark_chunk_clean(chunk_pos);
    }
}

/// Generate mesh with neighbor chunk data for proper boundary culling
fn generate_chunk_mesh_with_neighbors(chunk: &SolidChunk, neighbors: &NeighborChunks) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let max_idx = CHUNK_SIZE as i32 - 1;

    for (local_pos, voxel) in chunk.iter_voxels() {
        let color = voxel.block_type.color();
        let color_arr = [
            color.to_linear().red,
            color.to_linear().green,
            color.to_linear().blue,
            if voxel.block_type.is_transparent() { 0.3 } else { 1.0 },
        ];

        let lx = local_pos.x as i32;
        let ly = local_pos.y as i32;
        let lz = local_pos.z as i32;

        // Check each face
        for (dir, normal) in FACE_DIRECTIONS.iter() {
            let nx = lx + dir.x;
            let ny = ly + dir.y;
            let nz = lz + dir.z;

            // Check if neighbor is solid (either in this chunk or neighbor chunk)
            let neighbor_solid = if nx >= 0 && nx <= max_idx && ny >= 0 && ny <= max_idx && nz >= 0 && nz <= max_idx {
                // Neighbor is in same chunk
                chunk.get_voxel(UVec3::new(nx as u32, ny as u32, nz as u32))
                    .map(|v| !v.block_type.is_transparent())
                    .unwrap_or(false)
            } else {
                // Neighbor is in adjacent chunk - check boundary
                let neighbor_chunk = if nx < 0 {
                    neighbors.neg_x.as_ref()
                } else if nx > max_idx {
                    neighbors.pos_x.as_ref()
                } else if ny < 0 {
                    neighbors.neg_y.as_ref()
                } else if ny > max_idx {
                    neighbors.pos_y.as_ref()
                } else if nz < 0 {
                    neighbors.neg_z.as_ref()
                } else {
                    neighbors.pos_z.as_ref()
                };

                if let Some(nc) = neighbor_chunk {
                    // Wrap coordinates to neighbor chunk
                    let wrapped = UVec3::new(
                        nx.rem_euclid(CHUNK_SIZE as i32) as u32,
                        ny.rem_euclid(CHUNK_SIZE as i32) as u32,
                        nz.rem_euclid(CHUNK_SIZE as i32) as u32,
                    );
                    nc.get_voxel(wrapped)
                        .map(|v| !v.block_type.is_transparent())
                        .unwrap_or(false)
                } else {
                    false // No neighbor chunk = air
                }
            };

            // Only render face if neighbor is not solid (or is transparent)
            let should_render = !neighbor_solid || voxel.block_type.is_transparent();

            if should_render && !neighbor_solid {
                add_face(
                    &mut positions,
                    &mut normals,
                    &mut uvs,
                    &mut colors,
                    &mut indices,
                    local_pos.as_vec3() * VOXEL_SIZE,
                    *normal,
                    color_arr,
                );
            }
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        bevy::render::render_asset::RenderAssetUsages::RENDER_WORLD,
    );

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        VertexAttributeValues::Float32x4(colors),
    );
    mesh.insert_indices(Indices::U32(indices));

    mesh
}

const FACE_DIRECTIONS: [(IVec3, [f32; 3]); 6] = [
    (IVec3::X, [1.0, 0.0, 0.0]),   // Right
    (IVec3::NEG_X, [-1.0, 0.0, 0.0]), // Left
    (IVec3::Y, [0.0, 1.0, 0.0]),   // Top
    (IVec3::NEG_Y, [0.0, -1.0, 0.0]), // Bottom
    (IVec3::Z, [0.0, 0.0, 1.0]),   // Front
    (IVec3::NEG_Z, [0.0, 0.0, -1.0]), // Back
];

fn add_face(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    colors: &mut Vec<[f32; 4]>,
    indices: &mut Vec<u32>,
    pos: Vec3,
    normal: [f32; 3],
    color: [f32; 4],
) {
    let base_index = positions.len() as u32;
    let half = VOXEL_SIZE / 2.0;

    // Get the 4 vertices for this face
    let verts = match normal {
        [1.0, 0.0, 0.0] => [
            // Right face (+X)
            [pos.x + half, pos.y - half, pos.z - half],
            [pos.x + half, pos.y + half, pos.z - half],
            [pos.x + half, pos.y + half, pos.z + half],
            [pos.x + half, pos.y - half, pos.z + half],
        ],
        [-1.0, 0.0, 0.0] => [
            // Left face (-X)
            [pos.x - half, pos.y - half, pos.z + half],
            [pos.x - half, pos.y + half, pos.z + half],
            [pos.x - half, pos.y + half, pos.z - half],
            [pos.x - half, pos.y - half, pos.z - half],
        ],
        [0.0, 1.0, 0.0] => [
            // Top face (+Y)
            [pos.x - half, pos.y + half, pos.z - half],
            [pos.x - half, pos.y + half, pos.z + half],
            [pos.x + half, pos.y + half, pos.z + half],
            [pos.x + half, pos.y + half, pos.z - half],
        ],
        [0.0, -1.0, 0.0] => [
            // Bottom face (-Y)
            [pos.x - half, pos.y - half, pos.z + half],
            [pos.x - half, pos.y - half, pos.z - half],
            [pos.x + half, pos.y - half, pos.z - half],
            [pos.x + half, pos.y - half, pos.z + half],
        ],
        [0.0, 0.0, 1.0] => [
            // Front face (+Z)
            [pos.x - half, pos.y - half, pos.z + half],
            [pos.x + half, pos.y - half, pos.z + half],
            [pos.x + half, pos.y + half, pos.z + half],
            [pos.x - half, pos.y + half, pos.z + half],
        ],
        [0.0, 0.0, -1.0] => [
            // Back face (-Z)
            [pos.x + half, pos.y - half, pos.z - half],
            [pos.x - half, pos.y - half, pos.z - half],
            [pos.x - half, pos.y + half, pos.z - half],
            [pos.x + half, pos.y + half, pos.z - half],
        ],
        _ => return,
    };

    for vert in verts {
        positions.push(vert);
        normals.push(normal);
        colors.push(color);
    }

    uvs.extend_from_slice(&[[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);

    // Two triangles for the quad
    indices.extend_from_slice(&[
        base_index,
        base_index + 1,
        base_index + 2,
        base_index,
        base_index + 2,
        base_index + 3,
    ]);
}
