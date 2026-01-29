use super::{Player, PlayerCamera, PlayerState, GRAVITY, JUMP_VELOCITY};
use crate::builder::BuildMode;
use crate::ui::{GameState, FabricatorOpen};
use crate::world::VoxelWorld;
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, PrimaryWindow};

/// Player collision radius (half-width) - 1 voxel = 0.25
const PLAYER_RADIUS: f32 = 0.25; // 2 voxels wide total
/// Player height - 4 voxels = 1.0
const PLAYER_HEIGHT: f32 = 1.0;
/// Eye level offset from feet
const EYE_HEIGHT: f32 = 0.85; // Eyes near top of head
/// Ground check distance
const GROUND_CHECK: f32 = 0.05;

/// System for player movement with collision detection and gravity
pub fn player_movement_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    build_mode: Option<Res<BuildMode>>,
    fabricator_open: Option<Res<FabricatorOpen>>,
    game_state: Res<GameState>,
    world: Res<VoxelWorld>,
    mut player_query: Query<(&mut Transform, &mut PlayerState), With<Player>>,
) {
    // Don't process movement if paused, in build mode, or fabricator open
    if game_state.paused || build_mode.is_some() || fabricator_open.is_some() {
        return;
    }

    let Ok((mut player_transform, mut state)) = player_query.get_single_mut() else {
        return;
    };

    let dt = time.delta_secs().min(0.05);
    let speed = state.speed;

    // Toggle fly mode with F key
    if keyboard.just_pressed(KeyCode::KeyF) {
        state.fly_mode = !state.fly_mode;
        state.vertical_velocity = 0.0;
        info!("Fly mode: {}", if state.fly_mode { "ON" } else { "OFF" });
    }

    // Get movement directions from player transform
    let forward = player_transform.forward().as_vec3();
    let right = player_transform.right().as_vec3();
    let forward_flat = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    let right_flat = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();

    // Build horizontal input
    let mut move_dir = Vec3::ZERO;
    if keyboard.pressed(KeyCode::KeyW) { move_dir += forward_flat; }
    if keyboard.pressed(KeyCode::KeyS) { move_dir -= forward_flat; }
    if keyboard.pressed(KeyCode::KeyA) { move_dir -= right_flat; }
    if keyboard.pressed(KeyCode::KeyD) { move_dir += right_flat; }

    if move_dir.length_squared() > 0.0 {
        move_dir = move_dir.normalize();
    }

    if state.fly_mode {
        // === FLY MODE - direct control ===
        let mut fly_dir = move_dir;
        if keyboard.pressed(KeyCode::Space) { fly_dir.y += 1.0; }
        if keyboard.pressed(KeyCode::ShiftLeft) { fly_dir.y -= 1.0; }

        if fly_dir.length_squared() > 0.0 {
            fly_dir = fly_dir.normalize();
        }

        let movement = fly_dir * speed * dt;
        apply_movement_with_collision(&mut player_transform, &world, movement);

    } else {
        // === WALK MODE - gravity + jump ===

        // Ground check
        state.on_ground = check_ground(&world, player_transform.translation);

        // Horizontal movement - direct, no acceleration
        let horizontal_movement = move_dir * speed * dt;

        // Vertical - gravity and jump
        if state.on_ground {
            if state.vertical_velocity < 0.0 {
                state.vertical_velocity = 0.0;
            }
            if keyboard.just_pressed(KeyCode::Space) {
                state.vertical_velocity = JUMP_VELOCITY;
            }
        } else {
            state.vertical_velocity -= GRAVITY * dt;
            state.vertical_velocity = state.vertical_velocity.max(-25.0); // Terminal velocity
        }

        let vertical_movement = state.vertical_velocity * dt;

        // Combine and apply
        let movement = Vec3::new(horizontal_movement.x, vertical_movement, horizontal_movement.z);
        let old_y = player_transform.translation.y;
        apply_movement_with_collision(&mut player_transform, &world, movement);

        // Check if we hit something while falling
        if state.vertical_velocity < 0.0 {
            let actual_y_move = player_transform.translation.y - old_y;
            if actual_y_move.abs() < vertical_movement.abs() * 0.5 {
                state.vertical_velocity = 0.0;
                state.on_ground = true;
            }
        }
    }
}

