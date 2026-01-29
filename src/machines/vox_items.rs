// VOX item loading system - loads MagicaVoxel .vox files as game items
//
// Items created in MagicaVoxel can be placed in assets/items/*.vox
// and will be automatically loaded and available for placement.
//
// This uses dot_vox directly for maximum compatibility.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::path::PathBuf;

use crate::items::ports::{Port, PortType};
use crate::items::movable::MovableGroupState;
use crate::items::registry::ImportedItemRegistry;

/// Plugin for loading VOX items
pub struct VoxItemsPlugin;

impl Plugin for VoxItemsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VoxItemRegistry>()
            .add_systems(Startup, (create_test_vox_file, scan_and_load_vox_items).chain())
            .add_systems(Update, spawn_test_items_once);
    }
}

/// Registry of all loaded VOX items
#[derive(Resource, Default)]
pub struct VoxItemRegistry {
    /// Items that are fully loaded and ready to use
    pub items: Vec<LoadedVoxItem>,
}

/// A fully loaded VOX item with its mesh and material data
pub struct LoadedVoxItem {
    pub name: String,
    /// Size in voxels
    pub size: UVec3,
    /// Voxel data: position -> color index
    pub voxels: Vec<VoxelData>,
    /// Color palette (256 colors)
    pub palette: Vec<Color>,
    /// Detected ports from reserved palette indices (250-255)
    pub ports: Vec<Port>,
}

/// Single voxel data
#[derive(Clone, Debug)]
pub struct VoxelData {
    pub position: UVec3,
    pub color_index: u8,
}

/// Component for placed VOX items in the world
#[derive(Component)]
pub struct PlacedVoxItem {
    pub item_name: String,
    pub voxel_size: f32,
}

/// Marker that test items have been spawned
#[derive(Resource)]
pub struct TestItemsSpawned;

/// Create a test .vox file if none exist
fn create_test_vox_file() {
    let items_path = std::path::Path::new("assets/items");

    // Check if any .vox files exist
    let has_vox_files = items_path.exists() && std::fs::read_dir(items_path)
        .map(|entries| entries.flatten().any(|e| {
            e.path().extension().map_or(false, |ext| ext == "vox")
        }))
        .unwrap_or(false);

    if has_vox_files {
        info!("VOX files found, skipping test file creation");
        // Still check for airlock.vox
        let airlock_path = items_path.join("airlock.vox");
        if !airlock_path.exists() {
            info!("Creating missing airlock.vox...");
            create_airlock_vox();
        }
        return;
    }

    info!("No VOX files found, creating test items...");

    // Create a simple monitor using dot_vox
    create_simple_monitor_vox();
    create_simple_crate_vox();
    create_test_door_vox();
    create_test_button_vox();
    create_airlock_vox();
}

/// Create a simple monitor .vox file programmatically
fn create_simple_monitor_vox() {
    use std::io::Write;

    let path = "assets/items/monitor.vox";

    // MagicaVoxel .vox file format (simplified)
    // This creates a 16x12x2 monitor with a dark frame and glowing screen

    let mut voxels = Vec::new();

    // Frame (dark gray, color index 1)
    // Top and bottom edges
    for x in 0..16u8 {
        voxels.push((x, 0, 0, 1u8));  // Bottom
        voxels.push((x, 0, 11, 1u8)); // Top
    }
    // Left and right edges
    for y in 0..12u8 {
        voxels.push((0, 0, y, 1u8));  // Left
        voxels.push((15, 0, y, 1u8)); // Right
    }

    // Screen (green glow, color index 2)
    for x in 1..15u8 {
        for y in 1..11u8 {
            voxels.push((x, 0, y, 2u8));
        }
    }

    // Back panel (gray, color index 3)
    for x in 0..16u8 {
        for y in 0..12u8 {
            voxels.push((x, 1, y, 3u8));
        }
    }

    // Write the .vox file
    if let Ok(mut file) = std::fs::File::create(path) {
        // VOX file header
        let _ = file.write_all(b"VOX ");
        let _ = file.write_all(&150i32.to_le_bytes()); // Version

        // MAIN chunk
        let _ = file.write_all(b"MAIN");
        let _ = file.write_all(&0i32.to_le_bytes()); // Chunk content size

        // Calculate children size (SIZE + XYZI + RGBA chunks)
        let xyzi_content_size = 4 + voxels.len() as i32 * 4;
        let children_size = 12 + 12 + // SIZE chunk header + content
                           12 + xyzi_content_size + // XYZI chunk
                           12 + 256 * 4; // RGBA chunk
        let _ = file.write_all(&children_size.to_le_bytes());

        // SIZE chunk
        let _ = file.write_all(b"SIZE");
        let _ = file.write_all(&12i32.to_le_bytes()); // Content size
        let _ = file.write_all(&0i32.to_le_bytes());  // Children size
        let _ = file.write_all(&16i32.to_le_bytes()); // X
        let _ = file.write_all(&2i32.to_le_bytes());  // Y (depth)
        let _ = file.write_all(&12i32.to_le_bytes()); // Z (height)

        // XYZI chunk (voxels)
        let _ = file.write_all(b"XYZI");
        let _ = file.write_all(&xyzi_content_size.to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes()); // Children size
        let _ = file.write_all(&(voxels.len() as i32).to_le_bytes());
        for (x, y, z, i) in &voxels {
            let _ = file.write_all(&[*x, *y, *z, *i]);
        }

        // RGBA chunk (palette)
        let _ = file.write_all(b"RGBA");
        let _ = file.write_all(&(256i32 * 4).to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());

        // Write 256 colors
        let palette: [(u8, u8, u8, u8); 256] = {
            let mut p = [(128, 128, 128, 255); 256];
            p[0] = (0, 0, 0, 255);       // Index 0: transparent/unused
            p[1] = (40, 40, 50, 255);    // Index 1: Dark frame
            p[2] = (0, 255, 100, 255);   // Index 2: Green screen
            p[3] = (60, 60, 70, 255);    // Index 3: Back panel
            p
        };
        for (r, g, b, a) in palette {
            let _ = file.write_all(&[r, g, b, a]);
        }

        info!("Created test monitor VOX file at {}", path);
    }
}

