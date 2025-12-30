//! World graph structure defining biome connections

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use super::biome::{BiomeId, BiomeDefinition};

/// The fixed world graph defining biome connections
///
/// This structure represents the overall map layout that remains constant
/// across all game runs. Only the internal level structure within each
/// biome is procedurally generated.
#[derive(Resource, Debug, Clone, Serialize, Deserialize, Reflect, Default)]
#[reflect(Resource)]
pub struct WorldGraph {
    /// All biomes in the world
    pub biomes: Vec<BiomeDefinition>,
    /// Connections between biomes (directed edges)
    pub connections: Vec<BiomeConnection>,
    /// The biome where new runs begin
    pub starting_biome: BiomeId,
    /// Possible ending biomes (e.g., final boss areas)
    pub ending_biomes: Vec<BiomeId>,
}

impl WorldGraph {
    /// Create a new empty world graph
    pub fn new() -> Self {
        Self::default()
    }

    /// Get a biome definition by ID
    pub fn get_biome(&self, id: BiomeId) -> Option<&BiomeDefinition> {
        self.biomes.iter().find(|b| b.id == id)
    }

    /// Get all biomes reachable from a given biome
    pub fn get_connections_from(&self, biome_id: BiomeId) -> Vec<&BiomeConnection> {
        self.connections
            .iter()
            .filter(|c| c.from == biome_id)
            .collect()
    }

    /// Get all biomes that can lead to a given biome
    pub fn get_connections_to(&self, biome_id: BiomeId) -> Vec<&BiomeConnection> {
        self.connections
            .iter()
            .filter(|c| c.to == biome_id)
            .collect()
    }

    /// Check if a path exists from one biome to another
    pub fn path_exists(&self, from: BiomeId, to: BiomeId) -> bool {
        if from == to {
            return true;
        }

        let mut visited = std::collections::HashSet::new();
        let mut queue = std::collections::VecDeque::new();
        queue.push_back(from);

        while let Some(current) = queue.pop_front() {
            if current == to {
                return true;
            }
            if visited.insert(current) {
                for conn in self.get_connections_from(current) {
                    queue.push_back(conn.to);
                }
            }
        }

        false
    }
}

/// A connection between two biomes
#[derive(Debug, Clone, Serialize, Deserialize, Reflect)]
pub struct BiomeConnection {
    /// Source biome
    pub from: BiomeId,
    /// Destination biome
    pub to: BiomeId,
    /// True if this is a secret/hidden path
    pub is_secret: bool,
    /// Requirements to unlock this path (e.g., rune names)
    pub requirements: Vec<String>,
}

impl BiomeConnection {
    /// Create a new standard connection
    pub fn new(from: BiomeId, to: BiomeId) -> Self {
        Self {
            from,
            to,
            is_secret: false,
            requirements: Vec::new(),
        }
    }

    /// Create a new secret connection
    pub fn secret(from: BiomeId, to: BiomeId) -> Self {
        Self {
            from,
            to,
            is_secret: true,
            requirements: Vec::new(),
        }
    }

    /// Add a requirement to this connection
    pub fn with_requirement(mut self, requirement: impl Into<String>) -> Self {
        self.requirements.push(requirement.into());
        self
    }
}
