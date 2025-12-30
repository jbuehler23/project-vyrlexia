//! Visualization plugin

use bevy::prelude::*;
use bevy_egui::EguiPrimaryContextPass;
use crate::level_gen::world_graph::BiomeId;
use crate::level_gen::concept_graph::ConceptNodeId;
use crate::level_gen::output::{GeneratedLayout, CurrentLayout};
use crate::level_gen::generator::GenerationSeed;

/// Plugin for the visualization tool
pub struct VisualizationPlugin;

impl Plugin for VisualizationPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<VisualizationState>()
            .add_systems(Startup, setup_visualization)
            // Run egui UI system in EguiPrimaryContextPass (proper schedule for egui)
            .add_systems(EguiPrimaryContextPass, super::controls::control_panel_system)
            .add_systems(Update, (
                super::graph_view::render_layout_system,
                super::camera::camera_controls_system,
                center_camera_on_new_layout,
            ));
    }
}

/// Center camera when a new layout is generated
fn center_camera_on_new_layout(
    current_layout: Res<CurrentLayout>,
    mut camera_query: Query<&mut Transform, With<VisualizationCamera>>,
    mut last_room_count: Local<usize>,
) {
    let Some(layout) = current_layout.get() else {
        return;
    };

    // Only recenter when layout changes (different room count)
    if layout.rooms.len() == *last_room_count {
        return;
    }
    *last_room_count = layout.rooms.len();

    let Ok(mut transform) = camera_query.single_mut() else {
        return;
    };

    // Calculate center of layout bounds
    let center_x = (layout.bounds.min.x + layout.bounds.max.x) as f32 / 2.0 * 8.0;
    let center_y = (layout.bounds.min.y + layout.bounds.max.y) as f32 / 2.0 * 8.0;

    transform.translation.x = center_x;
    transform.translation.y = center_y;

    info!("Camera centered on layout at ({}, {})", center_x, center_y);
}

/// State for the visualization tool
#[derive(Resource)]
pub struct VisualizationState {
    /// Current view mode
    pub view_mode: ViewMode,
    /// Selected biome for generation
    pub selected_biome: Option<BiomeId>,
    /// Current seed input (as string for editing)
    pub seed_input: String,
    /// Selected room for detail view
    pub selected_room: Option<ConceptNodeId>,
    /// Show grid overlay
    pub show_grid: bool,
    /// Show room connections
    pub show_connections: bool,
    /// Current zoom level
    pub zoom: f32,
    /// Show room labels
    pub show_labels: bool,
    /// Show pacing info
    pub show_pacing: bool,
}

impl Default for VisualizationState {
    fn default() -> Self {
        Self {
            view_mode: ViewMode::Layout,
            selected_biome: Some(BiomeId(1)), // Default to first biome
            seed_input: String::new(),
            selected_room: None,
            show_grid: true,
            show_connections: true,
            zoom: 1.0,
            show_labels: true,
            show_pacing: false,
        }
    }
}

impl VisualizationState {
    /// Get the seed from input, or None if invalid
    pub fn get_seed(&self) -> Option<GenerationSeed> {
        if self.seed_input.is_empty() {
            None
        } else {
            self.seed_input.parse().ok().map(GenerationSeed)
        }
    }

    /// Set seed input from a seed value
    pub fn set_seed(&mut self, seed: GenerationSeed) {
        self.seed_input = seed.0.to_string();
    }

    /// Generate a random seed and set it
    pub fn randomize_seed(&mut self) {
        self.set_seed(GenerationSeed::random());
    }
}

/// View modes for the visualization
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    /// Show the abstract concept graph
    ConceptGraph,
    /// Show the spatial layout of placed rooms
    #[default]
    Layout,
    /// Show details of a single room
    RoomDetail,
}

/// Setup the visualization camera and initial state
fn setup_visualization(mut commands: Commands) {
    // Spawn 2D camera
    commands.spawn((
        Camera2d,
        VisualizationCamera,
    ));

    info!("Visualization system initialized");
}

/// Marker component for the visualization camera
#[derive(Component)]
pub struct VisualizationCamera;