/// Create a simple crate .vox file
fn create_simple_crate_vox() {
    use std::io::Write;

    let path = "assets/items/crate.vox";

    let mut voxels = Vec::new();

    // 8x8x8 wooden crate
    for x in 0..8u8 {
        for y in 0..8u8 {
            for z in 0..8u8 {
                // Only outer shell
                if x == 0 || x == 7 || y == 0 || y == 7 || z == 0 || z == 7 {
                    // Planks pattern - alternate colors
                    let color = if (x + z) % 2 == 0 { 1u8 } else { 2u8 };
                    voxels.push((x, y, z, color));
                }
            }
        }
    }

    // Metal corners (index 3)
    for &x in &[0u8, 7] {
        for &y in &[0u8, 7] {
            for &z in &[0u8, 7] {
                voxels.push((x, y, z, 3u8));
            }
        }
    }

    if let Ok(mut file) = std::fs::File::create(path) {
        let _ = file.write_all(b"VOX ");
        let _ = file.write_all(&150i32.to_le_bytes());

        let _ = file.write_all(b"MAIN");
        let _ = file.write_all(&0i32.to_le_bytes());

        let xyzi_content_size = 4 + voxels.len() as i32 * 4;
        let children_size = 12 + 12 + 12 + xyzi_content_size + 12 + 256 * 4;
        let _ = file.write_all(&children_size.to_le_bytes());

        let _ = file.write_all(b"SIZE");
        let _ = file.write_all(&12i32.to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());
        let _ = file.write_all(&8i32.to_le_bytes());
        let _ = file.write_all(&8i32.to_le_bytes());
        let _ = file.write_all(&8i32.to_le_bytes());

        let _ = file.write_all(b"XYZI");
        let _ = file.write_all(&xyzi_content_size.to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());
        let _ = file.write_all(&(voxels.len() as i32).to_le_bytes());
        for (x, y, z, i) in &voxels {
            let _ = file.write_all(&[*x, *y, *z, *i]);
        }

        let _ = file.write_all(b"RGBA");
        let _ = file.write_all(&(256i32 * 4).to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());

        let palette: [(u8, u8, u8, u8); 256] = {
            let mut p = [(128, 128, 128, 255); 256];
            p[0] = (0, 0, 0, 255);
            p[1] = (139, 90, 43, 255);   // Light wood
            p[2] = (101, 67, 33, 255);   // Dark wood
            p[3] = (80, 80, 90, 255);    // Metal
            p
        };
        for (r, g, b, a) in palette {
            let _ = file.write_all(&[r, g, b, a]);
        }

        info!("Created test crate VOX file at {}", path);
    }
}

