// Builder module - Ship and Item construction
use bevy::prelude::*;

pub mod components;
pub mod crafting;
pub mod ghost_block;
pub mod grid;
pub mod item_builder;
pub mod kinetics;
pub mod pipe_tool;
pub mod ship_builder;
pub mod ui;
pub mod validation;

pub use components::{Component, PlacedComponent};
pub use crafting::{CraftedItem, CraftedItemType};
pub use ghost_block::{despawn_build_mode_visuals, update_ghost_block, GhostBlock};
pub use grid::{spawn_build_grid, update_build_grid, BuildGrid};
pub use item_builder::{ItemBuildMode, ITEM_VOXEL_SIZE, FABRICATOR_DISPLAY_SCALE};
pub use kinetics::{RotationAxis, StressUnits, RPM};
pub use ship_builder::*;

pub struct BuilderPlugin;

impl Plugin for BuilderPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(bevy_egui::EguiPlugin)
            // Ship builder events
            .add_event::<EnterBuildModeEvent>()
            .add_event::<ExitBuildModeEvent>()
            // Item builder events
            .add_event::<EnterItemBuildModeEvent>()
            .add_event::<ExitItemBuildModeEvent>()
            .add_systems(
                Update,
                (
                    // Ship builder systems
                    handle_build_mode_toggle,
                    build_mode_input_system.run_if(resource_exists::<BuildMode>),
                    update_ghost_block.run_if(resource_exists::<BuildMode>),
                    update_build_grid.run_if(resource_exists::<BuildMode>),
                    render_pressure_overlay.run_if(resource_exists::<BuildMode>),
                    ui::build_mode_ui_system,
                    // Item builder systems
                    handle_item_build_mode_toggle,
                    item_build_mode_input_system.run_if(resource_exists::<ItemBuildMode>),
                    update_item_ghost_block.run_if(resource_exists::<ItemBuildMode>),
                    update_item_component_visuals.run_if(resource_exists::<ItemBuildMode>),
                    ui::item_build_mode_ui_system,
                ),
            )
            .add_systems(
                Update,
                (
                    (ghost_block::spawn_build_mode_visuals, spawn_build_grid)
                        .run_if(on_event::<EnterBuildModeEvent>),
                    despawn_build_mode_visuals.run_if(on_event::<ExitBuildModeEvent>),
                    spawn_item_builder_visuals.run_if(on_event::<EnterItemBuildModeEvent>),
                    despawn_item_builder_visuals.run_if(on_event::<ExitItemBuildModeEvent>),
                ),
            );
    }
}

/// Event to enter build mode
#[derive(Event)]
pub struct EnterBuildModeEvent {
    pub build_center: Vec3,
}

/// Event to exit build mode
#[derive(Event)]
pub struct ExitBuildModeEvent;

/// Event to enter item build mode
#[derive(Event)]
pub struct EnterItemBuildModeEvent {
    pub world_pos: Vec3,
}

/// Event to exit item build mode
#[derive(Event)]
pub struct ExitItemBuildModeEvent;

/// Resource that exists only when in ship build mode
#[derive(Resource)]
pub struct BuildMode {
    /// Current cursor position in voxel coordinates
    pub cursor_pos: IVec3,
    /// Currently selected block type index
    pub selected_block_index: usize,
    /// Current block orientation
    pub orientation: crate::world::Orientation,
    /// Center of the build area
    pub build_center: IVec3,
    /// Size of the build area (half-extent)
    pub build_size: i32,
    /// Show pressure overlay (V key)
    pub show_pressure: bool,
    /// Item placement mode (true = placing VOX items, false = placing blocks)
    pub item_mode: bool,
    /// Currently selected VOX item index (when in item mode)
    pub selected_item_index: usize,
}

