//! Tools module - player tools for interacting with items
//!
//! Tools are specialized interaction modes the player can activate
//! to perform specific tasks like connecting ports with cables.

use bevy::prelude::*;

pub mod cabling;

pub use cabling::{CablingTool, CablingToolState, PortConnection};

/// Plugin for all player tools
pub struct ToolsPlugin;

impl Plugin for ToolsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CablingToolState>()
            .init_resource::<ActiveTool>()
            .add_systems(
                Update,
                (
                    cabling::cabling_tool_input,
                    cabling::cabling_tool_highlight,
                    cabling::update_wire_meshes,
                    cabling::test_signal_toggle,
                    cabling::apply_signals_to_movables,
                    cabling::button_click_interaction,
                ),
            );
    }
}

/// Currently active tool (if any)
#[derive(Resource, Default)]
pub struct ActiveTool {
    pub tool: Option<ToolType>,
}

/// Available tool types
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolType {
    /// Cabling tool for connecting ports
    Cabling,
}

impl ActiveTool {
    /// Check if cabling tool is active
    pub fn is_cabling(&self) -> bool {
        matches!(self.tool, Some(ToolType::Cabling))
    }

    /// Activate cabling tool
    pub fn activate_cabling(&mut self) {
        self.tool = Some(ToolType::Cabling);
    }

    /// Deactivate current tool
    pub fn deactivate(&mut self) {
        self.tool = None;
    }

    /// Toggle cabling tool
    pub fn toggle_cabling(&mut self) {
        if self.is_cabling() {
            self.deactivate();
        } else {
            self.activate_cabling();
        }
    }
}