/// Create a test door .vox file with DataIn port (demonstrates door/actuator)
fn create_test_door_vox() {
    use std::io::Write;

    let path = "assets/items/door.vox";

    let mut voxels = Vec::new();

    // Door frame (dark metal, index 1) - 6x2x10 with opening in middle
    // Left pillar
    for z in 0..10u8 {
        voxels.push((0, 0, z, 1u8));
        voxels.push((0, 1, z, 1u8));
    }
    // Right pillar
    for z in 0..10u8 {
        voxels.push((5, 0, z, 1u8));
        voxels.push((5, 1, z, 1u8));
    }
    // Top beam
    for x in 0..6u8 {
        voxels.push((x, 0, 9, 1u8));
        voxels.push((x, 1, 9, 1u8));
    }

    // Door panel (index 2) - slides up when activated
    for x in 1..5u8 {
        for z in 0..8u8 {
            voxels.push((x, 0, z, 2u8));
        }
    }

    // DataIn port (palette index 250 = Cyan) on the frame
    // This makes it a door/actuator that responds to control signals
    voxels.push((0, 0, 5, 250u8));

    if let Ok(mut file) = std::fs::File::create(path) {
        let _ = file.write_all(b"VOX ");
        let _ = file.write_all(&150i32.to_le_bytes());

        let _ = file.write_all(b"MAIN");
        let _ = file.write_all(&0i32.to_le_bytes());

        let xyzi_content_size = 4 + voxels.len() as i32 * 4;
        let children_size = 12 + 12 + 12 + xyzi_content_size + 12 + 256 * 4;
        let _ = file.write_all(&children_size.to_le_bytes());

        let _ = file.write_all(b"SIZE");
        let _ = file.write_all(&12i32.to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());
        let _ = file.write_all(&6i32.to_le_bytes());  // X
        let _ = file.write_all(&2i32.to_le_bytes());  // Y
        let _ = file.write_all(&10i32.to_le_bytes()); // Z

        let _ = file.write_all(b"XYZI");
        let _ = file.write_all(&xyzi_content_size.to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());
        let _ = file.write_all(&(voxels.len() as i32).to_le_bytes());
        for (x, y, z, i) in &voxels {
            let _ = file.write_all(&[*x, *y, *z, *i]);
        }

        let _ = file.write_all(b"RGBA");
        let _ = file.write_all(&(256i32 * 4).to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());

        let palette: [(u8, u8, u8, u8); 256] = {
            let mut p = [(128, 128, 128, 255); 256];
            p[0] = (0, 0, 0, 255);
            p[1] = (60, 60, 70, 255);    // Dark metal frame
            p[2] = (100, 100, 110, 255); // Door panel
            // Port colors - VOX format uses 1-based indexing, so voxel index N uses RGBA[N-1]
            // To have voxel index 250 use DataIn color, we put it at palette[249]
            p[249] = (0, 255, 255, 255);   // DataIn - Cyan (for voxel index 250)
            p[250] = (0, 0, 255, 255);     // DataOut - Blue (for voxel index 251)
            p[251] = (255, 0, 0, 255);     // PowerIn - Red (for voxel index 252)
            p[252] = (255, 128, 0, 255);   // PowerOut - Orange (for voxel index 253)
            p[253] = (128, 64, 0, 255);    // PipeIn - Brown (for voxel index 254)
            p[254] = (0, 255, 0, 255);     // PipeOut - Green (for voxel index 255)
            p
        };
        for (r, g, b, a) in palette {
            let _ = file.write_all(&[r, g, b, a]);
        }

        info!("Created test door VOX file at {}", path);
    }

    // Create JSON sidecar for movable group
    let sidecar_path = "assets/items/door.json";
    let sidecar_content = r#"{
  "movable_groups": [
    {
      "id": "panel",
      "voxels": { "start": 2, "end": 2 },
      "axis": [0, 0, 1],
      "range": [0, 8]
    }
  ]
}"#;
    if let Ok(mut file) = std::fs::File::create(sidecar_path) {
        let _ = file.write_all(sidecar_content.as_bytes());
        info!("Created door sidecar JSON at {}", sidecar_path);
    }
}

