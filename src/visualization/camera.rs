//! Camera controls for the visualization

use bevy::prelude::*;
use bevy::input::mouse::{MouseWheel, MouseMotion};
use super::plugin::{VisualizationCamera, VisualizationState};

/// System that handles camera controls
pub fn camera_controls_system(
    mut query: Query<(&mut Transform, &mut Projection), With<VisualizationCamera>>,
    mut scroll_events: MessageReader<MouseWheel>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    mut motion_events: MessageReader<MouseMotion>,
    mut state: ResMut<VisualizationState>,
) {
    let Ok((mut transform, mut projection)) = query.single_mut() else {
        return;
    };

    let Projection::Orthographic(ref mut ortho) = *projection else {
        return;
    };

    // Zoom with scroll wheel
    for event in scroll_events.read() {
        let zoom_delta = event.y * 0.1;
        state.zoom = (state.zoom + zoom_delta).clamp(0.2, 5.0);
        ortho.scale = 1.0 / state.zoom;
    }

    // Pan with middle mouse button
    if mouse_button.pressed(MouseButton::Middle) {
        for event in motion_events.read() {
            let pan_speed = ortho.scale;
            transform.translation.x -= event.delta.x * pan_speed;
            transform.translation.y += event.delta.y * pan_speed;
        }
    }

    // Reset view with Home key
    // (Handled elsewhere if needed)
}

/// Reset camera to center on the layout
pub fn center_camera_on_layout(
    transform: &mut Transform,
    projection: &mut Projection,
    bounds: IRect,
) {
    let Projection::Orthographic(ref mut ortho) = *projection else {
        return;
    };

    let center_x = (bounds.min.x + bounds.max.x) as f32 / 2.0 * 8.0; // TILE_SCALE
    let center_y = (bounds.min.y + bounds.max.y) as f32 / 2.0 * 8.0;

    transform.translation.x = center_x;
    transform.translation.y = center_y;

    // Adjust zoom to fit
    let width = bounds.width() as f32 * 8.0;
    let height = bounds.height() as f32 * 8.0;
    let scale = (width.max(height) / 800.0).max(1.0);
    ortho.scale = scale;
}
