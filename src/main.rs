//! Project Vyrlexia - Dead Cells-style Semi-Procedural Level Generation
//!
//! A level generation system for Bevy featuring:
//! - Graph-based level structure (world graph + concept graphs per biome)
//! - Template room selection with constraint matching
//! - Biome system with distinct room pools
//! - AI Director / pacing system
//! - Visualization tool for debugging and parameter tuning

use bevy::prelude::*;
use bevy_egui::EguiPlugin;
use project_vyrlexia::level_gen::LevelGenerationPlugin;
use project_vyrlexia::visualization::VisualizationPlugin;

fn main() {
    App::new()
        // Default Bevy plugins
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Project Vyrlexia - Level Generator".to_string(),
                resolution: (1280u32, 720u32).into(),
                ..default()
            }),
            ..default()
        }))
        // Egui for UI
        .add_plugins(EguiPlugin::default())
        // Level generation system
        .add_plugins(LevelGenerationPlugin)
        // Visualization/debug tool
        .add_plugins(VisualizationPlugin)
        // Startup system
        .add_systems(Startup, print_instructions)
        .run();
}

fn print_instructions() {
    info!("=== Project Vyrlexia - Level Generator ===");
    info!("Controls:");
    info!("  - Select a biome and click 'Generate Level'");
    info!("  - Mouse wheel: Zoom in/out");
    info!("  - Middle mouse drag: Pan view");
    info!("  - Click rooms in the list to select them");
    info!("==========================================");
}