/// Create an airlock .vox file matching the airlock.json definition
fn create_airlock_vox() {
    use std::io::Write;

    let path = "assets/items/airlock.vox";

    // Airlock: 8x4x8 (matches ship_size [4,4,8] in ship blocks * vox_scale 2)
    // Actually let's make it smaller: 16x8x16 voxels at scale 0.0625 = 1x0.5x1 world units
    let mut voxels = Vec::new();

    let width = 8u8;   // X
    let height = 8u8;  // Y (up)
    let depth = 16u8;  // Z (airlock length)

    // Hull frame (index 1) - outer walls
    for y in 0..height {
        for z in 0..depth {
            // Left and right walls
            voxels.push((0, y, z, 1u8));
            voxels.push((width - 1, y, z, 1u8));
        }
    }

    // Floor and ceiling
    for x in 0..width {
        for z in 0..depth {
            voxels.push((x, 0, z, 1u8));              // Floor
            voxels.push((x, height - 1, z, 1u8));     // Ceiling
        }
    }

    // Inner door frame (z=2, index 1) - doorway at z=2
    for y in 1..(height - 1) {
        for x in 1..(width - 1) {
            // Only frame, not the opening in the middle
            if x == 1 || x == width - 2 || y == 1 || y == height - 2 {
                voxels.push((x, y, 2, 1u8));
            }
        }
    }

    // Inner door panel (index 2) - slides up
    for y in 2..(height - 2) {
        for x in 2..(width - 2) {
            voxels.push((x, y, 2, 2u8));
        }
    }

    // Outer door frame (z=13, index 1)
    for y in 1..(height - 1) {
        for x in 1..(width - 1) {
            if x == 1 || x == width - 2 || y == 1 || y == height - 2 {
                voxels.push((x, y, 13, 1u8));
            }
        }
    }

    // Outer door panel (index 3) - different color for outer door
    for y in 2..(height - 2) {
        for x in 2..(width - 2) {
            voxels.push((x, y, 13, 3u8));
        }
    }

    // Airlock interior walls (seal the chamber)
    for y in 1..(height - 1) {
        for z in 3..13 {
            // Only at z=3 and z=12 to seal chamber
            if z == 3 || z == 12 {
                voxels.push((1, y, z, 1u8));
                voxels.push((width - 2, y, z, 1u8));
            }
        }
    }

    // Control panels (DataIn ports, index 250) on both sides
    voxels.push((0, 3, 5, 250u8));  // Inner control
    voxels.push((0, 3, 10, 250u8)); // Outer control

    // Warning lights (index 4 - will be emissive red)
    voxels.push((width / 2, height - 2, 7, 4u8));  // Center ceiling light

    if let Ok(mut file) = std::fs::File::create(path) {
        let _ = file.write_all(b"VOX ");
        let _ = file.write_all(&150i32.to_le_bytes());

        let _ = file.write_all(b"MAIN");
        let _ = file.write_all(&0i32.to_le_bytes());

        let xyzi_content_size = 4 + voxels.len() as i32 * 4;
        let children_size = 12 + 12 + 12 + xyzi_content_size + 12 + 256 * 4;
        let _ = file.write_all(&children_size.to_le_bytes());

        let _ = file.write_all(b"SIZE");
        let _ = file.write_all(&12i32.to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());
        let _ = file.write_all(&(width as i32).to_le_bytes());
        let _ = file.write_all(&(depth as i32).to_le_bytes());  // Y in vox = Z depth
        let _ = file.write_all(&(height as i32).to_le_bytes()); // Z in vox = Y height

        let _ = file.write_all(b"XYZI");
        let _ = file.write_all(&xyzi_content_size.to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());
        let _ = file.write_all(&(voxels.len() as i32).to_le_bytes());
        for (x, y, z, i) in &voxels {
            let _ = file.write_all(&[*x, *z, *y, *i]); // Swap Y/Z for MagicaVoxel coords
        }

        let _ = file.write_all(b"RGBA");
        let _ = file.write_all(&(256i32 * 4).to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());

        let palette: [(u8, u8, u8, u8); 256] = {
            let mut p = [(128, 128, 128, 255); 256];
            p[0] = (0, 0, 0, 255);
            p[1] = (60, 65, 70, 255);    // Hull frame - dark metal
            p[2] = (80, 85, 95, 255);    // Inner door - slightly lighter
            p[3] = (70, 75, 85, 255);    // Outer door
            p[4] = (200, 50, 50, 255);   // Warning light - red
            // Port colors
            p[249] = (0, 255, 255, 255); // DataIn - Cyan (for voxel index 250)
            p[250] = (0, 0, 255, 255);   // DataOut - Blue
            p[251] = (255, 0, 0, 255);   // PowerIn - Red
            p[252] = (255, 128, 0, 255); // PowerOut - Orange
            p[253] = (128, 64, 0, 255);  // PipeIn - Brown
            p[254] = (0, 255, 0, 255);   // PipeOut - Green
            p
        };
        for (r, g, b, a) in palette {
            let _ = file.write_all(&[r, g, b, a]);
        }

        info!("Created airlock VOX file at {}", path);
    }

    // Create JSON sidecar for movable groups (inner and outer doors)
    let sidecar_path = "assets/items/airlock_movable.json";
    let sidecar_content = r#"{
  "movable_groups": [
    {
      "id": "inner_door",
      "voxels": { "start": 2, "end": 2 },
      "axis": [0, 1, 0],
      "range": [0, 6]
    },
    {
      "id": "outer_door",
      "voxels": { "start": 3, "end": 3 },
      "axis": [0, 1, 0],
      "range": [0, 6]
    }
  ]
}"#;
    if let Ok(mut file) = std::fs::File::create(sidecar_path) {
        let _ = file.write_all(sidecar_content.as_bytes());
        info!("Created airlock movable sidecar JSON at {}", sidecar_path);
    }
}