impl BuildMode {
    pub fn new(build_center: Vec3) -> Self {
        let center = crate::world::VoxelWorld::world_to_voxel(build_center);
        Self {
            cursor_pos: center + IVec3::Y,
            selected_block_index: 0,
            orientation: crate::world::Orientation::default(),
            build_center: center,
            build_size: 20,
            show_pressure: false,
            item_mode: false,
            selected_item_index: 0,
        }
    }

    /// Create build mode for the hangar (smaller build area, positioned for ship building)
    pub fn new_in_hangar(build_center: Vec3) -> Self {
        let center = crate::world::VoxelWorld::world_to_voxel(build_center);
        Self {
            cursor_pos: center + IVec3::Y,
            selected_block_index: 0,
            orientation: crate::world::Orientation::default(),
            build_center: center,
            // Hangar is 30 voxels wide and 15 high, so 12 half-extent fits well
            build_size: 12,
            show_pressure: false,
            item_mode: false,
            selected_item_index: 0,
        }
    }

    pub fn selected_block_type(&self) -> crate::world::BlockType {
        let types = crate::world::BlockType::all_placeable();
        types[self.selected_block_index % types.len()]
    }

    pub fn cycle_block_type(&mut self) {
        let types = crate::world::BlockType::all_placeable();
        self.selected_block_index = (self.selected_block_index + 1) % types.len();
    }

    pub fn rotate_block(&mut self) {
        self.orientation = self.orientation.rotate_y();
    }

    pub fn is_in_build_area(&self, pos: IVec3) -> bool {
        let relative = pos - self.build_center;
        relative.x.abs() <= self.build_size
            && relative.y >= 0
            && relative.y <= self.build_size
            && relative.z.abs() <= self.build_size
    }
}

/// Marker component for item builder visual entities
#[derive(Component)]
pub struct ItemBuilderVisual;

/// Marker component for item builder ghost block
#[derive(Component)]
pub struct ItemGhostBlock;

/// Marker component for placed component visuals
#[derive(Component)]
pub struct PlacedComponentVisual {
    pub grid_pos: IVec3,
}

/// System to toggle ship build mode with B key
fn handle_build_mode_toggle(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    build_mode: Option<Res<BuildMode>>,
    ship_build_mode: Option<Res<crate::blocks::ShipBuildMode>>,
    item_build_mode: Option<Res<ItemBuildMode>>,
    mut enter_events: EventWriter<EnterBuildModeEvent>,
    mut exit_events: EventWriter<ExitBuildModeEvent>,
    mut active_ship: ResMut<crate::blocks::ActiveShip>,
) {
    // Don't toggle ship build mode if in item build mode
    if item_build_mode.is_some() {
        return;
    }

    if keyboard.just_pressed(KeyCode::KeyB) {
        if ship_build_mode.is_some() {
            // Exit new ship build mode
            commands.remove_resource::<crate::blocks::ShipBuildMode>();
            commands.remove_resource::<BuildMode>();
            exit_events.send(ExitBuildModeEvent);
            info!("Exited ship build mode");
        } else if build_mode.is_some() {
            // Exit old build mode
            commands.remove_resource::<BuildMode>();
            exit_events.send(ExitBuildModeEvent);
        } else {
            // Enter new ship build mode
            let build_center = Vec3::new(0.0, 0.25, 0.0);

            // Create a new ship if none exists
            let ship_entity = if let Some(existing) = active_ship.ship_entity {
                existing
            } else {
                let ship = crate::blocks::Ship {
                    name: "Player Ship".to_string(),
                    world_position: build_center,
                    ..crate::blocks::Ship::new("Player Ship")
                };
                let entity = commands.spawn(ship).id();
                active_ship.ship_entity = Some(entity);
                info!("Created new ship for building");
                entity
            };

            // Enter ship build mode
            commands.insert_resource(crate::blocks::ShipBuildMode::new(ship_entity));
            commands.insert_resource(BuildMode::new(build_center));
            enter_events.send(EnterBuildModeEvent { build_center });
            info!("Entered ship build mode - use WASD/QE to move, Space to place, Tab to cycle blocks");
        }
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        if ship_build_mode.is_some() {
            commands.remove_resource::<crate::blocks::ShipBuildMode>();
        }
        if build_mode.is_some() {
            commands.remove_resource::<BuildMode>();
            exit_events.send(ExitBuildModeEvent);
        }
    }
}

