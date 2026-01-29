//! Movable voxel groups for animated item parts
//!
//! Items can have moving parts (like door panels) defined in a JSON sidecar.
//! These groups are animated based on DataIn signals.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Definition of a movable group of voxels within an item
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MovableGroup {
    /// Unique identifier for this group
    pub id: String,
    /// Indices into the voxel array, or "auto" to auto-detect
    #[serde(default, alias = "voxels")]
    pub voxel_indices: VoxelSelection,
    /// Axis of movement (normalized direction)
    pub axis: [f32; 3],
    /// Range of movement [min, max] in voxel units
    pub range: [f32; 2],
    /// Animation speed multiplier (default 1.0)
    #[serde(default = "default_speed")]
    pub speed: f32,
}

fn default_speed() -> f32 {
    1.0
}

/// How voxels are selected for a movable group
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(untagged)]
pub enum VoxelSelection {
    /// Automatically detect based on material/position
    #[default]
    Auto,
    /// Explicit list of voxel indices
    Indices(Vec<usize>),
    /// Select by color index range
    ColorRange { start: u8, end: u8 },
}

impl MovableGroup {
    /// Get the axis as a Vec3
    pub fn axis_vec(&self) -> Vec3 {
        Vec3::new(self.axis[0], self.axis[1], self.axis[2]).normalize()
    }

    /// Get the range as a tuple
    pub fn range_tuple(&self) -> (f32, f32) {
        (self.range[0], self.range[1])
    }
}

/// Runtime state for an animated movable group
#[derive(Component)]
pub struct MovableGroupState {
    /// Target position (0.0 = closed/min, 1.0 = open/max)
    pub target: f32,
    /// Current interpolated position
    pub current: f32,
    /// Animation speed (units per second at base speed)
    pub speed: f32,
    /// The movement axis (normalized)
    pub axis: Vec3,
    /// Movement range (min, max) in world units
    pub range: (f32, f32),
    /// Base position (set on first animation tick)
    pub base_position: Option<Vec3>,
}

impl Default for MovableGroupState {
    fn default() -> Self {
        Self {
            target: 0.0,
            current: 0.0,
            speed: 4.0,
            axis: Vec3::Y,
            range: (0.0, 1.0),
            base_position: None,
        }
    }
}

impl MovableGroupState {
    /// Create from a MovableGroup definition
    pub fn from_definition(def: &MovableGroup, voxel_size: f32) -> Self {
        Self {
            target: 0.0,
            current: 0.0,
            speed: 4.0 * def.speed,
            axis: def.axis_vec(),
            range: (def.range[0] * voxel_size, def.range[1] * voxel_size),
            base_position: None,
        }
    }

    /// Calculate the current offset from the base position
    pub fn current_offset(&self) -> Vec3 {
        let t = self.current;
        let distance = self.range.0 + t * (self.range.1 - self.range.0);
        self.axis * distance
    }
}

/// Component linking a movable mesh to its parent item
#[derive(Component)]
pub struct MovableGroupLink {
    /// ID of the group (matches MovableGroup.id)
    pub group_id: String,
    /// Parent item entity
    pub parent_item: Entity,
}

/// JSON sidecar structure for item definitions
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ItemSidecar {
    /// Movable groups for animated parts
    #[serde(default)]
    pub movable_groups: Vec<MovableGroup>,
    /// Override the inferred item type (rarely needed)
    #[serde(default)]
    pub override_type: Option<String>,
    /// Custom properties for special items
    #[serde(default)]
    pub properties: std::collections::HashMap<String, serde_json::Value>,
}

/// Load a JSON sidecar file if it exists
pub fn load_sidecar(vox_path: &Path) -> Option<ItemSidecar> {
    let json_path = vox_path.with_extension("json");

    if !json_path.exists() {
        return None;
    }

    match std::fs::read_to_string(&json_path) {
        Ok(contents) => match serde_json::from_str(&contents) {
            Ok(sidecar) => {
                info!("Loaded sidecar for {:?}", vox_path.file_name());
                Some(sidecar)
            }
            Err(e) => {
                warn!("Failed to parse sidecar {:?}: {}", json_path, e);
                None
            }
        },
        Err(e) => {
            warn!("Failed to read sidecar {:?}: {}", json_path, e);
            None
        }
    }
}

/// System to animate movable groups based on their target state
pub fn animate_movable_groups(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut MovableGroupState)>,
) {
    for (mut transform, mut state) in &mut query {
        // Capture base position on first tick
        if state.base_position.is_none() {
            state.base_position = Some(transform.translation);
        }
        let base = state.base_position.unwrap();

        // Skip if already at target
        if (state.current - state.target).abs() < 0.001 {
            state.current = state.target;
            continue;
        }

        // Lerp toward target
        let delta = time.delta_secs() * state.speed;
        if state.current < state.target {
            state.current = (state.current + delta).min(state.target);
        } else {
            state.current = (state.current - delta).max(state.target);
        }

        // Update transform (base position + offset)
        transform.translation = base + state.current_offset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_movable_group_parsing() {
        let json = r#"{
            "movable_groups": [
                {
                    "id": "panel",
                    "axis": [0, 1, 0],
                    "range": [0, 8]
                }
            ]
        }"#;

        let sidecar: ItemSidecar = serde_json::from_str(json).unwrap();
        assert_eq!(sidecar.movable_groups.len(), 1);
        assert_eq!(sidecar.movable_groups[0].id, "panel");
        assert_eq!(sidecar.movable_groups[0].axis, [0.0, 1.0, 0.0]);
    }

    #[test]
    fn test_movable_state_offset() {
        let state = MovableGroupState {
            target: 1.0,
            current: 0.5,
            speed: 4.0,
            axis: Vec3::Y,
            range: (0.0, 2.0),
        };

        let offset = state.current_offset();
        assert!((offset.y - 1.0).abs() < 0.001); // 0.5 * 2.0 = 1.0
    }
}