/// Create a test button .vox file with DataOut port (demonstrates button/sensor)
fn create_test_button_vox() {
    use std::io::Write;

    let path = "assets/items/button.vox";

    let mut voxels = Vec::new();

    // Button base (dark metal, index 1) - 3x2x3
    for x in 0..3u8 {
        for y in 0..2u8 {
            for z in 0..3u8 {
                if !(x == 1 && y == 1 && z == 1) {
                    voxels.push((x, y, z, 1u8));
                }
            }
        }
    }

    // Button cap (red, index 2) - the pressable part
    voxels.push((1, 1, 1, 2u8));

    // DataOut port (palette index 251 = Blue) on the back
    // This makes it a button that sends control signals
    voxels.push((1, 0, 1, 251u8));

    if let Ok(mut file) = std::fs::File::create(path) {
        let _ = file.write_all(b"VOX ");
        let _ = file.write_all(&150i32.to_le_bytes());

        let _ = file.write_all(b"MAIN");
        let _ = file.write_all(&0i32.to_le_bytes());

        let xyzi_content_size = 4 + voxels.len() as i32 * 4;
        let children_size = 12 + 12 + 12 + xyzi_content_size + 12 + 256 * 4;
        let _ = file.write_all(&children_size.to_le_bytes());

        let _ = file.write_all(b"SIZE");
        let _ = file.write_all(&12i32.to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());
        let _ = file.write_all(&3i32.to_le_bytes()); // X
        let _ = file.write_all(&2i32.to_le_bytes()); // Y
        let _ = file.write_all(&3i32.to_le_bytes()); // Z

        let _ = file.write_all(b"XYZI");
        let _ = file.write_all(&xyzi_content_size.to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());
        let _ = file.write_all(&(voxels.len() as i32).to_le_bytes());
        for (x, y, z, i) in &voxels {
            let _ = file.write_all(&[*x, *y, *z, *i]);
        }

        let _ = file.write_all(b"RGBA");
        let _ = file.write_all(&(256i32 * 4).to_le_bytes());
        let _ = file.write_all(&0i32.to_le_bytes());

        let palette: [(u8, u8, u8, u8); 256] = {
            let mut p = [(128, 128, 128, 255); 256];
            p[0] = (0, 0, 0, 255);
            p[1] = (60, 60, 70, 255);   // Dark metal base
            p[2] = (200, 50, 50, 255);  // Red button cap
            // Port colors - VOX format uses 1-based indexing, so voxel index N uses RGBA[N-1]
            p[249] = (0, 255, 255, 255);   // DataIn - Cyan (for voxel index 250)
            p[250] = (0, 0, 255, 255);     // DataOut - Blue (for voxel index 251)
            p[251] = (255, 0, 0, 255);     // PowerIn - Red (for voxel index 252)
            p[252] = (255, 128, 0, 255);   // PowerOut - Orange (for voxel index 253)
            p[253] = (128, 64, 0, 255);    // PipeIn - Brown (for voxel index 254)
            p[254] = (0, 255, 0, 255);     // PipeOut - Green (for voxel index 255)
            p
        };
        for (r, g, b, a) in palette {
            let _ = file.write_all(&[r, g, b, a]);
        }

        info!("Created test button VOX file at {}", path);
    }
}

/// Scan and load all .vox files from assets/items
pub fn scan_and_load_vox_items(mut registry: ResMut<VoxItemRegistry>) {
    use super::vox_validation::{validate_ship, print_validation_report};

    let items_path = std::path::Path::new("assets/items");

    if !items_path.exists() {
        info!("No assets/items folder found");
        return;
    }

    match std::fs::read_dir(items_path) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map_or(false, |ext| ext == "vox") {
                    if let Some(item) = load_vox_file(&path) {
                        info!("Loaded VOX item '{}': {}x{}x{} with {} voxels",
                            item.name, item.size.x, item.size.y, item.size.z, item.voxels.len());

                        // Validate ships (items with "ship" in name or larger than 100 voxels)
                        if item.name.contains("ship") || item.name == "milano" || item.voxels.len() > 100 {
                            let validation = validate_ship(&item);
                            print_validation_report(&item, &validation);
                        }

                        registry.items.push(item);
                    }
                }
            }
        }
        Err(e) => {
            warn!("Failed to read assets/items folder: {}", e);
        }
    }

    info!("Loaded {} VOX items total", registry.items.len());
}

/// Load a single .vox file
fn load_vox_file(path: &PathBuf) -> Option<LoadedVoxItem> {
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();

    let data = match dot_vox::load(path.to_str()?) {
        Ok(data) => data,
        Err(e) => {
            warn!("Failed to load VOX file {:?}: {}", path, e);
            return None;
        }
    };

    let model = data.models.first()?;

    let palette: Vec<Color> = data.palette.iter().map(|c| {
        Color::srgba(
            c.r as f32 / 255.0,
            c.g as f32 / 255.0,
            c.b as f32 / 255.0,
            c.a as f32 / 255.0,
        )
    }).collect();

    let voxels: Vec<VoxelData> = model.voxels.iter().map(|v| {
        VoxelData {
            position: UVec3::new(v.x as u32, v.z as u32, v.y as u32),
            color_index: v.i,
        }
    }).collect();

    let size = UVec3::new(model.size.x, model.size.z, model.size.y);
    let ports = detect_ports(&voxels, size);

    if !ports.is_empty() {
        info!("  Detected {} ports in '{}'", ports.len(), name);
        for port in &ports {
            info!("    {:?} at {:?} facing {:?}", port.port_type, port.local_position, port.direction);
        }
    }

    Some(LoadedVoxItem {
        name,
        size,
        voxels,
        palette,
        ports,
    })
}

/// Detect ports from voxels using reserved palette indices (250-255 in MagicaVoxel)
/// Note: dot_vox converts to 0-based, so we check for 249-254
pub fn detect_ports(voxels: &[VoxelData], size: UVec3) -> Vec<Port> {
    voxels
        .iter()
        .filter_map(|v| {
            let port_type = PortType::from_palette_index(v.color_index)?;
            let direction = find_exposed_face(voxels, v.position, size);
            Some(Port {
                port_type,
                local_position: v.position.as_ivec3(),
                direction,
            })
        })
        .collect()
}

