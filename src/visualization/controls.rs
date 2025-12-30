//! Egui control panel for visualization

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use crate::level_gen::world_graph::WorldGraph;
use crate::level_gen::generator::GenerateLevelEvent;
use crate::level_gen::output::CurrentLayout;
use crate::level_gen::pacing::PacingDirector;
use super::plugin::{VisualizationState, ViewMode};

/// System that renders the control panel
pub fn control_panel_system(
    mut contexts: EguiContexts,
    mut state: ResMut<VisualizationState>,
    mut generate_events: MessageWriter<GenerateLevelEvent>,
    world_graph: Option<Res<WorldGraph>>,
    current_layout: Res<CurrentLayout>,
    pacing_director: Res<PacingDirector>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    egui::SidePanel::left("control_panel")
        .default_width(280.0)
        .show(ctx, |ui| {
            ui.heading("Level Generator");
            ui.separator();

            // Biome selection
            ui.label("Biome:");
            if let Some(world_graph) = &world_graph {
                egui::ComboBox::from_id_salt("biome_select")
                    .selected_text(
                        state.selected_biome
                            .and_then(|id| world_graph.get_biome(id))
                            .map(|b| b.name.as_str())
                            .unwrap_or("Select...")
                    )
                    .show_ui(ui, |ui| {
                        for biome in &world_graph.biomes {
                            let selected = state.selected_biome == Some(biome.id);
                            if ui.selectable_label(selected, &biome.name).clicked() {
                                state.selected_biome = Some(biome.id);
                            }
                        }
                    });
            } else {
                ui.label("No world graph loaded");
            }

            ui.separator();

            // Seed input
            ui.label("Seed:");
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut state.seed_input);
                if ui.button("Random").clicked() {
                    state.randomize_seed();
                }
            });

            ui.separator();

            // Generate button
            let can_generate = state.selected_biome.is_some();
            ui.add_enabled_ui(can_generate, |ui| {
                if ui.button("Generate Level").clicked() {
                    if let Some(biome) = state.selected_biome {
                        let seed = state.get_seed();
                        generate_events.write(GenerateLevelEvent {
                            biome,
                            seed,
                        });
                    }
                }
            });

            ui.separator();

            // View options
            ui.heading("View Options");

            ui.horizontal(|ui| {
                ui.selectable_value(&mut state.view_mode, ViewMode::Layout, "Layout");
                ui.selectable_value(&mut state.view_mode, ViewMode::ConceptGraph, "Graph");
            });

            ui.checkbox(&mut state.show_grid, "Show Grid");
            ui.checkbox(&mut state.show_connections, "Show Connections");
            ui.checkbox(&mut state.show_labels, "Show Labels");
            ui.checkbox(&mut state.show_pacing, "Show Pacing");

            ui.separator();

            // Layout info
            if let Some(layout) = current_layout.get() {
                ui.heading("Layout Info");
                ui.label(format!("Seed: {}", layout.seed));
                ui.label(format!("Rooms: {}", layout.rooms.len()));
                ui.label(format!("Critical Path: {} rooms", layout.critical_path.len()));
                ui.label(format!(
                    "Bounds: {}x{}",
                    layout.bounds.width(),
                    layout.bounds.height()
                ));

                ui.separator();

                // Pacing summary
                if state.show_pacing {
                    ui.heading("Pacing");
                    let pacing = pacing_director.assign_pacing(layout);
                    let summary = pacing_director.summarize(&pacing);
                    ui.label(format!("Avg Difficulty: {:.2}", summary.average_difficulty));
                    ui.label(format!("Max Difficulty: {:.2}", summary.max_difficulty));
                    ui.label(format!("Peaks: {}", summary.peak_count));
                    ui.label(format!("Valleys: {}", summary.valley_count));
                }

                ui.separator();

                // Room list
                ui.heading("Rooms");
                egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| {
                        for room in &layout.rooms {
                            let is_selected = state.selected_room == Some(room.concept_node);
                            let on_path = layout.is_on_critical_path(room.concept_node);
                            let label = format!(
                                "{:?} {:?} ({}, {})",
                                room.concept_node,
                                room.node_type,
                                room.position.x,
                                room.position.y
                            );

                            let response = ui.selectable_label(is_selected, label);
                            if response.clicked() {
                                state.selected_room = Some(room.concept_node);
                            }

                            // Highlight critical path rooms
                            if on_path {
                                response.on_hover_text("On critical path");
                            }
                        }
                    });
            } else {
                ui.label("No layout generated");
                ui.label("Select a biome and click Generate");
            }

            ui.separator();

            // Help
            ui.collapsing("Controls", |ui| {
                ui.label("Scroll: Zoom in/out");
                ui.label("Middle Mouse: Pan");
                ui.label("Click room: Select");
            });
        });

    Ok(())
}
