//! Graph and layout rendering

use bevy::prelude::*;
use crate::level_gen::output::{GeneratedLayout, CurrentLayout};
use crate::level_gen::concept_graph::NodeType;
use super::plugin::{VisualizationState, ViewMode};

/// Scale factor for converting tiles to screen pixels
const TILE_SCALE: f32 = 8.0;

/// System that renders the layout using gizmos
pub fn render_layout_system(
    mut gizmos: Gizmos,
    state: Res<VisualizationState>,
    current_layout: Res<CurrentLayout>,
) {
    let Some(layout) = current_layout.get() else {
        return;
    };

    match state.view_mode {
        ViewMode::Layout => {
            render_layout(&mut gizmos, layout, &state);
        }
        ViewMode::ConceptGraph => {
            render_concept_graph(&mut gizmos, layout, &state);
        }
        ViewMode::RoomDetail => {
            // TODO: Render single room detail
            render_layout(&mut gizmos, layout, &state);
        }
    }
}

/// Render the spatial layout of rooms
fn render_layout(gizmos: &mut Gizmos, layout: &GeneratedLayout, state: &VisualizationState) {
    // Draw grid if enabled
    if state.show_grid {
        draw_grid(gizmos, layout);
    }

    // Draw each room
    for room in &layout.rooms {
        let color = node_type_color(room.node_type);
        let is_selected = state.selected_room == Some(room.concept_node);
        let on_critical_path = layout.is_on_critical_path(room.concept_node);

        // Room position and size (using placeholder size for now)
        let pos = Vec2::new(
            room.position.x as f32 * TILE_SCALE,
            room.position.y as f32 * TILE_SCALE,
        );

        // Placeholder room size - in real implementation, get from template
        let size = Vec2::new(16.0 * TILE_SCALE, 12.0 * TILE_SCALE);
        let center = pos + size / 2.0;

        // Draw room outline
        let outline_color = if is_selected {
            Color::WHITE
        } else if on_critical_path {
            Color::srgb(1.0, 1.0, 0.5)
        } else {
            color
        };

        gizmos.rect_2d(
            Isometry2d::from_translation(center),
            size,
            outline_color,
        );

        // Draw filled background
        let fill_color = color.with_alpha(0.3);
        gizmos.rect_2d(
            Isometry2d::from_translation(center),
            size - Vec2::splat(4.0),
            fill_color,
        );

        // Draw connections if enabled
        if state.show_connections {
            for conn in &room.connections {
                if let Some(other_room) = layout.get_room(conn.connected_room) {
                    let other_pos = Vec2::new(
                        other_room.position.x as f32 * TILE_SCALE,
                        other_room.position.y as f32 * TILE_SCALE,
                    );
                    let other_size = Vec2::new(16.0 * TILE_SCALE, 12.0 * TILE_SCALE);
                    let other_center = other_pos + other_size / 2.0;

                    gizmos.line_2d(center, other_center, Color::srgb(0.5, 0.5, 0.5));
                }
            }
        }
    }

    // Draw critical path highlight
    if state.show_connections {
        let path_color = Color::srgb(1.0, 0.8, 0.0);
        for i in 0..layout.critical_path.len().saturating_sub(1) {
            let from_id = layout.critical_path[i];
            let to_id = layout.critical_path[i + 1];

            if let (Some(from), Some(to)) = (layout.get_room(from_id), layout.get_room(to_id)) {
                let from_pos = Vec2::new(
                    from.position.x as f32 * TILE_SCALE + 8.0 * TILE_SCALE,
                    from.position.y as f32 * TILE_SCALE + 6.0 * TILE_SCALE,
                );
                let to_pos = Vec2::new(
                    to.position.x as f32 * TILE_SCALE + 8.0 * TILE_SCALE,
                    to.position.y as f32 * TILE_SCALE + 6.0 * TILE_SCALE,
                );

                gizmos.line_2d(from_pos, to_pos, path_color);
            }
        }
    }
}

/// Render the abstract concept graph
fn render_concept_graph(gizmos: &mut Gizmos, layout: &GeneratedLayout, state: &VisualizationState) {
    let node_spacing = 120.0;
    let node_radius = 20.0;

    // Simple linear layout for concept graph visualization
    for (i, room) in layout.rooms.iter().enumerate() {
        let color = node_type_color(room.node_type);
        let is_selected = state.selected_room == Some(room.concept_node);

        // Position nodes in a simple grid
        let row = i / 6;
        let col = i % 6;
        let pos = Vec2::new(
            col as f32 * node_spacing - 300.0,
            -(row as f32 * node_spacing) + 200.0,
        );

        // Draw node
        let node_color = if is_selected { Color::WHITE } else { color };
        gizmos.circle_2d(Isometry2d::from_translation(pos), node_radius, node_color);

        // Draw connections
        if state.show_connections {
            for conn in &room.connections {
                if let Some(other_idx) = layout.rooms.iter().position(|r| r.concept_node == conn.connected_room) {
                    let other_row = other_idx / 6;
                    let other_col = other_idx % 6;
                    let other_pos = Vec2::new(
                        other_col as f32 * node_spacing - 300.0,
                        -(other_row as f32 * node_spacing) + 200.0,
                    );

                    gizmos.line_2d(pos, other_pos, Color::srgb(0.4, 0.4, 0.4));
                }
            }
        }
    }
}

/// Draw a grid overlay
fn draw_grid(gizmos: &mut Gizmos, layout: &GeneratedLayout) {
    let grid_color = Color::srgba(0.3, 0.3, 0.3, 0.3);
    let grid_size = 16.0 * TILE_SCALE; // One room-sized grid

    let min_x = layout.bounds.min.x as f32 * TILE_SCALE - grid_size;
    let max_x = layout.bounds.max.x as f32 * TILE_SCALE + grid_size;
    let min_y = layout.bounds.min.y as f32 * TILE_SCALE - grid_size;
    let max_y = layout.bounds.max.y as f32 * TILE_SCALE + grid_size;

    // Vertical lines
    let mut x = min_x;
    while x <= max_x {
        gizmos.line_2d(Vec2::new(x, min_y), Vec2::new(x, max_y), grid_color);
        x += grid_size;
    }

    // Horizontal lines
    let mut y = min_y;
    while y <= max_y {
        gizmos.line_2d(Vec2::new(min_x, y), Vec2::new(max_x, y), grid_color);
        y += grid_size;
    }
}

/// Get a color for a node type
fn node_type_color(node_type: NodeType) -> Color {
    match node_type {
        NodeType::Entrance => Color::srgb(0.2, 0.8, 0.2),     // Green
        NodeType::Exit => Color::srgb(0.8, 0.2, 0.2),         // Red
        NodeType::Combat => Color::srgb(0.8, 0.5, 0.2),       // Orange
        NodeType::Treasure => Color::srgb(0.9, 0.9, 0.2),     // Yellow
        NodeType::Shop => Color::srgb(0.2, 0.6, 0.9),         // Cyan
        NodeType::Secret => Color::srgb(0.7, 0.2, 0.9),       // Purple
        NodeType::Transition => Color::srgb(0.5, 0.5, 0.5),   // Gray
        NodeType::Challenge => Color::srgb(0.9, 0.2, 0.5),    // Pink
        NodeType::Rest => Color::srgb(0.2, 0.7, 0.7),         // Teal
    }
}