/// Find the exposed face of a voxel (the face not adjacent to another voxel)
/// Returns the normal direction of the most exposed face
fn find_exposed_face(voxels: &[VoxelData], position: UVec3, size: UVec3) -> IVec3 {
    // Build a set of occupied positions for fast lookup
    let occupied: std::collections::HashSet<UVec3> =
        voxels.iter().map(|v| v.position).collect();

    let pos = position.as_ivec3();

    // Check each face direction
    let directions = [
        IVec3::new(1, 0, 0),   // +X
        IVec3::new(-1, 0, 0),  // -X
        IVec3::new(0, 1, 0),   // +Y
        IVec3::new(0, -1, 0),  // -Y
        IVec3::new(0, 0, 1),   // +Z
        IVec3::new(0, 0, -1),  // -Z
    ];

    // Find the first exposed face (not adjacent to another voxel)
    for dir in directions {
        let neighbor = pos + dir;

        // Check if neighbor is outside bounds
        if neighbor.x < 0
            || neighbor.y < 0
            || neighbor.z < 0
            || neighbor.x >= size.x as i32
            || neighbor.y >= size.y as i32
            || neighbor.z >= size.z as i32
        {
            return dir;
        }

        // Check if neighbor position is unoccupied
        let neighbor_u = neighbor.as_uvec3();
        if !occupied.contains(&neighbor_u) {
            return dir;
        }
    }

    // Default to +Y if all faces are covered (shouldn't happen for ports)
    IVec3::new(0, 1, 0)
}

/// Spawn test items once after loading
fn spawn_test_items_once(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    registry: Res<VoxItemRegistry>,
    imported_registry: Res<ImportedItemRegistry>,
    mut voxel_world: ResMut<crate::world::VoxelWorld>,
    spawned: Option<Res<TestItemsSpawned>>,
) {
    if spawned.is_some() || registry.items.is_empty() {
        return;
    }

    commands.insert_resource(TestItemsSpawned);

    // NOTE: Demo item spawning disabled for performance
    // The display items (crate, door, airlock, etc.) were causing lag when viewed through glass
    // Items can still be placed via build mode (B then F to switch to item placement)
    info!("Loaded {} VOX items (use build mode B -> F to place)", registry.items.len());
}

/// Add collision for a VOX item by registering its voxels in VoxelWorld
fn add_vox_item_collision(
    item: &LoadedVoxItem,
    position: Vec3,
    scale: f32,
    voxel_world: &mut crate::world::VoxelWorld,
) {
    use crate::world::{BlockType, Voxel};

    // The offset used when spawning the mesh (centers the item)
    let offset = Vec3::new(
        item.size.x as f32 * scale / 2.0,
        0.0,
        item.size.z as f32 * scale / 2.0,
    );
    let base_pos = position - offset;

    // Convert each voxel to VoxelWorld coordinates
    // VoxelWorld uses BLOCK_SIZE (0.25) units per voxel
    let block_size = crate::blocks::BLOCK_SIZE;

    let mut collision_count = 0;
    for voxel in &item.voxels {
        // Calculate world position of this voxel
        let world_pos = base_pos + Vec3::new(
            voxel.position.x as f32 * scale,
            voxel.position.y as f32 * scale,
            voxel.position.z as f32 * scale,
        );

        // Convert to VoxelWorld grid coordinates
        let voxel_pos = IVec3::new(
            (world_pos.x / block_size).floor() as i32,
            (world_pos.y / block_size).floor() as i32,
            (world_pos.z / block_size).floor() as i32,
        );

        // Add collision voxel (using Hull type for solid collision)
        voxel_world.set_voxel(voxel_pos, Some(Voxel::new(BlockType::Hull)));
        collision_count += 1;

        // If scale > block_size, we need to fill in extra voxels
        // to ensure continuous collision coverage
        if scale > block_size {
            let voxels_per_unit = (scale / block_size).ceil() as i32;
            for dx in 0..voxels_per_unit {
                for dy in 0..voxels_per_unit {
                    for dz in 0..voxels_per_unit {
                        if dx == 0 && dy == 0 && dz == 0 {
                            continue; // Already added above
                        }
                        let fill_pos = voxel_pos + IVec3::new(dx, dy, dz);
                        voxel_world.set_voxel(fill_pos, Some(Voxel::new(BlockType::Hull)));
                        collision_count += 1;
                    }
                }
            }
        }
    }

    info!("Added {} collision voxels for '{}'", collision_count, item.name);
}

