//! Generic Item Import System
//!
//! Items are defined by .vox files with optional JSON sidecars.
//! The game infers item behavior from ports (reserved palette colors)
//! and materials rather than explicit tags.
//!
//! ## Port Colors (Reserved Palette Indices 250-255)
//!
//! | Index | Color   | Port Type | Purpose              |
//! |-------|---------|-----------|----------------------|
//! | 250   | Cyan    | DataIn    | Receives signals     |
//! | 251   | Blue    | DataOut   | Sends signals        |
//! | 252   | Red     | PowerIn   | Receives power       |
//! | 253   | Orange  | PowerOut  | Provides power       |
//! | 254   | Brown   | PipeIn    | Fluid/gas input      |
//! | 255   | Green   | PipeOut   | Fluid/gas output     |

use bevy::prelude::*;

pub mod inference;
pub mod movable;
pub mod placement;
pub mod ports;
pub mod registry;

pub use inference::InferredItemType;
pub use movable::{MovableGroup, MovableGroupState};
pub use placement::{PlacedImportedItem, spawn_imported_item};
pub use ports::{Port, PortType};
pub use registry::{ImportedItemDef, ImportedItemRegistry};

/// Plugin for the generic item import system
pub struct ItemsPlugin;

impl Plugin for ItemsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ImportedItemRegistry>()
            .add_systems(
                Startup,
                registry::process_loaded_vox_items.after(crate::machines::vox_items::scan_and_load_vox_items),
            )
            .add_systems(
                Update,
                (
                    movable::animate_movable_groups,
                    placement::update_item_state_from_data_inputs,
                ),
            );
    }
}
