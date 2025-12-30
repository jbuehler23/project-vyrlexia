//! Biome definitions and identifiers

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Unique identifier for a biome
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect, Default)]
pub struct BiomeId(pub u32);

impl std::fmt::Display for BiomeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Biome({})", self.0)
    }
}

/// Definition of a biome's properties
#[derive(Debug, Clone, Serialize, Deserialize, Reflect, Asset)]
pub struct BiomeDefinition {
    /// Unique identifier for this biome
    pub id: BiomeId,
    /// Human-readable name
    pub name: String,
    /// Asset path to the concept graph for this biome
    pub concept_graph: String,
    /// Which room template groups can be used in this biome
    pub template_groups: Vec<String>,
    /// Visual theme identifier (for rendering)
    pub theme: String,
    /// Base difficulty multiplier for this biome
    pub difficulty_base: f32,
}

impl Default for BiomeDefinition {
    fn default() -> Self {
        Self {
            id: BiomeId(0),
            name: "Unknown".to_string(),
            concept_graph: String::new(),
            template_groups: vec!["common".to_string()],
            theme: "default".to_string(),
            difficulty_base: 1.0,
        }
    }
}
