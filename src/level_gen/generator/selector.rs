//! Room template selection with constraint matching

use rand::Rng;
use crate::level_gen::room_template::{RoomTemplateId, RoomTemplateData, RoomTemplateRegistry};
use crate::level_gen::concept_graph::{NodeType, NodeConstraints};

/// Handles room template selection based on constraints
pub struct RoomSelector;

impl RoomSelector {
    /// Select a room template matching the given constraints
    ///
    /// Returns None if no matching template can be found.
    pub fn select<R: Rng>(
        registry: &RoomTemplateRegistry,
        biome_groups: &[String],
        room_type: NodeType,
        constraints: &NodeConstraints,
        rng: &mut R,
        max_attempts: u32,
    ) -> Option<RoomTemplateId> {
        let candidates = registry.find_matching(biome_groups, room_type, constraints);

        if candidates.is_empty() {
            return None;
        }

        // Simple random selection for now
        // TODO: Add weighted selection based on difficulty_weight
        for _ in 0..max_attempts {
            let idx = rng.gen_range(0..candidates.len());
            let template = candidates[idx];

            // Additional runtime validation could go here
            return Some(template.id);
        }

        // Fallback to first candidate
        candidates.first().map(|t| t.id)
    }

    /// Select with weighted probability based on difficulty
    pub fn select_weighted<R: Rng>(
        registry: &RoomTemplateRegistry,
        biome_groups: &[String],
        room_type: NodeType,
        constraints: &NodeConstraints,
        rng: &mut R,
        target_difficulty: f32,
    ) -> Option<RoomTemplateId> {
        let candidates = registry.find_matching(biome_groups, room_type, constraints);

        if candidates.is_empty() {
            return None;
        }

        // Calculate weights based on how close each template's difficulty is to target
        let weights: Vec<f32> = candidates
            .iter()
            .map(|t| {
                let diff = (t.difficulty_weight - target_difficulty).abs();
                // Inverse square weighting - closer difficulties get higher weight
                1.0 / (1.0 + diff * diff)
            })
            .collect();

        let total_weight: f32 = weights.iter().sum();
        let mut roll = rng.r#gen::<f32>() * total_weight;

        for (i, weight) in weights.iter().enumerate() {
            roll -= weight;
            if roll <= 0.0 {
                return Some(candidates[i].id);
            }
        }

        // Fallback
        candidates.last().map(|t| t.id)
    }

    /// Select multiple unique templates
    pub fn select_multiple<R: Rng>(
        registry: &RoomTemplateRegistry,
        biome_groups: &[String],
        room_type: NodeType,
        constraints: &NodeConstraints,
        rng: &mut R,
        count: usize,
    ) -> Vec<RoomTemplateId> {
        let candidates = registry.find_matching(biome_groups, room_type, constraints);

        if candidates.is_empty() {
            return Vec::new();
        }

        let mut selected = Vec::new();
        let mut available: Vec<_> = candidates.into_iter().collect();

        for _ in 0..count {
            if available.is_empty() {
                break;
            }

            let idx = rng.gen_range(0..available.len());
            let template = available.remove(idx);
            selected.push(template.id);
        }

        selected
    }
}
