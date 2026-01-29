//! VOX file import functionality
//!
//! Minimal VOX loading for ship templates and block definitions.
//! This replaces the larger vox_items.rs module which caused performance issues.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::path::Path;

/// A loaded VOX model
pub struct VoxModel {
    pub name: String,
    /// Size in voxels
    pub size: UVec3,
    /// Voxel data: (position, color_index)
    pub voxels: Vec<(UVec3, u8)>,
    /// Color palette (256 colors)
    pub palette: Vec<Color>,
}

/// Load a VOX file from disk
pub fn load_vox_file(path: &Path) -> Option<VoxModel> {
    let data = std::fs::read(path).ok()?;
    parse_vox_data(&data, path.file_stem()?.to_str()?)
}

/// Parse VOX data from bytes
pub fn parse_vox_data(data: &[u8], name: &str) -> Option<VoxModel> {
    if data.len() < 8 || &data[0..4] != b"VOX " {
        warn!("Invalid VOX file header");
        return None;
    }

    let mut pos = 8; // Skip header + version
    let mut size = UVec3::ZERO;
    let mut voxels = Vec::new();
    let mut palette = default_palette();

    while pos + 12 <= data.len() {
        let chunk_id = &data[pos..pos + 4];
        let chunk_size = u32::from_le_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]) as usize;
        let children_size = u32::from_le_bytes([data[pos + 8], data[pos + 9], data[pos + 10], data[pos + 11]]) as usize;
        pos += 12;

        match chunk_id {
            b"MAIN" => {
                // MAIN chunk has no content, children follow
            }
            b"SIZE" => {
                if chunk_size >= 12 {
                    size.x = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
                    size.y = u32::from_le_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]);
                    size.z = u32::from_le_bytes([data[pos + 8], data[pos + 9], data[pos + 10], data[pos + 11]]);
                }
                pos += chunk_size;
            }
            b"XYZI" => {
                if chunk_size >= 4 {
                    let num_voxels = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
                    let mut vox_pos = pos + 4;
                    for _ in 0..num_voxels {
                        if vox_pos + 4 <= data.len() {
                            let x = data[vox_pos] as u32;
                            let y = data[vox_pos + 1] as u32;
                            let z = data[vox_pos + 2] as u32;
                            let color_index = data[vox_pos + 3];
                            voxels.push((UVec3::new(x, y, z), color_index));
                            vox_pos += 4;
                        }
                    }
                }
                pos += chunk_size;
            }
            b"RGBA" => {
                palette.clear();
                for i in 0..256 {
                    let offset = pos + i * 4;
                    if offset + 4 <= data.len() {
                        let r = data[offset] as f32 / 255.0;
                        let g = data[offset + 1] as f32 / 255.0;
                        let b = data[offset + 2] as f32 / 255.0;
                        let a = data[offset + 3] as f32 / 255.0;
                        palette.push(Color::srgba(r, g, b, a));
                    }
                }
                pos += chunk_size;
            }
            _ => {
                pos += chunk_size + children_size;
            }
        }
    }

    if voxels.is_empty() {
        return None;
    }

    Some(VoxModel {
        name: name.to_string(),
        size,
        voxels,
        palette,
    })
}

/// Default MagicaVoxel palette
fn default_palette() -> Vec<Color> {
    let mut palette = Vec::with_capacity(256);
    for i in 0..256 {
        let gray = i as f32 / 255.0;
        palette.push(Color::srgb(gray, gray, gray));
    }
    palette
}

/// Generate a mesh from a VOX model
pub fn generate_vox_mesh(
    model: &VoxModel,
    scale: f32,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> (Handle<Mesh>, Handle<StandardMaterial>) {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();

    // Face vertices for a cube
    const FACES: [([f32; 3], [f32; 3], [[f32; 3]; 4]); 6] = [
        // +X
        ([1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [[1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 1.0, 1.0], [1.0, 0.0, 1.0]]),
        // -X
        ([-1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [[0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]]),
        // +Y
        ([0.0, 1.0, 0.0], [0.0, 1.0, 0.0], [[0.0, 1.0, 0.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, 0.0]]),
        // -Y
        ([0.0, -1.0, 0.0], [0.0, -1.0, 0.0], [[0.0, 0.0, 1.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0]]),
        // +Z
        ([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0]]),
        // -Z
        ([0.0, 0.0, -1.0], [0.0, 0.0, -1.0], [[1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]]),
    ];

    for (pos, color_index) in &model.voxels {
        let color = model.palette.get(*color_index as usize).copied().unwrap_or(Color::WHITE);
        let base = [pos.x as f32 * scale, pos.y as f32 * scale, pos.z as f32 * scale];

        for (_, normal, verts) in &FACES {
            let base_idx = positions.len() as u32;

            for v in verts {
                positions.push([base[0] + v[0] * scale, base[1] + v[1] * scale, base[2] + v[2] * scale]);
                normals.push(*normal);
                colors.push(color.to_linear().to_f32_array());
            }

            indices.extend_from_slice(&[base_idx, base_idx + 1, base_idx + 2, base_idx, base_idx + 2, base_idx + 3]);
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));

    let mesh_handle = meshes.add(mesh);
    let material_handle = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        ..default()
    });

    (mesh_handle, material_handle)
}

/// List VOX files in a directory
pub fn list_vox_files(dir: &Path) -> Vec<std::path::PathBuf> {
    if !dir.exists() {
        return Vec::new();
    }

    std::fs::read_dir(dir)
        .ok()
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().map(|e| e == "vox").unwrap_or(false))
                .collect()
        })
        .unwrap_or_default()
}
