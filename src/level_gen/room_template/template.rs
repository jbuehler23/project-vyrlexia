//! Room template data structures and loader trait

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use super::door::{DoorPosition, DoorDirection};
use crate::level_gen::concept_graph::NodeType;

/// Unique identifier for room templates
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect, Default)]
pub struct RoomTemplateId(pub u64);

impl std::fmt::Display for RoomTemplateId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Template({})", self.0)
    }
}

/// Metadata for a room template
///
/// This describes a hand-crafted room that can be selected during
/// procedural generation. The actual tile data is loaded separately
/// through a RoomLoader implementation.
#[derive(Debug, Clone, Serialize, Deserialize, Reflect, Asset)]
pub struct RoomTemplateData {
    /// Unique identifier
    pub id: RoomTemplateId,
    /// Human-readable name
    pub name: String,
    /// Size in tiles (width, height)
    pub size: UVec2,
    /// All door positions in this room
    pub doors: Vec<DoorPosition>,
    /// What type of room this is
    pub room_type: NodeType,
    /// Which biome groups can use this template
    pub biome_groups: Vec<String>,
    /// Tags for constraint matching
    pub tags: Vec<String>,
    /// Difficulty weight (higher = harder room)
    pub difficulty_weight: f32,
    /// Number of tiles designated for combat (for monster density)
    pub combat_tile_count: u32,
    /// Path to the map asset file (e.g., .map.json for bevy_map)
    pub map_asset_path: String,
}

impl Default for RoomTemplateData {
    fn default() -> Self {
        Self {
            id: RoomTemplateId(0),
            name: "Unknown".to_string(),
            size: UVec2::new(16, 12),
            doors: Vec::new(),
            room_type: NodeType::Combat,
            biome_groups: vec!["common".to_string()],
            tags: Vec::new(),
            difficulty_weight: 1.0,
            combat_tile_count: 0,
            map_asset_path: String::new(),
        }
    }
}

impl RoomTemplateData {
    /// Create a new room template with basic info
    pub fn new(id: u64, name: impl Into<String>, width: u32, height: u32) -> Self {
        Self {
            id: RoomTemplateId(id),
            name: name.into(),
            size: UVec2::new(width, height),
            ..Default::default()
        }
    }

    /// Add a door to this template
    pub fn with_door(mut self, door: DoorPosition) -> Self {
        self.doors.push(door);
        self
    }

    /// Set the room type
    pub fn of_type(mut self, room_type: NodeType) -> Self {
        self.room_type = room_type;
        self
    }

    /// Add to a biome group
    pub fn in_biome(mut self, biome: impl Into<String>) -> Self {
        self.biome_groups.push(biome.into());
        self
    }

    /// Add a tag
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Set difficulty weight
    pub fn with_difficulty(mut self, weight: f32) -> Self {
        self.difficulty_weight = weight;
        self
    }

    /// Set combat tile count
    pub fn with_combat_tiles(mut self, count: u32) -> Self {
        self.combat_tile_count = count;
        self
    }

    /// Set the map asset path
    pub fn at_path(mut self, path: impl Into<String>) -> Self {
        self.map_asset_path = path.into();
        self
    }

    /// Get doors facing a specific direction
    pub fn doors_facing(&self, direction: DoorDirection) -> Vec<&DoorPosition> {
        self.doors.iter().filter(|d| d.direction == direction).collect()
    }

    /// Get the count of non-optional doors
    pub fn required_door_count(&self) -> usize {
        self.doors.iter().filter(|d| !d.optional).count()
    }

    /// Check if this template has a door in the given direction
    pub fn has_door(&self, direction: DoorDirection) -> bool {
        self.doors.iter().any(|d| d.direction == direction)
    }

    /// Check if this template has a required (non-optional) door in the direction
    pub fn has_required_door(&self, direction: DoorDirection) -> bool {
        self.doors.iter().any(|d| d.direction == direction && !d.optional)
    }
}

/// Trait for loading room template data from external sources
///
/// Implement this trait to support different map formats (bevy_map, LDtk, Tiled, etc.)
pub trait RoomLoader: Send + Sync + 'static {
    /// Load template metadata from a source file
    fn load_metadata(&self, path: &str) -> Result<RoomTemplateData, RoomLoadError>;

    /// Load the actual tile data for a template
    fn load_tiles(&self, template_id: RoomTemplateId) -> Result<RoomTileData, RoomLoadError>;

    /// List all available template paths
    fn list_templates(&self) -> Vec<String>;
}

