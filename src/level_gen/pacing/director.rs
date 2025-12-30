//! Pacing director for applying difficulty curves to layouts

use bevy::prelude::*;
use super::curve::{DifficultyCurve, PacingZone};
use crate::level_gen::concept_graph::ConceptNodeId;
use crate::level_gen::output::GeneratedLayout;

/// The pacing director analyzes layouts and assigns difficulty values
#[derive(Resource)]
pub struct PacingDirector {
    /// The difficulty curve to apply
    pub curve: DifficultyCurve,
}

impl Default for PacingDirector {
    fn default() -> Self {
        Self {
            curve: DifficultyCurve::default(),
        }
    }
}

impl PacingDirector {
    /// Create a new pacing director with the given curve
    pub fn new(curve: DifficultyCurve) -> Self {
        Self { curve }
    }

    /// Assign pacing values to all rooms in a layout
    pub fn assign_pacing(&self, layout: &GeneratedLayout) -> Vec<RoomPacing> {
        let mut result = Vec::new();
        let critical_path_len = layout.critical_path.len();

        // Assign pacing to rooms on critical path
        for (i, &node_id) in layout.critical_path.iter().enumerate() {
            let zone = self.curve.zone_at(i as u32);
            let pacing = RoomPacing {
                node_id,
                zone_type: zone.map(|z| z.zone_type).unwrap_or_default(),
                difficulty: self.curve.difficulty_at(i as u32),
                monster_density: self.curve.density_at(i as u32),
                progress_percent: if critical_path_len > 0 {
                    i as f32 / (critical_path_len - 1) as f32
                } else {
                    0.0
                },
                on_critical_path: true,
            };
            result.push(pacing);
        }

        // Assign pacing to off-path rooms (branches, secrets)
        for room in &layout.rooms {
            if !layout.critical_path.contains(&room.concept_node) {
                // Find the closest critical path room
                let closest_idx = self.find_closest_critical_path_room(
                    room.concept_node,
                    layout,
                );

                let base_difficulty = self.curve.difficulty_at(closest_idx as u32);

                // Off-path rooms are slightly easier
                let pacing = RoomPacing {
                    node_id: room.concept_node,
                    zone_type: PacingZone::Valley,
                    difficulty: base_difficulty * 0.8,
                    monster_density: self.curve.monster_density * 0.6,
                    progress_percent: closest_idx as f32 / critical_path_len.max(1) as f32,
                    on_critical_path: false,
                };
                result.push(pacing);
            }
        }

        result
    }

    /// Find the index of the closest critical path room to a given node
    fn find_closest_critical_path_room(
        &self,
        node_id: ConceptNodeId,
        layout: &GeneratedLayout,
    ) -> usize {
        // Simple approach: find the room that connects to this one
        let room = match layout.get_room(node_id) {
            Some(r) => r,
            None => return 0,
        };

        for conn in &room.connections {
            if let Some(idx) = layout.critical_path_position(conn.connected_room) {
                return idx;
            }
        }

        // Fallback to middle of the path
        layout.critical_path.len() / 2
    }

    /// Calculate recommended monster count for a room
    pub fn monster_count(&self, pacing: &RoomPacing, combat_tiles: u32) -> u32 {
        let count = combat_tiles as f32 * pacing.monster_density;
        count.round() as u32
    }

    /// Get a summary of the pacing distribution
    pub fn summarize(&self, pacing: &[RoomPacing]) -> PacingSummary {
        let total = pacing.len();
        let on_path = pacing.iter().filter(|p| p.on_critical_path).count();

        let peaks = pacing.iter().filter(|p| p.zone_type == PacingZone::Peak).count();
        let valleys = pacing.iter().filter(|p| p.zone_type == PacingZone::Valley).count();

        let avg_difficulty = if total > 0 {
            pacing.iter().map(|p| p.difficulty).sum::<f32>() / total as f32
        } else {
            0.0
        };

        let max_difficulty = pacing.iter()
            .map(|p| p.difficulty)
            .fold(0.0f32, f32::max);

        PacingSummary {
            total_rooms: total,
            critical_path_rooms: on_path,
            peak_count: peaks,
            valley_count: valleys,
            average_difficulty: avg_difficulty,
            max_difficulty,
        }
    }
}

/// Pacing values assigned to a single room
#[derive(Debug, Clone)]
pub struct RoomPacing {
    /// Which room this is for
    pub node_id: ConceptNodeId,
    /// The pacing zone this room is in
    pub zone_type: PacingZone,
    /// Calculated difficulty value
    pub difficulty: f32,
    /// Monster density for this room
    pub monster_density: f32,
    /// Progress through the level (0.0 = start, 1.0 = end)
    pub progress_percent: f32,
    /// Is this room on the critical path?
    pub on_critical_path: bool,
}

impl RoomPacing {
    /// Get a human-readable difficulty label
    pub fn difficulty_label(&self) -> &'static str {
        if self.difficulty < 0.7 {
            "Easy"
        } else if self.difficulty < 1.0 {
            "Normal"
        } else if self.difficulty < 1.3 {
            "Hard"
        } else {
            "Very Hard"
        }
    }
}

/// Summary statistics for pacing
#[derive(Debug, Clone)]
pub struct PacingSummary {
    pub total_rooms: usize,
    pub critical_path_rooms: usize,
    pub peak_count: usize,
    pub valley_count: usize,
    pub average_difficulty: f32,
    pub max_difficulty: f32,
}
