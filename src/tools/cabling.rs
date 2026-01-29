//! Cabling tool for connecting item ports
//!
//! Players can use this tool to:
//! 1. Click on a source port (DataOut, PowerOut, PipeOut)
//! 2. See compatible target ports highlighted
//! 3. Click on a target port to create a connection
//! 4. Visual wire mesh appears between connected ports

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;

use crate::items::movable::MovableGroupState;
use crate::items::ports::PortType;
use crate::items::registry::ImportedItemRegistry;
use crate::machines::vox_items::PlacedVoxItem;
use crate::player::PlayerCamera;

use super::ActiveTool;

/// Marker component for the cabling tool
#[derive(Component)]
pub struct CablingTool;

/// State of the cabling tool
#[derive(Resource, Default)]
pub struct CablingToolState {
    /// Currently selected source port (if any)
    pub selected_source: Option<SelectedPort>,
    /// Currently hovered port (for preview)
    pub hovered_port: Option<SelectedPort>,
}

/// A selected port reference
#[derive(Clone, Debug)]
pub struct SelectedPort {
    /// Entity of the item containing the port
    pub item_entity: Entity,
    /// Index of the port in the item's port list
    pub port_index: usize,
    /// The port type
    pub port_type: PortType,
    /// World position of the port
    pub world_position: Vec3,
}

/// Component representing a connection between two ports
#[derive(Component)]
pub struct PortConnection {
    /// Source item entity
    pub source_item: Entity,
    /// Index of the source port
    pub source_port: usize,
    /// Target item entity
    pub target_item: Entity,
    /// Index of the target port
    pub target_port: usize,
    /// Type of connection (Data, Power, Pipe)
    pub connection_type: ConnectionType,
    /// Current signal value (0.0 = off, 1.0 = on)
    pub signal_value: f32,
}

/// Type of port connection
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionType {
    Data,
    Power,
    Pipe,
}

impl ConnectionType {
    /// Get the color for this connection type's wire
    pub fn wire_color(&self) -> Color {
        match self {
            ConnectionType::Data => Color::srgb(0.0, 0.8, 1.0),   // Cyan
            ConnectionType::Power => Color::srgb(1.0, 0.5, 0.0),  // Orange
            ConnectionType::Pipe => Color::srgb(0.4, 0.2, 0.0),   // Brown
        }
    }

    /// Determine connection type from port types
    pub fn from_ports(source: PortType, target: PortType) -> Option<Self> {
        match (source, target) {
            (PortType::DataOut, PortType::DataIn) => Some(ConnectionType::Data),
            (PortType::PowerOut, PortType::PowerIn) => Some(ConnectionType::Power),
            (PortType::PipeOut, PortType::PipeIn) => Some(ConnectionType::Pipe),
            _ => None,
        }
    }
}

/// Marker for wire mesh entities
#[derive(Component)]
pub struct WireMesh {
    /// The connection this wire represents
    pub connection: Entity,
}

/// Marker for port highlight entities
#[derive(Component)]
pub struct PortHighlight {
    /// The item this highlight is for
    pub item: Entity,
    /// The port index
    pub port_index: usize,
}

