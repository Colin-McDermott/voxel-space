// Terminal interaction for ship builder and crafting
// Placeholder for Phase 1

use bevy::prelude::*;

/// Component marking a terminal that can be interacted with
#[derive(Component)]
pub struct Terminal {
    pub terminal_type: TerminalType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalType {
    ShipBuilder,
    ItemCrafter,
    StationControl,
    Navigation,
}

/// Event fired when player interacts with a terminal
#[derive(Event)]
pub struct TerminalInteractEvent {
    pub terminal_entity: Entity,
    pub terminal_type: TerminalType,
}