/// Internal function to spawn a VOX item
fn spawn_vox_item_internal(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    item: &LoadedVoxItem,
    imported_def: Option<&crate::items::registry::ImportedItemDef>,
    position: Vec3,
    voxel_size: f32,
) -> Option<Entity> {
    let material = StandardMaterial {
        base_color: Color::WHITE,
        ..default()
    };
    let material_handle = materials.add(material);

    let offset = Vec3::new(
        item.size.x as f32 * voxel_size / 2.0,
        0.0,
        item.size.z as f32 * voxel_size / 2.0,
    );

    // Check if we have movable groups defined
    let has_movable_groups = imported_def
        .map(|def| !def.movable_groups.is_empty())
        .unwrap_or(false);

    if has_movable_groups {
        let def = imported_def.unwrap();

        // Build static mesh (frame) - voxels NOT in any movable group
        let static_voxels = def.static_voxels();
        info!(
            "Item '{}' has {} static voxels and {} movable groups",
            item.name,
            static_voxels.len(),
            def.movable_groups.len()
        );

        let static_mesh = build_vox_mesh_filtered(&static_voxels, &item.palette, item.size, voxel_size);
        let static_mesh_handle = meshes.add(static_mesh);

        // Spawn parent entity with static mesh (frame)
        let parent_entity = commands.spawn((
            Mesh3d(static_mesh_handle),
            MeshMaterial3d(material_handle.clone()),
            Transform::from_translation(position - offset),
            PlacedVoxItem {
                item_name: item.name.clone(),
                voxel_size,
            },
        )).id();

        // Spawn child entities for each movable group
        for group in &def.movable_groups {
            let movable_voxels = def.movable_voxels(group);
            if movable_voxels.is_empty() {
                warn!("Movable group '{}' has no voxels", group.id);
                continue;
            }

            info!(
                "  Creating movable group '{}' with {} voxels, axis {:?}, range {:?}",
                group.id,
                movable_voxels.len(),
                group.axis,
                group.range
            );

            let movable_mesh = build_vox_mesh_filtered(&movable_voxels, &item.palette, item.size, voxel_size);
            let movable_mesh_handle = meshes.add(movable_mesh);

            // Create MovableGroupState with proper settings from sidecar
            let movable_state = MovableGroupState::from_definition(group, voxel_size);

            // Spawn child entity with movable mesh
            let child_entity = commands.spawn((
                Mesh3d(movable_mesh_handle),
                MeshMaterial3d(material_handle.clone()),
                Transform::default(), // Child starts at parent origin
                movable_state,
            )).id();

            // Make it a child of the parent
            commands.entity(parent_entity).add_child(child_entity);
        }

        Some(parent_entity)
    } else {
        // No movable groups - spawn as single entity (original behavior)
        let mesh = build_vox_mesh(item, voxel_size);
        let mesh_handle = meshes.add(mesh);

        // Check if item has DataIn port (makes it controllable)
        let has_data_in = item.ports.iter().any(|p| p.port_type == PortType::DataIn);

        let entity = commands.spawn((
            Mesh3d(mesh_handle),
            MeshMaterial3d(material_handle),
            Transform::from_translation(position - offset),
            PlacedVoxItem {
                item_name: item.name.clone(),
                voxel_size,
            },
        )).id();

        // Add MovableGroupState to items with DataIn but no defined movable groups
        // (fallback behavior - moves whole item)
        if has_data_in {
            commands.entity(entity).insert(MovableGroupState {
                target: 0.0,
                current: 0.0,
                speed: 4.0,
                axis: Vec3::Y,
                range: (0.0, 0.5),
                base_position: None,
            });
            info!("Added fallback MovableGroupState to '{}' (has DataIn port but no movable groups)", item.name);
        }

        Some(entity)
    }
}