/// System to handle item build mode exit (I key or Escape)
/// Note: Entering item build mode is now handled by interaction system (E key near fabricator)
fn handle_item_build_mode_toggle(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    item_build_mode: Option<Res<ItemBuildMode>>,
    mut exit_events: EventWriter<ExitItemBuildModeEvent>,
) {
    // Only handle exit, entry is via interaction with fabricator
    if item_build_mode.is_none() {
        return;
    }

    // I key or Escape to exit
    if keyboard.just_pressed(KeyCode::KeyI) || keyboard.just_pressed(KeyCode::Escape) {
        commands.remove_resource::<ItemBuildMode>();
        exit_events.send(ExitItemBuildModeEvent);
    }
}

/// System to handle item build mode keyboard input
fn item_build_mode_input_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut item_build_mode: ResMut<ItemBuildMode>,
) {
    // Movement
    if keyboard.just_pressed(KeyCode::KeyW) {
        item_build_mode.move_cursor(IVec3::NEG_Z);
    }
    if keyboard.just_pressed(KeyCode::KeyS) {
        item_build_mode.move_cursor(IVec3::Z);
    }
    if keyboard.just_pressed(KeyCode::KeyA) {
        item_build_mode.move_cursor(IVec3::NEG_X);
    }
    if keyboard.just_pressed(KeyCode::KeyD) {
        item_build_mode.move_cursor(IVec3::X);
    }
    if keyboard.just_pressed(KeyCode::KeyQ) {
        item_build_mode.move_cursor(IVec3::NEG_Y);
    }
    if keyboard.just_pressed(KeyCode::KeyE) {
        item_build_mode.move_cursor(IVec3::Y);
    }

    // Place/delete
    if keyboard.just_pressed(KeyCode::Space) {
        item_build_mode.place_component();
    }
    if keyboard.just_pressed(KeyCode::Backspace) {
        item_build_mode.delete_component();
    }

    // Component selection
    if keyboard.just_pressed(KeyCode::Tab) {
        if keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight) {
            item_build_mode.cycle_component_back();
        } else {
            item_build_mode.cycle_component();
        }
    }

    // Rotation
    if keyboard.just_pressed(KeyCode::KeyR) {
        item_build_mode.rotate();
    }

    // Axis cycling
    if keyboard.just_pressed(KeyCode::KeyX) {
        item_build_mode.cycle_axis();
    }

    // Toggle kinetic visualization
    if keyboard.just_pressed(KeyCode::KeyV) {
        item_build_mode.show_kinetics = !item_build_mode.show_kinetics;
    }

    // Clear grid
    if keyboard.just_pressed(KeyCode::KeyC)
        && (keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight))
    {
        item_build_mode.clear_grid();
    }
}

/// Spawn visual entities for item builder mode
fn spawn_item_builder_visuals(
    mut commands: Commands,
    item_build_mode: Res<ItemBuildMode>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let grid_size = 16.0 * FABRICATOR_DISPLAY_SCALE;
    let origin = item_build_mode.world_pos;

    // Floor plane (build platform)
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(grid_size / 2.0)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.2, 0.5, 0.6, 0.7),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            emissive: LinearRgba::new(0.1, 0.2, 0.3, 1.0),
            ..default()
        })),
        Transform::from_translation(origin + Vec3::new(0.0, 0.01, 0.0)),
        ItemBuilderVisual,
    ));

    // Ghost block for cursor (larger for visibility)
    let ghost_size = FABRICATOR_DISPLAY_SCALE * 0.95;
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(ghost_size, ghost_size, ghost_size))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.5, 0.8, 0.5, 0.6),
            alpha_mode: AlphaMode::Blend,
            emissive: LinearRgba::new(0.2, 0.4, 0.2, 1.0),
            ..default()
        })),
        Transform::from_translation(origin),
        ItemBuilderVisual,
        ItemGhostBlock,
    ));
}