/// System to handle cabling tool input
pub fn cabling_tool_input(
    mouse_input: Res<ButtonInput<MouseButton>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut active_tool: ResMut<ActiveTool>,
    mut state: ResMut<CablingToolState>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<PlayerCamera>>,
    items: Query<(Entity, &PlacedVoxItem, &GlobalTransform)>,
    registry: Res<ImportedItemRegistry>,
    windows: Query<&Window>,
) {
    // Toggle cabling tool with C key
    if keyboard_input.just_pressed(KeyCode::KeyC) {
        active_tool.toggle_cabling();
        if !active_tool.is_cabling() {
            state.selected_source = None;
            state.hovered_port = None;
        }
        // Count items with ports for feedback
        let items_with_ports: Vec<_> = items
            .iter()
            .filter_map(|(e, item, _)| registry.get(&item.item_name).filter(|def| !def.ports.is_empty()).map(|def| (e, def.ports.len())))
            .collect();
        info!(
            "Cabling tool: {} - found {} items with ports",
            if active_tool.is_cabling() { "ACTIVATED" } else { "deactivated" },
            items_with_ports.len()
        );
    }

    // Only process if cabling tool is active
    if !active_tool.is_cabling() {
        return;
    }

    // Cancel selection with right click or escape
    if mouse_input.just_pressed(MouseButton::Right) || keyboard_input.just_pressed(KeyCode::Escape)
    {
        state.selected_source = None;
        return;
    }

    // Get camera for raycasting
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };

    let Ok(window) = windows.get_single() else {
        return;
    };

    let Some(cursor_position) = window.cursor_position() else {
        return;
    };

    // Cast ray from camera
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_position) else {
        return;
    };

    // Find hovered port
    state.hovered_port = find_port_at_ray(&ray, &items, &registry);

    // Handle left click
    if mouse_input.just_pressed(MouseButton::Left) {
        // Clone hovered port to avoid borrow issues
        let hovered = state.hovered_port.clone();
        let source = state.selected_source.clone();

        if hovered.is_none() {
            info!("Click missed - no port under cursor");
        }

        if let Some(hovered) = hovered {
            if let Some(source) = source {
                // We have a source selected, try to create connection
                if source.port_type.can_connect_to(&hovered.port_type) {
                    // Create connection
                    if let Some(conn_type) =
                        ConnectionType::from_ports(source.port_type, hovered.port_type)
                    {
                        create_connection(
                            &mut commands,
                            &mut meshes,
                            &mut materials,
                            &source,
                            &hovered,
                            conn_type,
                        );
                        info!(
                            "Created {:?} connection from {:?} to {:?}",
                            conn_type, source.item_entity, hovered.item_entity
                        );
                    }
                    state.selected_source = None;
                } else {
                    // Incompatible ports
                    info!(
                        "Cannot connect {:?} to {:?}",
                        source.port_type, hovered.port_type
                    );
                }
            } else {
                // No source selected, select this as source if it's an output
                if hovered.port_type.is_output() {
                    info!(
                        "Selected source port: {:?} at {:?}",
                        hovered.port_type, hovered.world_position
                    );
                    state.selected_source = Some(hovered);
                } else {
                    info!("Please select an output port first (DataOut, PowerOut, or PipeOut)");
                }
            }
        }
    }
}

/// Find a port at the given ray
fn find_port_at_ray(
    ray: &Ray3d,
    items: &Query<(Entity, &PlacedVoxItem, &GlobalTransform)>,
    registry: &ImportedItemRegistry,
) -> Option<SelectedPort> {
    let mut closest: Option<(f32, SelectedPort)> = None;

    for (entity, placed_item, transform) in items.iter() {
        let Some(def) = registry.get(&placed_item.item_name) else {
            continue;
        };

        // Detection radius scales with item size (larger items = easier to click)
        let port_radius = 0.25 + placed_item.voxel_size * 2.0;

        for (port_index, port) in def.ports.iter().enumerate() {
            let world_pos = port.world_position(transform, placed_item.voxel_size);

            // Check if ray passes near this port
            let to_port = world_pos - ray.origin;
            let t = to_port.dot(*ray.direction);

            if t < 0.0 {
                continue; // Port is behind camera
            }

            let closest_point = ray.origin + *ray.direction * t;
            let distance_to_ray = (world_pos - closest_point).length();

            if distance_to_ray < port_radius {
                let dist = t;
                if closest.is_none() || dist < closest.as_ref().unwrap().0 {
                    closest = Some((
                        dist,
                        SelectedPort {
                            item_entity: entity,
                            port_index,
                            port_type: port.port_type,
                            world_position: world_pos,
                        },
                    ));
                }
            }
        }
    }

    closest.map(|(_, port)| port)
}

/// Create a connection between two ports
fn create_connection(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    source: &SelectedPort,
    target: &SelectedPort,
    conn_type: ConnectionType,
) {
    // Create the connection entity
    let connection = commands
        .spawn(PortConnection {
            source_item: source.item_entity,
            source_port: source.port_index,
            target_item: target.item_entity,
            target_port: target.port_index,
            connection_type: conn_type,
            signal_value: 0.0,
        })
        .id();

    // Create wire mesh
    let wire_mesh = create_wire_mesh(source.world_position, target.world_position);
    let mesh_handle = meshes.add(wire_mesh);

    let material = StandardMaterial {
        base_color: conn_type.wire_color(),
        emissive: conn_type.wire_color().to_linear() * 2.0,
        ..default()
    };
    let material_handle = materials.add(material);

    commands.spawn((
        Mesh3d(mesh_handle),
        MeshMaterial3d(material_handle),
        Transform::default(),
        WireMesh { connection },
    ));
}