/// Build a mesh from a filtered subset of voxels
pub fn build_vox_mesh_filtered(
    voxels: &[&VoxelData],
    palette: &[Color],
    size: UVec3,
    voxel_size: f32,
) -> Mesh {
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let sx = size.x as usize;
    let sy = size.y as usize;
    let sz = size.z as usize;
    let mut occupied = vec![0u8; (sx + 1) * (sy + 1) * (sz + 1)];

    for voxel in voxels {
        let idx = voxel.position.x as usize
            + voxel.position.y as usize * (sx + 1)
            + voxel.position.z as usize * (sx + 1) * (sy + 1);
        if idx < occupied.len() {
            occupied[idx] = voxel.color_index.saturating_add(1);
        }
    }

    let get_occupied = |x: i32, y: i32, z: i32| -> bool {
        if x < 0 || y < 0 || z < 0 {
            return false;
        }
        let (x, y, z) = (x as usize, y as usize, z as usize);
        if x > sx || y > sy || z > sz {
            return false;
        }
        let idx = x + y * (sx + 1) + z * (sx + 1) * (sy + 1);
        idx < occupied.len() && occupied[idx] > 0
    };

    for voxel in voxels {
        let x = voxel.position.x as i32;
        let y = voxel.position.y as i32;
        let z = voxel.position.z as i32;

        let color = palette.get(voxel.color_index as usize)
            .copied()
            .unwrap_or(Color::srgb(1.0, 0.0, 1.0));
        let color_arr = color.to_linear().to_f32_array();

        let fx = x as f32 * voxel_size;
        let fy = y as f32 * voxel_size;
        let fz = z as f32 * voxel_size;
        let s = voxel_size;

        let faces: [([f32; 3], [[f32; 3]; 4], (i32, i32, i32)); 6] = [
            ([1.0, 0.0, 0.0], [[fx+s, fy, fz], [fx+s, fy+s, fz], [fx+s, fy+s, fz+s], [fx+s, fy, fz+s]], (1, 0, 0)),
            ([-1.0, 0.0, 0.0], [[fx, fy, fz+s], [fx, fy+s, fz+s], [fx, fy+s, fz], [fx, fy, fz]], (-1, 0, 0)),
            ([0.0, 1.0, 0.0], [[fx, fy+s, fz], [fx, fy+s, fz+s], [fx+s, fy+s, fz+s], [fx+s, fy+s, fz]], (0, 1, 0)),
            ([0.0, -1.0, 0.0], [[fx, fy, fz+s], [fx, fy, fz], [fx+s, fy, fz], [fx+s, fy, fz+s]], (0, -1, 0)),
            ([0.0, 0.0, 1.0], [[fx, fy, fz+s], [fx+s, fy, fz+s], [fx+s, fy+s, fz+s], [fx, fy+s, fz+s]], (0, 0, 1)),
            ([0.0, 0.0, -1.0], [[fx+s, fy, fz], [fx, fy, fz], [fx, fy+s, fz], [fx+s, fy+s, fz]], (0, 0, -1)),
        ];

        for (normal, verts, (dx, dy, dz)) in faces {
            if !get_occupied(x + dx, y + dy, z + dz) {
                let base = vertices.len() as u32;
                for v in verts {
                    vertices.push(v);
                    normals.push(normal);
                    colors.push(color_arr);
                }
                indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Build a mesh for a VOX item
pub fn build_vox_mesh(item: &LoadedVoxItem, voxel_size: f32) -> Mesh {
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let sx = item.size.x as usize;
    let sy = item.size.y as usize;
    let sz = item.size.z as usize;
    let mut occupied = vec![0u8; (sx + 1) * (sy + 1) * (sz + 1)];

    for voxel in &item.voxels {
        let idx = voxel.position.x as usize
            + voxel.position.y as usize * (sx + 1)
            + voxel.position.z as usize * (sx + 1) * (sy + 1);
        if idx < occupied.len() {
            occupied[idx] = voxel.color_index.saturating_add(1);
        }
    }

    let get_occupied = |x: i32, y: i32, z: i32| -> bool {
        if x < 0 || y < 0 || z < 0 {
            return false;
        }
        let (x, y, z) = (x as usize, y as usize, z as usize);
        if x > sx || y > sy || z > sz {
            return false;
        }
        let idx = x + y * (sx + 1) + z * (sx + 1) * (sy + 1);
        idx < occupied.len() && occupied[idx] > 0
    };

    for voxel in &item.voxels {
        let x = voxel.position.x as i32;
        let y = voxel.position.y as i32;
        let z = voxel.position.z as i32;

        let color = item.palette.get(voxel.color_index as usize)
            .copied()
            .unwrap_or(Color::srgb(1.0, 0.0, 1.0));
        let color_arr = color.to_linear().to_f32_array();

        let fx = x as f32 * voxel_size;
        let fy = y as f32 * voxel_size;
        let fz = z as f32 * voxel_size;
        let s = voxel_size;

        let faces: [([f32; 3], [[f32; 3]; 4], (i32, i32, i32)); 6] = [
            ([1.0, 0.0, 0.0], [[fx+s, fy, fz], [fx+s, fy+s, fz], [fx+s, fy+s, fz+s], [fx+s, fy, fz+s]], (1, 0, 0)),
            ([-1.0, 0.0, 0.0], [[fx, fy, fz+s], [fx, fy+s, fz+s], [fx, fy+s, fz], [fx, fy, fz]], (-1, 0, 0)),
            ([0.0, 1.0, 0.0], [[fx, fy+s, fz], [fx, fy+s, fz+s], [fx+s, fy+s, fz+s], [fx+s, fy+s, fz]], (0, 1, 0)),
            ([0.0, -1.0, 0.0], [[fx, fy, fz+s], [fx, fy, fz], [fx+s, fy, fz], [fx+s, fy, fz+s]], (0, -1, 0)),
            ([0.0, 0.0, 1.0], [[fx, fy, fz+s], [fx+s, fy, fz+s], [fx+s, fy+s, fz+s], [fx, fy+s, fz+s]], (0, 0, 1)),
            ([0.0, 0.0, -1.0], [[fx+s, fy, fz], [fx, fy, fz], [fx, fy+s, fz], [fx+s, fy+s, fz]], (0, 0, -1)),
        ];

        for (normal, verts, (dx, dy, dz)) in faces {
            if !get_occupied(x + dx, y + dy, z + dz) {
                let base = vertices.len() as u32;
                for v in verts {
                    vertices.push(v);
                    normals.push(normal);
                    colors.push(color_arr);
                }
                indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Spawn a VOX item as a mesh in the world (public API)
pub fn spawn_vox_item(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    registry: &VoxItemRegistry,
    imported_registry: &ImportedItemRegistry,
    item_name: &str,
    position: Vec3,
    voxel_size: f32,
) -> Option<Entity> {
    let item = registry.items.iter().find(|i| i.name == item_name)?;
    let imported_def = imported_registry.get(item_name);
    spawn_vox_item_internal(commands, meshes, materials, item, imported_def, position, voxel_size)
}

/// Get list of available item names
pub fn get_available_items(registry: &VoxItemRegistry) -> Vec<&str> {
    registry.items.iter().map(|i| i.name.as_str()).collect()
}