/// Error type for room loading operations
#[derive(Debug, thiserror::Error)]
pub enum RoomLoadError {
    #[error("Template not found: {0}")]
    NotFound(String),
    #[error("Invalid template format: {0}")]
    InvalidFormat(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse error: {0}")]
    Parse(String),
}

/// Tile data loaded from a room template
#[derive(Debug, Clone)]
pub struct RoomTileData {
    /// Which template this data belongs to
    pub template_id: RoomTemplateId,
    /// Width in tiles
    pub width: u32,
    /// Height in tiles
    pub height: u32,
    /// All tiles in the room
    pub tiles: Vec<TileInfo>,
}

impl RoomTileData {
    /// Create empty tile data
    pub fn empty(template_id: RoomTemplateId, width: u32, height: u32) -> Self {
        Self {
            template_id,
            width,
            height,
            tiles: Vec::new(),
        }
    }

    /// Get a tile at a specific position
    pub fn get_tile(&self, x: u32, y: u32) -> Option<&TileInfo> {
        self.tiles.iter().find(|t| t.position.x == x && t.position.y == y)
    }
}

/// Information about a single tile
#[derive(Debug, Clone)]
pub struct TileInfo {
    /// Position within the room
    pub position: UVec2,
    /// What type of tile this is
    pub tile_type: TileType,
    /// Index into the tileset (for rendering)
    pub tile_index: u32,
    /// Optional spawn data for entities
    pub spawn_data: Option<SpawnData>,
}

impl TileInfo {
    /// Create a new tile
    pub fn new(x: u32, y: u32, tile_type: TileType, tile_index: u32) -> Self {
        Self {
            position: UVec2::new(x, y),
            tile_type,
            tile_index,
            spawn_data: None,
        }
    }

    /// Add spawn data
    pub fn with_spawn(mut self, spawn: SpawnData) -> Self {
        self.spawn_data = Some(spawn);
        self
    }
}

/// Type of tile for gameplay purposes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TileType {
    /// Empty space (air)
    Empty,
    /// Solid collision
    Solid,
    /// One-way platform (can jump through from below)
    Platform,
    /// Hazard (damage on contact)
    Hazard,
    /// Door/transition point
    Door,
    /// Enemy spawn point
    Spawner,
    /// Collectible spawn point
    Collectible,
    /// Background/decorative (no collision)
    Background,
}

/// Data for spawning entities at a tile
#[derive(Debug, Clone)]
pub struct SpawnData {
    /// Type of entity to spawn
    pub spawn_type: String,
    /// Additional properties
    pub properties: HashMap<String, String>,
}

impl SpawnData {
    /// Create new spawn data
    pub fn new(spawn_type: impl Into<String>) -> Self {
        Self {
            spawn_type: spawn_type.into(),
            properties: HashMap::new(),
        }
    }

    /// Add a property
    pub fn with_property(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.properties.insert(key.into(), value.into());
        self
    }
}

/// A stub room loader for testing without real map files
#[derive(Default)]
pub struct StubRoomLoader {
    templates: HashMap<String, RoomTemplateData>,
}

impl StubRoomLoader {
    /// Create a new stub loader
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a template to the stub loader
    pub fn add_template(&mut self, path: impl Into<String>, template: RoomTemplateData) {
        self.templates.insert(path.into(), template);
    }
}

impl RoomLoader for StubRoomLoader {
    fn load_metadata(&self, path: &str) -> Result<RoomTemplateData, RoomLoadError> {
        self.templates
            .get(path)
            .cloned()
            .ok_or_else(|| RoomLoadError::NotFound(path.to_string()))
    }

    fn load_tiles(&self, template_id: RoomTemplateId) -> Result<RoomTileData, RoomLoadError> {
        // Find the template
        let template = self
            .templates
            .values()
            .find(|t| t.id == template_id)
            .ok_or_else(|| RoomLoadError::NotFound(format!("{}", template_id)))?;

        // Return empty tile data
        Ok(RoomTileData::empty(template_id, template.size.x, template.size.y))
    }

    fn list_templates(&self) -> Vec<String> {
        self.templates.keys().cloned().collect()
    }
}