/// Create a simple wire mesh between two points
fn create_wire_mesh(start: Vec3, end: Vec3) -> Mesh {
    let direction = end - start;
    let wire_radius = 0.02;
    let segments = 8;

    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // Build cylinder along wire
    let forward = direction.normalize();
    let (right, up) = build_perpendicular_basis(forward);

    // Generate cylinder vertices
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let pos = start + direction * t;

        for j in 0..8 {
            let angle = j as f32 * std::f32::consts::TAU / 8.0;
            let offset = right * angle.cos() * wire_radius + up * angle.sin() * wire_radius;
            let vertex = pos + offset;
            let normal = offset.normalize();

            vertices.push(vertex.to_array());
            normals.push(normal.to_array());
        }
    }

    // Generate indices
    for i in 0..segments {
        let base = i as u32 * 8;
        let next_base = (i as u32 + 1) * 8;

        for j in 0..8u32 {
            let next_j = (j + 1) % 8;

            // Two triangles per quad
            indices.extend_from_slice(&[
                base + j,
                next_base + j,
                next_base + next_j,
                base + j,
                next_base + next_j,
                base + next_j,
            ]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Build perpendicular basis vectors for a direction
fn build_perpendicular_basis(forward: Vec3) -> (Vec3, Vec3) {
    let arbitrary = if forward.y.abs() < 0.9 {
        Vec3::Y
    } else {
        Vec3::X
    };
    let right = forward.cross(arbitrary).normalize();
    let up = right.cross(forward).normalize();
    (right, up)
}

/// System to highlight ports when cabling tool is active
pub fn cabling_tool_highlight(
    active_tool: Res<ActiveTool>,
    state: Res<CablingToolState>,
    items: Query<(Entity, &PlacedVoxItem, &GlobalTransform)>,
    registry: Res<ImportedItemRegistry>,
    mut gizmos: Gizmos,
) {
    if !active_tool.is_cabling() {
        return;
    }

    // Draw all ports
    for (entity, placed_item, transform) in items.iter() {
        let Some(def) = registry.get(&placed_item.item_name) else {
            continue;
        };

        for (port_index, port) in def.ports.iter().enumerate() {
            let world_pos = port.world_position(transform, placed_item.voxel_size);
            let world_dir = port.world_direction(transform);

            // Determine port color and size based on state
            let (color, size) = if let Some(source) = &state.selected_source {
                if source.item_entity == entity && source.port_index == port_index {
                    // This is the selected source
                    (Color::WHITE, 0.12)
                } else if source.port_type.can_connect_to(&port.port_type) {
                    // Compatible target
                    (Color::srgb(0.0, 1.0, 0.0), 0.1)
                } else {
                    // Incompatible
                    (port.port_type.expected_color().with_alpha(0.3), 0.06)
                }
            } else {
                // No selection - highlight outputs brighter
                if port.port_type.is_output() {
                    (port.port_type.expected_color(), 0.08)
                } else {
                    (port.port_type.expected_color().with_alpha(0.5), 0.06)
                }
            };

            // Draw port indicator
            gizmos.sphere(Isometry3d::from_translation(world_pos), size, color);

            // Draw direction indicator
            gizmos.ray(world_pos, world_dir * 0.15, color);
        }
    }

    // Draw preview line from selected source to hovered target
    if let Some(source) = &state.selected_source {
        if let Some(hovered) = &state.hovered_port {
            if source.port_type.can_connect_to(&hovered.port_type) {
                gizmos.line(
                    source.world_position,
                    hovered.world_position,
                    Color::srgb(0.0, 1.0, 0.0),
                );
            }
        }
    }
}

/// System to update wire meshes when items move
pub fn update_wire_meshes(
    connections: Query<(Entity, &PortConnection)>,
    wires: Query<(Entity, &WireMesh)>,
    items: Query<(&PlacedVoxItem, &GlobalTransform)>,
    registry: Res<ImportedItemRegistry>,
    mut meshes: ResMut<Assets<Mesh>>,
    mesh_handles: Query<&Mesh3d>,
) {
    for (wire_entity, wire) in &wires {
        let Ok((_, connection)) = connections.get(wire.connection) else {
            continue;
        };

        // Get source and target positions
        let source_pos = get_port_world_position(
            connection.source_item,
            connection.source_port,
            &items,
            &registry,
        );
        let target_pos = get_port_world_position(
            connection.target_item,
            connection.target_port,
            &items,
            &registry,
        );

        if let (Some(start), Some(end)) = (source_pos, target_pos) {
            // Update mesh if positions changed
            if let Ok(mesh_handle) = mesh_handles.get(wire_entity) {
                if let Some(mesh) = meshes.get_mut(&mesh_handle.0) {
                    *mesh = create_wire_mesh(start, end);
                }
            }
        }
    }
}

/// Get the world position of a port
fn get_port_world_position(
    item_entity: Entity,
    port_index: usize,
    items: &Query<(&PlacedVoxItem, &GlobalTransform)>,
    registry: &ImportedItemRegistry,
) -> Option<Vec3> {
    let (placed_item, transform) = items.get(item_entity).ok()?;
    let def = registry.get(&placed_item.item_name)?;
    let port = def.ports.get(port_index)?;
    Some(port.world_position(transform, placed_item.voxel_size))
}

/// Test system to toggle signals with T key
pub fn test_signal_toggle(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    active_tool: Res<ActiveTool>,
    mut connections: Query<&mut PortConnection>,
) {
    if !active_tool.is_cabling() {
        return;
    }

    // Toggle all data connections with T key
    if keyboard_input.just_pressed(KeyCode::KeyT) {
        let mut toggled_count = 0;
        for mut conn in &mut connections {
            if conn.connection_type == ConnectionType::Data {
                conn.signal_value = if conn.signal_value > 0.5 { 0.0 } else { 1.0 };
                toggled_count += 1;
                info!(
                    "Toggled data signal to {} on connection {:?} -> {:?}",
                    conn.signal_value, conn.source_item, conn.target_item
                );
            }
        }
        if toggled_count == 0 {
            info!("No data connections to toggle. Connect a button (DataOut) to a door (DataIn) first.");
        }
    }
}

/// System to handle interacting with buttons (items with DataOut ports)
/// Press E to interact with buttons you're looking at (works in any mode)
pub fn button_click_interaction(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<PlayerCamera>>,
    items: Query<(Entity, &PlacedVoxItem, &GlobalTransform)>,
    registry: Res<ImportedItemRegistry>,
    mut connections: Query<&mut PortConnection>,
    windows: Query<&Window>,
) {
    // Check for E key (interact with button) - works in any mode
    if !keyboard_input.just_pressed(KeyCode::KeyE) {
        return;
    }

    info!("E key pressed - checking for button interaction");

    // Get camera for raycasting
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };

    let Ok(window) = windows.get_single() else {
        return;
    };

    let Some(cursor_position) = window.cursor_position() else {
        return;
    };

    // Cast ray from camera
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_position) else {
        return;
    };

    // Find if we clicked on an item with a DataOut port (a button)
    if let Some(clicked_port) = find_port_at_ray(&ray, &items, &registry) {
        info!("Clicked on port: {:?} at {:?}", clicked_port.port_type, clicked_port.world_position);
        if clicked_port.port_type == PortType::DataOut {
            // Toggle all connections from this button
            let mut toggled = false;
            for mut conn in &mut connections {
                if conn.source_item == clicked_port.item_entity && conn.connection_type == ConnectionType::Data {
                    conn.signal_value = if conn.signal_value > 0.5 { 0.0 } else { 1.0 };
                    info!("Button clicked! Signal now {}", conn.signal_value);
                    toggled = true;
                }
            }
            if !toggled {
                info!("Button clicked but not connected to anything");
            }
        }
    } else {
        info!("No port found at click location");
    }
}

/// System to apply data signals to movable groups
pub fn apply_signals_to_movables(
    connections: Query<&PortConnection>,
    mut movable_groups: Query<(Entity, &mut MovableGroupState, Option<&Parent>)>,
) {
    // For each connection, check if the target has a movable group
    for conn in &connections {
        if conn.connection_type != ConnectionType::Data {
            continue;
        }

        // Find movable groups on the target item or its children
        for (entity, mut state, maybe_parent) in &mut movable_groups {
            // Check if this entity is the target directly
            let is_target = entity == conn.target_item;

            // Check if this entity is a child of the target
            let is_child_of_target = maybe_parent
                .map(|parent| parent.get() == conn.target_item)
                .unwrap_or(false);

            if is_target || is_child_of_target {
                // Apply signal to movable group target
                if (state.target - conn.signal_value).abs() > 0.01 {
                    info!(
                        "Applying signal {} to movable group {:?} (parent: {:?})",
                        conn.signal_value,
                        entity,
                        conn.target_item
                    );
                }
                state.target = conn.signal_value;
            }
        }
    }
}
