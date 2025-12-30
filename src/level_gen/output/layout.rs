//! Generated level layout

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use crate::level_gen::world_graph::BiomeId;
use crate::level_gen::room_template::RoomTemplateId;
use crate::level_gen::concept_graph::{ConceptNodeId, NodeType};
use crate::level_gen::generator::GenerationSeed;

/// Resource holding the current generated layout (if any)
#[derive(Resource, Default)]
pub struct CurrentLayout(pub Option<GeneratedLayout>);

impl CurrentLayout {
    /// Get the layout if it exists
    pub fn get(&self) -> Option<&GeneratedLayout> {
        self.0.as_ref()
    }

    /// Set the current layout
    pub fn set(&mut self, layout: GeneratedLayout) {
        self.0 = Some(layout);
    }

    /// Clear the current layout
    pub fn clear(&mut self) {
        self.0 = None;
    }
}

/// A complete generated level layout
///
/// This is the output of the level generator, containing all placed rooms
/// and their connections.
#[derive(Debug, Clone, Serialize, Deserialize, Reflect, Resource)]
pub struct GeneratedLayout {
    /// The seed used for generation
    pub seed: GenerationSeed,
    /// Which biome this layout is for
    pub biome: BiomeId,
    /// All rooms in the layout
    pub rooms: Vec<PlacedRoom>,
    /// The critical path from entrance to exit (node IDs in order)
    pub critical_path: Vec<ConceptNodeId>,
    /// Bounding box of the entire level in tiles
    pub bounds: IRect,
}

impl Default for GeneratedLayout {
    fn default() -> Self {
        Self {
            seed: GenerationSeed::default(),
            biome: BiomeId::default(),
            rooms: Vec::new(),
            critical_path: Vec::new(),
            bounds: IRect::from_corners(IVec2::ZERO, IVec2::ZERO),
        }
    }
}

impl GeneratedLayout {
    /// Get a room by concept node ID
    pub fn get_room(&self, node_id: ConceptNodeId) -> Option<&PlacedRoom> {
        self.rooms.iter().find(|r| r.concept_node == node_id)
    }

    /// Get the entrance room
    pub fn entrance(&self) -> Option<&PlacedRoom> {
        self.rooms.iter().find(|r| r.node_type == NodeType::Entrance)
    }

    /// Get all exit rooms
    pub fn exits(&self) -> Vec<&PlacedRoom> {
        self.rooms.iter().filter(|r| r.node_type == NodeType::Exit).collect()
    }

    /// Get rooms by type
    pub fn rooms_by_type(&self, node_type: NodeType) -> Vec<&PlacedRoom> {
        self.rooms.iter().filter(|r| r.node_type == node_type).collect()
    }

    /// Check if a room is on the critical path
    pub fn is_on_critical_path(&self, node_id: ConceptNodeId) -> bool {
        self.critical_path.contains(&node_id)
    }

    /// Get the position of a room on the critical path (0 = entrance, n = exit)
    pub fn critical_path_position(&self, node_id: ConceptNodeId) -> Option<usize> {
        self.critical_path.iter().position(|&id| id == node_id)
    }

    /// Get total room count
    pub fn room_count(&self) -> usize {
        self.rooms.len()
    }

    /// Get total combat tile count for monster placement
    pub fn total_combat_tiles(&self) -> u32 {
        // This would sum up combat_tile_count from templates
        // For now, estimate based on room sizes
        self.rooms.iter()
            .filter(|r| r.node_type.has_enemies())
            .map(|_| 24u32) // Placeholder
            .sum()
    }
}

/// A placed room in the generated layout
#[derive(Debug, Clone, Serialize, Deserialize, Reflect)]
pub struct PlacedRoom {
    /// Which template was used
    pub template_id: RoomTemplateId,
    /// Which concept node this fulfills
    pub concept_node: ConceptNodeId,
    /// World position in tiles
    pub position: IVec2,
    /// What type of room this is
    pub node_type: NodeType,
    /// Connections to other rooms
    pub connections: Vec<RoomConnection>,
}

impl PlacedRoom {
    /// Get the center position of the room (for spawning, camera, etc.)
    pub fn center(&self, room_size: UVec2) -> Vec2 {
        Vec2::new(
            self.position.x as f32 + room_size.x as f32 / 2.0,
            self.position.y as f32 + room_size.y as f32 / 2.0,
        )
    }

    /// Check if this room connects to another
    pub fn connects_to(&self, node_id: ConceptNodeId) -> bool {
        self.connections.iter().any(|c| c.connected_room == node_id)
    }
}

/// A connection between two rooms
#[derive(Debug, Clone, Serialize, Deserialize, Reflect)]
pub struct RoomConnection {
    /// Index of the door on this room
    pub door_index: usize,
    /// Which room this connects to
    pub connected_room: ConceptNodeId,
    /// Index of the door on the connected room
    pub connected_door_index: usize,
}
