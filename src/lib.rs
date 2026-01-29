use bevy::prelude::*;

pub mod blocks;
pub mod builder;
pub mod editor;
pub mod items;
pub mod machines;
pub mod physics;
pub mod player;
pub mod rendering;
pub mod simulation;
pub mod station;
pub mod tools;
pub mod ui;
pub mod vox_import;
pub mod world;

/// Application state for game flow management
#[derive(States, Default, Clone, Eq, PartialEq, Hash, Debug)]
pub enum AppState {
    #[default]
    MainMenu,
    ShipSelection,
    ShipBuilder,
    Settings,
    Gameplay,
}

pub struct VoxelSpacePlugin;

impl Plugin for VoxelSpacePlugin {
    fn build(&self, app: &mut App) {
        // Initialize app state
        app.init_state::<AppState>();

        app.add_plugins((
            world::WorldPlugin,
            rendering::RenderingPlugin,
            player::PlayerPlugin,
            builder::BuilderPlugin,
            blocks::BlocksPlugin,
            simulation::SimulationPlugin,
            physics::PhysicsPlugin,
            station::StationPlugin,
            machines::MachinesPlugin,
            items::ItemsPlugin,
            tools::ToolsPlugin,
            ui::UiPlugin,
            editor::EditorPlugin,
        ));
    }
}