/// Despawn item builder visual entities
fn despawn_item_builder_visuals(
    mut commands: Commands,
    query: Query<Entity, With<ItemBuilderVisual>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

/// Update the item builder ghost block position and color
fn update_item_ghost_block(
    item_build_mode: Res<ItemBuildMode>,
    mut ghost_query: Query<(&mut Transform, &MeshMaterial3d<StandardMaterial>), With<ItemGhostBlock>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok((mut transform, material_handle)) = ghost_query.get_single_mut() else {
        return;
    };

    // Convert grid position to world position using display scale
    let world_pos = item_builder::grid_to_world_display(
        item_build_mode.cursor_pos,
        item_build_mode.world_pos,
        item_build_mode.grid.size,
    );
    // Center the cube on the voxel
    transform.translation = world_pos + Vec3::splat(FABRICATOR_DISPLAY_SCALE / 2.0);

    // Update ghost color based on selected component
    if let Some(material) = materials.get_mut(&material_handle.0) {
        let component = item_build_mode.selected_component();
        let base_color = component.color();
        // Make it semi-transparent with glow
        material.base_color = base_color.with_alpha(0.7);
        let linear = base_color.to_linear();
        material.emissive = LinearRgba::new(linear.red * 0.3, linear.green * 0.3, linear.blue * 0.3, 1.0);
    }
}

/// Update visual meshes for placed components in the item builder
fn update_item_component_visuals(
    mut commands: Commands,
    item_build_mode: Res<ItemBuildMode>,
    existing_visuals: Query<(Entity, &PlacedComponentVisual)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Only update when the grid changes
    if !item_build_mode.is_changed() {
        return;
    }

    // Get current filled positions
    let filled_positions: std::collections::HashSet<IVec3> =
        item_build_mode.grid.filled_positions().into_iter().collect();

    // Track which positions already have visuals
    let mut existing_positions: std::collections::HashSet<IVec3> = std::collections::HashSet::new();

    // Remove visuals for positions that no longer have components
    for (entity, visual) in existing_visuals.iter() {
        if !filled_positions.contains(&visual.grid_pos) {
            commands.entity(entity).despawn_recursive();
        } else {
            existing_positions.insert(visual.grid_pos);
        }
    }

    // Spawn visuals for new positions using display scale
    let cube_size = FABRICATOR_DISPLAY_SCALE * 0.9;
    for pos in filled_positions {
        if existing_positions.contains(&pos) {
            continue;
        }

        let Some(placed) = item_build_mode.grid.get(pos) else {
            continue;
        };

        let world_pos = item_builder::grid_to_world_display(
            pos,
            item_build_mode.world_pos,
            item_build_mode.grid.size,
        );
        let color = placed.component.color();
        let linear = color.to_linear();

        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(cube_size, cube_size, cube_size))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: color,
                emissive: LinearRgba::new(linear.red * 0.1, linear.green * 0.1, linear.blue * 0.1, 1.0),
                ..default()
            })),
            Transform::from_translation(world_pos + Vec3::splat(FABRICATOR_DISPLAY_SCALE / 2.0)),
            ItemBuilderVisual,
            PlacedComponentVisual { grid_pos: pos },
        ));
    }
}

/// System to render pressure overlay when in build mode (toggle with V)
/// TODO: Update to use Ship.gas instead of removed GasWorld
fn render_pressure_overlay(
    _build_mode: Res<BuildMode>,
) {
    // Disabled until updated to use Ship.gas
}
