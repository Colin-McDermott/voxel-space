use bevy::{
    prelude::*,
    render::settings::{RenderCreation, WgpuSettings},
    window::PresentMode,
};
use voxel_space::VoxelSpacePlugin;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Stellar Drift".to_string(),
                        resolution: (1280.0, 720.0).into(),
                        present_mode: PresentMode::AutoNoVsync, // Uncapped FPS for max GPU usage
                        ..default()
                    }),
                    ..default()
                })
                .set(bevy::render::RenderPlugin {
                    render_creation: RenderCreation::Automatic(WgpuSettings {
                        // Use all available GPU features
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(VoxelSpacePlugin)
        .run();
}