/// Apply movement with per-axis collision detection
fn apply_movement_with_collision(transform: &mut Transform, world: &VoxelWorld, movement: Vec3) {
    // Try each axis separately for sliding along walls

    // X axis
    if movement.x != 0.0 {
        let new_x = transform.translation.x + movement.x;
        if !check_collision_at(world, Vec3::new(new_x, transform.translation.y, transform.translation.z)) {
            transform.translation.x = new_x;
        }
    }

    // Y axis
    if movement.y != 0.0 {
        let new_y = transform.translation.y + movement.y;
        if !check_collision_at(world, Vec3::new(transform.translation.x, new_y, transform.translation.z)) {
            transform.translation.y = new_y;
        }
    }

    // Z axis
    if movement.z != 0.0 {
        let new_z = transform.translation.z + movement.z;
        if !check_collision_at(world, Vec3::new(transform.translation.x, transform.translation.y, new_z)) {
            transform.translation.z = new_z;
        }
    }
}

/// Check if there's ground below the given position
fn check_ground(world: &VoxelWorld, pos: Vec3) -> bool {
    // Check slightly below feet at corners
    let check_y = pos.y - GROUND_CHECK;

    // Check center and corners of player's feet
    for &(dx, dz) in &[(0.0, 0.0), (-PLAYER_RADIUS * 0.7, 0.0), (PLAYER_RADIUS * 0.7, 0.0),
                        (0.0, -PLAYER_RADIUS * 0.7), (0.0, PLAYER_RADIUS * 0.7)] {
        let check_pos = Vec3::new(pos.x + dx, check_y, pos.z + dz);
        let voxel_pos = VoxelWorld::world_to_voxel(check_pos);
        if world.is_solid(voxel_pos) {
            return true;
        }
    }
    false
}

/// Check if player collides at position - simplified AABB check
fn check_collision_at(world: &VoxelWorld, pos: Vec3) -> bool {
    // Player AABB: centered at pos, extending PLAYER_RADIUS in X/Z and PLAYER_HEIGHT up
    // Check the 4 corners at feet and head level (8 points total)
    let r = PLAYER_RADIUS * 0.9; // Slightly smaller for smoother movement

    for &y_off in &[0.1, PLAYER_HEIGHT * 0.5, PLAYER_HEIGHT - 0.1] {
        for &(dx, dz) in &[(-r, -r), (r, -r), (-r, r), (r, r)] {
            let check = Vec3::new(pos.x + dx, pos.y + y_off, pos.z + dz);
            let voxel_pos = VoxelWorld::world_to_voxel(check);
            if world.is_solid(voxel_pos) {
                return true;
            }
        }
    }
    false
}

/// System for player look (mouse) - works in both normal and build mode
pub fn player_look_system(
    mut mouse_motion: EventReader<MouseMotion>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    game_state: Res<GameState>,
    build_mode: Option<Res<BuildMode>>,
    fabricator_open: Option<Res<FabricatorOpen>>,
    mut player_query: Query<(&mut Transform, &mut PlayerState), With<Player>>,
    mut camera_query: Query<&mut Transform, (With<PlayerCamera>, Without<Player>)>,
) {
    // Don't look when paused or fabricator open
    if game_state.paused || fabricator_open.is_some() {
        mouse_motion.clear();
        return;
    }

    let Ok(window) = windows.get_single() else {
        return;
    };

    let in_build_mode = build_mode.is_some();

    // In build mode: look around while holding right mouse button
    // In normal mode: look around when cursor is grabbed (locked)
    let should_look = if in_build_mode {
        mouse_button.pressed(MouseButton::Right)
    } else {
        window.cursor_options.grab_mode == CursorGrabMode::Confined
    };

    if !should_look {
        mouse_motion.clear();
        return;
    }

    let Ok((mut player_transform, mut state)) = player_query.get_single_mut() else {
        return;
    };

    let Ok(mut camera_transform) = camera_query.get_single_mut() else {
        return;
    };

    // Accumulate mouse motion
    let mut delta = Vec2::ZERO;
    for event in mouse_motion.read() {
        delta += event.delta;
    }

    if delta.length_squared() > 0.0 {
        // Update yaw (horizontal rotation) - applied to player
        state.yaw -= delta.x * state.look_sensitivity;

        // Update pitch (vertical rotation) - applied to camera
        state.pitch -= delta.y * state.look_sensitivity;
        state.pitch = state.pitch.clamp(-1.5, 1.5); // Limit looking up/down

        // Apply rotations
        player_transform.rotation = Quat::from_rotation_y(state.yaw);
        camera_transform.rotation = Quat::from_rotation_x(state.pitch);
    }
}
