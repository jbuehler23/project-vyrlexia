//! Node constraints for room template selection

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use crate::level_gen::room_template::DoorDirection;

/// Constraints used to filter room templates during selection
///
/// When generating a level, each concept node has constraints that
/// determine which room templates are valid choices for that position.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Reflect)]
pub struct NodeConstraints {
    /// Minimum number of doors the room must have
    pub min_doors: Option<u8>,
    /// Maximum number of doors the room can have
    pub max_doors: Option<u8>,
    /// Door directions that MUST be present
    pub required_doors: Vec<DoorDirection>,
    /// Door directions that must NOT be present (unless optional)
    pub forbidden_doors: Vec<DoorDirection>,
    /// Minimum room size in tiles
    pub min_size: Option<UVec2>,
    /// Maximum room size in tiles
    pub max_size: Option<UVec2>,
    /// Tags that MUST be present on the template
    pub required_tags: Vec<String>,
    /// Tags that must NOT be present on the template
    pub forbidden_tags: Vec<String>,
}

impl NodeConstraints {
    /// Create empty constraints (any room is valid)
    pub fn new() -> Self {
        Self::default()
    }

    /// Require at least this many doors
    pub fn min_doors(mut self, count: u8) -> Self {
        self.min_doors = Some(count);
        self
    }

    /// Require at most this many doors
    pub fn max_doors(mut self, count: u8) -> Self {
        self.max_doors = Some(count);
        self
    }

    /// Require a door in a specific direction
    pub fn require_door(mut self, direction: DoorDirection) -> Self {
        if !self.required_doors.contains(&direction) {
            self.required_doors.push(direction);
        }
        self
    }

    /// Forbid a door in a specific direction
    pub fn forbid_door(mut self, direction: DoorDirection) -> Self {
        if !self.forbidden_doors.contains(&direction) {
            self.forbidden_doors.push(direction);
        }
        self
    }

    /// Set minimum room size
    pub fn min_size(mut self, width: u32, height: u32) -> Self {
        self.min_size = Some(UVec2::new(width, height));
        self
    }

    /// Set maximum room size
    pub fn max_size(mut self, width: u32, height: u32) -> Self {
        self.max_size = Some(UVec2::new(width, height));
        self
    }

    /// Require a specific tag
    pub fn require_tag(mut self, tag: impl Into<String>) -> Self {
        self.required_tags.push(tag.into());
        self
    }

    /// Forbid a specific tag
    pub fn forbid_tag(mut self, tag: impl Into<String>) -> Self {
        self.forbidden_tags.push(tag.into());
        self
    }

    /// Create constraints for an entrance room
    pub fn entrance() -> Self {
        Self::new()
            .max_doors(2)
            .require_door(DoorDirection::Right)
    }

    /// Create constraints for an exit room
    pub fn exit() -> Self {
        Self::new()
            .max_doors(2)
            .require_door(DoorDirection::Left)
    }

    /// Create constraints for a corridor/transition room
    pub fn corridor() -> Self {
        Self::new()
            .min_doors(2)
            .require_tag("corridor")
    }

    /// Create constraints for a dead-end room (treasure, secret)
    pub fn dead_end() -> Self {
        Self::new()
            .max_doors(1)
    }
}
